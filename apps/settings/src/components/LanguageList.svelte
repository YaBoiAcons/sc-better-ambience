<script lang="ts">
  import type { Language } from "../lib/api";
  import { languageNames } from "../lib/i18n";
  import type { Store } from "../lib/store.svelte";
  import Choices, { type Choice } from "./Choices.svelte";

  const { store, onselect }: { store: Store; onselect: (language: Language) => void } = $props();
  const t = $derived(store.t);
  const ofWindows = $derived(store.setup.systemLanguage);
  const choices: Choice<Language>[] = $derived([
    {
      value: "system",
      label: t("settings.languageSystem"),
      detail: languageNames.find(([code]) => code === ofWindows)?.[1],
      detailLang: ofWindows,
    },
    ...languageNames.map(([code, name]) => ({ value: code, label: name, lang: code })),
  ]);
</script>

<Choices label={t("tab.language")} {choices} selected={store.config.language} {onselect} />
