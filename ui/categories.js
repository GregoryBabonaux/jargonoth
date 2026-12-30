// Accueil, préparation d'une écoute, et formulaire des types de contenu. Chargé avant le script principal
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

/** Bouton en deux clics, dans la liste comme dans le formulaire. */
function categoryRemoval({ id, name }, confirm) {
  const button = removal("Supprimer", async () => {
    try {
      await invoke("delete_category", { id });
      await show(state.from ?? "demarrer");
      say(t("« {} » est supprimé.", t(name)), true);
    } catch (error) { say(String(error)); }
  }, confirm);
  button.title = t("Supprimer {}", t(name));
  return button;
}

/** Derniers choix de la page `view`, retrouvés la fois suivante. */
const recall = (view) => JSON.parse(localStorage.getItem(view) ?? "{}");
const remember = (view, choices) => localStorage.setItem(view, JSON.stringify({ ...recall(view), ...choices }));

/** Accueil : pour qui ? */
async function showStart() {
  const ready = await invoke("readiness");
  await checkAccount(ready);
  if (!lacksAnything(ready)) welcome();
  if (state.setup || state.resume || !welcomed()) {
    if (state.setup) state.setup.ready = ready;
    else state.setup = await beginSetup(ready, state.resume?.provider);
    state.resume = null;
    return drawSetup(state.setup);
  }
  if (!isOpen("demarrer")) return;
  const side = (view, className, title, text, action, scene) => {
    const box = el("section", { className: `side ${className}` }, el("h3", { textContent: title }), el("p", { textContent: text }),
      el("button", { className: "btn", type: "button", textContent: action, onclick: () => show(view) }), scene);
    box.onmouseenter = () => play(scene, { loop: true });
    box.onmouseleave = () => rest(scene);
    return box;
  };
  const solo = stage("solo");
  $("#view").replaceChildren(el("div", { className: "home" },
    el("h2", { textContent: "Qui doit comprendre ?" }),
    ...reminder(ready),
    el("div", { className: "duo" },
      side("moi", "me", "Juste moi", "Une petite fenêtre vous explique ce qui vous échappe en réunion ou en vidéo.", "M'expliquer à moi", solo),
      side("salle", "room", "Toute la salle", "Vous parlez, en conférence, en réunion ou en cours, et les mots difficiles s'expliquent à l'écran, sous les yeux de tous.", "Expliquer à toute la salle", stage("conf"))),
    el("div", { className: "row" },
      el("button", { className: "btn quiet", type: "button", textContent: "Voir comment ça marche", onclick: openTour }),
      el("button", { className: "btn quiet", type: "button", textContent: "Préparer un entretien d'embauche", onclick: () => show("entretiens") }))));
  play(solo);
}

/** Boutons radio d'une question. `options` : valeur, titre, aide. */
function askOne(title, group, chosen, options, onchange) {
  const known = options.some(([value]) => value === chosen);
  const box = el("fieldset", { className: "question" }, el("legend", { textContent: title }),
    el("div", { className: "choices" }, ...options.map(([value, name, help], i) => radioCard(group, value, known ? value === chosen : !i, name, help))));
  box.onchange = onchange;
  return box;
}
const picked = (box) => $("input:checked", box)?.value;

/** Le micro essayé avant de commencer. `wanted` : faut-il l'écouter en ce moment ? */
function microphoneTest({ microphones, microphone }, onChoice) {
  const bars = Array.from({ length: 24 }, () => el("i"));
  const status = el("p", { role: "status" });
  const choice = el("select", { className: "line", ariaLabel: "Micro" }, el("option", { value: "", textContent: "Celui du système" }));
  for (const name of microphones) {
    const option = el("option", { value: name });
    option.append(name);
    choice.append(option);
  }
  // Débranché : c'est celui du système qui sera écouté.
  choice.value = microphones.includes(microphone) ? microphone : "";
  const meter = el("div", { className: "meter" }, ...bars);
  meter.setAttribute("aria-hidden", "true");
  const box = el("div", {}, el("strong", { textContent: "Dites quelques mots" }), meter, status, choice);
  const tell = (text, bad = false) => {
    if (status.dataset.text === text) return;
    status.dataset.text = text;
    status.textContent = tr(t(text));
    status.className = bad ? "bad" : "";
  };
  let running = null, on = false, since = 0, heard = false;
  const reset = () => { since = Date.now(); heard = false; };
  choice.onchange = () => { reset(); onChoice(choice.value); };
  const run = async () => {
    reset();
    while (on && box.isConnected) {
      let level = 0;
      try {
        // Page cachée : personne n'essaie plus le micro.
        if (document.hidden) { await invoke("stop_microphone"); reset(); }
        else {
          level = await invoke("microphone_level", { name: choice.value });
          heard ||= level > 0.02;
          const mute = !level && !heard && Date.now() - since > 3000;
          tell(mute ? "Ce micro n'envoie aucun son. Vérifiez qu'il est allumé, ou choisissez-en un autre." : heard ? "Je vous entends bien." : "J'attends votre voix…", mute);
        }
      } catch (error) { tell(String(error), true); await pause(1500); }
      // L'oreille compte en rapports : la racine rend une voix normale bien visible.
      const height = Math.min(1, Math.sqrt(level) * 1.4);
      bars.forEach((bar, i) => { bar.style.transform = `scaleY(${Math.max(0.08, height * (0.45 + 0.55 * Math.abs(Math.sin(i * 1.7))))})`; });
      await pause(90);
    }
    await invoke("stop_microphone").catch(() => {});
  };
  /** Résolu quand le micro est vraiment ouvert ou rendu. */
  const listen = async (wanted) => {
    if (wanted === on) return running;
    on = wanted;
    if (wanted) { await running; if (on) running = run(); } else await running;
  };
  return { box, listen };
}

/** « Qui vous écoute ? » : un public inconnu, ou un groupe à qui l'on donne cours. `chosen` : son identifiant. */
function askGroup(groups, chosen, onchange) {
  const box = el("fieldset", { className: "question" });
  let current = groups.find((g) => g.id === chosen) ?? null;
  // Une seule écriture à la fois : un groupe tout neuf n'est pas ajouté deux fois.
  let writing = Promise.resolve();
  const save = () => (writing = writing.catch(() => {}).then(async () => { if (current) Object.assign(current, await invoke("save_group", { group: { id: current.id, name: current.name, known: current.known } })); }));
  const today = el("input", { className: "line", maxLength: 200, placeholder: "la TVA" });
  const field = (title, help, input) => el("label", { className: "field" }, el("span", { textContent: title }), input, el("small", { className: "note", textContent: help }));
  const draw = () => {
    const card = (g, title, help) => {
      const label = radioCard("group", g?.id ?? "", g === current, title, help);
      if (g) $("strong", label).textContent = g.name || t("Nouveau groupe");
      $("input", label).onchange = () => { current = g; draw(); onchange(); };
      return label;
    };
    const parts = [el("legend", { textContent: "Qui vous écoute ?" }), el("div", { className: "choices" },
      card(null, "Un public que je ne connais pas", "Il explique tout ce qui sort du langage courant"),
      ...groups.map((g) => card(g, "", "Il s'adapte à ce groupe et garde les derniers mots à l'écran")))];
    const add = el("button", { className: "btn quiet", type: "button", textContent: "Ajouter un groupe", hidden: groups.some((g) => !g.id) });
    add.onclick = () => {
      groups.push(current = { id: "", name: "", known: "" });
      draw();
      onchange();
      $("input.line", box).focus();
    };
    const row = el("div", { className: "row" }, add);
    if (current) {
      const g = current;
      const name = el("input", { className: "line", maxLength: 60, value: g.name, placeholder: "BTS compta, 1re année" });
      const known = el("textarea", { className: "known", maxLength: 2000, rows: 2, value: g.known, placeholder: "bilan, amortissement, chiffre d'affaires" });
      name.oninput = () => { g.name = name.value; $("input[name=group]:checked + span strong", box).textContent = g.name || t("Nouveau groupe"); };
      known.oninput = () => { g.known = known.value; };
      name.onchange = known.onchange = () => { if (g.name.trim()) save().then(() => { add.hidden = false; }).catch((error) => say(String(error))); };
      parts.push(el("div", { className: "group" }, field("Qui sont-ils ?", "Un niveau suffit. Aucun nom d'élève.", name),
        field("Ils connaissent déjà", "Gardé pour le prochain cours.", known),
        field("Aujourd'hui, j'explique moi-même", "Il n'expliquera pas cette notion. À remplir à chaque cours, ou à laisser vide.", today)));
      row.append(removal("Supprimer ce groupe", async () => {
        try {
          await writing.catch(() => {});
          if (g.id) await invoke("delete_group", { id: g.id });
          groups.splice(groups.indexOf(g), 1);
          current = null;
          draw();
          onchange();
        } catch (error) { say(String(error)); }
      }));
    }
    box.replaceChildren(...parts, row);
  };
  draw();
  return { box, group: () => current, save, today: () => today.value.trim() };
}

/** Ce que chaque place du public change : sources écoutées et scène montrée. */
const PLACES = { salle: ["micro", "conf"], visio: ["les-deux", "call"], ecoute: ["ordinateur", "call"] };

/** Dernière page avant l'écoute. `view` : « moi » ou « salle ». */
async function showPreparation(view) {
  const all = view === "salle";
  const [known, ready, categories, hidden, audience, groups] = await Promise.all([
    invoke("knowledge"), invoke("readiness"), invoke("categories"), invoke("overlay_hidden"), all ? invoke("audience") : null, all ? invoke("groups").catch((error) => { say(String(error)); return []; }) : null]);
  if (!isOpen(view)) return;
  state.from = view;
  const last = recall(view);
  const note = (text) => el("p", { className: "fine", textContent: text });
  const title = el("input", { className: "line", maxLength: 120, placeholder: "Formation Docker, point avec Inès…" });
  const naming = el("label", { className: "field titled" }, el("span", {}, "Titre ", el("small", { className: "note", textContent: "facultatif, pour retrouver cette écoute dans l'historique" })), title);
  const type = askOne(all ? "De quoi allez-vous parler ?" : "Qu'allez-vous écouter ?", "type", last.type, categories.list.map((c) => [c.id, c.name, c.description]), () => draw());
  const how = all
    ? askOne("Où est votre public ?", "place", last.place, [
      ["salle", "Dans la pièce, avec moi", "Conférence, formation, réunion sur place"],
      ["visio", "En visio, et je parle", "Convient aussi à une réunion mi-salle, mi-visio"],
      ["ecoute", "En visio, et j'écoute", "Vous partagez l'écran, les autres parlent"]], () => draw())
    : askOne("Quand doit-il expliquer ?", "when", last.when, [
      ["clic", "Quand je clique", "Vous demandez, il répond"],
      ["seul", "De lui-même", "Il repère ce que vous ne connaissez sans doute pas"]], () => draw());

  const who = all && askGroup(groups, last.group, () => draw());

  const types = el("div", { className: "row" },
    el("button", { className: "btn quiet", type: "button", textContent: "Modifier ce type", onclick: () => show("categorie", picked(type)) }),
    el("button", { className: "btn quiet", type: "button", textContent: "Ajouter un type de contenu", onclick: () => show("categorie") }));
  if (categories.altered) {
    types.append(removal("Rétablir la liste d'origine", async () => {
      try {
        await invoke("restore_categories");
        await show(view);
        say("Liste d'origine rétablie. Ce que vous avez ajouté est conservé.", true);
      } catch (error) { say(String(error)); }
    }, "Confirmer : vos modifications seront perdues"));
  }
  type.append(types);

  // ---- à droite : ce qu'on verra, puis le départ
  const preview = el("div"), privacy = el("div");
  const save = () => invoke("save_audience", { microphone: audience.microphone, opacity: audience.opacity }).catch((error) => say(String(error)));
  const microphone = all && microphoneTest(audience, (name) => { audience.microphone = name; save(); });
  const computer = el("div", {}, el("strong", { textContent: "J'écoute le son de cet ordinateur" }), note("Votre micro n'est pas écouté."));
  const sharing = el("p", {}, el("strong", { textContent: "Partagez votre écran entier." }), " Si vous ne partagez qu'une fenêtre, le bandeau n'y sera pas.");
  const muting = note("Couper votre micro dans la visio ne le coupe pas ici.");
  const percent = el("output");
  const opacity = el("input", { type: "range", min: 70, max: 100, step: 5, value: Math.round((audience?.opacity ?? 0.85) * 100) });
  const drawOpacity = () => { percent.textContent = `${opacity.value} %`; preview.style.setProperty("--card", opacity.value / 100); };
  opacity.oninput = drawOpacity;
  opacity.onchange = () => { audience.opacity = opacity.value / 100; save(); };
  drawOpacity();
  const go = el("button", { className: "btn", type: "button", textContent: "Commencer" });

  const consent = note("");
  const read = () => ({ type: picked(type), [all ? "place" : "when"]: picked(how), ...(all && { group: who.group()?.id ?? "" }) });
  const draw = () => {
    const now = read(), category = categories.list.find((c) => c.id === now.type);
    remember(view, now);
    delete go.dataset.armed;
    go.textContent = t("Commencer");
    const lesson = all && who.group();
    consent.textContent = t(lesson ? "À dire avant de commencer : « Jargonoth m'écoute pour expliquer les mots difficiles. » Si des élèves peuvent être entendus, voyez d'abord les règles de votre établissement."
      : "À dire avant de commencer : « Jargonoth nous écoute pour expliquer les mots difficiles. Tout le monde est d'accord ? »");
    const scene = stage(lesson ? "cours" : all ? PLACES[now.place][1] : "solo");
    preview.replaceChildren(scene);
    play(scene);
    if (all) {
      const mic = now.place !== "ecoute";
      microphone.box.hidden = !mic;
      computer.hidden = mic;
      sharing.hidden = now.place === "salle";
      muting.hidden = now.place !== "visio";
      microphone.listen(mic);
    }
    types.firstChild.disabled = !category;
    naming.hidden = !!category?.confidential;
    const provider = category?.confidential ? ready.confidential : ready.usual;
    // L'IA habituelle est déjà dans le rappel, en haut de la page.
    const gap = provider !== ready.usual && ready.ai_missing.find(([missing]) => missing === provider)?.[1];
    const online = category?.confidential && ready.online_audio;
    go.disabled = !category || !!ready.transcription_missing || online || ready.ai_missing.some(([missing]) => missing === provider);
    const name = PROVIDERS[provider][0];
    privacy.replaceChildren(...(online ? [el("p", { className: "bad", textContent: "Confidentiel : choisissez la transcription sur cet ordinateur dans Réglages" })]
      : gap ? [el("p", { className: "bad", textContent: t("Confidentiel : seul Claude peut l'expliquer. {}", tr(gap)) })]
      : category?.confidential ? [note(all
        ? t("Rien ne sera enregistré. Tout ce qui est dit est envoyé à {} pour écrire les explications, et tout le monde les verra.", name)
        : now.when === "seul"
          ? t("Rien ne sera enregistré. Tout ce qui est dit est envoyé à {} pour écrire les explications.", name)
          : t("Rien ne sera enregistré. À chaque clic, ce qui vient d'être dit est envoyé à {} pour écrire l'explication.", name))]
      : []),
    el("p", { className: "fine" }, t("Explications par {}, son transcrit {}. ", name, t(ready.online_audio ? "en ligne" : "sur cet ordinateur")),
      el("button", { className: "btn quiet", type: "button", textContent: "Changer", onclick: () => show("reglages") })));
  };
  go.onclick = async () => {
    const now = read(), category = categories.list.find((c) => c.id === now.type);
    // Toute une réunion confidentielle va partir chez l'IA : un second clic le confirme.
    if (category.confidential && (all || now.when === "seul") && !go.dataset.armed) {
      go.dataset.armed = "1";
      go.textContent = t("Confirmer : tout sera envoyé à {}", PROVIDERS[ready.confidential][0]);
      return;
    }
    // La fenêtre se masque : un second clic lancerait une seconde écoute.
    go.disabled = true;
    say("");
    try {
      const group = all ? who.group() : null;
      if (group) {
        await who.save();
        remember(view, { group: group.id });
      }
      if (all) await microphone.listen(false);
      await noteLastListening();
      const lesson = group && { group: group.id, today: who.today() };
      state.listening = { view, confidential: category.confidential, lesson };
      await invoke("start", { id: now.type, title: category.confidential ? "" : title.value, shared: all ? PLACES[now.place][0] : null, lesson, auto: now.when === "seul" });
    } catch (error) {
      say(String(error));
      draw();
    }
  };

  const mac = navigator.userAgent.includes("Mac");
  const panel = el("aside", { className: "check" },
    el("h3", { textContent: all ? "Ce que votre public verra" : "Ce que vous verrez" }), preview,
    ...(all ? [microphone.box, computer, sharing, muting,
      consent,
      el("label", { className: "range" }, el("span", {}, "Fond de la carte : ", percent), opacity)]
    : [el("p", { textContent: "J'écoute le son de l'ordinateur, pas votre micro." }),
      note(!hidden ? "Vos réglages laissent voir cette fenêtre dans un partage d'écran."
        : mac ? "Pas garanti sur Mac : partagez une fenêtre plutôt que tout l'écran." : "Les autres ne voient pas cette fenêtre, même si vous partagez votre écran.")]),
    privacy, go);
  if (!all && !known.trim()) {
    privacy.after(el("p", { className: "fine" }, "Pour qu'il n'explique pas ce que vous savez déjà, ",
      el("button", { className: "btn quiet", type: "button", textContent: "dites-lui ce que vous connaissez", onclick: () => show("reglages") })));
  }
  $("#view").replaceChildren(
    el("header", { className: "title" },
      el("button", { className: "btn quiet", type: "button", textContent: "‹ Accueil", onclick: () => show("demarrer") }),
      el("h2", { textContent: all ? "Pour toute la salle" : "Juste pour moi" })),
    ...reminder(ready),
    el("div", { className: "prep" }, el("div", {}, ...(all ? [how, who.box, type] : [type, how]), naming), panel));
  draw();
}

/** Formulaire d'une catégorie, à côté de ce qu'il change. Sans `id` : une nouvelle. */
async function showCategory(id) {
  const blank = { id: "", name: "", description: "", instructions: "", dig: false, confidential: false };
  const before = id ? (await invoke("categories")).list.find((c) => c.id === id) : blank;
  if (!isOpen("categorie", id)) return;
  const back = state.from ?? "demarrer";
  if (!before) return show(back);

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
    question("Comment s'appelle ce contenu ?", "C'est le nom affiché avant de commencer.", name),
    question("Comment le reconnaître ?", "Une courte description sous le nom. Facultatif.", description),
    question("Que doit savoir Jargonoth ?", "Votre rôle, ce qu'il doit expliquer en priorité, ce qu'il peut laisser de côté. Facultatif.", instructions),
    ends, privacy,
    el("div", { className: "row" }, saveButton,
      el("button", { className: "btn", type: "button", textContent: "Annuler", onclick: () => show(back) })));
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
      const old = id ? [] : (await invoke("categories")).list.map((c) => c.id);
      await invoke("save_category", { category: read() });
      // Un type tout juste ajouté est celui qu'on veut utiliser.
      const added = id ? null : (await invoke("categories")).list.find((c) => !old.includes(c.id));
      if (added && back !== "demarrer") remember(back, { type: added.id });
      await show(back);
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
