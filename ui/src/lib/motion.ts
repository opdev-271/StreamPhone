// Animated icons: every icon gets a short motion that suits what it stands
// for. A refresh arrow turns, a bell rings, a heart beats, a download arrow
// drops; anything else draws its own lines again, as if sketched. The
// motions only move or redraw the icon (no layout), so old phones keep up.

export type Motion =
  | 'draw'
  | 'spin'
  | 'spin-back'
  | 'ring'
  | 'beat'
  | 'shake'
  | 'hop'
  | 'pop'
  | 'flip'
  | 'swing'
  | 'flicker'
  | 'drift'
  | 'pulse'
  | 'fly'
  | 'right'
  | 'left'
  | 'up'
  | 'down';

/** When icons move: never, when their button is pressed, or one after another by themselves. */
export type IconMotionMode = 'off' | 'press' | 'loop';

export interface IconMotion {
  animate?: boolean;
  mode?: 'press' | 'loop';
}

/** The setting as one value; animation is on (when pressed) unless turned off. */
export function iconMode(setting: IconMotion | undefined): IconMotionMode {
  if (setting?.animate === false) return 'off';
  return setting?.mode === 'loop' ? 'loop' : 'press';
}

const groups: [Motion, string[]][] = [
  ['spin', ['refresh-cw', 'refresh', 'repeat', 'repeat-1', 'settings', 'settings-2', 'cog', 'fan', 'disc', 'disc-3', 'disc-album', 'aperture', 'loader', 'sun', 'snowflake', 'shuffle', 'workflow']],
  ['spin-back', ['rotate-ccw', 'undo', 'undo-2', 'history']],
  ['ring', ['bell', 'bell-ring', 'alarm-clock', 'phone', 'phone-call', 'megaphone']],
  ['beat', ['heart', 'headphones', 'headset', 'brain', 'brain-circuit', 'paw-print', 'smile', 'face-slightly-smiling', 'face-grinning']],
  ['shake', ['x', 'circle-x', 'octagon-x', 'ban', 'lock', 'trash', 'trash-2', 'eraser', 'volume-x', 'volume-off', 'mute', 'mic-off', 'bell-off', 'video-off', 'camera-off', 'heart-crack', 'bug', 'bug-play', 'skull', 'ghost', 'face-angry', 'face-slightly-frowning', 'thumbs-down', 'gamepad', 'gamepad-2', 'joystick', 'game']],
  ['hop', ['mic', 'mic-vocal', 'music', 'eighth-note', 'eighth-notes', 'sixteenth-notes', 'list-music', 'bot', 'bot-message-square', 'cat', 'dog', 'rabbit', 'bird', 'fish', 'cake', 'beer', 'coffee', 'pizza', 'wine', 'thumbs-up', 'hand', 'party-popper']],
  ['pop', ['plus', 'star', 'sparkle', 'sparkles', 'gift', 'trophy', 'crown', 'gem', 'medal', 'award', 'flower', 'flower-2', 'circle-dot', 'bookmark', 'tag', 'hash', 'app', 'layout-grid', 'boxes', 'package', 'box']],
  ['flip', ['hourglass', 'arrow-up-down', 'layers', 'layers-2', 'copy', 'files', 'clipboard', 'clipboard-paste']],
  ['swing', ['flag', 'key', 'lock-open', 'hammer', 'wrench', 'scissors', 'paintbrush', 'brush', 'pen-tool', 'pencil', 'pipette', 'magnet', 'moon', 'sun-moon', 'umbrella', 'leaf', 'trees', 'tree-pine', 'paperclip', 'link', 'link-2', 'crop', 'palette']],
  ['flicker', ['lightbulb', 'lamp', 'zap', 'flame', 'battery-charging', 'plug', 'power', 'power-off']],
  ['drift', ['cloud', 'cloud-sun', 'cloud-rain', 'cloud-snow', 'wind', 'waves-horizontal', 'rainbow', 'sunrise', 'sunset', 'mountain', 'droplet']],
  ['pulse', ['radio', 'cast', 'wifi', 'signal', 'antenna', 'satellite-dish', 'rss', 'bluetooth', 'airplay', 'camera', 'webcam', 'focus', 'scan', 'scan-face', 'video', 'live', 'search', 'zoom-in', 'zoom-out', 'activity', 'globe', 'compass', 'map-pin', 'navigation', 'target', 'thermometer']],
  ['fly', ['send', 'rocket', 'plane', 'arrow-up-right', 'mail', 'external-link']],
  ['right', ['arrow-right', 'chevron-right', 'skip-forward', 'fast-forward', 'next', 'redo', 'redo-2', 'move', 'log-out', 'corner-down-left']],
  ['left', ['arrow-left', 'chevron-left', 'skip-back', 'rewind', 'prev']],
  ['up', ['arrow-up', 'chevron-up', 'upload', 'cloud-upload', 'move-up', 'maximize', 'maximize-2', 'expand', 'zoom-in']],
  ['down', ['arrow-down', 'chevron-down', 'download', 'cloud-download', 'move-down', 'minimize', 'minimize-2', 'shrink', 'save', 'save-all', 'inbox']],
];

const byName = new Map<string, Motion>();
for (const [motion, names] of groups) for (const name of names) if (!byName.has(name)) byName.set(name, motion);

/** The motion of an icon. Brand logos are filled shapes: they pop instead of redrawing. */
export function motionOf(name: string | undefined, brand = false): Motion {
  if (!name) return 'draw';
  return byName.get(name) ?? (brand ? 'pop' : 'draw');
}

/** Icons for previews of the setting: one of each kind of motion. */
export const motionSamples = ['refresh-cw', 'bell', 'heart', 'download', 'send', 'play', 'lock', 'sparkles', 'wifi', 'circle-check'];
