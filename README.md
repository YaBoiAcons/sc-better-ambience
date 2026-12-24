# Better Ambience

**English** · [Deutsch](README.de.md)

**Your own music for Star Citizen, matched to what you're doing.**

![The Better Ambience window with planets, cities and moons that can each have their own music](docs/screenshot.png)

Better Ambience plays your own music files and changes them with the game: one song for Lorville, another for microTech, a different one for quantum travel or a fight. It runs in the background while you play.

## What it can do

- **Places:** planets, moons, cities and stations in Stanton, Pyro and Nyx, plus every place you visit.
- **Contracts:** music for a type of contract, such as bounty or hauling, or for a single title.
- **Situations:** combat, quantum travel, mining, spacewalks, the main menu and more.
- **Cockpit radio:** your own station while you sit at the controls.
- **Presets:** use a music set that somebody else put together, or share your own.
- **Smooth sound:** songs fade into each other and can all play equally loud.
- **Light:** the player needs only a few megabytes of memory.

The app speaks English, German, French, Spanish and Italian.

## Install

You need Windows 10 or 11 (64-bit) and Star Citizen 5.0 or later.

### Website

The easiest way: open the [Better Ambience website](https://yaboiacons.github.io/sc-ambient-sounds/) and click **Download for Windows**.

### GitHub

Open the [latest release](https://github.com/YaBoiAcons/sc-ambient-sounds/releases/latest) and download one of these files:

- `Better-Ambience-setup.exe` installs the app.
- `Better-Ambience-portable.zip` runs without installing. Unpack it and open `better-ambience.exe`.

Windows may show a blue warning, because the files aren't signed with a paid certificate. Choose **More info**, then **Run anyway**.

### Build it yourself

You need an internet connection, about 15 GB of free space and these free tools:

- [Rust](https://rustup.rs)
- [Node.js](https://nodejs.org) (LTS)
- [Protocol Buffers compiler](https://protobuf.dev/installation/)
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with **Desktop development with C++**

You don't have to get them yourself. The build finds out what is missing and asks before it installs anything.

1. Click **Code > Download ZIP** at the top of this page and unpack the file.
2. Open the unpacked folder, right-click an empty spot and choose **Open in Terminal**.
3. Run this command:

```powershell
powershell -ExecutionPolicy Bypass -File build.ps1
```

The first build takes about ten minutes. You then find the setup file in the `dist` folder.

## Set up

1. **Connect the game.** In Star Citizen, open **Options > Comms, FOIP, VR & Head Tracking** and set **Game Telemetry** to **Yes**. Click **Game Telemetry Passphrase** to copy the passphrase, then paste it in Better Ambience. You only do this once.
2. **Choose your music.** Click a place, a contract type or a situation and add songs or a whole folder. Or open **Presets** and use a finished music set.
3. **Start the player.** Click **Start player**. You can close the window now, an icon stays next to the clock.
4. **Turn off the music in the game,** so you don't hear both.

## Good to know

- Better Ambience contains no music. It plays MP3, FLAC, OGG, WAV, M4A and AAC files from your computer. Streaming services and copy-protected files don't work.
- Combat music starts when you get hit, lose shields, get a missile warning or launch countermeasures. The game doesn't report your own shots or enemies close by.
- The game doesn't say what type a contract has, so the app guesses it from the title and the objective. If it's wrong, create a rule for the title.
- After big game updates, it can take a new version until everything works again.

## Your data

Everything stays on your computer: no account, no ads, no tracking. Better Ambience only reads what the game itself offers to other programs. It never controls the game, changes its files or looks into its memory.

Your settings, the names of visited places and the loudness of your songs are in `%APPDATA%\Better Ambience`. The passphrase is stored there too, encrypted for your Windows account. You can remove the places and the passphrase in the settings, and delete the folder after you uninstall the app.

## Help

Something doesn't work, or you have an idea or a question about your data? [Open an issue](https://github.com/YaBoiAcons/sc-ambient-sounds/issues). Issues are public, so please don't post your passphrase or anything private.

## Legal

This project is unofficial and independent. It is neither endorsed nor supported by Roberts Space Industries or Cloud Imperium Games. Star Citizen is a trademark of Cloud Imperium Games.

Better Ambience is free and uses the official [Star Citizen SDK](https://github.com/cig-oss/starcitizen-sdk). The [licenses](licenses) folder lists the software and fonts it contains.
