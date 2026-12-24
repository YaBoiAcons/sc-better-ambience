# Better Ambience

**English** · [Deutsch](README.de.md)

**Your own music for Star Citizen, matched to what you're doing.**

![The Better Ambience window with planets, cities and moons that can each have their own music](docs/screenshot.png)

Star Citizen's music often stays silent or doesn't fit the moment. Better Ambience plays your own music files instead. You choose what you want to hear when you walk through Lorville, land on microTech, start a bounty hunt, get into a fight or travel through space. The music then changes by itself while you play.

## What it can do

- **Places:** planets, moons, cities and stations in Stanton, Pyro and Nyx. Every place you visit is added to the list, so outposts and caves can have their own music too.
- **Contracts:** bounty, rescue, hauling, mining, salvage and more. You can also choose music for a single contract by its title.
- **Situations:** combat, quantum travel, mining, salvage, spacewalks, death, the main menu, loading screens and others.
- **Cockpit radio:** your own station that plays whenever you sit at the controls or at a crew station.
- **Presets:** use a music set that somebody else put together, or share your own.
- **Your order:** if several things happen at once, you decide what matters most. For example, combat music goes before city music.
- **Smooth changes:** songs fade into each other, and a song continues where it stopped when you come back.
- **Even loudness:** if you like, all songs play equally loud, no matter how loud the files are. You decide how loud that is, and combat music can be a bit louder. Both are under **Settings > Playback**.
- **Light:** the player runs quietly in the background and uses only a few megabytes of memory. When you close the window, the music goes on and an icon stays next to the clock. Click it to open the window again, or right-click it to pause, skip a song or quit.
- **Five languages:** English, German, French, Spanish and Italian. The app starts in the language of Windows, and you can change it under **Settings > Language**.

## Install

You need Windows 10 or 11 (64-bit) and Star Citizen 5.0 or later.

1. Open the [latest release](https://github.com/YaBoiAcons/sc-abient-sounds/releases/latest) and download the file that ends with `setup.exe`.
2. Open the file. Windows may show a blue warning, because the file isn't signed with a paid certificate. Choose **More info**, then **Run anyway**.

If you don't want to install anything, download the file that ends with `portable.zip`, unpack it and open `better-ambience.exe`.

## Set up

1. **Connect the game.** When you open Better Ambience for the first time, it asks for your language and then shows you these steps: Start Star Citizen and open **Options > Comms, FOIP, VR & Head Tracking**. Set **Game Telemetry** to **Yes** and click **Game Telemetry Passphrase** to copy the passphrase. Paste it in Better Ambience. You only do this once. If you skip it, you find it later under **Settings > Connection**.
2. **Choose your music.** Click a place, a contract type or a situation, then add single files or a whole folder. Click a folder there to see its songs and listen to any of them.
3. **Start the player.** Click **Start player**. You can close the window now. If you want closing to end everything instead, choose that under **Settings > Window**.
4. **Turn off the music in the game,** so you don't hear both.

Switch on **Start with Windows and wait for the game** if you never want to think about it again. The player then waits in the background and starts with the game.

## Use a preset

A preset assigns the songs of a playlist to places, contracts and situations, so you don't have to do it yourself. It is a small file that contains song titles but no music.

1. Get the songs and put them into one folder. The preset can contain a link to its playlist. Better Ambience doesn't download anything, so please get the songs from a source that allows it.
2. Open **Presets**, choose the preset file and then the folder with the songs. Better Ambience recognises them by their file names and shows you which ones are missing.
3. Click **Use preset** and start the player.

You can share your own music set in the same way: open **Presets > Share your own**, enter a name and the link to your playlist, and save the file.

## Good to know

- Better Ambience plays music files that you have on your computer: MP3, FLAC, OGG, WAV, M4A and AAC. It doesn't contain any music. Spotify, Apple Music and other streaming services don't work, and neither do copy-protected files.
- The game doesn't say what kind of contract you have. Better Ambience guesses it from the title and the current objective. This also works if you play with a German, French, Spanish or Italian community translation. If the guess is wrong, create a rule for the title.
- Combat music starts when you get hit, when your ship loses shields or takes damage, when you get a missile warning and when you launch countermeasures. It also starts when you have arrived and your contract tells you to fight, for example "Neutralize Target". An enemy who is only close by isn't noticed, and neither are your own shots, because the game doesn't report them yet.
- Music for bounty and combat contracts waits for that moment, so you hear your cockpit radio or the music of the place on the way there. You can turn this off for each contract type.
- New places in the game may be missing from the list at first. Visit them once and they appear under **Visited**.
- After big game updates, it can take a new version of Better Ambience until everything works again.

## Your data

Everything stays on your computer. Better Ambience has no account, no ads, no tracking and no server, and it sends your data to nobody.

It reads what the game itself offers to other programs on your computer: where you are, what you're doing and which contract you track. It never controls the game, never changes game files and never looks into the game's memory.

It stores your settings, the names of the places you visited (without date or time), how loud your songs are (without their names) and the passphrase, which is encrypted for your Windows account. You find all of it in `%APPDATA%\Better Ambience`. You can remove the visited places and the passphrase in the settings, and delete the folder after you uninstall the app.

## Build it yourself

You don't trust downloaded programs? Then build your own copy from this page:

1. Click **Code > Download ZIP** at the top of this page and unpack the file.
2. Open the unpacked folder, right-click an empty spot and choose **Open in Terminal**.
3. Run this command:

```powershell
powershell -ExecutionPolicy Bypass -File build.ps1
```

If something is missing on your computer, the command tells you and asks before it installs anything. The first run takes several minutes. You then find the installer in the `dist` folder.

## Help

Something doesn't work, or you have an idea or a question about your data? [Open an issue](https://github.com/YaBoiAcons/sc-abient-sounds/issues). Issues are public, so please don't post your passphrase or anything private.

## Legal

This project is unofficial and independent. It is neither endorsed nor supported by Roberts Space Industries or Cloud Imperium Games. Star Citizen is a trademark of Cloud Imperium Games.

Better Ambience is free and stays free. It uses the official [Star Citizen SDK](https://github.com/cig-oss/starcitizen-sdk). The [licenses](licenses) folder lists the software and fonts it contains.
