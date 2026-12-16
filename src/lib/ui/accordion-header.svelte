<script lang="ts" module>
  /** Spare room at the bottom of the scroll container after a category collapses (shared by all headers). */
  interface Spare { px: number; basePadding: number; content: HTMLElement; onScroll: () => void }
  const spares = new WeakMap<HTMLElement, Spare>();
  function applySpare(z: Spare) {
    z.content.style.paddingBottom = z.px ? `${z.basePadding + z.px}px` : '';
  }
</script>

<script lang="ts">
  // Accordion header, a Settings category (docs/design.md 8.5): fixed height 64, title and description
  // on one line each with an ellipsis, the value on the right gives way first (hidden below 440 px).
  // Categories open independently; the clicked header stays where it is and only what is below it
  // changes (the content slides in, the elements below move down with a transform FLIP).
  import { tick, type Snippet } from 'svelte';
  import Icon, { type IconName } from './icon.svelte';

  interface Props {
    icon: IconName;
    title: string;
    description: string;
    value?: string;
    open?: boolean;
    ontoggle?: (open: boolean) => void;
    /** Category content (shown under the header when open). */
    children?: Snippet;
  }
  let { icon, title, description, value, open = $bindable(false), ontoggle, children }: Props = $props();
  const id = $props.id();
  let root: HTMLElement;

  /** Closest scrolling ancestor (the Settings screen). */
  function scroller(el: HTMLElement): HTMLElement | null {
    for (let p = el.parentElement; p; p = p.parentElement) {
      const o = getComputedStyle(p).overflowY;
      if ((o === 'auto' || o === 'scroll') && p.scrollHeight > p.clientHeight) return p;
    }
    return null;
  }

  /**
   * Collapsing makes the page shorter: when it was scrolled far down, the browser clamped the
   * scroll position and the header ran away from under the cursor. Padding at the bottom keeps it
   * in place; it goes away by itself when the user scrolls up (and on the next toggle).
   */
  function keepInPlace(top: number, view: HTMLElement | null) {
    const content = view?.firstElementChild as HTMLElement | null | undefined;
    const drift = root.getBoundingClientRect().top - top;
    if (!view || !content || drift <= 0.5) return;
    let z = spares.get(view);
    if (!z) {
      // one listener per container: the spare room shrinks when the user scrolls up
      const fresh: Spare = { px: 0, basePadding: parseFloat(getComputedStyle(content).paddingBottom) || 0, content, onScroll: () => {} };
      fresh.onScroll = () => {
        // only as much room as the current scroll position needs, so it shrinks while scrolling up
        const contentHeight = content.offsetHeight - fresh.px;
        const needed = Math.max(0, view.scrollTop + view.clientHeight - Math.max(contentHeight, view.clientHeight));
        if (needed >= fresh.px) return;
        fresh.px = needed;
        applySpare(fresh);
        if (!fresh.px) {
          view.removeEventListener('scroll', fresh.onScroll);
          spares.delete(view);
        }
      };
      view.addEventListener('scroll', fresh.onScroll, { passive: true });
      spares.set(view, fresh);
      z = fresh;
    }
    // the scroll position that puts the header back in place, and how much content it lacks
    const target = view.scrollTop + drift;
    // (content height, not scrollHeight, which never drops below the view height)
    z.px += Math.max(0, target + view.clientHeight - content.offsetHeight);
    applySpare(z);
    view.scrollTop = target;
  }

  async function toggle() {
    const siblings = root.parentElement ? [...root.parentElement.children] : [];
    const below = siblings.slice(siblings.indexOf(root) + 1);
    const before = below.map((el) => el.getBoundingClientRect().top);
    const view = scroller(root);
    const top = root.getBoundingClientRect().top;
    open = !open;
    ontoggle?.(open);
    await tick();
    if (!open) keepInPlace(top, view);
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    const style = getComputedStyle(document.documentElement);
    const duration = parseFloat(style.getPropertyValue(open ? '--t-in' : '--t-out')) || 0;
    // the elements below always start moving at once (the exit curve started slowly and the
    // space under the header was empty for a moment)
    const easing = style.getPropertyValue('--ease-enter').trim() || 'ease';
    below.forEach((el, i) => {
      const delta = before[i] - el.getBoundingClientRect().top;
      if (delta) el.animate([{ transform: `translateY(${delta}px)` }, { transform: 'none' }], { duration, easing });
    });
  }
</script>

<div class="accordion" bind:this={root}>
  <button
    type="button"
    class="header"
    class:open
    aria-expanded={open}
    aria-controls="{id}-body"
    id="{id}-header"
    title={description}
    onclick={toggle}
  >
    <span class="icon"><Icon name={icon} size={20} /></span>
    <span class="middle">
      <span class="text">
        <span class="title one-line">{title}</span>
        <span class="description one-line">{description}</span>
      </span>
      {#if value}<span class="value one-line" title={value}>{value}</span>{/if}
    </span>
    <span class="arrow"><Icon name="right" size={12} /></span>
  </button>
  {#if open && children}
    <div class="body" id="{id}-body" role="region" aria-labelledby="{id}-header">
      {@render children()}
    </div>
  {/if}
</div>

<style>
  .accordion { container-type: inline-size; min-width: 0; }
  .header {
    display: grid;
    grid-template-columns: 40px minmax(0, 1fr) 16px;
    gap: 14px;
    align-items: center;
    width: 100%;
    height: var(--header-h);
    padding: 0 14px;
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--surface);
    transition:
      background-color var(--t-color) linear,
      border-color var(--t-color) linear;
  }
  .header:hover { background: var(--surface-2); }
  .header.open { border-color: var(--control); }
  .icon {
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    border-radius: var(--r-md);
    background: var(--surface-2);
    color: var(--text-2);
  }
  .middle { display: flex; align-items: center; gap: 14px; min-width: 0; }
  .text { display: flex; flex-direction: column; flex: 0 1 auto; min-width: 0; }
  .title { font-size: var(--fs-base); font-weight: var(--fw-semibold); line-height: var(--lh-tight); }
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-tight); }
  .value {
    flex: 0 100 auto;
    max-width: 40%;
    margin-inline-start: auto;
    font-size: var(--fs-sm);
    color: var(--text-2);
  }
  .arrow {
    display: grid;
    place-items: center;
    color: var(--text-2);
    transition: transform var(--t-switch) var(--ease-smooth);
  }
  .open .arrow { transform: rotate(90deg); }
  .body {
    display: flex;
    flex-direction: column;
    gap: var(--sp-3);
    padding-top: var(--sp-3);
    animation: wl-expand var(--t-in) var(--ease-enter);
  }
  @container (max-width: 439px) {
    .value { display: none; }
  }
  @media (prefers-reduced-motion: reduce) {
    .arrow { transition: none; }
  }
</style>
