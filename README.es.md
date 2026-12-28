# Better Ambience

[English](README.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Français](README.fr.md) · **Español**

**Música para Star Citizen que acompaña lo que haces.**

![La ventana de Better Ambience con situaciones como el combate o la radiación, que pueden tener cada una su propia música](docs/screenshot.es.png)

Better Ambience pone música que va con el juego, según el lugar, la misión o la situación, como un combate. Funciona en segundo plano mientras juegas.

## Qué puede hacer

- **Lugares:** planetas, lunas, ciudades y estaciones de Stanton, Pyro y Nyx, además de cualquier sitio que visites.
- **Contratos:** música para un tipo de contrato, como caza de recompensas o transporte de carga, o para un solo título.
- **Situaciones:** combate, salto cuántico, minería, paseos espaciales, el menú principal y más.
- **Radio de la cabina:** tu propia emisora mientras estás a los mandos, o música para una sola nave.
- **Carpeta de música:** carpetas ya preparadas para cada lugar, contrato y situación. La carpeta Stanton contiene las de sus planetas, así que las canciones de microTech también suenan para todo Stanton.
- **Preajustes:** usa una selección de música que haya preparado otra persona o comparte la tuya.
- **Sonido agradable:** las canciones se funden unas con otras y pueden sonar todas al mismo volumen.
- **Ligera:** el reproductor solo necesita unos pocos megabytes de memoria.

La aplicación está disponible en español, inglés, alemán, francés e italiano.

## Instalación

Necesitas Windows 10 u 11 (64 bits) y Star Citizen 5.0 o posterior.

### Sitio web

Lo más fácil: abre el [sitio web de Better Ambience](https://yaboiacons.github.io/sc-better-ambience/es/) y haz clic en **Descargar para Windows**.

### GitHub

Abre la [última versión](https://github.com/YaBoiAcons/sc-better-ambience/releases/latest) y descarga uno de estos archivos:

- `Better-Ambience-setup.exe` instala la aplicación.
- `Better-Ambience-portable.zip` funciona sin instalar nada. Descomprímelo y abre `better-ambience.exe`.

### Compilar por tu cuenta

Requisitos:

- Unos 15 GB de espacio libre y conexión a Internet
- [Rust](https://rustup.rs)
- [Node.js](https://nodejs.org) (LTS)
- [Compilador de Protocol Buffers](https://protobuf.dev/installation/)
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) con **Desarrollo de escritorio con C++**

El script comprueba estos requisitos y, si quieres, instala las herramientas que falten.

1. Descarga el código fuente con **Code > Download ZIP** y descomprímelo.
2. Haz clic con el botón derecho en la carpeta descomprimida y elige **Abrir en Terminal**.
3. Inicia la compilación:

```powershell
powershell -ExecutionPolicy Bypass -File build.ps1
```

La primera compilación tarda unos diez minutos. Después encontrarás `Better-Ambience-setup.exe` y `Better-Ambience-portable.zip` en la misma carpeta.

## Configuración

1. **Conecta el juego.** En Star Citizen, abre **Options > Comms, FOIP, VR & Head Tracking** y pon **Game Telemetry** en **Yes**. Haz clic en **Game Telemetry Passphrase** para copiar la frase de contraseña y pégala en Better Ambience. Solo tienes que hacerlo una vez.
2. **Elige tu música.** Haz clic en un lugar, un tipo de contrato o una situación y añade canciones o una carpeta entera. La carpeta de música de las opciones ya tiene un sitio para cada uno. También puedes abrir **Preajustes** y usar una selección ya preparada.
3. **Inicia el juego.** La música empieza sola. Puedes cerrar la ventana: la música sigue sonando y queda un icono junto al reloj.
4. **Quita la música del juego** para no oír las dos a la vez.

## Conviene saber

- Better Ambience no contiene música. Reproduce archivos MP3, FLAC, OGG, WAV, M4A y AAC de tu ordenador. Los servicios de streaming y los archivos con protección anticopia no funcionan.
- La música de combate empieza cuando recibes un impacto, pierdes escudos, salta una alerta de misil o lanzas contramedidas. El juego no informa de tus propios disparos ni de los enemigos cercanos.
- Tras una actualización grande del juego, puede hacer falta una versión nueva para que todo vuelva a funcionar.
- La aplicación te avisa de las versiones nuevas y las instala con un clic. Tus ajustes se conservan. La versión portátil te lleva a la descarga.

## Tus datos

Todo se queda en tu ordenador: sin cuentas, sin anuncios y sin rastreo. Better Ambience solo lee lo que el propio juego pone a disposición de otros programas. Nunca controla el juego, no cambia sus archivos ni accede a su memoria. Solo se conecta a Internet para preguntar a GitHub por versiones nuevas, y puedes desactivarlo en las opciones.

Tus ajustes, los nombres de los lugares visitados y el volumen de tus canciones están en `%APPDATA%\Better Ambience`. Allí se guarda también la frase de contraseña, cifrada para tu cuenta de Windows. Puedes borrar los lugares en **Lugares → Visitados** y la frase de contraseña en Opciones, y eliminar la carpeta después de desinstalar la aplicación.

## Ayuda

¿Algo no funciona, tienes una idea o alguna pregunta sobre tus datos? [Abre una incidencia](https://github.com/YaBoiAcons/sc-better-ambience/issues), si puede ser en inglés. Las incidencias son públicas, así que no pongas tu frase de contraseña ni nada privado.

## Licencia y aspectos legales

Puedes usar, modificar y compartir libremente el código de Better Ambience. Está disponible con la [licencia MIT](LICENSE), que solo pide conservar el aviso de copyright.

El software y las tipografías de otros autores mantienen sus propias condiciones, que encontrarás en la carpeta [licenses](licenses). Una de ellas es importante para tus propias versiones: el [SDK oficial de Star Citizen](https://github.com/cig-oss/starcitizen-sdk) solo puede usarse para Star Citizen, y todo lo que se cree con él debe ser gratuito y sin anuncios. Sus [condiciones](licenses/STAR_CITIZEN_SDK_LICENSE.txt) se aplican mientras tu versión lo contenga.

Este proyecto es independiente y no oficial. No cuenta con el respaldo ni el apoyo de Roberts Space Industries ni de Cloud Imperium Games. Star Citizen es una marca de Cloud Imperium Games.
