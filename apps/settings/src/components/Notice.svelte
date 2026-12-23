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
    margin-bottom: 14px;
    padding: 10px 14px;
    background: #0b2230ee;
    border-left: 3px solid var(--accent);
    border-radius: 0 4px 4px 0;
  }
  .notice :global(.link) {
    margin-left: auto;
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
