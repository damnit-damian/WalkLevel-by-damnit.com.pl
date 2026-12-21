// Behaviour checks with the mock core (run by tests-ui/check-views.ts after the view checks):
// the friends panel header (collapse button in place on both sides, initials for hidden levels)
// and collapsed strip on both sides, controls after a failed command,
// threshold fields, "add a person with an online account", the report description length,
// hiding a session online, the achievement date format, text from other users shown literally,
// the focus ring only from Tab navigation, "My profile" in the friends panel footer menu, the
// Settings > Language title, list and collapse, the warning under a hotkey that types a character
// or on the key of another hotkey or of a game profile, the main screen layout kept when the mode
// changes, and the update banner.
import type { Browser, Page } from 'playwright-core';
import fs from 'node:fs';
import { glyphSvg, textSvg } from '../src/lib/ui/badge-glyphs.ts';
import { formatMessage, parseMessage } from '../src/lib/message-format.ts';

export interface Result {
  name: string;
  problems: string[];
}

// Polish texts (the mock core starts in Polish): locales/pl/<namespace>.json
const polish = (key: string): string => {
  const file = new URL(`../locales/pl/${key.slice(0, key.indexOf('.'))}.json`, import.meta.url);
  const text = (JSON.parse(fs.readFileSync(file, 'utf8')) as Record<string, unknown>)[key];
  if (typeof text !== 'string') throw new Error(`No text ${key}`);
  return text;
};
const text = (key: string, vars: Record<string, string> = {}) =>
  polish(key).replace(/\{([a-z_0-9]+)\}/g, (all, name: string) => vars[name] ?? all);
/** Polish text with ICU plural and select (only 1 is "one", enough for these tests). */
const icu = (key: string, vars: Record<string, string> = {}) =>
  formatMessage(parseMessage(polish(key)), vars, {
    plural: (value) => ({ category: Number(value) === 1 ? 'one' : 'other', value: Number(value) }),
    number: String,
  });
const spaces = (s: string | null) => (s ?? '').replace(/\s+/g, ' ').trim();

async function open(page: Page, address: string, query: string) {
  await page.goto(`${address}?${query}`);
  await page.waitForFunction(() => document.documentElement.dataset.ready === '1');
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(300);
}

/** Collapse button and the panel edge next to the main column, for both panel states. */
async function headerLayout(page: Page) {
  return page.evaluate(() => {
    const panel = document.querySelector<HTMLElement>('.panel-slot .panel')!;
    const r = panel.getBoundingClientRect();
    const right = document.querySelector('.layout')!.getAttribute('data-panel-side') === 'right';
    const box = (sel: string) => panel.querySelector(sel)?.getBoundingClientRect() ?? null;
    const collapse = box('.collapse')!;
    const icon = panel.querySelector('.collapse .icon-glyph');
    return {
      right,
      narrow: panel.classList.contains('waski'),
      // distance of the collapse button from the panel edge next to the main column
      fromColumn: right ? collapse.left - r.left : r.right - collapse.right,
      collapse: collapse.left,
      title: box('.heading')?.left ?? null,
      plus: box('.icons .ib:not(.collapse)')?.left ?? null,
      mirrored: icon ? getComputedStyle(icon).transform.startsWith('matrix(-1') : false,
    };
  });
}

async function panelHeader(browser: Browser, address: string): Promise<Result[]> {
  const out: Result[] = [];
  const page = await browser.newPage({ viewport: { width: 1000, height: 800 } });
  try {
    for (const side of ['right', 'left'] as const) {
      const problems: string[] = [];
      await open(page, address, `screen=main&panel=full&side=${side}`);
      const full = await headerLayout(page);
      // hidden level and invitations: the initial of the nickname, as in the collapsed strip
      const initials = await page.evaluate(() => {
        const panel = document.querySelector('.panel-slot .panel')!;
        const row = [...panel.querySelectorAll('.row')].find((r) => r.querySelector('.nick')?.textContent === 'ela_spaceruje');
        return {
          row: row?.querySelector('.initial-avatar')?.textContent ?? null,
          invitation: panel.querySelector('.invitation .initial-avatar')?.textContent ?? null,
        };
      });
      if (initials.row !== 'E') problems.push(`full panel, hidden level: initial "${initials.row}" instead of "E"`);
      if (initials.invitation !== 'E') problems.push(`invitation: initial "${initials.invitation}" instead of "E"`);
      await open(page, address, `screen=main&panel=narrow&side=${side}`);
      const strip = await headerLayout(page);
      if (full.right !== (side === 'right')) problems.push(`the panel is not on the ${side}`);
      if (Math.abs(full.fromColumn - strip.fromColumn) > 1) {
        problems.push(`the collapse button moves when collapsing: ${full.fromColumn.toFixed(1)} px -> ${strip.fromColumn.toFixed(1)} px from the column`);
      }
      if (full.title === null || full.plus === null) problems.push('no title or plus in the header');
      else if (side === 'right' && !(full.collapse < full.title && full.title < full.plus)) {
        problems.push('on the right: expected layout [collapse] title … [+]');
      } else if (side === 'left' && !(full.title < full.plus && full.plus < full.collapse)) {
        problems.push('on the left: expected layout title … [+] [collapse]');
      }
      if (full.mirrored !== (side === 'right') || strip.mirrored !== (side === 'right')) {
        problems.push(`collapse icon ${side === 'right' ? 'not mirrored on the right' : 'mirrored on the left'}`);
      }
      out.push({ name: `interactions-panel-header-${side}`, problems });
    }
  } finally {
    await page.close();
  }
  return out;
}

async function collapsedStrip(browser: Browser, address: string): Promise<Result[]> {
  const out: Result[] = [];
  const page = await browser.newPage({ viewport: { width: 1000, height: 800 } });
  try {
    for (const side of ['right', 'left'] as const) {
      const problems: string[] = [];
      await open(page, address, `screen=main&panel=narrow&side=${side}`);
      const strip = await page.evaluate(() => {
        const panel = document.querySelector('.panel-slot .panel.narrow')!;
        const rows = [...panel.querySelectorAll<HTMLElement>('.row')];
        return {
          count: panel.querySelector('.walking-count')?.textContent?.trim() ?? null,
          rows: rows.map((r) => ({
            walking: r.dataset.walking === '1',
            dot: !!r.querySelector('.status-dot'),
            initial: r.querySelector('.initial-avatar')?.textContent ?? null,
            title: r.getAttribute('title'),
          })),
        };
      });
      const walking = strip.rows.filter((r) => r.walking).length;
      if (!walking) problems.push('nobody is walking in the mock');
      if (strip.count !== String(walking)) problems.push(`counter "${strip.count}" instead of ${walking}`);
      for (const r of strip.rows) if (r.dot !== r.walking) problems.push(`status dot does not match "walking now": ${r.title}`);
      const ola = strip.rows.find((r) => r.title?.startsWith('OlaBiega'));
      const expectedOla = `${text('panel.bar-walking', { nickname: 'OlaBiega' })} · ${text('panel.game', { game: 'World of Warcraft', kmh: '3,4' })}`;
      if (spaces(ola?.title ?? null) !== spaces(expectedOla)) problems.push(`tooltip "${ola?.title}" instead of "${expectedOla}"`);
      const ela = strip.rows.find((r) => r.title?.startsWith('ela_spaceruje'));
      if (ela?.initial !== 'E') problems.push(`initial with a hidden level: "${ela?.initial}" instead of "E"`);
      if (!/^ela_spaceruje · w tym tygodniu 9 100 kroków$/.test(spaces(ela?.title ?? null))) problems.push(`tooltip "${ela?.title}"`);
      const kuba = strip.rows.find((r) => r.title?.startsWith('KubaWędrowiec'));
      if (kuba?.initial !== 'K' || !kuba.dot) problems.push('walking with a hidden level: initial and dot');

      await open(page, address, `screen=main&scenario=panel-narrow-nobody&side=${side}`);
      const nobody = await page.evaluate(() => ({
        count: !!document.querySelector('.panel-slot .walking-count'),
        dots: document.querySelectorAll('.panel-slot .status-dot').length,
      }));
      if (nobody.count || nobody.dots) problems.push('nobody is walking, yet the counter or dots are shown');
      out.push({ name: `interactions-panel-strip-${side}`, problems });
    }
  } finally {
    await page.close();
  }
  return out;
}

/** A switch and a segmented control go back when their command fails. */
async function failedCommand(browser: Browser, address: string): Promise<Result> {
  const problems: string[] = [];
  const page = await browser.newPage({ viewport: { width: 740, height: 900 } });
  try {
    await open(page, address, 'screen=online&tab=me&fail=account_set_upload,account_set_visibility');
    const upload = page.getByRole('switch', { name: text('my-account.results.upload') });
    const before = await upload.getAttribute('aria-checked');
    await upload.click();
    await page.waitForTimeout(500);
    const after = await upload.getAttribute('aria-checked');
    if (after !== before) problems.push(`"${text('my-account.results.upload')}" after the error: ${after} instead of ${before}`);

    const onlyMe = page.getByRole('radio', { name: text('my-account.visibility.me') }).first();
    const was = await onlyMe.getAttribute('aria-checked');
    await onlyMe.click();
    await page.waitForTimeout(500);
    if ((await onlyMe.getAttribute('aria-checked')) !== was) problems.push('the "Who sees" segment stays switched after the error');
  } catch (e) {
    problems.push(String(e));
  } finally {
    await page.close();
  }
  return { name: 'interactions-failed-command', problems };
}

/** Threshold fields: limits that the core keeps, and the stored value back after a failure. */
async function thresholds(browser: Browser, address: string): Promise<Result> {
  const problems: string[] = [];
  const page = await browser.newPage({ viewport: { width: 740, height: 900 } });
  const field = (name: string) => page.getByRole('textbox', { name: text('field.type', { name }) });
  const walk = text('settings.walking.walk-from');
  const run = text('settings.walking.run-from');
  /** Types like a person: the field selects its number a frame after it gets focus. */
  const type = async (name: string, value: string) => {
    await field(name).click();
    await page.waitForTimeout(100);
    await page.keyboard.type(value);
    await page.keyboard.press('Enter');
  };
  /** Field value once it shows `expected` (or the last value after 2 s). */
  const settled = async (name: string, expected: string) => {
    let value = '';
    for (let waited = 0; waited <= 2000; waited += 100) {
      value = spaces(await field(name).inputValue());
      if (value === expected) break;
      await page.waitForTimeout(100);
    }
    return value;
  };
  try {
    await open(page, address, 'screen=settings&scenario=settings-treadmill');
    await type(walk, '99');
    const top = await settled(walk, '11,2 km/h');
    if (top !== '11,2 km/h') problems.push(`"${walk}" after typing 99: ${top} instead of 11,2 km/h`);
    await type(run, '0,1');
    const bottom = await settled(run, '0,8 km/h');
    if (bottom !== '0,8 km/h') problems.push(`"${run}" after typing 0,1: ${bottom} instead of 0,8 km/h`);

    await open(page, address, 'screen=settings&scenario=settings-treadmill&fail=thresholds_set');
    const stored = spaces(await field(walk).inputValue());
    await page.getByRole('button', { name: text('field.more', { name: walk }) }).click();
    if (spaces(await field(walk).inputValue()) === stored) problems.push(`"${walk}": clicking "+" changed nothing`);
    const shown = await settled(walk, stored);
    if (shown !== stored) problems.push(`"${walk}" after a failed save: ${shown} instead of ${stored}`);
  } catch (e) {
    problems.push(String(e));
  } finally {
    await page.close();
  }
  return { name: 'interactions-thresholds', problems };
}

/** Settings > "Add a person with an online account" signs in a new person. */
async function newPersonWithAccount(browser: Browser, address: string): Promise<Result> {
  const problems: string[] = [];
  const page = await browser.newPage({ viewport: { width: 740, height: 900 } });
  try {
    await open(page, address, 'screen=settings&scenario=settings-signed-out');
    await page.getByRole('button', { name: text('settings.people.add-with-account') }).click();
    await page.waitForTimeout(400);
    const screen = await page.evaluate(() => document.querySelector('.screen[data-state="active"]')?.getAttribute('data-screen'));
    if (screen !== 'account') problems.push(`screen ${screen} instead of account`);
    const shown = await page.locator('[data-screen="account"]').getByText(text('account.new-person-about')).count();
    if (!shown) problems.push(`no "${text('account.new-person-about')}" (sign-in for the chosen person instead of a new one)`);
  } catch (e) {
    problems.push(String(e));
  } finally {
    await page.close();
  }
  return { name: 'interactions-new-person-with-account', problems };
}

/** The report description counts characters like the core (an emoji is one character). */
async function reportLength(browser: Browser, address: string): Promise<Result> {
  const problems: string[] = [];
  const page = await browser.newPage({ viewport: { width: 740, height: 900 } });
  try {
    await open(page, address, 'screen=report');
    await page.locator('[data-screen="report"] textarea').fill('😀😀😀😀');
    await page.getByRole('button', { name: text('report.send') }).click();
    await page.waitForTimeout(300);
    const error = await page.locator('[data-screen="report"] .error[role="alert"]').first().textContent().catch(() => null);
    if (!error?.trim()) problems.push('description of 4 emoji: no "too short" error under the field');
  } catch (e) {
    problems.push(String(e));
  } finally {
    await page.close();
  }
  return { name: 'interactions-report-length', problems };
}

/** History: the eye hides a session online and a second click shows it again. */
async function hideOnline(browser: Browser, address: string): Promise<Result> {
  const problems: string[] = [];
  const page = await browser.newPage({ viewport: { width: 740, height: 900 } });
  try {
    await open(page, address, 'screen=history');
    // the default range is this week, which has no sessions yet on a Monday
    await page.locator('[data-screen="history"]').getByRole('radio', { name: text('history.range.all'), exact: true }).click();
    const eye = page.locator('[data-screen="history"] .eye').first();
    const hidden = async () => (await eye.getAttribute('class'))?.includes('hidden') ?? false;
    const start = await hidden();
    await eye.click();
    await page.waitForTimeout(300);
    if ((await hidden()) === start) problems.push('the first click on the eye did not change the session');
    await eye.click();
    await page.waitForTimeout(300);
    if ((await hidden()) !== start) problems.push('the second click on the eye did not undo the change');
  } catch (e) {
    problems.push(String(e));
  } finally {
    await page.close();
  }
  return { name: 'interactions-hide-online', problems };
}

/** Achievement dates older than 30 days: DD.MM.YYYY with a leading zero. */
async function achievementDates(browser: Browser, address: string): Promise<Result> {
  const problems: string[] = [];
  const page = await browser.newPage({ viewport: { width: 740, height: 900 } });
  try {
    await open(page, address, 'screen=achievements');
    const body = await page.locator('[data-screen="achievements"]').innerText();
    const bad = body.match(/(?<![\d.])\d\.\d{1,2}\.\d{4}/g);
    if (bad) problems.push(`dates without a leading zero: ${[...new Set(bad)].slice(0, 5).join(', ')}`);
  } finally {
    await page.close();
  }
  return { name: 'interactions-achievement-date', problems };
}

/** Badge glyphs go into {@html}: text is escaped and the wreath takes digits only. */
function badgeGlyphs(): Result {
  const problems: string[] = [];
  const text = textSvg(`<b>&"'`, 1);
  if (!text.includes('>&lt;b&gt;&amp;&quot;&#39;</text>')) problems.push(`text not escaped: ${text}`);
  if (!glyphSvg('wieniec42').includes('>42</text>')) problems.push('wieniec42 without the number');
  for (const name of ['wieniec<img src=x onerror=alert(1)>', 'wieniec4a', 'wieniec', 'wieniec 1']) {
    if (glyphSvg(name) !== '') problems.push(`glyph "${name}" is not empty`);
  }
  return { name: 'interactions-badge-glyph', problems };
}

/** Description and game name from another user (mock scenario text-html) stay plain text. */
async function htmlFromOthers(browser: Browser, address: string): Promise<Result> {
  const html = '<b>x</b><img src=x onerror=alert(1)>';
  const problems: string[] = [];
  const page = await browser.newPage({ viewport: { width: 1000, height: 800 } });
  await page.addInitScript(() => {
    const w = window as unknown as { alerts: number };
    w.alerts = 0;
    window.alert = () => void w.alerts++;
  });
  /** Elements or calls that the text would produce if it were parsed as HTML. */
  const injected = async (where: string) => {
    await page.waitForTimeout(300);
    const r = await page.evaluate(() => ({
      alerts: (window as unknown as { alerts: number }).alerts,
      img: document.querySelectorAll('img[src="x"], [onerror]').length,
      b: [...document.querySelectorAll('b')].filter((b) => b.textContent === 'x').length,
    }));
    if (r.alerts) problems.push(`${where}: alert called ${r.alerts} time(s)`);
    if (r.img) problems.push(`${where}: the DOM has an <img> from the text`);
    if (r.b) problems.push(`${where}: the DOM has a <b> from the text`);
  };
  /** Literal text of an element: whole string, no child elements, optionally the same title. */
  const literal = async (where: string, selector: string, title = false) => {
    const el = await page.evaluate((sel) => {
      const e = document.querySelector(sel);
      return e && { text: e.textContent, children: e.childElementCount, title: e.getAttribute('title') };
    }, selector);
    if (!el) problems.push(`${where}: no element ${selector}`);
    else {
      if (el.text !== html) problems.push(`${where}: text "${el.text}"`);
      if (el.children) problems.push(`${where}: the text has child elements`);
      if (title && el.title !== html) problems.push(`${where}: title "${el.title}"`);
    }
  };
  const rowTitle = async (where: string, id: string) => {
    const row = await page.evaluate((i) => {
      const r = document.querySelector(`.panel-slot .row[data-id="${i}"]`);
      return r && { title: r.getAttribute('title') ?? '', label: r.getAttribute('aria-label') };
    }, id);
    if (!row?.title.includes(html)) problems.push(`${where}: tooltip "${row?.title}" without the whole text`);
    return row;
  };
  try {
    await open(page, address, 'screen=main&scenario=text-html&panel=full');
    await literal('full panel, game', '.panel-slot .row[data-id="u-html"] .game', true);
    await literal('full panel, description', '.panel-slot .row[data-id="u-html-opis"] .about');
    await rowTitle('full panel', 'u-html');
    await injected('full panel');

    await open(page, address, 'screen=main&scenario=text-html&panel=narrow');
    const strip = await rowTitle('strip', 'u-html');
    if (!strip?.label?.includes(html)) problems.push(`strip: label "${strip?.label}" without the whole text`);
    await injected('strip');

    await open(page, address, 'screen=onlinePerson&scenario=text-html');
    await literal('person profile, description', '[data-screen="onlinePerson"] .friend-about');
    await literal('games breakdown', '[data-screen="onlinePerson"] .games .game .name', true);
    await injected('person profile');
  } catch (e) {
    problems.push(String(e));
  } finally {
    await page.close();
  }
  return { name: 'interactions-html-text', problems };
}

/**
 * Focus ring only from Tab navigation: none after a click, also when a global key (F8) follows
 * or a script moves focus, and one after Tab.
 */
async function focusRing(browser: Browser, address: string): Promise<Result> {
  const problems: string[] = [];
  const page = await browser.newPage({ viewport: { width: 1000, height: 800 } });
  /** Ring drawn around the focused element, or why it cannot be judged. */
  const ring = () =>
    page.evaluate(() => {
      const el = document.activeElement as HTMLElement | null;
      if (!el || el === document.body) return { focused: null, ring: false };
      const s = getComputedStyle(el);
      return {
        focused: el.className,
        ring: (s.outlineStyle !== 'none' && parseFloat(s.outlineWidth) > 0) || s.boxShadow !== 'none',
      };
    });
  const afterClick = async (what: string, selector: string) => {
    await page.locator(selector).first().click();
    await page.waitForTimeout(200);
    await page.keyboard.press('F8');
    const r = await ring();
    if (!r.focused) problems.push(`${what}: nothing has focus after the click`);
    else if (r.ring) problems.push(`${what}: focus ring after the click and F8`);
  };
  try {
    await open(page, address, 'screen=main&panel=full');
    await afterClick('friend row', '.panel-slot .row');
    await page.evaluate(() => document.querySelector<HTMLElement>('.panel-slot .ib')?.focus());
    if ((await ring()).ring) problems.push('ring after focus() from a script');
    await afterClick('"Remove from friends"', `[data-screen="onlinePerson"] button:has-text("${text('friends.remove')}")`);
    await afterClick('panel footer', '.panel-slot .panel-footer .status');
    await page.keyboard.press('Escape');
    await page.locator('.panel-slot .row').first().click();
    await page.keyboard.press('Tab');
    const tab = await ring();
    if (!tab.focused) problems.push('nothing has focus after Tab');
    else if (!tab.ring) problems.push(`no focus ring after Tab (${tab.focused})`);
    await page.mouse.down();
    await page.mouse.up();
    if ((await ring()).ring) problems.push('the ring stays after a mouse click following Tab');
  } catch (e) {
    problems.push(String(e));
  } finally {
    await page.close();
  }
  return { name: 'interactions-focus-ring', problems };
}

/** Friends panel footer menu: "My profile" on top opens my own profile as others see it. */
async function footerMyProfile(browser: Browser, address: string): Promise<Result> {
  const problems: string[] = [];
  const page = await browser.newPage({ viewport: { width: 1000, height: 800 } });
  try {
    await open(page, address, 'screen=main&panel=full');
    await page.locator('.panel-slot .panel-footer .status').click();
    const menu = page.locator('.panel-slot .panel-footer [role="menu"]');
    await menu.waitFor();
    const first = spaces(await menu.locator('[role^="menuitem"]').first().locator('.title').textContent());
    if (first !== text('panel.my-profile')) problems.push(`first footer menu item "${first}" instead of "${text('panel.my-profile')}"`);
    await menu.getByRole('menuitem', { name: text('panel.my-profile') }).click();
    await page.waitForTimeout(400);
    const shown = await page.evaluate(() => ({
      screen: document.querySelector('.screen[data-state="active"]')?.getAttribute('data-screen') ?? null,
      menu: !!document.querySelector('.panel-slot .panel-footer [role="menu"]'),
    }));
    if (shown.screen !== 'onlinePerson') problems.push(`screen ${shown.screen} instead of onlinePerson`);
    if (shown.menu) problems.push('the footer menu stays open after choosing "My profile"');
    const own = await page.locator('[data-screen="onlinePerson"]').getByText(text('online-profile.my-about')).count();
    if (!own) problems.push(`no "${text('online-profile.my-about')}": the opened profile is not mine`);
  } catch (e) {
    problems.push(String(e));
  } finally {
    await page.close();
  }
  return { name: 'interactions-footer-my-profile', problems };
}

/**
 * Settings > Language: the title keeps the English word in every other language, the list shows
 * each language in its own name; expanding and collapsing any category leaves all of them shown.
 */
async function languageCategory(browser: Browser, address: string): Promise<Result> {
  const problems: string[] = [];
  const manifest = JSON.parse(fs.readFileSync(new URL('../locales/languages.json', import.meta.url), 'utf8')) as {
    languages: { code: string; name: string }[];
  };
  const own = new Map(manifest.languages.map((l) => [l.code, l.name]));
  const titles = () =>
    page.evaluate(() =>
      [...document.querySelectorAll('[data-screen="settings"] .accordion')].map((a) => {
        const r = a.getBoundingClientRect();
        const shown = a.checkVisibility({ opacityProperty: true, visibilityProperty: true }) && r.height > 0;
        return { title: a.querySelector('.title')?.textContent ?? '', shown, transform: getComputedStyle(a).transform };
      }),
    );
  let page = await browser.newPage({ viewport: { width: 740, height: 900 } });
  try {
    for (const [code, expected] of [['pl', `${polish('language.category.name')} · Language`], ['en', 'Language']]) {
      await open(page, address, `screen=settings&open=language&lang=${code}`);
      const title = (await titles())[5]?.title;
      if (title !== expected) problems.push(`${code}: language category "${title}", expected "${expected}"`);
      const rows = await page.locator('[data-screen="settings"] li[lang]').evaluateAll((li) =>
        li.map((l) => [l.getAttribute('lang') ?? '', l.querySelector('.title')?.textContent?.trim() ?? '']),
      );
      for (const [lang, name] of rows) {
        if (own.has(lang) && own.get(lang) !== name) problems.push(`${code}: language ${lang} listed as "${name}", not "${own.get(lang)}"`);
      }
    }
    for (const width of [740, 420]) {
      await page.close();
      page = await browser.newPage({ viewport: { width, height: 700 } });
      await open(page, address, 'screen=settings&open=');
      const count = (await titles()).length;
      for (let i = 0; i < count; i++) {
        const header = page.locator('[data-screen="settings"] .accordion > .header').nth(i);
        await header.click();
        await page.waitForTimeout(300);
        await header.click();
        await page.waitForTimeout(300);
        const after = await titles();
        const missing = after.filter((a) => !a.shown || a.transform !== 'none').map((a) => a.title);
        if (after.length !== count || missing.length) {
          problems.push(`${width} px, after expanding and collapsing category ${i + 1}: ${after.length}/${count} categories, not shown: ${missing.join(', ')}`);
        }
      }
    }
  } catch (e) {
    problems.push(String(e));
  } finally {
    await page.close();
  }
  return { name: 'interactions-language-category', problems };
}

/**
 * Settings > Games and controls: a toggle, faster or slower key that types a character shows a
 * warning under its button while it is set (saved one, and right after choosing one).
 */
async function typingHotkey(browser: Browser, address: string): Promise<Result> {
  const problems: string[] = [];
  const page = await browser.newPage({ viewport: { width: 740, height: 900 } });
  const warnings = () => page.locator('[data-screen="settings"] .warning > span:last-child').allTextContents().then((all) => all.map(spaces));
  const role = text('settings.toggle.role');
  const toggle = (key: string) => page.getByRole('button', { name: text('key.aria', { role, key }) });
  try {
    // saved "]" that types "ś" in another layout (the tester's case) and slower key "-"
    await open(page, address, 'screen=settings&scenario=settings-key-types');
    const toggleWarning = `${text('key.types-char-other-layout', { char: ']', other_char: 'ś' })} ${text('key.types-toggle')}`;
    const slowerWarning = text('key.button', {
      role: text('settings.pace.slower'),
      key: `${text('key.types-char', { char: '-' })} ${text('key.types-speed')}`,
    });
    const saved = await warnings();
    if (!saved.includes(toggleWarning)) problems.push(`no warning at the toggle key "]": ${JSON.stringify(saved)}`);
    if (!saved.includes(slowerWarning)) problems.push(`no warning at the slower key "-": ${JSON.stringify(saved)}`);
    if (saved.length !== 2) problems.push(`${saved.length} warnings instead of 2 (faster F7 does not type a character)`);

    // F8: no warning; choosing "]" shows it, choosing F9 hides it again
    await open(page, address, 'screen=settings&scenario=settings');
    if ((await warnings()).length) problems.push(`warning at F8: ${JSON.stringify(await warnings())}`);
    await toggle('F8').click();
    await page.keyboard.press('BracketRight');
    await page.waitForTimeout(300);
    const chosen = await warnings();
    const expected = `${text('key.types-char', { char: ']' })} ${text('key.types-toggle')}`;
    if (!chosen.includes(expected)) problems.push(`no warning after choosing "]": ${JSON.stringify(chosen)}`);
    await toggle(']').click();
    await page.keyboard.press('F9');
    await page.waitForTimeout(300);
    if ((await warnings()).length) problems.push(`the warning stays after choosing F9: ${JSON.stringify(await warnings())}`);
    // Ctrl+] does not type
    await toggle('F9').click();
    await page.keyboard.press('Control+BracketRight');
    await page.waitForTimeout(300);
    if ((await warnings()).length) problems.push(`warning at Ctrl+]: ${JSON.stringify(await warnings())}`);
  } catch (e) {
    problems.push(String(e));
  } finally {
    await page.close();
  }
  return { name: 'interactions-hotkey-types-character', problems };
}

/**
 * Settings > Games and controls: a toggle, faster or slower key on the walk or run key of a game
 * profile (also of another person) shows a warning that names the profile, in one block with the
 * typing warning when both apply.
 */
async function sharedHotkey(browser: Browser, address: string): Promise<Result> {
  const problems: string[] = [];
  const page = await browser.newPage({ viewport: { width: 740, height: 900 } });
  const blocks = () => page.locator('[data-screen="settings"] .warning').count();
  const lines = () => page.locator('[data-screen="settings"] .warning .text').allTextContents().then((all) => all.map(spaces));
  const role = text('settings.toggle.role');
  const toggle = (key: string) => page.getByRole('button', { name: text('key.aria', { role, key }) });
  const effect = text('key.collides-effect');
  const skyrimRun = `${icu('key.collides-run', { count: '1', profiles: text('key.collides-profile', { profile: 'Skyrim' }) })} ${effect}`;
  try {
    // toggle "E": run key in "Skyrim" and it types "e"; slower on the walk key of Ola's "Minecraft"
    await open(page, address, 'screen=settings&scenario=settings-key-conflict');
    const minecraftWalk = icu('key.collides-walk', {
      count: '1',
      profiles: text('key.collides-profile-person', { profile: 'Minecraft', person: 'Ola' }),
    });
    const slower = text('key.button', { role: text('settings.pace.slower'), key: `${minecraftWalk} ${effect}` });
    const typing = `${text('key.types-char', { char: 'e' })} ${text('key.types-toggle')}`;
    const saved = await lines();
    if (JSON.stringify(saved) !== JSON.stringify([typing, skyrimRun, slower])) {
      problems.push(`warnings at "E" and "Up arrow": ${JSON.stringify(saved)}`);
    }
    if ((await blocks()) !== 2) problems.push(`${await blocks()} warning blocks instead of 2 (one per key)`);

    // F8: nothing; choosing "E" names "Skyrim", choosing F9 clears it
    await open(page, address, 'screen=settings&scenario=settings');
    await toggle('F8').click();
    await page.keyboard.press('KeyE');
    await page.waitForTimeout(300);
    const chosen = await lines();
    if (!chosen.includes(skyrimRun)) problems.push(`no warning about "Skyrim" after choosing "E": ${JSON.stringify(chosen)}`);
    await toggle('E').click();
    await page.keyboard.press('F9');
    await page.waitForTimeout(300);
    if ((await lines()).length) problems.push(`the warning stays after choosing F9: ${JSON.stringify(await lines())}`);
  } catch (e) {
    problems.push(String(e));
  } finally {
    await page.close();
  }
  return { name: 'interactions-hotkey-on-profile-key', problems };
}

/**
 * Main screen (docs/design.md 9.2, 11.2): choosing another mode tile (Training has the level bar
 * and Stop instead of the zone chips) moves nothing - every card keeps its place and height - in
 * the narrowest window, in Polish, in the long pseudo-language and with large text.
 */
async function modeSwitchKeepsLayout(browser: Browser, address: string): Promise<Result> {
  const problems: string[] = [];
  const page = await browser.newPage({ viewport: { width: 420, height: 900 } });
  // places in the column (clicking a tile may scroll it)
  const layout = () =>
    page.evaluate(() => {
      const column = document.querySelector('[data-screen="main"] .content')!;
      const top = column.getBoundingClientRect().top;
      return [...column.children].map((card) => {
        const r = card.getBoundingClientRect();
        return `${Math.round(r.top - top)}+${Math.round(r.height)}`;
      }).join(' ');
    });
  try {
    for (const extra of ['', '&lang=en-XA', '&text=large', '&scenario=long']) {
      await open(page, address, `screen=main&enabled=1&mode=keyboard${extra}`);
      const start = await layout();
      const tiles = page.locator('[data-screen="main"] [role="radiogroup"] [role="radio"]');
      for (const i of [3, 1, 2, 3, 0]) {
        await tiles.nth(i).click();
        await page.waitForTimeout(250);
        if ((await tiles.nth(i).getAttribute('aria-checked')) !== 'true') problems.push(`${extra || 'pl'}: tile ${i + 1} was not selected`);
        const now = await layout();
        if (now !== start) problems.push(`${extra || 'pl'}, mode ${i + 1}: cards ${now} instead of ${start}`);
      }
    }
  } catch (e) {
    problems.push(String(e));
  } finally {
    await page.close();
  }
  return { name: 'interactions-mode-switch-no-jump', problems };
}

/**
 * Update banner (docs/design.md 9.2): only when a newer version is out, its button starts the
 * update (the mock core refuses, so the error shows), and it is blocked during the download.
 */
async function updateBanner(browser: Browser, address: string): Promise<Result> {
  const problems: string[] = [];
  const page = await browser.newPage({ viewport: { width: 420, height: 900 } });
  const title = page.getByText(text('main.update.title'), { exact: true });
  const button = page.getByRole('button', { name: text('main.update.action'), exact: true });
  try {
    await open(page, address, 'screen=main&scenario=default');
    if (await title.count()) problems.push('the banner shows without a newer version');

    await open(page, address, 'screen=main&scenario=update');
    if (!(await title.isVisible())) problems.push('no banner although a newer version is out');
    await button.click();
    await page.waitForTimeout(500);
    if (!(await page.getByText(text('main.bar.update-unavailable')).count())) problems.push('the button did not start the update');

    await open(page, address, 'screen=main&scenario=update-downloading');
    if (!(await button.isDisabled())) problems.push('the button is active during the download');
    const progress = text('update.downloading', { new_version: '0.7.0', percent: '45' });
    if (!(await page.getByText(progress).isVisible())) problems.push(`no progress "${progress}"`);
  } catch (e) {
    problems.push(String(e));
  } finally {
    await page.close();
  }
  return { name: 'interactions-update-banner', problems };
}

export async function checkInteractions(browser: Browser, address: string): Promise<Result[]> {
  return [
    ...(await panelHeader(browser, address)),
    ...(await collapsedStrip(browser, address)),
    await failedCommand(browser, address),
    await thresholds(browser, address),
    await newPersonWithAccount(browser, address),
    await reportLength(browser, address),
    await hideOnline(browser, address),
    await achievementDates(browser, address),
    badgeGlyphs(),
    await htmlFromOthers(browser, address),
    await focusRing(browser, address),
    await footerMyProfile(browser, address),
    await languageCategory(browser, address),
    await typingHotkey(browser, address),
    await sharedHotkey(browser, address),
    await modeSwitchKeepsLayout(browser, address),
    await updateBanner(browser, address),
  ];
}
