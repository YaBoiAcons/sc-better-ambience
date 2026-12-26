<script lang="ts">
  import type { Store } from "../lib/store.svelte";
  import Icon from "./Icon.svelte";
  import Logo from "./Logo.svelte";

  const { store }: { store: Store } = $props();
  const t = $derived(store.t);
  const close = $derived(
    store.firstRun ? t("editor.close") : t(`settings.onClose.${store.config.on_close}`),
  );
</script>

<header data-tauri-drag-region>
  <div class="logo"><Logo /></div>
  <button
    class="icon window first"
    title={t("window.minimize")}
    aria-label={t("window.minimize")}
    onclick={() => store.api.minimize()}
  >
    <Icon name="minimize" size={16} />
  </button>
  <button
    class="icon window"
    title={close}
    aria-label={close}
    onclick={() => store.api.close()}
  >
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
  .window {
    width: 39px;
    height: 39px;
    margin-left: 7px;
  }
  .first {
    margin-left: auto;
  }
</style>
