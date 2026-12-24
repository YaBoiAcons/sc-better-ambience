<!-- One song in the editor. A click plays it, another one stops it. -->
<script lang="ts">
  import type { Trigger } from "../lib/api";
  import type { Store } from "../lib/store.svelte";
  import { fileName } from "../lib/triggers";
  import Bars from "./Bars.svelte";
  import Icon from "./Icon.svelte";

  const { store, trigger, path }: { store: Store; trigger: Trigger; path: string } = $props();
  const playing = $derived(store.isPlaying(trigger) && store.status?.path === path);
  const previewing = $derived(playing && !!store.status?.previewing);
  let button = $state<HTMLElement>();

  // Follows the music through a long list.
  $effect(() => {
    if (playing) button?.scrollIntoView({ block: "nearest" });
  });
</script>

<button
  bind:this={button}
  class={{ playing }}
  title={path}
  aria-label={store.t(previewing ? "editor.stopTrack" : "editor.playTrack", { name: fileName(path) })}
  onclick={() =>
    void (previewing ? store.ask({ command: "stop_preview" }) : store.preview(trigger, path))}
>
  <span class="sign">
    {#if playing}<Bars />{/if}
    <Icon name={previewing ? "stop" : "play"} size={14} />
  </span>
  <span class="name">{fileName(path)}</span>
</button>

<style>
  button {
    display: flex;
    flex: 1;
    align-items: center;
    gap: 12px;
    width: 100%;
    min-width: 0;
    min-height: 34px;
    padding: 4px 2px;
    text-align: left;
    color: var(--text);
  }
  button:hover {
    background: var(--accent-soft);
  }
  button:focus-visible {
    outline-offset: -2px;
  }
  .sign {
    display: grid;
    flex: none;
    place-items: center;
    width: 18px;
    color: var(--text-3);
  }
  button:hover .sign {
    color: var(--accent);
  }
  .playing {
    font-weight: 600;
    color: var(--good);
  }
  /* The bars make room for the stop sign under the pointer. */
  .playing:not(:hover) .sign :global(svg),
  .playing:hover .sign :global(.bars) {
    display: none;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
