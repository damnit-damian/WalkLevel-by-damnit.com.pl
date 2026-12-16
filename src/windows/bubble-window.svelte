<script lang="ts">
  // On-screen button (a 56 × 56 bubble, docs/design.md 9.7, contract 7.3): a circle. Off: surface
  // background and control border. On: filled with the accent (running: the run color), the figure
  // icon with the belt speed under it while the belt moves (also when control is off).
  // The only element in the view is the only accent.
  // Training mode: next to the circle a column with + / level number / − and Stop underneath
  // (window 88 × 84, sized by the core in window.rs BUBBLE_TRAINING_*); small neutral buttons, Stop as 8.1 "stop".
  // Outside Training, while the belt moves (bubble.stop, hysteresis in the core): the same Stop under
  // the circle (window 56 × 84, window.rs BUBBLE_STOP_H) - device_belt_stop.
  // Data: wl:telemetry (enabled, mode, speedKmh, live) and the "bubble" slice (theme, profile color,
  // Training mode and level).
  import { onMount } from 'svelte';
  import type { BubbleView, GaugeMode, PaletteColor } from '../lib/contract';
  import * as api from '../lib/api';
  import { t } from '../lib/texts';
  import { num } from '../lib/format';
  import { applyAccent, applyTheme } from '../lib/theme';
  import { ICONS } from '../lib/ui/icon.svelte';

  interface Props {
    /** The system moves the window (in Tauri; does nothing in the preview). */
    dragWindow: () => Promise<void>;
  }
  let { dragWindow }: Props = $props();

  let enabled = $state(false);
  let mode = $state<GaugeMode>('offline');
  let speed = $state(0);
  let live = $state(false);
  let view = $state<BubbleView | null>(null);
  let palette = $state.raw<PaletteColor[]>([]);
  let systemDark = $state(matchMedia('(prefers-color-scheme: dark)').matches);
  let started = $state(false);

  const showSpeed = $derived(live && speed > 0.05);
  const speedText = $derived(num(speed, 1));
  const stateWord = $derived(t(enabled ? 'bubble.state.on' : 'bubble.state.off'));
  const training = $derived(view?.training ?? false);
  const withStop = $derived(!training && (view?.stop ?? false));
  const level = $derived(view?.trainingLevel ?? 0);
  const LEVELS = 4;
  const higherText = $derived(t('bubble.training.higher', { klawisz_szybciej: view?.fasterLabel ?? '' }));
  const lowerText = $derived(t('bubble.training.lower', { klawisz_wolniej: view?.slowerLabel ?? '' }));
  const levelText = $derived(t('bubble.training.level', { poziom: String(level + 1), liczba: String(LEVELS) }));

  /** A command error from the button has nowhere to show, so it only goes to the console (window log). */
  const send = (promise: Promise<unknown>) =>
    void promise.catch((e: unknown) => console.error('On-screen button', e));

  function applyView(b: BubbleView) {
    view = b;
    enabled = b.enabled;
  }

  onMount(() => {
    const media = matchMedia('(prefers-color-scheme: dark)');
    const onSchemeChange = () => (systemDark = media.matches);
    media.addEventListener('change', onSchemeChange);
    const stops: Array<() => void> = [];
    let closed = false;
    let viewRev = -1;
    (async () => {
      stops.push(
        await api.subscribe('wl:telemetry', (tel) => {
          enabled = tel.enabled;
          mode = tel.mode;
          speed = tel.speedKmh;
          live = tel.live;
        }),
        await api.subscribe('wl:state', (ev) => {
          if (ev.slice !== 'bubble' || ev.rev <= viewRev) return;
          viewRev = ev.rev;
          applyView(ev.value as BubbleView);
        }),
      );
      if (closed) return;
      // Start state (the profile color needs the palette); events newer than the snapshot win.
      const snapshot = await api.appSnapshot();
      palette = snapshot.statics.palette;
      if (snapshot.rev > viewRev) {
        viewRev = snapshot.rev;
        applyView(snapshot.bubble);
      }
      await api.uiReady('bubble');
    })()
      .catch((e) => console.error('On-screen button start failed', e))
      .finally(() => (started = true));
    return () => {
      closed = true;
      media.removeEventListener('change', onSchemeChange);
      for (const f of stops) f();
    };
  });

  // Theme and profile color: only CSS variables on <html>
  $effect(() => {
    const theme = view?.theme ?? 'system';
    applyTheme(theme === 'system' ? (systemDark ? 'dark' : 'light') : theme);
    if (view && palette.length) applyAccent(view.accent, palette);
    if (started) document.documentElement.dataset.ready = '1';
  });
  // Browser preview: the window rectangle as in Tauri (56 × 56, 56 × 84 with Stop or 88 × 84
  // in Training)
  $effect(() => {
    document.documentElement.classList.toggle('training', training);
    document.documentElement.classList.toggle('with-stop', withStop);
  });

  // ---------------- click, right click, dragging ----------------
  // Moving more than 4 px with the left button down = dragging (as in FloatingToggle); release
  // without moving = click. In Tauri the system moves the window, so the page may not get the
  // button release; the drag also ends on the first mouse move with no button pressed.
  let press: { x: number; y: number } | null = null;
  let dragging = $state(false);
  // Browser preview: the button moves on the page (in Tauri the window moves).
  let previewX = $state(0);
  let previewY = $state(0);
  let start = { x: 0, y: 0 };

  function onPointerDown(e: PointerEvent) {
    if (e.button !== 0) return;
    // In Tauri the previous drag may have ended without any event (release and another click
    // without moving the mouse), so end it before a new click starts.
    endDrag();
    press = { x: e.screenX, y: e.screenY };
    start = { x: previewX, y: previewY };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }

  function onPointerMove(e: PointerEvent) {
    if (!press) return;
    const dx = e.screenX - press.x;
    const dy = e.screenY - press.y;
    if (dragging) {
      if (api.inTauri) {
        if (e.buttons === 0) endDrag();
      } else {
        previewX = start.x + dx;
        previewY = start.y + dy;
      }
      return;
    }
    if (Math.abs(dx) + Math.abs(dy) <= 4) return;
    dragging = true;
    send(api.bubbleDragStart());
    send(dragWindow());
  }

  function onPointerUp(e: PointerEvent) {
    if (e.button !== 0 || !press) return;
    if (dragging) return endDrag();
    press = null;
    send(api.bubbleClick());
  }

  function endDrag() {
    press = null;
    if (!dragging) return;
    dragging = false;
    send(api.bubbleDragEnd());
  }

  function onContextMenu(e: MouseEvent) {
    e.preventDefault();
    send(api.bubbleOpen());
  }

  // The keyboard (Enter/Space) gives a click without a pointer (detail 0); onPointerUp() handles mouse clicks.
  function onClick(e: MouseEvent) {
    if (e.detail === 0) send(api.bubbleClick());
  }
</script>

<div class="layout" class:training class:with-stop={withStop} style:transform={previewX || previewY ? `translate(${previewX}px, ${previewY}px)` : undefined}>
<button
  type="button"
  class="bubble"
  class:enabled
  class:running={enabled && mode === 'run'}
  class:dragging
  aria-pressed={enabled}
  aria-label={t('bubble.aria', { stan: stateWord })}
  title={t(enabled ? 'bubble.hint-on' : 'bubble.hint-off')}
  onpointerdown={onPointerDown}
  onpointermove={onPointerMove}
  onpointerup={onPointerUp}
  onpointercancel={endDrag}
  oncontextmenu={onContextMenu}
  onclick={onClick}
>
  <svg viewBox="0 0 56 56" width="56" height="56" aria-hidden="true">
    <circle class="circle" cx="28" cy="28" r="25" />
    <g class="middle" class:raised={showSpeed}>
      <text class="icon" x="28" y="28" text-anchor="middle" dominant-baseline="central">{ICONS.walk}</text>
    </g>
    <text class="speed" class:visible={showSpeed} x="28" y="41" text-anchor="middle" dominant-baseline="central"
      >{speedText}</text
    >
  </svg>
</button>
{#if training}
  <div class="column">
    <button
      type="button"
      class="small"
      disabled={level >= LEVELS - 1}
      aria-label={higherText}
      title={higherText}
      onclick={() => send(api.trainingLevelStep(1))}
    ><span class="glyph" aria-hidden="true">{ICONS.add}</span></button>
    <span class="level" aria-label={levelText} title={levelText}>{level + 1}</span>
    <button
      type="button"
      class="small"
      disabled={level <= 0}
      aria-label={lowerText}
      title={lowerText}
      onclick={() => send(api.trainingLevelStep(-1))}
    ><span class="glyph" aria-hidden="true">{ICONS.minus}</span></button>
  </div>
  <button
    type="button"
    class="stop"
    aria-label={t('bubble.training.stop-aria')}
    title={t('bubble.training.stop-aria')}
    onclick={() => send(api.trainingStop())}
  >{t('bubble.training.stop')}</button>
{:else if withStop}
  <button
    type="button"
    class="stop"
    aria-label={t('bubble.stop-aria')}
    title={t('bubble.stop-aria')}
    onclick={() => send(api.deviceBeltStop())}
  >{t('bubble.training.stop')}</button>
{/if}
</div>

<style>
  /* Transparent window: only the circle is visible */
  :global(html.transparent-window),
  :global(html.transparent-window body) { background: transparent; }

  /* Browser preview (?demo=1): the button in the middle of the page on the theme window
     background (on --control the border of the off button disappeared) */
  :global(html.window-preview body) {
    display: grid;
    place-items: center;
    background: var(--bg);
  }
  :global(html.window-preview #app) { width: 56px; height: 56px; }
  :global(html.window-preview.training #app) { width: 88px; height: 84px; }
  :global(html.window-preview.with-stop #app) { width: 56px; height: 84px; }

  /* Training: circle 56 + column 28 (+, level, −), Stop 24 underneath; 4 px gaps */
  .layout { display: grid; grid-template-columns: 56px; gap: 4px; width: max-content; }
  .layout.training { grid-template-columns: 56px 28px; grid-template-rows: 56px 24px; }
  .layout.with-stop { grid-template-rows: 56px 24px; }

  .bubble {
    display: block;
    width: 56px;
    height: 56px;
    border-radius: var(--r-round);
    touch-action: none;
    user-select: none;
    --bubble-fill: var(--surface);
    --bubble-stroke: var(--control);
    --bubble-ink: var(--text-2);
  }
  .bubble:hover { --bubble-fill: var(--surface-2); }
  .bubble.enabled { --bubble-fill: var(--accent); --bubble-stroke: var(--accent); --bubble-ink: var(--on-accent); }
  .bubble.running { --bubble-fill: var(--run); --bubble-stroke: var(--run); }
  .bubble.enabled:hover { --bubble-stroke: var(--text); }
  .bubble.dragging { cursor: grabbing; }
  :global([data-keyboard-nav]) .bubble:focus-visible { outline: none; }
  :global([data-keyboard-nav]) .bubble:focus-visible .circle { stroke: var(--focus); }

  /* Own layer: text is antialiased in grayscale (no colored ClearType fringes on the transparent
     window; that is why 0.5.x drew it as paths). */
  svg { will-change: transform; }
  .circle {
    fill: var(--bubble-fill);
    stroke: var(--bubble-stroke);
    stroke-width: 2;
    transition: fill var(--t-color) linear, stroke var(--t-color) linear;
  }
  .middle {
    transition: transform var(--t-switch) var(--ease-smooth);
  }
  .middle.raised { transform: translateY(-6px); }
  .icon {
    fill: var(--bubble-ink);
    font-family: var(--font-icon);
    font-size: 22px;
    transition: fill var(--t-color) linear;
  }
  .speed {
    fill: var(--bubble-ink);
    font-family: var(--font-num);
    font-size: 12px;
    font-weight: var(--fw-semibold);
    font-variant-numeric: tabular-nums;
    opacity: 0;
    transition: opacity var(--t-switch) var(--ease-smooth);
  }
  .speed.visible { opacity: 1; }

  /* Column like a stepper: one border, + and − without their own borders, the level number in the
     middle (surface background, readable over any game) */
  .column {
    display: grid;
    grid-template-rows: 20px 1fr 20px;
    min-width: 0;
    border: 1px solid var(--control);
    border-radius: var(--r-sm);
    background: var(--surface);
    overflow: hidden;
  }
  .small,
  .stop {
    display: grid;
    place-items: center;
    color: var(--text);
    user-select: none;
    transition: background-color var(--t-color) linear, color var(--t-color) linear;
  }
  .small:hover:not(:disabled) { background: var(--surface-2); }
  .small:active:not(:disabled) { background: var(--surface-3); transition-duration: var(--t-press); }
  .small:disabled { color: var(--text-2); }
  .glyph { font-family: var(--font-icon); font-size: 12px; line-height: 1; }
  .level {
    display: grid;
    place-items: center;
    font-family: var(--font-num);
    font-size: var(--fs-md);
    font-weight: var(--fw-semibold);
    font-variant-numeric: tabular-nums;
    line-height: 1;
    color: var(--text);
  }
  .stop {
    grid-column: 1 / -1;
    border: 1px solid var(--danger);
    border-radius: var(--r-sm);
    background: var(--surface);
    color: var(--danger);
    font-size: var(--fs-xs);
    font-weight: var(--fw-bold);
  }
  .stop:hover { background: var(--danger); color: var(--bg); }
  .small,
  .stop { --focus-offset: -2px; }
</style>
