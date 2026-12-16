// Live friends list, one source for the friends panel and Online account > Friends (0.6.2,
// docs/sync.md): GET znajomi every 10 s while the window is visible, every 60 s when it is
// minimized; at most one request at a time. The data goes to core.online.friends (the core
// replaces it in place, keyed lists are not rebuilt). Between refreshes the session distance
// (and with it the XP) is extrapolated from the pace: `liveDistance`.
import { untrack } from 'svelte';
import * as api from './api';
import { showToast, core, ui } from './state.svelte';
import { t } from './texts';
import type { Friend } from './contract';

export const REFRESH_VISIBLE_MS = 10_000;
export const REFRESH_HIDDEN_MS = 60_000;
/** Longer than this after a refresh the distance is not extrapolated (no network, numbers do not run away). */
const EXTRAPOLATE_MAX_S = 120;

class FriendsSync {
  /** How many places want the list now (panel, Friends tab). */
  demand = $state(0);
  /** Time of the last response (ms, performance.now); the distance is extrapolated from it. */
  receivedAt = $state(0);
  /** 1 s clock for the XP extrapolation (only when someone is walking and the list is visible). */
  now = $state(0);
  /** Last refresh error (empty when fine); the error card shows only when there is no list. */
  error = $state('');
  /** performance.now() of the next background attempt (0 - no retry). */
  nextAt = $state(0);
}
export const friendsSync = new FriendsSync();

let busy = false;
let lastAt = -Infinity;
/** Who was walking at the previous refresh (null - no refresh yet). */
let walking: Set<string> | null = null;
let person = '';

/** Reports that the list is needed; returns a function that takes it back (for `$effect`). */
export function needFriends(): () => void {
  // untracked: called in an `$effect` that would otherwise depend on the counter it changes
  untrack(() => friendsSync.demand++);
  return () => {
    untrack(() => friendsSync.demand--);
  };
}

/** Refresh now (quietly: an error keeps the last list; Online account shows the message). */
export async function refreshFriends(force = false): Promise<void> {
  if (busy || !core.account?.loggedIn) return;
  busy = true;
  lastAt = performance.now();
  try {
    await api.onlineLoad('friends', force);
    friendsSync.receivedAt = performance.now();
    friendsSync.now = friendsSync.receivedAt;
    friendsSync.error = '';
    notifyNewWalkers(core.online.friends);
  } catch (e) {
    console.warn('Friends: refresh failed', e);
    if (api.isCmdError(e) && e.code !== 'busy' && e.code !== 'loggedOut') friendsSync.error = e.message;
  } finally {
    friendsSync.nextAt = lastAt + (document.hidden ? REFRESH_HIDDEN_MS : REFRESH_VISIBLE_MS);
    busy = false;
  }
}

/** "Notify me when a friend starts walking": a message in the WalkLevel window (not over the game). */
function notifyNewWalkers(list: Friend[] | null) {
  if (!list) return;
  if (person !== core.online.personId) {
    person = core.online.personId;
    walking = null; // another person: no notifications about their whole list
  }
  const now = new Set(list.filter((f) => f.live).map((f) => f.id));
  if (walking && core.settings.friendsNotify) {
    const started = list.filter((f) => f.live && !walking?.has(f.id));
    if (started.length) showToast(started.map((f) => t('panel.started-walking', { pseudonim: f.name })).join(' '));
  }
  walking = now;
}

/** Distance of the current session now: from the server plus extrapolated from the pace (null without this person's consent). */
export function liveDistance(f: Friend): number | null {
  const live = f.live;
  if (!live || live.distanceKm === null) return null;
  const s = Math.min(EXTRAPOLATE_MAX_S, Math.max(0, (friendsSync.now - friendsSync.receivedAt) / 1000));
  return live.distanceKm + (live.kmh * s) / 3600;
}

/** Live XP: `xp + floor(distance_km * 100)` (docs/sync.md); null - hidden level. */
export function liveXp(f: Friend, xpPerKm: number): { xp: number | null; fromSession: number | null } {
  if (f.xp === null) return { xp: null, fromSession: null };
  const km = liveDistance(f);
  const fromSession = km === null ? null : Math.floor(km * xpPerKm);
  return { xp: f.xp + (fromSession ?? 0), fromSession };
}

/**
 * Refresh loop (once, from App): runs while someone needs the list and the person has an account.
 * A 1 s timer checks whether the interval has passed (10 s / 60 s with a hidden window) and ticks the XP.
 */
export function startFriends(): () => void {
  return $effect.root(() => {
    $effect(() => {
      if (!ui.ready || friendsSync.demand <= 0 || !core.account.loggedIn) return;
      void core.online.personId;
      const timer = setInterval(() => {
        const interval = document.hidden ? REFRESH_HIDDEN_MS : REFRESH_VISIBLE_MS;
        if (performance.now() - lastAt >= interval) void refreshFriends();
        // every second: XP of walking friends and the "Next attempt in N s" countdown after an error
        if (!document.hidden && (friendsSync.error || core.online.friends?.some((f) => f.live))) friendsSync.now = performance.now();
      }, 1000);
      // first fetch right away (panel open after start, person changed)
      if (performance.now() - lastAt >= 2000) void refreshFriends();
      return () => clearInterval(timer);
    });
  });
}
