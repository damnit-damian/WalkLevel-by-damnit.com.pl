import { mount } from 'svelte';
import './styles/tokens.css';
import './styles/base.css';
import App from './App.svelte';
import { logUiErrors } from './lib/api';
import { loadLanguagePack } from './lib/language-sync';
import { trackKeyboardNav } from './lib/keyboard-nav';

logUiErrors();
trackKeyboardNav();

const root = document.documentElement;
// Theme before the first paint (App sets it later from the person's settings).
root.dataset.theme = matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
// Opaque window background until the window has Mica on (tauri.conf.json windowEffects).
root.classList.add('no-mica');
// WebView2: no browser context menu (contract 7.1).
if ('__TAURI_INTERNALS__' in window) addEventListener('contextmenu', (e) => e.preventDefault());

// Browser preview: ?width=420 puts the app in a column as wide as the Tauri window.
const width = Number(new URLSearchParams(location.search).get('width'));
if (width >= 320) {
  root.style.setProperty('--preview-width', `${width}px`);
  root.classList.add('preview-width');
}

// Texts in the language from the core before the first paint (without them the built-in pack stays).
await loadLanguagePack();

export default mount(App, { target: document.getElementById('app')! });
