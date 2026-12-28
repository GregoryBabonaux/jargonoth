// « Toute la salle » : la scène animée de l'application (ui/scenes.js), reprise pour la page.
// Chargé avant page.js, qui définit `$` et `calm` et appelle openHall à chaque changement de langue.
const face = (bg, skin, hair) => `<svg viewBox="0 -14 90 84" preserveAspectRatio="xMidYMax slice" aria-hidden="true"><path fill="${bg}" d="M0-14h90v84H0z"/><path d="M18 74c0-20 12-27 27-27s27 7 27 27z" fill="${hair}"/><circle cx="45" cy="31" r="15" fill="${skin}"/><path d="M29 30c0-24 32-24 32 0-6-9-22-10-32 0z" fill="${hair}"/></svg>`;
const TALKER = `<svg viewBox="0 0 120 170" aria-hidden="true"><path d="M20 170c0-62 12-82 40-82s40 20 40 82z" fill="#ef7d6b"/><circle cx="60" cy="54" r="27" fill="#8a4f35"/><path d="M31 54c-3-42 62-42 58 0-12-15-44-17-58 0z" fill="#13201f"/><path d="M92 112l24-26" stroke="#8a4f35" stroke-width="13" stroke-linecap="round"/><path d="M108 96l8-14" stroke="#13201f" stroke-width="7" stroke-linecap="round"/></svg>`;
const CROWD = `<svg viewBox="0 0 440 72" aria-hidden="true">${[["#0b5f55", 40], ["#13201f", 112], ["#c2503d", 184], ["#0f7a6b", 256], ["#13201f", 328], ["#0b5f55", 400]].map(([c, x], i) => `<g style="transition-delay:${i * 60}ms" fill="${c}"><circle cx="${x}" cy="${34 + i % 2 * 5}" r="19"/><path d="M${x - 33} 92c0-28 14-38 33-38s33 10 33 38z"/></g>`).join("")}</svg>`;
const FACES = `<div class="faces">${face("#b9d8cf", "#e8b48f", "#13201f")}${face("#ffe9a3", "#8a4f35", "#0b5f55")}${face("#f7c5bb", "#f1c9a8", "#8a3a22")}</div>`;
const pause = (ms) => new Promise((done) => setTimeout(done, ms));
let seen = false;

/** Un cours en trois phrases : il explique un mot, puis se tait deux fois. */
function openClass(t) {
  const scene = t.roomScenes.find((s) => s.recap), monster = $(".scene svg").outerHTML.replace(/ id="/g, ' class="');
  const row = (said, answer, hush) => `<div class="turn${hush ? " hush" : ""}"><p class="talks">${said}</p>${monster}<p class="says">${answer}</p></div>`;
  $("#lesson").innerHTML = row(scene.said.replace("[", "<mark>").replace("]", "</mark>"), `<b>${scene.term}</b>${scene.text}`)
    + row(t.classAsk, t.classHush, true) + row(t.classTopic, t.classLeave, true);
}

function openHall(t) {
  $("#halls").replaceChildren(...t.roomScenes.map((scene) => {
    const button = Object.assign(document.createElement("button"), { type: "button", textContent: scene.tab });
    button.onclick = () => playHall(drawHall(t, scene, button));
    return button;
  }));
  const box = drawHall(t, t.roomScenes[0], $("#halls button"));
  if (seen || calm) return;
  // Une seule fois, quand la scène entre dans la fenêtre.
  const watch = new IntersectionObserver(([entry]) => {
    if (!entry.isIntersecting) return;
    watch.disconnect();
    seen = true;
    playHall(box);
  }, { threshold: 0.6 });
  watch.observe(box);
}

/** Une scène, arrêtée sur l'explication. Le mot difficile est entre crochets. */
function drawHall(t, scene, tab) {
  for (const button of $("#halls").children) button.setAttribute("aria-pressed", button === tab);
  const words = scene.said.split(/(\[[^\]]+\])/).flatMap((part) => part[0] === "[" ? [`<mark>${part.slice(1, -1)}</mark>`] : part.split(/(?<=[ ，。])/)).filter(Boolean);
  const monster = $(".scene svg").outerHTML.replace(/ id="/g, ' class="');
  const box = Object.assign(document.createElement("div"), { className: "stage", innerHTML: `<div class="set${scene.call ? " call" : scene.recap ? " lesson" : ""}"><div class="screen">${scene.slide ? `<b>${scene.slide}</b><i></i><i></i>` : FACES}</div><div class="talker">${TALKER}</div><div class="crowd">${CROWD}</div><div class="beast">${monster}</div><div class="band"><strong>${scene.term}</strong><span>${scene.text}</span></div>${scene.recap ? `<div class="recall">${scene.recap.map(([word, brief]) => `<span><b>${word}</b> ${brief}</span>`).join("")}</div>` : ""}<div class="say">${words.map((word) => `<span>${word}</span>`).join("")}</div></div>` });
  box.dataset.phase = "explain";
  box.setAttribute("role", "img");
  box.setAttribute("aria-label", t.roomSays.replace("{}", scene.said.replace(/[[\]]/g, "")).replace("{}", `${scene.term}, ${scene.text}`));
  $("#hall").replaceChildren(box);
  return box;
}

/** On parle, le monstre croque le mot, l'explication apparaît. S'arrête si la scène a été remplacée. */
async function playHall(box) {
  if (calm) return;
  const find = (s) => box.querySelector(s), words = [...box.querySelectorAll(".say span")];
  const hold = async (ms) => { await pause(ms); return box.isConnected; };
  for (const word of words) word.style.opacity = 0;
  box.dataset.phase = "say";
  if (!await hold(400)) return;
  for (const word of words) { word.style.opacity = 1; if (!await hold(190)) return; }
  if (!await hold(500)) return;
  box.dataset.phase = "eat";
  const set = find(".set"), o = set.getBoundingClientRect(), from = find("mark").getBoundingClientRect(), to = find(".beast").getBoundingClientRect();
  const fly = Object.assign(document.createElement("div"), { className: "fly", textContent: find("mark").textContent });
  set.append(fly);
  Object.assign(fly.style, { left: `${from.x - o.x}px`, top: `${from.y - o.y}px` });
  const dx = to.x + to.width / 2 - from.x - fly.offsetWidth / 2, dy = to.y + to.height * 0.68 - from.y - fly.offsetHeight / 2;
  fly.animate([{ transform: "none" }, { transform: `translate(${dx * 0.5}px, ${dy * 0.5 - o.width * 0.1}px) scale(1.25)`, offset: 0.5 }, { transform: `translate(${dx}px, ${dy}px) scale(.25)`, opacity: 1, offset: 0.96 }, { transform: `translate(${dx}px, ${dy}px) scale(0)`, opacity: 0 }], { duration: 800, easing: "ease-in", fill: "forwards" });
  if (!await hold(1750)) return;
  fly.remove();
  box.dataset.phase = "explain";
}
