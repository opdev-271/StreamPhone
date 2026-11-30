<script lang="ts">
  import type { Skin } from './deckstyle';

  // A decoration drawn into a key, behind its icon and label. Shapes at the
  // bottom edge (clouds, waves, hills) are SVG; patterns are CSS. All of it is
  // in the ornament colour, so a pack or theme changes it with one variable.
  let { kind }: { kind: Skin } = $props();
</script>

{#if kind === 'clouds'}
  <svg class="orn bottom" viewBox="0 0 100 40" preserveAspectRatio="none" aria-hidden="true">
    <path d="M0 40 V26 C6 18 14 18 19 23 C22 13 34 11 40 19 C45 12 55 13 58 21 C63 15 72 16 75 23 C80 17 90 17 94 24 C97 22 100 23 100 24 V40 Z" />
    <path class="back" d="M0 40 V31 C8 26 16 27 22 31 C30 24 42 25 48 31 C56 25 68 26 74 31 C82 26 93 27 100 31 V40 Z" />
  </svg>
{:else if kind === 'waves'}
  <svg class="orn bottom" viewBox="0 0 100 40" preserveAspectRatio="none" aria-hidden="true">
    <path d="M0 22 C12 14 25 14 37 22 S62 30 75 22 S94 14 100 18 V40 H0 Z" />
    <path class="back" d="M0 30 C12 24 25 24 37 30 S62 36 75 30 S94 24 100 27 V40 H0 Z" />
  </svg>
{:else if kind === 'hills'}
  <svg class="orn bottom" viewBox="0 0 100 40" preserveAspectRatio="none" aria-hidden="true">
    <path d="M0 40 V24 Q22 6 46 24 Q62 34 78 20 Q90 12 100 18 V40 Z" />
    <path class="back" d="M0 40 V32 Q30 20 58 32 Q80 40 100 28 V40 Z" />
  </svg>
{:else if kind === 'sparkles'}
  <svg class="orn" viewBox="0 0 100 100" aria-hidden="true">
    <path d="M14 8 L16 16 L24 18 L16 20 L14 28 L12 20 L4 18 L12 16 Z" />
    <path d="M84 70 L85.5 76 L92 77.5 L85.5 79 L84 85 L82.5 79 L76 77.5 L82.5 76 Z" />
    <path d="M82 10 L83 14 L87 15 L83 16 L82 20 L81 16 L77 15 L81 14 Z" />
    <circle cx="10" cy="84" r="1.6" /><circle cx="90" cy="44" r="1.2" /><circle cx="26" cy="92" r="1" />
  </svg>
{:else if kind === 'bubbles'}
  <svg class="orn" viewBox="0 0 100 100" aria-hidden="true">
    <circle cx="86" cy="86" r="14" /><circle cx="66" cy="94" r="7" /><circle cx="12" cy="14" r="8" class="back" />
    <circle cx="94" cy="62" r="4" class="back" /><circle cx="24" cy="30" r="3" class="back" />
  </svg>
{:else if kind === 'stars'}
  <svg class="orn" viewBox="0 0 100 100" aria-hidden="true">
    <path d="M80 10 L82.5 17 L90 17.5 L84 22 L86 29 L80 25 L74 29 L76 22 L70 17.5 L77.5 17 Z" />
    <circle cx="12" cy="18" r="1.4" /><circle cx="28" cy="8" r="0.9" /><circle cx="90" cy="48" r="1" /><circle cx="8" cy="60" r="1.1" />
    <circle cx="20" cy="88" r="1.4" /><circle cx="70" cy="92" r="0.9" /><circle cx="94" cy="80" r="1.3" /><circle cx="54" cy="6" r="0.8" />
  </svg>
{:else if kind === 'hearts'}
  <svg class="orn" viewBox="0 0 100 100" aria-hidden="true">
    <path d="M84 92 C70 82 70 72 77 70 C81 69 84 72 84 74 C84 72 87 69 91 70 C98 72 98 82 84 92 Z" />
    <path class="back" d="M14 24 C6 18 6 12 10 11 C12 10.5 14 12 14 13.5 C14 12 16 10.5 18 11 C22 12 22 18 14 24 Z" />
  </svg>
{:else if kind !== 'none'}
  <span class="orn pattern {kind}" aria-hidden="true"></span>
{/if}

<style>
  .orn {
    position: absolute;
    left: 0;
    right: 0;
    top: 0;
    bottom: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
    fill: var(--ornament, rgba(255, 255, 255, 0.32));
    z-index: 0;
  }
  .bottom {
    top: auto;
    height: 38%;
  }
  .back {
    opacity: 0.55;
  }
  .pattern {
    display: block;
    --o: var(--ornament, rgba(255, 255, 255, 0.18));
  }
  .grid {
    background-image: linear-gradient(var(--o) 1px, transparent 1px), linear-gradient(90deg, var(--o) 1px, transparent 1px);
    background-size: 18% 18%;
    background-position: center;
  }
  .scanlines {
    background-image: repeating-linear-gradient(0deg, var(--o) 0 1px, transparent 1px 0.7vmin);
  }
  .stripes {
    background-image: repeating-linear-gradient(135deg, var(--o) 0 1.4vmin, transparent 1.4vmin 2.8vmin);
  }
  .dots {
    background-image: radial-gradient(var(--o) 18%, transparent 20%);
    background-size: 2.6vmin 2.6vmin;
  }
</style>
