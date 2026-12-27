// Langue des menus. Le français est écrit dans les pages ; ce fichier donne l'anglais.
// `{}` marque ce qui varie. Sans traduction, le texte français s'affiche.

const ENGLISH = {
  // ---- partout
  "Fermer": "Close", "Rubriques": "Sections", "Annuler": "Cancel", "Enregistrer": "Save", "Ajouter": "Add", "Supprimer": "Delete", "Modifier": "Edit", "Confirmer": "Confirm", "Renommer": "Rename", "Changer": "Change", "Retirer": "Remove",
  "Confirmer la suppression": "Confirm deletion", "Supprimer {}": "Delete {}", "Modifier {}": "Edit {}", "Renommer {}": "Rename {}", "Enregistrement…": "Saving…", "{} sur {}": "{} of {}", "{} Go": "{} GB", "{} Mo": "{} MB",
  "Démarrer": "Start", "Historique": "History", "Entretiens": "Interviews", "Réglages": "Settings",

  // ---- MCP
  "MCP permet à une IA d'utiliser d'autres applications. Ici, il laisse Claude, Codex ou Relais relire vos réunions, vos vidéos et, si vous le voulez, vos entretiens.": "MCP lets an AI use other applications. Here, it lets Claude, Codex or Relais read your meetings, your videos and, if you want, your interviews.",
  "Choisissez ce que l'IA peut lire": "Choose what the AI can read",
  "Ce qu'elle lit part chez elle : Anthropic pour Claude, OpenAI pour Codex. Les paroles des autres participants aussi.": "What it reads is sent to its provider: Anthropic for Claude, OpenAI for Codex. That includes what the other participants said.",
  "Ce que l'IA peut lire": "What the AI can read",
  "Rien": "Nothing",
  "Aucune application ne lit vos données.": "No application reads your data.",
  "Réunions et vidéos": "Meetings and videos",
  "Tout l'historique, passé et à venir, sauf vos entretiens.": "Your whole history, past and future, except your interviews.",
  "Tout, entretiens compris": "Everything, interviews included",
  "Avec vos entretiens passés, votre fiche, vos documents (CV…), les annonces et les dossiers.": "With your past interviews, your profile, your documents (résumé…), job ads and briefs.",
  "Relis mon dernier entretien dans Jargonoth : qu'aurais-je pu mieux répondre ?": "Read my last interview in Jargonoth: what could I have answered better?",
  "Ce que l'IA ne peut pas faire": "What the AI can't do",
  "Elle liste, cherche et lit. C'est tout.": "It lists, searches and reads. That's all.",
  "Elle ne peut rien modifier ni supprimer.": "It can't change or delete anything.",
  "Elle ne voit jamais une écoute confidentielle : elle n'est pas enregistrée.": "It never sees a confidential session: those are not recorded.",
  "L'IA répond que l'accès est fermé ou que les entretiens ne sont pas partagés : changez votre choix à l'étape 1. L'effet est immédiat.": "The AI says access is turned off or interviews are not shared: change your choice in step 1. It takes effect immediately.",
  "Copier": "Copy",
  "Copié": "Copied",
  "Sélectionné": "Selected",
  "Branchez votre application": "Connect your application",
  "À faire une seule fois par application.": "Only needed once per application.",
  "Application à brancher": "Application to connect",
  "Dans le terminal ou l'éditeur.": "In the terminal or the editor.",
  "Ouvrez un terminal et collez cette commande.": "Open a terminal and paste this command.",
  "Ouvrez une nouvelle session de Claude Code. La commande /mcp doit montrer jargonoth comme connecté.": "Open a new Claude Code session. The /mcp command should show jargonoth as connected.",
  "Pour le retirer un jour :": "To remove it later:",
  "Application Claude": "Claude app",
  "L'app de bureau. Ni le site, ni le téléphone.": "The desktop app. Not the website, nor the phone.",
  "Ouvrez ce fichier. Dans l'app Claude, on y arrive par Settings, Developer, Edit Config.": "Open this file. In the Claude app, you reach it through Settings, Developer, Edit Config.",
  "Si le fichier est vide ou ne contient que {}, remplacez tout par ceci.": "If the file is empty or only contains {}, replace everything with this.",
  "S'il contient déjà « mcpServers », ajoutez seulement ceci juste après l'accolade qui le suit. Si un autre serveur vient ensuite, gardez la virgule de la fin ; sinon, retirez-la.": "If it already contains “mcpServers”, only add this right after the brace that follows it. If another server comes next, keep the final comma; otherwise, remove it.",
  "Quittez complètement l'app Claude, puis rouvrez-la.": "Quit the Claude app completely, then reopen it.",
  "L'app, le terminal et l'éditeur : un seul réglage pour les trois.": "The app, the terminal and the editor: one setting for all three.",
  "Ouvrez ce fichier, ou créez-le.": "Open this file, or create it.",
  "Collez ceci à la fin, puis enregistrez.": "Paste this at the end, then save.",
  "Redémarrez Codex. La commande /mcp doit montrer jargonoth.": "Restart Codex. The /mcp command should show jargonoth.",
  "Rien à faire si Claude Code est déjà branché.": "Nothing to do if Claude Code is already connected.",
  "Dans Relais, ouvrez Réglages, Serveurs MCP, puis cliquez sur « Serveur ».": "In Relais, open Settings, MCP servers, then click “Server”.",
  "Donnez-lui le nom jargonoth et gardez le transport « stdio ».": "Name it jargonoth and keep the “stdio” transport.",
  "Commande :": "Command:",
  "Arguments :": "Arguments:",
  "Portée : choisissez « Claude Code », puis ajoutez. Pour les discussions menées par Codex, branchez aussi Codex.": "Scope: choose “Claude Code”, then add. For discussions run by Codex, connect Codex too.",
  "Ouvrez une nouvelle discussion.": "Open a new discussion.",
  "Autre application": "Another application",
  "Toute app qui accepte un serveur MCP local.": "Any app that accepts a local MCP server.",
  "Transport : stdio. Commande :": "Transport: stdio. Command:",
  "Demandez": "Ask",
  "Jargonoth n'a pas besoin d'être ouvert. Par exemple :": "Jargonoth doesn't need to be open. For example:",
  "Résume ma dernière réunion dans Jargonoth et liste les décisions.": "Sum up my last meeting in Jargonoth and list the decisions.",
  "Cherche dans Jargonoth quand on a parlé du budget.": "Search Jargonoth for when we talked about the budget.",
  "Quels termes Jargonoth m'a-t-il expliqués cette semaine ? Fais-m'en une fiche.": "Which terms did Jargonoth explain to me this week? Make me a study sheet.",
  "Si ça ne marche pas": "If it doesn't work",
  "Les causes les plus courantes.": "The most common causes.",
  "jargonoth n'apparaît pas : fermez complètement l'application branchée, puis rouvrez-la.": "jargonoth doesn't show up: quit the connected application completely, then reopen it.",
  "Après une mise à jour de Jargonoth, redémarrez l'application branchée.": "After updating Jargonoth, restart the connected application.",
  "Jargonoth a changé de dossier : refaites l'étape 2.": "Jargonoth moved to another folder: do step 2 again.",

  // ---- parcours
  "Votre nom": "Your name", "Enregistrer le nom": "Save name", "Nom enregistré.": "Name saved.", "‹ Entretiens": "‹ Interviews", "Supprimer ce parcours": "Delete this background",
  "Déposez ce qui parle de vous. La fiche qui en sort est la seule chose que Jargonoth saura de vous pendant un entretien.": "Add whatever describes you. The profile it produces is the only thing Jargonoth will know about you during an interview.",
  "{} caractères": "{} characters", "Aucun document pour l'instant.": "No documents yet.",
  "Seul le texte de chaque document est gardé, sur cet ordinateur. Le fichier d'origine n'est pas copié.": "Only the text of each document is kept, on this computer. The original file is not copied.",
  "Ajouter des fichiers": "Add files", "https://… adresse d'un article que vous avez écrit": "https://… link to an article you wrote", "Ajouter la page": "Add page", "Lecture de la page…": "Reading the page…",
  "Titre de ces notes": "Title for these notes", "Collez ici un texte : notes, bilan de projet, lettre…": "Paste some text here: notes, a project review, a letter…", "Ajouter ce texte": "Add this text", "Ajout…": "Adding…", "Coller un texte": "Paste text",
  "Vos documents": "Your documents", "CV en PDF ou Word, articles de blog, notes. Plus ils contiennent de faits et de chiffres, plus les réponses seront précises.": "Résumé in PDF or Word, blog posts, notes. The more facts and figures they contain, the more precise the answers will be.",
  "La fiche apparaîtra ici. Vous pouvez aussi l'écrire vous-même.": "Your profile will appear here. You can also write it yourself.",
  "Rédigée automatiquement à partir de vos documents. Relisez chaque ligne et corrigez. Dans la dernière section, écrivez votre réponse après les deux-points (« - Préavis : 3 mois ») : une ligne laissée sans réponse donnera une phrase à trous pendant l'entretien. Puis enregistrez.": "Written automatically from your documents. Read every line and correct it. In the last section, write your answer after the colon (“- Notice period: 3 months”): a line left blank will give you a sentence with gaps during the interview. Then save.",
  "Rédiger à nouveau": "Write again", "Rédiger la fiche": "Write the profile", "Enregistrer la fiche": "Save profile", "Fiche enregistrée": "Profile saved", "Fiche enregistrée.": "Profile saved.", "Rédaction en cours, une minute environ…": "Writing, about a minute…", "Votre fiche": "Your profile",
  "Tout ce qui est écrit ici pourra vous être soufflé comme un fait. Dans la dernière section, complétez chaque ligne après deux-points, par exemple « - Prétentions salariales : 75 k€ ».": "Anything written here may be suggested to you as a fact. In the last section, complete each line after the colon, for example “- Salary expectations: €75k”.",

  // ---- entretiens
  "dossier prêt": "brief ready", "à préparer": "to prepare", "fiche prête": "profile ready", "fiche à rédiger avant votre premier entretien": "profile to write before your first interview",
  "Jargonoth compare l'annonce à votre parcours, prépare un dossier, puis vous souffle des réponses pendant la visio.": "Jargonoth compares the job ad with your background, prepares a brief, then suggests answers during the call.",
  "Ajouter mon parcours": "Add my background", "D'abord, votre parcours": "First, your background",
  "À partir de votre CV et de vos notes, Jargonoth prépare une fiche que vous relisez. Il s'en sert pour vous souffler des réponses.": "From your résumé and notes, Jargonoth prepares a profile for you to check. It uses it to suggest answers.",
  "Poste, entreprise": "Position, company", "Titre du nouvel entretien": "Title of the new interview", "Parcours du nouvel entretien": "Background for the new interview", "pour {}": "for {}", "Créer l'entretien": "Create interview",
  "Votre parcours": "Your background", "Votre CV et la fiche dont Jargonoth se sert pour répondre.": "Your résumé and the profile Jargonoth uses to answer.", "Vos entretiens": "Your interviews", "Un par poste, avec son annonce et son dossier.": "One per position, with its job ad and brief.",
  "Supprimer cet entretien": "Delete this interview", "Entretien préparé pour {}.": "Interview prepared for {}.", "Le parcours utilisé pour cet entretien a été supprimé.": "The background used for this interview has been deleted.", " Il manque sa fiche : ": " The profile is missing: ", "rédigez-la d'abord": "write it first",
  "Collez ici la fiche de poste ou l'annonce.": "Paste the job description or ad here.", "https://… adresse de l'annonce": "https://… link to the job ad", "Importer l'annonce": "Import the ad", "Enregistrer la fiche de poste": "Save job description", "Fiche de poste enregistrée.": "Job description saved.", "La fiche de poste": "The job description",
  "Le texte complet de l'annonce : missions, profil recherché, contexte de l'entreprise.": "The full text of the ad: responsibilities, requirements, company background.",
  "Le dossier apparaîtra ici : ce qu'ils cherchent, vos atouts, les écarts, les questions probables.": "The brief will appear here: what they want, your strengths, the gaps, likely questions.",
  "Préparé automatiquement à partir de votre fiche et de l'annonce. Relisez, corrigez ce qui ne vous ressemble pas, puis enregistrez.": "Prepared automatically from your profile and the ad. Read it, fix anything that doesn't sound like you, then save.",
  "Préparer à nouveau": "Prepare again", "Préparer le dossier": "Prepare the brief", "Enregistrer le dossier": "Save brief", "Dossier enregistré": "Brief saved", "Dossier enregistré.": "Brief saved.", "Préparation en cours, une minute environ…": "Preparing, about a minute…", "Le dossier d'entretien": "The interview brief",
  "Ce que ce poste demande, mis en regard de votre fiche. Jargonoth s'en sert pour orienter ses réponses.": "What this position asks for, set against your profile. Jargonoth uses it to shape its answers.",
  "Une réponse à lire": "An answer to read out", "Jargonoth rédige ce que vous pouvez dire, en quelques phrases.": "Jargonoth writes what you could say, in a few sentences.", "Une anti-sèche": "A cheat sheet", "Jargonoth affiche les notions à aborder, chacune avec sa définition. Vous formulez la réponse avec vos mots.": "Jargonoth shows the points to cover, each with its definition. You put the answer in your own words.",
  "Lancer l'écoute": "Start listening", "Lancement…": "Starting…", "Le jour de l'entretien": "On the day",
  "Jargonoth s'ouvre dans une petite fenêtre au-dessus de la visio et écoute ce que dit votre interlocuteur. Certains recruteurs interdisent ce type d'aide : à vous d'en juger.": "Jargonoth opens in a small window on top of the call and listens to what the other person says. Some recruiters forbid this kind of help: that's your call.",
  "Ce que Jargonoth affiche": "What Jargonoth shows", "Lui montrer aussi mon écran (code partagé, documents)": "Let it see my screen too (shared code, documents)",
  "Ctrl+Alt+S passe de la réponse à l'anti-sèche pendant l'entretien, Ctrl+Alt+H masque la fenêtre, Ctrl+Alt+Q la ferme. Votre fiche, le dossier et ce qui est dit sont envoyés au modèle pour répondre.": "Ctrl+Alt+S switches between answer and cheat sheet during the interview, Ctrl+Alt+H hides the window, Ctrl+Alt+Q closes it. Your profile, the brief and what is said are sent to the model to produce answers.",

  // ---- réglages
  "Réglages illisibles, valeurs par défaut utilisées. {}": "Settings can't be read, default values are used. {}",
  "Avec votre abonnement Claude. Le choix conseillé.": "With your Claude subscription. The recommended choice.", "Avec votre abonnement ChatGPT.": "With your ChatGPT subscription.", "Payant à l'usage, avec une clé. Des centaines de modèles.": "Pay as you go, with a key. Hundreds of models.",
  "Je maîtrise la gestion de projet et Excel. Je connais mal la finance et le vocabulaire des développeurs.": "I'm good at project management and Excel. I don't know much about finance or developer vocabulary.", "Ce que vous connaissez ou non": "What you know and don't know", "Ce que vous connaissez déjà": "What you already know",
  "En réunion et devant une vidéo, Jargonoth n'expliquera pas ce que vous maîtrisez. Dites aussi ce que vous connaissez mal. Enregistré au fil de la frappe.": "In meetings and videos, Jargonoth won't explain what you already master. Also say what you don't know well. Saved as you type.",
  "Vos choix s'appliquent dès la prochaine écoute.": "Your choices apply from the next session.",
  "Dans quelles langues ?": "Which languages?", "Écoutez une réunion ou une vidéo en anglais, et lisez les explications en français, ou l'inverse.": "Listen to a meeting or video in French and read the explanations in English, or the other way round.",
  "Ce que vous écoutez": "What you listen to", "Français": "French", "Le plus fiable si tout est en français.": "Most reliable if everything is in French.", "Anglais": "English", "Le plus fiable si tout est en anglais.": "Most reliable if everything is in English.", "Automatique": "Automatic", "Si vous alternez. Une phrase très courte peut être mal reconnue.": "If you switch between them. A very short sentence may be misrecognised.",
  "Votre modèle de transcription est spécialisé en français. Choisissez plutôt « Turbo » plus bas, dans « Où le son devient-il du texte ? ».": "Your transcription model is specialised in French. Pick “Turbo” instead, below, under “Where does sound become text?”.",
  "Les explications": "Explanations", "En français": "In French", "Même si la réunion est en anglais.": "Even if the meeting is in English.", "En anglais": "In English", "Même si la réunion est en français.": "Even if the meeting is in French.", "L'application": "The app", "Les menus, et les fiches préparées pour vos entretiens.": "Menus, and the profiles prepared for your interviews.",
  "Quelle IA vous explique les choses ?": "Which AI explains things to you?", "Pour les réunions et les vidéos. En entretien, la question et votre fiche partent chez Claude et, si vous avez une clé, chez OpenRouter en même temps.": "For meetings and videos. In interviews, the question and your profile go to Claude and, if you have a key, to OpenRouter at the same time.",
  "Où le son devient-il du texte ?": "Where does sound become text?", "Jargonoth transcrit ce qu'il entend avant de l'expliquer.": "Jargonoth transcribes what it hears before explaining it.", "Qui voit la fenêtre d'explications ?": "Who can see the explanations window?", "Quand vous partagez ou capturez votre écran pendant une écoute.": "When you share or capture your screen during a session.",
  "Où sont vos données ?": "Where is your data?", "Votre parcours, vos entretiens et l'historique de vos écoutes restent sur cet ordinateur, dans ce dossier.": "Your background, interviews and session history stay on this computer, in this folder.", "Réglage enregistré.": "Setting saved.",
  "Visibilité de la fenêtre d'explications": "Visibility of the explanations window", "Vous seul": "Only you", "Pas garanti sur Mac : partagez une fenêtre plutôt que tout l'écran.": "Not guaranteed on Mac: share a window rather than the whole screen.", "Elle n'apparaît ni dans un partage d'écran, ni dans une capture.": "It appears neither in screen sharing nor in screenshots.", "Tout le monde": "Everyone", "Pour en faire une capture ou une démonstration. Pensez à revenir à « Vous seul » avant une réunion.": "For a screenshot or a demo. Remember to go back to “Only you” before a meeting.",
  "Fournisseur des explications": "Explanations provider", "Pour écrire les explications": "To write explanations", "Pour repérer quoi expliquer, en automatique": "To spot what to explain, in automatic mode", "Inconnu de ce fournisseur": "Unknown to this provider", "Vérifié avec cette app": "Checked with this app", "Jamais vérifié avec cette app : essayez-le avant une vraie réunion": "Never checked with this app: try it before a real meeting", "Lecture de la liste des modèles…": "Reading the list of models…",
  "Voir un exemple d'explication": "See a sample explanation", "Jargonoth réfléchit…": "Jargonoth is thinking…", "Quelqu'un dit : ": "Someone says: ", "Je propose un index partiel sur les commandes non payées, ça évite de toucher au reste.": "I suggest a partial index on unpaid orders, so we don't touch the rest.", "Explication en {}, repérage en {}.": "Explained in {}, spotted in {}.",
  "Utiliser aussi Codex pour les contenus confidentiels : leur texte partira chez OpenAI. Sinon, Claude s'en charge.": "Also use Codex for confidential content: its text will go to OpenAI. Otherwise, Claude handles it.", "Les contenus confidentiels ne passent jamais par OpenRouter : Claude s'en charge.": "Confidential content never goes through OpenRouter: Claude handles it.",
  "Nouvelle clé": "New key", "Clé OpenRouter": "OpenRouter key", "Enregistrer la clé": "Save key", "Clé enregistrée sur cet ordinateur.": "Key saved on this computer.", "Choisir les modèles": "Choose models", "Remplacer la clé OpenRouter": "Replace the OpenRouter key", "Ajouter une clé OpenRouter": "Add an OpenRouter key", "Liste des modèles indisponible : {}": "List of models unavailable: {}",
  "Où l'audio est transcrit": "Where audio is transcribed", "Sur cet ordinateur": "On this computer", "Gratuit, et le son ne sort pas de chez vous.": "Free, and the sound never leaves your computer.", "Payant, le son est envoyé en ligne. Pas de contenu confidentiel avec ce choix.": "Paid, the sound is sent online. No confidential content with this choice.",
  "{}, utilisé": "{}, in use", "Utiliser": "Use", "Modèle choisi.": "Model selected.", "Aucun modèle installé": "No model installed", ", lourd": ", heavy", "Télécharger": "Download", "auteur/modele": "author/model", "Dépôt Hugging Face": "Hugging Face repository", "Chercher": "Search", "Recherche…": "Searching…", "Autres modèles à télécharger": "Other models to download", "Prendre un modèle sur Hugging Face": "Get a model from Hugging Face", "Pour les connaisseurs : modèles Whisper multilingues au format ggml seulement.": "For experts: multilingual Whisper models in ggml format only.",
  "Turbo (recommandé)": "Turbo (recommended)", "Léger": "Light", "Spécialisé français": "Specialised in French",
  "Téléchargement : {}": "Download: {}", "Vérification…": "Checking…", "Téléchargement terminé.": "Download complete.", "Installation : {}": "Installing: {}", "transcription": "transcription",
  "De quoi transformer le son en texte : {} à télécharger, une seule fois": "What's needed to turn sound into text: {} to download, once", ". Sans carte NVIDIA, elle sera lente : OpenRouter est l'autre choix, dans Réglages": ". Without an NVIDIA card it will be slow: OpenRouter is the other option, in Settings", "Installer": "Install", "Encore une étape avant de commencer": "One more step before you start", "Ceci manque sur cet ordinateur.": "This is missing from this computer.",

  // ---- types de contenu
  "Réunion technique": "Technical meeting", "Comprendre et challenger une équipe": "Understand and challenge a team", "Réunion stratégique": "Strategy meeting", "Suivre les décisions et leurs enjeux": "Follow decisions and what's at stake", "Vidéo ou conférence": "Video or talk", "YouTube, podcast, cours en ligne": "YouTube, podcast, online course",
  "Si on ajoute l'export comptable, il faudra un avenant, et la recette glisse de deux semaines.": "If we add the accounting export we'll need a change order, and UAT slips by two weeks.",
  "Recette = phase où le client vérifie que le produit livré correspond à sa commande, avant de l'accepter.": "UAT = user acceptance testing: the phase where the client checks that the product matches what was ordered, before accepting it.",
  "Tant qu'elle n'est pas finie, la mise en service attend, et souvent le paiement aussi.": "Until it's done, the launch waits, and often the payment too.", "Peut-on livrer l'export plus tard, pour garder la date prévue ?": "Could we deliver the export later, to keep the planned date?", "Le client crée dix vraies factures avec le logiciel et compare le résultat avec sa comptabilité.": "The client creates ten real invoices with the software and compares the result with their books.",
  "Vous pourriez demander": "You could ask", "Par exemple": "For example", "Décision prise": "Decision made", "Rien à expliquer dans cette phrase : Jargonoth n'afficherait rien.": "Nothing to explain in this sentence: Jargonoth would show nothing.",
  "« {} » est supprimé.": "“{}” has been deleted.", "« {} » est enregistré.": "“{}” has been saved.", "« {} » est ajouté.": "“{}” has been added.", "Formation Docker, point avec Inès…": "Docker training, catch-up with Ines…",
  "Confidentiel : choisissez la transcription sur cet ordinateur dans Réglages": "Confidential: choose transcription on this computer in Settings", "Confidentiel : rien n'est enregistré": "Confidential: nothing is recorded", "Ajouter un type de contenu": "Add a content type", "Rétablir la liste d'origine": "Restore the original list", "Liste d'origine rétablie. Ce que vous avez ajouté est conservé.": "Original list restored. What you added has been kept.", "Confirmer : vos modifications seront perdues": "Confirm: your changes will be lost",
  "en ligne": "online", "sur cet ordinateur": "on this computer", "Ce que Jargonoth affichera": "What Jargonoth will show", "Dans une petite fenêtre, par-dessus la visio ou la vidéo, quand vous cliquez sur « Expliquer », ou de lui-même si vous activez les explications automatiques.": "In a small window on top of the call or video, when you click “Explain”, or by itself if you turn on automatic explanations.", "Explications par {}, son transcrit {}. ": "Explanations by {}, sound transcribed {}. ",
  "Pour qu'il n'explique pas ce que vous savez déjà, ": "So it doesn't explain what you already know, ", "dites-lui ce que vous connaissez": "tell it what you know", "Qu'allez-vous écouter ?": "What are you going to listen to?", "Cliquez : Jargonoth écoute aussitôt le son de l'ordinateur et vous explique ce qui vous échappe.": "Click: Jargonoth immediately listens to your computer's sound and explains what you're missing.",
  "Titre ": "Title ", "facultatif, pour retrouver cette écoute dans l'historique": "optional, to find this session in the history", "Vous passez un entretien ?": "Got an interview?", "Ici, Jargonoth ne vous explique rien : il vous souffle des réponses, à partir de votre parcours.": "Here Jargonoth explains nothing: it suggests answers, based on your background.", "Préparer un entretien": "Prepare an interview",
  "Point client": "Client update", "Suivi de projet du jeudi": "Thursday project follow-up", "Je suis chef de projet, pas développeur. Explique surtout les délais, le budget et le contrat.": "I'm a project manager, not a developer. Focus on deadlines, budget and the contract.",
  "Pourrez-vous prendre la parole ?": "Will you be able to speak?", "Cela change la fin de chaque explication. Regardez la carte d'exemple.": "This changes how each explanation ends. Look at the sample card.", "Oui, je participe": "Yes, I'm taking part", "L'explication finit par une question que vous pouvez poser.": "The explanation ends with a question you can ask.", "Non, j'écoute seulement": "No, I'm only listening", "Vidéo, cours : elle finit par un exemple concret.": "Video, course: it ends with a concrete example.",
  "Les échanges sont-ils confidentiels ?": "Is it confidential?", "Si oui, rien n'est enregistré et le son reste sur cet ordinateur. Seul le texte part chez l'IA qui explique, jamais chez OpenRouter.": "If so, nothing is recorded and the sound stays on this computer. Only the text goes to the AI that explains, never to OpenRouter.", "Oui, contenu confidentiel": "Yes, confidential content",
  "Voir l'explication": "See the explanation", "Exemple tout prêt. Changez la phrase ou vos consignes, puis cliquez pour voir la vraie explication.": "Ready-made example. Change the sentence or your instructions, then click to see the real explanation.", "Vous avez changé quelque chose : cliquez à nouveau pour voir la différence.": "You changed something: click again to see the difference.", "Cliquez pour voir la vraie explication, avec votre phrase et vos consignes.": "Click to see the real explanation, with your sentence and your instructions.",
  "Obtenu en {}.": "Done in {}.", "En mode automatique, il aurait repéré : {}.": "In automatic mode, it would have spotted: {}.", "En mode automatique, il n'aurait rien signalé ici.": "In automatic mode, it would have flagged nothing here.",
  "Comment s'appelle ce contenu ?": "What is this content called?", "C'est le nom affiché sur la page Démarrer.": "This is the name shown on the Start page.", "Comment le reconnaître ?": "How will you recognise it?", "Une courte description sous le nom. Facultatif.": "A short description under the name. Optional.", "Que doit savoir Jargonoth ?": "What should Jargonoth know?", "Votre rôle, ce qu'il doit expliquer en priorité, ce qu'il peut laisser de côté. Facultatif.": "Your role, what it should explain first, what it can skip. Optional.", "Confirmer : ce contenu n'est plus confidentiel": "Confirm: this content is no longer confidential",
  "Nouveau type de contenu": "New content type", "Réglez à gauche, voyez à droite ce que Jargonoth affichera.": "Adjust on the left, see on the right what Jargonoth will show.", "Quand quelqu'un dit…": "When someone says…", "…Jargonoth affiche": "…Jargonoth shows",

  // ---- historique
  "moins d'une minute": "less than a minute", "Titre de l'écoute": "Session title", "Rien n'a été expliqué": "Nothing was explained", " et {} de plus": " and {} more", "Retrouvez ce que Jargonoth vous a expliqué. Tout reste sur cet ordinateur. Les contenus confidentiels n'y sont pas : rien n'en est enregistré.": "Find what Jargonoth explained to you. Everything stays on this computer. Confidential content isn't here: none of it is recorded.",
  "Aucune écoute pour l'instant. Jargonoth a faim.": "No sessions yet. Jargonoth is hungry.", "Démarrer une écoute": "Start a session", "Réponse proposée": "Suggested answer", "Tout ce qui a été entendu": "Everything that was heard", "Rien n'a été expliqué pendant cette écoute.": "Nothing was explained during this session.", "Aller à": "Go to", "Sans titre": "Untitled", "‹ Historique": "‹ History", "Supprimer cette écoute": "Delete this session", "Écoute supprimée.": "Session deleted.",
  "Revoir ce passage": "Watch this part again", "Ouvrir la vidéo": "Open the video", "Changer l'adresse": "Change the link", "Ajouter l'adresse de la vidéo YouTube": "Add the YouTube video link", "Adresse de la vidéo": "Video link",
  "Les passages seront retrouvés à peu près, comme si la vidéo avait démarré avec l'écoute. Si elle avait déjà commencé, collez l'adresse avec sa minute (« Copier l'URL de la vidéo à partir de cet instant »).": "Passages will be found approximately, as if the video had started with the session. If it was already playing, paste the link with its time (“Copy video URL at current time”).",

  // ---- petite fenêtre
  "Démarrage…": "Starting…", "En attente d'une question.": "Waiting for a question.", "↓ Dernière explication": "↓ Latest explanation", "Expliquer ce qui vient d'être dit": "Explain what was just said", "Terminer": "Finish", "Rien entendu pour l'instant.": "Nothing heard yet.", "D'abord": "First", "Ensuite": "Then",
  "Expliquer automatiquement ce que je ne connais sans doute pas": "Automatically explain what I probably don't know", "Toute la réunion sera envoyée à {}. Cliquez encore pour accepter.": "The whole meeting will be sent to {}. Click again to accept.", "Je connais déjà": "I know this", "Explication en cours…": "Explaining…", "écoute l'ordinateur": "listening to the computer",
  "réponse ou anti-sèche": "answer or cheat sheet", "expliquer ce qui vient d'être dit": "explain what was just said", "masquer": "hide", "effacer": "clear", "quitter": "quit", "J'écoute. Un mot, un chiffre ou un raisonnement vous échappe ? Cliquez sur « Expliquer ce qui vient d'être dit ».": "Listening. Missed a word, a figure or a line of reasoning? Click “Explain what was just said”.", "Au clavier : {} expliquer, {} masquer cette fenêtre.": "Keyboard: {} explain, {} hide this window.",
  "anti-sèche": "cheat sheet", "réponse": "answer", "Transcription refusée : crédits OpenRouter insuffisants. Aucune suggestion ne sortira.": "Transcription refused: not enough OpenRouter credit. No suggestions will appear.", "Transcription en échec : {}": "Transcription failed: {}", "reprise par {}": "taken over by {}", "affiché {} s après la fin de la question": "shown {} s after the question ended", "Carte en préparation…": "Preparing a card…", "carte affichée {} s après la demande": "card shown {} s after the request", "Aperçu hors application": "Preview outside the app",
};

/** Messages venus de l'application (Rust), reconnus un par un. Les détails techniques rares restent en français. */
const MESSAGES = {
  "À l'écoute : {}": "Listening: {}", "Lecture de {}": "Playing {}", "Écoute : {}": "Session: {}", "Contexte : {}": "Context: {}", "Écoute terminée": "Session finished", "Arrêt : {}": "Stopped: {}", "Arrêt imprévu. {}": "Stopped unexpectedly. {}", "Chargement de la transcription locale…": "Loading local transcription…",
  "{} s par phrase, machine trop lente pour transcrire en local": "{} s per sentence, this computer is too slow to transcribe locally", "Les explications automatiques ne répondent plus : {}": "Automatic explanations have stopped responding: {}", "Rien à clarifier dans ce qui vient d'être dit.": "Nothing to clarify in what was just said.", "Carte impossible : {}": "Couldn't make a card: {}", "claude seul": "claude only", "openrouter seul": "openrouter only", "course": "race",
  "Claude introuvable : installer Claude Code et s'y connecter": "Claude not found: install Claude Code and sign in", "Claude Code est installé avec npm : installer sa version native": "Claude Code was installed with npm: install its native version", "Codex introuvable : installer l'app Codex et s'y connecter": "Codex not found: install the Codex app and sign in", "Clé OpenRouter à renseigner": "OpenRouter key needed", "clé OpenRouter absente : la renseigner dans Réglages": "OpenRouter key missing: add it in Settings", "choisir un modèle pour expliquer et un pour repérer": "choose one model to explain and one to spot", "cette clé contient des caractères inattendus": "this key contains unexpected characters",
  "Codex ajoute vos consignes personnelles à chaque explication : {}": "Codex adds your personal instructions to every explanation: {}", "aucune phrase à essayer": "no sentence to try", "pas de réponse à temps": "no answer in time", "pas de réponse du modèle à temps": "no answer from the model in time", "un téléchargement est déjà en cours": "a download is already running", "moteur de transcription": "transcription engine",
  "indiquer un dépôt Hugging Face, par exemple « auteur/modele »": "enter a Hugging Face repository, for example “author/model”", "adresse Hugging Face non reconnue : {}": "Hugging Face address not recognised: {}", "ce fichier n'est pas un modèle Whisper au format ggml": "this file is not a Whisper model in ggml format", "ce modèle ne comprend que l'anglais": "this model only understands English", "ce modèle n'est pas un Whisper multilingue": "this model is not a multilingual Whisper", "dépôt introuvable ou privé : {}": "repository not found or private: {}",
  "aucun modèle Whisper multilingue au format ggml (.bin) dans {}. Les modèles « safetensors », « gguf » ou d'une autre famille ne sont pas pris en charge": "no multilingual Whisper model in ggml format (.bin) in {}. “safetensors”, “gguf” and other kinds of models are not supported", "téléchargement": "download", "téléchargement refusé (HTTP {})": "download refused (HTTP {})", "téléchargement annulé": "download cancelled", "téléchargement interrompu": "download interrupted", "le fichier reçu est abîmé (empreinte différente) : recommencer": "the downloaded file is damaged (checksum mismatch): try again", "ce modèle est utilisé : en choisir un autre d'abord": "this model is in use: choose another one first",
  "transcription locale : {} introuvable, à installer depuis la page Démarrer": "local transcription: {} not found, install it from the Start page", "transcription locale : {} introuvable, à installer avec « brew install whisper.cpp »": "local transcription: {} not found, install it with “brew install whisper.cpp”", "transcription locale : modèle {} introuvable, à choisir dans la page Réglages": "local transcription: model {} not found, choose one in Settings", "la transcription locale ne démarre pas": "local transcription doesn't start", "la transcription locale s'est arrêtée au démarrage ({})": "local transcription stopped at startup ({})", "la transcription locale ne répond pas correctement (HTTP {})": "local transcription is not responding properly (HTTP {})", "aucun périphérique de sortie par défaut": "no default audio output device", "la capture audio s'est arrêtée": "audio capture has stopped",
  "écoute confidentielle : le son partirait chez OpenRouter. Choisir la transcription sur cet ordinateur dans Réglages": "confidential session: the sound would go to OpenRouter. Choose transcription on this computer in Settings",
  "Donnez un nom à ce type de contenu.": "Give this content type a name.", "Le nom dépasse {} caractères.": "The name is longer than {} characters.", "Les consignes dépassent {} caractères.": "The instructions are longer than {} characters.", "Un type de contenu s'appelle déjà « {} ».": "A content type is already called “{}”.", "Ce type de contenu n'existe plus.": "This content type no longer exists.",
  "ce n'est pas l'adresse d'une vidéo YouTube": "this is not a YouTube video link", "ouverture du navigateur": "opening the browser",
  "le nom du profil est vide": "the name is empty", "le titre de la session est vide": "the interview title is empty", "fichier illisible": "unreadable file", "le texte est trop court": "the text is too short", "format .doc non géré : enregistrer le document en .docx ou en PDF": ".doc format not supported: save the document as .docx or PDF", "format .{} non géré (PDF, Word .docx, texte, Markdown, HTML)": ".{} format not supported (PDF, Word .docx, text, Markdown, HTML)", "aucun texte lisible dans {} (PDF scanné ?)": "no readable text in {} (scanned PDF?)", "PDF illisible : {}": "unreadable PDF: {}", "fichier Word illisible": "unreadable Word file", "adresse invalide : elle doit commencer par https:// ou http://": "invalid address: it must start with https:// or http://", "téléchargement de {}": "download of {}", "{} a répondu HTTP {}": "{} answered HTTP {}", "presque aucun texte trouvé sur {} (page générée par JavaScript ?)": "almost no text found on {} (page generated by JavaScript?)",
  "ajoutez au moins un document (CV, article…) avant de générer la fiche": "add at least one document (résumé, article…) before writing the profile", "le profil n'a pas encore de fiche : la générer d'abord": "there is no profile yet: write it first", "le profil « {} » n'a pas encore de fiche : la générer dans l'administration": "“{}” has no profile yet: write it in Interviews", "la fiche de poste est vide": "the job description is empty", "la génération a dépassé {} s": "writing took longer than {} s", "réponse sans les sections attendues": "the answer lacks the expected sections",
  "lecture de {}": "reading {}", "écriture de {}": "writing {}", "création de {}": "creating {}", "suppression de {}": "deleting {}", "modification de {}": "editing {}", "analyse de {}": "parsing {}", "lancement de {}": "starting {}",
};

let english = false;
const locale = () => (english ? "en-GB" : "fr-FR");

/** Texte de l'app dans la langue choisie, `values` à la place des `{}`. */
function t(text, ...values) {
  const known = english ? ENGLISH[text] ?? text : text;
  return values.length ? known.split("{}").reduce((out, part, i) => out + values[i - 1] + part) : known;
}

const PATTERNS = Object.entries(MESSAGES).filter(([french]) => french.includes("{}")).map(([french, translated]) => [
  new RegExp(`^${french.split("{}").map((part) => part.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join("(.+?)")}$`, "s"), translated]);

/** Message de l'application : reconnu en entier, puis morceau par morceau (« cause : détail »). */
function tr(message) {
  if (!english || !message) return message;
  const whole = MESSAGES[message] ?? ENGLISH[message];
  if (whole) return whole;
  for (const [pattern, translated] of PATTERNS) {
    const values = pattern.exec(message)?.slice(1).map(tr);
    if (values) return translated.split("{}").reduce((out, part, i) => out + values[i - 1] + part);
  }
  const cut = message.indexOf(" : ");
  return cut > 0 ? `${tr(message.slice(0, cut))}: ${tr(message.slice(cut + 3))}` : message;
}

/** Choisit la langue et traduit ce qui est déjà écrit dans la page. */
function speak(language) {
  english = language === "en";
  document.documentElement.lang = english ? "en" : "fr";
  if (!english) return;
  for (const node of document.querySelectorAll("[aria-label]")) node.ariaLabel = t(node.ariaLabel);
  const texts = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (texts.nextNode()) {
    const { data } = texts.currentNode;
    if (ENGLISH[data.trim()]) texts.currentNode.data = data.replace(data.trim(), () => ENGLISH[data.trim()]);
  }
}
