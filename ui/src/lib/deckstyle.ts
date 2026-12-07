// How deck keys can look beyond their colour: an ornament drawn into the key
// (clouds, waves, sparkles…), a frame, a shape, and ready-made packs that set
// all of it plus a palette at once. A pack is only a starting point: a key's
// own colour, look, skin or frame always wins.

import type { KeyLook } from './types';

export type Skin =
  | 'none'
  | 'clouds'
  | 'waves'
  | 'hills'
  | 'sparkles'
  | 'bubbles'
  | 'stars'
  | 'grid'
  | 'scanlines'
  | 'stripes'
  | 'dots'
  | 'hearts'
  | 'petals'
  | 'halftone'
  | 'speedlines'
  | 'hazard'
  | 'circuit'
  | 'dither';
export type Frame = 'none' | 'bevel' | 'outline' | 'glow' | 'inset' | 'double' | 'ink' | 'brackets' | 'bezel';
export type Shape = 'rounded' | 'squircle' | 'circle' | 'square' | 'cut' | 'pill';
export type Gap = 'tight' | 'normal' | 'loose';

export const skins: Skin[] = ['none', 'clouds', 'waves', 'hills', 'sparkles', 'bubbles', 'stars', 'hearts', 'petals', 'grid', 'scanlines', 'stripes', 'dots', 'halftone', 'dither', 'speedlines', 'hazard', 'circuit'];
export const frames: Frame[] = ['none', 'bevel', 'outline', 'glow', 'inset', 'double', 'ink', 'brackets', 'bezel'];
export const shapes: Shape[] = ['rounded', 'squircle', 'circle', 'pill', 'square', 'cut'];
export const gaps: Gap[] = ['tight', 'normal', 'loose'];
export const gapScale: Record<Gap, number> = { tight: 0.35, normal: 1, loose: 1.8 };

/** Stroke width of line icons. */
export const strokes: [number, string][] = [
  [1.4, 'thin'],
  [2.1, 'regular'],
  [2.8, 'bold'],
];

/** A key colour, alone or with the colour of its icon and label. */
export type Swatch = string | [background: string, ink: string];

export interface KeyPack {
  look: KeyLook;
  colors: Swatch[];
  skin?: Skin;
  frame?: Frame;
  shape?: Shape;
  stroke?: number;
  /** Colour of the ornament; white at a third by default. */
  ornament?: string;
  /** Background of every key, for looks that keep the key itself neutral. */
  key?: string;
  /** Colour of the outline where it is not the key's own (the `bezel` frame). */
  edge?: string;
}

/**
 * Ready-made packs. Pastel ones alternate a light and a dark tone like a
 * checkerboard; the dark ones lean on glow and outlines.
 */
export const packs: Record<string, KeyPack> = {
  // A red console, a white type sheet, a green tube screen, a cockpit.
  cyberpunk: { look: 'glyph', colors: ['#ff1f3d'], skin: 'scanlines', frame: 'outline', shape: 'cut', stroke: 1.8, key: '#0c0204', ornament: 'rgba(255,31,61,0.14)' },
  hud: { look: 'glyph', colors: ['#ffffff'], skin: 'hazard', frame: 'brackets', shape: 'square', stroke: 1.6, key: '#050505', ornament: 'rgba(255,255,255,0.85)' },
  crt: { look: 'filled', colors: [['#7dff4f', '#031003'], ['#0b260a', '#7dff4f']], skin: 'scanlines', frame: 'none', shape: 'square', stroke: 2.2, ornament: 'rgba(0,0,0,0.2)' },
  mecha: { look: 'tinted', colors: ['#9bff3c', '#ff8a1f', '#b06bff'], skin: 'hazard', frame: 'outline', shape: 'cut', stroke: 2, ornament: 'rgba(255,255,255,0.16)' },
  // Retro displays: every other key is the same two colours the other way
  // round, like a pressed segment on a liquid crystal.
  lcd: { look: 'filled', colors: [['#b6bca7', '#23261f'], ['#23261f', '#b6bca7']], skin: 'none', frame: 'bezel', shape: 'rounded', stroke: 2.4, edge: '#23261f' },
  lcdnight: { look: 'filled', colors: [['#1d201a', '#b6bca7'], ['#b6bca7', '#1d201a']], skin: 'none', frame: 'bezel', shape: 'rounded', stroke: 2.4, edge: '#b6bca7' },
  pocket: { look: 'filled', colors: [['#9bbc0f', '#0f380f'], ['#306230', '#9bbc0f']], skin: 'dither', frame: 'bezel', shape: 'square', stroke: 2.6, edge: '#0f380f', ornament: 'var(--ink)' },
  backlit: { look: 'filled', colors: [['#8eeede', '#0a2d31'], ['#0a2d31', '#8eeede']], skin: 'none', frame: 'bezel', shape: 'rounded', stroke: 2.4, edge: '#0a2d31' },
  amber: { look: 'filled', colors: [['#f8b63c', '#2e1700'], ['#2e1700', '#f8b63c']], skin: 'none', frame: 'bezel', shape: 'rounded', stroke: 2.4, edge: '#2e1700' },
  plasma: { look: 'glyph', colors: ['#ff6a1f'], skin: 'grid', frame: 'bezel', shape: 'square', stroke: 2, key: '#150500', edge: '#ff6a1f', ornament: 'rgba(255,106,31,0.14)' },
  onebit: { look: 'filled', colors: [['#ffffff', '#000000'], ['#000000', '#ffffff']], skin: 'dither', frame: 'ink', shape: 'square', stroke: 2.4, ornament: 'var(--ink)' },
  // Anime: cherry blossom, a comic page, the evening sky, city pop.
  sakura: { look: 'filled', colors: [['#ffd3e2', '#b23a6b'], ['#ffffff', '#e0578f']], skin: 'petals', frame: 'bevel', shape: 'squircle', stroke: 1.8, ornament: 'rgba(255,110,165,0.5)' },
  manga: { look: 'filled', colors: [['#ffffff', '#111111'], ['#ffe14d', '#111111'], ['#ffffff', '#111111'], ['#e60012', '#ffffff']], skin: 'halftone', frame: 'ink', shape: 'rounded', stroke: 2.6, ornament: 'rgba(0,0,0,0.3)' },
  twilight: { look: 'filled', colors: ['#5b3cc4', '#c9508f', '#ff8a5c', '#2b2a7a'], skin: 'stars', frame: 'bevel', shape: 'squircle', stroke: 1.8, ornament: 'rgba(255,255,255,0.75)' },
  citypop: { look: 'filled', colors: ['#ff5fa2', '#35d0e6', '#ffd166', '#8a5cf6'], skin: 'speedlines', frame: 'ink', shape: 'pill', stroke: 2.4, ornament: 'rgba(255,255,255,0.3)' },
  cotton: { look: 'filled', colors: [['#f7c6dc', '#a83c76'], '#c14f8c'], skin: 'clouds', frame: 'bevel', shape: 'squircle', stroke: 1.8, ornament: 'rgba(255,255,255,0.6)' },
  lavender: { look: 'filled', colors: [['#d4c8f7', '#5845a8'], '#6a56c4'], skin: 'clouds', frame: 'bevel', shape: 'squircle', stroke: 1.8, ornament: 'rgba(255,255,255,0.6)' },
  sage: { look: 'filled', colors: [['#c9dcb3', '#45603a'], '#5a7a48'], skin: 'hills', frame: 'bevel', shape: 'squircle', stroke: 1.8, ornament: 'rgba(255,255,255,0.5)' },
  ocean: { look: 'filled', colors: [['#bfe3f7', '#1c5e8a'], '#2378b0'], skin: 'waves', frame: 'bevel', shape: 'squircle', stroke: 1.8, ornament: 'rgba(255,255,255,0.55)' },
  peach: { look: 'filled', colors: [['#ffd9c4', '#b5502e'], '#e57b57'], skin: 'bubbles', frame: 'bevel', shape: 'squircle', stroke: 1.8, ornament: 'rgba(255,255,255,0.55)' },
  mint: { look: 'filled', colors: [['#c8f2e2', '#23795d'], '#2f9c7a'], skin: 'dots', frame: 'bevel', shape: 'squircle', stroke: 1.8, ornament: 'rgba(255,255,255,0.45)' },
  sunset: { look: 'filled', colors: ['#ff9e6d', '#e5577a', '#8e4aa8', '#ffc56d'], skin: 'sparkles', frame: 'bevel', shape: 'squircle', stroke: 2, ornament: 'rgba(255,255,255,0.75)' },
  nightsky: { look: 'filled', colors: ['#28306e', '#171c47', '#3b2f7a'], skin: 'stars', frame: 'outline', shape: 'squircle', stroke: 1.8, ornament: 'rgba(255,255,255,0.7)' },
  candy: { look: 'filled', colors: ['#ff7eb6', '#55c8ff', '#ffc94d', '#a98bff', '#5ee6a0'], skin: 'hearts', frame: 'bevel', shape: 'circle', stroke: 2.2, ornament: 'rgba(255,255,255,0.4)' },
  arcade: { look: 'filled', colors: ['#ff3b3b', '#ffcf2e', '#2f9bff', '#2fe07a'], skin: 'none', frame: 'double', shape: 'circle', stroke: 2.6 },
  neon: { look: 'glyph', colors: ['#ff2bd6', '#2bf3ff', '#b6ff2b', '#ffb02b'], skin: 'none', frame: 'glow', shape: 'rounded', stroke: 2, key: '#0b0b14' },
  cyber: { look: 'tinted', colors: ['#00e5ff', '#00ff9c'], skin: 'grid', frame: 'outline', shape: 'square', stroke: 1.8, ornament: 'rgba(0,229,255,0.18)' },
  terminal: { look: 'glyph', colors: ['#4dff6a'], skin: 'scanlines', frame: 'outline', shape: 'square', stroke: 1.8, key: '#030a04', ornament: 'rgba(77,255,106,0.08)' },
  retro: { look: 'filled', colors: ['#e9573f', '#f5a623', '#3a8fb7', '#2d4059'], skin: 'stripes', frame: 'inset', shape: 'rounded', stroke: 2.4, ornament: 'rgba(255,255,255,0.12)' },
  mono: { look: 'filled', colors: ['#2c2c2e', ['#e5e5ea', '#1c1c1e']], skin: 'none', frame: 'none', shape: 'rounded', stroke: 1.6 },
  paper: { look: 'glyph', colors: ['#3a3530'], skin: 'none', frame: 'outline', shape: 'rounded', stroke: 1.6, key: '#f4efe4' },
  coffee: { look: 'filled', colors: [['#e3c9a8', '#6b4528'], '#7a5233'], skin: 'dots', frame: 'bevel', shape: 'squircle', stroke: 1.8, ornament: 'rgba(255,255,255,0.35)' },
  luxe: { look: 'glyph', colors: ['#e9c46a'], skin: 'sparkles', frame: 'double', shape: 'rounded', stroke: 1.6, key: '#17130b', ornament: 'rgba(233,196,106,0.5)' },
};

export const packNames = Object.keys(packs);

/** The swatch of the key at `index` in a grid of `cols`: two tones make a checkerboard. */
export function swatchAt(pack: KeyPack, index: number, cols: number): Swatch {
  const n = pack.colors.length;
  const at = n === 2 ? (index + Math.floor(index / Math.max(1, cols))) % 2 : index % n;
  return pack.colors[at];
}

export function splitSwatch(swatch: Swatch): { background: string; ink?: string } {
  return Array.isArray(swatch) ? { background: swatch[0], ink: swatch[1] } : { background: swatch };
}
