//! Bascule du backend primaire vers le secondaire, avec mode course optionnel.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Result, anyhow};
use futures::StreamExt;
use tokio::sync::mpsc;
use tokio::time::timeout;

use super::{EventStream, LlmBackend, LlmEvent, Prompt, receiver_stream};

pub struct FallbackBackend<P, S> {
    primary: Arc<P>,
    secondary: Arc<S>,
    first_token_timeout: Duration,
    race: bool,
}

impl<P: LlmBackend, S: LlmBackend> FallbackBackend<P, S> {
    pub fn new(
        primary: Arc<P>,
        secondary: Arc<S>,
        first_token_timeout: Duration,
        race: bool,
    ) -> Self {
        Self {
            primary,
            secondary,
            first_token_timeout,
            race,
        }
    }
}

impl<P: LlmBackend, S: LlmBackend> LlmBackend for FallbackBackend<P, S> {
    fn name(&self) -> &'static str {
        "fallback"
    }

    async fn stream(&self, prompt: Prompt) -> Result<EventStream> {
        let (tx, rx) = mpsc::channel(64);
        let primary = Arc::clone(&self.primary);
        let secondary = Arc::clone(&self.secondary);
        let limit = self.first_token_timeout;
        if self.race {
            tokio::spawn(run_race(primary, secondary, prompt, limit, tx));
        } else {
            tokio::spawn(run_sequential(primary, secondary, prompt, limit, tx));
        }
        Ok(receiver_stream(rx))
    }
}

type Tx = mpsc::Sender<Result<LlmEvent>>;

/// Ouvre le flux d'un backend et attend son premier event, dans la limite donnée.
async fn first_event<B: LlmBackend>(
    backend: &B,
    prompt: Prompt,
    limit: Duration,
) -> Result<(LlmEvent, EventStream)> {
    let open = async {
        let mut stream = backend.stream(prompt).await?;
        match stream.next().await {
            Some(Ok(event)) => Ok((event, stream)),
            Some(Err(err)) => Err(err),
            None => Err(anyhow!("réponse vide")),
        }
    };
    match timeout(limit, open).await {
        Ok(result) => result,
        Err(_) => Err(anyhow!("aucun premier token en {} ms", limit.as_millis())),
    }
}

enum Forwarded {
    Done,
    /// Le consommateur a lâché le flux.
    Cancelled,
    /// Le backend a échoué après avoir déjà émis du texte.
    Failed(anyhow::Error),
}

async fn forward(first: LlmEvent, mut rest: EventStream, tx: &Tx) -> Forwarded {
    if tx.send(Ok(first)).await.is_err() {
        return Forwarded::Cancelled;
    }
    while let Some(item) = rest.next().await {
        match item {
            Ok(event) => {
                if tx.send(Ok(event)).await.is_err() {
                    return Forwarded::Cancelled;
                }
            }
            Err(err) => return Forwarded::Failed(err),
        }
    }
    Forwarded::Done
}

/// Déroule un backend jusqu'au bout, sans filet : ses erreurs vont au consommateur.
async fn run_last_resort<B: LlmBackend>(backend: &B, prompt: Prompt, limit: Duration, tx: &Tx) {
    match first_event(backend, prompt, limit).await {
        Ok((first, rest)) => {
            if let Forwarded::Failed(err) = forward(first, rest, tx).await {
                let _ = tx.send(Err(err)).await;
            }
        }
        Err(err) => {
            let _ = tx
                .send(Err(
                    err.context(format!("{} a échoué lui aussi", backend.name()))
                ))
                .await;
        }
    }
}

/// Transmet la réponse du primaire ; s'il casse en route, repart de zéro sur le secondaire.
async fn forward_primary<S: LlmBackend>(
    primary_name: &'static str,
    first: LlmEvent,
    rest: EventStream,
    secondary: &S,
    prompt: Prompt,
    limit: Duration,
    tx: &Tx,
) {
    if let Forwarded::Failed(err) = forward(first, rest, tx).await {
        let cause = format!("{err:#}");
        tracing::warn!(
            "bascule {primary_name} -> {} en cours de réponse : {cause}",
            secondary.name()
        );
        let restart = LlmEvent::Restart {
            backend: secondary.name(),
            cause,
        };
        if tx.send(Ok(restart)).await.is_ok() {
            run_last_resort(secondary, prompt, limit, tx).await;
        }
    }
}

async fn run_sequential<P: LlmBackend, S: LlmBackend>(
    primary: Arc<P>,
    secondary: Arc<S>,
    prompt: Prompt,
    limit: Duration,
    tx: Tx,
) {
    match first_event(&*primary, prompt.clone(), limit).await {
        Ok((first, rest)) => {
            forward_primary(primary.name(), first, rest, &*secondary, prompt, limit, &tx).await;
        }
        Err(err) => {
            tracing::warn!(
                "bascule {} -> {} : {err:#}",
                primary.name(),
                secondary.name()
            );
            run_last_resort(&*secondary, prompt, limit, &tx).await;
        }
    }
}

async fn run_race<P: LlmBackend, S: LlmBackend>(
    primary: Arc<P>,
    secondary: Arc<S>,
    prompt: Prompt,
    limit: Duration,
    tx: Tx,
) {
    let first_primary = first_event(&*primary, prompt.clone(), limit);
    let first_secondary = first_event(&*secondary, prompt.clone(), limit);
    tokio::pin!(first_primary, first_secondary);

    // Le premier backend à produire un token gagne ; lâcher l'autre futur l'annule.
    tokio::select! {
        result = &mut first_primary => match result {
            Ok((first, rest)) => {
                tracing::info!("course : {} répond en premier", primary.name());
                forward_primary(primary.name(), first, rest, &*secondary, prompt, limit, &tx).await;
            }
            Err(err) => {
                tracing::warn!("course : {} hors jeu : {err:#}", primary.name());
                match first_secondary.await {
                    Ok((first, rest)) => finish_secondary(first, rest, &tx).await,
                    Err(err) => fail_both(secondary.name(), err, &tx).await,
                }
            }
        },
        result = &mut first_secondary => match result {
            Ok((first, rest)) => {
                tracing::info!("course : {} répond en premier", secondary.name());
                finish_secondary(first, rest, &tx).await;
            }
            Err(err) => {
                tracing::warn!("course : {} hors jeu : {err:#}", secondary.name());
                match first_primary.await {
                    Ok((first, rest)) => {
                        if let Forwarded::Failed(err) = forward(first, rest, &tx).await {
                            let _ = tx.send(Err(err)).await;
                        }
                    }
                    Err(err) => fail_both(primary.name(), err, &tx).await,
                }
            }
        },
    }
}

async fn finish_secondary(first: LlmEvent, rest: EventStream, tx: &Tx) {
    if let Forwarded::Failed(err) = forward(first, rest, tx).await {
        let _ = tx.send(Err(err)).await;
    }
}

async fn fail_both(last: &'static str, err: anyhow::Error, tx: &Tx) {
    let _ = tx
        .send(Err(err.context(format!("{last} a échoué lui aussi"))))
        .await;
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    use tokio::time::Instant;

    use super::*;

    /// Backend scripté : chaque étape attend puis émet un texte ou une erreur.
    struct Mock {
        name: &'static str,
        open_error: Option<&'static str>,
        steps: Vec<(u64, Result<&'static str, &'static str>)>,
        calls: AtomicUsize,
        cancelled: Arc<AtomicBool>,
    }

    impl Mock {
        fn new(
            name: &'static str,
            steps: Vec<(u64, Result<&'static str, &'static str>)>,
        ) -> Arc<Self> {
            Arc::new(Self {
                name,
                open_error: None,
                steps,
                calls: AtomicUsize::new(0),
                cancelled: Arc::new(AtomicBool::new(false)),
            })
        }

        fn failing_to_open(name: &'static str, error: &'static str) -> Arc<Self> {
            Arc::new(Self {
                name,
                open_error: Some(error),
                steps: Vec::new(),
                calls: AtomicUsize::new(0),
                cancelled: Arc::new(AtomicBool::new(false)),
            })
        }

        fn calls(&self) -> usize {
            self.calls.load(Ordering::SeqCst)
        }

        fn was_cancelled(&self) -> bool {
            self.cancelled.load(Ordering::SeqCst)
        }
    }

    impl LlmBackend for Mock {
        fn name(&self) -> &'static str {
            self.name
        }

        async fn stream(&self, _prompt: Prompt) -> Result<EventStream> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            if let Some(error) = self.open_error {
                return Err(anyhow!(error));
            }
            let (tx, rx) = mpsc::channel(8);
            let steps = self.steps.clone();
            let cancelled = Arc::clone(&self.cancelled);
            tokio::spawn(async move {
                for (delay, item) in steps {
                    tokio::select! {
                        _ = tokio::time::sleep(Duration::from_millis(delay)) => {}
                        _ = tx.closed() => {
                            cancelled.store(true, Ordering::SeqCst);
                            return;
                        }
                    }
                    let item = item
                        .map(|t| LlmEvent::Text(t.to_string()))
                        .map_err(|e| anyhow!(e));
                    if tx.send(item).await.is_err() {
                        cancelled.store(true, Ordering::SeqCst);
                        return;
                    }
                }
            });
            Ok(receiver_stream(rx))
        }
    }

    fn prompt() -> Prompt {
        Prompt {
            system: "s".into(),
            user: "u".into(),
            image: None,
        }
    }

    fn text(s: &str) -> LlmEvent {
        LlmEvent::Text(s.to_string())
    }

    async fn collect(backend: &impl LlmBackend) -> (Vec<LlmEvent>, Option<String>) {
        let mut stream = backend.stream(prompt()).await.unwrap();
        let mut events = Vec::new();
        while let Some(item) = stream.next().await {
            match item {
                Ok(event) => events.push(event),
                Err(err) => return (events, Some(format!("{err:#}"))),
            }
        }
        (events, None)
    }

    fn fallback(p: &Arc<Mock>, s: &Arc<Mock>, race: bool) -> FallbackBackend<Mock, Mock> {
        FallbackBackend::new(
            Arc::clone(p),
            Arc::clone(s),
            Duration::from_millis(3000),
            race,
        )
    }

    #[tokio::test(start_paused = true)]
    async fn primary_ok_secondary_untouched() {
        let p = Mock::new("p", vec![(500, Ok("a")), (10, Ok("b"))]);
        let s = Mock::new("s", vec![(10, Ok("x"))]);
        let (events, err) = collect(&fallback(&p, &s, false)).await;
        assert_eq!(events, vec![text("a"), text("b")]);
        assert!(err.is_none());
        assert_eq!(s.calls(), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn primary_fails_to_open() {
        let p = Mock::failing_to_open("p", "process introuvable");
        let s = Mock::new("s", vec![(10, Ok("x")), (10, Ok("y"))]);
        let (events, err) = collect(&fallback(&p, &s, false)).await;
        assert_eq!(events, vec![text("x"), text("y")]);
        assert!(err.is_none());
    }

    #[tokio::test(start_paused = true)]
    async fn primary_error_before_first_token() {
        let p = Mock::new("p", vec![(100, Err("authentication_failed"))]);
        let s = Mock::new("s", vec![(10, Ok("x"))]);
        let (events, err) = collect(&fallback(&p, &s, false)).await;
        assert_eq!(events, vec![text("x")]);
        assert!(err.is_none());
    }

    #[tokio::test(start_paused = true)]
    async fn primary_too_slow_switches_at_timeout() {
        let p = Mock::new("p", vec![(5000, Ok("trop tard"))]);
        let s = Mock::new("s", vec![(200, Ok("x"))]);
        let started = Instant::now();
        let (events, err) = collect(&fallback(&p, &s, false)).await;
        assert_eq!(events, vec![text("x")]);
        assert!(err.is_none());
        assert_eq!(started.elapsed().as_millis(), 3200);
        tokio::task::yield_now().await;
        assert!(p.was_cancelled(), "le primaire doit être annulé");
    }

    #[tokio::test(start_paused = true)]
    async fn primary_just_under_timeout_is_kept() {
        let p = Mock::new("p", vec![(2900, Ok("a"))]);
        let s = Mock::new("s", vec![(10, Ok("x"))]);
        let (events, _) = collect(&fallback(&p, &s, false)).await;
        assert_eq!(events, vec![text("a")]);
        assert_eq!(s.calls(), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn primary_empty_answer() {
        let p = Mock::new("p", vec![]);
        let s = Mock::new("s", vec![(10, Ok("x"))]);
        let (events, err) = collect(&fallback(&p, &s, false)).await;
        assert_eq!(events, vec![text("x")]);
        assert!(err.is_none());
    }

    #[tokio::test(start_paused = true)]
    async fn primary_dies_mid_answer_restarts_on_secondary() {
        let p = Mock::new("p", vec![(100, Ok("a")), (100, Err("process tué"))]);
        let s = Mock::new("s", vec![(10, Ok("x")), (10, Ok("y"))]);
        let (events, err) = collect(&fallback(&p, &s, false)).await;
        assert_eq!(
            events,
            vec![
                text("a"),
                LlmEvent::Restart {
                    backend: "s",
                    cause: "process tué".into()
                },
                text("x"),
                text("y"),
            ]
        );
        assert!(err.is_none());
    }

    #[tokio::test(start_paused = true)]
    async fn both_fail_surfaces_an_error() {
        let p = Mock::failing_to_open("p", "ko p");
        let s = Mock::new("s", vec![(10, Err("ko s"))]);
        let (events, err) = collect(&fallback(&p, &s, false)).await;
        assert!(events.is_empty());
        let err = err.expect("erreur attendue");
        assert!(err.contains("ko s"), "{err}");
    }

    #[tokio::test(start_paused = true)]
    async fn race_secondary_faster_wins_and_primary_is_cancelled() {
        let p = Mock::new("p", vec![(800, Ok("a")), (10, Ok("b"))]);
        let s = Mock::new("s", vec![(300, Ok("x")), (10, Ok("y"))]);
        let (events, err) = collect(&fallback(&p, &s, true)).await;
        assert_eq!(events, vec![text("x"), text("y")]);
        assert!(err.is_none());
        tokio::task::yield_now().await;
        assert!(p.was_cancelled());
    }

    #[tokio::test(start_paused = true)]
    async fn race_primary_faster_wins() {
        let p = Mock::new("p", vec![(100, Ok("a")), (500, Ok("b"))]);
        let s = Mock::new("s", vec![(300, Ok("x"))]);
        let (events, _) = collect(&fallback(&p, &s, true)).await;
        assert_eq!(events, vec![text("a"), text("b")]);
        assert_eq!((p.calls(), s.calls()), (1, 1));
    }

    #[tokio::test(start_paused = true)]
    async fn race_fast_failure_does_not_win() {
        let p = Mock::new("p", vec![(50, Err("ko p"))]);
        let s = Mock::new("s", vec![(300, Ok("x"))]);
        let (events, err) = collect(&fallback(&p, &s, true)).await;
        assert_eq!(events, vec![text("x")]);
        assert!(err.is_none());
    }

    #[tokio::test(start_paused = true)]
    async fn race_both_fail() {
        let p = Mock::new("p", vec![(50, Err("ko p"))]);
        let s = Mock::failing_to_open("s", "ko s");
        let (events, err) = collect(&fallback(&p, &s, true)).await;
        assert!(events.is_empty());
        assert!(err.is_some());
    }
}
