<script lang="ts">
  import type { Trigger } from "../lib/api";
  import { searchIn } from "../lib/search";
  import type { Store } from "../lib/store.svelte";
  import { keyOf } from "../lib/triggers";
  import Empty from "./Empty.svelte";
  import Icon from "./Icon.svelte";
  import SceneCard from "./SceneCard.svelte";
  import SceneRow from "./SceneRow.svelte";

  interface Props {
    store: Store;
    /** Rules that look for a text in the name of something. */
    kind: "mission_title" | "vehicle";
    known: readonly string[];
    /** The name that the game reports right now. */
    current: string | undefined;
    /** Whether a rule with this text fits the name, decided like the player does it. */
    fits: (text: string, name: string) => boolean;
  }
  const { store, kind, known, current, fits }: Props = $props();
  const t = $derived(store.t);
  let text = $state("");
  let error = $state("");

  const rules = $derived(store.config.scenes.filter((scene) => scene.trigger.kind === kind));
  // The game can show names that the list lacks, for example in another language.
  const names = $derived(current && !known.includes(current) ? [current, ...known] : known);
  const search = $derived(searchIn(names));
  const matches = $derived(search(text, 8));
  /** How many names a rule with the typed text would fit. */
  const covered = $derived(text.trim() ? names.filter((name) => fits(text.trim(), name)).length : 0);
  /** The suggestion that the arrow keys chose. */
  let chosen = $state<number | null>(null);
  // A text with a typing error would never fit, so Enter takes the best suggestion.
  const active = $derived(chosen ?? (!covered && matches[0]?.complete ? 0 : -1));

  $effect(() => {
    if (chosen === null) return;
    document.getElementById(`match-${chosen}`)?.scrollIntoView({ block: "nearest" });
  });

  function ruleFor(name: string): Trigger {
    return { kind, text: name };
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
      error = t(`${kind}.required`);
    } else if (store.scene(trigger)) {
      error = t("search.exists");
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

<form onsubmit={add}>
  <label class="label" for="rule-text">{t(`${kind}.label`)}</label>
  <div class="line">
    <input
      id="rule-text"
      class="field"
      placeholder={t(`${kind}.placeholder`)}
      autocomplete="off"
      spellcheck="false"
      role="combobox"
      aria-autocomplete="list"
      aria-expanded={matches.length > 0}
      aria-controls="matches"
      aria-activedescendant={active >= 0 ? `match-${active}` : undefined}
      aria-invalid={!!error}
      aria-describedby="rule-error"
      bind:value={text}
      oninput={() => {
        chosen = null;
        error = "";
      }}
      onkeydown={steer}
    />
    <button class="cut button">{t("search.add")}</button>
  </div>
  <p id="rule-error" class="error" role="alert">{error}</p>
  {#if current}
    <button type="button" class="link" onclick={() => open(ruleFor(current))}>
      {t(`${kind}.current`, { name: current })}
    </button>
  {/if}
</form>
{#if text.trim()}
  <SceneCard
    title={t(covered ? "search.matches" : "search.similar")}
    subtitle={covered
      ? t("search.covered", { count: covered })
      : t(matches.length ? "search.uncovered" : "search.none")}
  >
    <div id="matches" role="listbox" aria-label={t("search.matches")}>
      {#each matches as match, index (match.text)}
        <!-- The field keeps the focus, so the keys work there. -->
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <div
          id="match-{index}"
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
            <span class="note">{t("search.known")}</span>
          {:else}
            <Icon name="plus" size={16} />
          {/if}
        </div>
      {/each}
    </div>
  </SceneCard>
  <p class="note">{t(`${kind}.source`)}</p>
{:else if rules.length}
  <SceneCard>
    {#each rules as rule (keyOf(rule.trigger))}
      <SceneRow {store} trigger={rule.trigger} />
    {/each}
  </SceneCard>
{:else}
  <Empty title={t(`${kind}.empty`)} text={t(`${kind}.emptyHint`)} />
{/if}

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
