# Better Ambience

[English](README.md) · **Deutsch**

**Deine eigene Musik für Star Citizen, passend zu dem, was du gerade machst.**

![Das Fenster von Better Ambience mit Planeten, Städten und Monden, die jeweils eigene Musik haben können](docs/screenshot.de.png)

Better Ambience spielt deine eigenen Musikdateien und wechselt sie passend zum Spiel: ein Song für Lorville, ein anderer für microTech, wieder ein anderer für Quantum Travel oder den Kampf. Beim Spielen läuft es im Hintergrund.

## Das kann es

- **Orte:** Planeten, Monde, Städte und Stationen in Stanton, Pyro und Nyx, dazu jeder Ort, den du besuchst.
- **Aufträge:** Musik für eine Auftragsart, zum Beispiel Kopfgeld oder Fracht, oder für einen einzelnen Titel.
- **Situationen:** Kampf, Quantum Travel, Mining, Weltraumspaziergänge, Hauptmenü und mehr.
- **Cockpit-Radio:** Dein eigener Sender, wenn du am Steuer sitzt.
- **Presets:** Nutze eine Musikauswahl, die jemand anderes zusammengestellt hat, oder teile deine eigene.
- **Weicher Klang:** Songs blenden ineinander über und laufen auf Wunsch alle gleich laut.
- **Sparsam:** Der Player braucht nur wenige Megabyte Speicher.

Die App spricht Deutsch, Englisch, Französisch, Spanisch und Italienisch.

## Installieren

Du brauchst Windows 10 oder 11 (64 Bit) und Star Citizen ab Version 5.0.

### Webseite

Der einfachste Weg: Öffne die [Webseite von Better Ambience](https://yaboiacons.github.io/sc-ambient-sounds/de/) und klicke auf **Für Windows herunterladen**.

### GitHub

Öffne die [neueste Version](https://github.com/YaBoiAcons/sc-ambient-sounds/releases/latest) und lade eine dieser Dateien herunter:

- `Better-Ambience-setup.exe` installiert die App.
- `Better-Ambience-portable.zip` läuft ohne Installation. Entpacke sie und öffne `better-ambience.exe`.

Windows zeigt eventuell eine blaue Warnung, weil die Dateien nicht mit einem kostenpflichtigen Zertifikat signiert sind. Wähle **Weitere Informationen** und dann **Trotzdem ausführen**.

### Selbst bauen

Du brauchst eine Internetverbindung, etwa 15 GB freien Platz und diese kostenlosen Werkzeuge:

- [Rust](https://rustup.rs)
- [Node.js](https://nodejs.org) (LTS)
- [Protocol Buffers Compiler](https://protobuf.dev/installation/)
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) mit **Desktopentwicklung mit C++**

Du musst sie nicht selbst besorgen. Der Bau erkennt, was fehlt, und fragt, bevor er etwas installiert.

1. Klicke oben auf dieser Seite auf **Code > Download ZIP** und entpacke die Datei.
2. Öffne den entpackten Ordner, klicke mit rechts auf eine freie Stelle und wähle **In Terminal öffnen**.
3. Führe diesen Befehl aus:

```powershell
powershell -ExecutionPolicy Bypass -File build.ps1
```

Der erste Bau dauert etwa zehn Minuten. Danach findest du die Setup-Datei im Ordner `dist`.

## Einrichten

1. **Spiel verbinden.** Öffne in Star Citizen **Options > Comms, FOIP, VR & Head Tracking** und stelle **Game Telemetry** auf **Yes**. Klicke auf **Game Telemetry Passphrase**, um die Passphrase zu kopieren, und füge sie in Better Ambience ein. Das machst du nur einmal.
2. **Musik auswählen.** Klicke auf einen Ort, eine Auftragsart oder eine Situation und füge Songs oder einen ganzen Ordner hinzu. Oder öffne **Presets** und nutze eine fertige Musikauswahl.
3. **Player starten.** Klicke auf **Player starten**. Das Fenster kannst du jetzt schließen, ein Symbol bleibt neben der Uhr.
4. **Musik im Spiel ausschalten,** damit du nicht beides hörst.

## Gut zu wissen

- Better Ambience enthält keine Musik. Es spielt MP3, FLAC, OGG, WAV, M4A und AAC von deinem Computer. Streamingdienste und kopiergeschützte Dateien funktionieren nicht.
- Kampfmusik beginnt, wenn du getroffen wirst, Schilde verlierst, eine Raketenwarnung bekommst oder Täuschkörper abwirfst. Deine eigenen Schüsse und Gegner in der Nähe meldet das Spiel nicht.
- Das Spiel verrät nicht, welche Art von Auftrag du hast. Die App errät sie aus Titel und Ziel. Liegt sie falsch, lege eine Regel für den Titel an.
- Nach großen Spiel-Updates kann es eine neue Version brauchen, bis alles wieder funktioniert.

## Deine Daten

Alles bleibt auf deinem Computer: kein Konto, keine Werbung, kein Tracking. Better Ambience liest nur, was das Spiel selbst anderen Programmen anbietet. Es steuert das Spiel nie, ändert keine Spieldateien und schaut nicht in seinen Speicher.

Deine Einstellungen, die Namen besuchter Orte und die Lautstärke deiner Songs liegen in `%APPDATA%\Better Ambience`. Dort liegt auch die Passphrase, verschlüsselt für dein Windows-Konto. Die Orte und die Passphrase kannst du in den Optionen entfernen, und den Ordner kannst du nach dem Deinstallieren löschen.

## Hilfe

Etwas funktioniert nicht, oder du hast eine Idee oder eine Frage zu deinen Daten? [Öffne ein Issue](https://github.com/YaBoiAcons/sc-ambient-sounds/issues), gerne auf Deutsch. Issues sind öffentlich, schreibe also bitte keine Passphrase und nichts Privates hinein.

## Rechtliches

Dieses Projekt ist inoffiziell und unabhängig. Es wird von Roberts Space Industries und Cloud Imperium Games weder empfohlen noch unterstützt. Star Citizen ist eine Marke von Cloud Imperium Games.

Better Ambience ist kostenlos und nutzt das offizielle [Star Citizen SDK](https://github.com/cig-oss/starcitizen-sdk). Im Ordner [licenses](licenses) steht, welche Software und Schriften enthalten sind.
