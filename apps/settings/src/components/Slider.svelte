<script lang="ts">
  interface Props {
    value: number;
    label: string;
    min?: number;
    max?: number;
    step?: number | "any";
    /** The value in words, if the number alone says little. */
    text?: string;
    disabled?: boolean;
    /** Follows every movement. */
    onchange: (value: number) => void;
    /** The user let go. */
    onrelease?: (value: number) => void;
  }
  const {
    value, label, min = 0, max = 1, step = 0.01, text, disabled = false, onchange, onrelease,
  }: Props = $props();
  const share = $derived(((value - min) / (max - min)) * 100);
</script>

<input
  type="range"
  aria-label={label}
  aria-valuetext={text}
  {disabled}
  {min}
  {max}
  {step}
  {value}
  style:--share="{share}%"
  oninput={(event) => onchange(event.currentTarget.valueAsNumber)}
  onchange={(event) => onrelease?.(event.currentTarget.valueAsNumber)}
/>
