<script lang="ts">
  /** The first start: choose the language, then connect the game and set up the music folder. */
  import type { Store } from "../lib/store.svelte";
  import Backdrop from "../components/Backdrop.svelte";
  import Connection from "../components/Connection.svelte";
  import LanguageList from "../components/LanguageList.svelte";
  import MusicFolder from "../components/MusicFolder.svelte";
  import Notice from "../components/Notice.svelte";
  import SceneCard from "../components/SceneCard.svelte";

  const { store }: { store: Store } = $props();
  const t = $derived(store.t);
  const steps = [
    { title: "welcome.title", hint: "welcome.languageHint" },
    { title: "connect.open", hint: "welcome.connectHint" },
    { title: "folder.title", hint: "folder.welcomeHint" },
  ] as const;
  let step = $state(0);
  /** What the step is about is done, or needs nothing. */
  const done = $derived(
    step === 0 || (step === 1 ? store.passphraseStored : store.config.music_folder !== null),
  );

  function go(next: number): void {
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
      <p class="label">{t("welcome.step", { step: step + 1, steps: steps.length })}</p>
      <h1 tabindex="-1" {@attach focus}>{t(steps[step]!.title)}</h1>
      <p class="hint">{t(steps[step]!.hint)}</p>
      {#if store.failure}
        <Notice failure>{t(`failure.${store.failure}`)}</Notice>
      {/if}
      <SceneCard>
        <div class="panel">
          {#if step === 0}
            <LanguageList {store} onselect={(language) => (store.config.language = language)} />
          {:else if step === 1}
            <Connection {store} />
          {:else}
            <MusicFolder {store} />
          {/if}
        </div>
      </SceneCard>
      <div class="actions">
        {#if step > 0}
          <button class="link" onclick={() => go(step - 1)}>{t("welcome.back")}</button>
        {/if}
        <button
          class={["cut button", { quiet: !done }]}
          onclick={() => (step < steps.length - 1 ? go(step + 1) : store.finishWelcome())}
        >
          {t(!done ? "welcome.skip" : step < steps.length - 1 ? "welcome.next" : "welcome.start")}
        </button>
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
