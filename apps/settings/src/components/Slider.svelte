<script lang="ts">
  interface Props {
    value: number;
    label: string;
    min?: number;
    max?: number;
    step?: number;
    onchange: (value: number) => void;
  }
  const { value, label, min = 0, max = 1, step = 0.01, onchange }: Props = $props();
  const share = $derived(((value - min) / (max - min)) * 100);
</script>

<input
  type="range"
  aria-label={label}
  {min}
  {max}
  {step}
  {value}
  style:--share="{share}%"
  oninput={(event) => onchange(event.currentTarget.valueAsNumber)}
/>
