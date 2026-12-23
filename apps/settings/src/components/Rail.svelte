<script lang="ts" module>
  export type Page = "places" | "missions" | "situations" | "presets" | "settings";
</script>

<script lang="ts">
  import type { Translate } from "../lib/i18n";
  import Icon, { type IconName } from "./Icon.svelte";

  interface Props {
    page: Page;
    t: Translate;
    onselect: (page: Page) => void;
  }
  const { page, t, onselect }: Props = $props();
  const items: { page: Page; icon: IconName }[] = [
    { page: "places", icon: "planet" },
    { page: "missions", icon: "contract" },
    { page: "situations", icon: "pulse" },
    { page: "presets", icon: "playlist" },
    { page: "settings", icon: "sliders" },
  ];
</script>

<nav>
  {#each items as item (item.page)}
    <button aria-current={item.page === page ? "page" : undefined} onclick={() => onselect(item.page)}>
      <Icon name={item.icon} size={26} />
      {t(`nav.${item.page}`)}
    </button>
  {/each}
</nav>

<style>
  nav {
    display: flex;
    flex: none;
    flex-direction: column;
    width: 92px;
    background: var(--bar);
    clip-path: polygon(0 0, 100% 0, 100% calc(100% - 92px), 0 100%);
  }
  button {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    height: 84px;
    border-left: 3px solid transparent;
    border-right: 3px solid transparent;
    font-family: var(--head);
    font-size: 14px;
    font-weight: 600;
    color: var(--text-2);
  }
  button:hover {
    color: var(--text);
  }
  button:focus-visible {
    outline-offset: -4px;
  }
  [aria-current] {
    color: var(--text);
    background: var(--active);
    border-left-color: var(--accent);
  }
</style>
