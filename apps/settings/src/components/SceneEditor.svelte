<script lang="ts">
  import { fly, slide } from "svelte/transition";
  import type { MusicEntry, SceneFolder, Trigger } from "../lib/api";
  import { lasting } from "../lib/motion";
  import type { Store } from "../lib/store.svelte";
  import { fileName, hintOf, isContract, keyOf, labelOf } from "../lib/triggers";
  import Icon from "./Icon.svelte";
  import Slider from "./Slider.svelte";
  import Switch from "./Switch.svelte";
  import Track from "./Track.svelte";

  const { store, trigger }: { store: Store; trigger: Trigger } = $props();
  const t = $derived(store.t);
  const scene = $derived(store.scene(trigger));
  const previewing = $derived(
    !!store.status?.previewing &&
      !!store.status.scene &&
      keyOf(store.status.scene) === keyOf(trigger),
  );
  let entries = $state<Record<string, MusicEntry>>({});
  /** The songs of the folders that are open. */
  let folders = $state<Record<string, string[]>>({});
  /** The place of this scene in the music folder. */
  let own = $state.raw<SceneFolder | null>(null);
  const offered = $derived(own && !scene?.music.includes(own.path) ? own : null);

  $effect(() => {
    void keyOf(trigger);
    folders = {};
  });

  const start = $derived(own?.start ?? undefined);
  $effect(() => void findOwn());

  /** Looks how many songs the player has put into the folder of this scene. */
  async function findOwn(): Promise<void> {
    const target = trigger;
    const root = store.config.music_folder;
    const found = root ? await store.api.sceneFolder(root, $state.snapshot(target)) : null;
    if (target === trigger) own = found;
  }

  $effect(() => void inspect());

  async function inspect(): Promise<void> {
    const music = $state.snapshot(scene?.music ?? []);
    if (!music.length) return;
    const found = await store.api.inspect(music);
    entries = { ...entries, ...Object.fromEntries(found.map((entry) => [entry.path, entry])) };
  }

  /** The user may come back from the Explorer, where songs were added or removed. */
  async function refresh(): Promise<void> {
    void findOwn();
    void inspect();
    for (const folder of Object.keys(folders)) {
      const tracks = await store.api.tracks(folder);
      if (folders[folder]) folders[folder] = tracks;
    }
  }

  async function add(pick: Promise<string[]>): Promise<void> {
    // The editor may show another scene by the time the files are chosen.
    const target = trigger;
    const picked = await pick;
    if (!picked.length) return;
    store.edit(target, (scene) => {
      scene.music.push(...picked.filter((path) => !scene.music.includes(path)));
    });
  }

  async function toggle(folder: string): Promise<void> {
    if (folders[folder]) delete folders[folder];
    else folders[folder] = await store.api.tracks(folder);
  }

  function remove(path: string): void {
    delete folders[path];
    store.edit(trigger, (scene) => {
      scene.music = scene.music.filter((other) => other !== path);
    });
  }

  /** An open folder keeps room for a few songs, however many entries there are. */
  function roomFor(songs: string[] | undefined): number {
    return Math.min(songs?.length ?? 0, 4);
  }

  function isMissing(path: string): boolean {
    return entries[path]?.tracks === 0;
  }

  function detailOf(path: string): string {
    const entry = entries[path];
    if (!entry) return "";
    if (!entry.tracks) return t("editor.missing");
    return entry.folder ? t("editor.folder", { count: entry.tracks }) : "";
  }
</script>

<svelte:window
  onfocus={() => void refresh()}
  onkeydown={(event) => {
    if (event.key === "Escape") store.editing = null;
  }}
/>

<aside data-editing aria-label={labelOf(trigger, t)} transition:fly={{ x: 32, duration: lasting(160) }}>
  <header>
    <div>
      <h2>{labelOf(trigger, t)}</h2>
      <p class="muted">{hintOf(trigger, t)}</p>
    </div>
    <button class="icon close" aria-label={t("editor.close")} onclick={() => (store.editing = null)}>
      <Icon name="close" />
    </button>
  </header>

  <div class="add">
    <button
      class="cut button quiet"
      onclick={() => add(store.api.pickFiles(t("editor.addFiles"), start))}
    >
      <Icon name="file" />{t("editor.addFiles")}
    </button>
    <button
      class="cut button quiet"
      onclick={() => add(store.api.pickFolder(t("editor.addFolder"), start))}
    >
      <Icon name="folder" />{t("editor.addFolder")}
    </button>
  </div>

  {#if offered}
    <div class="own" title={offered.path}>
      <Icon name="folder" />
      <span class="entry">
        <span class="file">{fileName(offered.path)}</span>
        <span class="detail">
          {offered.tracks ? t("editor.own", { count: offered.tracks }) : t("editor.ownEmpty")}
        </span>
      </span>
      {#if offered.tracks}
        <button class="link" onclick={() => add(Promise.resolve([offered.path]))}>
          {t("editor.ownUse")}
        </button>
      {:else}
        <button class="link" onclick={() => store.attempt(() => store.api.openFolder(offered.path))}>
          {t("editor.ownOpen")}
        </button>
      {/if}
    </div>
  {/if}

  {#if scene?.music.length}
    {#snippet description(path: string)}
      <span class="entry">
        <span class="file">{fileName(path)}</span>
        {#if detailOf(path)}<span class={["detail", { missing: isMissing(path) }]}>{detailOf(path)}</span>{/if}
      </span>
    {/snippet}
    <ul class="music">
      {#each scene.music as path (path)}
        <li class="cut box" style:--songs={roomFor(folders[path])}>
          <div class="row">
            {#if isMissing(path)}
              <span class="folder" title={path}><Icon name="warning" />{@render description(path)}</span>
            {:else if entries[path]?.folder}
              <button
                class="folder"
                title={path}
                aria-expanded={path in folders}
                onclick={() => toggle(path)}
              >
                <Icon name="folder" />{@render description(path)}
                <Icon name={path in folders ? "up" : "down"} size={16} />
              </button>
            {:else}
              <Track {store} {trigger} {path} />
            {/if}
            <button
              class="icon remove"
              aria-label={t("editor.remove", { name: fileName(path) })}
              onclick={() => remove(path)}
            >
              <Icon name="close" size={14} />
            </button>
          </div>
          {#if folders[path]}
            <ul class="tracks" transition:slide={{ duration: lasting(180) }}>
              {#each folders[path] as track (track)}
                <li><Track {store} {trigger} path={track} /></li>
              {/each}
            </ul>
          {/if}
        </li>
      {/each}
    </ul>

    <div class="options">
      <Switch
        checked={scene.enabled}
        label={t("editor.enabled")}
        onchange={(enabled) => store.edit(trigger, (scene) => (scene.enabled = enabled))}
      />
      <Switch
        checked={scene.shuffle}
        label={t("editor.shuffle")}
        onchange={(shuffle) => store.edit(trigger, (scene) => (scene.shuffle = shuffle))}
      />
      {#if isContract(trigger)}
        <div>
          <Switch
            checked={scene.combat_only}
            label={t("editor.combatOnly")}
            onchange={(only) => store.edit(trigger, (scene) => (scene.combat_only = only))}
          />
          <p class="explanation">{t("editor.combatOnlyHint")}</p>
        </div>
      {/if}
      <div class="volume">
        <span>{t("editor.volume")}</span>
        <Slider
          value={scene.volume}
          label={t("editor.volume")}
          onchange={(volume) => store.edit(trigger, (scene) => (scene.volume = volume))}
        />
        <span class="percent">{Math.round(scene.volume * 100)} %</span>
      </div>
    </div>
  {:else}
    <div class="empty">
      <h3>{t("editor.empty")}</h3>
      <p class="muted">{t("editor.emptyHint")}</p>
    </div>
  {/if}

  <footer>
    {#if previewing}
      <button class="cut button" onclick={() => store.ask({ command: "stop_preview" })}>
        <Icon name="stop" />{t("editor.stop")}
      </button>
    {:else if scene?.music.length}
      <button class="cut button" onclick={() => store.preview(trigger)}>
        <Icon name="play" />{t("editor.preview")}
      </button>
    {/if}
    {#if trigger.kind === "mission_title" || trigger.kind === "vehicle"}
      <button class="link danger" onclick={() => store.remove(trigger)}>{t("editor.deleteRule")}</button>
    {/if}
  </footer>
</aside>

<style>
  aside {
    position: absolute;
    top: 0;
    right: 0;
    bottom: 0;
    z-index: 2;
    display: flex;
    flex-direction: column;
    gap: 18px;
    width: 384px;
    padding: 28px 24px 24px;
    background: var(--panel);
    border-left: 1px solid var(--line-strong);
    box-shadow: -18px 0 40px #04101799;
  }
  header {
    display: flex;
    gap: 12px;
    justify-content: space-between;
  }
  h2 {
    font-size: 26px;
    overflow-wrap: anywhere;
  }
  .close {
    margin: -2px -6px 0 0;
  }
  .add {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }
  ul {
    list-style: none;
  }
  .own {
    display: flex;
    flex: none;
    align-items: center;
    gap: 12px;
    margin-top: -6px;
    padding: 6px 14px;
    background: var(--bg);
    border-radius: 6px;
  }
  .own > :global(svg) {
    flex: none;
    color: var(--accent);
  }
  /* Grows with its boxes until the editor is full. Then the songs of a folder scroll in their box. */
  .music {
    display: flex;
    flex: 0 1 auto;
    flex-direction: column;
    gap: 8px;
    min-height: 66px;
    /* It ends at the line below, and its scroll bar lies beside the boxes. */
    margin: 0 -12px -18px 0;
    padding: 0 4px 18px 0;
    overflow-y: auto;
    scrollbar-gutter: stable;
  }
  .box {
    --cut: 10px;
    --edge: var(--line-strong);
    --fill: var(--bg);
    display: flex;
    flex: 0 1 auto;
    flex-direction: column;
    min-height: calc(48px + var(--songs) * 38px);
    transition: min-height 0.18s;
  }
  .row {
    display: flex;
    flex: none;
    align-items: center;
    height: 48px;
    padding-right: 8px;
  }
  .folder {
    display: flex;
    flex: 1;
    align-items: center;
    gap: 12px;
    min-width: 0;
    height: 100%;
    padding: 0 12px 0 14px;
    text-align: left;
    color: var(--text-2);
    transition: color 0.15s;
  }
  button.folder:hover {
    color: #cfe9ff;
  }
  button.folder:focus-visible {
    outline-offset: -4px;
  }
  .folder :global(svg) {
    flex: none;
  }
  /* The line keeps the two actions of a box apart. */
  .remove {
    margin-left: 17px;
  }
  .remove::before {
    content: "";
    position: absolute;
    top: 12px;
    right: 46px;
    width: 1px;
    height: 24px;
    background: var(--line-strong);
  }
  .tracks {
    min-height: 0;
    padding: 6px 0;
    overflow-y: auto;
    border-top: 1px solid var(--line);
  }
  .tracks li {
    height: 36px;
    content-visibility: auto;
  }
  .entry {
    flex: 1;
    min-width: 0;
  }
  .file,
  .detail {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .file {
    color: var(--text);
  }
  .detail {
    font-size: 12px;
  }
  .missing {
    color: var(--warn);
  }
  .options {
    display: grid;
    flex: none;
    gap: 14px;
    padding-top: 18px;
    border-top: 1px solid var(--line);
  }
  .explanation {
    margin: 4px 0 0 44px;
    font-size: 12px;
    color: var(--text-3);
  }
  .volume {
    display: flex;
    align-items: center;
    gap: 14px;
    color: var(--text-2);
  }
  .percent {
    width: 48px;
    text-align: right;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .empty {
    display: grid;
    gap: 6px;
    padding: 28px 20px;
    text-align: center;
    border: 1px dashed var(--line-strong);
    border-radius: 6px;
  }
  .empty h3 {
    font-size: 18px;
  }
  footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin-top: auto;
  }
</style>
