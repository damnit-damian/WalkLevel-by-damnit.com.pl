// The "bubble" window: a floating button that turns control on and off over the game
// (docs/contract.md 7.3, docs/design.md 9.7). The core creates the 56 × 56 window: transparent,
// frameless, never focused (a click does not take focus from the game). Click - bubble_click,
// right click - bubble_open, dragging - the system moves the window (startDragging) between
// bubble_drag_start and bubble_drag_end.
// Browser preview (mock core): /bubble.html?demo=1 (&scenario=keyboard - control on).
import { mount } from 'svelte';
import '../styles/tokens.css';
import '../styles/base.css';
import BubbleWindow from './bubble-window.svelte';
import { logUiErrors, inTauri } from '../lib/api';
import { loadLanguagePack, watchLanguage } from '../lib/language-sync';
import { t } from '../lib/texts';
import { trackKeyboardNav } from '../lib/keyboard-nav';

logUiErrors();
trackKeyboardNav();

const root = document.documentElement;
// Theme before the first paint; later from the "bubble" slice (the person's theme).
root.dataset.theme = matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
root.classList.add('transparent-window');
document.title = t('bubble.window-title');
if (inTauri) addEventListener('contextmenu', (e) => e.preventDefault());
// Preview: the button in the middle of the page on a neutral background (as over a game).
else if (new URLSearchParams(location.search).has('demo')) root.classList.add('window-preview');

/** The system moves the window (outside Tauri the preview moves the button on the page itself). */
async function dragWindow(): Promise<void> {
  if (!inTauri) return;
  const { getCurrentWindow } = await import('@tauri-apps/api/window');
  await getCurrentWindow().startDragging();
}

await loadLanguagePack();
await watchLanguage();

export default mount(BubbleWindow, { target: document.getElementById('app')!, props: { dragWindow } });
