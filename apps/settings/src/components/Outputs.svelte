<!-- The devices that can play the music. -->
<script lang="ts">
  import type { AudioDevice } from "../lib/api";
  import type { Store } from "../lib/store.svelte";
  import Choices, { type Choice } from "./Choices.svelte";

  const { store, titled = false }: { store: Store; titled?: boolean } = $props();
  const t = $derived(store.t);
  const chosen = $derived(store.config.output);
  let devices = $state.raw<AudioDevice[]>();
  $effect(() => {
    void store.api.outputs().then((found) => (devices = found));
  });

  /** The chosen device in the list. Its id can have changed, for example at another USB port. */
  const connected = $derived(
    devices?.find((device) => device.id === chosen?.id) ??
      devices?.find((device) => device.name === chosen?.name),
  );
  const choices = $derived.by(() => {
    const list: Choice<string>[] = [{ value: "", label: t("output.default") }];
    list.push(...(devices ?? []).map(({ id, name }) => ({ value: id, label: name })));
    if (chosen && !connected) {
      list.push({ value: chosen.id, label: chosen.name, hint: t("output.missing") });
    }
    return list;
  });

  function choose(id: string): void {
    // A device that isn't connected can only be the one that is chosen already.
    store.config.output = devices?.find((device) => device.id === id) ?? null;
    store.changed();
  }
</script>

{#if devices}
  <Choices
    label={t("output")}
    {titled}
    {choices}
    selected={chosen ? (connected ?? chosen).id : ""}
    onselect={choose}
  />
{/if}
