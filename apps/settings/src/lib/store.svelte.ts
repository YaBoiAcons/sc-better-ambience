import type {
  Api, Config, Failure, Release, Request, Scene, Setup, Status, Trigger, VisitedPlace,
} from "./api";
import { translator } from "./i18n";
import { follow, type Progress } from "./progress";
import { fileName, keyOf, newScene, sceneOf } from "./triggers";

const STATUS_INTERVAL_MS = 1_000;
const SAVE_DELAY_MS = 250;

/** The state of the window. Settings are saved shortly after each change. */
export class Store {
  config: Config;
  status = $state<Status | null>(null);
  progress = $state.raw<Progress | null>(null);
  visited = $state<VisitedPlace[]>([]);
  passphraseStored = $state(false);
  autostart = $state(false);
  failure = $state<Failure | null>(null);
  /** The welcome screen is open. */
  firstRun = $state(false);
  /** The scene whose editor is open. */
  editing = $state<Trigger | null>(null);
  busy = $state(false);
  /** A newer version that the user hasn't put off. */
  update = $state<Release | null>(null);
  updating = $state(false);

  readonly language = $derived.by(() =>
    this.config.language === "system" ? this.setup.systemLanguage : this.config.language,
  );
  readonly t = $derived.by(() => translator(this.language));

  #saveTimer: ReturnType<typeof setTimeout> | undefined;
  #saving: Promise<unknown> = Promise.resolve();
  #asking: Promise<unknown> = Promise.resolve();
  #starting: Promise<boolean> | undefined;
  #leaving: Promise<void> | undefined;

  constructor(
    readonly api: Api,
    readonly setup: Setup,
  ) {
    this.config = $state(setup.config);
    this.visited = setup.visited;
    this.passphraseStored = setup.passphraseStored;
    this.autostart = setup.autostart;
    this.firstRun = setup.firstRun;
    if (!setup.settingsReadable) this.failure = "settings_unreadable";
    void api.beforeClose(() => (this.#leaving ??= this.#leave()));
    // Whoever has just installed the app has the newest version, and no settings to play yet.
    if (!setup.firstRun) {
      void this.#startUnasked();
      void this.findUpdate();
    }
    void this.#poll();
  }

  scene(trigger: Trigger): Scene | undefined {
    return sceneOf(this.config, trigger);
  }

  /** Changes the scene of a trigger and creates it when needed. */
  edit(trigger: Trigger, change: (scene: Scene) => void): void {
    let scene = this.scene(trigger);
    if (!scene) {
      this.config.scenes.push(newScene($state.snapshot(trigger)));
      scene = this.scene(trigger);
    }
    if (scene) change(scene);
    this.changed();
  }

  remove(trigger: Trigger): void {
    const key = keyOf(trigger);
    this.config.scenes = this.config.scenes.filter((scene) => keyOf(scene.trigger) !== key);
    this.editing = null;
    this.changed();
  }

  /** Adds the music of a preset to the own music, or puts it in its place. */
  addScenes(scenes: Scene[], replace: boolean): void {
    if (replace) this.config.scenes = [];
    for (const scene of scenes) {
      const own = this.scene(scene.trigger);
      if (own?.music.length) {
        own.music.push(...scene.music.filter((path) => !own.music.includes(path)));
      } else {
        const key = keyOf(scene.trigger);
        this.config.scenes = this.config.scenes.filter((other) => keyOf(other.trigger) !== key);
        this.config.scenes.push(scene);
      }
    }
    this.changed();
  }

  changed(): void {
    clearTimeout(this.#saveTimer);
    this.#saveTimer = setTimeout(() => void this.flush(), SAVE_DELAY_MS);
  }

  /** Saves now. Saves run one after the other, so the last change always wins. */
  flush(): Promise<unknown> {
    clearTimeout(this.#saveTimer);
    const config = $state.snapshot(this.config);
    this.#saving = this.#saving.then(() => this.attempt(() => this.api.save(config)));
    return this.#saving;
  }

  /** Opens the app for the first time. The saved settings keep the welcome screen away later. */
  async finishWelcome(): Promise<void> {
    await this.flush();
    this.firstRun = false;
    await this.#startUnasked();
  }

  /** Runs an action and shows its failure. Returns whether it worked. */
  async attempt(action: () => Promise<unknown>): Promise<boolean> {
    try {
      await action();
      this.failure = null;
      return true;
    } catch (failure) {
      this.failure = failure as Failure;
      return false;
    }
  }

  /** Asks the player. Requests run one after the other, so an old answer never replaces a new one. */
  async ask(request: Request): Promise<void> {
    const answer = this.#asking.then(() => this.api.ask($state.snapshot(request)));
    this.#asking = answer.catch(() => {});
    const status = await answer;
    this.progress = status && follow(this.progress, status, performance.now());
    this.status = status;
  }

  /** Starts the player. A click while it still starts waits for the same player, not for another. */
  #start(): Promise<boolean> {
    this.#starting ??= this.attempt(() => this.api.startService()).finally(() => {
      this.#starting = undefined;
    });
    return this.#starting;
  }

  async startPlayer(): Promise<void> {
    this.busy = true;
    if (await this.#start()) await this.ask({ command: "status" });
    this.busy = false;
  }

  /** The music needs no click. An earlier failure stays visible, because nobody has seen it yet. */
  async #startUnasked(): Promise<void> {
    const failure = this.failure;
    await this.startPlayer();
    this.failure ??= failure;
  }

  /** Creates the music folder in a folder that the user chose, unless it is one already. */
  async createFolders(chosen: string): Promise<void> {
    const name = "Better Ambience";
    const root = fileName(chosen) === name ? chosen : `${chosen.replace(/[\\/]+$/, "")}\\${name}`;
    if (!(await this.attempt(() => this.api.createFolders(root)))) return;
    this.config.music_folder = root;
    this.changed();
  }

  async findUpdate(): Promise<void> {
    this.update = this.config.check_updates ? await this.api.findUpdate() : null;
  }

  /** Installs the newer version, or shows where to get it. */
  async installUpdate(): Promise<void> {
    if (!this.update?.installable) {
      if (await this.attempt(() => this.api.openDownloads())) this.update = null;
      return;
    }
    this.updating = true;
    if (await this.flush()) await this.attempt(() => this.api.installUpdate());
    this.updating = false;
  }

  postponeUpdate(): void {
    this.update = null;
    if (this.failure === "update_failed") this.failure = null;
  }

  async setAutostart(enabled: boolean): Promise<void> {
    if (await this.attempt(() => this.api.setAutostart(enabled))) this.autostart = enabled;
  }

  async preview(trigger: Trigger, track?: string): Promise<void> {
    await this.flush();
    if (!this.status && !(await this.#start())) return;
    await this.ask({ command: "preview", trigger, track });
  }

  /** Leaves the background player behind, or ends it as well. */
  async #leave(): Promise<void> {
    this.busy = true;
    await this.flush();
    if (this.firstRun) return;
    // A player that still starts would miss the request to quit.
    await this.#starting;
    if (this.config.on_close === "quit") {
      await this.api.ask({ command: "quit" });
      return;
    }
    const status = await this.api.ask({ command: "status" });
    if (status?.previewing) await this.api.ask({ command: "stop_preview" });
    // The music goes on without the window, and the icon next to the clock belongs to the player.
    if (!status) await this.#start();
  }

  isPlaying(trigger: Trigger): boolean {
    const { scene, track, paused } = this.status ?? {};
    return !!scene && !!track && !paused && keyOf(scene) === keyOf(trigger);
  }

  async #poll(): Promise<void> {
    if (!this.busy) {
      const places = JSON.stringify(this.status?.snapshot.places);
      await this.ask({ command: "status" });
      if (this.status && places !== JSON.stringify(this.status.snapshot.places)) {
        this.visited = await this.api.visited();
      }
    }
    setTimeout(() => void this.#poll(), STATUS_INTERVAL_MS);
  }
}
