// Theme, profile accent and text size (docs/design.md 2.3-2.4, 6.3). A change only swaps CSS
// variables on <html>, the views are not rebuilt.
import type { ColorName, PaletteColor } from './contract';

const RUN_RASPBERRY = { d: '#f0426e', l: '#e21246' };

/**
 * Sets "light" or "dark" on <html data-theme> at once. 26.11: a cross-fade of snapshots (View
 * Transitions) went through a grey frame and froze the picture (the selection jumped late).
 * Color transitions are off for one frame so elements do not reach the new colors one by one.
 */
export function applyTheme(theme: 'light' | 'dark') {
  const root = document.documentElement;
  if (root.dataset.theme === theme) return;
  root.classList.add('no-transitions');
  root.dataset.theme = theme;
  requestAnimationFrame(() => requestAnimationFrame(() => root.classList.remove('no-transitions')));
}

/** Theme to show for the user's choice ("system" follows Windows). */
export function resolveTheme(choice: 'system' | 'light' | 'dark', systemDark: boolean): 'light' | 'dark' {
  return choice === 'system' ? (systemDark ? 'dark' : 'light') : choice;
}

/** Accent = color of the active profile. Profiles with hues 10-70° get the run color Malina. */
export function applyAccent(name: ColorName, palette: PaletteColor[]) {
  const c = palette.find((x) => x.name === name) ?? palette.find((x) => x.name === 'Mięta');
  const s = document.documentElement.style;
  if (!c || c.name === 'Mięta') {
    for (const v of ['--accent-d', '--accent-l', '--run-d', '--run-l']) s.removeProperty(v);
    return;
  }
  s.setProperty('--accent-d', c.dark);
  s.setProperty('--accent-l', c.light);
  if (c.hue >= 10 && c.hue <= 70) {
    s.setProperty('--run-d', RUN_RASPBERRY.d);
    s.setProperty('--run-l', RUN_RASPBERRY.l);
  } else {
    s.removeProperty('--run-d');
    s.removeProperty('--run-l');
  }
}

/** "Large text": all text x1.15 (spacing unchanged). */
export function applyLargeText(large: boolean) {
  document.documentElement.style.setProperty('--text-scale', large ? '1.15' : '1');
}

/** Swatch color (avatar, chart, palette): the "d" shade from the palette. */
export function swatch(name: ColorName, palette: PaletteColor[]): string {
  return (palette.find((x) => x.name === name) ?? palette.find((x) => x.name === 'Mięta'))?.dark ?? '#8fc2b0';
}
