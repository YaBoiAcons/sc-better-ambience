<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon, { type IconName } from "./Icon.svelte";

  interface Props {
    failure?: boolean;
    icon?: IconName;
    children: Snippet;
  }
  const { failure = false, icon = "warning", children }: Props = $props();
</script>

<p class={["notice", { failure }]} role={failure ? "alert" : undefined}>
  <Icon name={icon} />{@render children()}
</p>

<style>
  .notice {
    display: flex;
    align-items: center;
    gap: 10px;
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
  .notice :global(.link + .link) {
    margin-left: 10px;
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
