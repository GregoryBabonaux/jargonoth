// Page « À propos » : qui a fait Jargonoth, où est le code, comment écrire. Les adresses sont dans
// src/about.rs. Chargé avant le script principal d'admin.html, dont il utilise les fonctions.

async function showAbout() {
  const version = await invoke("version");
  if (!isOpen("apropos")) return;
  const link = (name, label, className = "btn") => el("button", { className, type: "button", textContent: label,
    onclick: () => invoke("open_link", { link: name }).catch((error) => say(String(error))) });
  $("#view").replaceChildren(
    ...pageTitle("À propos", t("Jargonoth {}. Gratuit et open source, sous licence MIT.", version)),
    el("section", { className: "author" },
      el("div", { className: "words" },
        el("h3", { textContent: "Grégory Babonaux" }),
        el("p", { textContent: "CTO et Tech Lead. Jargonoth est mon projet." }),
        el("p", {}, el("strong", { textContent: "Écrivez-moi." }), " Un mot qu'il a mal digéré, une idée, une question, ou l'envie d'en discuter : je serai content de vous lire."),
        el("div", { className: "row" }, link("contact", "Me contacter"), link("linkedin", "Mon LinkedIn"), link("author", "Mon site"))),
      el("div", { className: "mascot", innerHTML: MONSTER })),
    block("Le site de Jargonoth", "La présentation et le téléchargement, à partager autour de vous.",
      el("div", { className: "row" }, link("site", "www.jargonoth.com"))),
    block("Le code est ouvert", "Vous pouvez le lire, l'améliorer, ou signaler ce qui ne marche pas.",
      el("p", { className: "stored", textContent: "github.com/GregoryBabonaux/jargonoth" }),
      el("div", { className: "row" }, link("source", "Voir le code"), link("issues", "Signaler un problème"))));
}
