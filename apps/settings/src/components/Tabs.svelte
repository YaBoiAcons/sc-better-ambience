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
    display: flex;
    gap: 24px;
  }
  button {
    padding: 8px 0 10px;
    border-bottom: 2px solid transparent;
    font-family: var(--head);
    font-size: 18px;
    font-weight: 600;
    text-shadow: 0 1px 6px #06141c;
  }
  button:hover {
    color: #cfe9ff;
  }
  [aria-selected="true"] {
    border-color: var(--text);
  }
</style>
