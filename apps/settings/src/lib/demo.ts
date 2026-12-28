/**
 * Made-up data for `npm run dev` in a normal browser. It is not part of the app.
 *
 * `?first` shows the first start, `?fresh` an app without music, `?lang=de` another language,
 * `?folders` a music folder, `?update` a newer version and `?update=portable` one that the app can't install.
 */

import type { Api, CatalogPlace, Config, Place, Status, Trigger } from "./api";
import { fileName, newScene, sceneOf } from "./triggers";

const place = (name: string): Trigger => ({ kind: "place", place: { id: "", name } });
const music = (...names: string[]) => names.map((name) => `C:\\Music\\${name}`);

const catalog: CatalogPlace[] = (
  [
    ["Stanton", "system", null], ["Pyro Gateway", "gateway", "Stanton"],
    ["Nyx Gateway", "gateway", "Stanton"], ["Terra Gateway", "gateway", "Stanton"],
    ["Hurston", "planet", "Stanton"], ["Lorville", "city", "Hurston"],
    ["Everus Harbor", "station", "Hurston"], ["Arial", "moon", "Hurston"],
    ["Aberdeen", "moon", "Hurston"], ["Magda", "moon", "Hurston"], ["Ita", "moon", "Hurston"],
    ["HUR-L1 Green Glade Station", "rest_stop", "Hurston"],
    ["HUR-L2 Faithful Dream Station", "rest_stop", "Hurston"],
    ["HUR-L3 Thundering Express Station", "rest_stop", "Hurston"],
    ["HUR-L4 Melodic Fields Station", "rest_stop", "Hurston"],
    ["HUR-L5 High Course Station", "rest_stop", "Hurston"], ["Crusader", "planet", "Stanton"],
    ["Orison", "city", "Crusader"], ["Seraphim Station", "station", "Crusader"],
    ["GrimHEX", "station", "Crusader"], ["Cellin", "moon", "Crusader"],
    ["Daymar", "moon", "Crusader"], ["Yela", "moon", "Crusader"],
    ["CRU-L1 Ambitious Dream Station", "rest_stop", "Crusader"],
    ["CRU-L4 Shallow Fields Station", "rest_stop", "Crusader"],
    ["CRU-L5 Beautiful Glen Station", "rest_stop", "Crusader"], ["ArcCorp", "planet", "Stanton"],
    ["Area18", "city", "ArcCorp"], ["Baijini Point", "station", "ArcCorp"],
    ["Lyria", "moon", "ArcCorp"], ["Wala", "moon", "ArcCorp"],
    ["ARC-L1 Wide Forest Station", "rest_stop", "ArcCorp"],
    ["ARC-L2 Lively Pathway Station", "rest_stop", "ArcCorp"],
    ["ARC-L3 Modern Express Station", "rest_stop", "ArcCorp"],
    ["ARC-L4 Faint Glen Station", "rest_stop", "ArcCorp"],
    ["ARC-L5 Yellow Core Station", "rest_stop", "ArcCorp"], ["microTech", "planet", "Stanton"],
    ["New Babbage", "city", "microTech"], ["Port Tressler", "station", "microTech"],
    ["Calliope", "moon", "microTech"], ["Clio", "moon", "microTech"],
    ["Euterpe", "moon", "microTech"], ["MIC-L1 Shallow Frontier Station", "rest_stop", "microTech"],
    ["MIC-L2 Long Forest Station", "rest_stop", "microTech"],
    ["MIC-L3 Endless Odyssey Station", "rest_stop", "microTech"],
    ["MIC-L4 Red Crossroads Station", "rest_stop", "microTech"],
    ["MIC-L5 Modern Icarus Station", "rest_stop", "microTech"], ["Pyro", "system", null],
    ["Stanton Gateway", "gateway", "Pyro"], ["Nyx Gateway", "gateway", "Pyro"],
    ["Pyro I", "planet", "Pyro"], ["Monox", "planet", "Pyro"], ["Bloom", "planet", "Pyro"],
    ["Orbituary", "station", "Bloom"], ["Pyro IV", "planet", "Pyro"], ["Pyro V", "planet", "Pyro"],
    ["Ignis", "moon", "Pyro V"], ["Vatra", "moon", "Pyro V"], ["Adir", "moon", "Pyro V"],
    ["Fairo", "moon", "Pyro V"], ["Fuego", "moon", "Pyro V"], ["Vuur", "moon", "Pyro V"],
    ["Terminus", "planet", "Pyro"], ["Ruin Station", "station", "Terminus"],
    ["Checkmate", "rest_stop", "Pyro"], ["Starlight Service Station", "rest_stop", "Pyro"],
    ["Patch City", "rest_stop", "Pyro"], ["Gaslight", "rest_stop", "Pyro"],
    ["Rod's Fuel 'N Supplies", "rest_stop", "Pyro"], ["Rat's Nest", "rest_stop", "Pyro"],
    ["Endgame", "rest_stop", "Pyro"], ["Dudley & Daughters", "rest_stop", "Pyro"],
    ["Megumi Refueling", "rest_stop", "Pyro"], ["Nyx", "system", null],
    ["Stanton Gateway", "gateway", "Nyx"], ["Pyro Gateway", "gateway", "Nyx"],
    ["Glaciem Ring", "belt", "Nyx"], ["Keeger Belt", "belt", "Nyx"], ["Nyx I", "planet", "Nyx"],
    ["Delamar", "moon", "Nyx"], ["Levski", "city", "Delamar"],
    ["People's Service Station Alpha", "rest_stop", "Nyx"],
    ["People's Service Station Delta", "rest_stop", "Nyx"],
    ["People's Service Station Lambda", "rest_stop", "Nyx"],
    ["People's Service Station Theta", "rest_stop", "Nyx"],
    ["QV Breaker Station BRK-127", "station", "Nyx"],
    ["QV Breaker Station BRK-204", "station", "Nyx"],
    ["QV Breaker Station BRK-320", "station", "Nyx"],
    ["QV Breaker Station BRK-425", "station", "Nyx"],
    ["QV Breaker Station BRK-546", "station", "Nyx"],
  ] as [string, CatalogPlace["kind"], string | null][]
).map(([name, kind, parent]) => ({ name, kind, parent }));

const config: Config = {
  version: "0.1.0",
  language: "system",
  on_close: "tray",
  check_updates: true,
  address: "127.0.0.1:2942",
  volume: 0.5,
  muted: false,
  output: null,
  even_loudness: false,
  loudness: -16,
  combat_boost: 0,
  fade_ms: 3000,
  music_folder: null,
  priority: [
    "life", "combat", "danger", "travel", "activity", "cockpit", "mission", "place", "surroundings",
  ],
  scenes: [
    [place("Lorville"), music("Industrial Dawn.mp3", "Ash and Steel.flac")] as const,
    [place("Orison"), music("Cloud City")] as const,
    [place("Crusader"), music("Gas Giant.ogg")] as const,
    [{ kind: "cockpit" } as Trigger, music("Long Haul Radio")] as const,
    [{ kind: "combat" } as Trigger, music("Battle", "Boss.mp3", "missing.mp3")] as const,
    [{ kind: "mission", category: "bounty" } as Trigger, music("Hunter.mp3")] as const,
    [{ kind: "mission", category: "mining" } as Trigger, music("Drill.mp3")] as const,
  ].map(([trigger, files]) => ({ ...newScene(trigger), music: files })),
};

const album = [
  "Alarm in Sector Nine", "All Hands", "Black Sky Pursuit", "Boarding Party", "Burning Horizon",
  "Close Quarters", "Countermeasures", "Evasive Pattern", "Hostile Contact", "Last Missile",
  "No Way Out", "Red Alert", "Shields Down", "Weapons Free",
].map((name) => `${name}.mp3`);

const DURATION_MS = 214_000;
/** A made-up picture for the songs of an album. */
const cover = `data:image/svg+xml,${encodeURIComponent(
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 60 60"><rect width="60" height="60" fill="#3a1220"/>' +
    '<circle cx="42" cy="20" r="26" fill="#d9583b"/><path d="M0 46 60 30v30H0z" fill="#16202e"/></svg>',
)}`;

/** The made-up songs behind the music entries of a scene. */
function songsOf(trigger: Trigger): string[] {
  const entries = sceneOf(config, trigger)?.music ?? [];
  return entries
    .filter((path) => !path.includes("missing"))
    .flatMap((path) => (path.includes(".") ? [path] : album.map((name) => `${path}\\${name}`)));
}

export function demo(): Api {
  const places: Place[] = ["Stanton", "Hurston", "Lorville"].map((name) => ({ id: name, name }));
  let status: Status | null = {
    version: "0.1.0",
    connection: "connected",
    snapshot: { session: "in_game", places, mission: { title: "Small Cargo Haul" }, vehicle: null },
    scene: place("Lorville"),
    previewing: false,
    paused: false,
    track: null,
    path: null,
    position_ms: 0,
    duration_ms: null,
    problem: null,
  };
  /** When the song would have begun without pauses and jumps. */
  let begun = 0;
  const play = (path: string | undefined) => {
    begun = performance.now();
    return {
      track: path ? fileName(path) : null,
      path: path ?? null,
      position_ms: 0,
      duration_ms: path ? DURATION_MS : null,
    };
  };
  status = { ...status, ...play(songsOf(place("Lorville"))[0]) };
  begun -= 83_000;
  const params = new URLSearchParams(location.search);
  const firstRun = params.has("first");
  if (params.has("folders")) config.music_folder = "C:\\Users\\You\\Music\\Better Ambience";
  const fresh = firstRun || params.has("fresh");
  if (fresh) {
    config.scenes = [];
    status = null;
  }
  const visited = [
    { id: "a", name: "HDMS-Edmond", path: ["Stanton", "Hurston"] },
    { id: "b", name: "Keeger Belt Social Base", path: ["Nyx"] },
    { id: "c", name: "Lorville", path: ["Stanton", "Hurston"] },
  ];
  return {
    load: async () => ({
      version: "0.1.0",
      firstRun,
      config,
      settingsReadable: true,
      catalog,
      jurisdictions: ["UEE", "Hurston Dynamics", "Crusader Industries", "Headhunters", "Ungoverned"],
      visited: fresh ? [] : visited,
      presets: [],
      passphraseStored: !fresh,
      autostart: false,
      systemLanguage: params.get("lang") ?? "en",
      musicFolder: "C:\\Users\\You\\Music\\Better Ambience",
    }),
    visited: async () => (fresh ? [] : visited),
    save: async (saved) => saved,
    setPassphrase: async (text) => {
      if (!text.trim()) throw "invalid_passphrase";
    },
    clearPassphrase: async () => {},
    ask: async (request) => {
      if (!status) return null;
      if (request.command === "quit") return (status = null);
      if (!status.paused && status.path) {
        status.position_ms = Math.min(performance.now() - begun, DURATION_MS);
      }
      const songs = status.scene ? songsOf(status.scene) : [];
      const skip = (by: 1 | -1) => {
        const next = songs.indexOf(status?.path ?? "") + by + songs.length;
        return { paused: false, ...play(songs[next % songs.length]) };
      };
      if (request.command === "set_paused") {
        status = { ...status, paused: request.paused };
        begun = performance.now() - status.position_ms;
      }
      if (request.command === "seek") {
        status = { ...status, position_ms: request.position_ms };
        begun = performance.now() - request.position_ms;
      }
      if (request.command === "next_track") status = { ...status, ...skip(1) };
      if (request.command === "previous_track") {
        const again = status.position_ms >= 3_000;
        status = { ...status, ...(again ? { paused: false, ...play(status.path ?? undefined) } : skip(-1)) };
      }
      if (request.command === "preview") {
        const { trigger, track = songsOf(request.trigger)[0] } = request;
        status = { ...status, previewing: true, paused: false, scene: trigger, ...play(track) };
      }
      if (request.command === "stop_preview") {
        const scene = place("Lorville");
        status = { ...status, previewing: false, paused: false, scene, ...play(songsOf(scene)[0]) };
      }
      return { ...status };
    },
    startService: async () => {
      if (status) return;
      status = {
        version: "0.1.0",
        connection: "waiting_for_game",
        snapshot: { session: "offline", places: [], mission: null, vehicle: null },
        scene: null, previewing: false, paused: false, track: null, path: null,
        position_ms: 0, duration_ms: null, problem: null,
      };
    },
    setAutostart: async () => {},
    forgetPlaces: async () => {},
    inspect: async (entries) =>
      entries.map((path) => ({
        path,
        folder: !path.includes("."),
        tracks: path.includes("missing") ? 0 : path.includes(".") ? 1 : album.length,
      })),
    song: async (path) =>
      path.includes("Ash and Steel")
        ? { title: null, artist: null, cover: null }
        : {
            title: `${fileName(path).replace(/\.[^.]+$/, "")} (Extended Version from the Original Score)`,
            artist: "The Lorville Workers' Orchestra",
            cover,
          },
    outputs: async () => [
      { id: "wasapi:1", name: "Speakers (Realtek(R) Audio)" },
      { id: "wasapi:2", name: "Headphones (Wireless Headset)" },
    ],
    tracks: async (folder) => album.map((name) => `${folder}\\${name}`),
    pickFiles: async () => music("New Song.mp3"),
    pickFolder: async () => music("New Folder"),
    createFolders: async () => {},
    sceneFolder: async (root, trigger) => {
      const name = trigger.kind === "place" ? `Places\\Stanton\\${trigger.place.name}` : trigger.kind;
      return { path: `${root}\\${name}`, start: root, tracks: name.endsWith("Hurston") ? 12 : 0 };
    },
    openFolder: async () => {},
    readPreset: async () => ({
      format: 1,
      name: "Deep Space Evening",
      scenes: [
        { ...newScene({ kind: "cockpit" }), songs: ["Long Haul", "Night Shift"] },
        { ...newScene({ kind: "combat" }), songs: ["Battle Stations", "Red Alert"] },
      ],
    }),
    searchPreset: async () => ({
      scenes: [{ ...newScene({ kind: "cockpit" }), music: music("Long Haul.mp3") }],
      found: 3,
    }),
    savePreset: async () => {},
    pickPreset: async () => "C:\\Music\\preset.json",
    pickPresetTarget: async () => "C:\\Music\\preset.json",
    findUpdate: async () => {
      const update = params.get("update");
      return update === null ? null : { version: "0.2.0", installable: update !== "portable" };
    },
    installUpdate: () =>
      new Promise((_, fail) => setTimeout(() => fail("update_failed"), 2_000)),
    openDownloads: async () => {},
    minimize: async () => {},
    close: async () => {},
    beforeClose: async () => {},
  };
}
