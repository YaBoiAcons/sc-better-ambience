<script lang="ts">
  /** The first start: choose the language, then connect the game or skip that. */
  import type { Store } from "../lib/store.svelte";
  import Backdrop from "../components/Backdrop.svelte";
  import Connection from "../components/Connection.svelte";
  import LanguageList from "../components/LanguageList.svelte";
  import Notice from "../components/Notice.svelte";
  import SceneCard from "../components/SceneCard.svelte";

  const { store }: { store: Store } = $props();
  const t = $derived(store.t);
  let step = $state<1 | 2>(1);

  function go(next: 1 | 2): void {
    store.failure = null;
    step = next;
  }

  /** Lets screen readers start with the heading of the new step. */
  const focus = (heading: HTMLElement) => heading.focus();
</script>

<main>
  <Backdrop />
  {#key step}
    <div class="step">
      <p class="label">{t("welcome.step", { step, steps: 2 })}</p>
      <h1 tabindex="-1" {@attach focus}>{t(step === 1 ? "welcome.title" : "connect.open")}</h1>
      <p class="hint">{t(step === 1 ? "welcome.languageHint" : "welcome.connectHint")}</p>
      {#if store.failure}
        <Notice failure>{t(`failure.${store.failure}`)}</Notice>
      {/if}
      <SceneCard>
        <div class="panel">
          {#if step === 1}
            <LanguageList {store} onselect={(language) => (store.config.language = language)} />
          {:else}
            <Connection {store} />
          {/if}
        </div>
      </SceneCard>
      <div class="actions">
        {#if step === 1}
          <button class="cut button" onclick={() => go(2)}>{t("welcome.next")}</button>
        {:else}
          <button class="link" onclick={() => go(1)}>{t("welcome.back")}</button>
          <button
            class={["cut button", { quiet: !store.passphraseStored }]}
            onclick={() => store.finishWelcome()}
          >
            {t(store.passphraseStored ? "welcome.start" : "welcome.skip")}
          </button>
        {/if}
      </div>
    </div>
  {/key}
</main>

<style>
  main {
    position: relative;
    isolation: isolate;
    display: flex;
    flex: 1;
    min-height: 0;
    padding: 28px 24px;
    overflow-y: auto;
  }
  main > :global(.backdrop) {
    z-index: -1;
  }
  .step {
    width: 100%;
    max-width: 640px;
    margin: auto;
  }
  h1 {
    margin: 4px 0 8px;
    font-size: 33px;
    font-weight: 700;
    text-shadow: 0 2px 14px #06141c99;
    outline: none;
  }
  /* It can lie on bright clouds. */
  .hint {
    margin-bottom: 18px;
    text-shadow:
      0 0 3px #06141c,
      0 0 14px #06141c;
  }
  .panel {
    display: grid;
    gap: 24px;
    padding: 12px 20px 14px;
    line-height: 1.55;
  }
  .actions {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 40px;
  }
  .actions .button {
    min-width: 150px;
    min-height: 40px;
    margin-left: auto;
  }
</style>
