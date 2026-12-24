<script lang="ts">
  import type { CatalogPlace, Trigger } from "../lib/api";
  import type { Store } from "../lib/store.svelte";
  import Content from "../components/Content.svelte";
  import Empty from "../components/Empty.svelte";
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
  let search = $state("");

  const found = $derived(
    store.visited.filter((place) =>
      [place.name, ...place.path].some((name) =>
        name.toLowerCase().includes(search.trim().toLowerCase()),
      ),
    ),
  );

  /** All places inside a place, however deep. */
  function inside(name: string): CatalogPlace[] {
    return catalog
      .filter((place) => place.parent === name)
      .flatMap((place) => [place, ...inside(place.name)]);
  }

  const children = $derived(catalog.filter((place) => place.parent === system?.name));
  const worlds = $derived(children.filter((place) => inside(place.name).length > 0));
  const loose = $derived(children.filter((place) => inside(place.name).length === 0));

  // Catalog entries have no telemetry id. The service finds them by name.
  function at(name: string, id = ""): Trigger {
    return { kind: "place", place: { id, name } };
  }
</script>

<Tabs
  tabs={[
    ...systems.map(({ name }) => ({ id: name, label: name })),
    { id: "visited", label: t("tab.visited") },
    { id: "jurisdictions", label: t("tab.jurisdictions") },
  ]}
  selected={tab}
  onselect={ontab}
/>

<Content {tab} tiles={!!system}>
  {#if system}
    <div class="columns">
      <SceneCard title={system.name} subtitle={t("place.system")}>
        <SceneRow
          {store}
          trigger={at(system.name)}
          label={t("place.whole", { name: system.name })}
        />
        {#each loose as place (place.name)}
          <SceneRow {store} trigger={at(place.name)} note={t(`place.${place.kind}`)} />
        {/each}
      </SceneCard>
      {#each worlds as world (world.name)}
        <SceneCard title={world.name} subtitle={t(`place.${world.kind}`)}>
          <SceneRow
            {store}
            trigger={at(world.name)}
            label={t("place.whole", { name: world.name })}
          />
          {#each inside(world.name) as place (place.name)}
            <SceneRow {store} trigger={at(place.name)} note={t(`place.${place.kind}`)} />
          {/each}
        </SceneCard>
      {/each}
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
    margin-bottom: 16px;
  }
</style>
