<script lang="ts">
  import type { SceneKind } from './theme';

  // A drawing behind the widgets that gives a theme its setting: tall katakana
  // behind a console, petals in a spring sky, a town at dusk. It takes its
  // colours from the theme, shows through see-through cards and in the gaps
  // between them, and never moves anything but `transform` (old phones).
  let { kind, motion = true }: { kind: SceneKind; motion?: boolean } = $props();

  // Petals: where across the screen, when, how long the fall takes, how big.
  const petals: [x: number, delay: number, time: number, size: number, at: number][] = [
    [4, 0, 17, 2.2, 22],
    [13, 6, 21, 1.6, 71],
    [24, 11, 16, 2.6, 44],
    [33, 3, 23, 1.8, 12],
    [45, 8, 19, 2.3, 83],
    [56, 14, 18, 1.5, 35],
    [64, 1, 22, 2.5, 60],
    [73, 9, 16, 1.9, 8],
    [82, 4, 20, 2.1, 49],
    [91, 12, 24, 1.7, 77],
  ];
  // Stars as [x %, y %, size].
  const stars: [number, number, number][] = [
    [6, 9, 0.5], [14, 22, 0.35], [22, 6, 0.4], [31, 16, 0.55], [39, 4, 0.3], [47, 12, 0.45], [58, 7, 0.35],
    [66, 19, 0.5], [74, 5, 0.4], [83, 14, 0.6], [91, 8, 0.35], [96, 24, 0.45], [10, 34, 0.3], [52, 28, 0.3], [78, 31, 0.35],
  ];
  const plus: [number, number][] = [[1.2, 2], [98.8, 2], [1.2, 98], [98.8, 98], [50, 2], [50, 98]];
</script>

{#if kind === 'kanji'}
  <div class="scene kanji" aria-hidden="true">
    <span class="tall right">ストリームフォン</span>
    <span class="tall left">端末接続</span>
    <span class="tag one">DEVICE_OVERVIEW:</span>
    <span class="tag two">STATUS: ONLINE</span>
    <i class="rule"></i>
  </div>
{:else if kind === 'hud'}
  <div class="scene hud" aria-hidden="true">
    {#each plus as [x, y], i (i)}
      <b class="plus" style="left:{x}%;top:{y}%">+</b>
    {/each}
    <span class="num">01</span>
    <i class="stripes"></i>
    <span class="tag one">SP // LINK.OK</span>
    <span class="tag two">パネル</span>
  </div>
{:else if kind === 'tube'}
  <div class="scene tube" aria-hidden="true"><i class="glow"></i></div>
{:else if kind === 'hazard'}
  <div class="scene hazard" aria-hidden="true">
    <i class="hex"></i>
    <i class="band top"></i>
    <i class="band bottom"></i>
  </div>
{:else if kind === 'retrowave'}
  <div class="scene retro" class:still={!motion} aria-hidden="true">
    <i class="sun"></i>
    <div class="floor"><i class="lines"></i></div>
  </div>
{:else if kind === 'sakura'}
  <div class="scene sakura" class:still={!motion} aria-hidden="true">
    <svg class="branch" viewBox="0 0 200 110">
      <path class="wood" d="M200 6 C168 10 146 20 124 36 C106 49 92 52 70 50 M150 20 C142 34 140 46 144 60 M124 36 C118 26 108 20 96 18" />
      {#each [[70, 50, 7], [96, 18, 6], [144, 60, 6.5], [124, 36, 5], [156, 16, 5.5], [108, 47, 4.5], [182, 9, 5]] as [x, y, r], i (i)}
        <g transform="translate({x} {y})">
          {#each [0, 72, 144, 216, 288] as turn (turn)}
            <ellipse class="bloom" cx="0" cy={-r * 0.62} rx={r * 0.46} ry={r * 0.66} transform="rotate({turn})" />
          {/each}
          <circle class="heart" r={r * 0.22} />
        </g>
      {/each}
    </svg>
    {#each petals as [x, delay, time, size, at], i (i)}
      <span class="lane" style="left:{x}%;--delay:-{delay}s;--time:{time}s;--at:{at}%"><i class="petal" style="width:{size}vmin;height:{size * 0.72}vmin"></i></span>
    {/each}
  </div>
{:else if kind === 'dither'}
  <div class="scene dither" aria-hidden="true">
    <i class="dots"></i>
    <i class="band top"></i>
    <i class="band bottom"></i>
  </div>
{:else if kind === 'speedlines'}
  <div class="scene speed" aria-hidden="true">
    <i class="lines"></i>
    <i class="tone"></i>
  </div>
{:else if kind === 'twilight'}
  <div class="scene twilight" class:still={!motion} aria-hidden="true">
    {#each stars as [x, y, size], i (i)}
      <i class="star" style="left:{x}%;top:{y}%;width:{size}vmin;height:{size}vmin"></i>
    {/each}
    <i class="moon"></i>
    <i class="cloud a"></i>
    <i class="cloud b"></i>
    <i class="meteor"></i>
    <svg class="city" viewBox="0 0 400 60" preserveAspectRatio="none">
      <path
        class="far"
        d="M0 60 V34 H14 V26 H30 V38 H44 V20 H58 V36 H76 V28 H92 V40 H110 V18 H122 V12 H128 V18 H140 V36 H160 V26 H178 V40 H196 V22 H214 V34 H232 V16 H246 V30 H262 V38 H282 V24 H298 V36 H316 V14 H330 V32 H348 V26 H366 V38 H384 V22 H400 V60 Z"
      />
      <path
        class="near"
        d="M0 60 V44 H22 V36 H40 V48 H62 V32 H80 V46 H104 V40 H126 V30 H132 V24 H138 V30 H150 V48 H174 V38 H196 V50 H220 V34 H240 V46 H262 V28 H280 V44 H304 V40 H326 V50 H348 V36 H370 V46 H400 V60 Z"
      />
      {#each [[26, 40], [66, 36], [70, 42], [84, 36], [130, 34], [142, 38], [180, 42], [224, 38], [230, 44], [266, 32], [272, 38], [308, 44], [352, 40], [374, 50], [44, 52], [110, 46], [200, 54], [286, 50]] as [x, y], i (i)}
        <rect class="lit" {x} {y} width="2.4" height="2.4" />
      {/each}
    </svg>
  </div>
{/if}

<style>
  .scene {
    position: absolute;
    top: 0;
    right: 0;
    bottom: 0;
    left: 0;
    overflow: hidden;
    pointer-events: none;
  }
  .scene i,
  .scene span,
  .scene b {
    position: absolute;
    display: block;
    font-style: normal;
  }

  /* ---- A console: tall katakana and read-outs in the accent colour ---- */
  .kanji {
    color: var(--accent);
    font-family: var(--font);
  }
  .tall {
    -webkit-writing-mode: vertical-rl;
    writing-mode: vertical-rl;
    font-weight: 900;
    line-height: 1;
    white-space: nowrap;
    opacity: 0.2;
  }
  .tall.right {
    right: 3vmin;
    top: -2vmin;
    font-size: 21vmin;
    letter-spacing: -0.06em;
  }
  .tall.left {
    left: 26%;
    bottom: -3vmin;
    font-size: 30vmin;
    opacity: 0.09;
  }
  .tag {
    font-size: 1.9vmin;
    font-weight: 700;
    letter-spacing: 0.14em;
    white-space: nowrap;
    opacity: 0.75;
  }
  .kanji .tag.one {
    left: 3vmin;
    bottom: 0.8vmin;
  }
  .kanji .tag.two {
    right: 3vmin;
    bottom: 0.8vmin;
  }
  .kanji .rule {
    left: 3vmin;
    right: 3vmin;
    top: 1.1vmin;
    height: 0.25vmin;
    background: var(--accent);
    opacity: 0.6;
  }

  /* ---- A one-colour screen: a second tone made of single dots, a darker
     one of a checkerboard along the top and bottom edges ---- */
  .dither {
    --px: 2px;
    --ink: var(--text);
  }
  .dither .dots {
    top: 0;
    right: 0;
    bottom: 0;
    left: 0;
    background-image: conic-gradient(var(--ink) 25%, transparent 0);
    background-size: calc(var(--px) * 2) calc(var(--px) * 2);
    opacity: 0.55;
  }
  .dither .band {
    left: 0;
    right: 0;
    height: 5vmin;
    background-image: repeating-conic-gradient(var(--ink) 0% 25%, transparent 0% 50%);
    background-size: calc(var(--px) * 2) calc(var(--px) * 2);
    opacity: 0.55;
  }
  .dither .band.top {
    top: 0;
    height: 1.4vmin;
  }
  .dither .band.bottom {
    bottom: 0;
  }

  /* ---- A type sheet: registration marks, a hollow numeral, stripes ---- */
  .hud {
    color: var(--text);
    font-family: var(--font);
  }
  .plus {
    width: 2vmin;
    height: 2vmin;
    margin: -1vmin 0 0 -1vmin;
    font-size: 2.4vmin;
    font-weight: 400;
    line-height: 2vmin;
    text-align: center;
    opacity: 0.8;
  }
  .num {
    right: 4vmin;
    bottom: -7vmin;
    font-size: 52vmin;
    font-weight: 800;
    line-height: 1;
    letter-spacing: -0.04em;
    color: transparent;
    -webkit-text-stroke: 0.35vmin var(--text);
    opacity: 0.16;
  }
  .stripes {
    left: 5%;
    top: 18%;
    width: 30%;
    height: 34%;
    background: repeating-linear-gradient(135deg, var(--text) 0, var(--text) 1.6vmin, transparent 1.6vmin, transparent 4.4vmin);
    opacity: 0.13;
  }
  .hud .tag.one {
    left: 5vmin;
    top: 0.5vmin;
  }
  .hud .tag.two {
    right: 5vmin;
    top: 0.5vmin;
  }

  /* ---- A tube screen: the phosphor is brightest in the middle ---- */
  .tube .glow {
    top: -10%;
    right: -10%;
    bottom: -10%;
    left: -10%;
    background: var(--accent);
    opacity: 0.16;
    -webkit-mask-image: radial-gradient(ellipse at 50% 50%, #000 0%, transparent 68%);
    mask-image: radial-gradient(ellipse at 50% 50%, #000 0%, transparent 68%);
  }

  /* ---- A cockpit: warning bands along the edges over armour plating ---- */
  .band {
    left: 0;
    right: 0;
    height: 1.5vmin;
    background: repeating-linear-gradient(135deg, var(--accent) 0, var(--accent) 2vmin, #000 2vmin, #000 4vmin);
    opacity: 0.85;
  }
  .band.top {
    top: 0;
  }
  .band.bottom {
    bottom: 0;
  }
  .hex {
    top: 0;
    right: 0;
    bottom: 0;
    left: 0;
    opacity: 0.2;
    background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='56' height='97' viewBox='0 0 56 97'%3E%3Cpath d='M28 0 L56 16 V48 L28 64 L0 48 V16 Z M28 64 V97 M0 48 L-28 64 M56 48 L84 64' fill='none' stroke='%23b06bff' stroke-width='1.5'/%3E%3C/svg%3E");
    background-size: 9vmin 15.6vmin;
  }

  /* ---- City pop: a striped sun going down over a grid ---- */
  .sun {
    left: 50%;
    top: 62%;
    width: 46vmin;
    height: 46vmin;
    margin: -34vmin 0 0 -23vmin;
    border-radius: 50%;
    background: linear-gradient(180deg, #ffe66d 0%, #ff8a5c 45%, #ff3d9a 100%);
    -webkit-mask-image: linear-gradient(180deg, #000 0%, #000 52%, transparent 52%, transparent 55%, #000 55%, #000 63%, transparent 63%, transparent 67%, #000 67%, #000 73%, transparent 73%, transparent 100%);
    mask-image: linear-gradient(180deg, #000 0%, #000 52%, transparent 52%, transparent 55%, #000 55%, #000 63%, transparent 63%, transparent 67%, #000 67%, #000 73%, transparent 73%, transparent 100%);
    opacity: 0.9;
  }
  .floor {
    position: absolute;
    left: -30%;
    right: -30%;
    top: 62%;
    bottom: 0;
    overflow: hidden;
    border-top: 0.3vmin solid var(--accent);
    transform: perspective(42vmin) rotateX(58deg);
    transform-origin: 50% 0;
  }
  .floor .lines {
    left: 0;
    right: 0;
    top: -7vmin;
    bottom: -40vmin;
    background-image: linear-gradient(var(--accent) 0.3vmin, transparent 0.3vmin), linear-gradient(90deg, var(--accent) 0.3vmin, transparent 0.3vmin);
    background-size: 7vmin 7vmin;
    opacity: 0.7;
    animation: roll 2.4s linear infinite;
  }
  @keyframes roll {
    to {
      transform: translate3d(0, 7vmin, 0);
    }
  }

  /* ---- Cherry blossom: a branch in the corner and petals coming down ---- */
  .branch {
    position: absolute;
    right: -1vmin;
    top: -1vmin;
    width: 62vmin;
    height: 34vmin;
  }
  .wood {
    fill: none;
    stroke: #6b4350;
    stroke-width: 2.4;
    stroke-linecap: round;
  }
  .bloom {
    fill: #ff9ec2;
    opacity: 0.9;
  }
  .heart {
    fill: #ffe38a;
  }
  /* A lane is as tall as the screen; sliding it down by its own height takes
     the petal at its lower end from above the screen to below it. */
  .scene .lane {
    top: 0;
    height: 100%;
    width: 3vmin;
    animation: fall var(--time) linear infinite;
    animation-delay: var(--delay);
    will-change: transform;
  }
  .scene .petal {
    bottom: 0;
    left: 0;
    border-radius: 80% 10% 80% 10%;
    background: #ff9ec2;
    opacity: 0.85;
    animation: sway 3.4s ease-in-out infinite alternate;
    animation-delay: var(--delay);
  }
  @keyframes fall {
    from {
      transform: translate3d(0, -104%, 0);
    }
    to {
      transform: translate3d(9vmin, 6%, 0);
    }
  }
  @keyframes sway {
    from {
      transform: translate3d(-1.6vmin, 0, 0) rotate(-35deg);
    }
    to {
      transform: translate3d(1.6vmin, 0, 0) rotate(40deg);
    }
  }
  .still .lane {
    animation: none;
    transform: translate3d(0, calc(var(--at) - 100%), 0);
  }
  .still .petal,
  .still .lines,
  .still .meteor {
    animation: none;
  }

  /* ---- A comic page: lines racing to the middle and screen tone ---- */
  .speed .lines {
    top: -20%;
    right: -20%;
    bottom: -20%;
    left: -20%;
    background: repeating-conic-gradient(from 2deg at 50% 50%, transparent 0deg, transparent 3.2deg, var(--text) 3.2deg, var(--text) 4deg);
    opacity: 0.2;
    -webkit-mask-image: radial-gradient(ellipse at 50% 50%, transparent 30%, #000 72%);
    mask-image: radial-gradient(ellipse at 50% 50%, transparent 30%, #000 72%);
  }
  .speed .tone {
    top: 0;
    right: 0;
    bottom: 0;
    left: 0;
    background-image: radial-gradient(var(--text) 30%, transparent 33%);
    background-size: 1.6vmin 1.6vmin;
    opacity: 0.16;
    -webkit-mask-image: linear-gradient(200deg, #000 0%, transparent 42%);
    mask-image: linear-gradient(200deg, #000 0%, transparent 42%);
  }

  /* ---- Dusk: stars, a moon, two clouds and the lights of a town ---- */
  .star {
    border-radius: 50%;
    background: #fff;
    opacity: 0.85;
  }
  .moon {
    right: 13%;
    top: 9%;
    width: 9vmin;
    height: 9vmin;
    border-radius: 50%;
    background: #fff3d6;
    box-shadow: 0 0 5vmin rgba(255, 243, 214, 0.55);
    opacity: 0.92;
  }
  .cloud {
    height: 5vmin;
    border-radius: 5vmin;
    background: linear-gradient(180deg, rgba(255, 190, 215, 0.55), rgba(255, 150, 190, 0.12));
  }
  .cloud.a {
    left: 8%;
    top: 40%;
    width: 34vmin;
  }
  .cloud.b {
    right: 20%;
    top: 52%;
    width: 46vmin;
    height: 4vmin;
    opacity: 0.8;
  }
  .meteor {
    left: 30%;
    top: 6%;
    width: 14vmin;
    height: 0.3vmin;
    border-radius: 1vmin;
    background: linear-gradient(90deg, transparent, #fff);
    opacity: 0;
    animation: meteor 11s ease-in infinite;
  }
  @keyframes meteor {
    0%,
    86% {
      opacity: 0;
      transform: rotate(24deg) translate3d(-20vmin, 0, 0);
    }
    90% {
      opacity: 0.9;
    }
    100% {
      opacity: 0;
      transform: rotate(24deg) translate3d(44vmin, 0, 0);
    }
  }
  .city {
    position: absolute;
    left: 0;
    bottom: 0;
    width: 100%;
    height: 26%;
  }
  .far {
    fill: #3a1d6b;
    opacity: 0.75;
  }
  .near {
    fill: #170b3a;
  }
  .lit {
    fill: #ffd98a;
  }

  @media (prefers-reduced-motion: reduce) {
    .scene .lane {
      animation: none;
      transform: translate3d(0, calc(var(--at) - 100%), 0);
    }
    .scene .petal,
    .floor .lines,
    .meteor {
      animation: none;
    }
  }
</style>
