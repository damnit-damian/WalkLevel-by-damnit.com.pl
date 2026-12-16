// Interface state (docs/contract.md ch. 1 and 3): core slices in one $state object, telemetry
// apart ($state.raw, 10-20 Hz), navigation of a single window (a stack of screens).
// Components only read: `core.control.enabled`, `live.telemetry?.speedKmh`, `ui.route`.
import type * as K from './contract';
import * as api from './api';
import { followLanguage } from './language-sync';

/** All slices plus the static data. Fields are filled once `ui.ready` (after app_snapshot). */
export type CoreState = K.SliceMap & { statics: K.StaticData };
export const core: CoreState = $state({} as CoreState);

/** Screen route: the contract routes plus the component gallery (mock core only). */
export type ScreenRoute = K.Route | 'gallery';

/** Extra input for a screen (e.g. which session, the account form mode). */
export interface ScreenParams {
  sessionId?: string;
  profileId?: string;
  personId?: string;
  accountMode?: K.AccountFormMode;
  wizardMode?: K.WizardMode;
  /** Settings: category to expand on entry (e.g. "Manage game profiles"). */
  category?: 'people' | 'control';
}

/** `personId` of the account screen: the account goes to a new person, not the selected one. */
export const NEW_PERSON_ID = 'nowa';

/** Props of every screen in src/screens/ (mounted once, later only hidden). */
export interface ScreenProps {
  /** Params of the last entry to the screen. */
  params: ScreenParams;
  /** The screen is visible now (e.g. refresh data on entry with an $effect on `active`). */
  active: boolean;
}

export interface StackEntry {
  route: ScreenRoute;
  params: ScreenParams;
}

class Live {
  /** Last telemetry (null before the first frame). Replaced whole, without a deep proxy. */
  telemetry = $state.raw<K.Telemetry | null>(null);
}
export const live = new Live();

class Ui {
  ready = $state(false);
  stack = $state<StackEntry[]>([{ route: 'main', params: {} }]);
  /** 1 - deeper (enters from the right), -1 - back. */
  direction = $state<1 | -1>(1);
  toast = $state<(K.Toast & { id: number }) | null>(null);
  /** Event log: the last 500 lines. */
  log = $state.raw<string[]>([]);
  /** System theme (for the "like Windows" setting). */
  systemDark = $state(true);

  get entry(): StackEntry {
    return this.stack[this.stack.length - 1];
  }
  get route(): ScreenRoute {
    return this.entry.route;
  }
}
export const ui = new Ui();

// ============================================================================
// Navigation
// ============================================================================

/** Goes to a screen. A screen already on the stack is a return to it (the stack does not grow in circles). */
export function go(route: ScreenRoute, params: ScreenParams = {}) {
  if (route === 'main') {
    ui.direction = -1;
    ui.stack = [{ route: 'main', params: {} }];
    return;
  }
  const i = ui.stack.findIndex((e) => e.route === route);
  if (i >= 0) {
    ui.direction = i < ui.stack.length - 1 ? -1 : 1;
    ui.stack = [...ui.stack.slice(0, i), { route, params }];
  } else {
    ui.direction = 1;
    ui.stack = [...ui.stack, { route, params }];
  }
}

export function back() {
  if (ui.stack.length < 2) return;
  ui.direction = -1;
  ui.stack = ui.stack.slice(0, -1);
}

// ============================================================================
// Messages (toast)
// ============================================================================

let toastNumber = 0;
let toastTimer: ReturnType<typeof setTimeout> | undefined;

/** Toast at the bottom of the window: 4 s, a click hides it, a new one replaces the old (design.md 8.12). */
export function showToast(text: string, kind: K.Toast['kind'] = 'info') {
  const id = ++toastNumber;
  ui.toast = { text, kind, id };
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => hideToast(id), 4000);
}

export function hideToast(id = ui.toast?.id) {
  if (ui.toast && ui.toast.id === id) ui.toast = null;
}

/**
 * Runs a command and shows its error as a toast (CmdError.message, ready to show). Skips
 * `loggedOut` (the core already sent a message) and `cancelled` (file dialog closed).
 * Returns the result, or undefined on error. Field errors (`invalid` with `fields`) are the screen's job.
 */
export async function attempt<T>(promise: Promise<T>): Promise<T | undefined> {
  try {
    return await promise;
  } catch (e) {
    if (api.isCmdError(e)) {
      if (e.code !== 'loggedOut' && e.code !== 'cancelled') showToast(e.message, 'error');
    } else {
      console.error(e);
    }
    return undefined;
  }
}

/** Like `attempt`, but tells whether the command succeeded (switches go back on `false`). */
export async function succeeded(command: Promise<unknown>): Promise<boolean> {
  return (await attempt(command.then(() => true))) === true;
}

// ============================================================================
// Slices: full state at start, then increments with rev (contract 3.2)
// ============================================================================

const isObject = (v: unknown): v is Record<string, unknown> =>
  typeof v === 'object' && v !== null && !Array.isArray(v);

/**
 * Puts the new value in place of the old one, changing only the fields that differ, so Svelte
 * updates only what depends on the changed fields and keyed lists keep their elements.
 */
function merge(target: Record<string, unknown> | unknown[], key: string | number, next: unknown) {
  const c = target as Record<string | number, unknown>;
  const prev = c[key];
  if (isObject(prev) && isObject(next)) {
    for (const k of Object.keys(prev)) if (!(k in next)) delete prev[k];
    for (const [k, v] of Object.entries(next)) merge(prev, k, v);
  } else if (Array.isArray(prev) && Array.isArray(next) && prev.length === next.length) {
    next.forEach((v, i) => merge(prev, i, v));
  } else if (!Object.is(prev, next)) {
    c[key] = next;
  }
}

const lastRev = new Map<K.SliceName, number>();
let startRev = 0;

function apply(ev: K.SliceEvent) {
  if (ev.rev <= (lastRev.get(ev.slice) ?? startRev)) return;
  lastRev.set(ev.slice, ev.rev);
  merge(core as unknown as Record<string, unknown>, ev.slice, ev.value);
  // another language on screen: new packs and static data (mode and achievement names) from the core
  if (ev.slice === 'language') {
    followLanguage((ev.value as K.LanguageView).shown, async () => {
      core.statics = (await api.appSnapshot()).statics;
    });
  }
}

function handleNavigation(n: K.NavRequest) {
  // The core only asks: nothing but the first run interrupts the wizard.
  if (ui.route === 'wizard' && n.reason !== 'firstRun') return;
  go(n.to, n.accountMode ? { accountMode: n.accountMode } : n.to === 'wizard' ? { wizardMode: 'first' } : {});
}

const ROUTES: readonly ScreenRoute[] = [
  'main', 'devices', 'settings', 'log', 'report', 'profile', 'profileNew', 'person', 'wizard', 'history',
  'session', 'export', 'import', 'models', 'account', 'online', 'onlinePerson', 'achievements', 'trail', 'gallery',
];
export const isRoute = (v: unknown): v is ScreenRoute => ROUTES.includes(v as ScreenRoute);

/** Start of the main window: listeners, then the snapshot, then pending events, finally ui_ready. */
export async function start() {
  const pending: K.SliceEvent[] = [];
  let started = false;
  await api.subscribe('wl:state', (ev) => (started ? apply(ev) : pending.push(ev)));
  await api.subscribe('wl:telemetry', (tel) => (live.telemetry = tel));
  await api.subscribe('wl:toast', (tst) => showToast(tst.text, tst.kind));
  await api.subscribe('wl:log', (line) => (ui.log = [...ui.log.slice(-499), line]));
  await api.subscribe('wl:navigation', handleNavigation);

  const { rev, logTail, ...slices } = await api.appSnapshot();
  Object.assign(core, slices);
  startRev = rev;
  ui.log = logTail.slice(-500);
  for (const ev of pending) apply(ev);
  started = true;

  // Start screen from the address (?screen=history): browser preview and the screenshot test.
  const screen = new URLSearchParams(location.search).get('screen');
  if (isRoute(screen) && screen !== 'main') ui.stack = [{ route: 'main', params: {} }, { route: screen, params: {} }];

  ui.ready = true;
  await api.uiReady('main');
}
