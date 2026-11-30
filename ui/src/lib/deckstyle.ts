// How deck keys can look beyond their colour: an ornament drawn into the key
// (clouds, waves, sparkles…), a frame, a shape, and ready-made packs that set
// all of it plus a palette at once. A pack is only a starting point: a key's
// own colour, look, skin or frame always wins.

import type { KeyLook } from './types';

export type Skin = 'none' | 'clouds' | 'waves' | 'hills' | 'sparkles' | 'bubbles' | 'stars' | 'grid' | 'scanlines' | 'stripes' | 'dots' | 'hearts';
export type Frame = 'none' | 'bevel' | 'outline' | 'glow' | 'inset' | 'double';
export type Shape = 'rounded' | 'squircle' | 'circle' | 'square';
export type Gap = 'tight' | 'normal' | 'loose';

export const skins: Skin[] = ['none', 'clouds', 'waves', 'hills', 'sparkles', 'bubbles', 'stars', 'hearts', 'grid', 'scanlines', 'stripes', 'dots'];
export const frames: Frame[] = ['none', 'bevel', 'outline', 'glow', 'inset', 'double'];
export const shapes: Shape[] = ['rounded', 'squircle', 'circle', 'square'];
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
}

/**
 * Ready-made packs. Pastel ones alternate a light and a dark tone like a
 * checkerboard; the dark ones lean on glow and outlines.
 */
export const packs: Record<string, KeyPack> = {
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
