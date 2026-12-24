<!--
  The scrolling part of a page. Another tab starts at the beginning again, and its cards rise into place
  one after the other. Tiles move sideways like the news in the RSI Launcher, and a line on the left
  shows where they disappear. All other content moves up and down and fades out where more is waiting.
-->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { slideWithWheel } from "../lib/slide";

  interface Props {
    tab: string;
    tiles?: boolean;
    children: Snippet;
  }
  const { tab, tiles = false, children }: Props = $props();
  /** Pixels that are hidden before and after the visible part. */
  let before = $state(0);
  let after = $state(0);

  function watch(content: HTMLElement): () => void {
    const sideways = tiles;
    const measure = () => {
      const { scrollLeft, scrollTop, scrollWidth, scrollHeight, clientWidth, clientHeight } = content;
      before = sideways ? scrollLeft : scrollTop;
      after = sideways
        ? scrollWidth - clientWidth - scrollLeft
        : scrollHeight - clientHeight - scrollTop;
    };
    // The window or the content can change its size without any scrolling.
    const sizes = new ResizeObserver(measure);
    sizes.observe(content);
    sizes.observe(content.firstElementChild!);
    content.addEventListener("scroll", measure, { passive: true });
    const release = sideways ? slideWithWheel(content) : undefined;
    return () => {
      sizes.disconnect();
      content.removeEventListener("scroll", measure);
      release?.();
    };
  }
</script>

<div class={["frame", { tiles, started: before > 1 }]}>
  {#key tab}
    <div
      class="content"
      style:--fade-top="{Math.min(before, 32)}px"
      style:--fade-bottom="{Math.min(Math.max(after, 0), 32)}px"
      {@attach watch}
    >
      <div class="inner">{@render children()}</div>
    </div>
  {/key}
</div>

<style>
  .frame {
    position: relative;
    min-height: 0;
    margin-top: 18px;
  }
  .content {
    --bar: 8px;
    height: 100%;
    padding: 0 28px 12px 0;
    overflow-y: auto;
    scrollbar-gutter: stable;
    /* The scroll bar at the right stays fully visible. */
    mask:
      linear-gradient(
          transparent,
          #000 var(--fade-top) calc(100% - var(--fade-bottom)),
          transparent
        )
        0 0 / calc(100% - var(--bar)) no-repeat,
      linear-gradient(#000, #000) 100% 0 / var(--bar) no-repeat;
  }

  /* The tiles disappear 16 pixels left of the place where the first one rests. */
  .tiles {
    margin: 18px 0 18px -16px;
  }
  .tiles .content {
    padding: 0 0 12px 16px;
    overflow: auto hidden;
    /* A tile that gets the focus rests where the first one rests. */
    scroll-padding: 0 36px 0 16px;
    scrollbar-gutter: auto;
    mask: none;
  }
  .tiles .content::-webkit-scrollbar-track {
    margin: 0 36px 0 16px;
  }
  .tiles .inner {
    height: 100%;
  }
  .tiles::before {
    content: "";
    position: absolute;
    inset: -24px auto 0 0;
    z-index: 1;
    width: 1px;
    background: linear-gradient(transparent, var(--accent) 40px calc(100% - 40px), transparent);
    opacity: 0;
    transition: opacity 0.2s;
    pointer-events: none;
  }
  .started::before {
    opacity: 1;
  }

  .content :global(.columns) {
    height: 100%;
    /* The gap is smaller, so a strip of the next column stays in sight. */
    margin-right: 36px;
    columns: 250px;
    column-gap: 18px;
  }
  /* Keeps the last column away from the edge of the window. */
  .content :global(.columns > *)::after {
    content: "";
    position: absolute;
    top: 0;
    left: 100%;
    width: 36px;
    height: 1px;
  }
  .content :global(.narrow) {
    max-width: 640px;
  }
  .content :global(:is(.columns, .narrow) > *),
  .inner > :global(.empty) {
    animation: rise 0.36s cubic-bezier(0.2, 0.7, 0.3, 1) backwards;
    animation-delay: calc(min(sibling-index() - 1, 8) * 45ms);
  }
  @keyframes rise {
    from {
      transform: translateY(18px);
      opacity: 0;
    }
  }
</style>
