<!--
  The scrolling part of a page. Another tab starts at the top again, and its cards rise into place one
  after the other. Where more content waits above or below, the edge fades out.
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  const { tab, children }: { tab: string; children: Snippet } = $props();
</script>

{#key tab}
  <div class="content">{@render children()}</div>
{/key}

<style>
  .content {
    --bar: 10px;
    flex: 1;
    min-height: 0;
    margin-top: 18px;
    padding: 0 26px 12px 0;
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
    animation:
      fade-top linear both,
      fade-bottom linear both;
    animation-timeline: scroll(self);
    animation-range:
      0 48px,
      calc(100% - 48px) 100%;
  }
  @keyframes fade-top {
    to {
      --fade-top: 32px;
    }
  }
  @keyframes fade-bottom {
    from {
      --fade-bottom: 32px;
    }
  }
  .content :global(.columns) {
    columns: 250px;
    column-gap: 18px;
  }
  .content :global(.narrow) {
    max-width: 640px;
  }
  .content :global(:is(.columns, .narrow) > *),
  .content > :global(.empty) {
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
