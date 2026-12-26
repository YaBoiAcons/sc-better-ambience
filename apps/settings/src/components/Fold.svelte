<!--
  A card of a grid that opens over the whole width below its row. The grid has to fill its gaps
  (`grid-auto-flow: dense`), so that the next cards stay where they are.
-->
<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import type { Trigger } from "../lib/api";
  import { lasting } from "../lib/motion";
  import type { Store } from "../lib/store.svelte";
  import Bars from "./Bars.svelte";
  import Icon from "./Icon.svelte";

  interface Props {
    store: Store;
    title: string;
    subtitle: string;
    /** All rules inside. The closed card shows how many of them have music. */
    triggers: Trigger[];
    open: boolean;
    ontoggle: () => void;
    children: Snippet;
  }
  const { store, title, subtitle, triggers, open, ontoggle, children }: Props = $props();
  const id = $props.id();
  const t = $derived(store.t);
  const count = $derived(triggers.filter((trigger) => store.scene(trigger)?.music.length).length);
  const playing = $derived(triggers.some((trigger) => store.isPlaying(trigger)));
  let panel = $state<HTMLElement>();

  async function toggle(): Promise<void> {
    ontoggle();
    await tick();
    panel?.scrollIntoView({ block: "nearest", behavior: lasting(1) ? "smooth" : "instant" });
  }
</script>

<h2 class={["cut", { open }]}>
  <button aria-expanded={open} aria-controls={open ? id : undefined} onclick={toggle}>
    <span class="name">
      {title}{#if playing}{" "}<span class="playing"><Bars /></span>{/if}
      <span class="note">
        {subtitle}{#if count}{" · "}<span class="music">{t("fold.music", { count })}</span>{/if}
      </span>
    </span>
    <Icon name={open ? "up" : "down"} />
  </button>
</h2>
{#if open}
  <section {id} class="cut" aria-label={title} bind:this={panel}>{@render children()}</section>
{/if}

<style>
  h2 {
    --fill: #0b2230f2;
    display: grid;
    font-size: 18px;
  }
  h2.open {
    --edge: var(--accent);
    --fill: var(--active);
  }
  button {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 62px;
    padding: 8px 12px 8px 16px;
    text-align: left;
    color: var(--text);
  }
  button:hover {
    background: var(--accent-soft);
  }
  button:focus-visible {
    outline-offset: -2px;
  }
  button > :global(svg) {
    flex: none;
    color: var(--accent);
  }
  .name {
    flex: 1;
    min-width: 0;
    line-height: 1.25;
    overflow-wrap: anywhere;
  }
  .note {
    display: block;
    font-family: var(--body);
    font-size: 12px;
    font-weight: 400;
    color: var(--text-3);
  }
  .music {
    color: var(--accent);
  }
  .playing {
    display: inline-block;
    margin-left: 4px;
    color: var(--good);
  }
  section {
    --fill: #0b2230f2;
    grid-column: 1 / -1;
    padding: 9px 1px 12px;
    /* The card above stays in sight. */
    scroll-margin-top: 80px;
    animation: unfold 0.24s cubic-bezier(0.2, 0.7, 0.3, 1) backwards;
  }
  @keyframes unfold {
    from {
      transform: translateY(-10px);
      opacity: 0;
    }
  }
</style>
