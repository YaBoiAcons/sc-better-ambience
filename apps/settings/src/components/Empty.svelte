<script lang="ts">
  const { title, text }: { title: string; text: string } = $props();
</script>

<div class="empty">
  <h2>{title}</h2>
  <p class="muted">{text}</p>
</div>

<style>
  .empty {
    display: grid;
    gap: 8px;
    max-width: 440px;
    padding: 36px 0;
  }
  h2 {
    font-size: 22px;
  }
</style>
