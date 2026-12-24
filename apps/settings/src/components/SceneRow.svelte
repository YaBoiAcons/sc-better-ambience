<script lang="ts">
  import type { Trigger } from "../lib/api";
  import type { Store } from "../lib/store.svelte";
  import { keyOf, labelOf } from "../lib/triggers";
  import Icon from "./Icon.svelte";

  interface Props {
    store: Store;
    trigger: Trigger;
    label?: string;
    /** A short note next to the name. */
    note?: string;
    detail?: string;
  }
  const { store, trigger, label, note, detail }: Props = $props();
  const t = $derived(store.t);
  const scene = $derived(store.scene(trigger));
  const count = $derived(scene?.music.length ?? 0);
  const remark = $derived(note ?? (count && scene?.combat_only ? t("card.combatOnly") : ""));
  const playing = $derived(store.isPlaying(trigger));
  const open = $derived(!!store.editing && keyOf(store.editing) === keyOf(trigger));
</script>

<button
  class={["row", { filled: count > 0, open }]}
  data-editing
  onclick={() => (store.editing = open ? null : trigger)}
>
  <span class="name">
    <span class="title">
      {label ?? labelOf(trigger, t)}{#if remark}{" "}<span class="note">{remark}</span>{/if}
    </span>
    {#if detail}<span class="detail">{detail}</span>{/if}
  </span>
  <span class={["state", { playing, off: scene && !scene.enabled }]}>
    {#if playing}
      <span class="bars" aria-hidden="true"><i></i><i></i><i></i></span>{t("card.playing")}
    {:else if count > 0 && !scene?.enabled}
      {t("card.off")}
    {:else if count === 1}
      {t("card.one")}
    {:else if count > 1}
      {t("card.many", { count })}
    {:else}
      <Icon name="plus" size={16} /><span class="none">{t("card.empty")}</span>
    {/if}
  </span>
</button>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    min-height: 38px;
    padding: 6px 14px;
    text-align: left;
    border-left: 2px solid transparent;
  }
  .row:hover,
  .open {
    background: var(--accent-soft);
  }
  .open {
    border-color: var(--accent);
  }
  .row:focus-visible {
    outline-offset: -2px;
  }
  .name {
    flex: 1;
    min-width: 0;
  }
  .title,
  .detail {
    display: block;
  }
  .title {
    line-height: 1.3;
    overflow-wrap: anywhere;
    color: var(--text-2);
  }
  .filled .title {
    color: var(--text);
    font-weight: 600;
  }
  .note {
    display: inline-block;
    font-weight: 400;
  }
  .note,
  .detail {
    font-size: 12px;
    color: var(--text-3);
  }
  .state {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    flex: none;
    font-size: 13px;
    color: var(--text-3);
  }
  .filled .state {
    color: var(--accent);
  }
  .state.playing {
    color: var(--good);
  }
  .filled .state.off {
    color: var(--text-3);
  }
  .none {
    display: none;
  }
  .row:hover .none {
    display: inline;
  }
  .bars {
    display: inline-flex;
    align-items: end;
    gap: 2px;
    height: 12px;
  }
  .bars i {
    width: 3px;
    height: 100%;
    background: var(--good);
    transform-origin: bottom;
    animation: beat 0.9s ease-in-out infinite alternate;
  }
  .bars i:nth-child(2) {
    animation-delay: -0.5s;
  }
  .bars i:nth-child(3) {
    animation-delay: -0.25s;
  }
  @keyframes beat {
    from {
      transform: scaleY(0.25);
    }
  }
</style>
