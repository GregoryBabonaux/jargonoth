// Langue, et démonstration : on nourrit le monstre d'un mot, il rend l'explication.
// En français, la ponctuation double ne doit jamais commencer une ligne.
const tied = (text) => text.replace(/ ([:;?!»])/g, "\u00a0$1").replace(/« /g, "«\u00a0");
const $ = (s) => document.querySelector(s);
const calm = matchMedia("(prefers-reduced-motion: reduce)").matches;
let words = [];
let askLabel = "";
let turn = 0;

function speak(lang) {
  const t = lang === "fr" ? JSON.parse(tied(JSON.stringify(TEXTES.fr))) : TEXTES[lang];
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang === "zh" ? "zh-Hans" : lang;
  document.title = `Jargonoth : ${t.tag}`;
  for (const node of document.querySelectorAll("[data-t]")) node.textContent = t[node.dataset.t];
  for (const node of document.querySelectorAll("[data-alt]")) node.alt = t[node.dataset.alt];
  // Les menus de l'application n'existent qu'en français et en anglais.
  for (const node of document.querySelectorAll("[data-img]")) node.src = `media/${node.dataset.img}-${lang === "fr" ? "fr" : "en"}.png`;
  const film = $("#film video"), cut = `media/film-${lang === "fr" ? "fr" : "en"}`;
  film.setAttribute("aria-label", t.filmTitle);
  if (film.getAttribute("src") !== `${cut}.mp4`) Object.assign(film, { src: `${cut}.mp4`, poster: `${cut}.jpg` });
  openHall(t);
  openClass(t);
  askLabel = t.askLabel;
  $("#notice").hidden = !t.notice;
  $("#limits").replaceChildren(...t.limits.map((text) => Object.assign(document.createElement("li"), { textContent: text })));
  $("#scenes").replaceChildren(...t.scenes.map((scene) => {
    const button = Object.assign(document.createElement("button"), { type: "button", textContent: scene.label });
    button.onclick = () => play(scene, button);
    return button;
  }));
  play(t.scenes[0], $("#scenes button"));
}

/** Affiche une phrase de réunion, avec ses mots à dévorer. */
function play(scene, tab) {
  for (const button of $("#scenes").children) button.setAttribute("aria-pressed", button === tab);
  words = [];
  $("#said").replaceChildren(...scene.said.split(/[[\]]/).map((part, i) => {
    if (i % 2 === 0) return part;
    const button = Object.assign(document.createElement("button"), { type: "button", textContent: part });
    const word = { button, askLabel: scene.askLabel, ...scene.words[words.length] };
    button.onclick = () => feed(word);
    words.push(word);
    return button;
  }));
  turn++;
  show(words[0]);
}

function show(word) {
  $("#card h3").textContent = word.title;
  $("#card .what").textContent = word.what;
  $("#card .why").textContent = word.why;
  // En entretien, la carte est une réponse à dire : pas de question en plus.
  $("#card .ask").hidden = !word.ask;
  $("#card .ask b").textContent = word.askLabel ?? askLabel;
  $("#card .ask span").textContent = word.ask ?? "";
}

async function feed(word) {
  const mine = ++turn;
  for (const w of words) w.button.classList.toggle("eaten", w === word);
  if (calm || !document.body.animate) return show(word);
  const from = word.button.getBoundingClientRect();
  const mouth = $("#gueule").getBoundingClientRect();
  const morsel = Object.assign(document.createElement("span"), { className: "flying", textContent: word.button.textContent });
  document.body.append(morsel);
  const size = morsel.getBoundingClientRect();
  const end = `translate(${mouth.left + mouth.width / 2 - size.width / 2}px, ${mouth.top + mouth.height / 3}px)`;
  const start = `translate(${from.left}px, ${from.top}px)`;
  $("#gueule").animate({ transform: ["scale(1)", "scale(1.1, 1.3)", "scale(1.1, 1.3)", "scale(1, .3)", "scale(1, .85)", "scale(1, .3)", "scale(1)"] }, { duration: 1500, easing: "ease-in-out" });
  $("#pupilles").animate({ transform: ["translateY(0)", "translateY(9px)", "translateY(9px)", "translateY(0)"] }, { duration: 1500 });
  await morsel.animate([{ transform: `${start} scale(1)`, opacity: 1 }, { transform: `${end} scale(.95)`, opacity: 1, offset: 0.85 }, { transform: `${end} scale(.15)`, opacity: 0 }], { duration: 760, easing: "cubic-bezier(.5, 0, .8, .6)", fill: "forwards" }).finished;
  morsel.remove();
  $("#corps").animate({ transform: ["scale(1)", "scale(1.05, .95)", "scale(.98, 1.03)", "scale(1)"] }, { duration: 620 });
  await new Promise((done) => setTimeout(done, 480));
  if (mine !== turn) return;
  show(word);
  $("#card").animate({ transform: ["translateY(-18px) scale(.96)", "none"], opacity: [0.2, 1] }, { duration: 260, easing: "ease-out" });
}

const picker = $("#langue");
const asked = new URLSearchParams(location.search).get("lang");
picker.value = TEXTES[asked] ? asked : "fr";
picker.onchange = () => {
  history.replaceState(null, "", picker.value === "fr" ? location.pathname : `?lang=${picker.value}`);
  speak(picker.value);
};
speak(picker.value);
