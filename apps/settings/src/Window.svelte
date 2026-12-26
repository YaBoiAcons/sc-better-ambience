<script lang="ts">
  import { tick } from "svelte";
  import type { Problem, Trigger } from "./lib/api";
  import { spotOf, type MissionTab, type SituationTab } from "./lib/spots";
  import type { Store } from "./lib/store.svelte";
  import Backdrop from "./components/Backdrop.svelte";
  import Notice from "./components/Notice.svelte";
  import PlayerBar from "./components/PlayerBar.svelte";
  import Rail, { type Page } from "./components/Rail.svelte";
  import SceneEditor from "./components/SceneEditor.svelte";
  import TitleBar from "./components/TitleBar.svelte";
  import Missions from "./pages/Missions.svelte";
  import Places, { type PlacesView } from "./pages/Places.svelte";
  import Presets from "./pages/Presets.svelte";
  import Settings, { type SettingsTab } from "./pages/Settings.svelte";
  import Situations from "./pages/Situations.svelte";
  import Welcome from "./pages/Welcome.svelte";

  const { store }: { store: Store } = $props();
  const t = $derived(store.t);
  const version = $derived(store.setup.version);
  let page = $state<Page>("places");
  let places = $state<PlacesView>({ tab: "Stanton", worlds: {}, search: "" });
  let missions = $state<MissionTab>("categories");
  let situations = $state<SituationTab>("action");
  let settings = $state<SettingsTab>("connection");
  let content = $state<HTMLElement>();
  let pressed = false;

  $effect(() => {
    document.documentElement.lang = store.language;
  });

  function open(next: Page): void {
    page = next;
    places.search = "";
    store.editing = null;
  }

  /** Opens a rule at its place in the window. */
  async function show(rule: Trigger): Promise<void> {
    const spot = spotOf(rule, store.setup.catalog);
    open(spot.page);
    if (spot.page === "places") {
      places.tab = spot.tab;
      if (spot.world) places.worlds[spot.tab] = spot.world;
    } else if (spot.page === "missions") {
      missions = spot.tab;
    } else {
      situations = spot.tab;
    }
    store.editing = rule;
    await tick();
    content?.querySelector(".row.open")?.scrollIntoView({ block: "center", inline: "nearest" });
  }

  function describe(problem: Problem): string {
    return problem.kind === "unreadable_track"
      ? t("problem.unreadable_track", { name: problem.name })
      : t(`problem.${problem.kind}`);
  }

  /** Whether this happened in the editor or on a row, which open and close it on their own. */
  function isEditing(event: Event): boolean {
    return event.composedPath().some((node) => node instanceof HTMLElement && "editing" in node.dataset);
  }

  /** Closes the editor after a click next to it, but not after a drag that began in it. */
  function leaveEditor(event: MouseEvent): void {
    if (content && event.composedPath().includes(content) && !pressed && !isEditing(event)) {
      store.editing = null;
    }
  }
</script>

<svelte:document oncontextmenu={(event) => event.preventDefault()} />
<svelte:window onpointerdown={(event) => (pressed = isEditing(event))} onclick={leaveEditor} />

<div class="window">
  <TitleBar {store} />
  {#if store.firstRun}
    <Welcome {store} />
    {@render edition()}
  {:else}
    <div class="body">
      <main bind:this={content}>
        <Backdrop />
        <div class="page">
          <h1>{t(`title.${page}`)}</h1>
          {#if page === "places"}
            <Places {store} bind:view={places} />
          {:else if page === "missions"}
            <Missions {store} bind:tab={missions} />
          {:else if page === "situations"}
            <Situations {store} bind:tab={situations} />
          {:else if page === "presets"}
            <Presets {store} />
          {:else}
            <Settings {store} tab={settings} ontab={(tab) => (settings = tab)} />
          {/if}
          <div class="notices">
            {#if store.updating}
              <Notice icon="download">{t("update.installing")}</Notice>
            {:else if store.update}
              <Notice icon="download">
                {t("update.available", { version: store.update.version })}
                <button class="link" onclick={() => store.postponeUpdate()}>{t("update.later")}</button>
                <button class="link" onclick={() => void store.installUpdate()}>
                  {t(store.update.installable ? "update.install" : "update.download")}
                </button>
              </Notice>
            {/if}
            {#if store.failure}
              <Notice failure>{t(`failure.${store.failure}`)}</Notice>
            {:else if !store.passphraseStored && page !== "settings"}
              <Notice>
                {t("connect.banner")}
                <button class="link" onclick={() => open("settings")}>{t("connect.open")}</button>
              </Notice>
            {/if}
            {#if store.status?.problem}
              <Notice>{describe(store.status.problem)}</Notice>
            {/if}
          </div>
        </div>
        {#if store.editing}
          <SceneEditor {store} trigger={store.editing} />
        {/if}
        <Rail {page} {t} onselect={open} />
        {@render edition()}
      </main>
    </div>
    <PlayerBar
      {store}
      onrule={(rule) => void show(rule)}
      onsettings={() => {
        settings = "playback";
        open("settings");
      }}
    />
  {/if}
</div>

{#snippet edition()}
  <p class="version" aria-label={t("settings.version", { version })}>{version}</p>
{/snippet}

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
    /* Unlike a hidden overflow, it can't be scrolled when a rule is brought into view. */
    overflow: clip;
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
  /* The title, the tabs, the content and the notices. */
  .page {
    display: grid;
    flex: 1;
    grid-template: calc(var(--air) + 30px) auto minmax(0, 1fr) auto / minmax(0, 1fr);
    min-width: 0;
    padding-left: 36px;
  }
  h1 {
    align-self: end;
    font-size: 33px;
    font-weight: 700;
    line-height: 38px;
    white-space: nowrap;
    text-shadow: 0 2px 14px #06141c99;
  }
  /* They sit above the player, so the tabs and the cards stay where they are. */
  .notices {
    display: grid;
    gap: 8px;
    padding-right: 36px;
  }
  .notices > :global(:last-child) {
    margin-bottom: 14px;
  }
</style>
