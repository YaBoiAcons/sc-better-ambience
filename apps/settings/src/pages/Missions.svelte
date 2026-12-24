<script lang="ts">
  import type { MissionCategory, Trigger } from "../lib/api";
  import type { Store } from "../lib/store.svelte";
  import Content from "../components/Content.svelte";
  import Empty from "../components/Empty.svelte";
  import SceneCard from "../components/SceneCard.svelte";
  import SceneRow from "../components/SceneRow.svelte";
  import Tabs from "../components/Tabs.svelte";

  const { store }: { store: Store } = $props();
  const t = $derived(store.t);
  let tab = $state<"categories" | "titles">("categories");
  let text = $state("");
  let error = $state("");

  const categories: MissionCategory[][] = [
    ["bounty", "combat", "rescue", "investigation", "racing"],
    ["hauling", "delivery", "mining", "salvage", "other"],
  ];
  const rules = $derived(
    store.config.scenes.filter((scene) => scene.trigger.kind === "mission_title"),
  );
  const tracked = $derived(store.status?.snapshot.mission?.title);

  function add(event: SubmitEvent): void {
    event.preventDefault();
    const trigger: Trigger = { kind: "mission_title", text: text.trim() };
    if (!trigger.text) {
      error = t("titles.required");
    } else if (store.scene(trigger)) {
      error = t("titles.exists");
    } else {
      store.edit(trigger, () => {});
      store.editing = trigger;
      text = "";
      error = "";
    }
  }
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
      <form onsubmit={add}>
        <label class="label" for="contract-title">{t("titles.label")}</label>
        <div class="line">
          <input
            id="contract-title"
            class="field"
            placeholder={t("titles.placeholder")}
            aria-invalid={!!error}
            aria-describedby="contract-title-error"
            bind:value={text}
          />
          <button class="cut button">{t("titles.add")}</button>
        </div>
        <p id="contract-title-error" class="error" role="alert">{error}</p>
        {#if tracked}
          <button type="button" class="link" onclick={() => (text = tracked)}>
            {t("titles.current", { title: tracked })}
          </button>
        {/if}
      </form>
      {#if rules.length}
        <SceneCard>
          {#each rules as rule (rule.trigger)}
            <SceneRow {store} trigger={rule.trigger} />
          {/each}
        </SceneCard>
      {:else}
        <Empty title={t("titles.empty")} text={t("titles.emptyHint")} />
      {/if}
    </div>
  {/if}
</Content>

<style>
  form {
    display: grid;
    justify-items: start;
    gap: 6px;
    margin-bottom: 18px;
  }
  .line {
    display: flex;
    gap: 12px;
    width: 100%;
  }
  .line .button {
    flex: none;
  }
</style>
