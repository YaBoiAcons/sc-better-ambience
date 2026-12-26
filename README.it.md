# Better Ambience

[English](README.md) · [Deutsch](README.de.md) · **Italiano** · [Français](README.fr.md) · [Español](README.es.md)

**Musica per Star Citizen, in sintonia con quello che fai.**

![La finestra di Better Ambience con situazioni come il combattimento o le radiazioni, che possono avere ciascuna la propria musica](docs/screenshot.it.png)

Better Ambience mette la musica adatta al gioco, in base al luogo, alla missione o alla situazione, come un combattimento. Lavora in background mentre giochi.

## Che cosa sa fare

- **Luoghi:** pianeti, lune, città e stazioni di Stanton, Pyro e Nyx, più ogni posto che visiti.
- **Contratti:** musica per un tipo di contratto, come caccia alle taglie o trasporto merci, oppure per un singolo titolo.
- **Situazioni:** combattimento, viaggio quantum, estrazione mineraria, passeggiate spaziali, menu principale e altro ancora.
- **Radio del cockpit:** la tua stazione personale mentre sei ai comandi, oppure musica per una singola nave.
- **Cartella musicale:** cartelle già pronte per ogni luogo, contratto e situazione. La cartella Stanton contiene quelle dei suoi pianeti, quindi i brani di microTech suonano anche per tutto Stanton.
- **Preset:** usa una selezione musicale preparata da qualcun altro o condividi la tua.
- **Suono piacevole:** i brani sfumano l'uno nell'altro e possono suonare tutti allo stesso volume.
- **Leggera:** al lettore bastano pochi megabyte di memoria.

L'app è disponibile in italiano, inglese, tedesco, francese e spagnolo.

## Installazione

Ti servono Windows 10 o 11 (64 bit) e Star Citizen 5.0 o versioni successive.

### Sito web

Il modo più semplice: apri il [sito di Better Ambience](https://yaboiacons.github.io/sc-better-ambience/it/) e fai clic su **Scarica per Windows**.

### GitHub

Apri l'[ultima versione](https://github.com/YaBoiAcons/sc-better-ambience/releases/latest) e scarica uno di questi file:

- `Better-Ambience-setup.exe` installa l'app.
- `Better-Ambience-portable.zip` funziona senza installazione. Estrailo e apri `better-ambience.exe`.

### Compilare il codice

Requisiti:

- Circa 15 GB di spazio libero e una connessione a Internet
- [Rust](https://rustup.rs)
- [Node.js](https://nodejs.org) (LTS)
- [Compilatore Protocol Buffers](https://protobuf.dev/installation/)
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) con **Sviluppo per desktop con C++**

Lo script controlla questi requisiti e, se vuoi, installa gli strumenti mancanti.

1. Scarica il codice sorgente con **Code > Download ZIP** ed estrailo.
2. Fai clic con il tasto destro nella cartella estratta e scegli **Apri nel Terminale**.
3. Avvia la compilazione:

```powershell
powershell -ExecutionPolicy Bypass -File build.ps1
```

La prima compilazione dura circa dieci minuti. Alla fine trovi `Better-Ambience-setup.exe` e `Better-Ambience-portable.zip` nella stessa cartella.

## Configurazione

1. **Collega il gioco.** In Star Citizen apri **Options > Comms, FOIP, VR & Head Tracking** e imposta **Game Telemetry** su **Yes**. Fai clic su **Game Telemetry Passphrase** per copiare la passphrase, poi incollala in Better Ambience. Basta farlo una volta sola.
2. **Scegli la tua musica.** Fai clic su un luogo, un tipo di contratto o una situazione e aggiungi dei brani o un'intera cartella. La cartella musicale nelle opzioni ha già un posto per ognuno. Oppure apri **Preset** e usa una selezione già pronta.
3. **Avvia la musica.** Fai clic sul pulsante di riproduzione in basso. Ora puoi chiudere la finestra, accanto all'orologio resta un'icona.
4. **Disattiva la musica del gioco,** così non le senti entrambe.

## Buono a sapersi

- Better Ambience non contiene musica. Riproduce i file MP3, FLAC, OGG, WAV, M4A e AAC del tuo computer. I servizi di streaming e i file protetti da copia non funzionano.
- La musica di combattimento parte quando subisci un colpo, perdi gli scudi, ricevi un allarme missile o lanci contromisure. Il gioco non segnala i tuoi spari né i nemici nelle vicinanze.
- Dopo i grandi aggiornamenti del gioco può servire una nuova versione perché tutto torni a funzionare.
- L'app ti segnala le nuove versioni e le installa con un clic. Le tue impostazioni restano. La versione portatile ti porta al download.

## I tuoi dati

Tutto resta sul tuo computer: niente account, niente pubblicità, niente tracciamento. Better Ambience legge solo ciò che il gioco stesso mette a disposizione di altri programmi. Non controlla mai il gioco, non ne modifica i file e non accede alla sua memoria. Va su Internet solo per chiedere a GitHub se c'è una nuova versione, e puoi disattivarlo nelle opzioni.

Le tue impostazioni, i nomi dei luoghi visitati e il volume dei tuoi brani si trovano in `%APPDATA%\Better Ambience`. Lì viene salvata anche la passphrase, crittografata per il tuo account Windows. Puoi rimuovere i luoghi in **Luoghi → Visitati** e la passphrase nelle opzioni ed eliminare la cartella dopo aver disinstallato l'app.

## Aiuto

Qualcosa non funziona, hai un'idea o una domanda sui tuoi dati? [Apri una issue](https://github.com/YaBoiAcons/sc-better-ambience/issues), se possibile in inglese. Le issue sono pubbliche, quindi non scrivere la passphrase né altri dati privati.

## Licenza e note legali

Puoi usare, modificare e condividere liberamente il codice di Better Ambience. È disponibile con [licenza MIT](LICENSE), che chiede solo di conservare l'avviso di copyright.

Il software e i font di altri autori mantengono le proprie condizioni, che trovi nella cartella [licenses](licenses). Una è importante per le tue versioni: l'[SDK ufficiale di Star Citizen](https://github.com/cig-oss/starcitizen-sdk) può essere usato solo per Star Citizen, e tutto ciò che viene creato con esso deve essere gratuito e senza pubblicità. Le sue [condizioni](licenses/STAR_CITIZEN_SDK_LICENSE.txt) valgono finché la tua versione lo contiene.

Questo progetto è indipendente e non ufficiale. Non è approvato né supportato da Roberts Space Industries o Cloud Imperium Games. Star Citizen è un marchio di Cloud Imperium Games.
