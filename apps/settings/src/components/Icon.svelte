<script lang="ts" module>
  /** Own line icons on a 24 pixel grid. */
  const shapes = {
    planet: "M12 6.5a5.5 5.5 0 1 0 0 11 5.5 5.5 0 0 0 0-11ZM7 14.5c-3 1.9-4.8 3.6-4.3 4.4.8 1.4 6.7-.8 12.1-4.2s9.2-7.5 8.3-8.9c-.5-.8-3-.3-6.1 1",
    contract: "M6 3.5h8.5L19 8v12.5H6zM14 3.5V8.5h5M9 12.5h7M9 16h5",
    pulse: "M2.5 12.5h4l2.5-7 5 13 2.5-6h5",
    playlist: "M4 6.5h11M4 11.5h8M4 16.5h6M17.5 17V6.5l3.5 1.5M17.5 17a2.2 2.2 0 1 1-4.4 0 2.2 2.2 0 0 1 4.4 0Z",
    sliders: "M4 7h9M17 7h3M4 17h3M11 17h9M15 4.8v4.4M9 14.8v4.4",
    play: "M7 4.5 19 12 7 19.5z",
    pause: "M8 5v14M16 5v14",
    stop: "M6 6h12v12H6z",
    next: "M5 5l10 7-10 7zM19 5v14",
    previous: "M19 5 9 12l10 7zM5 5v14",
    close: "M5 5l14 14M19 5 5 19",
    minimize: "M5 18h14",
    file: "M9 18.5V6l10-2v12M9 18.5a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0ZM19 16a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0Z",
    folder: "M3 6h6l2 2.5h10V19H3z",
    plus: "M12 5v14M5 12h14",
    up: "M6 14.5l6-6 6 6",
    down: "M6 9.5l6 6 6-6",
    search: "M10.5 4.5a6 6 0 1 0 0 12 6 6 0 0 0 0-12ZM15 15l5 5",
    speaker: "M4 9.5h3.5L12 5.5v13l-4.5-4H4zM15.5 9a4 4 0 0 1 0 6M18 6.5a7.5 7.5 0 0 1 0 11",
    muted: "M4 9.5h3.5L12 5.5v13l-4.5-4H4zM16 9.5l5 5M21 9.5l-5 5",
    headphones: "M4 14v-2a8 8 0 0 1 16 0v2M4 13.5h3.5V20H6a2 2 0 0 1-2-2zM20 13.5h-3.5V20H18a2 2 0 0 0 2-2z",
    warning: "M12 4 2.8 20h18.4zM12 10v4.5M12 17v.5",
    download: "M12 4v11M7.5 10.5 12 15l4.5-4.5M5 19.5h14",
    check: "M5 12.5l4.5 4.5L19 7.5",
  };

  export type IconName = keyof typeof shapes;
</script>

<script lang="ts">
  const { name, size = 18 }: { name: IconName; size?: number } = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width="1.7"
  stroke-linejoin="round"
  stroke-linecap="round"
  aria-hidden="true"
>
  <path d={shapes[name]} />
</svg>
