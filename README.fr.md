# Better Ambience

[English](README.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · **Français** · [Español](README.es.md)

**De la musique pour Star Citizen, en accord avec ce que vous faites.**

![La fenêtre de Better Ambience avec des situations comme le combat ou les radiations, qui peuvent chacune avoir leur propre musique](docs/screenshot.fr.png)

Better Ambience joue une musique qui colle au jeu, selon le lieu, la mission ou la situation, un combat par exemple. L'application tourne en arrière-plan pendant que vous jouez.

## Ce qu'elle sait faire

- **Lieux :** les planètes, lunes, villes et stations de Stanton, Pyro et Nyx, ainsi que tous les endroits que vous visitez.
- **Contrats :** une musique pour un type de contrat, comme la chasse à la prime ou le fret, ou pour un seul titre.
- **Situations :** combat, voyage quantum, minage, sorties dans l'espace, menu principal et plus encore.
- **Radio du cockpit :** votre propre station dès que vous êtes aux commandes, ou une musique pour un seul vaisseau.
- **Dossier de musique :** des dossiers tout prêts pour chaque lieu, contrat et situation. Le dossier Stanton contient ceux de ses planètes, donc les morceaux de microTech passent aussi pour tout Stanton.
- **Préréglages :** utilisez une sélection musicale préparée par quelqu'un d'autre ou partagez la vôtre.
- **Un son agréable :** les morceaux s'enchaînent en fondu et peuvent tous jouer au même volume.
- **Légère :** le lecteur n'occupe que quelques mégaoctets de mémoire.

L'application est disponible en français, anglais, allemand, espagnol et italien.

## Installation

Il vous faut Windows 10 ou 11 (64 bits) et Star Citizen 5.0 ou une version ultérieure.

### Site web

Le plus simple : ouvrez le [site de Better Ambience](https://yaboiacons.github.io/sc-better-ambience/fr/) et cliquez sur **Télécharger pour Windows**.

### GitHub

Ouvrez la [dernière version](https://github.com/YaBoiAcons/sc-better-ambience/releases/latest) et téléchargez l'un de ces fichiers :

- `Better-Ambience-setup.exe` installe l'application.
- `Better-Ambience-portable.zip` fonctionne sans installation. Décompressez-le et ouvrez `better-ambience.exe`.

### Compiler le code

Prérequis :

- Environ 15 Go d'espace libre et une connexion à Internet
- [Rust](https://rustup.rs)
- [Node.js](https://nodejs.org) (LTS)
- [Compilateur Protocol Buffers](https://protobuf.dev/installation/)
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) avec **Développement de bureau avec C++**

Le script vérifie ces prérequis et installe les outils manquants si vous le souhaitez.

1. Téléchargez le code source avec **Code > Download ZIP** et décompressez-le.
2. Faites un clic droit dans le dossier décompressé et choisissez **Ouvrir dans le Terminal**.
3. Lancez la compilation :

```powershell
powershell -ExecutionPolicy Bypass -File build.ps1
```

La première compilation dure une dizaine de minutes. Vous trouverez ensuite `Better-Ambience-setup.exe` et `Better-Ambience-portable.zip` dans le même dossier.

## Configuration

1. **Connectez le jeu.** Dans Star Citizen, ouvrez **Options > Comms, FOIP, VR & Head Tracking** et réglez **Game Telemetry** sur **Yes**. Cliquez sur **Game Telemetry Passphrase** pour copier la phrase secrète, puis collez-la dans Better Ambience. C'est à faire une seule fois.
2. **Choisissez votre musique.** Cliquez sur un lieu, un type de contrat ou une situation et ajoutez des morceaux ou un dossier entier. Le dossier de musique des options a déjà une place pour chacun. Ou bien ouvrez **Préréglages** et utilisez une sélection toute prête.
3. **Lancez la musique.** Cliquez sur le bouton de lecture en bas. Vous pouvez maintenant fermer la fenêtre, une icône reste à côté de l'horloge.
4. **Coupez la musique du jeu** pour ne pas entendre les deux à la fois.

## Bon à savoir

- Better Ambience ne contient pas de musique. L'application lit les fichiers MP3, FLAC, OGG, WAV, M4A et AAC de votre ordinateur. Les services de streaming et les fichiers protégés contre la copie ne fonctionnent pas.
- La musique de combat démarre quand vous encaissez un tir, perdez des boucliers, recevez une alerte missile ou larguez des contre-mesures. Le jeu ne signale ni vos propres tirs ni les ennemis à proximité.
- Après une grosse mise à jour du jeu, il faut parfois une nouvelle version pour que tout fonctionne à nouveau.
- L'application vous signale les nouvelles versions et les installe en un clic. Vos réglages sont conservés. La version portable vous mène au téléchargement.

## Vos données

Tout reste sur votre ordinateur : pas de compte, pas de publicité, pas de pistage. Better Ambience lit uniquement ce que le jeu met lui-même à la disposition d'autres programmes. L'application ne contrôle jamais le jeu, ne modifie pas ses fichiers et n'accède pas à sa mémoire. Elle ne va sur Internet que pour demander à GitHub s'il existe une nouvelle version, et vous pouvez désactiver cela dans les options.

Vos réglages, les noms des lieux visités et le volume de vos morceaux se trouvent dans `%APPDATA%\Better Ambience`. La phrase secrète y est aussi enregistrée, chiffrée pour votre compte Windows. Vous pouvez supprimer les lieux sous **Lieux → Visités** et la phrase secrète dans les options, et effacer le dossier après avoir désinstallé l'application.

## Aide

Quelque chose ne marche pas, vous avez une idée ou une question sur vos données ? [Ouvrez un ticket](https://github.com/YaBoiAcons/sc-better-ambience/issues), si possible en anglais. Les tickets sont publics, n'y mettez donc ni votre phrase secrète ni rien de privé.

## Licence et mentions légales

Vous pouvez utiliser, modifier et partager librement le code de Better Ambience. Il est disponible sous [licence MIT](LICENSE), qui demande seulement de conserver la mention de copyright.

Les logiciels et les polices d'autres auteurs gardent leurs propres conditions, que vous trouverez dans le dossier [licenses](licenses). L'une d'elles compte pour vos propres versions : le [SDK officiel de Star Citizen](https://github.com/cig-oss/starcitizen-sdk) ne peut être utilisé que pour Star Citizen, et tout ce qui est créé avec lui doit être gratuit et sans publicité. Ses [conditions](licenses/STAR_CITIZEN_SDK_LICENSE.txt) s'appliquent tant que votre version le contient.

Ce projet est non officiel et indépendant. Il n'est ni approuvé ni soutenu par Roberts Space Industries ou Cloud Imperium Games. Star Citizen est une marque de Cloud Imperium Games.
