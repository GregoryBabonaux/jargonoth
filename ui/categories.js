// Page Démarrer : catégories d'écoute et leur formulaire. Chargé avant le script principal
// d'admin.html, dont il utilise les fonctions (el, invoke, say, during, removal, show, pageTitle).

/** Exemple montré tant que rien n'a été essayé. */
const EXAMPLE = {
  said: "Si on ajoute l'export comptable, il faudra un avenant, et la recette glisse de deux semaines.",
  fields: [
    { label: "À comprendre", text: "Recette = phase où le client vérifie que le produit livré correspond à sa commande, avant de l'accepter." },
    { label: "L'enjeu", text: "Tant qu'elle n'est pas finie, la mise en service attend, et souvent le paiement aussi." },
  ],
  ask: { label: "À demander", text: "Peut-on livrer l'export plus tard, pour garder la date prévue ?" },
  dig: { label: "À creuser", text: "Le client crée dix vraies factures avec le logiciel et compare le résultat avec sa comptabilité." },
};
const exampleFields = (dig) => [...EXAMPLE.fields, dig ? EXAMPLE.dig : EXAMPLE.ask].map((f) => ({ ...f, text: t(f.text) }));

/** Une explication (`title` : le sujet, si elle ne le dit pas), dessinée comme dans la petite fenêtre qui s'affiche pendant la visio. */
function explained(fields, title = "") {
  const text = (label) => fields.find((f) => f.label === label)?.text;
  /** Titre de la ligne, dans la langue de la carte. */
  const lead = (label, french) => fields.find((f) => f.label === label)?.lead || french;
  const understand = text("À comprendre") ?? "";
  const cut = understand.indexOf(" = ");
  const box = el("div", { className: "explained" });
  if (cut > 0) title = understand.slice(0, cut);
  if (title) box.append(el("h4", { textContent: title }));
  const add = (className, content, label) => {
    if (content) box.append(el("p", { className }, ...(label ? [el("b", { textContent: label })] : []), content));
  };
  add("", cut > 0 ? understand.slice(cut + 3) : understand);
  add("more", text("L'enjeu"));
  add("last", text("À demander"), lead("À demander", "Vous pourriez demander"));
  add("last", text("À creuser"), lead("À creuser", "Par exemple"));
  add("last", text("À retenir"), lead("À retenir", "Décision prise"));
  if (!box.childElementCount) box.append(el("p", { textContent: "Rien à expliquer dans cette phrase : Jargonoth n'afficherait rien." }));
  return box;
}

/** Le monstre, accoudé à la carte d'explication. */
const perched = (card) => el("div", { className: "perched" }, el("img", { src: "monstre.svg", alt: "" }), card);

const LOCK = '<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="5" y="11" width="14" height="9" rx="2"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/></svg>';

/** Bouton en deux clics, dans la liste comme dans le formulaire. */
function categoryRemoval({ id, name }, confirm) {
  const button = removal("Supprimer", async () => {
    try {
      await invoke("delete_category", { id });
      await show("demarrer");
      say(t("« {} » est supprimé.", t(name)), true);
    } catch (error) { say(String(error)); }
  }, confirm);
  button.title = t("Supprimer {}", t(name));
  return button;
}

async function showStart() {
  const [known, ready, categories] = await Promise.all([invoke("knowledge"), invoke("readiness"), invoke("categories")]);
  if (!isOpen("demarrer")) return;
  const tile = (title, help, onclick, detail = "", disabled = false) => {
    const button = el("button", { className: "card listen", type: "button", disabled },
      el("strong", { textContent: title }), el("small", { textContent: help }));
    if (detail) button.append(detail);
    button.onclick = () => onclick(button);
    return button;
  };
  const title = el("input", { className: "line", maxLength: 120, placeholder: "Formation Docker, point avec Inès…" });
  const listen = (id) => async (button) => {
    // La fenêtre se masque : un second clic lancerait une seconde écoute.
    button.disabled = true;
    say("");
    try { await noteLastListening(); await invoke("start", { id, title: title.value }); } catch (error) { say(String(error)); }
    button.disabled = false;
  };
  const category = (c) => {
    const provider = c.confidential ? ready.confidential : ready.usual;
    const online = c.confidential && ready.online_audio;
    const blocked = !!ready.transcription_missing || online || ready.ai_missing.some(([missing]) => missing === provider);
    let detail = "";
    if (c.confidential) {
      detail = el("small", { className: "with", innerHTML: LOCK });
      detail.append(t(online ? "Confidentiel : choisissez la transcription sur cet ordinateur dans Réglages" : "Confidentiel : rien n'est enregistré"));
    }
    return el("li", {}, tile(c.name, c.description, listen(c.id), detail, blocked),
      el("div", { className: "edit" },
        el("button", { className: "btn quiet", type: "button", textContent: "Modifier", ariaLabel: t("Modifier {}", t(c.name)), onclick: () => show("categorie", c.id) }),
        categoryRemoval(c, "Confirmer")));
  };
  const actions = el("div", { className: "row" },
    el("button", { className: "btn", type: "button", textContent: "Ajouter un type de contenu", onclick: () => show("categorie") }));
  if (categories.altered) {
    actions.append(removal("Rétablir la liste d'origine", async () => {
      try {
        await invoke("restore_categories");
        await show("demarrer");
        say("Liste d'origine rétablie. Ce que vous avez ajouté est conservé.", true);
      } catch (error) { say(String(error)); }
    }, "Confirmer : vos modifications seront perdues"));
  }

  const voice = ready.online_audio ? "en ligne" : "sur cet ordinateur";
  const guide = el("aside", { className: "scene" },
    el("h3", { textContent: "Ce que Jargonoth affichera" }),
    el("p", { className: "said" }, "Quelqu'un dit : ", el("q", { textContent: EXAMPLE.said })),
    perched(explained(exampleFields(false))),
    el("p", { className: "legend", textContent: "Dans une petite fenêtre, par-dessus la visio ou la vidéo, quand vous cliquez sur « Expliquer », ou de lui-même si vous activez les explications automatiques." }),
    el("p", { className: "legend" }, t("Explications par {}, son transcrit {}. ", PROVIDERS[ready.usual][0], t(voice)),
      el("button", { className: "btn quiet", type: "button", textContent: "Changer", onclick: () => show("reglages") })));
  if (!known.trim()) {
    guide.append(el("p", { className: "legend" }, "Pour qu'il n'explique pas ce que vous savez déjà, ",
      el("button", { className: "btn quiet", type: "button", textContent: "dites-lui ce que vous connaissez", onclick: () => show("reglages") })));
  }

  $("#view").replaceChildren(
    ...pageTitle("Qu'allez-vous écouter ?", "Cliquez : Jargonoth écoute aussitôt le son de l'ordinateur et vous explique ce qui vous échappe."),
    ...setupBlock(ready),
    el("div", { className: "beside" },
      el("div", {},
        el("label", { className: "field titled" }, el("span", {}, "Titre ", el("small", { className: "note", textContent: "facultatif, pour retrouver cette écoute dans l'historique" })), title),
        el("ul", { className: "cards" }, ...categories.list.map(category)), actions,
        el("section", { className: "block", style: "margin-top: 36px" },
          el("h3", { textContent: "Vous passez un entretien ?" }),
          el("p", { textContent: "Ici, Jargonoth ne vous explique rien : il vous souffle des réponses, à partir de votre parcours." }),
          el("button", { className: "btn", type: "button", textContent: "Préparer un entretien", onclick: () => show("entretiens") }))),
      guide));
}

/** Formulaire d'une catégorie, à côté de ce qu'il change. Sans `id` : une nouvelle. */
async function showCategory(id) {
  const blank = { id: "", name: "", description: "", instructions: "", dig: false, confidential: false };
  const before = id ? (await invoke("categories")).list.find((c) => c.id === id) : blank;
  if (!isOpen("categorie", id)) return;
  if (!before) return show("demarrer");

  const question = (title, why, input) => el("div", { className: "question" },
    el("label", {}, el("span", { textContent: title }), el("small", { className: "why", textContent: why }), input));
  const name = el("input", { className: "line", value: t(before.name), maxLength: 60, required: true, placeholder: "Point client" });
  const description = el("input", { className: "line", value: t(before.description), maxLength: 120, placeholder: "Suivi de projet du jeudi" });
  const instructions = el("textarea", { className: "known", value: before.instructions, maxLength: 2000, rows: 5,
    placeholder: "Je suis chef de projet, pas développeur. Explique surtout les délais, le budget et le contrat." });
  const ends = el("fieldset", { className: "question" },
    el("legend", { textContent: "Pourrez-vous prendre la parole ?" }),
    el("small", { className: "why", textContent: "Cela change la fin de chaque explication. Regardez la carte d'exemple." }),
    el("div", { className: "choices" },
      radioCard("third", "ask", !before.dig, "Oui, je participe", "L'explication finit par une question que vous pouvez poser."),
      radioCard("third", "dig", before.dig, "Non, j'écoute seulement", "Vidéo, cours : elle finit par un exemple concret.")));
  const secret = el("input", { type: "checkbox", checked: before.confidential });
  const privacy = el("fieldset", { className: "question" },
    el("legend", { textContent: "Les échanges sont-ils confidentiels ?" }),
    el("small", { className: "why", textContent: "Si oui, rien n'est enregistré et le son reste sur cet ordinateur. Seul le texte part chez l'IA qui explique, jamais chez OpenRouter." }),
    el("label", { className: "check" }, secret, "Oui, contenu confidentiel"));
  const read = () => ({ id: before.id, name: name.value, description: description.value, instructions: instructions.value,
    dig: $("input[value=dig]", ends).checked, confidential: secret.checked });

  // ---- l'aperçu
  const said = el("textarea", { className: "known", rows: 3, value: t(EXAMPLE.said), maxLength: 1000 });
  const card = el("div", { ariaLive: "polite" });
  const status = el("p", { className: "legend" });
  const attempt = el("button", { className: "btn", type: "button", textContent: "Voir l'explication" });
  let tried = false;
  const drawExample = () => {
    tried = false;
    card.replaceChildren(explained(exampleFields(read().dig)));
    status.textContent = t("Exemple tout prêt. Changez la phrase ou vos consignes, puis cliquez pour voir la vraie explication.");
  };
  const stale = () => { status.textContent = t(tried ? "Vous avez changé quelque chose : cliquez à nouveau pour voir la différence." : "Cliquez pour voir la vraie explication, avec votre phrase et vos consignes."); };
  for (const input of [said, instructions]) input.oninput = stale;
  ends.onchange = () => {
    drawExample();
    $(".last", card).classList.add("changed");
  };
  attempt.onclick = () => during(attempt, "Jargonoth réfléchit…", async () => {
    say("");
    const trial = await invoke("try_category", { category: read(), said: said.value.trim() });
    card.replaceChildren(explained(trial.fields));
    tried = true;
    status.textContent = `${t("Obtenu en {}.", seconds(trial.card_ms))} ${trial.subject ? t("En mode automatique, il aurait repéré : {}.", trial.subject) : t("En mode automatique, il n'aurait rien signalé ici.")}`;
  });
  drawExample();

  // ---- enregistrer
  const saveButton = el("button", { className: "btn primary", textContent: id ? "Enregistrer" : "Ajouter" });
  const label = saveButton.textContent;
  secret.onchange = () => { delete saveButton.dataset.armed; saveButton.textContent = label; };
  const form = el("form", {},
    question("Comment s'appelle ce contenu ?", "C'est le nom affiché sur la page Démarrer.", name),
    question("Comment le reconnaître ?", "Une courte description sous le nom. Facultatif.", description),
    question("Que doit savoir Jargonoth ?", "Votre rôle, ce qu'il doit expliquer en priorité, ce qu'il peut laisser de côté. Facultatif.", instructions),
    ends, privacy,
    el("div", { className: "row" }, saveButton,
      el("button", { className: "btn", type: "button", textContent: "Annuler", onclick: () => show("demarrer") })));
  if (id) {
    $(".row", form).append(categoryRemoval(before));
  }
  form.onsubmit = async (event) => {
    event.preventDefault();
    if (before.confidential && !secret.checked && !saveButton.dataset.armed) {
      saveButton.dataset.armed = "1";
      saveButton.textContent = t("Confirmer : ce contenu n'est plus confidentiel");
      return;
    }
    try {
      await invoke("save_category", { category: read() });
      await show("demarrer");
      say(t(id ? "« {} » est enregistré." : "« {} » est ajouté.", name.value.trim()), true);
    } catch (error) { say(String(error)); }
  };

  $("#view").replaceChildren(
    ...pageTitle(id ? before.name : "Nouveau type de contenu", "Réglez à gauche, voyez à droite ce que Jargonoth affichera."),
    el("div", { className: "beside" }, form,
      el("aside", { className: "scene" },
        el("label", { className: "field" }, el("span", { textContent: "Quand quelqu'un dit…" }), said),
        el("div", {}, attempt),
        el("h3", { textContent: "…Jargonoth affiche" }),
        perched(card), status)));
}
