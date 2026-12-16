// Layout of the friends panel in the window (docs/design.md 8.16) and the transition when the
// panel is collapsed, expanded, turned on or off. The window changes width (window.rs) and
// WebView2 catches up with the new size a few frames later: without a transition the main column
// shook and the desktop showed through where the panel was. So during the transition the main
// column width is frozen in pixels and the panel takes the rest of the window:
// - collapsing / turning off: first the strip (or an empty background) inside, a frame later the
//   window narrows;
// - expanding / turning on: first the window widens (the new space in the panel color), after the
//   resize event (or after a timeout when the window does not change, e.g. maximized) the full panel.
// In the app (0.6.3) the panel place is always 288 px with the full panel in it; collapsed is a
// strip laid over its edge on the column side, and the WebView is pushed 224 px out of the window
// on the panel side (window.rs `hidden`). Collapsing and expanding change only the window: the
// WebView keeps its size and place, so the page width and the main column stay put (on a resize
// WebView2 showed a frame of bare background or an empty panel). Order: collapsing - the strip
// first, the window a frame later; expanding - the window first, the strip goes away after the
// `wl:panel-window` event. The frame in between shows the full panel with the strip on its edge,
// never an empty space.
// Browser preview (without Tauri): the layout with the frozen-column transition described above.
import * as api from './api';
import { core, ui, attempt } from './state.svelte';
import type { SettingKey, Settings } from './contract';

export type PanelMode = 'full' | 'narrow' | 'off';
export const PANEL_FULL = 288;
export const PANEL_NARROW = 64;
const COLUMN_MIN = 420;
/** The window did not change size (maximized, snapped): the transition ends after this time. */
const TRANSITION_MAX_MS = 500;

export const panelWidth = (mode: PanelMode) => (mode === 'full' ? PANEL_FULL : mode === 'narrow' ? PANEL_NARROW : 0);

/** Panel in the app (not in the preview): the full panel underneath, the strip laid over it. */
const inApp = (s: Settings) => api.inTauri && s.friendsPanel && core.account.enabled;

class PanelLayout {
  windowWidth = $state(typeof window === 'undefined' ? 1200 : window.innerWidth);
  /** During a transition: width of the main column (px) and what the panel shows. */
  column = $state<number | null>(null);
  shown = $state<PanelMode>('off');
  /** Window width we wait for (end of the transition). */
  target = 0;

  /** The WebView is pushed out of the window (event from the core; null before the first one). */
  windowShifted = $state<boolean | null>(null);
  /** Collapsing: the strip is laid over before the window narrows. */
  collapsing = $state(false);
  /** Panel in the app: a fixed 288 px place with the full panel underneath. */
  fixed = $derived(ui.ready && ui.route !== 'wizard' && inApp(core.settings));
  /** Strip laid over the edge of the full panel on the column side (collapsed or collapsing). */
  overlay = $derived(
    this.fixed && (this.collapsing || (this.windowShifted ?? core.settings.friendsPanelCollapsed)),
  );
  /** Part of the page pushed out of the window on the panel side (px): 224 when collapsed. */
  hidden = $derived(this.fixed && (this.windowShifted ?? core.settings.friendsPanelCollapsed) ? PANEL_FULL - PANEL_NARROW : 0);
  /** Mode from the settings and the window width: too narrow - the strip, and at 420 px no panel. */
  mode = $derived.by((): PanelMode => {
    if (!ui.ready || !core.settings.friendsPanel || !core.account.enabled || ui.route === 'wizard') return 'off';
    const wants = core.settings.friendsPanelCollapsed ? 'narrow' : 'full';
    const visible = this.windowWidth - this.hidden;
    if (wants === 'full' && visible >= COLUMN_MIN + PANEL_FULL) return 'full';
    return visible >= COLUMN_MIN + PANEL_NARROW ? 'narrow' : 'off';
  });
  /** What to draw now: `shown` during a transition, `mode` otherwise. */
  visible = $derived(this.column === null ? this.mode : this.shown);
  side = $derived<'left' | 'right'>(ui.ready && core.settings.friendsPanelSide === 'left' ? 'left' : 'right');
  /** Width of the panel place in the page (in the app always 288, the hidden part included). */
  slot = $derived(this.fixed ? PANEL_FULL : panelWidth(this.visible));
}
export const panel = new PanelLayout();

let timer: ReturnType<typeof setTimeout> | undefined;

function finish() {
  clearTimeout(timer);
  panel.column = null;
}

/** Listens to the core event sent after the window changed for the panel (App, once). */
export function listenPanelWindow(): Promise<() => void> {
  return api.subscribe('wl:panel-window', (shifted) => {
    panel.windowShifted = shifted;
    panel.collapsing = false;
  });
}

/** Window resize event (App): once the target is reached, the full layout in the next frame. */
export function windowResized(width: number) {
  panel.windowWidth = width;
  if (panel.column !== null && Math.abs(width - panel.target) <= 1) requestAnimationFrame(finish);
}

const nextFrame = () => new Promise<void>((ok) => requestAnimationFrame(() => requestAnimationFrame(() => ok())));

/**
 * Changes a panel setting (collapse/expand, on/off) with a transition that does not shake: the
 * main column stays, only the panel place changes. The panel side and other keys are a plain `settings_set`.
 */
export async function setPanel<S extends SettingKey>(key: S, value: Settings[S]): Promise<void> {
  if (panel.fixed && key === 'friendsPanelCollapsed') {
    // collapsing: the strip over the full panel first, the window a frame later (expanding: the
    // window, then the strip goes away after `wl:panel-window`); the page keeps its width
    if (value) {
      panel.collapsing = true;
      await nextFrame();
    }
    const ok = await attempt(api.settingsSet(key, value).then(() => true));
    if (!ok) panel.collapsing = false;
    return;
  }
  const before = panel.mode;
  const s = { ...core.settings, [key]: value } as Settings;
  const after: PanelMode = !s.friendsPanel || !core.account.enabled ? 'off' : s.friendsPanelCollapsed ? 'narrow' : 'full';
  // in the app the panel place is 288 (turning on/off has the same transition as the preview)
  const oldSlot = panel.slot;
  const newSlot = inApp(s) && after !== 'off' ? PANEL_FULL : panelWidth(after);
  if (oldSlot === newSlot || (key !== 'friendsPanel' && key !== 'friendsPanelCollapsed')) {
    await attempt(api.settingsSet(key, value));
    return;
  }
  clearTimeout(timer);
  panel.column = panel.windowWidth - oldSlot;
  panel.target = panel.column + newSlot;
  if (newSlot < oldSlot) {
    // collapsing: the strip in the panel first (CSS), a frame later the window narrows
    panel.shown = after;
    await nextFrame();
  } else {
    // expanding: the panel stays as it was until the window widens
    panel.shown = before;
  }
  timer = setTimeout(finish, TRANSITION_MAX_MS);
  const result = await attempt(api.settingsSet(key, value).then(() => true));
  if (!result) finish();
}
