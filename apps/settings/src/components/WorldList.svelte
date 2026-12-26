<!-- The planets of a star system below each other. The page shows the places of the selected one. -->
<script lang="ts">
  import type { Trigger } from "../lib/api";
  import type { Store } from "../lib/store.svelte";
  import Bars from "./Bars.svelte";

  interface Props {
    store: Store;
    label: string;
    /** All rules inside each world, to show how many of them have music. */
    worlds: { name: string; triggers: Trigger[] }[];
    selected: string | undefined;
    onselect: (name: string) => void;
  }
  const { store, label, worlds, selected, onselect }: Props = $props();

  function musicIn(triggers: Trigger[]): string {
    const count = triggers.filter((trigger) => store.scene(trigger)?.music.length).length;
    return count ? store.t("places.music", { count }) : "";
  }
</script>

<nav class="cut" aria-label={label}>
  {#each worlds as { name, triggers } (name)}
    <button aria-current={name === selected ? "true" : undefined} onclick={() => onselect(name)}>
      <span class="name">{name}</span>
      <!-- In the selected world, the row of the place shows it. -->
      {#if name !== selected && triggers.some((trigger) => store.isPlaying(trigger))}<Bars />{/if}
      <span class="music">{musicIn(triggers)}</span>
    </button>
  {/each}
</nav>

<style>
  nav {
    --fill: #0b2230f2;
    padding: 7px 1px 12px;
  }
  button {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    min-height: 40px;
    padding: 4px 14px;
    text-align: left;
    border-left: 2px solid transparent;
  }
  button:hover {
    background: var(--accent-soft);
  }
  [aria-current] {
    background: var(--active);
    border-color: var(--accent);
  }
  button:focus-visible {
    outline-offset: -2px;
  }
  .name {
    flex: 1;
    font-family: var(--head);
    font-size: 17px;
    font-weight: 600;
  }
  .music {
    font-size: 12px;
    color: var(--accent);
  }
</style>
