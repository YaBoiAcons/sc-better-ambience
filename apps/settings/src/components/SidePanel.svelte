<script lang="ts">
  import type { Problem } from "../lib/api";
  import type { Store } from "../lib/store.svelte";
  import { labelOf } from "../lib/triggers";
  import Icon from "./Icon.svelte";
  import Switch from "./Switch.svelte";

  const { store, title }: { store: Store; title: string } = $props();
  const t = $derived(store.t);
  const status = $derived(store.status);

  function describe(problem: Problem): string {
    return problem.kind === "unreadable_track"
      ? t("problem.unreadable_track", { name: problem.name })
      : t(`problem.${problem.kind}`);
  }
</script>

<aside>
  <h1>{title}</h1>

  <section class="cut now">
    {#if status}
      <div class="state">
        <p class="label">
          {t(status.previewing ? "player.preview" : status.paused ? "player.paused" : "player.now")}
        </p>
        {#if status.previewing}
          <!-- It belongs to the music that is previewed in the editor, so it leaves it open. -->
          <button class="link" data-editing onclick={() => store.ask({ command: "stop_preview" })}>
            <Icon name="stop" size={16} />{t("editor.stop")}
          </button>
        {/if}
      </div>
      <p class={["scene", { none: !status.scene }]}>
        {status.scene ? labelOf(status.scene, t) : t("player.nothing")}
      </p>
    {:else}
      <p class="label">{t("player.title")}</p>
      <p class="scene none">{t("player.off")}</p>
      <p class="hint">{t(`player.offHint.${store.config.on_close}`)}</p>
    {/if}
  </section>

  <button class="cut button" disabled={store.busy} onclick={() => store.togglePlayer()}>
    {t(status ? "player.stop" : "player.start")}
  </button>

  <Switch
    checked={store.autostart}
    label={t("player.autostart")}
    onchange={(enabled) => void store.setAutostart(enabled)}
  />

  {#if status}
    <p class="connection {status.connection}">{t(`connection.${status.connection}`)}</p>
    {#if status.problem}
      <p class="problem"><Icon name="warning" size={18} />{describe(status.problem)}</p>
    {/if}
  {/if}
</aside>

<style>
  aside {
    display: flex;
    flex: none;
    flex-direction: column;
    gap: 18px;
    width: 296px;
    padding: var(--air) 0 28px 34px;
  }
  h1 {
    min-height: 76px;
    font-size: 33px;
    font-weight: 700;
    line-height: 38px;
    white-space: pre-line;
    text-shadow: 0 2px 14px #06141c99;
  }
  .now {
    --fill: #0b2230ee;
    min-height: 80px;
    padding: 14px 16px 16px;
  }
  .state {
    display: flex;
    justify-content: space-between;
  }
  .scene {
    margin-top: 4px;
    font-family: var(--head);
    font-size: 21px;
    font-weight: 600;
    line-height: 1.2;
  }
  .none {
    color: var(--text-2);
  }
  .hint {
    margin-top: 6px;
    font-size: 13px;
    color: var(--text-2);
  }
  .button {
    height: 50px;
    font-size: 19px;
  }
  .connection {
    display: flex;
    gap: 10px;
    margin-top: auto;
    font-size: 13px;
    color: var(--text-2);
  }
  .connection::before {
    content: "";
    flex: none;
    width: 8px;
    height: 8px;
    margin-top: 5px;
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
  .problem {
    display: flex;
    gap: 8px;
    font-size: 13px;
    color: var(--warn);
  }
  .problem :global(svg) {
    flex: none;
  }
</style>
