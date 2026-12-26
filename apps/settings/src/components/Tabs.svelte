<script lang="ts" generics="Id extends string">
  interface Props {
    tabs: { id: Id; label: string }[];
    selected: Id;
    onselect: (id: Id) => void;
  }
  const { tabs, selected, onselect }: Props = $props();
</script>

<div class="tabs" role="tablist">
  {#each tabs as tab (tab.id)}
    <button role="tab" aria-selected={tab.id === selected} onclick={() => onselect(tab.id)}>
      {tab.label}
    </button>
  {/each}
</div>

<style>
  .tabs {
    position: relative;
    display: flex;
    gap: 24px;
  }
  /* One line for all tabs. It slides to the selected one. */
  .tabs::after {
    content: "";
    position: absolute;
    bottom: 0;
    left: anchor(left);
    width: anchor-size(width);
    height: 2px;
    background: var(--text);
    position-anchor: --selected-tab;
    transition:
      left 0.28s cubic-bezier(0.3, 0.7, 0.2, 1),
      width 0.28s cubic-bezier(0.3, 0.7, 0.2, 1);
  }
  button {
    padding: 8px 0 12px;
    font-family: var(--head);
    font-size: 18px;
    font-weight: 600;
    text-shadow: 0 1px 6px #06141c;
  }
  button:hover {
    color: #cfe9ff;
  }
  [aria-selected="true"] {
    anchor-name: --selected-tab;
  }
</style>
