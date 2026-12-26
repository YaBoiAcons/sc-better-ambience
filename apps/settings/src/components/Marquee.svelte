<!-- One line of text. If it is too long, it slides to and fro, so all of it can be read. -->
<script lang="ts">
  const { text }: { text: string } = $props();
  /** Pixels per second. */
  const SPEED = 40;
  /** The width of the soft edge on the right. */
  const EDGE = 16;
  let room = $state(0);
  let width = $state(0);
  // Rounding can make a text that fits look one pixel too long.
  const way = $derived(width > room + 1 ? width - room + EDGE : 0);
</script>

{#key text}
  <div class={["line", { moving: way }]} title={text} bind:clientWidth={room}>
    <span
      bind:offsetWidth={width}
      style:--way="{-way}px"
      style:animation-duration="{Math.max(way / SPEED / 0.7, 5)}s">{text}</span
    >
  </div>
{/key}

<style>
  .line {
    overflow: hidden;
    white-space: nowrap;
  }
  .moving {
    mask-image: linear-gradient(90deg, #000 calc(100% - 16px), transparent);
  }
  span {
    display: inline-block;
    vertical-align: top;
  }
  .moving span {
    animation: slide linear infinite alternate;
  }
  .moving:hover span {
    animation-play-state: paused;
  }
  /* The text rests at both ends. */
  @keyframes slide {
    from,
    15% {
      transform: none;
    }
    85%,
    to {
      transform: translateX(var(--way));
    }
  }
</style>
