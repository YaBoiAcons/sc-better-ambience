<script lang="ts">
  import { fly, slide } from "svelte/transition";
  import type { MusicEntry, Trigger } from "../lib/api";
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

  $effect(() => {
    void keyOf(trigger);
    folders = {};
  });

  $effect(() => {
    const music = $state.snapshot(scene?.music ?? []);
    if (!music.length) return;
    void store.api.inspect(music).then((found) => {
      entries = { ...entries, ...Object.fromEntries(found.map((entry) => [entry.path, entry])) };
    });
  });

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
    <button class="close" aria-label={t("editor.close")} onclick={() => (store.editing = null)}>
      <Icon name="close" />
    </button>
  </header>

  <div class="add">
    <button class="cut button quiet" onclick={() => add(store.api.pickFiles(t("editor.addFiles")))}>
      <Icon name="file" />{t("editor.addFiles")}
    </button>
    <button class="cut button quiet" onclick={() => add(store.api.pickFolder(t("editor.addFolder")))}>
      <Icon name="folder" />{t("editor.addFolder")}
    </button>
  </div>

  {#if scene?.music.length}
    {#snippet description(path: string)}
      <span class="entry">
        <span class="file">{fileName(path)}</span>
        {#if detailOf(path)}<span class={["detail", { missing: isMissing(path) }]}>{detailOf(path)}</span>{/if}
      </span>
    {/snippet}
    <ul class="music">
      {#each scene.music as path (path)}
        <li>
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
              class="remove"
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
    {#if trigger.kind === "mission_title"}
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
    align-self: start;
    padding: 6px;
    color: var(--text-2);
  }
  .close:hover {
    color: var(--text);
  }
  .add {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }
  ul {
    list-style: none;
  }
  /* Grows with its songs until the editor is full, then it scrolls. */
  .music {
    flex: 0 1 auto;
    min-height: 60px;
    overflow-y: auto;
    border-block: 1px solid var(--line);
  }
  .music > li + li {
    border-top: 1px solid var(--line);
  }
  .row {
    display: flex;
    align-items: center;
    min-height: 44px;
    color: var(--text-2);
  }
  .folder {
    display: flex;
    flex: 1;
    align-items: center;
    gap: 12px;
    min-width: 0;
    min-height: 44px;
    padding: 4px 2px;
    text-align: left;
  }
  button.folder:hover {
    background: var(--accent-soft);
  }
  button.folder:focus-visible {
    outline-offset: -2px;
  }
  .row :global(svg) {
    flex: none;
  }
  .remove {
    padding: 8px;
    color: var(--text-3);
  }
  .remove:hover {
    color: var(--bad);
  }
  .tracks {
    padding: 0 0 8px 16px;
  }
  .tracks li {
    content-visibility: auto;
    contain-intrinsic-height: auto 34px;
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
    gap: 14px;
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
