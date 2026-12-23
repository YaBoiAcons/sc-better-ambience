<script lang="ts">
  /** Own artwork: a planet rising behind the content, tinted by star system. */
  const { tint }: { tint: "stanton" | "pyro" | "nyx" } = $props();
</script>

<div class="backdrop {tint}" aria-hidden="true">
  <div class="stars"></div>
  <div class="planet"></div>
  <div class="shade"></div>
</div>

<style>
  .backdrop {
    --glow: #6fc3ff;
    --land: #1d5f8a;
    --dark: #061722;
    position: absolute;
    inset: 0 0 auto;
    height: 470px;
    overflow: hidden;
    background: linear-gradient(#0d3148, var(--bg));
  }
  .pyro {
    --glow: #ff9a5c;
    --land: #7c3420;
    background: linear-gradient(#37211f, var(--bg));
  }
  .nyx {
    --glow: #a5a2ff;
    --land: #3c3c86;
    background: linear-gradient(#20254c, var(--bg));
  }
  .stars {
    position: absolute;
    inset: 0;
    background-image:
      radial-gradient(1.2px 1.2px at 12% 22%, #fff, transparent),
      radial-gradient(1px 1px at 27% 61%, #cfe9ff, transparent),
      radial-gradient(1.4px 1.4px at 43% 17%, #fff, transparent),
      radial-gradient(1px 1px at 58% 44%, #bcdcf2, transparent),
      radial-gradient(1px 1px at 71% 12%, #fff, transparent),
      radial-gradient(1.2px 1.2px at 88% 33%, #fff, transparent),
      radial-gradient(1px 1px at 6% 78%, #cfe9ff, transparent);
    background-size: 340px 260px;
    opacity: 0.7;
  }
  .planet {
    position: absolute;
    top: 62px;
    left: 22%;
    width: 1500px;
    height: 1500px;
    border-radius: 50%;
    background:
      radial-gradient(60% 9% at 40% 9%, color-mix(in srgb, var(--glow) 26%, transparent), transparent),
      radial-gradient(34% 5% at 66% 13%, color-mix(in srgb, var(--glow) 20%, transparent), transparent),
      radial-gradient(circle at 34% 0%, var(--land), var(--dark) 46%);
    box-shadow:
      inset 14px 22px 50px -8px var(--glow),
      -6px -10px 70px -4px color-mix(in srgb, var(--glow) 65%, transparent);
  }
  .shade {
    position: absolute;
    inset: 0;
    background: linear-gradient(transparent 22%, var(--bg) 97%);
  }
</style>
