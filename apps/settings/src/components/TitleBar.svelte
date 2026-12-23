<script lang="ts">
  import type { Store } from "../lib/store.svelte";
  import Icon from "./Icon.svelte";
  import Logo from "./Logo.svelte";
  import Slider from "./Slider.svelte";

  const { store }: { store: Store } = $props();
  const t = $derived(store.t);
  const mute = $derived(t(store.config.muted ? "volume.unmute" : "volume.mute"));
  const close = $derived(
    store.firstRun ? t("editor.close") : t(`settings.onClose.${store.config.on_close}`),
  );
</script>

<header data-tauri-drag-region>
  <div class={["logo", { divided: !store.firstRun }]}><Logo /></div>
  {#if !store.firstRun}
    <div class={["volume", { muted: store.config.muted }]}>
      <button
        title={mute}
        aria-label={mute}
        onclick={() => {
          store.config.muted = !store.config.muted;
          store.changed();
        }}
      >
        <Icon name={store.config.muted ? "muted" : "speaker"} />
      </button>
      <Slider
        value={store.config.volume}
        label={t("volume")}
        onchange={(volume) => {
          store.config.volume = volume;
          store.config.muted = false;
          store.changed();
        }}
      />
    </div>
  {/if}
  <button
    class="window first"
    title={t("window.minimize")}
    aria-label={t("window.minimize")}
    onclick={() => store.api.minimize()}
  >
    <Icon name="minimize" size={16} />
  </button>
  <button class="window" title={close} aria-label={close} onclick={() => store.api.close()}>
    <Icon name="close" size={16} />
  </button>
</header>

<style>
  header {
    display: flex;
    align-items: center;
    flex: none;
    height: 54px;
    padding-right: 8px;
    background: var(--bar);
  }
  .logo {
    display: grid;
    flex: none;
    place-items: center;
    width: var(--rail);
    height: 100%;
    /* The window can also be moved by the logo. */
    pointer-events: none;
  }
  .divided {
    box-shadow: inset -1px 0 var(--line-strong);
  }
  .volume {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 136px;
    margin-left: 14px;
  }
  .muted :global(input) {
    opacity: 0.4;
  }
  button {
    display: grid;
    flex: none;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: 4px;
    color: var(--accent);
    transition:
      color 0.15s,
      background 0.15s;
  }
  button:hover {
    color: #cfe9ff;
  }
  .window {
    width: 39px;
    height: 39px;
    margin-left: 7px;
  }
  .window:hover {
    background: var(--active);
  }
  .first {
    margin-left: auto;
  }
</style>
