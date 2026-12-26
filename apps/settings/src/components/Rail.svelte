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
    position: absolute;
    top: 0;
    left: 0;
    display: flex;
    flex-direction: column;
    width: var(--rail);
    background: var(--bar);
  }
  /* Below the last entry, the bar swings to the left edge of the window. */
  nav::after {
    content: "";
    position: absolute;
    top: 100%;
    width: 92px;
    height: 104px;
    background: inherit;
    clip-path: path("M0 0H92V10C92 26 84 34 72 41L22 70C9 78 2 88 0 104Z");
    pointer-events: none;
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
