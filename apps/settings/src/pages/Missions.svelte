<script lang="ts">
  import type { MissionCategory, Trigger } from "../lib/api";
  import { CONTRACTS } from "../lib/contracts";
  import { searchIn } from "../lib/search";
  import type { Store } from "../lib/store.svelte";
  import Content from "../components/Content.svelte";
  import Empty from "../components/Empty.svelte";
  import Icon from "../components/Icon.svelte";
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

  // The game can show titles that the list lacks, for example in another language.
  const titles = $derived(
    tracked && !CONTRACTS.includes(tracked) ? [tracked, ...CONTRACTS] : CONTRACTS,
  );
  const search = $derived(searchIn(titles));
  const matches = $derived(search(text, 8));
  /** How many titles contain exactly what was typed, compared like the player does it. */
  const covered = $derived.by(() => {
    const part = text.trim().toLowerCase();
    return part ? titles.filter((title) => title.toLowerCase().includes(part)).length : 0;
  });
  /** The suggestion that the arrow keys chose. */
  let chosen = $state<number | null>(null);
  // A text with a typing error would never fit a contract, so Enter takes the best suggestion.
  const active = $derived(chosen ?? (!covered && matches[0]?.complete ? 0 : -1));

  $effect(() => {
    if (chosen === null) return;
    document.getElementById(`contract-match-${chosen}`)?.scrollIntoView({ block: "nearest" });
  });

  function ruleFor(title: string): Trigger {
    return { kind: "mission_title", text: title };
  }

  function open(trigger: Trigger): void {
    if (!store.scene(trigger)) store.edit(trigger, () => {});
    store.editing = trigger;
    clear();
  }

  function clear(): void {
    text = "";
    error = "";
    chosen = null;
  }

  function add(event: SubmitEvent): void {
    event.preventDefault();
    const trigger = ruleFor(text.trim());
    if (!text.trim()) {
      error = t("titles.required");
    } else if (store.scene(trigger)) {
      error = t("titles.exists");
    } else {
      open(trigger);
    }
  }

  function steer(event: KeyboardEvent): void {
    if (event.isComposing || !matches.length) return;
    if (event.key === "ArrowDown") {
      chosen = (active + 1) % matches.length;
    } else if (event.key === "ArrowUp") {
      chosen = (active <= 0 ? matches.length : active) - 1;
    } else if (event.key === "Enter" && matches[active]) {
      open(ruleFor(matches[active].text));
    } else if (event.key === "Escape") {
      clear();
    } else {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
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
            autocomplete="off"
            spellcheck="false"
            role="combobox"
            aria-autocomplete="list"
            aria-expanded={matches.length > 0}
            aria-controls="contract-matches"
            aria-activedescendant={active >= 0 ? `contract-match-${active}` : undefined}
            aria-invalid={!!error}
            aria-describedby="contract-title-error"
            bind:value={text}
            oninput={() => {
              chosen = null;
              error = "";
            }}
            onkeydown={steer}
          />
          <button class="cut button">{t("titles.add")}</button>
        </div>
        <p id="contract-title-error" class="error" role="alert">{error}</p>
        {#if tracked}
          <button type="button" class="link" onclick={() => open(ruleFor(tracked))}>
            {t("titles.current", { title: tracked })}
          </button>
        {/if}
      </form>
      {#if text.trim()}
        <SceneCard
          title={t(covered ? "titles.matches" : "titles.similar")}
          subtitle={covered
            ? t("titles.covered", { count: covered })
            : t(matches.length ? "titles.uncovered" : "titles.none")}
        >
          <div id="contract-matches" role="listbox" aria-label={t("titles.matches")}>
            {#each matches as match, index (match.text)}
              <!-- The field keeps the focus, so the keys work there. -->
              <!-- svelte-ignore a11y_click_events_have_key_events -->
              <div
                id="contract-match-{index}"
                class={["match", { active: index === active }]}
                role="option"
                tabindex="-1"
                aria-selected={index === active}
                data-editing
                onpointerdown={(event) => event.preventDefault()}
                onclick={() => open(ruleFor(match.text))}
              >
                <span class="title">
                  {#each match.parts as part, at (at)}{#if part.hit}<mark>{part.text}</mark
                      >{:else}{part.text}{/if}{/each}
                </span>
                {#if store.scene(ruleFor(match.text))}
                  <span class="note">{t("titles.known")}</span>
                {:else}
                  <Icon name="plus" size={16} />
                {/if}
              </div>
            {/each}
          </div>
        </SceneCard>
        <p class="note">{t("titles.source")}</p>
      {:else if rules.length}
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
  .label,
  .link {
    text-shadow: 0 1px 6px #06141c;
  }
  .label {
    color: var(--text);
  }
  .line {
    display: flex;
    gap: 12px;
    width: 100%;
  }
  .line .button {
    flex: none;
  }
  .match {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 38px;
    padding: 6px 14px;
    border-left: 2px solid transparent;
    color: var(--text-3);
    cursor: pointer;
  }
  .match:hover,
  .match.active {
    background: var(--accent-soft);
  }
  .match.active {
    border-color: var(--accent);
  }
  .match .title {
    flex: 1;
    min-width: 0;
    line-height: 1.3;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    color: var(--text-2);
  }
  mark {
    font-weight: 600;
    color: var(--text);
    background: none;
  }
  .note {
    font-size: 12px;
    color: var(--text-3);
  }
</style>
