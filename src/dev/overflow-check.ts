// „Nic nie wystaje” (docs/design.md 11.2): elementy wychodzące poza prawą krawędź albo
// ucięte przez overflow bez wielokropka. Wołane przez test (tests-ui/check-views.ts) i dostępne
// w konsoli przeglądarki jako window.wystaje() w atrapie.

const opis = (el: Element) => {
  const klasa = el.getAttribute('class')?.split(' ').find((k) => !k.startsWith('svelte-')) ?? '';
  return `${el.tagName.toLowerCase()}${klasa ? '.' + klasa : ''} „${(el.textContent ?? '').trim().slice(0, 30)}”`;
};

/** Lista problemów (pusta = w porządku). `granica` - prawa krawędź w px (domyślnie szerokość okna). */
export function wystaje(korzen: Element = document.body, granica = window.innerWidth + 0.5): string[] {
  const wyniki: string[] = [];
  for (const el of korzen.querySelectorAll('*')) {
    // niewidoczne (nieaktywne ekrany, display: none) i tylko dla czytników ekranu - pomijamy
    if (!el.checkVisibility({ visibilityProperty: true }) || el.closest('.niewidoczne')) continue;
    const r = el.getBoundingClientRect();
    if (r.width === 0 && r.height === 0) continue;
    if (r.right > granica) wyniki.push(`poza oknem: ${opis(el)} (${Math.round(r.right - granica)} px)`);
    if (!(el instanceof HTMLElement)) continue;
    const s = getComputedStyle(el);
    const ucina = s.overflowX !== 'visible' && s.textOverflow !== 'ellipsis';
    if (ucina && el.scrollWidth > el.clientWidth + 1) wyniki.push(`ucięte: ${opis(el)} (${el.scrollWidth - el.clientWidth} px)`);
  }
  wyniki.push(...nachodzi(korzen));
  return wyniki;
}

interface Linia { el: Element; tekst: Text; l: number; t: number; r: number; b: number }

/** Visible part of a text line: the line box cut by every ancestor that clips its overflow. */
function przytnij(rect: DOMRect, el: Element, korzen: Element): Omit<Linia, 'el' | 'tekst'> | null {
  let l = rect.left, t = rect.top, r = rect.right, b = rect.bottom;
  for (let a: Element | null = el; a && a !== korzen.parentElement; a = a.parentElement) {
    const s = getComputedStyle(a);
    if (s.overflowX === 'visible' && s.overflowY === 'visible') continue;
    const o = a.getBoundingClientRect();
    if (s.overflowX !== 'visible') { l = Math.max(l, o.left); r = Math.min(r, o.right); }
    if (s.overflowY !== 'visible') { t = Math.max(t, o.top); b = Math.min(b, o.bottom); }
  }
  return r - l > 1 && b - t > 1 ? { l, t, r, b } : null;
}

/** Text drawn over other text: lines of two different text nodes that cover each other. */
export function nachodzi(korzen: Element = document.body): string[] {
  const linie: Linia[] = [];
  const chodzik = document.createTreeWalker(korzen, NodeFilter.SHOW_TEXT);
  for (let n = chodzik.nextNode() as Text | null; n; n = chodzik.nextNode() as Text | null) {
    const el = n.parentElement;
    if (!el || !n.data.trim()) continue;
    if (!el.checkVisibility({ visibilityProperty: true, opacityProperty: true }) || el.closest('.niewidoczne')) continue;
    const zakres = document.createRange();
    zakres.selectNodeContents(n);
    for (const rect of zakres.getClientRects()) {
      const p = przytnij(rect, el, korzen);
      if (p) linie.push({ el, tekst: n, ...p });
    }
  }
  const wyniki = new Set<string>();
  for (let i = 0; i < linie.length; i++) {
    for (let j = i + 1; j < linie.length; j++) {
      const a = linie[i], b = linie[j];
      if (a.tekst === b.tekst) continue;
      // a line box spans the font's ascent and descent (taller with accents from a fallback
      // font), so neighbouring lines touch; only the middle halves drawn over each other count
      const ia = (a.b - a.t) / 4, ib = (b.b - b.t) / 4;
      const w = Math.min(a.r, b.r) - Math.max(a.l, b.l);
      const h = Math.min(a.b - ia, b.b - ib) - Math.max(a.t + ia, b.t + ib);
      if (w > 2 && h > 0) wyniki.add(`nachodzi: ${opis(a.el)} i ${opis(b.el)}`);
    }
  }
  return [...wyniki];
}
