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
  <span class="icon">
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
    gap: 6px;
    width: 100%;
    min-width: 0;
    height: 100%;
    padding: 0 12px 0 8px;
    text-align: left;
  }
  button:focus-visible {
    outline-offset: -4px;
  }
  /* The bars make room for the stop sign under the pointer. */
  .playing:not(:hover) .icon :global(svg),
  .playing:hover .icon :global(.bars) {
    display: none;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
