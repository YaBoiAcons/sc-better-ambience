<script lang="ts">
  /** How to get the passphrase of the game, and the field for it. */
  import type { Store } from "../lib/store.svelte";
  import Icon from "./Icon.svelte";

  const { store }: { store: Store } = $props();
  const t = $derived(store.t);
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
</script>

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

<style>
  ol {
    display: grid;
    gap: 6px;
    padding-left: 20px;
    color: var(--text-2);
  }
  li::marker {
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
</style>
