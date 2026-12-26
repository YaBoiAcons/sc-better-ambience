<script lang="ts">
  import type { CatalogPlace, Trigger } from "../lib/api";
  import { searchIn } from "../lib/search";
  import type { Store } from "../lib/store.svelte";
  import { keyOf } from "../lib/triggers";
  import Content from "../components/Content.svelte";
  import Empty from "../components/Empty.svelte";
  import Fold from "../components/Fold.svelte";
  import SceneCard from "../components/SceneCard.svelte";
  import SceneRow from "../components/SceneRow.svelte";
  import Tabs from "../components/Tabs.svelte";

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

  /** All places inside a place, however deep. Rest stops are only near it and have their own card. */
  function inside(name: string): CatalogPlace[] {
    return catalog
      .filter((place) => place.parent === name && place.kind !== "rest_stop")
      .flatMap((place) => [place, ...inside(place.name)]);
  }

  /** The places of a card: the ones inside a world, and the rest stops near it. */
  interface Group {
    title: string;
    subtitle: string;
    /** The planet or star system itself, for music everywhere in it. */
    whole?: string;
    places: CatalogPlace[];
    stops: CatalogPlace[];
  }

  const groups = $derived.by((): Group[] => {
    if (!system) return [];
    const { name } = system;
    const children = inside(name).filter(({ parent }) => parent === name);
    const isWorld = (place: CatalogPlace) =>
      place.kind === "planet" || inside(place.name).length > 0;
    const loose = children.filter((place) => !isWorld(place));
    const list = (title: string, places: CatalogPlace[]): Group => ({
      title,
      subtitle: name,
      places,
      stops: [],
    });
    return [
      {
        title: name,
        subtitle: t("place.system"),
        whole: name,
        places: loose.filter(({ kind }) => kind !== "station"),
        stops: [],
      },
      ...children.filter(isWorld).map((world) => ({
        title: world.name,
        subtitle: t(`place.${world.kind}`),
        whole: world.name,
        places: inside(world.name),
        stops: stopsNear(world.name),
      })),
      // Stations and rest stops far away from any planet.
      list(
        t("place.stations"),
        loose.filter(({ kind }) => kind === "station"),
      ),
      list(t("place.restStops"), stopsNear(name)),
    ].filter(({ whole, places }) => whole || places.length > 0);
  });

  function stopsNear(name: string): CatalogPlace[] {
    return catalog.filter((place) => place.parent === name && place.kind === "rest_stop");
  }

  function triggersOf(whole: string | undefined, places: CatalogPlace[]): Trigger[] {
    return [...(whole ? [at(whole)] : []), ...places.map(ruleFor)];
  }

  /** The card that the player opened or closed in each star system. At first it's the first planet. */
  const opened = $state<Record<string, string | null>>({});
  const open = $derived(
    opened[tab] === undefined ? groups.find(({ stops }) => stops.length)?.title : opened[tab],
  );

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
  {#if system}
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
    {#if results.length}
      <div class="narrow">
        <SceneCard title={t(matches[0]?.complete ? "search.matches" : "search.similar")}>
          {#each results as { name, trigger, note, path } (keyOf(trigger))}
            <SceneRow {store} {trigger} label={name} {note} detail={path.join(" › ")} />
          {/each}
        </SceneCard>
      </div>
    {:else if search.trim()}
      <p class="muted">{t("places.unknown", { text: search.trim() })}</p>
    {:else}
      <div class="folds">
        {#each groups as { title, subtitle, whole, places, stops } (title)}
          {#if whole && !places.length && !stops.length}
            <div class="cut single">
              <SceneRow {store} trigger={at(whole)} label={title} detail={subtitle} />
            </div>
          {:else}
            <Fold
              {store}
              {title}
              {subtitle}
              triggers={triggersOf(whole, [...places, ...stops])}
              open={open === title}
              ontoggle={() => (opened[tab] = open === title ? null : title)}
            >
              <div class="places">
                {#if whole}
                  <SceneRow
                    {store}
                    trigger={at(whole)}
                    label={t("place.whole", { name: whole })}
                  />
                {/if}
                {#each places as place (place.name)}
                  <SceneRow
                    {store}
                    trigger={ruleFor(place)}
                    label={place.name}
                    note={whole ? noteOf(place) : ""}
                  />
                {/each}
              </div>
              {#if stops.length}
                <h3 class="label">{t("place.restStops")}</h3>
                <div class="places">
                  {#each stops as place (place.name)}
                    <SceneRow {store} trigger={at(place.name)} />
                  {/each}
                </div>
              {/if}
            </Fold>
          {/if}
        {/each}
      </div>
    {/if}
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
    margin-bottom: 14px;
  }
  .folds {
    display: grid;
    /* Three cards in the smallest window, five in the usual one. */
    grid-template-columns: repeat(auto-fill, minmax(178px, 1fr));
    /* The cards after an open one fill the row above it. */
    grid-auto-flow: dense;
    gap: 12px;
  }
  .single {
    --fill: #0b2230f2;
    display: grid;
  }
  /* A planet without known places looks like the cards that open. */
  .single :global(.title) {
    font-family: var(--head);
    font-size: 18px;
    font-weight: 600;
    line-height: 1.25;
    color: var(--text);
  }
  .single :global(.detail) {
    line-height: 1.25;
  }
  .places {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
  }
  h3 {
    margin: 10px 16px 2px;
  }
</style>
