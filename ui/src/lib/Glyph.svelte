<script lang="ts">
  import { brands, icons } from './icons';
  import { motionOf } from './motion';

  // One icon by name: a Lucide line icon, or a brand logo (filled, one path).
  // With `animate`, raising `play` makes the icon do its motion once.
  let {
    name,
    size = '58%',
    stroke = 2.1,
    animate = false,
    play = 0,
  }: { name: string | undefined; size?: string | number; stroke?: number; animate?: boolean; play?: number } = $props();

  const brand = $derived(name ? brands[name] : undefined);
  const Icon = $derived(icons[name ?? 'square'] ?? icons.square);
  const motion = $derived(animate ? motionOf(name, !!brand) : null);

  let host = $state<HTMLSpanElement>();

  // Each press starts the motion over: drop the class, let the browser notice,
  // add it again.
  $effect(() => {
    const count = play;
    const svg = host?.querySelector('svg');
    if (!svg || !motion || !count) return;
    if (motion === 'draw') {
      // Drawing a line needs its length.
      for (const part of svg.querySelectorAll<SVGGeometryElement>('path, line, polyline, polygon, circle, rect, ellipse')) {
        try {
          part.style.setProperty('--len', String(Math.ceil(part.getTotalLength()) + 1));
        } catch {
          /* an old WebView without lengths for this shape: it just appears */
        }
      }
    }
    svg.classList.remove('gm-run');
    void svg.getBoundingClientRect();
    svg.classList.add('gm-run');
  });
</script>

<span class="host" bind:this={host}>
  {#if brand}
    <svg class="brand gm gm-{motion ?? 'none'}" viewBox="-2.3 -2.3 28.6 28.6" width={size} height={size} fill="currentColor" aria-hidden="true"><path d={brand.path} /></svg>
  {:else}
    <Icon {size} strokeWidth={stroke} class="gm gm-{motion ?? 'none'}" />
  {/if}
</span>

<style>
  /* The wrapper only gives the effect something to look in; the icon keeps
     sizing itself against the key around it. */
  .host {
    display: contents;
  }
  /* Logos fill their box edge to edge, line icons have some air around them:
     the wider view box gives logos the same air (a transform would fight the
     motions). */

  :global(svg.gm) {
    transform-origin: 50% 50%;
  }
  /* Long-hand: in the short form an empty name would be read as a fill mode. */
  :global(svg.gm.gm-run) {
    animation-name: var(--gm-a, none);
    animation-duration: var(--gm-t, 0.8s);
    animation-timing-function: var(--gm-e, cubic-bezier(0.3, 1.4, 0.5, 1));
    animation-fill-mode: both;
  }
  :global(svg.gm-spin) {
    --gm-a: gm-spin;
    --gm-t: 0.9s;
    --gm-e: cubic-bezier(0.5, 0, 0.3, 1);
  }
  :global(svg.gm-spin-back) {
    --gm-a: gm-spin-back;
    --gm-t: 0.9s;
    --gm-e: cubic-bezier(0.5, 0, 0.3, 1);
  }
  :global(svg.gm-ring) {
    --gm-a: gm-ring;
    --gm-t: 0.9s;
    --gm-e: ease-in-out;
    transform-origin: 50% 12%;
  }
  :global(svg.gm-beat) {
    --gm-a: gm-beat;
    --gm-t: 0.85s;
    --gm-e: ease-in-out;
  }
  :global(svg.gm-shake) {
    --gm-a: gm-shake;
    --gm-t: 0.55s;
    --gm-e: ease-in-out;
  }
  :global(svg.gm-hop) {
    --gm-a: gm-hop;
    --gm-t: 0.7s;
    --gm-e: ease-out;
    transform-origin: 50% 100%;
  }
  :global(svg.gm-pop) {
    --gm-a: gm-pop;
    --gm-t: 0.6s;
  }
  :global(svg.gm-flip) {
    --gm-a: gm-flip;
    --gm-t: 0.8s;
    --gm-e: cubic-bezier(0.6, 0, 0.3, 1);
  }
  :global(svg.gm-swing) {
    --gm-a: gm-swing;
    --gm-t: 0.9s;
    --gm-e: ease-in-out;
    transform-origin: 50% 90%;
  }
  :global(svg.gm-flicker) {
    --gm-a: gm-flicker;
    --gm-t: 0.8s;
    --gm-e: linear;
  }
  :global(svg.gm-drift) {
    --gm-a: gm-drift;
    --gm-t: 1.1s;
    --gm-e: ease-in-out;
  }
  :global(svg.gm-pulse) {
    --gm-a: gm-pulse;
    --gm-t: 0.8s;
    --gm-e: ease-out;
  }
  :global(svg.gm-fly) {
    --gm-a: gm-fly;
    --gm-t: 0.85s;
    --gm-e: ease-in-out;
  }
  :global(svg.gm-right) {
    --gm-a: gm-right;
    --gm-t: 0.6s;
    --gm-e: ease-in-out;
  }
  :global(svg.gm-left) {
    --gm-a: gm-left;
    --gm-t: 0.6s;
    --gm-e: ease-in-out;
  }
  :global(svg.gm-up) {
    --gm-a: gm-up;
    --gm-t: 0.6s;
    --gm-e: ease-in-out;
  }
  :global(svg.gm-down) {
    --gm-a: gm-down;
    --gm-t: 0.6s;
    --gm-e: ease-in-out;
  }
  /* Drawing: each line traces itself, one a moment after the other. */
  :global(svg.gm-draw.gm-run > *) {
    stroke-dasharray: var(--len, 100);
    animation: gm-draw 0.9s cubic-bezier(0.45, 0, 0.2, 1) both;
  }
  :global(svg.gm-draw.gm-run > :nth-child(2)) {
    animation-delay: 0.08s;
  }
  :global(svg.gm-draw.gm-run > :nth-child(3)) {
    animation-delay: 0.16s;
  }
  :global(svg.gm-draw.gm-run > :nth-child(n + 4)) {
    animation-delay: 0.24s;
  }

  @keyframes -global-gm-draw {
    from {
      stroke-dashoffset: var(--len, 100);
    }
    to {
      stroke-dashoffset: 0;
    }
  }
  @keyframes -global-gm-spin {
    to {
      transform: rotate(360deg);
    }
  }
  @keyframes -global-gm-spin-back {
    to {
      transform: rotate(-360deg);
    }
  }
  @keyframes -global-gm-ring {
    0%,
    100% {
      transform: rotate(0);
    }
    15% {
      transform: rotate(18deg);
    }
    30% {
      transform: rotate(-16deg);
    }
    45% {
      transform: rotate(12deg);
    }
    60% {
      transform: rotate(-8deg);
    }
    75% {
      transform: rotate(4deg);
    }
  }
  @keyframes -global-gm-beat {
    0%,
    100% {
      transform: scale(1);
    }
    18% {
      transform: scale(1.22);
    }
    34% {
      transform: scale(0.94);
    }
    52% {
      transform: scale(1.12);
    }
    70% {
      transform: scale(0.98);
    }
  }
  @keyframes -global-gm-shake {
    0%,
    100% {
      transform: translateX(0);
    }
    20% {
      transform: translateX(-12%) rotate(-4deg);
    }
    40% {
      transform: translateX(10%) rotate(3deg);
    }
    60% {
      transform: translateX(-7%);
    }
    80% {
      transform: translateX(4%);
    }
  }
  @keyframes -global-gm-hop {
    0%,
    100% {
      transform: translateY(0) scale(1, 1);
    }
    15% {
      transform: translateY(0) scale(1.1, 0.88);
    }
    45% {
      transform: translateY(-22%) scale(0.94, 1.06);
    }
    75% {
      transform: translateY(0) scale(1.06, 0.94);
    }
  }
  @keyframes -global-gm-pop {
    0% {
      transform: scale(0.55) rotate(-12deg);
      opacity: 0.3;
    }
    60% {
      transform: scale(1.16) rotate(4deg);
      opacity: 1;
    }
    100% {
      transform: scale(1) rotate(0);
    }
  }
  @keyframes -global-gm-flip {
    0% {
      transform: rotate(0);
    }
    100% {
      transform: rotate(180deg);
    }
  }
  @keyframes -global-gm-swing {
    0%,
    100% {
      transform: rotate(0);
    }
    20% {
      transform: rotate(-16deg);
    }
    45% {
      transform: rotate(12deg);
    }
    70% {
      transform: rotate(-6deg);
    }
    85% {
      transform: rotate(3deg);
    }
  }
  @keyframes -global-gm-flicker {
    0%,
    100% {
      opacity: 1;
      transform: scale(1);
    }
    10% {
      opacity: 0.25;
    }
    20% {
      opacity: 1;
    }
    30% {
      opacity: 0.4;
    }
    45% {
      opacity: 1;
      transform: scale(1.14);
    }
    70% {
      transform: scale(0.97);
    }
  }
  @keyframes -global-gm-drift {
    0%,
    100% {
      transform: translateX(0);
    }
    30% {
      transform: translateX(-10%);
    }
    70% {
      transform: translateX(10%);
    }
  }
  @keyframes -global-gm-pulse {
    0% {
      transform: scale(1);
    }
    30% {
      transform: scale(0.82);
      opacity: 0.6;
    }
    65% {
      transform: scale(1.12);
      opacity: 1;
    }
    100% {
      transform: scale(1);
    }
  }
  /* Out at one side and back in from the other. */
  @keyframes -global-gm-fly {
    0% {
      transform: translate(0, 0);
      opacity: 1;
    }
    40% {
      transform: translate(70%, -70%);
      opacity: 0;
    }
    41% {
      transform: translate(-70%, 70%);
      opacity: 0;
    }
    100% {
      transform: translate(0, 0);
      opacity: 1;
    }
  }
  @keyframes -global-gm-right {
    0%,
    100% {
      transform: translateX(0);
    }
    40% {
      transform: translateX(22%);
    }
    60% {
      transform: translateX(14%);
    }
  }
  @keyframes -global-gm-left {
    0%,
    100% {
      transform: translateX(0);
    }
    40% {
      transform: translateX(-22%);
    }
    60% {
      transform: translateX(-14%);
    }
  }
  @keyframes -global-gm-up {
    0% {
      transform: translateY(0);
      opacity: 1;
    }
    40% {
      transform: translateY(-55%);
      opacity: 0;
    }
    41% {
      transform: translateY(55%);
      opacity: 0;
    }
    100% {
      transform: translateY(0);
      opacity: 1;
    }
  }
  @keyframes -global-gm-down {
    0% {
      transform: translateY(0);
      opacity: 1;
    }
    40% {
      transform: translateY(55%);
      opacity: 0;
    }
    41% {
      transform: translateY(-55%);
      opacity: 0;
    }
    100% {
      transform: translateY(0);
      opacity: 1;
    }
  }

  /* No "reduce motion" check here: the icons move only when the switch in the
     editor is on, and that switch is the user's own choice. (Windows with its
     animation effects off reports "reduce" to every app, which would silently
     undo the switch.) */
</style>
