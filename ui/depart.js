// Premier lancement : l'accueil laisse sa place, le temps de donner à Jargonoth des oreilles (la
// transcription), un cerveau (l'IA) et un premier mot. Chargé avant le script principal d'admin.html,
// dont il utilise les fonctions (el, invoke, say, show, isOpen).

/** Le monstre endormi, et le casque qu'il gagne avec la transcription. */
const SLEEPER = MONSTER.replace("</svg>", `<g class="lids" fill="none" stroke="#dcebe6" stroke-width="9" stroke-linecap="round"><path d="M166 140q34 26 68 0M98 161q20 16 40 0M262 161q20 16 40 0"/></g><g class="headset" fill="#ef7d6b"><path d="M48 208C48 20 352 20 352 208" fill="none" stroke="#ef7d6b" stroke-width="20" stroke-linecap="round"/><rect x="22" y="180" width="46" height="84" rx="22"/><rect x="332" y="180" width="46" height="84" rx="22"/></g></svg>`);

/** Le compte qu'on a déjà, plutôt que le programme à installer. */
const ACCOUNTS = {
  codex: ["Un compte ChatGPT", "Même gratuit, pour un essai limité."],
  claude: ["Un abonnement Claude", "Pro, Max, Team… Le compte gratuit ne suffit pas."],
  openrouter: ["Une clé OpenRouter", "Payant à l'usage. Pour ceux qui savent déjà ce que c'est."],
};
const TOOLS = {
  codex: ["Installer Codex", "Le programme officiel d'OpenAI qui relie Jargonoth à ChatGPT."],
  claude: ["Installer Claude Code", "Le programme officiel d'Anthropic qui relie Jargonoth à Claude."],
};
const LIMITS = {
  codex: "Les entretiens d'embauche et les contenus confidentiels demandent Claude. Le reste fonctionne avec ChatGPT.",
  openrouter: "Les contenus confidentiels demandent Claude.",
};
const FIRST_SENTENCE = "Le logiciel est fini, on passe à la [recette] lundi.";

// ---------------------------------------------------------------- faut-il s'en occuper ?
/** Déjà passé par ici, ou déjà prêt : ensuite, ce qui manque est rappelé sur l'accueil. */
const welcomed = () => localStorage.getItem("accueilli") === "1";
const welcome = () => localStorage.setItem("accueilli", "1");

/** L'IA utilisée est-elle connectée ? Vérifié une fois par ouverture de l'app. */
async function checkAccount(ready) {
  const { usual } = ready;
  if (usual === "openrouter" || lacksAi(ready) || state.signed?.provider === usual) return;
  const check = invoke("account", { provider: usual }).then(({ connected }) => {
    state.signed = { provider: usual, connected };
    return connected;
  });
  // L'accueil n'attend pas : il est redessiné si la connexion s'est perdue.
  if (welcomed()) check.then((connected) => { if (!connected && !state.setup) redrawPage(); }).catch(() => {});
  else await check;
}
const lacksAi = (ready) => ready.ai_missing.some(([provider]) => provider === ready.usual);
const signedOut = (ready) => state.signed?.provider === ready.usual && !state.signed.connected;
const lacksAnything = (ready) => !!ready.transcription_missing || lacksAi(ready) || signedOut(ready);

/** Rappel de ce qui manque. Vide si tout est prêt. */
function reminder(ready) {
  if (!lacksAnything(ready)) return [];
  const gaps = [];
  if (ready.transcription_missing) gaps.push(fetching ? "Ses oreilles finissent de s'installer." : "Il n'entend pas encore.");
  if (lacksAi(ready)) gaps.push("Son IA n'est pas prête.");
  else if (signedOut(ready)) gaps.push("Son IA n'est plus connectée.");
  return [el("div", { className: "miss" },
    el("span", {}, el("strong", { textContent: "Jargonoth n'est pas tout à fait prêt." }), ...gaps.map((gap) => ` ${t(gap)}`)),
    ...(fetching ? [fetching.box] : []),
    el("button", { className: "btn", type: "button", textContent: "Reprendre", onclick: () => resumeSetup() }))];
}

/** Ouvre la mise en route, sur ce fournisseur s'il est donné. */
function resumeSetup(provider = null) {
  state.setup = null;
  state.resume = { provider };
  return show("demarrer");
}

// ---------------------------------------------------------------- la mise en route
async function beginSetup(ready, wanted) {
  const ids = Object.keys(ACCOUNTS);
  const [known, ...found] = await Promise.all([invoke("knowledge"), ...ids.map((provider) => invoke("account", { provider }))]);
  const accounts = Object.fromEntries(ids.map((id, i) => [id, found[i]]));
  const here = (id) => id !== "openrouter" ? accounts[id].installed : accounts[id].connected;
  const provider = wanted ?? [ready.usual, "claude", "codex"].find(here) ?? null;
  const bubble = el("p", { className: "bubble", role: "status" });
  const pet = el("aside", { className: "pet" }, el("h2", { textContent: "Réveillons Jargonoth" }),
    el("div", { className: "talk" }, bubble, el("div", { className: "sleeper", innerHTML: SLEEPER })));
  const parts = el("div", { className: "parts" });
  const key = el("input", { className: "line", type: "password", autocomplete: "off", placeholder: "sk-or-…", ariaLabel: "Clé OpenRouter" });
  const setup = { ready, provider, accounts, found: ids.filter(here), pet, bubble, parts, key, known: knownArea(known), box: el("div", { className: "wake" }, pet, parts),
    busy: "", problem: "", trial: null, failure: null };
  setup.step = wanted ? 1 : ready.transcription_missing ? 0 : hasBrain(setup) && provider === ready.usual ? 2 : 1;
  return setup;
}

const hasEars = (setup) => !setup.ready.transcription_missing;
const hasBrain = ({ accounts, provider }) => !!provider && accounts[provider].installed && accounts[provider].connected;

function mood(setup) {
  if (setup.busy === "try") return "Hmm, voyons ce mot…";
  if (setup.trial) return "Miam ! J'en reprendrais bien un autre.";
  if (setup.failure?.out) return "Je ne me souviens plus de votre compte. Reconnectez-moi ?";
  if (setup.failure) return "Aïe, ce mot n'est pas passé.";
  if (hasBrain(setup) && setup.step === 2) return "Je suis réveillé, et j'ai faim. Donnez-moi un mot difficile.";
  if (hasEars(setup)) return hasBrain(setup) ? "Je vous entends, et je suis réveillé !" : "Je vous entends ! Mais je ne comprends pas encore.";
  if (fetching) return "Mes oreilles poussent. Continuons en attendant.";
  return hasBrain(setup) ? "Je suis réveillé, mais je n'entends rien." : "Zzz… Je n'entends rien et je ne comprends rien. Vous m'aidez ?";
}

/** Redessine, si cette mise en route est toujours à l'écran. `focus` : où placer le curseur ensuite. */
function drawSetup(setup, focus = "") {
  if (state.setup !== setup || !isOpen("demarrer")) return;
  const before = document.activeElement;
  const { id, value, dataset: { do: act } } = before ?? document.body;
  const ears = hasEars(setup), brain = hasBrain(setup), done = !!setup.trial;
  setup.pet.className = `pet${ears ? " hears" : ""}${brain ? " awake" : ""}${setup.busy === "try" ? " eats" : ""}`;
  const said = t(mood(setup));
  if (setup.bubble.textContent !== said) setup.bubble.textContent = said;

  const part = (i, title, note, ok, body, extra = []) => {
    const open = setup.step === i, reachable = i < 2 || brain;
    const heading = el("h3", { id: `part${i}`, tabIndex: -1, textContent: title });
    const go = el("button", { className: "btn quiet", type: "button", textContent: ok ? "Modifier" : "Ouvrir", onclick: () => openPart(setup, i) });
    go.setAttribute("aria-label", `${go.textContent} : ${heading.textContent}`);
    return el("section", { className: `part${ok ? " done" : ""}${open ? " now" : ""}` },
      el("header", {}, el("span", { className: "num", textContent: ok ? "✓" : String(i + 1) }), heading, el("span", { className: "note", textContent: note }),
        ...(!open && reachable && !setup.busy && !(i === 0 && (ok || fetching)) ? [go] : [])),
      ...extra, ...(open ? [el("div", { className: "body" }, ...body())] : []));
  };
  const { ready, provider } = setup;
  const full = ears && done;
  setup.parts.replaceChildren(
    part(0, "Des oreilles", ears ? "Prêtes" : ready.setup_bytes ? t("{}, une seule fois", size(ready.setup_bytes)) : "À installer", ears, () => earsBody(setup), fetching ? [fetching.box] : []),
    part(1, "Un cerveau", brain ? PROVIDERS[provider][0] : "À choisir", brain, () => brainBody(setup)),
    part(2, "Un premier mot", done ? "Réussi" : "Un essai pour de vrai", done, () => tryBody(setup)),
    el("div", { className: "foot" },
      el("button", { className: "btn quiet", type: "button", textContent: done || (ears && brain) ? "Aller à l'accueil" : "Plus tard", hidden: full, onclick: () => leaveSetup(setup) }),
      el("button", { className: "btn go", type: "button", hidden: !done, disabled: !full, textContent: full ? "C'est parti" : fetching ? "Oreilles en cours d'installation" : "Il manque les oreilles", onclick: () => leaveSetup(setup) })));
  if (!setup.box.isConnected) $("#view").replaceChildren(setup.box);

  const target = focus ? $(focus, setup.box) : before?.isConnected ? before
    : [...setup.parts.querySelectorAll("button, input, h3")].find((node) => (act ? node.dataset.do === act : id ? node.id === id : value && node.type === "radio" && node.value === value));
  if (target !== document.activeElement) target?.focus({ preventScroll: true });
}

function openPart(setup, i) {
  setup.step = i;
  drawSetup(setup, `#part${i}`);
}

/** Bouton d'une action longue, avec son libellé d'attente. */
function act(setup, name, label, waiting, onclick, className = "btn primary") {
  const busy = setup.busy === name;
  const button = el("button", { className: `${className}${busy ? " busy" : ""}`, type: "button", textContent: busy ? waiting : label, disabled: !!setup.busy, onclick });
  button.dataset.do = name;
  return button;
}
const recheck = (setup) => act(setup, "check", "J'ai terminé, vérifier", "Vérification…", () => working(setup, "check", async () => {
  setup.ready = await invoke("readiness");
  if (setup.provider) setup.accounts[setup.provider] = await invoke("account", { provider: setup.provider });
}), "btn");

/** Une action à la fois. Un échec est écrit dans l'étape, là où l'on regarde. */
async function working(setup, name, action, focus = "") {
  Object.assign(setup, { busy: name, problem: "" });
  drawSetup(setup);
  try {
    await action();
  } catch (error) {
    setup.problem = String(error);
  }
  setup.busy = "";
  drawSetup(setup, setup.problem ? "" : typeof focus === "function" ? focus() : focus);
}
const problem = ({ problem: text }) => (text ? [el("div", { className: "bad", role: "alert", textContent: tr(text) })] : []);

function earsBody(setup) {
  const { ready } = setup;
  const why = el("p", {}, "De quoi transformer le son en texte. ", el("strong", { textContent: "Le son reste sur cet ordinateur." }));
  if (fetching || hasEars(setup)) return [why];
  if (!ready.setup_bytes) {
    const brew = ready.transcription_missing.includes("brew install");
    return [...(ready.online_audio ? [] : [why]),
      ...(brew ? [el("p", { textContent: "Sur Mac, ouvrez le Terminal et collez cette commande. Elle demande Homebrew (brew.sh)." }), copyBox("brew install whisper.cpp")] : [el("p", { textContent: tr(ready.transcription_missing) })]),
      ...problem(setup),
      el("div", { className: "row" }, recheck(setup), el("button", { className: "btn quiet", type: "button", textContent: "Réglages", onclick: () => show("reglages") }))];
  }
  const install = el("button", { className: "btn primary", type: "button", textContent: "Installer", onclick: () => {
    // Le téléchargement continue pendant les étapes suivantes.
    setup.step = hasBrain(setup) && setup.provider === ready.usual ? 2 : 1;
    fetchFile("transcription", () => invoke("setup_transcription"));
    drawSetup(setup, `#part${setup.step}`);
  } });
  const slow = !ready.nvidia && navigator.userAgent.includes("Windows");
  return [why, ...(slow ? [el("p", { className: "note", textContent: "Sans carte graphique NVIDIA, elle sera lente. Vous pourrez choisir une transcription en ligne, payante, dans Réglages." })] : []), install];
}

function brainBody(setup) {
  const { provider, accounts, busy } = setup;
  const choices = el("div", { className: "choices", role: "radiogroup", ariaLabel: "Quel compte avez-vous ?" },
    ...Object.entries(ACCOUNTS).map(([id, [title, help]]) => {
      const card = radioCard("account", id, id === provider, title, help, () => {
        Object.assign(setup, { provider: id, trial: null, failure: null, problem: "" });
        drawSetup(setup);
      });
      $("input", card).disabled = !!busy;
      if (setup.found.includes(id)) card.append(el("span", { className: "found", textContent: "Trouvé ici" }));
      return card;
    }));
  const next = hasBrain(setup) ? [el("button", { className: "btn primary", type: "button", textContent: "Continuer", onclick: () => openPart(setup, 2) })] : [];
  const limit = LIMITS[provider] ? [el("p", { className: "note", textContent: LIMITS[provider] })] : [];
  return [el("p", { textContent: "Jargonoth s'appuie sur une IA pour expliquer. Prenez le compte que vous avez déjà." }), choices,
    ...(!provider ? [el("p", { className: "note", textContent: "Aucun des trois ? Un compte ChatGPT gratuit est le plus simple pour essayer." })]
      : provider === "openrouter" ? keyForm(setup) : toolSteps(setup, accounts[provider])),
    ...problem(setup), ...limit, ...next];
}

function keyForm(setup) {
  const form = el("form", { className: "new" }, setup.key, act(setup, "key", "Enregistrer la clé", "Enregistrement…", null, "btn"));
  $("button", form).type = "submit";
  form.onsubmit = (event) => {
    event.preventDefault();
    working(setup, "key", async () => {
      await invoke("save_api_key", { key: setup.key.value });
      setup.key.value = "";
      setup.accounts.openrouter = await invoke("account", { provider: "openrouter" });
      setup.step = 2;
    }, "#part2");
  };
  return [form];
}

function toolSteps(setup, account) {
  const { provider } = setup;
  const line = ([title, help], ok, ...actions) => el("li", {}, el("span", {}, el("strong", { textContent: title }), el("small", { textContent: help })),
    ...(ok ? [el("span", { className: "ok", textContent: "✓ Fait" })] : actions));
  const signIn = act(setup, "connect", "Me connecter", "En attente du navigateur…", () => connect(setup));
  signIn.disabled ||= !account.installed;
  const steps = el("ul", { className: "todo" },
    line(TOOLS[provider], account.installed, act(setup, "install", "Installer pour moi", "Installation, une minute ou deux…", () => working(setup, "install", async () => {
      await invoke("install_ai", { provider });
      setup.accounts[provider] = await invoke("account", { provider });
      if (hasBrain(setup)) setup.step = 2;
    }, () => (setup.step === 2 ? "#part2" : "[data-do=connect]")))),
    line(["Vous connecter", "Votre navigateur s'ouvre. Jargonoth ne voit jamais votre mot de passe."], account.installed && account.connected, signIn,
      ...(setup.busy === "connect" ? [el("button", { className: "btn quiet", type: "button", textContent: "Annuler", onclick: () => invoke("cancel_connect") })] : [])));
  if (hasBrain(setup)) return [steps];
  const manual = el("details", { className: "more", open: !!setup.problem || !!setup.manual }, el("summary", { textContent: "Je préfère le faire moi-même" }),
    el("p", { textContent: navigator.userAgent.includes("Mac") ? "Ouvrez le Terminal et collez :" : "Ouvrez PowerShell et collez :" }),
    ...(account.installed ? [] : [copyBox(account.install_line)]), copyBox(account.login_line), recheck(setup));
  manual.ontoggle = () => { setup.manual = manual.open; };
  return [steps, manual];
}

const connect = (setup) => working(setup, "connect", async () => {
  const { provider } = setup;
  // « Annuler » : rien n'a changé.
  if (!await invoke("connect_ai", { provider })) return;
  setup.accounts[provider] = await invoke("account", { provider });
  setup.failure = null;
  setup.step = 2;
}, () => (setup.step === 2 ? "#part2" : "[data-do=connect]"));

/** Enregistre l'IA choisie. `fit` : remplace un modèle que ce compte ChatGPT ne propose pas. */
async function adopt({ provider }, fit = false) {
  const settings = await invoke("ai_settings");
  const models = { ...settings[provider] };
  if (fit && provider === "codex") {
    const offered = await invoke("ai_models", { provider }).catch(() => null);
    const has = (id) => offered.models.some((m) => m.id === id);
    if (offered?.models.length) for (const role of ["card", "detection"]) {
      if (!has(models[role])) models[role] = [...offered[`tested_${role}`], ...offered.tested_detection].find(has) ?? offered.models[0].id;
    }
  }
  await invoke("save_ai", { provider, models, codexInCodir: settings.codex_in_codir });
}

const tryWord = (setup) => working(setup, "try", async () => {
  const { provider } = setup;
  setup.failure = null;
  try {
    await adopt(setup, true);
    const category = { id: "", name: "", description: "", instructions: "", dig: false, confidential: false };
    setup.trial = await invoke("try_category", { category, said: t(FIRST_SENTENCE).replace(/[[\]]/g, "") });
    state.signed = { provider, connected: true };
  } catch (error) {
    setup.accounts[provider] = await invoke("account", { provider });
    setup.failure = { out: !setup.accounts[provider].connected, text: String(error) };
  }
}, "#part2");

function tryBody(setup) {
  const { provider, failure, trial } = setup;
  const [before, word, after] = t(FIRST_SENTENCE).split(/[[\]]/);
  const sentence = el("p", { className: "sentence" });
  sentence.append(before, el("mark", { textContent: word }), after);
  if (trial) {
    return [sentence, el("div", { role: "status" }, explained(trial.fields)),
      el("label", { className: "field" }, el("span", { textContent: "Que connaissez-vous déjà ?" }),
        el("small", { className: "note", textContent: "Facultatif : il n'expliquera pas ces sujets. Enregistré au fil de la frappe." }), setup.known)];
  }
  const again = act(setup, "try", failure ? "Réessayer" : "Lui donner ce mot", "Il mâche…", () => tryWord(setup));
  if (!failure) return [sentence, el("p", { textContent: t("Un vrai essai avec {} : si l'explication s'affiche, tout est bien branché.", PROVIDERS[provider][0]) }), ...problem(setup), again];
  const back = provider === "openrouter" ? el("button", { className: "btn", type: "button", textContent: "Changer la clé", onclick: () => openPart(setup, 1) })
    : el("button", { className: failure.out ? "btn primary" : "btn", type: "button", textContent: "Me reconnecter", onclick: () => { setup.step = 1; connect(setup); } });
  return [sentence, el("div", { className: "bad", role: "alert" }, el("strong", { textContent: failure.out ? t("{} n'a pas répondu : vous n'êtes plus connecté.", PROVIDERS[provider][0]) : t("{} n'a pas répondu.", PROVIDERS[provider][0]) }),
    failure.out ? "Rien n'est cassé, il suffit de vous reconnecter." : tr(failure.text)),
    el("div", { className: "row" }, ...(failure.out ? [back] : [again, back]))];
}

/** Vers l'accueil, que tout soit prêt ou non : il rappelle ce qui manque. */
async function leaveSetup(setup) {
  if (setup.busy === "connect") invoke("cancel_connect");
  try {
    if (hasBrain(setup)) await adopt(setup);
  } catch (error) { return say(String(error)); }
  welcome();
  state.setup = null;
  await show("demarrer");
}
