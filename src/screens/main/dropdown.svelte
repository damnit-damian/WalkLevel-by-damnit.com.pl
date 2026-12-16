<script lang="ts" module>
  import type { IconName } from '../../lib/ui/icon.svelte';

  export interface DropdownItem {
    id: string;
    title: string;
    description?: string;
    active: boolean;
  }
  export interface DropdownLink {
    title: string;
    icon: IconName;
    onclick: () => void;
  }
</script>

<script lang="ts">
  // Profile / person dropdown (docs/design.md 8.14): under the trigger, width
  // clamp(280, column, 360), clipped to the column with a 16 margin. Enters with opacity +
  // translateY in 160 ms. Esc, a click outside, scrolling and a window resize close it; focus
  // returns to the trigger.
  import type { Snippet } from 'svelte';
  import Icon from '../../lib/ui/icon.svelte';

  interface Props {
    open: boolean;
    trigger: HTMLElement | undefined;
    /** Which edge of the trigger the list aligns to. */
    side?: 'left' | 'right';
    label: string;
    items: DropdownItem[];
    links: DropdownLink[];
    start: Snippet<[string]>;
    /** After closing, focus returns to the trigger (list opened from the keyboard); true by default. */
    focusOnClose?: boolean;
    /** `fromKeyboard` - chosen with Enter or Space. */
    onselect: (id: string, fromKeyboard: boolean) => void;
  }
  let {
    open = $bindable(false),
    trigger,
    side = 'left',
    label,
    items,
    links,
    start,
    focusOnClose = true,
    onselect,
  }: Props = $props();

  let list = $state<HTMLElement>();
  let position = $state<{ left: number; top?: number; bottom?: number; width: number; maxHeight: number }>({
    left: 0, top: 0, width: 300, maxHeight: 400,
  });

  function measure() {
    if (!trigger) return;
    const r = trigger.getBoundingClientRect();
    const k = (trigger.closest('.page') ?? document.body).getBoundingClientRect();
    // position: fixed is relative to <body> (in the ?width preview body has a transform)
    const b = document.body.getBoundingClientRect();
    const min = k.left + 16;
    const max = k.right - 16 - 8;
    const width = Math.min(360, max - min);
    const left = Math.max(min, Math.min(max - width, side === 'right' ? r.right - width : r.left)) - b.left;
    const below = k.bottom - r.bottom - 20;
    const above = r.top - k.top - 20;
    // not enough room under the trigger (control card at the bottom of the window): the list opens upwards
    position = below >= 320 || below >= above
      ? { left, top: r.bottom + 4 - b.top, width, maxHeight: Math.max(160, below) }
      : { left, bottom: b.bottom - r.top + 4, width, maxHeight: above };
  }

  function close(focus = focusOnClose) {
    open = false;
    if (focus) trigger?.focus({ focusVisible: false } as FocusOptions);
  }

  function choose(id: string, e: MouseEvent) {
    const fromKeyboard = e.detail === 0;
    close(focusOnClose || fromKeyboard);
    onselect(id, fromKeyboard);
  }

  function follow(link: DropdownLink) {
    close(false);
    link.onclick();
  }

  // Tab out of the list closes it (focus stays where it went)
  function onFocusOut(e: FocusEvent) {
    const to = e.relatedTarget as Node | null;
    // a click on the trigger closes the list by itself (it toggles); here it would reopen it at once
    if (to && !list?.contains(to) && !trigger?.contains(to)) close(false);
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.preventDefault();
      close(true);
      return;
    }
    if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return;
    e.preventDefault();
    const buttons = [...(list?.querySelectorAll<HTMLButtonElement>('button') ?? [])];
    const i = buttons.indexOf(document.activeElement as HTMLButtonElement);
    const n = buttons.length;
    buttons[(i + (e.key === 'ArrowDown' ? 1 : -1) + n) % n]?.focus();
  }

  $effect(() => {
    if (!open) return;
    measure();
    queueMicrotask(() => (list?.querySelector<HTMLButtonElement>('[aria-checked="true"]') ?? list?.querySelector('button'))?.focus());
    const outside = (e: PointerEvent) => {
      const target = e.target as Node;
      if (!list?.contains(target) && !trigger?.contains(target)) close(false);
    };
    const onScroll = (e: Event) => {
      if (!list?.contains(e.target as Node)) close(false);
    };
    const onResize = () => close(false);
    window.addEventListener('pointerdown', outside, true);
    window.addEventListener('scroll', onScroll, true);
    window.addEventListener('resize', onResize);
    return () => {
      window.removeEventListener('pointerdown', outside, true);
      window.removeEventListener('scroll', onScroll, true);
      window.removeEventListener('resize', onResize);
    };
  });
</script>

{#if open}
  <div
    class="list"
    bind:this={list}
    role="dialog"
    aria-label={label}
    tabindex="-1"
    style:left="{position.left}px"
    style:top={position.top === undefined ? undefined : `${position.top}px`}
    style:bottom={position.bottom === undefined ? undefined : `${position.bottom}px`}
    style:width="{position.width}px"
    style:max-height="{position.maxHeight}px"
    onkeydown={onKey}
    onfocusout={onFocusOut}
  >
    <div role="radiogroup" aria-label={label}>
      {#each items as p (p.id)}
        <button
          type="button"
          class="item"
          class:with-description={!!p.description}
          role="radio"
          aria-checked={p.active}
          onclick={(e) => choose(p.id, e)}
        >
          {@render start(p.id)}
          <span class="text">
            <span class="title one-line" title={p.title}>{p.title}</span>
            {#if p.description}<span class="description one-line">{p.description}</span>{/if}
          </span>
          <span class="mark">{#if p.active}<Icon name="check" />{/if}</span>
        </button>
      {/each}
    </div>
    {#if links.length}
      <div class="links">
        {#each links as l (l.title)}
          <button type="button" class="link" onclick={() => follow(l)}>
            <Icon name={l.icon} />
            <span class="one-line">{l.title}</span>
          </button>
        {/each}
      </div>
    {/if}
  </div>
{/if}

<style>
  .list {
    position: fixed;
    z-index: 20;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 6px;
    overflow-y: auto;
    border: 1px solid var(--control);
    border-radius: var(--r-lg);
    background: var(--surface-2);
    box-shadow: var(--shadow-pop);
    animation: wl-expand var(--t-in) var(--ease-enter);
  }
  .item,
  .link {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    min-width: 0;
    height: 42px;
    padding: 0 10px 0 8px;
    border-radius: var(--r-md);
    color: var(--text);
    transition: background-color var(--t-color) linear;
  }
  .with-description { height: 50px; }
  .item:hover,
  .link:hover { background: color-mix(in srgb, var(--text) 10%, transparent); }
  .text { display: flex; flex-direction: column; flex: 1; min-width: 0; }
  .title { font-size: var(--fs-base); line-height: var(--lh-tight); }
  [aria-checked='true'] .title { font-weight: var(--fw-bold); }
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-tight); }
  .mark { display: grid; place-items: center; width: 16px; flex: none; }
  .links { margin-top: 4px; padding-top: 4px; border-top: 1px solid var(--line); }
  .link { padding-inline-start: 14px; font-size: var(--fs-md); }
</style>
