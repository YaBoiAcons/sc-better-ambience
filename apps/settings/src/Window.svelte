<script lang="ts">
  import type { Store } from "./lib/store.svelte";
  import { keyOf } from "./lib/triggers";
  import Backdrop from "./components/Backdrop.svelte";
  import Icon from "./components/Icon.svelte";
  import Rail, { type Page } from "./components/Rail.svelte";
  import SceneEditor from "./components/SceneEditor.svelte";
  import SidePanel from "./components/SidePanel.svelte";
  import TitleBar from "./components/TitleBar.svelte";
  import Missions from "./pages/Missions.svelte";
  import Places from "./pages/Places.svelte";
  import Presets from "./pages/Presets.svelte";
  import Settings from "./pages/Settings.svelte";
  import Situations from "./pages/Situations.svelte";

  const { store }: { store: Store } = $props();
  const t = $derived(store.t);
  let page = $state<Page>("places");
  let place = $state("Stanton");
  const tint = $derived(
    page === "places" && place === "Pyro"
      ? "pyro"
      : page === "places" && place === "Nyx"
        ? "nyx"
        : "stanton",
  );

  $effect(() => {
    document.documentElement.lang = store.language;
  });

  function open(next: Page): void {
    page = next;
    store.editing = null;
  }
</script>

<svelte:document oncontextmenu={(event) => event.preventDefault()} />

<div class="window">
  <TitleBar {store} />
  <div class="body">
    <Rail {page} {t} onselect={open} />
    <main>
      <Backdrop {tint} />
      <SidePanel {store} title={t(`title.${page}`)} />
      <div class="page">
        {#if store.failure}
          <p class="notice failure" role="alert">
            <Icon name="warning" />{t(`failure.${store.failure}`)}
          </p>
        {:else if !store.passphraseStored && page !== "settings"}
          <p class="notice">
            <Icon name="warning" />{t("connect.banner")}
            <button class="link" onclick={() => open("settings")}>{t("connect.open")}</button>
          </p>
        {/if}
        {#if page === "places"}
          <Places {store} tab={place} ontab={(tab) => (place = tab)} />
        {:else if page === "missions"}
          <Missions {store} />
        {:else if page === "situations"}
          <Situations {store} />
        {:else if page === "presets"}
          <Presets {store} />
        {:else}
          <Settings {store} />
        {/if}
      </div>
      {#if store.editing}
        {#key keyOf(store.editing)}
          <SceneEditor {store} trigger={store.editing} />
        {/key}
      {/if}
    </main>
  </div>
</div>

<style>
  .window {
    display: flex;
    flex-direction: column;
    height: 100%;
  }
  .body {
    display: flex;
    flex: 1;
    min-height: 0;
  }
  main {
    position: relative;
    isolation: isolate;
    display: flex;
    flex: 1;
    min-width: 0;
    overflow: hidden;
  }
  main > :global(.backdrop) {
    z-index: -1;
  }
  .page {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
    padding: 30px 0 0 36px;
  }
  .page :global(.content) {
    flex: 1;
    min-height: 0;
    margin-top: 18px;
    padding: 0 26px 12px 0;
    overflow-y: auto;
    scrollbar-gutter: stable;
  }
  .page :global(.columns) {
    columns: 250px;
    column-gap: 18px;
  }
  .page :global(.narrow) {
    max-width: 640px;
  }
  .notice {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 0 36px 14px 0;
    padding: 10px 14px;
    background: #0b2230ee;
    border-left: 3px solid var(--accent);
    border-radius: 0 4px 4px 0;
  }
  .notice .link {
    margin-left: auto;
  }
  .notice :global(svg) {
    flex: none;
    color: var(--accent);
  }
  .failure {
    border-color: var(--bad);
  }
  .failure :global(svg) {
    color: var(--bad);
  }
</style>
