<script lang="ts">
  // km/h number field: title + description | − value + (docs/design.md 8.6 "Stepper value").
  // A click is ±0.1; holding repeats, and after 6 repeats the step is 0.5. The value can be
  // clicked and typed: arrows ±0.1, PageUp/PageDown ±0.5, Enter saves, Esc restores.
  // `fixed`: a fixed label instead of the number (e.g. "Belt stops"), not editable.
  import Icon from '../../lib/ui/icon.svelte';
  import { t } from '../../lib/texts';
  import { num } from '../../lib/format';

  interface Props {
    title: string;
    description?: string;
    value: number;
    min: number;
    max: number;
    fixed?: string;
    onchange: (kmh: number) => unknown;
  }
  let { title, description, value, min, max, fixed, onchange }: Props = $props();

  /** The value set here before the core sends the new one back (holding, typing). */
  let local = $state<number | null>(null);
  let editing = $state<string | null>(null);
  const current = $derived(local ?? value);
  const shown = $derived(editing ?? t('field.kmh', { kmh: num(current, 1) }));

  $effect(() => {
    void value;
    local = null;
  });

  /** Returns false when the value is already at the limit (nothing to change). */
  function set(v: number) {
    const n = Math.round(Math.min(max, Math.max(min, v)) * 10) / 10;
    if (n === current) return false;
    local = n;
    settle(onchange(n));
    return true;
  }

  // The core may store a different (clamped) value or nothing at all. When no new value comes
  // shortly after the last command, the field shows the stored one again.
  const SETTLE_MS = 250;
  let latest = 0;
  function settle(result: unknown) {
    const n = ++latest;
    void Promise.resolve(result)
      .catch(() => {})
      .then(() => setTimeout(() => n === latest && (local = null), SETTLE_MS));
  }

  // --- holding − / + ---
  // The window also catches the release: a button at the limit becomes `disabled` and may not get
  // pointerup itself, and the repeating must not go on then. At the limit the repeating stops.
  let timer: ReturnType<typeof setTimeout> | undefined;
  let repeats = 0;
  function hold(direction: 1 | -1) {
    release();
    repeats = 0;
    if (!set(current + direction * 0.1)) return;
    const next = () => {
      repeats++;
      if (!set(current + direction * (repeats > 6 ? 0.5 : 0.1))) return release();
      timer = setTimeout(next, 70);
    };
    timer = setTimeout(next, 350);
    window.addEventListener('pointerup', release);
    window.addEventListener('pointercancel', release);
  }
  function release() {
    clearTimeout(timer);
    window.removeEventListener('pointerup', release);
    window.removeEventListener('pointercancel', release);
  }
  $effect(() => release);

  // A click from the keyboard (Enter/Space) has no pointerdown: detail === 0
  const click = (direction: 1 | -1) => (e: MouseEvent) => {
    if (e.detail === 0) set(current + direction * 0.1);
  };

  function commit() {
    if (editing === null) return;
    // an empty field does not reset the value; 0 can be typed when `min` allows it (e.g. "Walk from")
    const text = editing.replace(',', '.').replace(/[^\d.]/g, '');
    const n = Number(text);
    editing = null;
    if (text && Number.isFinite(n)) set(n);
  }
  function onKey(e: KeyboardEvent) {
    const step = { ArrowUp: 0.1, ArrowRight: 0.1, ArrowDown: -0.1, ArrowLeft: -0.1, PageUp: 0.5, PageDown: -0.5 }[e.key];
    const field = e.currentTarget as HTMLInputElement;
    if (step) {
      e.preventDefault();
      editing = null;
      set(current + step);
      editing = num(local ?? current, 1);
    } else if (e.key === 'Enter') {
      commit();
      field.blur();
    } else if (e.key === 'Escape') {
      editing = null;
      field.blur();
    }
  }
</script>

<div class="row">
  <div class="text">
    <span class="title wrap-anywhere">{title}</span>
    {#if description}<span class="description wrap-anywhere">{description}</span>{/if}
  </div>
  <div class="control">
    <button
      type="button"
      class="pm"
      aria-label={t('field.less', { nazwa: title })}
      disabled={!!fixed || current <= min}
      onpointerdown={() => hold(-1)}
      onpointerup={release}
      onpointerleave={release}
      onpointercancel={release}
      onclick={click(-1)}><Icon name="minus" /></button
    >
    {#if fixed}
      <span class="value fixed one-line" title={fixed}>{fixed}</span>
    {:else}
      <input
        class="value num"
        value={shown}
        inputmode="decimal"
        aria-label={t('field.type', { nazwa: title })}
        title={t('field.type-hint')}
        onfocus={(e) => {
          editing = num(current, 1);
          const field = e.currentTarget;
          requestAnimationFrame(() => field.select());
        }}
        oninput={(e) => (editing = e.currentTarget.value)}
        onblur={commit}
        onkeydown={onKey}
      />
    {/if}
    <button
      type="button"
      class="pm"
      aria-label={t('field.more', { nazwa: title })}
      disabled={!!fixed || current >= max}
      onpointerdown={() => hold(1)}
      onpointerup={release}
      onpointerleave={release}
      onpointercancel={release}
      onclick={click(1)}><Icon name="add" /></button
    >
  </div>
</div>

<style>
  .row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: var(--sp-2);
    align-items: center;
    min-height: var(--control-h);
  }
  .text { display: flex; flex-direction: column; min-width: 0; }
  .title { font-size: var(--fs-base); font-weight: var(--fw-semibold); line-height: var(--lh-tight); }
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-tight); }
  .control { display: flex; align-items: center; gap: var(--sp-1); }
  .pm {
    display: grid;
    place-items: center;
    width: var(--control-h);
    height: var(--control-h);
    border: 1px solid transparent;
    border-radius: var(--r-md);
    color: var(--text);
    touch-action: none;
    transition:
      background-color var(--t-color) linear,
      border-color var(--t-color) linear;
  }
  .pm:hover:not(:disabled) { background: var(--surface-2); border-color: var(--control); }
  .pm:disabled { color: var(--text-2); opacity: 0.5; }
  .value {
    display: grid;
    place-items: center;
    width: 96px;
    height: var(--control-h);
    padding: 0 4px;
    border: 1px solid transparent;
    border-radius: var(--r-md);
    background: transparent;
    color: var(--text);
    font-size: var(--fs-base);
    text-align: center;
    transition:
      background-color var(--t-color) linear,
      border-color var(--t-color) linear;
  }
  input.value:hover { border-color: var(--line); }
  input.value:focus { outline: none; border-color: var(--text); background: var(--surface-2); }
  .fixed { display: block; line-height: var(--control-h); color: var(--text-2); font-size: var(--fs-sm); }
</style>
