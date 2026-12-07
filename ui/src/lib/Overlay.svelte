<script lang="ts">
  import type { Overlay } from './theme';

  // What a theme draws over everything: the lines of a screen, the curve of a
  // tube, the pixels of a liquid crystal, the dots of printed paper, film
  // grain. Touches pass through it.
  let { kind, fixed = false, motion = true }: { kind: Overlay; fixed?: boolean; motion?: boolean } = $props();
</script>

{#if kind !== 'none'}
  <div class="overlay {kind}" class:fixed aria-hidden="true">
    {#if kind === 'crt' && motion}
      <i></i>
    {/if}
  </div>
{/if}

<style>
  .overlay {
    position: absolute;
    top: 0;
    right: 0;
    bottom: 0;
    left: 0;
    overflow: hidden;
    pointer-events: none;
    z-index: 3;
  }
  .overlay.fixed {
    position: fixed;
  }
  .scanlines {
    background: repeating-linear-gradient(0deg, rgba(0, 0, 0, 0.26) 0, rgba(0, 0, 0, 0.26) 1px, transparent 1px, transparent 3px);
  }
  .crt {
    background:
      radial-gradient(ellipse at 50% 50%, transparent 58%, rgba(0, 0, 0, 0.6) 100%),
      repeating-linear-gradient(0deg, rgba(0, 0, 0, 0.3) 0, rgba(0, 0, 0, 0.3) 1px, transparent 1px, transparent 3px);
  }
  /* The band of a refreshing picture, drifting down. */
  .crt i {
    position: absolute;
    left: 0;
    right: 0;
    top: 0;
    height: 100%;
    background: linear-gradient(180deg, transparent 82%, rgba(255, 255, 255, 0.05) 92%, transparent 100%);
    animation: refresh 7s linear infinite;
    will-change: transform;
  }
  @keyframes refresh {
    from {
      transform: translate3d(0, -100%, 0);
    }
    to {
      transform: translate3d(0, 20%, 0);
    }
  }
  /* Fine gaps between pixels in the colour of the glass, and the shadow the
     frame of the screen throws on it. */
  .lcd {
    background-image: linear-gradient(var(--bg) 0.5px, transparent 0.5px), linear-gradient(90deg, var(--bg) 0.5px, transparent 0.5px);
    background-size: 2px 2px;
    opacity: 0.5;
  }
  .lcd::after {
    content: '';
    position: absolute;
    top: 0;
    right: 0;
    bottom: 0;
    left: 0;
    box-shadow: inset 0 0 7vmin rgba(0, 0, 0, 0.45);
  }
  .halftone {
    background-image: radial-gradient(rgba(0, 0, 0, 0.2) 30%, transparent 33%);
    background-size: 1.3vmin 1.3vmin;
    -webkit-mask-image: linear-gradient(315deg, #000 0%, transparent 38%);
    mask-image: linear-gradient(315deg, #000 0%, transparent 38%);
  }
  .grain {
    opacity: 0.13;
    background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='180' height='180'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='.85' numOctaves='2' stitchTiles='stitch'/%3E%3CfeColorMatrix values='0 0 0 0 1 0 0 0 0 1 0 0 0 0 1 0 0 0 .7 -.15'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23n)'/%3E%3C/svg%3E");
  }
  @media (prefers-reduced-motion: reduce) {
    .crt i {
      display: none;
    }
  }
</style>
