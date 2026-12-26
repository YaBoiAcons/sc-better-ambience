/** The commands of the Rust side, see `src-tauri/src/main.rs`. */

export type Activity = "mining" | "salvage" | "refueling" | "scanning" | "turret" | "stealth";

export type MissionCategory =
  | "bounty"
  | "combat"
  | "rescue"
  | "salvage"
  | "mining"
  | "racing"
  | "delivery"
  | "hauling"
  | "investigation"
  | "other";

export interface Place {
  id: string;
  name: string;
}

export type Trigger =
  /** The star system stands there for names that several systems have. */
  | { kind: "place"; place: Place; system?: string }
  | { kind: "jurisdiction"; place: Place }
  | { kind: "mission"; category: MissionCategory }
  | { kind: "mission_title" | "vehicle"; text: string }
  | { kind: "activity"; activity: Activity }
  | {
      kind:
        | "dead"
        | "downed"
        | "combat"
        | "weak"
        | "radiation"
        | "wanted"
        | "quantum_prepare"
        | "quantum_travel"
        | "quantum_arrival"
        | "cockpit"
        | "any_mission"
        | "armistice"
        | "eva"
        | "hot"
        | "cold"
        | "driving"
        | "landed"
        | "atmosphere"
        | "space"
        | "on_foot"
        | "main_menu"
        | "loading"
        | "anywhere";
    };

export type Group =
  | "life"
  | "combat"
  | "danger"
  | "travel"
  | "activity"
  | "cockpit"
  | "mission"
  | "place"
  | "surroundings";

export interface Scene {
  trigger: Trigger;
  enabled: boolean;
  music: string[];
  shuffle: boolean;
  volume: number;
  /** Contract music that waits for the fight. */
  combat_only: boolean;
}

export type Language = "system" | "en" | "de" | "es" | "fr" | "it";

/** What stays when the window closes: the icon next to the clock, or nothing. */
export type OnClose = "tray" | "quit";

/** A device that plays sound. */
export interface AudioDevice {
  id: string;
  name: string;
}

export interface Config {
  /** The version of the app that wrote the settings. */
  version: string;
  language: Language;
  on_close: OnClose;
  /** Asks GitHub for a newer version when the window opens. */
  check_updates: boolean;
  address: string;
  volume: number;
  muted: boolean;
  /** Where the music plays. Without a device, it is the default one of Windows. */
  output: AudioDevice | null;
  /** Brings all songs to the same loudness. */
  even_loudness: boolean;
  /** That loudness in LUFS. */
  loudness: number;
  /** Extra loudness in a fight, in decibels. */
  combat_boost: number;
  fade_ms: number;
  /** The folder with a place for the songs of every situation, once it exists. */
  music_folder: string | null;
  priority: Group[];
  scenes: Scene[];
}

export interface CatalogPlace {
  name: string;
  kind: "system" | "planet" | "moon" | "city" | "station" | "rest_stop" | "gateway" | "belt";
  parent: string | null;
}

export interface VisitedPlace extends Place {
  path: string[];
}

/** Songs for scenes that players can share. It holds titles, no files. */
export interface Preset {
  format: number;
  name: string;
  scenes: (Omit<Scene, "music" | "enabled"> & { songs: string[] })[];
}

export interface PresetMatch {
  scenes: Scene[];
  found: number;
}

export interface Setup {
  version: string;
  /** No settings were ever saved on this computer. */
  firstRun: boolean;
  config: Config;
  settingsReadable: boolean;
  catalog: CatalogPlace[];
  jurisdictions: string[];
  visited: VisitedPlace[];
  presets: Preset[];
  passphraseStored: boolean;
  autostart: boolean;
  systemLanguage: string;
  /** Where the music folder lies if the player has no other wish. */
  musicFolder: string | null;
}

export type Connection =
  | "waiting_for_game"
  | "passphrase_missing"
  | "connecting"
  | "passphrase_rejected"
  | "connected";

export type Problem =
  | { kind: "unreadable_settings" | "no_playable_track" | "no_audio_device" }
  | { kind: "unreadable_track"; name: string };

export interface Status {
  version: string;
  connection: Connection;
  snapshot: {
    session: string;
    places: Place[];
    mission: { title: string } | null;
    vehicle: { name: string } | null;
  };
  scene: Trigger | null;
  previewing: boolean;
  paused: boolean;
  track: string | null;
  /** The current track with its folder. */
  path: string | null;
  position_ms: number;
  duration_ms: number | null;
  problem: Problem | null;
}

/** What an audio file tells about its song. */
export interface Song {
  title: string | null;
  artist: string | null;
  /** The picture as a `data:` address. */
  cover: string | null;
}

export type Request =
  | { command: "status" | "stop_preview" | "next_track" | "previous_track" | "quit" }
  /** With a track, the preview begins there and goes on in the order of the list. */
  | { command: "preview"; trigger: Trigger; track?: string }
  | { command: "seek"; position_ms: number }
  | { command: "set_paused"; paused: boolean };

export interface MusicEntry {
  path: string;
  folder: boolean;
  tracks: number;
}

export type Failure =
  | "settings_unreadable"
  | "not_saved"
  | "invalid_passphrase"
  | "service_missing"
  | "service_not_started"
  | "autostart_failed"
  | "preset_unreadable"
  | "preset_empty"
  | "preset_not_saved"
  | "update_failed"
  | "folder_failed";

/** The place of a scene in the music folder. */
export interface SceneFolder {
  path: string;
  /** The closest folder that exists, for windows in which the user chooses songs. */
  start: string | null;
  tracks: number;
}

/** A newer version of the app. */
export interface Release {
  version: string;
  /** The portable version can't replace itself. */
  installable: boolean;
}

export interface Api {
  load(): Promise<Setup>;
  visited(): Promise<VisitedPlace[]>;
  save(config: Config): Promise<Config>;
  setPassphrase(text: string): Promise<void>;
  clearPassphrase(): Promise<void>;
  ask(request: Request): Promise<Status | null>;
  startService(): Promise<void>;
  setAutostart(enabled: boolean): Promise<void>;
  forgetPlaces(): Promise<void>;
  inspect(music: string[]): Promise<MusicEntry[]>;
  tracks(folder: string): Promise<string[]>;
  song(path: string): Promise<Song>;
  outputs(): Promise<AudioDevice[]>;
  /** `start` is the folder that the window shows first. */
  pickFiles(title: string, start?: string): Promise<string[]>;
  pickFolder(title: string, start?: string): Promise<string[]>;
  createFolders(root: string): Promise<void>;
  sceneFolder(root: string, trigger: Trigger): Promise<SceneFolder>;
  openFolder(path: string): Promise<void>;
  readPreset(path: string): Promise<Preset>;
  searchPreset(preset: Preset, folder: string): Promise<PresetMatch>;
  savePreset(path: string, name: string): Promise<void>;
  pickPreset(title: string): Promise<string | null>;
  pickPresetTarget(title: string, name: string): Promise<string | null>;
  findUpdate(): Promise<Release | null>;
  /** Ends the app when it works. The setup opens it again. */
  installUpdate(): Promise<void>;
  openDownloads(): Promise<void>;
  minimize(): Promise<void>;
  close(): Promise<void>;
  /** Runs `action` before the window closes, also when Windows asks for it. */
  beforeClose(action: () => Promise<void>): Promise<void>;
}

/** Windows doesn't allow these characters in file names. */
function toFileName(name: string): string {
  return name.replace(/[\\/:*?"<>|]/g, "-");
}

async function native(): Promise<Api> {
  const { invoke } = await import("@tauri-apps/api/core");
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  const { open, save } = await import("@tauri-apps/plugin-dialog");
  const extensions = await invoke<string[]>("audio_extensions");
  const presets = [{ name: "Better Ambience", extensions: ["json"] }];
  return {
    load: () => invoke("load"),
    visited: () => invoke("visited"),
    save: (config) => invoke("save", { config }),
    setPassphrase: (text) => invoke("set_passphrase", { text }),
    clearPassphrase: () => invoke("clear_passphrase"),
    ask: (request) => invoke("ask", { request }),
    startService: () => invoke("start_service"),
    setAutostart: (enabled) => invoke("set_autostart", { enabled }),
    forgetPlaces: () => invoke("forget_places"),
    inspect: (music) => invoke("inspect", { music }),
    tracks: (folder) => invoke("tracks", { folder }),
    song: (path) => invoke("song", { path }),
    outputs: () => invoke("outputs"),
    pickFiles: async (title, start) => {
      const filters = [{ name: "Audio", extensions }];
      return (await open({ title, multiple: true, filters, defaultPath: start })) ?? [];
    },
    pickFolder: async (title, start) => {
      const folder = await open({ title, directory: true, defaultPath: start });
      return folder ? [folder] : [];
    },
    createFolders: (root) => invoke("create_folders", { root }),
    sceneFolder: (root, trigger) => invoke("scene_folder", { root, trigger }),
    openFolder: (path) => invoke("open_folder", { path }),
    readPreset: (path) => invoke("read_preset", { path }),
    searchPreset: (preset, folder) => invoke("search_preset", { preset, folder }),
    savePreset: (path, name) => invoke("save_preset", { path, name }),
    pickPreset: (title) => open({ title, filters: presets }),
    pickPresetTarget: (title, name) =>
      save({ title, filters: presets, defaultPath: `${toFileName(name)}.json` }),
    findUpdate: () => invoke("find_update"),
    installUpdate: () => invoke("install_update"),
    openDownloads: () => invoke("open_downloads"),
    minimize: () => getCurrentWindow().minimize(),
    close: () => getCurrentWindow().close(),
    beforeClose: async (action) => {
      // The window closes when the handler returns. A failure must not keep it open.
      await getCurrentWindow().onCloseRequested(() => action().catch(() => {}));
    },
  };
}

/** In a normal browser, `npm run dev` shows the interface with made-up data. */
export async function connect(): Promise<Api> {
  if (import.meta.env.DEV && !("__TAURI_INTERNALS__" in window)) {
    return (await import("./demo")).demo();
  }
  return native();
}
