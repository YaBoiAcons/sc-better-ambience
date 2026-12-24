<script lang="ts">
  import type { Store } from "./lib/store.svelte";
  import { keyOf } from "./lib/triggers";
  import Backdrop, { type View } from "./components/Backdrop.svelte";
  import Notice from "./components/Notice.svelte";
  import Rail, { type Page } from "./components/Rail.svelte";
  import SceneEditor from "./components/SceneEditor.svelte";
  import SidePanel from "./components/SidePanel.svelte";
  import TitleBar from "./components/TitleBar.svelte";
  import Missions from "./pages/Missions.svelte";
  import Places from "./pages/Places.svelte";
  import Presets from "./pages/Presets.svelte";
  import Settings from "./pages/Settings.svelte";
  import Situations from "./pages/Situations.svelte";
  import Welcome from "./pages/Welcome.svelte";

  const { store }: { store: Store } = $props();
  const t = $derived(store.t);
  const version = $derived(store.setup.version);
  let page = $state<Page>("places");
  let place = $state("Stanton");
  const view = $derived<View>(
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
  {#if store.firstRun}
    <Welcome {store} />
  {:else}
    <div class="body">
      <main>
        <Backdrop {view} />
        <SidePanel {store} title={t(`title.${page}`)} />
        <div class="page">
          {#if store.failure}
            <Notice failure>{t(`failure.${store.failure}`)}</Notice>
          {:else if !store.passphraseStored && page !== "settings"}
            <Notice>
              {t("connect.banner")}
              <button class="link" onclick={() => open("settings")}>{t("connect.open")}</button>
            </Notice>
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
        <Rail {page} {t} onselect={open} />
      </main>
    </div>
  {/if}
  <p class="version" aria-label={t("settings.version", { version })}>{version}</p>
</div>

<style>
  .window {
    position: relative;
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
    padding-left: var(--rail);
    overflow: hidden;
  }
  main > :global(.backdrop) {
    z-index: -1;
  }
  .version {
    position: absolute;
    bottom: 8px;
    left: 12px;
    font-size: 12px;
    color: var(--text-2);
    pointer-events: none;
  }
  .page {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
    padding: calc(var(--air) - 4px) 0 0 36px;
  }
  .page :global(.notice) {
    margin-right: 36px;
  }
</style>
