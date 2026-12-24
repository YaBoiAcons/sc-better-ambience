<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";

  const { failure = false, children }: { failure?: boolean; children: Snippet } = $props();
</script>

<p class={["notice", { failure }]} role={failure ? "alert" : undefined}>
  <Icon name="warning" />{@render children()}
</p>

<style>
  .notice {
    display: flex;
    align-items: center;
    gap: 10px;
    /* Two lines fit between the title bar and the tabs, even in the smallest window. */
    min-height: 42px;
    padding: 6px 14px;
    line-height: 20px;
    background: #0b2230ee;
    border-left: 3px solid var(--accent);
    border-radius: 0 4px 4px 0;
  }
  .notice :global(.link) {
    margin-left: auto;
    white-space: nowrap;
  }
  .notice :global(svg) {
    flex: none;
    color: var(--accent);
  }
  .failure {
    border-color: var(--bad);
  }
  .failure :global(svg) {
    color: var(--bad);
  }
</style>
