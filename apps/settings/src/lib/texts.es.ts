import type { TextKey } from "./i18n";

// The terms follow the Spanish community translation of the game: "salto cuántico",
// "reciclado", "repostaje", "en tierra".
export const es: Record<TextKey, string> = {
  "quote": "«{text}»",

  "nav.places": "Lugares",
  "nav.missions": "Misiones",
  "nav.situations": "Situaciones",
  "nav.presets": "Preajustes",
  "nav.settings": "Opciones",
  "window.minimize": "Minimizar",
  "volume": "Volumen general",
  "volume.mute": "Silenciar",
  "volume.unmute": "Activar el sonido",

  "title.places": "Música para\ncada lugar",
  "title.missions": "Música para\ncada contrato",
  "title.situations": "Música para\ncada situación",
  "title.presets": "Preajustes\nmusicales",
  "title.settings": "Configurar\nBetter Ambience",

  "player.title": "Reproductor en segundo plano",
  "player.start": "Iniciar reproductor",
  "player.stop": "Detener reproductor",
  "player.autostart": "Iniciar con Windows y esperar al juego",
  "player.off": "Apagado",
  "player.offHint.tray":
    "Inicia el reproductor y cierra esta ventana. La música seguirá tu partida.",
  "player.offHint.quit":
    "Inicia el reproductor y deja esta ventana abierta o minimizada. La música seguirá tu partida.",
  "player.now": "Sonando ahora",
  "player.preview": "Preescucha",
  "player.paused": "En pausa",
  "player.nothing": "No hay música para este momento",
  "player.pause": "Pausar",
  "player.resume": "Reanudar",
  "player.next": "Pista siguiente",
  "player.previous": "Pista anterior",
  "player.position": "Posición en la pista",
  "player.time": "{position} de {duration}",

  "output": "Salida de audio",
  "output.default": "Dispositivo predeterminado de Windows",
  "output.missing": "No está conectado; mientras tanto suena el predeterminado",
  "output.settings": "Opciones de reproducción",

  "connection.waiting_for_game": "Esperando a Star Citizen",
  "connection.passphrase_missing": "Falta la frase de contraseña",
  "connection.connecting": "Esperando la telemetría del juego",
  "connection.passphrase_rejected": "Frase de contraseña rechazada",
  "connection.connected": "Conectado a Star Citizen",

  "problem.unreadable_settings":
    "No se puede leer el archivo de configuración. Se mantienen los últimos ajustes válidos.",
  "problem.no_playable_track": "No se puede reproducir ningún archivo de esta escena.",
  "problem.no_audio_device":
    "No se ha encontrado ningún dispositivo de audio. El reproductor lo seguirá intentando.",
  "problem.unreadable_track":
    "No se ha podido reproducir «{name}». Se ha omitido el archivo.",

  "failure.settings_unreadable":
    "El archivo de configuración está dañado, así que no se ha guardado nada. Repara o elimina config.json en %APPDATA%\\Better Ambience.",
  "failure.not_saved":
    "No se han podido guardar los ajustes. Comprueba el espacio libre en el disco.",
  "failure.invalid_passphrase":
    "Eso no parece una frase de contraseña. Cópiala en el juego con el botón «Game Telemetry Passphrase».",
  "failure.service_missing":
    "No se encuentra el reproductor en segundo plano. Vuelve a instalar Better Ambience.",
  "failure.service_not_started":
    "El reproductor en segundo plano no se ha iniciado. Inténtalo de nuevo.",
  "failure.autostart_failed": "Windows ha rechazado el cambio. Inténtalo de nuevo.",
  "failure.preset_unreadable":
    "Este archivo no es un preajuste o se creó con una versión más reciente de Better Ambience.",
  "failure.preset_empty":
    "Todavía no hay nada que compartir. Añade primero música al menos a una escena.",
  "failure.preset_not_saved":
    "No se ha podido guardar el preajuste ahí. Elige otra carpeta.",

  "welcome.title": "Te damos la bienvenida a Better Ambience",
  "welcome.step": "Paso {step} de {steps}",
  "welcome.languageHint": "Elige tu idioma. Podrás cambiarlo más adelante en Opciones.",
  "welcome.connectHint":
    "El juego le indica a Better Ambience dónde estás y qué estás haciendo. Solo se configura una vez, ahora o más adelante en Opciones.",
  "welcome.next": "Siguiente",
  "welcome.back": "Atrás",
  "welcome.skip": "Omitir por ahora",
  "welcome.start": "Empezar",

  "connect.banner": "Conecta el juego una sola vez para que la música te siga.",
  "connect.open": "Conectar el juego",

  "tab.visited": "Visitados",
  "tab.jurisdictions": "Jurisdicciones",
  "tab.categories": "Tipos de contrato",
  "tab.titles": "Por título",
  "tab.action": "Acción",
  "tab.surroundings": "Entorno",
  "tab.general": "Menú y otros",
  "tab.usePreset": "Usar un preajuste",
  "tab.sharePreset": "Compartir el tuyo",
  "tab.connection": "Conexión",
  "tab.playback": "Reproducción",
  "tab.priority": "Prioridad",
  "tab.window": "Ventana",
  "tab.language": "Idioma",
  "tab.about": "Acerca de",

  "place.system": "Sistema estelar",
  "place.planet": "Planeta",
  "place.moon": "Luna",
  "place.city": "Zona de aterrizaje",
  "place.station": "Estación",
  "place.whole": "En todo {name}",
  "places.search": "Buscar en los lugares visitados",
  "places.visitedEmpty": "Los lugares aparecerán aquí mientras juegas",
  "places.visitedEmptyHint":
    "Cada lugar que visitas se añade a esta lista. Así, los puestos avanzados, las cuevas y las estaciones también pueden tener su propia música.",
  "places.noMatch": "Ningún lugar visitado coincide con «{text}».",

  "titles.label": "Texto del título del contrato",
  "titles.placeholder": "Pilot in Distress",
  "titles.add": "Añadir regla",
  "titles.empty": "Dale a un contrato su propia música",
  "titles.emptyHint":
    "Escribe una parte de su título. La regla se aplica mientras sigues un contrato cuyo título contiene ese texto.",
  "titles.required": "Escribe primero una parte del título.",
  "titles.exists": "Ya existe una regla para este texto.",
  "titles.current": "Contrato en seguimiento: {title}",

  "presets.intro":
    "Un preajuste asigna canciones a lugares, contratos y situaciones. Las que tengas como archivos irán a las escenas correspondientes y el resto se omitirá.",
  "presets.openFile": "Abrir un preajuste",
  "presets.content": "Canciones: {songs} · Escenas: {scenes}",
  "presets.step1": "Elige tu carpeta de música",
  "presets.step1Hint":
    "Las canciones se reconocen por el nombre del archivo. También se buscan en las subcarpetas.",
  "presets.chooseFolder": "Elegir carpeta",
  "presets.found": "Canciones encontradas: {found} de {songs}",
  "presets.step2": "Aplica el preajuste",
  "presets.replace": "Quitar antes mi música actual de todas las escenas",
  "presets.apply": "Aplicar",
  "presets.applied": "Listo. El preajuste suena en cuanto el reproductor está en marcha.",
  "presets.shareIntro":
    "Convierte tus escenas en un pequeño archivo para otros jugadores. Contiene títulos de canciones y escenas, pero no incluye música ni carpetas de tu ordenador.",
  "presets.name": "Nombre",
  "presets.save": "Guardar preajuste",
  "presets.saved": "Preajuste guardado",

  "card.empty": "Sin música",
  "card.one": "1 elemento",
  "card.many": "{count} elementos",
  "card.off": "Desactivada",
  "card.playing": "Sonando",
  "card.combatOnly": "en combate",

  "editor.close": "Cerrar",
  "editor.music": "Música",
  "editor.addFiles": "Archivos",
  "editor.addFolder": "Carpeta",
  "editor.remove": "Quitar {name}",
  "editor.empty": "Añade archivos de audio o una carpeta entera",
  "editor.emptyHint": "Formatos compatibles: MP3, FLAC, OGG, WAV, M4A y AAC.",
  "editor.folder": "Carpeta, pistas: {count}",
  "editor.missing": "No se encuentra o no hay nada que reproducir",
  "editor.playTrack": "Reproducir {name}",
  "editor.stopTrack": "Detener {name}",
  "editor.enabled": "Escena activa",
  "editor.shuffle": "Reproducción aleatoria",
  "editor.combatOnly": "Esperar al combate",
  "editor.combatOnlyHint":
    "La música empieza cuando tu objetivo es combatir o cuando te disparan. De camino suena el resto de tu música.",
  "editor.volume": "Volumen",
  "editor.preview": "Escuchar",
  "editor.stop": "Detener",
  "editor.deleteRule": "Eliminar regla",

  "mission.bounty": "Caza de recompensas",
  "mission.combat": "Combate",
  "mission.rescue": "Rescate",
  "mission.salvage": "Reciclado",
  "mission.mining": "Minería",
  "mission.racing": "Carreras",
  "mission.delivery": "Entrega",
  "mission.hauling": "Transporte de carga",
  "mission.investigation": "Investigación",
  "mission.other": "Otros contratos",
  "activity.mining": "Modo minería",
  "activity.salvage": "Modo reciclado",
  "activity.refueling": "Modo repostaje",

  "situation.dead": "Muerte",
  "situation.downed": "Incapacitado",
  "situation.combat": "Combate",
  "situation.quantum_travel": "Salto cuántico",
  "situation.cockpit": "Radio de la cabina",
  "situation.any_mission": "Cualquier contrato",
  "situation.armistice": "Zona de armisticio",
  "situation.eva": "EVA",
  "situation.landed": "En tierra",
  "situation.atmosphere": "Vuelo atmosférico",
  "situation.space": "Vuelo espacial",
  "situation.on_foot": "A pie",
  "situation.main_menu": "Menú principal",
  "situation.loading": "Pantalla de carga",
  "situation.anywhere": "En cualquier otro caso",

  "hint.place": "Mientras estás en este lugar",
  "hint.jurisdiction": "Mientras se aplica esta ley",
  "hint.mission": "Mientras sigues un contrato de este tipo",
  "hint.mission_title": "Mientras el título del contrato en seguimiento contiene este texto",
  "hint.activity": "Mientras tu asiento está en este modo",
  "hint.dead": "Desde tu muerte hasta que despiertas",
  "hint.downed": "Mientras estás en el suelo esperando ayuda",
  "hint.combat":
    "Impactos, alertas de misil o un contrato cuyo objetivo es combatir",
  "hint.quantum_travel": "Desde la salida hasta la llegada",
  "hint.cockpit": "Mientras estás a los mandos o en un puesto de la tripulación",
  "hint.any_mission": "Contratos cuyo tipo no tiene música propia",
  "hint.armistice": "Donde las armas están prohibidas",
  "hint.eva": "Flotando en el exterior, en gravedad cero",
  "hint.landed": "Con la nave posada, en el asiento del piloto",
  "hint.atmosphere": "En vuelo, donde hay aire",
  "hint.space": "En vuelo por el vacío",
  "hint.on_foot": "Cuando te mueves a pie",
  "hint.main_menu": "Antes de entrar en el universo",
  "hint.loading": "Si no tiene música propia, sigue la del menú principal",
  "hint.anywhere": "Cuando nada más encaja",

  "settings.passphrase": "Frase de contraseña de la telemetría",
  "settings.passphraseStored":
    "Hay una frase de contraseña guardada y cifrada para tu cuenta de Windows.",
  "settings.passphrasePlaceholder": "Pega aquí la frase de contraseña",
  "settings.passphraseSave": "Guardar",
  "settings.passphraseClear": "Eliminar",
  "settings.passphraseSaved": "Frase de contraseña guardada",
  "settings.step1":
    "Inicia Star Citizen y abre Options > Comms, FOIP, VR & Head Tracking.",
  "settings.step2": "Baja hasta el final y pon Game Telemetry en Yes.",
  "settings.step3":
    "Haz clic en el botón Game Telemetry Passphrase para copiar la frase de contraseña.",
  "settings.step4":
    "Pégala aquí. Deja Game Telemetry Actions desactivado, no hace falta.",
  "settings.address": "Dirección",
  "settings.addressHint":
    "Cámbiala solo si has cambiado el puerto de la telemetría en el juego.",
  "settings.even": "Reproducir todas las canciones al mismo volumen",
  "settings.evenHint":
    "Cada canción se mide una sola vez, la primera vez que suena. Tus archivos no cambian.",
  "settings.loudness": "Volumen de todas las canciones",
  "settings.loudness.normal": "Normal",
  "settings.combatBoost": "Música más alta en combate",
  "settings.combatBoost.none": "Como el resto",
  "settings.combatBoostHint":
    "Si el volumen general ya está casi al máximo, apenas queda margen para subir más.",
  "settings.decibels": "{value}\u00a0dB",
  "settings.fade": "Fundido cruzado entre escenas",
  "settings.seconds": "{value}\u00a0s",
  "settings.onClose": "Al cerrar esta ventana",
  "settings.onClose.tray": "Minimizar a la bandeja del sistema",
  "settings.onClose.trayHint":
    "La música sigue sonando. El icono está junto al reloj, a veces detrás de la flecha pequeña. Haz clic en él para volver a abrir esta ventana.",
  "settings.onClose.quit": "Salir por completo",
  "settings.onClose.quitHint": "La música se detiene y no queda nada en ejecución.",
  "settings.languageSystem": "Idioma de Windows",
  "settings.priorityHint":
    "Si coinciden varias situaciones, gana la que está más arriba.",
  "settings.up": "Subir {name}",
  "settings.down": "Bajar {name}",
  "settings.privacy": "Tus datos",
  "settings.privacyText":
    "Todo se queda en este ordenador. Better Ambience no tiene servidores, cuentas ni rastreo. Solo lee la telemetría que el juego ofrece en tu propio ordenador y nunca controla el juego.",
  "settings.visited": "Lugares visitados guardados, sin fecha ni hora: {count}",
  "settings.visitedNone": "No hay lugares visitados guardados.",
  "settings.visitedClear": "Olvidar los lugares visitados",
  "settings.legal":
    "Este proyecto es independiente y no oficial. No cuenta con el respaldo ni el apoyo de Roberts Space Industries ni de Cloud Imperium Games.",
  "settings.version": "Versión {version}",

  "group.life": "Muerte e incapacitación",
  "group.combat": "Combate",
  "group.travel": "Salto cuántico",
  "group.activity": "Minería, reciclado y repostaje",
  "group.cockpit": "Radio de la cabina",
  "group.mission": "Contratos",
  "group.place": "Lugares",
  "group.surroundings": "Entorno",
};
