/** The commands of the Rust side, see `src-tauri/src/main.rs`. */

export type Activity = "mining" | "salvage" | "refueling";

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
  | { kind: "place" | "jurisdiction"; place: Place }
  | { kind: "mission"; category: MissionCategory }
  | { kind: "mission_title"; text: string }
  | { kind: "activity"; activity: Activity }
  | {
      kind:
        | "dead"
        | "downed"
        | "combat"
        | "quantum_travel"
        | "cockpit"
        | "any_mission"
        | "armistice"
        | "eva"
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

export type Language = "system" | "en" | "de";

export interface Config {
  language: Language;
  address: string;
  volume: number;
  fade_ms: number;
  priority: Group[];
  scenes: Scene[];
}

export interface CatalogPlace {
  name: string;
  kind: "system" | "planet" | "moon" | "city" | "station";
  parent: string | null;
}

export interface VisitedPlace extends Place {
  path: string[];
}

export interface Setup {
  version: string;
  config: Config;
  settingsReadable: boolean;
  catalog: CatalogPlace[];
  jurisdictions: string[];
  visited: VisitedPlace[];
  passphraseStored: boolean;
  autostart: boolean;
  systemLanguage: string;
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
  snapshot: { session: string; places: Place[]; mission: { title: string } | null };
  scene: Trigger | null;
  previewing: boolean;
  paused: boolean;
  track: string | null;
  problem: Problem | null;
}

export type Request =
  | { command: "status" | "stop_preview" | "next_track" | "quit" }
  | { command: "preview"; trigger: Trigger }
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
  | "autostart_failed";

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
  pickFiles(title: string): Promise<string[]>;
  pickFolder(title: string): Promise<string[]>;
  minimize(): Promise<void>;
  close(): Promise<void>;
}

async function native(): Promise<Api> {
  const { invoke } = await import("@tauri-apps/api/core");
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  const { open } = await import("@tauri-apps/plugin-dialog");
  const extensions = await invoke<string[]>("audio_extensions");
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
    pickFiles: async (title) =>
      (await open({ title, multiple: true, filters: [{ name: "Audio", extensions }] })) ?? [],
    pickFolder: async (title) => {
      const folder = await open({ title, directory: true });
      return folder ? [folder] : [];
    },
    minimize: () => getCurrentWindow().minimize(),
    close: () => getCurrentWindow().close(),
  };
}

/** In a normal browser, `npm run dev` shows the interface with made-up data. */
export async function connect(): Promise<Api> {
  if (import.meta.env.DEV && !("__TAURI_INTERNALS__" in window)) {
    return (await import("./demo")).demo();
  }
  return native();
}
