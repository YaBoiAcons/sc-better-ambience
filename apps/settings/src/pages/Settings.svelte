<script lang="ts">
  import type { Group, Language } from "../lib/api";
  import { languageNames } from "../lib/i18n";
  import type { Store } from "../lib/store.svelte";
  import Icon from "../components/Icon.svelte";
  import SceneCard from "../components/SceneCard.svelte";
  import Slider from "../components/Slider.svelte";
  import Tabs from "../components/Tabs.svelte";

  const { store }: { store: Store } = $props();
  const t = $derived(store.t);
  const tabs = ["connection", "playback", "priority", "about"] as const;
  let tab = $state<(typeof tabs)[number]>("connection");
  let passphrase = $state("");
  let saved = $state(false);

  async function savePassphrase(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    saved = await store.attempt(() => store.api.setPassphrase(passphrase));
    if (!saved) return;
    passphrase = "";
    store.passphraseStored = true;
  }

  async function clearPassphrase(): Promise<void> {
    if (!(await store.attempt(() => store.api.clearPassphrase()))) return;
    store.passphraseStored = false;
    saved = false;
  }

  async function forgetPlaces(): Promise<void> {
    if (await store.attempt(() => store.api.forgetPlaces())) store.visited = [];
  }

  function move(group: Group, by: -1 | 1): void {
    const order = store.config.priority;
    const from = order.indexOf(group);
    const other = order[from + by];
    if (!other) return;
    order[from + by] = group;
    order[from] = other;
    store.changed();
  }
</script>

<Tabs
  tabs={tabs.map((id) => ({ id, label: t(`tab.${id}`) }))}
  selected={tab}
  onselect={(id) => (tab = id)}
/>

<div class="content">
  <div class="narrow">
    <SceneCard>
      <div class="panel">
        {#if tab === "connection"}
          <ol>
            <li>{t("settings.step1")}</li>
            <li>{t("settings.step2")}</li>
            <li>{t("settings.step3")}</li>
            <li>{t("settings.step4")}</li>
          </ol>
          <form onsubmit={savePassphrase}>
            <label class="label" for="passphrase">{t("settings.passphrase")}</label>
            <div class="line">
              <input
                id="passphrase"
                class="field"
                type="password"
                autocomplete="off"
                placeholder={t("settings.passphrasePlaceholder")}
                bind:value={passphrase}
              />
              <button class="cut button" disabled={!passphrase.trim()}>
                {t("settings.passphraseSave")}
              </button>
            </div>
            {#if store.passphraseStored}
              <p class="stored">
                <Icon name="check" size={16} />
                {t(saved ? "settings.passphraseSaved" : "settings.passphraseStored")}
                <button type="button" class="link danger" onclick={clearPassphrase}>
                  {t("settings.passphraseClear")}
                </button>
              </p>
            {/if}
          </form>
          <div>
            <label class="label" for="address">{t("settings.address")}</label>
            <input
              id="address"
              class="field"
              spellcheck="false"
              value={store.config.address}
              onchange={(event) => {
                store.config.address = event.currentTarget.value.trim();
                store.changed();
              }}
            />
            <p class="hint">{t("settings.addressHint")}</p>
          </div>
        {:else if tab === "playback"}
          <div>
            <div class="spread">
              <span class="label">{t("settings.fade")}</span>
              <span>{t("settings.seconds", { value: store.config.fade_ms / 1000 })}</span>
            </div>
            <Slider
              value={store.config.fade_ms}
              label={t("settings.fade")}
              max={10_000}
              step={500}
              onchange={(fade) => {
                store.config.fade_ms = fade;
                store.changed();
              }}
            />
          </div>
          <div>
            <label class="label" for="language">{t("settings.language")}</label>
            <select
              id="language"
              class="field"
              value={store.config.language}
              onchange={(event) => {
                store.config.language = event.currentTarget.value as Language;
                store.changed();
              }}
            >
              <option value="system">{t("settings.languageSystem")}</option>
              {#each languageNames as [code, name] (code)}
                <option value={code} lang={code}>{name}</option>
              {/each}
            </select>
          </div>
        {:else if tab === "priority"}
          <p class="muted">{t("settings.priorityHint")}</p>
          <ol class="order">
            {#each store.config.priority as group, index (group)}
              <li>
                <span class="rank">{index + 1}</span>
                <span class="group">{t(`group.${group}`)}</span>
                <button
                  aria-label={t("settings.up", { name: t(`group.${group}`) })}
                  disabled={index === 0}
                  onclick={() => move(group, -1)}><Icon name="up" /></button
                >
                <button
                  aria-label={t("settings.down", { name: t(`group.${group}`) })}
                  disabled={index === store.config.priority.length - 1}
                  onclick={() => move(group, 1)}><Icon name="down" /></button
                >
              </li>
            {/each}
          </ol>
        {:else}
          <div>
            <h2>Verse Ambience</h2>
            <p class="muted">{t("settings.version", { version: store.setup.version })}</p>
          </div>
          <p>{t("settings.legal")}</p>
          <div>
            <h3>{t("settings.privacy")}</h3>
            <p>{t("settings.privacyText")}</p>
          </div>
          <div class="spread">
            {#if store.visited.length}
              <span>{t("settings.visited", { count: store.visited.length })}</span>
              <button class="link danger" onclick={forgetPlaces}>{t("settings.visitedClear")}</button>
            {:else}
              <span>{t("settings.visitedNone")}</span>
            {/if}
          </div>
        {/if}
      </div>
    </SceneCard>
  </div>
</div>

<style>
  .panel {
    display: grid;
    gap: 24px;
    padding: 12px 20px 14px;
    line-height: 1.55;
  }
  ol {
    display: grid;
    gap: 6px;
    padding-left: 20px;
    color: var(--text-2);
  }
  ol li::marker {
    color: var(--accent);
    font-weight: 600;
  }
  .label {
    display: block;
    margin-bottom: 6px;
  }
  .line {
    display: flex;
    gap: 12px;
  }
  .line .button {
    flex: none;
  }
  .stored {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 8px;
    color: var(--good);
  }
  .stored .link {
    margin-left: auto;
  }
  .hint {
    margin-top: 6px;
    font-size: 13px;
    color: var(--text-3);
  }
  .spread {
    display: flex;
    justify-content: space-between;
    gap: 16px;
  }
  h2 {
    font-size: 24px;
  }
  h3 {
    margin-bottom: 4px;
    font-size: 17px;
  }
  .order {
    gap: 0;
    padding: 0;
    list-style: none;
  }
  .order li {
    display: flex;
    align-items: center;
    gap: 6px;
    min-height: 46px;
  }
  .order li + li {
    border-top: 1px solid var(--line);
  }
  .rank {
    width: 30px;
    font-family: var(--head);
    font-size: 18px;
    font-weight: 600;
    color: var(--accent);
  }
  .group {
    flex: 1;
    color: var(--text);
  }
  .order button {
    padding: 6px;
    color: var(--text-2);
  }
  .order button:hover:not(:disabled) {
    color: var(--accent);
  }
  .order button:disabled {
    cursor: default;
    opacity: 0.25;
  }
</style>
