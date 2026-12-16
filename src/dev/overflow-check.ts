// "Nothing sticks out" (docs/design.md 11.2): elements past the right edge or clipped by overflow
// without an ellipsis. Called by the test (tests-ui/check-views.ts) and available in the browser
// console as window.overflowing() with the mock core.

const describe = (el: Element) => {
  const cls = el.getAttribute('class')?.split(' ').find((k) => !k.startsWith('svelte-')) ?? '';
  return `${el.tagName.toLowerCase()}${cls ? '.' + cls : ''} "${(el.textContent ?? '').trim().slice(0, 30)}"`;
};

/** List of problems (empty = fine). `limit` - right edge in px (window width by default). */
export function overflowing(root: Element = document.body, limit = window.innerWidth + 0.5): string[] {
  const problems: string[] = [];
  for (const el of root.querySelectorAll('*')) {
    // skip hidden elements (inactive screens, display: none) and screen-reader-only ones
    if (!el.checkVisibility({ visibilityProperty: true }) || el.closest('.sr-only')) continue;
    const r = el.getBoundingClientRect();
    if (r.width === 0 && r.height === 0) continue;
    if (r.right > limit) problems.push(`outside the window: ${describe(el)} (${Math.round(r.right - limit)} px)`);
    if (!(el instanceof HTMLElement)) continue;
    const s = getComputedStyle(el);
    const clips = s.overflowX !== 'visible' && s.textOverflow !== 'ellipsis';
    if (clips && el.scrollWidth > el.clientWidth + 1) problems.push(`clipped: ${describe(el)} (${el.scrollWidth - el.clientWidth} px)`);
  }
  problems.push(...overlapping(root));
  return problems;
}

interface Line { el: Element; text: Text; l: number; t: number; r: number; b: number }

/** Visible part of a text line: the line box cut by every ancestor that clips its overflow. */
function clip(rect: DOMRect, el: Element, root: Element): Omit<Line, 'el' | 'text'> | null {
  let l = rect.left, t = rect.top, r = rect.right, b = rect.bottom;
  for (let a: Element | null = el; a && a !== root.parentElement; a = a.parentElement) {
    const s = getComputedStyle(a);
    if (s.overflowX === 'visible' && s.overflowY === 'visible') continue;
    const o = a.getBoundingClientRect();
    if (s.overflowX !== 'visible') { l = Math.max(l, o.left); r = Math.min(r, o.right); }
    if (s.overflowY !== 'visible') { t = Math.max(t, o.top); b = Math.min(b, o.bottom); }
  }
  return r - l > 1 && b - t > 1 ? { l, t, r, b } : null;
}

/** Text drawn over other text: lines of two different text nodes that cover each other. */
export function overlapping(root: Element = document.body): string[] {
  const lines: Line[] = [];
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  for (let n = walker.nextNode() as Text | null; n; n = walker.nextNode() as Text | null) {
    const el = n.parentElement;
    if (!el || !n.data.trim()) continue;
    if (!el.checkVisibility({ visibilityProperty: true, opacityProperty: true }) || el.closest('.sr-only')) continue;
    const range = document.createRange();
    range.selectNodeContents(n);
    for (const rect of range.getClientRects()) {
      const p = clip(rect, el, root);
      if (p) lines.push({ el, text: n, ...p });
    }
  }
  const problems = new Set<string>();
  for (let i = 0; i < lines.length; i++) {
    for (let j = i + 1; j < lines.length; j++) {
      const a = lines[i], b = lines[j];
      if (a.text === b.text) continue;
      // a line box spans the font's ascent and descent (taller with accents from a fallback
      // font), so neighbouring lines touch; only the middle halves drawn over each other count
      const ia = (a.b - a.t) / 4, ib = (b.b - b.t) / 4;
      const w = Math.min(a.r, b.r) - Math.max(a.l, b.l);
      const h = Math.min(a.b - ia, b.b - ib) - Math.max(a.t + ia, b.t + ib);
      if (w > 2 && h > 0) problems.add(`overlaps: ${describe(a.el)} and ${describe(b.el)}`);
    }
  }
  return [...problems];
}
