// The "popup" window: achievement and level-up notifications over the game (docs/contract.md 7.2,
// docs/design.md 8.13). The core creates the window: transparent, frameless, never focused, clicks
// pass through. The queue and timing live in the core; here only the look and the enter/leave animations.
// Browser preview (mock core): /popup.html?demo=1 (&scenario=long - the longest names).
import { mount } from 'svelte';
import '../styles/tokens.css';
import '../styles/base.css';
import PopupWindow from './popup-window.svelte';
import { logUiErrors, inTauri } from '../lib/api';
import { loadLanguagePack, watchLanguage } from '../lib/language-sync';

logUiErrors();

const root = document.documentElement;
// The notification is always dark (readable over any game), whatever the app theme.
root.dataset.theme = 'dark';
root.classList.add('transparent-window');
if (inTauri) addEventListener('contextmenu', (e) => e.preventDefault());
// Preview: the stack in the bottom right corner of the page on a neutral background (as over a game).
else if (new URLSearchParams(location.search).has('demo')) root.classList.add('window-preview');

await loadLanguagePack();
await watchLanguage();

export default mount(PopupWindow, { target: document.getElementById('app')! });
