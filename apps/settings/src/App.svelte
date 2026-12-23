<script lang="ts">
  import { connect } from "./lib/api";
  import { Store } from "./lib/store.svelte";
  import Window from "./Window.svelte";

  async function open(): Promise<Store> {
    const api = await connect();
    return new Store(api, await api.load());
  }
</script>

{#await open() then store}
  <Window {store} />
{/await}
