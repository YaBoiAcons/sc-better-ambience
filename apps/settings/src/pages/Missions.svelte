<script lang="ts">
  import type { MissionCategory } from "../lib/api";
  import { CONTRACTS } from "../lib/names";
  import type { MissionTab } from "../lib/spots";
  import type { Store } from "../lib/store.svelte";
  import Content from "../components/Content.svelte";
  import RuleSearch from "../components/RuleSearch.svelte";
  import SceneCard from "../components/SceneCard.svelte";
  import SceneRow from "../components/SceneRow.svelte";
  import Tabs from "../components/Tabs.svelte";

  let { store, tab = $bindable() }: { store: Store; tab: MissionTab } = $props();
  const t = $derived(store.t);

  const categories: MissionCategory[][] = [
    ["bounty", "combat", "rescue", "investigation", "racing"],
    ["hauling", "delivery", "mining", "salvage", "other"],
  ];
</script>

<Tabs
  tabs={[
    { id: "categories", label: t("tab.categories") },
    { id: "titles", label: t("tab.titles") },
  ]}
  selected={tab}
  onselect={(id) => (tab = id)}
/>

<Content {tab} tiles={tab === "categories"}>
  {#if tab === "categories"}
    <div class="columns">
      {#each categories as group (group[0])}
        <SceneCard>
          {#each group as category (category)}
            <SceneRow {store} trigger={{ kind: "mission", category }} />
          {/each}
        </SceneCard>
      {/each}
      <SceneCard>
        <SceneRow {store} trigger={{ kind: "any_mission" }} detail={t("hint.any_mission")} />
      </SceneCard>
    </div>
  {:else}
    <div class="narrow">
      <RuleSearch
        {store}
        kind="mission_title"
        known={CONTRACTS}
        current={store.status?.snapshot.mission?.title}
        fits={(text, title) => title.toLowerCase().includes(text.toLowerCase())}
      />
    </div>
  {/if}
</Content>
