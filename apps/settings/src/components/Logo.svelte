<!-- The letters BA, cut through by a sound wave. -->
<script lang="ts">
  const id = $props.id();
  const wave = "M4 62h74l8-18 11 44 12-66 12 78 10-50 6 12h99";
</script>

<svg width="76" height="38" viewBox="0 0 240 120" fill="none" role="img" aria-label="Better Ambience">
  <mask {id}>
    <path fill="#fff" d="M0 0h240v120H0z" />
    <path d={wave} stroke="#000" stroke-width="14" stroke-linejoin="round" />
  </mask>
  <g fill="#54adf7" fill-rule="evenodd" mask="url(#{id})">
    <path
      d="M34 10h62l12.8 16-4.4 22-12.2 11 11.4 13-4.4 22L80 110H14ZM52 30h30l3.2 4-2.4 12-7 5h-28ZM44 70h32l4.8 6-1.8 9-7 5H40Z"
    />
    <path d="M172 10h28l14 100h-24l-2.6-22h-34L142 110h-24ZM181.6 32l3.8 36h-22Z" />
  </g>
  <path d={wave} stroke="#fff" stroke-width="5" stroke-linejoin="round" stroke-linecap="round" />
</svg>

<style>
  svg {
    flex: none;
    /* The window can also be moved by the logo. */
    pointer-events: none;
  }
</style>
