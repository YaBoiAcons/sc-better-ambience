/**
 * Made-up data for `npm run dev` in a normal browser. It is not part of the app.
 *
 * `?first` shows the first start, `?fresh` an app without music, `?lang=de` another language.
 */

import type { Api, CatalogPlace, Config, Place, Status, Trigger } from "./api";
import { fileName, newScene, sceneOf } from "./triggers";

const place = (name: string): Trigger => ({ kind: "place", place: { id: "", name } });
const music = (...names: string[]) => names.map((name) => `C:\\Music\\${name}`);

const catalog: CatalogPlace[] = (
  [
    ["Stanton", "system", null],
    ["Hurston", "planet", "Stanton"], ["Lorville", "city", "Hurston"],
    ["Everus Harbor", "station", "Hurston"], ["Arial", "moon", "Hurston"],
    ["Aberdeen", "moon", "Hurston"], ["Magda", "moon", "Hurston"], ["Ita", "moon", "Hurston"],
    ["Crusader", "planet", "Stanton"], ["Orison", "city", "Crusader"],
    ["Seraphim Station", "station", "Crusader"], ["GrimHEX", "station", "Crusader"],
    ["Cellin", "moon", "Crusader"], ["Daymar", "moon", "Crusader"], ["Yela", "moon", "Crusader"],
    ["ArcCorp", "planet", "Stanton"], ["Area18", "city", "ArcCorp"],
    ["Baijini Point", "station", "ArcCorp"], ["Lyria", "moon", "ArcCorp"],
    ["Wala", "moon", "ArcCorp"],
    ["microTech", "planet", "Stanton"], ["New Babbage", "city", "microTech"],
    ["Port Tressler", "station", "microTech"], ["Calliope", "moon", "microTech"],
    ["Clio", "moon", "microTech"], ["Euterpe", "moon", "microTech"],
    ["Pyro", "system", null], ["Monox", "planet", "Pyro"], ["Bloom", "planet", "Pyro"],
    ["Orbituary", "station", "Bloom"], ["Terminus", "planet", "Pyro"],
    ["Ruin Station", "station", "Terminus"],
    ["Nyx", "system", null], ["Delamar", "moon", "Nyx"], ["Levski", "city", "Delamar"],
  ] as [string, CatalogPlace["kind"], string | null][]
).map(([name, kind, parent]) => ({ name, kind, parent }));

const config: Config = {
  language: "system",
  on_close: "tray",
  address: "127.0.0.1:2942",
  volume: 0.5,
  muted: false,
  even_loudness: false,
  loudness: -16,
  combat_boost: 0,
  fade_ms: 3000,
  priority: [
    "life", "combat", "travel", "activity", "cockpit", "mission", "place", "surroundings",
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
    snapshot: { session: "in_game", places, mission: { title: "Small Cargo Haul" } },
    scene: place("Lorville"),
    previewing: false,
    paused: false,
    track: "Industrial Dawn.mp3",
    path: null,
    problem: null,
  };
  const play = (path: string | undefined) => ({ track: path ? fileName(path) : null, path: path ?? null });
  const params = new URLSearchParams(location.search);
  const firstRun = params.has("first");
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
      jurisdictions: ["UEE", "Hurston Dynamics", "Crusader Industries", "Ungoverned"],
      visited: fresh ? [] : visited,
      presets: [],
      passphraseStored: !fresh,
      autostart: false,
      systemLanguage: params.get("lang") ?? "en",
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
      const songs = status.scene ? songsOf(status.scene) : [];
      if (request.command === "set_paused") {
        status = { ...status, paused: request.paused, ...play(request.paused ? undefined : songs[0]) };
      }
      if (request.command === "next_track") {
        const next = songs.indexOf(status.path ?? "") + 1;
        status = { ...status, ...play(songs[next % songs.length]) };
      }
      if (request.command === "preview") {
        const { trigger, track = songsOf(request.trigger)[0] } = request;
        status = { ...status, previewing: true, scene: trigger, ...play(track) };
      }
      if (request.command === "stop_preview") {
        const scene = place("Lorville");
        status = { ...status, previewing: false, scene, ...play(songsOf(scene)[0]) };
      }
      return { ...status };
    },
    startService: async () => {
      status = {
        version: "0.1.0",
        connection: "waiting_for_game",
        snapshot: { session: "offline", places: [], mission: null },
        scene: null, previewing: false, paused: false, track: null, path: null, problem: null,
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
    tracks: async (folder) => album.map((name) => `${folder}\\${name}`),
    pickFiles: async () => music("New Song.mp3"),
    pickFolder: async () => music("New Folder"),
    readPreset: async () => ({
      format: 1,
      name: "Deep Space Evening",
      link: "https://www.example.com/playlist?list=demo",
      scenes: [
        { ...newScene({ kind: "cockpit" }), songs: ["Long Haul", "Night Shift"] },
        { ...newScene({ kind: "combat" }), songs: ["Battle Stations", "Red Alert"] },
      ],
    }),
    searchPreset: async () => ({
      scenes: [{ ...newScene({ kind: "cockpit" }), music: music("Long Haul.mp3") }],
      found: 3,
      missing: ["Red Alert"],
    }),
    savePreset: async () => {},
    openLink: async () => {},
    pickPreset: async () => "C:\\Music\\preset.json",
    pickPresetTarget: async () => "C:\\Music\\preset.json",
    minimize: async () => {},
    close: async () => {},
    beforeClose: async () => {},
  };
}
