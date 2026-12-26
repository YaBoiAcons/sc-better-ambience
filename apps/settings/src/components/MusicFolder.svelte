<script lang="ts">
  /** Creates the music folder, or shows where it lies. */
  import type { Store } from "../lib/store.svelte";
  import Icon from "./Icon.svelte";

  const { store }: { store: Store } = $props();
  const t = $derived(store.t);
  const folder = $derived(store.config.music_folder);
  const shown = $derived(folder ?? store.setup.musicFolder);

  async function choose(): Promise<void> {
    const [picked] = await store.api.pickFolder(t("folder.choose"), shown ?? undefined);
    if (picked) await store.createFolders(picked);
  }
</script>

<div>
  <p>{t("folder.intro")}</p>
  <p class="hint">{t("folder.nesting")}</p>
</div>
{#if shown}
  <div>
    <span class="label">{t("folder.location")}</span>
    <p class={["path", { created: folder }]} title={shown}>
      <Icon name={folder ? "check" : "folder"} size={16} /><span>{shown}</span>
    </p>
  </div>
{/if}
<div class="actions">
  {#if folder}
    <button
      class="cut button quiet"
      onclick={() => store.attempt(() => store.api.openFolder(folder))}
    >
      <Icon name="folder" />{t("folder.open")}
    </button>
  {:else if shown}
    <button class="cut button quiet" onclick={() => store.createFolders(shown)}>
      <Icon name="plus" />{t("folder.create")}
    </button>
  {/if}
  <button class="link" onclick={choose}>{t("folder.choose")}</button>
</div>
{#if folder}<p class="hint">{t("folder.changeHint")}</p>{/if}

<style>
  .hint {
    margin-top: 6px;
    font-size: 13px;
    color: var(--text-3);
  }
  .label {
    display: block;
    margin-bottom: 6px;
  }
  .path {
    display: flex;
    align-items: center;
    gap: 10px;
    color: var(--text);
  }
  .path span {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .path :global(svg) {
    flex: none;
    color: var(--accent);
  }
  .created :global(svg) {
    color: var(--good);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 22px;
  }
</style>
