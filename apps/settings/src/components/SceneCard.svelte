<script lang="ts">
  import type { Snippet } from "svelte";

  const { title, subtitle, children }: { title?: string; subtitle?: string; children: Snippet } =
    $props();
</script>

<section class="cut">
  {#if title}
    <header>
      <h2>{title}</h2>
      {#if subtitle}<p>{subtitle}</p>{/if}
    </header>
  {/if}
  <div class="rows">{@render children()}</div>
</section>

<style>
  section {
    --fill: #0b2230f2;
    break-inside: avoid;
    margin-bottom: 18px;
    padding: 1px 1px 12px;
  }
  header {
    padding: 14px 16px 10px;
  }
  h2 {
    font-size: 20px;
  }
  p {
    font-size: 12px;
    color: var(--text-3);
  }
  .rows:first-child {
    padding-top: 8px;
  }
</style>
