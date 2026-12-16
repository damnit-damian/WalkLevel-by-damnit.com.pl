// FLIP for height changes in Settings (docs/design.md 6.2): the DOM change happens at once and
// the elements under it slide down or up through a transform. The changing element and
// everything above it stay put, so the clicked control does not run away from the cursor.
import { tick } from 'svelte';

/** Siblings of `el` and of its ancestors that come after it, up to the page scroll container. */
function below(el: HTMLElement): HTMLElement[] {
  const result: HTMLElement[] = [];
  let w: HTMLElement | null = el;
  while (w?.parentElement && !w.parentElement.classList.contains('page-scroll')) {
    for (let s = w.nextElementSibling; s; s = s.nextElementSibling) if (s instanceof HTMLElement) result.push(s);
    w = w.parentElement;
  }
  return result;
}

/** Runs `change` (e.g. another mode on the control card) and smoothly moves what is under `el`. */
export async function flip(el: HTMLElement | undefined, change: () => unknown) {
  const list = el ? below(el) : [];
  const before = list.map((e) => e.getBoundingClientRect().top);
  change();
  await tick();
  if (!list.length || matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  const style = getComputedStyle(document.documentElement);
  const duration = parseFloat(style.getPropertyValue('--t-morph')) || 0;
  const easing = style.getPropertyValue('--ease-smooth').trim() || 'ease';
  list.forEach((e, i) => {
    const delta = before[i] - e.getBoundingClientRect().top;
    if (delta) e.animate([{ transform: `translateY(${delta}px)` }, { transform: 'none' }], { duration, easing });
  });
}
