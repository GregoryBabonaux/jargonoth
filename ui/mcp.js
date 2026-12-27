// Page MCP : laisser une autre IA lire les écoutes passées, et comment la brancher. Chargé avant le
// script principal d'admin.html, dont il utilise les fonctions (el, invoke, say, pageTitle).

/** Texte à recopier tel quel ailleurs. */
function copyBox(text) {
  const code = el("pre", { tabIndex: 0 });
  code.append(text);
  const button = el("button", { className: "btn small", type: "button", textContent: "Copier" });
  let back = null;
  button.onclick = async () => {
    let done = "Copié";
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      getSelection().selectAllChildren(code);
      done = "Sélectionné";
    }
    button.textContent = t(done);
    clearTimeout(back);
    back = setTimeout(() => { button.textContent = t("Copier"); }, 2000);
  };
  return el("div", { className: "copy" }, code, button);
}

/** Pour chaque application : son nom, ce qu'elle couvre, et les gestes pour la brancher. */
function clients(program) {
  const mac = navigator.userAgent.includes("Mac");
  const quoted = `"${program}"`;
  const step = (text, ...content) => el("li", {}, el("p", { textContent: text }), ...content);
  return {
    code: ["Claude Code", "Dans le terminal ou l'éditeur.", [
      step("Ouvrez un terminal et collez cette commande.", copyBox(`claude mcp add --scope user jargonoth -- ${quoted} mcp`)),
      step("Ouvrez une nouvelle session de Claude Code. La commande /mcp doit montrer jargonoth comme connecté."),
      el("li", { className: "later" }, el("p", { textContent: "Pour le retirer un jour :" }), copyBox("claude mcp remove --scope user jargonoth")),
    ]],
    desktop: ["Application Claude", "L'app de bureau. Ni le site, ni le téléphone.", [
      step("Ouvrez ce fichier. Dans l'app Claude, on y arrive par Settings, Developer, Edit Config.", copyBox(mac ? "~/Library/Application Support/Claude/claude_desktop_config.json" : "%APPDATA%\\Claude\\claude_desktop_config.json")),
      step("Si le fichier est vide ou ne contient que {}, remplacez tout par ceci.", copyBox(JSON.stringify({ mcpServers: { jargonoth: { command: program, args: ["mcp"] } } }, null, 2))),
      step("S'il contient déjà « mcpServers », ajoutez seulement ceci juste après l'accolade qui le suit. Si un autre serveur vient ensuite, gardez la virgule de la fin ; sinon, retirez-la.", copyBox(`"jargonoth": ${JSON.stringify({ command: program, args: ["mcp"] })},`)),
      step("Quittez complètement l'app Claude, puis rouvrez-la."),
    ]],
    codex: ["Codex", "L'app, le terminal et l'éditeur : un seul réglage pour les trois.", [
      step("Ouvrez ce fichier, ou créez-le.", copyBox(mac ? "~/.codex/config.toml" : "%USERPROFILE%\\.codex\\config.toml")),
      // Une chaîne JSON est aussi une chaîne TOML.
      step("Collez ceci à la fin, puis enregistrez.", copyBox(`[mcp_servers.jargonoth]\ncommand = ${JSON.stringify(program)}\nargs = ["mcp"]`)),
      step("Redémarrez Codex. La commande /mcp doit montrer jargonoth."),
    ]],
    relais: ["Relais", "Rien à faire si Claude Code est déjà branché.", [
      step("Dans Relais, ouvrez Réglages, Serveurs MCP, puis cliquez sur « Serveur »."),
      step("Donnez-lui le nom jargonoth et gardez le transport « stdio »."),
      step("Commande :", copyBox(program)),
      step("Arguments :", copyBox("mcp")),
      step("Portée : choisissez « Claude Code », puis ajoutez. Pour les discussions menées par Codex, branchez aussi Codex."),
      step("Ouvrez une nouvelle discussion."),
    ]],
    other: ["Autre application", "Toute app qui accepte un serveur MCP local.", [
      step("Transport : stdio. Commande :", copyBox(program)),
      step("Arguments :", copyBox("mcp")),
    ]],
  };
}

async function showMcp() {
  const { access: now, program } = await invoke("mcp_access");
  if (!isOpen("mcp")) return;
  const step = (title, help, ...content) => el("section", { className: "step" },
    el("h3", { textContent: title }), el("p", { textContent: help }), ...content);
  const access = el("div");
  const apps = clients(program);
  const how = el("ol", { className: "how" });
  const open = (id) => how.replaceChildren(...apps[id][2]);
  const list = (...lines) => el("ul", { className: "plain" }, ...lines.map((line) => el("li", { textContent: line })));
  const steps = [
    step("Choisissez ce que l'IA peut lire", "Ce qu'elle lit part chez elle : Anthropic pour Claude, OpenAI pour Codex. Les paroles des autres participants aussi.", access),
    step("Branchez votre application", "À faire une seule fois par application.",
      el("div", { className: "choices", role: "radiogroup", ariaLabel: "Application à brancher" },
        ...Object.entries(apps).map(([id, [name, help]]) => radioCard("client", id, id === "code", name, help, () => open(id)))),
      how),
    step("Demandez", "Jargonoth n'a pas besoin d'être ouvert. Par exemple :",
      list("Résume ma dernière réunion dans Jargonoth et liste les décisions.", "Cherche dans Jargonoth quand on a parlé du budget.", "Quels termes Jargonoth m'a-t-il expliqués cette semaine ? Fais-m'en une fiche.", "Relis mon dernier entretien dans Jargonoth : qu'aurais-je pu mieux répondre ?")),
  ];
  steps.forEach((section, i) => { section.dataset.n = i + 1; });
  open("code");
  $("#view").replaceChildren(
    ...pageTitle("MCP", "MCP permet à une IA d'utiliser d'autres applications. Ici, il laisse Claude, Codex ou Relais relire vos réunions, vos vidéos et, si vous le voulez, vos entretiens."),
    ...steps,
    block("Ce que l'IA ne peut pas faire", "Elle liste, cherche et lit. C'est tout.",
      list("Elle ne peut rien modifier ni supprimer.", "Elle ne voit jamais une écoute confidentielle : elle n'est pas enregistrée.")),
    block("Si ça ne marche pas", "Les causes les plus courantes.",
      list("L'IA répond que l'accès est fermé ou que les entretiens ne sont pas partagés : changez votre choix à l'étape 1. L'effet est immédiat.", "jargonoth n'apparaît pas : fermez complètement l'application branchée, puis rouvrez-la.", "Après une mise à jour de Jargonoth, redémarrez l'application branchée.", "Jargonoth a changé de dossier : refaites l'étape 2.")));
  drawAccess(access, now);
}

function drawAccess(place, now) {
  const pick = (value) => async () => {
    try {
      await invoke("set_mcp_access", { access: value });
      say("Réglage enregistré.", true);
      now = value;
    } catch (error) { say(String(error)); }
    drawAccess(place, now);
  };
  place.replaceChildren(el("div", { className: "choices", role: "radiogroup", ariaLabel: "Ce que l'IA peut lire" },
    ...[
      ["nothing", "Rien", "Aucune application ne lit vos données."],
      ["listenings", "Réunions et vidéos", "Tout l'historique, passé et à venir, sauf vos entretiens."],
      ["everything", "Tout, entretiens compris", "Avec vos entretiens passés, votre fiche, vos documents (CV…), les annonces et les dossiers."],
    ].map(([value, title, help]) => radioCard("access", value, value === now, title, help, pick(value)))));
}
