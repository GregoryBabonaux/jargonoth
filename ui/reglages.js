// Page Réglages, et ce qu'il manque pour démarrer. Chargé avant le script principal d'admin.html,
// dont il utilise les fonctions (el, invoke, say, during, removal, pageTitle).

const PROVIDERS = {
  claude: ["Claude", "Avec votre abonnement Claude. Le choix conseillé."],
  codex: ["Codex", "Avec votre abonnement ChatGPT."],
  openrouter: ["OpenRouter", "Payant à l'usage, avec une clé. Des centaines de modèles."],
};

/** Téléchargement en cours : son avancement et « Annuler », replacés à chaque affichage. */
let fetching = null;

const size = (bytes) => (bytes >= 1e9 ? t("{} Go", (bytes / 1e9).toLocaleString(locale(), { maximumFractionDigits: 1 })) : t("{} Mo", Math.round(bytes / 1e6)));
const seconds = (ms) => `${(ms / 1000).toLocaleString(locale(), { maximumFractionDigits: 1 })} s`;

/** `gap` : l'aide dit ce qui manque pour utiliser ce choix. */
function radioCard(group, value, checked, title, help, onchange, gap = false) {
  const input = el("input", { type: "radio", name: group, value, checked, onchange });
  return el("label", { className: "choice" }, input,
    el("span", {}, el("strong", { textContent: title }), el("small", { className: gap ? "gap" : "", textContent: help })));
}

const block = (title, help, ...content) => el("section", { className: "block" },
  el("h3", { textContent: title }), el("p", { textContent: help }), ...content);

/** Ce que la personne connaît ou non : enregistré au fil de la frappe. */
function knowledgeBlock(known) {
  const area = el("textarea", { className: "known", value: known, placeholder: "Je maîtrise la gestion de projet et Excel. Je connais mal la finance et le vocabulaire des développeurs.", ariaLabel: "Ce que vous connaissez ou non" });
  let timer = null;
  const save = () => {
    clearTimeout(timer);
    timer = null;
    invoke("save_knowledge", { text: area.value }).catch((error) => say(String(error)));
  };
  area.oninput = () => { clearTimeout(timer); timer = setTimeout(save, 400); };
  area.onblur = () => { if (timer) save(); };
  return el("section", { className: "block" },
    el("h3", { textContent: "Ce que vous connaissez déjà" }),
    el("p", { textContent: "En réunion et devant une vidéo, Jargonoth n'expliquera pas ce que vous maîtrisez. Dites aussi ce que vous connaissez mal. Enregistré au fil de la frappe." }),
    area);
}

async function showSettings() {
  const known = await invoke("knowledge");
  if (!isOpen("reglages")) return;
  const ai = el("div");
  const transcription = el("div");
  const languages = el("div");
  const privacy = el("div");
  $("#view").replaceChildren(
    ...pageTitle("Réglages", "Vos choix s'appliquent dès la prochaine écoute."),
    knowledgeBlock(known),
    block("Dans quelles langues ?", "Écoutez une réunion ou une vidéo en anglais, et lisez les explications en français, ou l'inverse.", languages),
    block("Quelle IA vous explique les choses ?", "Pour les réunions et les vidéos. En entretien, la question et votre fiche partent chez Claude et, si vous avez une clé, chez OpenRouter en même temps.", ai),
    block("Où le son devient-il du texte ?", "Jargonoth transcrit ce qu'il entend avant de l'expliquer.", transcription),
    block("Qui voit la fenêtre d'explications ?", "Quand vous partagez ou capturez votre écran pendant une écoute.", privacy),
    block("Où sont vos données ?", "Votre parcours, vos entretiens et l'historique de vos écoutes restent sur cet ordinateur, dans ce dossier.",
      el("p", { className: "stored", textContent: state.dataDir })));
  await Promise.all([drawAi(ai), drawTranscription(transcription, () => redrawLanguages(languages)), drawPrivacy(privacy), drawLanguages(languages)]);
}

const redrawLanguages = (place) => drawLanguages(place).catch((error) => say(String(error)));

async function drawLanguages(place) {
  const { interface: menus, heard, written, french_model } = await invoke("languages");
  const pick = (changes) => async () => {
    try {
      await invoke("set_languages", { interface: menus, heard, written, ...changes });
      if (changes.interface) {
        location.hash = "reglages";
        return location.reload();
      }
      say("Réglage enregistré.", true);
    } catch (error) { say(String(error)); }
    redrawLanguages(place);
  };
  const group = (title, name, now, options) => [
    el("h4", { textContent: title }),
    el("div", { className: "choices", role: "radiogroup", ariaLabel: title },
      ...options.map(([value, label, help]) => radioCard(name, value, value === now, label, help, pick({ [name]: value })))),
  ];
  place.replaceChildren(
    ...group("Ce que vous écoutez", "heard", heard, [
      ["fr", "Français", "Le plus fiable si tout est en français."],
      ["en", "Anglais", "Le plus fiable si tout est en anglais."],
      ["auto", "Automatique", "Si vous alternez. Une phrase très courte peut être mal reconnue."],
    ]),
    ...(french_model && heard !== "fr" ? [el("p", { className: "stored", textContent: "Votre modèle de transcription est spécialisé en français. Choisissez plutôt « Turbo » plus bas, dans « Où le son devient-il du texte ? »." })] : []),
    ...group("Les explications", "written", written, [
      ["fr", "En français", "Même si la réunion est en anglais."],
      ["en", "En anglais", "Même si la réunion est en français."],
    ]),
    ...group("L'application", "interface", menus, [
      ["fr", "Français", "Les menus, et les fiches préparées pour vos entretiens."],
      ["en", "English", "Menus, and the profiles prepared for your interviews."],
    ]));
}

async function drawPrivacy(place) {
  const hidden = await invoke("overlay_hidden");
  const pick = (value) => async () => {
    try {
      await invoke("set_overlay_hidden", { hidden: value });
      say("Réglage enregistré.", true);
    } catch (error) { say(String(error)); }
    drawPrivacy(place).catch((error) => say(String(error)));
  };
  const mac = navigator.userAgent.includes("Mac");
  place.replaceChildren(el("div", { className: "choices", role: "radiogroup", ariaLabel: "Visibilité de la fenêtre d'explications" },
    radioCard("privacy", "hidden", hidden, "Vous seul", mac ? "Pas garanti sur Mac : partagez une fenêtre plutôt que tout l'écran." : "Elle n'apparaît ni dans un partage d'écran, ni dans une capture.", pick(true)),
    radioCard("privacy", "shown", !hidden, "Tout le monde", "Pour en faire une capture ou une démonstration. Pensez à revenir à « Vous seul » avant une réunion.", pick(false))));
}

// ---------------------------------------------------------------- IA
async function drawAi(place) {
  const settings = await invoke("ai_settings");
  const { provider } = settings;
  const missing = Object.fromEntries(settings.missing);
  const redraw = () => drawAi(place).catch((error) => say(String(error)));
  const save = async (changes, then = redraw) => {
    const next = { provider, models: settings[changes.provider ?? provider], codexInCodir: settings.codex_in_codir, ...changes };
    try {
      await invoke("save_ai", next);
      say("Réglage enregistré.", true);
    } catch (error) { say(String(error)); }
    await then();
  };

  const choices = el("div", { className: "choices", role: "radiogroup", ariaLabel: "Fournisseur des explications" },
    ...Object.entries(PROVIDERS).map(([id, [title, help]]) =>
      radioCard("provider", id, id === provider, title, tr(missing[id]) || help, () => save({ provider: id }), !!missing[id])));

  const models = { ...settings[provider] };
  const list = el("datalist", { id: "models" });
  const field = (role, label) => {
    const input = el("input", { className: "line", value: models[role], spellcheck: false });
    input.setAttribute("list", "models");
    // Une liste filtrée sur la valeur actuelle n'en montrerait qu'une.
    input.onfocus = () => input.select();
    // Sans tout redessiner : le clic qui suit peut être « Essayer ».
    input.onchange = () => { models[role] = input.value.trim(); save({ models }, judge); };
    const state = el("small", { className: "note" });
    return { node: el("label", { className: "field" }, el("span", { textContent: label }), input, state), state, role };
  };
  const fields = [field("card", "Pour écrire les explications"), field("detection", "Pour repérer quoi expliquer, en automatique")];
  let known;
  const judge = () => {
    if (!known) return;
    for (const { state, role } of fields) {
      const offered = known.models.some((m) => m.id === models[role]);
      const tested = known[`tested_${role}`].includes(models[role]);
      state.textContent = t(!offered ? "Inconnu de ce fournisseur" : tested ? "Vérifié avec cette app" : "Jamais vérifié avec cette app : essayez-le avant une vraie réunion");
    }
  };
  const loading = el("p", { className: "stored", textContent: "Lecture de la liste des modèles…" });

  const outcome = el("div", { className: "scene", style: "margin-top: 16px; max-width: 480px", ariaLive: "polite" });
  const attempt = el("button", { className: "btn", type: "button", textContent: "Voir un exemple d'explication" });
  attempt.onclick = () => during(attempt, "Jargonoth réfléchit…", async () => {
    outcome.replaceChildren();
    const trial = await invoke("try_ai", { provider, models });
    outcome.replaceChildren(
      el("p", { className: "said" }, "Quelqu'un dit : ", el("q", { textContent: "Je propose un index partiel sur les commandes non payées, ça évite de toucher au reste." })),
      explained(trial.fields),
      el("p", { className: "legend", textContent: t("Explication en {}, repérage en {}.", seconds(trial.card_ms), seconds(trial.detection_ms)) }));
  });

  const extra = [];
  if (provider === "codex") {
    const agree = el("input", { type: "checkbox", checked: settings.codex_in_codir, onchange: () => save({ codexInCodir: agree.checked }) });
    extra.push(el("div", { className: "row" }, el("label", { className: "check" }, agree,
      "Utiliser aussi Codex pour les contenus confidentiels : leur texte partira chez OpenAI. Sinon, Claude s'en charge.")));
  }
  if (provider === "openrouter") {
    extra.push(el("p", { className: "stored", textContent: "Les contenus confidentiels ne passent jamais par OpenRouter : Claude s'en charge." }));
  }

  const key = el("input", { className: "line", type: "password", autocomplete: "off", placeholder: settings.has_key ? "Nouvelle clé" : "sk-or-…", ariaLabel: "Clé OpenRouter" });
  const saveKey = el("button", { className: "btn", textContent: "Enregistrer la clé" });
  const keyForm = el("form", { className: "new" }, key, saveKey);
  keyForm.onsubmit = async (event) => {
    event.preventDefault();
    try {
      await invoke("save_api_key", { key: key.value });
      say("Clé enregistrée sur cet ordinateur.", true);
      redraw();
    } catch (error) { say(String(error)); }
  };

  place.replaceChildren(choices, ...extra,
    el("div", { className: "row" }, attempt), outcome,
    el("details", { className: "more" }, el("summary", { textContent: "Choisir les modèles" }),
      el("div", { className: "fields" }, ...fields.map((f) => f.node)), list, loading),
    el("details", { className: "more", open: provider === "openrouter" && !settings.has_key }, el("summary", { textContent: settings.has_key ? "Remplacer la clé OpenRouter" : "Ajouter une clé OpenRouter" }), keyForm));

  if (missing[provider]) return loading.remove();
  try {
    known = await invoke("ai_models", { provider });
    list.replaceChildren(...known.models.map((m) => el("option", { value: m.id, label: m.label || m.id })));
    judge();
    if (known.warning) loading.textContent = tr(known.warning);
    else loading.remove();
  } catch (error) { loading.textContent = t("Liste des modèles indisponible : {}", tr(String(error))); }
}

// ---------------------------------------------------------------- transcription
/** `changed` : à prévenir quand le modèle utilisé change. */
async function drawTranscription(place, changed) {
  const { backend } = await invoke("transcription");
  const redraw = () => {
    drawTranscription(place, changed).catch((error) => say(String(error)));
    changed();
  };
  const pick = (value) => async () => {
    try {
      await invoke("set_transcription", { backend: value });
      say("Réglage enregistré.", true);
    } catch (error) { say(String(error)); }
    redraw();
  };
  const choices = el("div", { className: "choices", role: "radiogroup", ariaLabel: "Où l'audio est transcrit" },
    radioCard("transcription", "local", backend === "local", "Sur cet ordinateur", "Gratuit, et le son ne sort pas de chez vous.", pick("local")),
    radioCard("transcription", "openrouter", backend === "openrouter", "OpenRouter", "Payant, le son est envoyé en ligne. Pas de contenu confidentiel avec ce choix.", pick("openrouter")));
  if (backend !== "local") return place.replaceChildren(choices);

  const { used, installed, catalog } = await invoke("whisper_models");
  const line = (name, detail, ...actions) => el("li", {},
    el("span", { className: "name", textContent: name, title: name }), el("span", { className: "size", textContent: detail }), ...actions);
  const act = (command, args, done) => async () => {
    try {
      await invoke(command, args);
      if (done) say(done, true);
    } catch (error) { say(String(error)); }
    redraw();
  };
  const small = (label, onclick) => el("button", { className: "btn small", type: "button", textContent: label, onclick });
  const mine = el("ul", { className: "sources" }, ...installed.map((m) => (m.name === used
    ? line(m.label, t("{}, utilisé", size(m.bytes)))
    : line(m.label, size(m.bytes), small("Utiliser", act("use_model", { name: m.name }, "Modèle choisi.")), removal("Supprimer", act("delete_model", { name: m.name }))))));
  if (fetching) mine.append(line(fetching.name, "", fetching.box));
  if (!installed.length) mine.append(line("Aucun modèle installé", ""));

  const offer = (o) => {
    const heavy = o.bytes > 2e9 ? ", lourd" : "";
    return line(o.label || o.file, size(o.bytes) + heavy, el("button", { className: "btn small", type: "button", textContent: "Télécharger", disabled: !!fetching,
      onclick: () => fetchFile(o.label || o.file, () => invoke("get_model", { offer: o })) }));
  };
  const found = el("ul", { className: "sources" });
  const address = el("input", { className: "line", placeholder: "auteur/modele", ariaLabel: "Dépôt Hugging Face", required: true });
  const search = el("button", { className: "btn", textContent: "Chercher" });
  const form = el("form", { className: "new" }, address, search);
  form.onsubmit = (event) => {
    event.preventDefault();
    say("");
    during(search, "Recherche…", async () => {
      found.replaceChildren();
      found.replaceChildren(...(await invoke("hf_files", { input: address.value })).map(offer));
    });
  };
  place.replaceChildren(choices,
    el("h4", { textContent: "Sur cet ordinateur" }), mine,
    ...(catalog.length ? [el("h4", { textContent: "Autres modèles à télécharger" }), el("ul", { className: "sources" }, ...catalog.map(offer))] : []),
    el("details", { className: "more" }, el("summary", { textContent: "Prendre un modèle sur Hugging Face" }),
      el("p", { className: "stored", textContent: "Pour les connaisseurs : modèles Whisper multilingues au format ggml seulement." }), form, found));
}

/** Page affichée, redessinée quand un téléchargement commence ou finit. */
const redrawPage = () => (isOpen("reglages") ? showSettings() : isOpen("demarrer") ? showStart() : undefined);

async function fetchFile(name, start) {
  if (fetching) return;
  const bar = el("progress", { max: 1, ariaLabel: t("Téléchargement : {}", t(name)) });
  const label = el("span", { className: "size" });
  const stop = el("button", { className: "btn quiet", type: "button", textContent: "Annuler", onclick: () => invoke("cancel_download") });
  fetching = { name, box: el("span", { className: "fetching" }, bar, label, stop) };
  say("");
  const unlisten = await window.__TAURI__.event.listen("telechargement", ({ payload: { done, total } }) => {
    if (total) bar.value = done / total;
    label.textContent = total ? t("{} sur {}", size(done), size(total)) : size(done);
    // Reçu, il reste à le contrôler et, pour le moteur, à l'extraire.
    if (done === total) label.textContent = t("Vérification…");
  });
  const running = start();
  await redrawPage();
  try {
    await running;
    say("Téléchargement terminé.", true);
  } catch (error) { say(String(error)); }
  unlisten();
  fetching = null;
  await redrawPage();
}

// ---------------------------------------------------------------- premier lancement
/** Ce qui manque pour écouter, avec de quoi l'installer. Vide si tout est prêt. */
function setupBlock(ready) {
  if (!ready.ai_missing.length && !ready.transcription_missing) return [];
  const steps = el("ul", { className: "sources" });
  const settings = () => el("button", { className: "btn small", type: "button", textContent: "Réglages", onclick: () => show("reglages") });
  if (ready.transcription_missing) {
    let help = tr(ready.transcription_missing);
    let action = settings();
    if (fetching) {
      help = t("Installation : {}", t(fetching.name));
      action = fetching.box;
    } else if (ready.setup_bytes) {
      help = t("De quoi transformer le son en texte : {} à télécharger, une seule fois", size(ready.setup_bytes));
      if (!ready.nvidia && navigator.userAgent.includes("Windows")) help += t(". Sans carte NVIDIA, elle sera lente : OpenRouter est l'autre choix, dans Réglages");
      action = el("button", { className: "btn primary small", type: "button", textContent: "Installer", onclick: () => fetchFile("transcription", () => invoke("setup_transcription")) });
    }
    steps.append(el("li", {}, el("span", { className: "text", textContent: help }), action));
  }
  for (const [, gap] of ready.ai_missing) steps.append(el("li", {}, el("span", { className: "text", textContent: tr(gap) }), settings()));
  return [block("Encore une étape avant de commencer", "Ceci manque sur cet ordinateur.", steps)];
}
