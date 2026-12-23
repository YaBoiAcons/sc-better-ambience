<script lang="ts">
  import type { Preset, PresetMatch } from "../lib/api";
  import type { Store } from "../lib/store.svelte";
  import { fileName, isWebLink } from "../lib/triggers";
  import Content from "../components/Content.svelte";
  import Icon from "../components/Icon.svelte";
  import SceneCard from "../components/SceneCard.svelte";
  import Switch from "../components/Switch.svelte";
  import Tabs from "../components/Tabs.svelte";

  const { store }: { store: Store } = $props();
  const t = $derived(store.t);
  const builtIn = $derived(store.setup.presets);
  let tab = $state<"use" | "share">("use");

  let preset = $state.raw<Preset | null>(null);
  let folder = $state("");
  let match = $state.raw<PresetMatch | null>(null);
  let searching = $state(false);
  let replace = $state(false);
  let applied = $state(false);
  const songs = $derived(new Set(preset?.scenes.flatMap((scene) => scene.songs)).size);

  let name = $state("");
  let link = $state("");
  let linkError = $state(false);
  let saved = $state(false);

  function choose(chosen: Preset): void {
    preset = chosen;
    folder = "";
    match = null;
    applied = false;
  }

  async function openFile(): Promise<void> {
    const path = await store.api.pickPreset(t("presets.openFile"));
    if (path) await store.attempt(async () => choose(await store.api.readPreset(path)));
  }

  async function chooseFolder(): Promise<void> {
    const chosen = preset;
    const [picked] = await store.api.pickFolder(t("presets.chooseFolder"));
    if (!picked || !chosen) return;
    folder = picked;
    match = null;
    applied = false;
    searching = true;
    await store.attempt(async () => (match = await store.api.searchPreset(chosen, picked)));
    searching = false;
  }

  function apply(): void {
    if (match) store.addScenes(match.scenes, replace);
    applied = true;
  }

  function siteOf(address: string): string {
    return URL.canParse(address) ? new URL(address).hostname : address;
  }

  function openLink(address: string | null | undefined): void {
    if (address) void store.attempt(() => store.api.openLink(address));
  }

  async function share(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    saved = false;
    linkError = !!link.trim() && !isWebLink(link.trim());
    if (linkError) return;
    const path = await store.api.pickPresetTarget(t("presets.save"), name.trim());
    if (!path) return;
    await store.flush();
    saved = await store.attempt(() => store.api.savePreset(path, name.trim(), link.trim()));
  }
</script>

<Tabs
  tabs={[
    { id: "use", label: t("tab.usePreset") },
    { id: "share", label: t("tab.sharePreset") },
  ]}
  selected={tab}
  onselect={(id) => (tab = id)}
/>

<Content {tab}>
  <div class="narrow">
    <SceneCard>
      <div class="panel">
        {#if tab === "use"}
          <p class="muted">{t("presets.intro")}</p>
          <div class="choices">
            {#each builtIn as item (item.name)}
              <button class="cut button quiet" onclick={() => choose(item)}>{item.name}</button>
            {/each}
            <button class="cut button quiet" onclick={openFile}>
              <Icon name="file" />{t("presets.openFile")}
            </button>
          </div>

          {#if preset}
            <div>
              <h2>{preset.name}</h2>
              <p class="muted">
                {t("presets.content", { songs, scenes: preset.scenes.length })}
              </p>
            </div>
            <ol>
              <li>
                <h3>{t("presets.step1")}</h3>
                <p class="muted">{t("presets.step1Hint")}</p>
                {#if preset.link}
                  <button class="link" title={preset.link} onclick={() => openLink(preset?.link)}>
                    {t("presets.openLink", { site: siteOf(preset.link) })}
                  </button>
                {/if}
              </li>
              <li>
                <h3>{t("presets.step2")}</h3>
                <p class="muted">{t("presets.step2Hint")}</p>
                <button
                  class="cut button quiet"
                  disabled={searching}
                  onclick={chooseFolder}
                >
                  <Icon name="folder" />{folder ? fileName(folder) : t("presets.chooseFolder")}
                </button>
                {#if match}
                  <p class="result" role="status">
                    <Icon name={match.found ? "check" : "warning"} size={16} />
                    {t("presets.found", { found: match.found, songs })}
                  </p>
                  {#if match.missing.length}
                    <details>
                      <summary>{t("presets.missing", { count: match.missing.length })}</summary>
                      <ul>
                        {#each match.missing as song (song)}<li>{song}</li>{/each}
                      </ul>
                    </details>
                  {/if}
                {/if}
              </li>
              {#if match?.found}
                <li>
                  <h3>{t("presets.step3")}</h3>
                  {#if store.config.scenes.length && !applied}
                    <Switch
                      checked={replace}
                      label={t("presets.replace")}
                      onchange={(on) => (replace = on)}
                    />
                  {/if}
                  {#if applied}
                    <p class="result" role="status">
                      <Icon name="check" size={16} />{t("presets.applied")}
                    </p>
                  {:else}
                    <button class="cut button" onclick={apply}>{t("presets.apply")}</button>
                  {/if}
                </li>
              {/if}
            </ol>
          {/if}
        {:else}
          <p class="muted">{t("presets.shareIntro")}</p>
          <form onsubmit={share}>
            <div>
              <label class="label" for="preset-name">{t("presets.name")}</label>
              <input id="preset-name" class="field" maxlength="80" bind:value={name} />
            </div>
            <div>
              <label class="label" for="preset-link">{t("presets.link")}</label>
              <input
                id="preset-link"
                class="field"
                spellcheck="false"
                placeholder="https://"
                aria-invalid={linkError}
                aria-describedby="preset-link-error"
                bind:value={link}
              />
              <p id="preset-link-error" class="error" role="alert">
                {linkError ? t("presets.linkInvalid") : ""}
              </p>
            </div>
            <button class="cut button" disabled={!name.trim()}>{t("presets.save")}</button>
            {#if saved}
              <p class="result" role="status">
                <Icon name="check" size={16} />{t("presets.saved")}
              </p>
            {/if}
          </form>
        {/if}
      </div>
    </SceneCard>
  </div>
</Content>

<style>
  .panel {
    display: grid;
    gap: 22px;
    padding: 12px 20px 14px;
    line-height: 1.55;
  }
  .choices {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
  }
  h2 {
    font-size: 24px;
    overflow-wrap: anywhere;
  }
  h3 {
    font-size: 17px;
  }
  ol {
    display: grid;
    gap: 22px;
    padding-left: 22px;
  }
  ol > li::marker {
    font-family: var(--head);
    font-size: 17px;
    font-weight: 600;
    color: var(--accent);
  }
  li > .link,
  li > .button,
  li > :global(.switch) {
    margin-top: 10px;
  }
  form {
    display: grid;
    justify-items: start;
    gap: 16px;
  }
  form > div {
    width: 100%;
  }
  .result {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 10px;
  }
  .result :global(svg) {
    flex: none;
    color: var(--good);
  }
  details {
    margin-top: 6px;
    color: var(--text-2);
  }
  summary {
    cursor: pointer;
  }
  details ul {
    max-height: 180px;
    margin-top: 6px;
    padding-left: 18px;
    overflow-y: auto;
    user-select: text;
  }
</style>
