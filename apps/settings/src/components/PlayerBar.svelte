<!-- The bar at the bottom: the song, its controls, and where and how loud it plays. -->
<script lang="ts">
  import type { Song, Trigger } from "../lib/api";
  import { clock, positionAt } from "../lib/progress";
  import type { Store } from "../lib/store.svelte";
  import { fileName, labelOf } from "../lib/triggers";
  import Icon from "./Icon.svelte";
  import Marquee from "./Marquee.svelte";
  import Outputs from "./Outputs.svelte";
  import Slider from "./Slider.svelte";

  interface Props {
    store: Store;
    /** Leads to the rule that the music comes from. */
    onrule: (rule: Trigger) => void;
    onsettings: () => void;
  }
  const { store, onrule, onsettings }: Props = $props();
  const id = $props.id();
  const t = $derived(store.t);
  const status = $derived(store.status);
  const path = $derived(status?.path ?? null);
  const plays = $derived(!!status && !status.paused);
  const duration = $derived(status?.duration_ms ?? 0);
  let song = $state.raw<(Song & { path: string }) | null>(null);
  /** The clock of the window, as far as the bar has followed it. */
  let now = $state(performance.now());
  /** Where the user holds the time line, until the player has followed. */
  let held = $state<number | null>(null);
  let choosing = $state(false);
  let outputs = $state<HTMLElement>();

  const position = $derived.by(() => {
    if (held !== null) return held;
    const reached = store.progress ? positionAt(store.progress, now) : 0;
    return duration ? Math.min(reached, duration) : reached;
  });
  const play = $derived(
    t(status ? (plays ? "player.pause" : "player.resume") : "player.start"),
  );
  /** What the music is for. */
  const rule = $derived(status?.scene ?? null);
  const scene = $derived.by(() => {
    if (!rule) return "";
    const label = labelOf(rule, t);
    return status?.previewing ? `${t("player.preview")} · ${label}` : label;
  });
  const mute = $derived(t(store.config.muted ? "volume.unmute" : "volume.mute"));

  $effect(() => {
    const wanted = path;
    if (!wanted) {
      song = null;
      return;
    }
    // The song before stays until the new one is read, so nothing flickers.
    void store.api.song(wanted).then((found) => {
      if (wanted === path) song = { ...found, path: wanted };
    });
  });

  $effect(() => {
    if (!path || !plays) return;
    now = performance.now();
    const timer = setInterval(() => (now = performance.now()), 250);
    return () => clearInterval(timer);
  });

  function togglePlay(): void {
    if (status) void store.ask({ command: "set_paused", paused: plays });
    else void store.startPlayer();
  }

  async function seek(target: number): Promise<void> {
    held = target;
    try {
      await store.ask({ command: "seek", position_ms: Math.round(target) });
    } finally {
      now = performance.now();
      if (held === target) held = null;
    }
  }

  function titleOf(song: Song & { path: string }): string {
    return song.title ?? fileName(song.path).replace(/\.[^.]+$/, "");
  }
</script>

<footer aria-label={t("player.title")}>
  <div class="song">
    <div class="cut cover">
      {#if song?.cover}
        <img src={song.cover} alt="" draggable="false" />
      {:else}
        <Icon name="file" size={24} />
      {/if}
    </div>
    <div class="about">
      {#if rule}
        <button class="scene" onclick={() => onrule(rule)}>
          <Marquee text={scene} title={t("player.showRule", { name: scene })} />
        </button>
      {/if}
      {#if song}
        <div class="title"><Marquee text={titleOf(song)} /></div>
        {#if song.artist}<div class="artist"><Marquee text={song.artist} /></div>{/if}
      {:else if !path && !rule && (status || !store.busy)}
        <p class="none">{t(status ? "player.nothing" : "player.hint")}</p>
      {/if}
    </div>
  </div>

  <div class="controls">
    <div class="buttons">
      <button
        class="icon"
        title={t("player.previous")}
        aria-label={t("player.previous")}
        disabled={!path}
        onclick={() => store.ask({ command: "previous_track" })}
      >
        <Icon name="previous" size={20} />
      </button>
      <button class="cut button play" title={play} aria-label={play} disabled={store.busy} onclick={togglePlay}>
        <Icon name={plays ? "pause" : "play"} size={20} />
      </button>
      <button
        class="icon"
        title={t("player.next")}
        aria-label={t("player.next")}
        disabled={!path}
        onclick={() => store.ask({ command: "next_track" })}
      >
        <Icon name="next" size={20} />
      </button>
    </div>
    <div class="timeline">
      <span class="time">{path ? clock(position) : "–:––"}</span>
      <Slider
        value={position}
        label={t("player.position")}
        text={t("player.time", { position: clock(position), duration: clock(duration) })}
        max={duration || 1}
        step="any"
        disabled={!path || !duration}
        onchange={(target) => (held = target)}
        onrelease={(target) => void seek(target)}
      />
      <span class="time">{path && duration ? clock(duration) : "–:––"}</span>
    </div>
  </div>

  <div class="sound">
    <button class="icon" title={t("output")} aria-label={t("output")} popovertarget="{id}-outputs">
      <Icon name="headphones" size={20} />
    </button>
    <button
      class="icon"
      title={mute}
      aria-label={mute}
      onclick={() => {
        store.config.muted = !store.config.muted;
        store.changed();
      }}
    >
      <Icon name={store.config.muted ? "muted" : "speaker"} size={20} />
    </button>
    <div class="volume">
      <!-- The volume is kept while the sound is off. -->
      <Slider
        value={store.config.muted ? 0 : store.config.volume}
        label={t("volume")}
        onchange={(volume) => {
          store.config.volume = volume;
          store.config.muted = false;
          store.changed();
        }}
      />
    </div>
  </div>

  <div
    id="{id}-outputs"
    class="outputs"
    popover
    bind:this={outputs}
    ontoggle={(event) => (choosing = event.newState === "open")}
  >
    <h2>{t("output")}</h2>
    {#if choosing}<Outputs {store} />{/if}
    <button
      class="link"
      onclick={() => {
        outputs?.hidePopover();
        onsettings();
      }}
    >
      <Icon name="sliders" size={16} />{t("output.settings")}
    </button>
  </div>
</footer>

<style>
  /* The song and the sound take equal room, so the controls stay in the middle of the window. */
  footer {
    display: grid;
    flex: none;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.35fr) minmax(0, 1fr);
    gap: 28px;
    align-items: center;
    height: var(--player);
    padding: 0 20px 0 14px;
    background: var(--bar);
  }
  .song {
    display: flex;
    align-items: center;
    gap: 14px;
    min-width: 0;
  }
  .cover {
    --cut: 10px;
    --edge: var(--line-strong);
    --fill: var(--bg);
    display: grid;
    flex: none;
    place-items: center;
    width: 58px;
    height: 58px;
    color: var(--line-strong);
  }
  .cover img {
    display: block;
    width: 58px;
    height: 58px;
    object-fit: cover;
  }
  .about {
    flex: 1;
    min-width: 0;
  }
  .scene {
    display: block;
    max-width: 100%;
    font-size: 12px;
    line-height: 1.35;
    color: var(--accent);
  }
  .scene:hover {
    color: #a5d5ff;
    text-decoration: underline;
    text-underline-offset: 2px;
  }
  .title {
    font-family: var(--head);
    font-size: 17px;
    font-weight: 600;
    line-height: 1.35;
  }
  .artist {
    font-size: 13px;
    color: var(--text-2);
  }
  .none {
    font-size: 13px;
    color: var(--text-2);
  }
  .controls {
    display: grid;
    gap: 5px;
  }
  .buttons {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 16px;
  }
  .play {
    --cut: 8px;
    width: 46px;
    min-height: 36px;
    padding: 0;
  }
  .timeline {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .time {
    min-width: 34px;
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    color: var(--text-2);
  }
  .time:first-child {
    text-align: right;
  }
  .sound {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 4px;
  }
  .volume {
    display: flex;
    width: 116px;
    margin-left: 4px;
  }
  footer .icon:hover:not(:disabled) {
    background: var(--bg);
  }
  .outputs {
    inset: auto 20px calc(var(--player) + 10px) auto;
    width: 340px;
    max-height: calc(100vh - var(--player) - 80px);
    margin: 0;
    padding: 18px 18px 16px;
    overflow-y: auto;
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: 6px;
    box-shadow: 0 12px 40px #041017cc;
  }
  .outputs h2 {
    margin-bottom: 10px;
    font-size: 20px;
  }
  .outputs .link {
    margin-top: 14px;
  }
</style>
