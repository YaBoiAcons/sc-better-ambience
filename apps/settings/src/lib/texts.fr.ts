import type { TextKey } from "./i18n";

// The terms follow the French community translation of the game: "minage", "recyclage",
// "voyage quantum", "immobilisé". \u00a0 is the space that French sets before : ? ! and in « ».
export const fr: Record<TextKey, string> = {
  "quote": "«\u00a0{text}\u00a0»",

  "nav.places": "Lieux",
  "nav.missions": "Missions",
  "nav.situations": "Situations",
  "nav.presets": "Préréglages",
  "nav.settings": "Options",
  "window.minimize": "Réduire",
  "volume": "Volume principal",
  "volume.mute": "Couper le son",
  "volume.unmute": "Rétablir le son",

  "title.places": "Une musique\npar lieu",
  "title.missions": "Une musique\npar contrat",
  "title.situations": "Une musique\npar situation",
  "title.presets": "Préréglages\nmusicaux",
  "title.settings": "Configurer\nBetter Ambience",

  "player.title": "Lecteur en arrière-plan",
  "player.start": "Démarrer le lecteur",
  "player.stop": "Arrêter le lecteur",
  "player.autostart": "Démarrer avec Windows et attendre le jeu",
  "player.off": "Arrêté",
  "player.offHint.tray":
    "Démarrez le lecteur, puis fermez cette fenêtre. La musique suit votre partie.",
  "player.offHint.quit":
    "Démarrez le lecteur et laissez cette fenêtre ouverte ou réduite. La musique suit votre partie.",
  "player.now": "En cours de lecture",
  "player.preview": "Aperçu",
  "player.paused": "En pause",
  "player.nothing": "Pas de musique pour ce moment",
  "player.pause": "Pause",
  "player.resume": "Reprendre",
  "player.next": "Titre suivant",
  "player.previous": "Titre précédent",
  "player.position": "Position dans le titre",
  "player.time": "{position} sur {duration}",

  "output": "Sortie audio",
  "output.default": "Périphérique par défaut de Windows",
  "output.missing": "Non connecté, le périphérique par défaut le remplace",
  "output.settings": "Options de lecture",

  "connection.waiting_for_game": "En attente de Star Citizen",
  "connection.passphrase_missing": "Phrase secrète manquante",
  "connection.connecting": "En attente de la télémétrie du jeu",
  "connection.passphrase_rejected": "Phrase secrète refusée",
  "connection.connected": "Connecté à Star Citizen",

  "problem.unreadable_settings":
    "Le fichier de configuration est illisible. Les derniers réglages valides restent actifs.",
  "problem.no_playable_track": "Aucun fichier de cette scène ne peut être lu.",
  "problem.no_audio_device":
    "Aucun périphérique audio trouvé. Le lecteur continue d'essayer.",
  "problem.unreadable_track":
    "Impossible de lire «\u00a0{name}\u00a0». Le fichier a été ignoré.",

  "failure.settings_unreadable":
    "Le fichier de configuration est endommagé, rien n'a donc été enregistré. Réparez ou supprimez config.json dans %APPDATA%\\Better Ambience.",
  "failure.not_saved":
    "Impossible d'enregistrer les réglages. Vérifiez l'espace disque disponible.",
  "failure.invalid_passphrase":
    "Cela ne ressemble pas à une phrase secrète. Copiez-la dans le jeu avec le bouton «\u00a0Game Telemetry Passphrase\u00a0».",
  "failure.service_missing":
    "Le lecteur en arrière-plan est introuvable. Réinstallez Better Ambience.",
  "failure.service_not_started": "Le lecteur en arrière-plan n'a pas démarré. Réessayez.",
  "failure.autostart_failed": "Windows a refusé la modification. Réessayez.",
  "failure.preset_unreadable":
    "Ce fichier n'est pas un préréglage ou provient d'une version plus récente de Better Ambience.",
  "failure.preset_empty":
    "Il n'y a encore rien à partager. Ajoutez d'abord de la musique à au moins une scène.",
  "failure.preset_not_saved":
    "Impossible d'enregistrer le préréglage à cet endroit. Choisissez un autre dossier.",

  "welcome.title": "Bienvenue dans Better Ambience",
  "welcome.step": "Étape {step} sur {steps}",
  "welcome.languageHint":
    "Choisissez votre langue. Vous pourrez la modifier plus tard dans les options.",
  "welcome.connectHint":
    "Le jeu indique à Better Ambience où vous êtes et ce que vous faites. La configuration ne se fait qu'une fois, maintenant ou plus tard dans les options.",
  "welcome.next": "Suivant",
  "welcome.back": "Retour",
  "welcome.skip": "Passer pour l'instant",
  "welcome.start": "Commencer",

  "connect.banner": "Connectez le jeu une seule fois pour que la musique vous suive.",
  "connect.open": "Connecter le jeu",

  "tab.visited": "Visités",
  "tab.jurisdictions": "Juridictions",
  "tab.categories": "Types de contrat",
  "tab.titles": "Par titre",
  "tab.action": "Action",
  "tab.surroundings": "Environnement",
  "tab.general": "Menu et autres",
  "tab.usePreset": "Utiliser",
  "tab.sharePreset": "Partager",
  "tab.connection": "Connexion",
  "tab.playback": "Lecture",
  "tab.priority": "Priorité",
  "tab.window": "Fenêtre",
  "tab.language": "Langue",
  "tab.about": "À propos",

  "place.system": "Système stellaire",
  "place.planet": "Planète",
  "place.moon": "Lune",
  "place.city": "Zone d'atterrissage",
  "place.station": "Station",
  "place.whole": "Dans tout {name}",
  "places.search": "Rechercher parmi les lieux visités",
  "places.visitedEmpty": "Les lieux apparaissent ici pendant que vous jouez",
  "places.visitedEmptyHint":
    "Chaque lieu que vous visitez rejoint cette liste. Les avant-postes, les grottes et les stations peuvent ainsi avoir leur propre musique.",
  "places.noMatch": "Aucun lieu visité ne correspond à «\u00a0{text}\u00a0».",

  "titles.label": "Texte contenu dans le titre du contrat",
  "titles.placeholder": "Pilot in Distress",
  "titles.add": "Ajouter une règle",
  "titles.empty": "Donnez sa propre musique à un contrat",
  "titles.emptyHint":
    "Saisissez une partie de son titre. La règle s'applique tant que vous suivez un contrat dont le titre contient ce texte.",
  "titles.required": "Saisissez d'abord une partie du titre.",
  "titles.exists": "Il existe déjà une règle pour ce texte.",
  "titles.current": "Contrat suivi\u00a0: {title}",

  "presets.intro":
    "Un préréglage associe des morceaux à des lieux, des contrats et des situations. Ceux que vous possédez sous forme de fichiers sont placés dans les bonnes scènes, les autres sont simplement ignorés.",
  "presets.openFile": "Ouvrir un préréglage",
  "presets.content": "Morceaux\u00a0: {songs} · Scènes\u00a0: {scenes}",
  "presets.step1": "Choisissez votre dossier de musique",
  "presets.step1Hint":
    "Les morceaux sont reconnus à leur nom de fichier. Les sous-dossiers sont pris en compte.",
  "presets.chooseFolder": "Choisir un dossier",
  "presets.found": "Morceaux trouvés\u00a0: {found} sur {songs}",
  "presets.step2": "Appliquez le préréglage",
  "presets.replace": "Retirer d'abord ma musique actuelle de toutes les scènes",
  "presets.apply": "Appliquer",
  "presets.applied": "C'est fait. Le préréglage est utilisé dès que le lecteur fonctionne.",
  "presets.shareIntro":
    "Transformez vos scènes en un petit fichier destiné aux autres joueurs. Il contient les titres des morceaux et les scènes, mais ni musique ni dossiers de votre ordinateur.",
  "presets.name": "Nom",
  "presets.save": "Enregistrer le préréglage",
  "presets.saved": "Préréglage enregistré",

  "card.empty": "Aucune musique",
  "card.one": "1 élément",
  "card.many": "{count} éléments",
  "card.off": "Désactivée",
  "card.playing": "En lecture",
  "card.combatOnly": "en combat",

  "editor.close": "Fermer",
  "editor.music": "Musique",
  "editor.addFiles": "Fichiers",
  "editor.addFolder": "Dossier",
  "editor.remove": "Retirer {name}",
  "editor.empty": "Ajoutez des fichiers audio ou un dossier entier",
  "editor.emptyHint": "Formats pris en charge\u00a0: MP3, FLAC, OGG, WAV, M4A et AAC.",
  "editor.folder": "Dossier, titres\u00a0: {count}",
  "editor.missing": "Introuvable ou rien à lire",
  "editor.playTrack": "Lire {name}",
  "editor.stopTrack": "Arrêter {name}",
  "editor.enabled": "Scène active",
  "editor.shuffle": "Lecture aléatoire",
  "editor.combatOnly": "Attendre le combat",
  "editor.combatOnlyHint":
    "La musique commence quand votre objectif est de combattre ou dès qu'on vous tire dessus. En chemin, vous entendez vos autres musiques.",
  "editor.volume": "Volume",
  "editor.preview": "Écouter",
  "editor.stop": "Arrêter",
  "editor.deleteRule": "Supprimer la règle",

  "mission.bounty": "Chasse à la prime",
  "mission.combat": "Combat",
  "mission.rescue": "Sauvetage",
  "mission.salvage": "Recyclage",
  "mission.mining": "Minage",
  "mission.racing": "Course",
  "mission.delivery": "Livraison",
  "mission.hauling": "Transport de fret",
  "mission.investigation": "Enquête",
  "mission.other": "Autres contrats",
  "activity.mining": "Mode minage",
  "activity.salvage": "Mode recyclage",
  "activity.refueling": "Mode ravitaillement",

  "situation.dead": "Mort",
  "situation.downed": "Immobilisé",
  "situation.combat": "Combat",
  "situation.quantum_travel": "Voyage quantum",
  "situation.cockpit": "Radio du cockpit",
  "situation.any_mission": "N'importe quel contrat",
  "situation.armistice": "Zone d'armistice",
  "situation.eva": "EVA",
  "situation.landed": "Atterri",
  "situation.atmosphere": "Vol atmosphérique",
  "situation.space": "Vol spatial",
  "situation.on_foot": "À pied",
  "situation.main_menu": "Menu principal",
  "situation.loading": "Écran de chargement",
  "situation.anywhere": "Partout ailleurs",

  "hint.place": "Tant que vous êtes dans ce lieu",
  "hint.jurisdiction": "Tant que cette loi s'applique",
  "hint.mission": "Tant que vous suivez un contrat de ce type",
  "hint.mission_title": "Tant que le titre du contrat suivi contient ce texte",
  "hint.activity": "Tant que votre siège est dans ce mode",
  "hint.dead": "De votre mort jusqu'à votre réveil",
  "hint.downed": "Tant que vous êtes à terre et attendez de l'aide",
  "hint.combat":
    "Impacts, alertes missile ou contrat dont l'objectif est de combattre",
  "hint.quantum_travel": "Du départ à l'arrivée",
  "hint.cockpit": "Tant que vous êtes aux commandes ou à un poste d'équipage",
  "hint.any_mission": "Contrats dont le type n'a pas sa propre musique",
  "hint.armistice": "Là où les armes sont interdites",
  "hint.eva": "Dehors, en apesanteur",
  "hint.landed": "Au sol, dans le siège du pilote",
  "hint.atmosphere": "En vol, là où il y a de l'air",
  "hint.space": "En vol dans le vide spatial",
  "hint.on_foot": "Quand vous vous déplacez à pied",
  "hint.main_menu": "Avant d'entrer dans l'univers",
  "hint.loading": "Sans musique propre, celle du menu principal continue",
  "hint.anywhere": "Quand rien d'autre ne correspond",

  "settings.passphrase": "Phrase secrète de la télémétrie",
  "settings.passphraseStored":
    "Une phrase secrète est enregistrée et chiffrée pour votre compte Windows.",
  "settings.passphrasePlaceholder": "Collez la phrase secrète ici",
  "settings.passphraseSave": "Enregistrer",
  "settings.passphraseClear": "Supprimer",
  "settings.passphraseSaved": "Phrase secrète enregistrée",
  "settings.step1":
    "Lancez Star Citizen et ouvrez Options > Comms, FOIP, VR & Head Tracking.",
  "settings.step2": "Faites défiler jusqu'en bas et réglez Game Telemetry sur Yes.",
  "settings.step3":
    "Cliquez sur le bouton Game Telemetry Passphrase pour copier la phrase secrète.",
  "settings.step4":
    "Collez-la ici. Laissez Game Telemetry Actions désactivé, cette option n'est pas nécessaire.",
  "settings.address": "Adresse",
  "settings.addressHint":
    "À modifier uniquement si vous avez changé le port de la télémétrie dans le jeu.",
  "settings.even": "Lire tous les morceaux au même volume",
  "settings.evenHint":
    "Chaque morceau est mesuré une seule fois, à sa première lecture. Vos fichiers restent inchangés.",
  "settings.loudness": "Volume de tous les morceaux",
  "settings.loudness.normal": "Normal",
  "settings.combatBoost": "Musique plus forte au combat",
  "settings.combatBoost.none": "Comme le reste",
  "settings.combatBoostHint":
    "Si le volume général est déjà presque au maximum, il ne reste guère de marge.",
  "settings.decibels": "{value}\u00a0dB",
  "settings.fade": "Fondu enchaîné entre les scènes",
  "settings.seconds": "{value}\u00a0s",
  "settings.onClose": "À la fermeture de cette fenêtre",
  "settings.onClose.tray": "Réduire dans la zone de notification",
  "settings.onClose.trayHint":
    "La musique continue. L'icône se trouve à côté de l'horloge, parfois derrière la petite flèche. Cliquez dessus pour rouvrir cette fenêtre.",
  "settings.onClose.quit": "Quitter complètement",
  "settings.onClose.quitHint": "La musique s'arrête et plus rien ne tourne en arrière-plan.",
  "settings.languageSystem": "Langue de Windows",
  "settings.priorityHint":
    "Si plusieurs situations se produisent en même temps, la plus haute l'emporte.",
  "settings.up": "Monter {name}",
  "settings.down": "Descendre {name}",
  "settings.privacy": "Vos données",
  "settings.privacyText":
    "Tout reste sur cet ordinateur. Better Ambience n'a ni serveur, ni compte, ni pistage. L'application lit uniquement la télémétrie que le jeu met à disposition sur votre propre ordinateur et ne contrôle jamais le jeu.",
  "settings.visited": "Lieux visités enregistrés, sans date ni heure\u00a0: {count}",
  "settings.visitedNone": "Aucun lieu visité n'est enregistré.",
  "settings.visitedClear": "Oublier les lieux visités",
  "settings.legal":
    "Ce projet est non officiel et indépendant. Il n'est ni approuvé ni soutenu par Roberts Space Industries ou Cloud Imperium Games.",
  "settings.version": "Version {version}",

  "group.life": "Mort et immobilisation",
  "group.combat": "Combat",
  "group.travel": "Voyage quantum",
  "group.activity": "Minage, recyclage et ravitaillement",
  "group.cockpit": "Radio du cockpit",
  "group.mission": "Contrats",
  "group.place": "Lieux",
  "group.surroundings": "Environnement",
};
