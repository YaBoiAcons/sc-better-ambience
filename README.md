# Better Ambience

**English** · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Français](README.fr.md) · [Español](README.es.md)

**Music for Star Citizen that fits what you're doing.**

![The Better Ambience window with situations such as combat or radiation that can each have their own music](docs/screenshot.png)

Better Ambience plays music that fits the game, for example for locations, missions or situations such as combat. It runs in the background while you play.

## What it can do

- **Places:** planets, moons, cities and stations in Stanton, Pyro and Nyx, plus every place you visit.
- **Contracts:** music for a type of contract, such as bounty or hauling, or for a single title.
- **Situations:** combat, quantum travel, mining, spacewalks, the main menu and more.
- **Cockpit radio:** your own station while you sit at the controls, or music for a single ship.
- **Music folder:** ready-made folders for every place, contract and situation. The Stanton folder contains those of its planets, so songs for microTech also play for all of Stanton.
- **Presets:** use a music set that somebody else put together, or share your own.
- **Smooth sound:** songs fade into each other and can all play equally loud.
- **Light:** the player needs only a few megabytes of memory.

The app speaks English, German, French, Spanish and Italian.

## Install

You need Windows 10 or 11 (64-bit) and Star Citizen 5.0 or later.

### Website

The easiest way: open the [Better Ambience website](https://yaboiacons.github.io/sc-better-ambience/) and click **Download for Windows**.

### GitHub

Open the [latest release](https://github.com/YaBoiAcons/sc-better-ambience/releases/latest) and download one of these files:

- `Better-Ambience-setup.exe` installs the app.
- `Better-Ambience-portable.zip` runs without installing. Unpack it and open `better-ambience.exe`.

### Build it yourself

Requirements:

- About 15 GB of free space and an internet connection
- [Rust](https://rustup.rs)
- [Node.js](https://nodejs.org) (LTS)
- [Protocol Buffers compiler](https://protobuf.dev/installation/)
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with **Desktop development with C++**

The build script checks these requirements and installs missing tools on request.

1. Download the source code with **Code > Download ZIP** and unpack it.
2. Right-click in the unpacked folder and choose **Open in Terminal**.
3. Start the build:

```powershell
powershell -ExecutionPolicy Bypass -File build.ps1
```

The first build takes about ten minutes. `Better-Ambience-setup.exe` and `Better-Ambience-portable.zip` are then in the same folder.

## Set up

1. **Connect the game.** In Star Citizen, open **Options > Comms, FOIP, VR & Head Tracking** and set **Game Telemetry** to **Yes**. Click **Game Telemetry Passphrase** to copy the passphrase, then paste it in Better Ambience. You only do this once.
2. **Choose your music.** Click a place, a contract type or a situation and add songs or a whole folder. The music folder in the settings already has a place for each of them. Or open **Presets** and use a finished music set.
3. **Start the game.** The music starts by itself. You can close the window, the music goes on and an icon stays next to the clock.
4. **Turn off the music in the game,** so you don't hear both.

## Good to know

- Better Ambience contains no music. It plays MP3, FLAC, OGG, WAV, M4A and AAC files from your computer. Streaming services and copy-protected files don't work.
- Combat music starts when you get hit, lose shields, get a missile warning or launch countermeasures. The game doesn't report your own shots or enemies close by.
- After big game updates, it can take a new version until everything works again.
- The app tells you about new versions and installs them with one click. Your settings stay. The portable version shows you the download instead.

## Your data

Everything stays on your computer: no account, no ads, no tracking. Better Ambience only reads what the game itself offers to other programs. It never controls the game, changes its files or looks into its memory. It only goes online to ask GitHub for new versions, which you can turn off in the settings.

Your settings, the names of visited places and the loudness of your songs are in `%APPDATA%\Better Ambience`. The passphrase is stored there too, encrypted for your Windows account. You can remove the places under **Places → Visited** and the passphrase in the settings, and delete the folder after you uninstall the app.

## Help

Something doesn't work, or you have an idea or a question about your data? [Open an issue](https://github.com/YaBoiAcons/sc-better-ambience/issues). Issues are public, so please don't post your passphrase or anything private.

## License and legal

You may use, change and share the code of Better Ambience as you like. It is available under the [MIT License](LICENSE), which only asks you to keep the copyright notice.

Software and fonts by others keep their own terms, which you find in the [licenses](licenses) folder. One of them matters for your own versions: the official [Star Citizen SDK](https://github.com/cig-oss/starcitizen-sdk) may only be used for Star Citizen, and everything built with it must be free of charge and without ads. Its [terms](licenses/STAR_CITIZEN_SDK_LICENSE.txt) apply as long as your version contains it.

This project is unofficial and independent. It is neither endorsed nor supported by Roberts Space Industries or Cloud Imperium Games. Star Citizen is a trademark of Cloud Imperium Games.
