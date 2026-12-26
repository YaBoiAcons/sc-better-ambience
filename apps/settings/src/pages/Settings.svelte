<script lang="ts" module>
  const tabs = [
    "connection", "folder", "playback", "priority", "window", "language", "about",
  ] as const;
  export type SettingsTab = (typeof tabs)[number];
</script>

<script lang="ts">
  import type { Group } from "../lib/api";
  import type { Store } from "../lib/store.svelte";
  import Choices from "../components/Choices.svelte";
  import Connection from "../components/Connection.svelte";
  import Content from "../components/Content.svelte";
  import Icon from "../components/Icon.svelte";
  import LanguageList from "../components/LanguageList.svelte";
  import MusicFolder from "../components/MusicFolder.svelte";
  import Outputs from "../components/Outputs.svelte";
  import SceneCard from "../components/SceneCard.svelte";
  import Slider from "../components/Slider.svelte";
  import Switch from "../components/Switch.svelte";
  import Tabs from "../components/Tabs.svelte";

  interface Props {
    store: Store;
    tab: SettingsTab;
    ontab: (tab: SettingsTab) => void;
  }
  const { store, tab, ontab }: Props = $props();
  const t = $derived(store.t);
  /** The loudness in LUFS that is called normal. */
  const NORMAL = -16;

  function decibels(value: number, none: string): string {
    if (!value) return none;
    return t("settings.decibels", { value: `${value > 0 ? "+" : "−"}${Math.abs(value)}` });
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
  onselect={ontab}
/>

<Content {tab}>
  <div class="narrow">
    <SceneCard>
      <div class="panel">
        {#if tab === "connection"}
          {#if store.status}
            <p class="connection {store.status.connection}">
              {t(`connection.${store.status.connection}`)}
            </p>
          {/if}
          <Connection {store} />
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
        {:else if tab === "folder"}
          <MusicFolder {store} />
        {:else if tab === "playback"}
          <div><Outputs {store} titled /></div>
          <div>
            <Switch
              checked={store.config.even_loudness}
              label={t("settings.even")}
              onchange={(even) => {
                store.config.even_loudness = even;
                store.changed();
              }}
            />
            <p class="hint">{t("settings.evenHint")}</p>
          </div>
          {#if store.config.even_loudness}
            <div>
              <div class="spread">
                <span class="label">{t("settings.loudness")}</span>
                <span>
                  {decibels(store.config.loudness - NORMAL, t("settings.loudness.normal"))}
                </span>
              </div>
              <Slider
                value={store.config.loudness}
                label={t("settings.loudness")}
                min={NORMAL - 6}
                max={NORMAL + 6}
                step={1}
                onchange={(loudness) => {
                  store.config.loudness = loudness;
                  store.changed();
                }}
              />
            </div>
          {/if}
          <div>
            <div class="spread">
              <span class="label">{t("settings.combatBoost")}</span>
              <span>{decibels(store.config.combat_boost, t("settings.combatBoost.none"))}</span>
            </div>
            <Slider
              value={store.config.combat_boost}
              label={t("settings.combatBoost")}
              max={10}
              step={1}
              onchange={(boost) => {
                store.config.combat_boost = boost;
                store.changed();
              }}
            />
            <p class="hint">{t("settings.combatBoostHint")}</p>
          </div>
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
        {:else if tab === "window"}
          <div>
            <Choices
              label={t("settings.onClose")}
              titled
              choices={(["tray", "quit"] as const).map((value) => ({
                value,
                label: t(`settings.onClose.${value}`),
                hint: t(`settings.onClose.${value}Hint`),
              }))}
              selected={store.config.on_close}
              onselect={(choice) => {
                store.config.on_close = choice;
                store.changed();
              }}
            />
          </div>
          <Switch
            checked={store.autostart}
            label={t("player.autostart")}
            onchange={(enabled) => void store.setAutostart(enabled)}
          />
        {:else if tab === "language"}
          <LanguageList
            {store}
            onselect={(language) => {
              store.config.language = language;
              store.changed();
            }}
          />
        {:else}
          <div>
            <h2>Better Ambience</h2>
            <p class="muted">{t("settings.version", { version: store.setup.version })}</p>
          </div>
          <div>
            <Switch
              checked={store.config.check_updates}
              label={t("settings.checkUpdates")}
              onchange={(check) => {
                store.config.check_updates = check;
                store.changed();
                void store.findUpdate();
              }}
            />
            <p class="hint">{t("settings.checkUpdatesHint")}</p>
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
</Content>

<style>
  .panel {
    display: grid;
    gap: 24px;
    padding: 12px 20px 14px;
    line-height: 1.55;
  }
  .label {
    display: block;
    margin-bottom: 6px;
  }
  .connection {
    display: flex;
    align-items: center;
    gap: 10px;
    font-family: var(--head);
    font-size: 17px;
    font-weight: 600;
  }
  .connection::before {
    content: "";
    flex: none;
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--warn);
  }
  .connected::before {
    background: var(--good);
  }
  .waiting_for_game::before {
    background: var(--text-3);
  }
  .passphrase_rejected::before {
    background: var(--bad);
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
