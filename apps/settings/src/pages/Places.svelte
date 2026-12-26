<script lang="ts">
  import type { CatalogPlace, Trigger } from "../lib/api";
  import { searchIn } from "../lib/search";
  import type { Store } from "../lib/store.svelte";
  import { keyOf } from "../lib/triggers";
  import Content from "../components/Content.svelte";
  import Empty from "../components/Empty.svelte";
  import SceneCard from "../components/SceneCard.svelte";
  import SceneRow from "../components/SceneRow.svelte";
  import Tabs from "../components/Tabs.svelte";
  import WorldList from "../components/WorldList.svelte";

  interface Props {
    store: Store;
    tab: string;
    ontab: (tab: string) => void;
  }
  const { store, tab, ontab }: Props = $props();
  const t = $derived(store.t);
  const catalog = $derived(store.setup.catalog);
  const systems = $derived(catalog.filter((place) => place.kind === "system"));
  const system = $derived(systems.find((place) => place.name === tab));
  /** The order of the places on the right. */
  const KINDS = ["city", "station", "moon", "gateway", "rest_stop", "belt"] as const;
  /** As many as fit into the window without scrolling. */
  const MOST_RESULTS = 8;
  let search = $state("");

  const found = $derived(
    store.visited.filter((place) =>
      [place.name, ...place.path].some((name) =>
        name.toLowerCase().includes(search.trim().toLowerCase()),
      ),
    ),
  );

  /** The star system and its planets, each with the places inside or near it. */
  const worlds = $derived.by(() => {
    if (!system) return [];
    const children = childrenOf(system.name);
    const planets = children.filter(isWorld);
    return [
      worldOf(
        system,
        children.filter((place) => !isWorld(place)),
      ),
      ...planets.map((planet) => worldOf(planet, inside(planet.name))),
    ];
  });

  function childrenOf(name: string): CatalogPlace[] {
    return catalog.filter(({ parent }) => parent === name);
  }

  function inside(name: string): CatalogPlace[] {
    return childrenOf(name).flatMap((place) => [place, ...inside(place.name)]);
  }

  function isWorld({ name, kind }: CatalogPlace): boolean {
    return kind === "planet" || childrenOf(name).length > 0;
  }

  function worldOf({ name }: CatalogPlace, places: CatalogPlace[]) {
    return {
      name,
      triggers: [at(name), ...places.map(ruleFor)],
      groups: KINDS.map((group) => ({
        kind: group,
        places: places.filter((place) => place.kind === group),
      })).filter((group) => group.places.length > 0),
    };
  }

  /** What the player selected in each star system. At first it's the system itself. */
  const selected = $state<Record<string, string>>({});
  const world = $derived(worlds.find(({ name }) => name === selected[tab]) ?? worlds[0]);

  // Catalog entries have no telemetry id. The service finds them by name.
  function at(name: string, id = ""): Trigger {
    return { kind: "place", place: { id, name } };
  }

  /** What the place is, unless its name says so already. */
  function noteOf({ name, kind }: CatalogPlace): string {
    const note = t(`place.${kind}`);
    return name.includes(note) ? "" : note;
  }

  /** Two star systems can have a gateway with the same name. */
  function ruleFor({ name, kind, parent }: CatalogPlace): Trigger {
    if (kind !== "gateway" || !parent) return at(name);
    return { kind: "place", place: { id: "", name }, system: parent };
  }

  function pathOf({ parent }: CatalogPlace): string[] {
    const place = catalog.find(({ name }) => name === parent);
    return place ? [...pathOf(place), place.name] : [];
  }

  /** Everything that the search finds: the known places and the ones that only the game knows. */
  const everywhere = $derived([
    ...catalog.map((place) => ({
      name: place.name,
      trigger: ruleFor(place),
      note: noteOf(place),
      path: pathOf(place),
    })),
    ...store.visited
      .filter(({ name }) => !catalog.some((place) => place.name === name))
      .map(({ id, name, path }) => ({ name, trigger: at(name, id), note: "", path })),
  ]);
  const find = $derived(searchIn([...new Set(everywhere.map(({ name }) => name))]));
  const matches = $derived(system ? find(search, MOST_RESULTS) : []);
  const results = $derived(
    matches
      .flatMap(({ text }) => everywhere.filter(({ name }) => name === text))
      .slice(0, MOST_RESULTS),
  );

  async function forget(): Promise<void> {
    if (await store.attempt(() => store.api.forgetPlaces())) store.visited = [];
  }

  function steer(event: KeyboardEvent): void {
    if (event.isComposing || !search) return;
    if (event.key === "Escape") {
      search = "";
    } else if (event.key === "Enter" && matches[0]?.complete && results[0]) {
      store.editing = results[0].trigger;
    } else {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
  }
</script>

<Tabs
  tabs={[
    ...systems.map(({ name }) => ({ id: name, label: name })),
    { id: "visited", label: t("tab.visited") },
    { id: "jurisdictions", label: t("tab.jurisdictions") },
  ]}
  selected={tab}
  onselect={(id) => {
    search = "";
    ontab(id);
  }}
/>

<Content {tab}>
  {#if world}
    <div class="split">
      <div class="side">
        <input
          class="field"
          type="search"
          aria-label={t("places.find")}
          placeholder={t("places.find")}
          autocomplete="off"
          spellcheck="false"
          data-editing
          bind:value={search}
          onkeydown={steer}
        />
        <WorldList
          {store}
          label={tab}
          {worlds}
          selected={search.trim() ? undefined : world.name}
          onselect={(name) => {
            search = "";
            selected[tab] = name;
          }}
        />
      </div>
      {#if results.length}
        <SceneCard title={t(matches[0]?.complete ? "search.matches" : "search.similar")}>
          {#each results as { name, trigger, note, path } (keyOf(trigger))}
            <SceneRow {store} {trigger} label={name} {note} detail={path.join(" › ")} />
          {/each}
        </SceneCard>
      {:else if search.trim()}
        <p class="muted">{t("places.unknown", { text: search.trim() })}</p>
      {:else}
        {#key world.name}
          <section class="world" aria-label={world.name}>
            <SceneCard>
              <h3 class="label">{t("places.general")}</h3>
              <SceneRow
                {store}
                trigger={at(world.name)}
                label={t("place.whole", { name: world.name })}
              />
            </SceneCard>
            {#each world.groups as { kind, places } (kind)}
              <SceneCard>
                <h3 class="label">{t(`places.${kind}`)}</h3>
                {#each places as place (place.name)}
                  <SceneRow {store} trigger={ruleFor(place)} label={place.name} />
                {/each}
              </SceneCard>
            {/each}
          </section>
        {/key}
      {/if}
    </div>
  {:else if tab === "jurisdictions"}
    <div class="narrow">
      <SceneCard>
        {#each store.setup.jurisdictions as name (name)}
          <SceneRow {store} trigger={{ kind: "jurisdiction", place: { id: "", name } }} />
        {/each}
      </SceneCard>
    </div>
  {:else if store.visited.length === 0}
    <Empty title={t("places.visitedEmpty")} text={t("places.visitedEmptyHint")} />
  {:else}
    <div class="narrow">
      <input
        class="field"
        type="search"
        aria-label={t("places.search")}
        placeholder={t("places.search")}
        bind:value={search}
      />
      {#if found.length}
        <SceneCard>
          <div class="stored">
            <span>{t("places.stored", { count: store.visited.length })}</span>
            <button class="link danger" onclick={forget}>{t("places.forget")}</button>
          </div>
          {#each found as place (place.id)}
            <SceneRow {store} trigger={at(place.name, place.id)} detail={place.path.join(" › ")} />
          {/each}
        </SceneCard>
      {:else}
        <p class="muted">{t("places.noMatch", { text: search.trim() })}</p>
      {/if}
    </div>
  {/if}
</Content>

<style>
  .field {
    margin-bottom: 12px;
  }
  /* The editor opens to the right of it, so no place gets covered in the usual window. */
  .split {
    display: grid;
    grid-template-columns: 250px minmax(0, 1fr);
    gap: 12px;
    align-items: start;
    max-width: 900px;
  }
  .side {
    position: sticky;
    top: 0;
  }
  .world {
    columns: 260px;
    column-gap: 12px;
    animation: show 0.2s ease-out;
  }
  @keyframes show {
    from {
      transform: translateX(10px);
      opacity: 0;
    }
  }
  .world > :global(.cut) {
    margin-bottom: 12px;
  }
  .stored {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 4px 20px;
    margin-bottom: 8px;
    padding: 4px 16px 12px;
    font-size: 13px;
    color: var(--text-3);
    border-bottom: 1px solid var(--line);
  }
  .stored .link {
    font-size: 14px;
  }
  h3 {
    margin: 4px 16px 2px;
    color: var(--accent);
  }
</style>
