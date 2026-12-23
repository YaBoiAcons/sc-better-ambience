import type {
  Api, Config, Failure, Request, Scene, Setup, Status, Trigger, VisitedPlace,
} from "./api";
import { translator } from "./i18n";
import { keyOf, newScene, sceneOf } from "./triggers";

const STATUS_INTERVAL_MS = 1_000;
const SAVE_DELAY_MS = 250;

/** The state of the window. Settings are saved shortly after each change. */
export class Store {
  config: Config;
  status = $state<Status | null>(null);
  visited = $state<VisitedPlace[]>([]);
  passphraseStored = $state(false);
  autostart = $state(false);
  failure = $state<Failure | null>(null);
  /** The welcome screen is open. */
  firstRun = $state(false);
  /** The scene whose editor is open. */
  editing = $state<Trigger | null>(null);
  busy = $state(false);

  readonly language = $derived.by(() =>
    this.config.language === "system" ? this.setup.systemLanguage : this.config.language,
  );
  readonly t = $derived.by(() => translator(this.language));

  #saveTimer: ReturnType<typeof setTimeout> | undefined;
  #saving: Promise<unknown> = Promise.resolve();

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

  async ask(request: Request): Promise<void> {
    this.status = await this.api.ask($state.snapshot(request));
  }

  async togglePlayer(): Promise<void> {
    this.busy = true;
    if (this.status) {
      await this.api.ask({ command: "quit" });
      this.status = null;
    } else if (await this.attempt(() => this.api.startService())) {
      await this.ask({ command: "status" });
    }
    this.busy = false;
  }

  async setAutostart(enabled: boolean): Promise<void> {
    if (await this.attempt(() => this.api.setAutostart(enabled))) this.autostart = enabled;
  }

  async preview(trigger: Trigger): Promise<void> {
    await this.flush();
    if (!this.status && !(await this.attempt(() => this.api.startService()))) return;
    await this.ask({ command: "preview", trigger });
  }

  async close(): Promise<void> {
    await this.flush();
    if (this.status?.previewing) await this.api.ask({ command: "stop_preview" });
    await this.api.close();
  }

  isPlaying(trigger: Trigger): boolean {
    const playing = this.status?.scene;
    return !!playing && !!this.status?.track && keyOf(playing) === keyOf(trigger);
  }

  async #poll(): Promise<void> {
    if (!this.busy) {
      const status = await this.api.ask({ command: "status" });
      const places = JSON.stringify(status?.snapshot.places);
      if (status && places !== JSON.stringify(this.status?.snapshot.places)) {
        this.visited = await this.api.visited();
      }
      if (!this.busy) this.status = status;
    }
    setTimeout(() => void this.#poll(), STATUS_INTERVAL_MS);
  }
}
