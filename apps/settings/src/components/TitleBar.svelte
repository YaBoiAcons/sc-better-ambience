<script lang="ts">
  import type { Store } from "../lib/store.svelte";
  import Icon from "./Icon.svelte";
  import Logo from "./Logo.svelte";
  import Slider from "./Slider.svelte";

  const { store }: { store: Store } = $props();
  const t = $derived(store.t);
  const close = $derived(
    store.firstRun ? t("editor.close") : t(`settings.onClose.${store.config.on_close}`),
  );
</script>

<header data-tauri-drag-region>
  <Logo />
  <span class="name">Better Ambience</span>
  {#if !store.firstRun}
    <div class="volume">
      <Icon name="speaker" />
      <Slider
        value={store.config.volume}
        label={t("volume")}
        onchange={(volume) => {
          store.config.volume = volume;
          store.changed();
        }}
      />
    </div>
  {/if}
  <button title={t("window.minimize")} aria-label={t("window.minimize")} onclick={() => store.api.minimize()}>
    <Icon name="minimize" size={16} />
  </button>
  <button class="close" title={close} aria-label={close} onclick={() => store.api.close()}>
    <Icon name="close" size={16} />
  </button>
</header>

<style>
  header {
    display: flex;
    align-items: center;
    flex: none;
    height: 54px;
    padding-left: 28px;
    background: var(--bar);
  }
  .name {
    margin: 0 auto 0 14px;
    font-family: var(--head);
    font-size: 18px;
    font-weight: 700;
    letter-spacing: 0.04em;
    pointer-events: none;
  }
  .volume {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 180px;
    margin-right: 20px;
    color: var(--text-2);
  }
  button {
    display: grid;
    place-items: center;
    width: 50px;
    height: 100%;
    color: var(--text-2);
  }
  button:hover {
    color: var(--text);
    background: var(--active);
  }
  .close:hover {
    background: #b3382f;
  }
  button:focus-visible {
    outline-offset: -4px;
  }
</style>
