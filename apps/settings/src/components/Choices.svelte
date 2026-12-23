<!-- A list from which exactly one entry is chosen. -->
<script lang="ts" module>
  export interface Choice<Value extends string> {
    value: Value;
    label: string;
    /** The language of the label, if it isn't the one of the app. */
    lang?: string;
    /** A sentence below the label. */
    hint?: string;
    /** A short addition at the end of the row. */
    detail?: string;
    detailLang?: string;
  }
</script>

<script lang="ts" generics="Value extends string">
  interface Props {
    /** The visible title of the list, or its name for screen readers. */
    label: string;
    titled?: boolean;
    choices: Choice<Value>[];
    selected: Value;
    onselect: (value: Value) => void;
  }
  const { label, titled = false, choices, selected, onselect }: Props = $props();
  const id = $props.id();
</script>

{#if titled}<p class="label title" id="{id}-title">{label}</p>{/if}
<div
  role="radiogroup"
  aria-label={titled ? undefined : label}
  aria-labelledby={titled ? `${id}-title` : undefined}
>
  {#each choices as choice (choice.value)}
    <label>
      <input
        type="radio"
        name={id}
        value={choice.value}
        checked={choice.value === selected}
        onchange={() => onselect(choice.value)}
      />
      <span class="text">
        <span lang={choice.lang}>{choice.label}</span>
        {#if choice.hint}<span class="hint">{choice.hint}</span>{/if}
      </span>
      {#if choice.detail}<span class="detail" lang={choice.detailLang}>{choice.detail}</span>{/if}
    </label>
  {/each}
</div>

<style>
  .title {
    margin-bottom: 6px;
  }
  label {
    display: flex;
    align-items: center;
    gap: 14px;
    min-height: 46px;
    padding: 8px 12px;
    border-radius: 4px;
    font-size: 15px;
    cursor: pointer;
  }
  label + label {
    border-top: 1px solid var(--line);
  }
  label:hover {
    background: var(--raised);
  }
  label:has(:checked) {
    background: var(--active);
  }
  label:has(:focus-visible) {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
  input {
    appearance: none;
    flex: none;
    width: 18px;
    height: 18px;
    margin: 0;
    border: 2px solid var(--line-strong);
    border-radius: 50%;
    outline: none;
    cursor: pointer;
  }
  input:checked {
    background: radial-gradient(circle, var(--accent) 42%, transparent 50%);
    border-color: var(--accent);
  }
  .text {
    display: grid;
    line-height: 1.4;
  }
  .hint {
    font-size: 13px;
    color: var(--text-2);
  }
  .detail {
    margin-left: auto;
    color: var(--text-2);
  }
</style>
