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
    height: 75%;
    overflow: hidden;
  }
  img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 80% 0;
    /*
      Like in the RSI Launcher, the view is clear at the top and sinks into the plain window colour,
      here in the lower part. The stops follow a soft curve, because an even gradient shows an edge
      where it ends.
    */
    mask-image: linear-gradient(
      #000 20%,
      rgb(0 0 0 / 0.8) 37%,
      rgb(0 0 0 / 0.64) 46%,
      rgb(0 0 0 / 0.5) 55%,
      rgb(0 0 0 / 0.32) 64%,
      rgb(0 0 0 / 0.19) 71%,
      rgb(0 0 0 / 0.1) 79%,
      rgb(0 0 0 / 0.04) 88%,
      transparent
    );
  }
</style>
