// Page Historique : relire ce qui a été expliqué ou soufflé pendant une écoute. Chargé avant le
// script principal d'admin.html, dont il utilise les fonctions, et utilise explained (categories.js).

/** Le nom d'une écoute commence par sa date UTC : 2026-12-26_1557. */
function startedAt(id) {
  const [, y, mo, d, h, mi] = /^(\d{4})-(\d\d)-(\d\d)_(\d\d)(\d\d)/.exec(id) ?? [];
  if (!y) return id;
  return new Date(Date.UTC(y, mo - 1, d, h, mi)).toLocaleString(locale(), { weekday: "long", day: "numeric", month: "long", year: "numeric", hour: "2-digit", minute: "2-digit" });
}
const lasted = (ms) => ms < 60000 ? t("moins d'une minute") : ms < 3600000 ? `${Math.round(ms / 60000)} min` : `${Math.floor(ms / 3600000)} h ${String(Math.floor(ms / 60000) % 60).padStart(2, "0")}`;
const clock = (ms) => {
  const s = Math.floor(ms / 1000), two = (n) => String(n).padStart(2, "0");
  return `${s >= 3600 ? `${Math.floor(s / 3600)}:` : ""}${two(Math.floor(s / 60) % 60)}:${two(s % 60)}`;
};

/** Remplace `node` par de quoi changer le titre. `done` redessine la page. */
function renameListening(l, node, done) {
  const input = el("input", { type: "text", className: "line rename", value: l.title, maxLength: 120, placeholder: l.name, ariaLabel: "Titre de l'écoute" });
  const form = el("form", { className: "renaming" }, input, el("button", { className: "btn", textContent: "Enregistrer" }),
    el("button", { className: "btn quiet", type: "button", textContent: "Annuler", onclick: done }));
  input.onkeydown = (event) => { if (event.key === "Escape") done(); };
  form.onsubmit = async (event) => {
    event.preventDefault();
    try {
      await invoke("rename_listening", { id: l.id, title: input.value });
      await done();
    } catch (error) { say(String(error)); }
  };
  node.replaceWith(form);
  input.focus();
  input.select();
}
/** Bouton qui ouvre la vidéo dans le navigateur, à cet endroit s'il est connu. */
function watchButton(l, spot, label) {
  const video = l.videos[spot?.video];
  if (!video?.youtube) return "";
  const at = spot.at_s ?? null;
  return el("button", {
    className: "btn quiet watch", type: "button", textContent: at === null ? t(label) : `${t(label)} (${clock(at * 1000)})`,
    onclick: () => invoke("open_video", { youtube: video.youtube, at }).catch((error) => say(String(error))),
  });
}
/** Les vidéos écoutées et leur adresse, à coller quand elle n'a pas été trouvée. */
function videosOf(l, done) {
  const line = (video, i) => {
    const item = el("li", {});
    const paste = el("button", { className: "btn quiet", type: "button", textContent: video.youtube ? "Changer l'adresse" : "Ajouter l'adresse de la vidéo YouTube" });
    paste.onclick = () => {
      const input = el("input", { type: "text", className: "line", placeholder: "https://www.youtube.com/watch?v=…", ariaLabel: "Adresse de la vidéo", value: video.youtube ? `https://www.youtube.com/watch?v=${video.youtube}` : "" });
      const form = el("form", { className: "renaming" }, input, el("button", { className: "btn", textContent: "Enregistrer" }),
        el("button", { className: "btn quiet", type: "button", textContent: "Annuler", onclick: done }));
      input.onkeydown = (event) => { if (event.key === "Escape") done(); };
      form.onsubmit = async (event) => {
        event.preventDefault();
        try {
          await invoke("set_video", { id: l.id, title: video.title, address: input.value });
          await done();
        } catch (error) { say(String(error)); }
      };
      item.replaceChildren(form, ...(video.title ? [] : [el("small", { textContent: "Les passages seront retrouvés à peu près, comme si la vidéo avait démarré avec l'écoute. Si elle avait déjà commencé, collez l'adresse avec sa minute (« Copier l'URL de la vidéo à partir de cet instant »)." })]));
      input.focus();
    };
    const name = [video.title, video.channel].filter(Boolean).join(", ");
    item.append(name ? el("span", { textContent: name }) : "", watchButton(l, { video: i }, "Ouvrir la vidéo"), paste);
    return item;
  };
  if (l.interview) return "";
  return el("ul", { className: "videos" }, ...(l.videos.length ? l.videos : [{ title: "", channel: "", youtube: "" }]).map(line));
}
/** Sous un titre choisi, le type de contenu reste indiqué. */
const about = (l) => [l.title && t(l.name), startedAt(l.id), lasted(l.duration_ms)].filter(Boolean).join(", ").replace(/^./, (c) => c.toUpperCase());

async function showHistory() {
  const all = await invoke("history");
  if (!isOpen("historique")) return;
  const subjects = (moments) => {
    const titles = [...new Set(moments.map((m) => m.title).filter(Boolean))];
    if (!moments.length) return "Rien n'a été expliqué";
    return titles.slice(0, 6).join(", ") + (titles.length > 6 ? t(" et {} de plus", titles.length - 6) : "");
  };
  $("#view").replaceChildren(
    ...pageTitle("Historique", "Retrouvez ce que Jargonoth vous a expliqué. Tout reste sur cet ordinateur. Les contenus confidentiels n'y sont pas : rien n'en est enregistré."),
    all.length
      ? el("ul", { className: "cards" }, ...all.map((l) => {
        const card = el("button", { className: "card", type: "button", onclick: () => show("historique", l.id) },
          el("strong", { textContent: l.title || l.name }),
          el("small", { textContent: about(l) }),
          el("small", { className: "subjects", textContent: subjects(l.moments) }));
        const rename = el("button", { className: "btn quiet edit", type: "button", textContent: "Renommer", ariaLabel: t("Renommer {}", l.title || t(l.name)) });
        rename.onclick = () => { rename.remove(); renameListening(l, card, showHistory); };
        return el("li", {}, card, rename);
      }))
      : el("div", { className: "hungry" }, el("img", { src: "monstre.svg", alt: "" }),
        el("p", { textContent: "Aucune écoute pour l'instant. Jargonoth a faim." }),
        el("button", { className: "btn primary", type: "button", textContent: "Démarrer une écoute", onclick: () => show("demarrer") })));
}

async function showListening(id) {
  const l = await invoke("past_listening", { id });
  if (!isOpen("historique", id)) return;
  const time = (m) => el("time", { textContent: clock(m.t_ms) });
  const moment = (m, i) => el("li", { id: `moment-${i}` }, time(m),
    el("div", {},
      m.said ? el("p", { className: "said" }, el("q", { textContent: m.said })) : "",
      m.reply
        ? el("div", { className: "explained" }, el("h4", { textContent: m.title || "Réponse proposée" }), el("p", { className: "reply", textContent: m.reply }))
        : explained(m.fields, m.title),
      m.withdrawn ? el("p", { className: "legend", textContent: "Vous avez retiré cette explication pendant l'écoute." }) : "",
      watchButton(l, m.spot, "Revoir ce passage")));
  const heard = el("details", { className: "more" },
    el("summary", { textContent: "Tout ce qui a été entendu" }),
    el("ol", { className: "heard" }, ...l.heard.map((h) => el("li", {}, time(h), el("span", { textContent: h.text })))));
  const moments = l.moments.length
    ? el("ol", { className: "moments" }, ...l.moments.map(moment))
    : el("p", { className: "lede", textContent: "Rien n'a été expliqué pendant cette écoute." });
  const index = el("aside", { className: "scene index", hidden: l.moments.length < 2 },
    el("h3", { textContent: "Aller à" }),
    el("ol", {}, ...l.moments.map((m, i) => el("li", {}, time(m), el("a", { href: `#moment-${i}`, textContent: m.title || "Sans titre" })))));
  const heading = el("h2", { textContent: l.title || l.name });
  const rename = el("button", { className: "btn quiet", type: "button", textContent: "Renommer" });
  rename.onclick = () => { rename.remove(); renameListening(l, heading, () => showListening(id)); };
  $("#view").replaceChildren(
    el("header", { className: "title" },
      el("button", { className: "btn quiet", type: "button", textContent: "‹ Historique", onclick: () => show("historique") }),
      heading, rename, el("span", { className: "spacer" }),
      removal("Supprimer cette écoute", async () => {
        try {
          await invoke("delete_listening", { id });
          await show("historique");
          say("Écoute supprimée.", true);
        } catch (error) { say(String(error)); }
      })),
    el("p", { className: "lede", textContent: `${about(l)}.` }),
    videosOf(l, () => showListening(id)),
    el("div", { className: "beside" }, el("div", {}, moments, heard), index));
  $("main").scrollTop = 0;
}

/** À appeler avant de lancer une écoute, pour reconnaître au retour celle qui vient de finir. */
async function noteLastListening() {
  state.lastListening = (await invoke("history").catch(() => []))[0]?.id;
}
/** Les mots expliqués et leur sens, sans ceux qui ont été retirés. */
function wordsOf(moments) {
  const words = new Map();
  for (const { title, fields, withdrawn } of moments) {
    const text = withdrawn ? "" : fields.find((f) => f.label === "À comprendre")?.text ?? "";
    const cut = text.indexOf(" = ");
    const word = cut > 0 ? text.slice(0, cut) : title;
    if (word && text) words.set(word, cut > 0 ? text.slice(cut + 3) : text);
  }
  return [...words];
}
/** Après un cours : ce que le groupe connaît maintenant. Seule la notion du jour est cochée d'avance. */
function acquired({ group, today }, words) {
  const box = el("fieldset", { className: "question acquired" }, el("legend", { textContent: "Qu'est-ce qui est acquis ?" }),
    el("small", { className: "why", textContent: "Ce que vous cochez ne sera plus expliqué à ce groupe." }));
  const list = el("div", { className: "row" });
  for (const word of new Set([today, ...words].filter(Boolean))) {
    const label = el("label", { className: "check" }, el("input", { type: "checkbox", value: word, checked: word === today }));
    label.append(word);
    list.append(label);
  }
  const keep = el("button", { className: "btn", type: "button", textContent: "Retenir pour ce groupe" });
  keep.onclick = async () => {
    try {
      await invoke("learn", { id: group, words: [...box.querySelectorAll(":checked")].map((c) => c.value) });
      say("Retenu pour le prochain cours.", true);
    } catch (error) { say(String(error)); }
  };
  box.append(list, el("div", { className: "row" }, keep));
  return box;
}
/** Bilan de l'écoute qui vient de finir. */
function showEnd(last, { view, confidential, lesson }) {
  const words = wordsOf(last?.moments ?? []);
  Object.assign(state, { view: "bilan", slug: null });
  drawMenu();
  const home = el("button", { className: "btn", type: "button", textContent: "Revenir à l'accueil", onclick: () => show("demarrer") });
  const page = (title, text, ...content) => $("#view").replaceChildren(el("div", { className: "end" },
    el("img", { src: "monstre.svg", alt: "" }), el("h2", { textContent: title }), el("p", { className: "lede", textContent: text }), ...content));
  if (confidential) page("Rien n'a été gardé", "Ce contenu était confidentiel : ni le texte ni les explications ne sont enregistrés.", home);
  else {
    const copy = el("button", { className: "btn primary", type: "button", textContent: view === "salle" ? "Copier pour mon public" : "Copier" });
    copy.onclick = async () => {
      try {
        await navigator.clipboard.writeText(words.map(([word, text]) => `${word} : ${text}`).join("\n"));
        say("Copié. Collez-le dans un mail ou une messagerie.", true);
      } catch { say("La copie a été refusée. Sélectionnez le texte à la main."); }
    };
    const line = ([word, text]) => {
      const term = el("dt"), sense = el("dd");
      term.append(word);
      sense.append(text);
      return el("div", {}, term, sense);
    };
    page(words.length > 1 ? t("{} mots croqués", words.length) : "1 mot croqué",
      view === "salle" ? "Les mots expliqués pendant cette écoute, à envoyer à votre public." : "Les mots expliqués pendant cette écoute. Ils sont aussi dans l'historique.",
      el("dl", {}, ...words.map(line)), ...(lesson ? [acquired(lesson, words.map(([word]) => word))] : []),
      el("div", { className: "row" }, copy, el("button", { className: "btn", type: "button", textContent: "Tout revoir", onclick: () => show("historique", last.id) }), home));
  }
  $("main").scrollTop = 0;
}
/** Au retour d'une écoute : son bilan, ou l'entretien à relire. Faux s'il n'y a rien à montrer. */
async function openFinished() {
  const listening = state.listening;
  state.listening = null;
  if (listening?.confidential) { showEnd(null, listening); return true; }
  const last = (await invoke("history").catch(() => []))[0];
  if (!last || last.id === state.lastListening || !last.moments.length) return false;
  if (listening && wordsOf(last.moments).length) showEnd(last, listening);
  else await show("historique", last.id);
  return true;
}
