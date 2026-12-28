# Better Ambience

[English](README.md) · **Deutsch** · [Italiano](README.it.md) · [Français](README.fr.md) · [Español](README.es.md)

**Musik für Star Citizen, passend zu dem, was du gerade machst.**

![Das Fenster von Better Ambience mit Situationen wie Kampf oder Strahlung, die jeweils eigene Musik haben können](docs/screenshot.de.png)

Better Ambience spielt Musik passend zum Spiel, zum Beispiel für Orte, Missionen oder Situationen wie einen Kampf. Beim Spielen läuft es im Hintergrund.

## Das kann es

- **Orte:** Planeten, Monde, Städte und Stationen in Stanton, Pyro und Nyx, dazu jeder Ort, den du besuchst.
- **Aufträge:** Musik für eine Auftragsart, zum Beispiel Kopfgeld oder Fracht, oder für einen einzelnen Titel.
- **Situationen:** Kampf, Quantum Travel, Mining, Weltraumspaziergänge, Hauptmenü und mehr.
- **Cockpit-Radio:** Dein eigener Sender, wenn du am Steuer sitzt, oder Musik für ein einzelnes Schiff.
- **Musikordner:** Fertige Ordner für jeden Ort, jeden Auftrag und jede Situation. Der Ordner Stanton enthält die seiner Planeten, also spielen Songs für microTech auch für ganz Stanton.
- **Presets:** Nutze eine Musikauswahl, die jemand anderes zusammengestellt hat, oder teile deine eigene.
- **Weicher Klang:** Songs blenden ineinander über und laufen auf Wunsch alle gleich laut.
- **Sparsam:** Der Player braucht nur wenige Megabyte Speicher.

Die App spricht Deutsch, Englisch, Französisch, Spanisch und Italienisch.

## Installieren

Du brauchst Windows 10 oder 11 (64 Bit) und Star Citizen ab Version 5.0.

### Webseite

Der einfachste Weg: Öffne die [Webseite von Better Ambience](https://yaboiacons.github.io/sc-better-ambience/de/) und klicke auf **Für Windows herunterladen**.

### GitHub

Öffne die [neueste Version](https://github.com/YaBoiAcons/sc-better-ambience/releases/latest) und lade eine dieser Dateien herunter:

- `Better-Ambience-setup.exe` installiert die App.
- `Better-Ambience-portable.zip` läuft ohne Installation. Entpacke sie und öffne `better-ambience.exe`.

### Selbst bauen

Voraussetzungen:

- Etwa 15 GB freier Speicherplatz und eine Internetverbindung
- [Rust](https://rustup.rs)
- [Node.js](https://nodejs.org) (LTS)
- [Protocol Buffers Compiler](https://protobuf.dev/installation/)
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) mit **Desktopentwicklung mit C++**

Das Build-Skript prüft diese Voraussetzungen und installiert fehlende Werkzeuge auf Wunsch.

1. Lade den Quellcode über **Code > Download ZIP** herunter und entpacke ihn.
2. Klicke mit der rechten Maustaste in den entpackten Ordner und wähle **In Terminal öffnen**.
3. Starte den Build:

```powershell
powershell -ExecutionPolicy Bypass -File build.ps1
```

Der erste Build dauert etwa zehn Minuten. Danach liegen `Better-Ambience-setup.exe` und `Better-Ambience-portable.zip` im selben Ordner.

## Einrichten

1. **Spiel verbinden.** Öffne in Star Citizen **Options > Comms, FOIP, VR & Head Tracking** und stelle **Game Telemetry** auf **Yes**. Klicke auf **Game Telemetry Passphrase**, um die Passphrase zu kopieren, und füge sie in Better Ambience ein. Das machst du nur einmal.
2. **Musik auswählen.** Klicke auf einen Ort, eine Auftragsart oder eine Situation und füge Songs oder einen ganzen Ordner hinzu. Der Musikordner in den Optionen hat für alles schon einen Platz. Oder öffne **Presets** und nutze eine fertige Musikauswahl.
3. **Spiel starten.** Die Musik startet von allein. Das Fenster kannst du schließen, die Musik läuft weiter und ein Symbol bleibt neben der Uhr.
4. **Musik im Spiel ausschalten,** damit du nicht beides hörst.

## Gut zu wissen

- Better Ambience enthält keine Musik. Es spielt MP3, FLAC, OGG, WAV, M4A und AAC von deinem Computer. Streamingdienste und kopiergeschützte Dateien funktionieren nicht.
- Kampfmusik beginnt, wenn du getroffen wirst, Schilde verlierst, eine Raketenwarnung bekommst oder Täuschkörper abwirfst. Deine eigenen Schüsse und Gegner in der Nähe meldet das Spiel nicht.
- Nach großen Spiel-Updates kann es eine neue Version brauchen, bis alles wieder funktioniert.
- Die App meldet neue Versionen und installiert sie mit einem Klick. Deine Einstellungen bleiben. Die portable Version zeigt dir stattdessen den Download.

## Deine Daten

Alles bleibt auf deinem Computer: kein Konto, keine Werbung, kein Tracking. Better Ambience liest nur, was das Spiel selbst anderen Programmen anbietet. Es steuert das Spiel nie, ändert keine Spieldateien und schaut nicht in seinen Speicher. Ins Internet geht es nur, um bei GitHub nach neuen Versionen zu fragen. Das kannst du in den Optionen ausschalten.

Deine Einstellungen, die Namen besuchter Orte und die Lautstärke deiner Songs liegen in `%APPDATA%\Better Ambience`. Dort liegt auch die Passphrase, verschlüsselt für dein Windows-Konto. Die Orte kannst du unter **Orte → Besucht** entfernen und die Passphrase in den Optionen, und den Ordner kannst du nach dem Deinstallieren löschen.

## Hilfe

Etwas funktioniert nicht, oder du hast eine Idee oder eine Frage zu deinen Daten? [Öffne ein Issue](https://github.com/YaBoiAcons/sc-better-ambience/issues), gerne auf Deutsch. Issues sind öffentlich, schreibe also bitte keine Passphrase und nichts Privates hinein.

## Lizenz und Rechtliches

Du darfst den Code von Better Ambience frei nutzen, ändern und weitergeben. Er steht unter der [MIT-Lizenz](LICENSE), die nur verlangt, dass der Urheberhinweis erhalten bleibt.

Für Software und Schriften von anderen gelten deren eigene Bedingungen, die im Ordner [licenses](licenses) stehen. Eine davon ist für eigene Versionen wichtig: Das offizielle [Star Citizen SDK](https://github.com/cig-oss/starcitizen-sdk) darf nur für Star Citizen genutzt werden, und alles, was damit gebaut ist, muss kostenlos und werbefrei sein. Seine [Bedingungen](licenses/STAR_CITIZEN_SDK_LICENSE.txt) gelten, solange deine Version es enthält.

Dieses Projekt ist inoffiziell und unabhängig. Es wird von Roberts Space Industries und Cloud Imperium Games weder empfohlen noch unterstützt. Star Citizen ist eine Marke von Cloud Imperium Games.
