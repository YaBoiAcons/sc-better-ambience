<script lang="ts">
  import type { Trigger } from "../lib/api";
  import type { Store } from "../lib/store.svelte";
  import { hintOf, keyOf } from "../lib/triggers";
  import Content from "../components/Content.svelte";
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
      { kind: "quantum_travel" },
      { kind: "activity", activity: "mining" },
      { kind: "activity", activity: "salvage" },
      { kind: "activity", activity: "refueling" },
    ],
    surroundings: [
      { kind: "space" },
      { kind: "atmosphere" },
      { kind: "landed" },
      { kind: "on_foot" },
      { kind: "eva" },
      { kind: "armistice" },
    ],
    general: [{ kind: "main_menu" }, { kind: "loading" }, { kind: "anywhere" }],
  } satisfies Record<string, Trigger[]>;

  const radio: Trigger = { kind: "cockpit" };

  type Tab = keyof typeof situations;
  const tabs = Object.keys(situations) as Tab[];
  let tab = $state<Tab>("action");
</script>

<Tabs
  tabs={tabs.map((id) => ({ id, label: t(`tab.${id}`) }))}
  selected={tab}
  onselect={(id) => (tab = id)}
/>

<Content {tab}>
  <div class="narrow">
    {#if tab === "action"}
      <SceneCard>
        <SceneRow {store} trigger={radio} detail={hintOf(radio, t)} />
      </SceneCard>
    {/if}
    <SceneCard>
      {#each situations[tab] as trigger (keyOf(trigger))}
        <SceneRow {store} {trigger} detail={hintOf(trigger, t)} />
      {/each}
    </SceneCard>
  </div>
</Content>
