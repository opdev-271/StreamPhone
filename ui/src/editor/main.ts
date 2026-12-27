import { mount } from 'svelte';
import { setLanguage } from '../lib/i18n.svelte';
import Editor from './Editor.svelte';

// The editor's texts are looked up once while it is being drawn, so the
// language has to be known first: the one chosen in the settings, or the
// browser's own.
async function start() {
  let initial = null;
  let version = '';
  try {
    const res = await fetch('/api/config');
    initial = await res.json();
    version = res.headers.get('x-config-version') ?? '';
    setLanguage(initial.language);
  } catch {
    setLanguage(null);
  }
  // The editor starts from the settings just read instead of asking again.
  mount(Editor, { target: document.getElementById('app')!, props: { initial, version } });
}

start();
