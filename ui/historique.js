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
        : explained(m.fields, m.title)));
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
    el("div", { className: "beside" }, el("div", {}, moments, heard), index));
  $("main").scrollTop = 0;
}

/** À appeler avant de lancer une écoute, pour reconnaître au retour celle qui vient de finir. */
async function noteLastListening() {
  state.lastListening = (await invoke("history").catch(() => []))[0]?.id;
}
/** Ouvre l'écoute qui vient de finir si elle a de quoi être relue. */
async function openFinished() {
  const last = (await invoke("history").catch(() => []))[0];
  if (!last || last.id === state.lastListening || !last.moments.length) return false;
  await show("historique", last.id);
  return true;
}
