<script lang="ts">
  import type { Trigger } from "../lib/api";
  import { SHIPS } from "../lib/names";
  import type { Store } from "../lib/store.svelte";
  import { hintOf, keyOf } from "../lib/triggers";
  import Content from "../components/Content.svelte";
  import RuleSearch from "../components/RuleSearch.svelte";
  import SceneCard from "../components/SceneCard.svelte";
  import SceneRow from "../components/SceneRow.svelte";
  import Tabs from "../components/Tabs.svelte";

  const { store }: { store: Store } = $props();
  const t = $derived(store.t);

  const situations = {
    action: [
      { kind: "combat" },
      { kind: "downed" },
      { kind: "dead" },
      { kind: "weak" },
      { kind: "radiation" },
      { kind: "wanted" },
    ],
    controls: [
      { kind: "quantum_prepare" },
      { kind: "quantum_travel" },
      { kind: "quantum_arrival" },
      { kind: "activity", activity: "mining" },
      { kind: "activity", activity: "salvage" },
      { kind: "activity", activity: "refueling" },
      { kind: "activity", activity: "scanning" },
      { kind: "activity", activity: "turret" },
      { kind: "activity", activity: "stealth" },
    ],
    surroundings: [
      { kind: "space" },
      { kind: "atmosphere" },
      { kind: "landed" },
      { kind: "driving" },
      { kind: "on_foot" },
      { kind: "eva" },
      { kind: "cold" },
      { kind: "hot" },
      { kind: "armistice" },
    ],
    vehicles: [],
    general: [{ kind: "main_menu" }, { kind: "loading" }, { kind: "anywhere" }],
  } satisfies Record<string, Trigger[]>;

  const radio: Trigger = { kind: "cockpit" };

  type Tab = keyof typeof situations;
  const tabs = Object.keys(situations) as Tab[];
  let tab = $state<Tab>("action");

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
        {#each situations[tab] as trigger (keyOf(trigger))}
          <SceneRow {store} {trigger} detail={hintOf(trigger, t)} />
        {/each}
      </SceneCard>
    {/if}
  </div>
</Content>
