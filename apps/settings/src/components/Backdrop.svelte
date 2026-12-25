<script lang="ts">
  import backdrop from "../assets/backdrop.webp";
</script>

<div class="backdrop" aria-hidden="true">
  <img src={backdrop} alt="" draggable="false" />
</div>

<style>
  .backdrop {
    position: absolute;
    inset: 0 0 auto;
    height: min(100%, 760px);
    overflow: hidden;
  }
  img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 80% 0;
  }
  /* The view sinks into the window color, and text on it stays readable. */
  .backdrop::after {
    content: "";
    position: absolute;
    inset: 0;
    background:
      linear-gradient(transparent 18%, color-mix(in srgb, var(--bg) 62%, transparent) 58%, var(--bg)),
      linear-gradient(90deg, color-mix(in srgb, var(--bg) 72%, transparent), color-mix(in srgb, var(--bg) 25%, transparent) 50%, transparent 78%);
  }
</style>
