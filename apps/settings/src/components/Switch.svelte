<script lang="ts">
  interface Props {
    checked: boolean;
    label: string;
    onchange: (checked: boolean) => void;
  }
  const { checked, label, onchange }: Props = $props();
</script>

<button class="switch" role="switch" aria-checked={checked} onclick={() => onchange(!checked)}>
  <span class="track"><span class="knob"></span></span>
  <span>{label}</span>
</button>

<style>
  .switch {
    display: flex;
    align-items: center;
    gap: 10px;
    text-align: left;
    color: var(--text-2);
  }
  .switch:hover {
    color: var(--text);
  }
  .track {
    flex: none;
    width: 34px;
    height: 18px;
    padding: 2px;
    border: 1px solid var(--line-strong);
    border-radius: 9px;
    transition: background 0.15s;
  }
  .knob {
    display: block;
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: var(--text-3);
    transition: transform 0.15s;
  }
  [aria-checked="true"] .track {
    background: var(--accent);
    border-color: var(--accent);
  }
  [aria-checked="true"] .knob {
    background: var(--bg);
    transform: translateX(16px);
  }
</style>
