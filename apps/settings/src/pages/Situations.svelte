<script lang="ts">
  import type { Trigger } from "../lib/api";
  import { SHIPS } from "../lib/names";
  import { SITUATIONS, type SituationTab } from "../lib/spots";
  import type { Store } from "../lib/store.svelte";
  import { hintOf, keyOf } from "../lib/triggers";
  import Content from "../components/Content.svelte";
  import RuleSearch from "../components/RuleSearch.svelte";
  import SceneCard from "../components/SceneCard.svelte";
  import SceneRow from "../components/SceneRow.svelte";
  import Tabs from "../components/Tabs.svelte";

  let { store, tab = $bindable() }: { store: Store; tab: SituationTab } = $props();
  const t = $derived(store.t);

  const radio: Trigger = { kind: "cockpit" };

  const tabs = Object.keys(SITUATIONS) as SituationTab[];

  /** All words of the text are in the name, like in `Vehicle::is_called` of the player. */
  function isCalled(text: string, name: string): boolean {
    const words = (from: string): string[] => from.toLowerCase().match(/[\p{L}\p{N}]+/gu) ?? [];
    const known = words(name);
    const wanted = words(text);
    return wanted.length > 0 && wanted.every((word) => known.includes(word));
  }
</script>

<Tabs
  tabs={tabs.map((id) => ({ id, label: t(`tab.${id}`) }))}
  selected={tab}
  onselect={(id) => (tab = id)}
/>

<Content {tab}>
  <div class="narrow">
    {#if tab === "controls"}
      <SceneCard>
        <SceneRow {store} trigger={radio} detail={hintOf(radio, t)} />
      </SceneCard>
    {/if}
    {#if tab === "vehicles"}
      <RuleSearch
        {store}
        kind="vehicle"
        known={SHIPS}
        current={store.status?.snapshot.vehicle?.name}
        fits={isCalled}
      />
    {:else}
      <SceneCard>
        {#each SITUATIONS[tab] as trigger (keyOf(trigger))}
          <SceneRow {store} {trigger} detail={hintOf(trigger, t)} />
        {/each}
      </SceneCard>
    {/if}
  </div>
</Content>
