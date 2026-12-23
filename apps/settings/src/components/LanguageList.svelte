<script lang="ts">
  import type { Language } from "../lib/api";
  import { languageNames } from "../lib/i18n";
  import type { Store } from "../lib/store.svelte";

  const { store, onselect }: { store: Store; onselect: (language: Language) => void } = $props();
  const t = $derived(store.t);
  const ofWindows = $derived(
    languageNames.find(([code]) => code === store.setup.systemLanguage)?.[1],
  );
</script>

{#snippet row(language: Language, name: string, detail?: string)}
  <label>
    <input
      type="radio"
      name="language"
      value={language}
      checked={store.config.language === language}
      onchange={() => onselect(language)}
    />
    <span lang={language === "system" ? undefined : language}>{name}</span>
    {#if detail}<span class="detail" lang={store.setup.systemLanguage}>{detail}</span>{/if}
  </label>
{/snippet}

<div class="languages" role="radiogroup" aria-label={t("tab.language")}>
  {@render row("system", t("settings.languageSystem"), ofWindows)}
  {#each languageNames as [code, name] (code)}
    {@render row(code, name)}
  {/each}
</div>

<style>
  label {
    display: flex;
    align-items: center;
    gap: 14px;
    min-height: 46px;
    padding: 0 12px;
    border-radius: 4px;
    font-size: 15px;
    cursor: pointer;
  }
  label + label {
    border-top: 1px solid var(--line);
  }
  label:hover {
    background: var(--raised);
  }
  label:has(:checked) {
    background: var(--active);
  }
  label:has(:focus-visible) {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
  input {
    appearance: none;
    flex: none;
    width: 18px;
    height: 18px;
    margin: 0;
    border: 2px solid var(--line-strong);
    border-radius: 50%;
    outline: none;
    cursor: pointer;
  }
  input:checked {
    background: radial-gradient(circle, var(--accent) 42%, transparent 50%);
    border-color: var(--accent);
  }
  .detail {
    margin-left: auto;
    color: var(--text-2);
  }
</style>
