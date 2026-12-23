<script lang="ts" module>
  import nyx from "../assets/backdrops/nyx.webp";
  import pyro from "../assets/backdrops/pyro.webp";
  import stanton from "../assets/backdrops/stanton.webp";

  /** Own artwork, one view for each star system: see tools/backdrops. */
  const views = { stanton, pyro, nyx };
  export type View = keyof typeof views;
</script>

<script lang="ts">
  import { fade } from "svelte/transition";

  const { view }: { view: View } = $props();
  const calm = matchMedia("(prefers-reduced-motion: reduce)").matches;
  let shown = $state<string>();

  // The old view stays until the new one is ready, so nothing flashes.
  $effect(() => {
    const image = new Image();
    let current = true;
    image.src = views[view];
    void image
      .decode()
      .catch(() => {})
      .then(() => {
        if (current) shown = image.src;
      });
    return () => {
      current = false;
    };
  });
</script>

<div class="backdrop" aria-hidden="true">
  {#key shown}
    {#if shown}
      <img src={shown} alt="" draggable="false" transition:fade|global={{ duration: calm ? 0 : 450 }} />
    {/if}
  {/key}
</div>

<style>
  .backdrop {
    position: absolute;
    inset: 0 0 auto;
    height: min(100%, 760px);
    overflow: hidden;
  }
  img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 80% 0;
  }
  /* The view sinks into the window color, and text on it stays readable. */
  .backdrop::after {
    content: "";
    position: absolute;
    inset: 0;
    background:
      linear-gradient(transparent 18%, color-mix(in srgb, var(--bg) 62%, transparent) 58%, var(--bg)),
      linear-gradient(90deg, color-mix(in srgb, var(--bg) 72%, transparent), color-mix(in srgb, var(--bg) 25%, transparent) 50%, transparent 78%);
  }
</style>
