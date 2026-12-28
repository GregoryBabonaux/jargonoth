// Scènes animées : ce que fait Jargonoth, montré plutôt que raconté. Chargé avant le script
// principal d'admin.html, dont il utilise les fonctions (el, $, show). Tout est dessiné ici, net à
// toute taille et traduisible.

const STILL = matchMedia("(prefers-reduced-motion: reduce)").matches;
const pause = (ms) => new Promise((done) => setTimeout(done, ms));

const face = (bg, skin, hair) => `<svg viewBox="0 -14 90 84" preserveAspectRatio="xMidYMax slice" aria-hidden="true"><path fill="${bg}" d="M0-14h90v84H0z"/><path d="M18 74c0-20 12-27 27-27s27 7 27 27z" fill="${hair}"/><circle cx="45" cy="31" r="15" fill="${skin}"/><path d="M29 30c0-24 32-24 32 0-6-9-22-10-32 0z" fill="${hair}"/></svg>`;
const TALKER = `<svg viewBox="0 0 120 170" aria-hidden="true"><path d="M20 170c0-62 12-82 40-82s40 20 40 82z" fill="#ef7d6b"/><circle cx="60" cy="54" r="27" fill="#8a4f35"/><path d="M31 54c-3-42 62-42 58 0-12-15-44-17-58 0z" fill="#13201f"/><path d="M92 112l24-26" stroke="#8a4f35" stroke-width="13" stroke-linecap="round"/><path d="M108 96l8-14" stroke="#13201f" stroke-width="7" stroke-linecap="round"/></svg>`;
const CROWD = `<svg viewBox="0 0 440 72" aria-hidden="true">${[["#0b5f55", 40], ["#13201f", 112], ["#c2503d", 184], ["#0f7a6b", 256], ["#13201f", 328], ["#0b5f55", 400]].map(([c, x], i) => `<g style="transition-delay:${i * 60}ms" fill="${c}"><circle cx="${x}" cy="${34 + i % 2 * 5}" r="19"/><path d="M${x - 33} 92c0-28 14-38 33-38s33 10 33 38z"/></g>`).join("")}</svg>`;
const FACES = `<div class="faces">${face("#b9d8cf", "#e8b48f", "#13201f")}${face("#ffe9a3", "#8a4f35", "#0b5f55")}${face("#f7c5bb", "#f1c9a8", "#8a3a22")}</div>`;

/** Chaque phrase : le mot difficile est entre crochets. */
const SCENES = {
  solo: { tab: "Juste moi", cls: "call solo", said: "On passe la base en [réplication] ce soir.", term: "Réplication", text: "On garde plusieurs copies des données, tenues à jour ensemble.",
    how: ["Vous écoutez", "Une réunion, une vidéo, un cours.", "Un mot vous échappe", "Cliquez sur « Expliquer », ou laissez-le faire.", "La réponse est pour vous", "Dans une petite fenêtre, par-dessus la visio."] },
  conf: { tab: "Conférence", cls: "", slide: "Un assistant qui connaît nos dossiers", said: "Grâce au [RAG], il répond avec nos propres documents.", term: "RAG", text: "L'IA cherche d'abord dans vos documents, puis répond à partir de ce qu'elle a trouvé.",
    how: ["Vous parlez normalement", "Au micro, devant votre public.", "Il repère le mot difficile", "Vous n'avez rien à cliquer.", "Toute la salle comprend", "L'explication s'affiche sous vos diapositives."] },
  cours: { tab: "Cours", cls: "lesson", slide: "La TVA, pas à pas", said: "Pour la calculer, on part de l'[assiette].", term: "Assiette", text: "Le montant sur lequel on calcule la taxe.",
    recap: [["Exigible", "à payer maintenant"], ["Prorata", "part proportionnelle"]],
    how: ["Vous donnez votre cours", "Il vous laisse expliquer la notion du jour.", "Il repère les autres mots", "Ceux que ce groupe ne connaît pas encore.", "Personne ne reste sur le carreau", "Les derniers mots restent à l'écran, pour qui a décroché."] },
  meet: { tab: "Réunion", cls: "", slide: "Planning de livraison", said: "On signe l'avenant, puis on lance la [recette].", term: "Recette", text: "Le client vérifie que le produit livré correspond à sa commande, avant de l'accepter.",
    how: ["La réunion se déroule", "Chacun parle, l'ordinateur écoute.", "Il repère le mot difficile", "Celui que personne n'ose demander.", "Tout le monde suit", "L'explication s'affiche sur l'écran de la salle."] },
  call: { tab: "Visio", cls: "call", said: "Notre [churn] a doublé depuis mars.", term: "Churn", text: "La part des clients qui s'en vont sur une période donnée.",
    how: ["Quelqu'un parle", "Vous, ou un autre participant.", "Il repère le mot difficile", "Dans votre voix comme dans la leur.", "Tous les participants le voient", "Il suffit de partager votre écran entier."] },
};

/** Une scène, arrêtée sur l'explication. */
function stage(key, phase = "explain") {
  const s = SCENES[key], said = t(s.said);
  const words = said.split(/(\[[^\]]+\])/).flatMap((part) => part[0] === "[" ? [`<mark>${part.slice(1, -1)}</mark>`] : part.split(/(?<= )/)).filter(Boolean);
  const box = el("div", { className: "stage", innerHTML: `<div class="set ${s.cls}"><div class="screen">${s.slide ? `<b>${t(s.slide)}</b><i></i><i></i>` : FACES}</div><div class="talker">${TALKER}</div><div class="crowd">${CROWD}</div><div class="beast">${MONSTER}</div><div class="band"><strong>${t(s.term)}</strong><span>${t(s.text)}</span></div>${s.recap ? `<div class="recall">${s.recap.map(([word, brief]) => `<span><b>${t(word)}</b> : ${t(brief)}</span>`).join("")}</div>` : ""}<div class="say">${words.map((word) => `<span>${word}</span>`).join("")}</div></div>` });
  box.dataset.phase = phase;
  box.setAttribute("role", "img");
  box.setAttribute("aria-label", `${t("Quelqu'un dit : ")}${said.replace(/[[\]]/g, "")} ${t("Jargonoth affiche : {}", `${t(s.term)}, ${t(s.text)}`)}`);
  return box;
}

/** Joue une scène : on parle, le monstre croque le mot, l'explication apparaît. */
async function play(box, { loop = false, onPhase = () => {}, paused = () => false } = {}) {
  const run = box.run = (box.run || 0) + 1, live = () => box.run === run && box.isConnected;
  const hold = async (ms) => { for (let spent = 0; spent < ms && live(); spent += 50) { await pause(50); if (paused()) spent -= 50; } return live(); };
  const phase = (name) => { box.dataset.phase = name; onPhase(name); };
  for (const word of box.querySelectorAll(".fly")) word.remove();
  if (STILL) return phase("explain");
  do {
    const words = [...box.querySelectorAll(".say span")];
    for (const word of words) word.style.opacity = 0;
    phase("say");
    if (!await hold(400)) return;
    for (const word of words) { word.style.opacity = 1; if (!await hold(190)) return; }
    if (!await hold(500)) return;
    phase("eat");
    const set = $(".set", box), o = set.getBoundingClientRect(), from = $("mark", box).getBoundingClientRect(), to = $(".beast", box).getBoundingClientRect();
    const fly = el("div", { className: "fly" });
    fly.append($("mark", box).textContent);
    set.append(fly);
    Object.assign(fly.style, { left: `${from.x - o.x}px`, top: `${from.y - o.y}px` });
    const dx = to.x + to.width / 2 - from.x - fly.offsetWidth / 2, dy = to.y + to.height * 0.68 - from.y - fly.offsetHeight / 2;
    fly.animate([{ transform: "none" }, { transform: `translate(${dx * 0.5}px, ${dy * 0.5 - o.width * 0.1}px) scale(1.25)`, offset: 0.5 }, { transform: `translate(${dx}px, ${dy}px) scale(.25)`, opacity: 1, offset: 0.96 }, { transform: `translate(${dx}px, ${dy}px) scale(0)`, opacity: 0 }], { duration: 800, easing: "ease-in", fill: "forwards" });
    const ok = await hold(1750);
    fly.remove();
    if (!ok) return;
    phase("explain");
    if (!await hold(loop ? 4600 : 100)) return;
  } while (loop);
}
/** Arrêt net sur l'image finale. */
function rest(box) {
  box.run = (box.run || 0) + 1;
  box.dataset.phase = "explain";
  for (const word of box.querySelectorAll(".fly")) word.remove();
  for (const word of box.querySelectorAll(".say span")) word.style.opacity = 1;
}

/** La visite guidée, par-dessus la page. */
function openTour() {
  const box = el("dialog", { className: "tour-box", onclose: () => box.remove() });
  box.setAttribute("aria-labelledby", "tour-title");
  let paused = false;
  const draw = (key) => {
    const s = SCENES[key], solo = key === "solo", scene = stage(key, "say");
    const steps = [0, 2, 4].map((i) => el("li", {}, el("strong", { textContent: s.how[i] }), s.how[i + 1]));
    const halt = el("button", { className: "btn quiet", type: "button", textContent: paused ? "Reprendre" : "Pause", hidden: STILL });
    halt.onclick = () => { paused = !paused; halt.textContent = t(paused ? "Reprendre" : "Pause"); };
    const tabs = Object.entries(SCENES).map(([name, { tab }]) => {
      const button = el("button", { type: "button", textContent: tab, onclick: () => { draw(name); $("[aria-pressed=true]", box).focus(); } });
      button.setAttribute("aria-pressed", name === key);
      return button;
    });
    box.replaceChildren(el("div", { className: "tour" },
      el("div", { className: `show${solo ? " green" : ""}` }, el("div", { className: "tabs" }, ...tabs), scene),
      el("div", { className: "text" }, el("h2", { id: "tour-title", textContent: "Un mot difficile ? Il le croque." }), el("ol", {}, ...steps),
        el("div", { className: "row" },
          el("button", { className: "btn primary", type: "button", textContent: solo ? "Essayer pour moi" : "Préparer mon bandeau", onclick: () => { box.close(); show(solo ? "moi" : "salle"); } }),
          halt, el("button", { className: "btn quiet", type: "button", textContent: "Fermer", onclick: () => box.close() })))));
    play(scene, { loop: true, paused: () => paused, onPhase: (now) => steps.forEach((step, i) => step.classList.toggle("on", STILL || i === ["say", "eat", "explain"].indexOf(now))) });
  };
  document.body.append(box);
  box.showModal();
  draw("solo");
}
