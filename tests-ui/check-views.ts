// "Nothing sticks out" test + screenshots (docs/design.md 11.2). Run: npm run test:ui
//   [--no-build] [--screen=history,settings|interactions] [--no-screenshots]
// Parts of the list can run at the same time: build once, then --no-build --screen=<part>.
// Builds the app (for production without the mock core, and with it into dist-mock/), serves it
// (vite preview) with the mock core and in the installed Microsoft Edge (playwright-core, no
// browser downloads) checks every screen x scenario x width x theme: no horizontal scrolling, no
// visible element outside the window or clipped without an ellipsis, no text over other text
// (window.overflowing from src/dev/overflow-check.ts), no console errors, the intended screen is
// active. At the end, behaviour after clicks (tests-ui/interactions.ts).
// Screenshots: docs/screenshots/<screen>-<scenario>-<width>-<theme>[-<language>][-large].png (the
// whole height of the screen content); in Polish every width and theme, in English and en-XA
// (also with large text) the narrowest window.
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { chromium, type Page } from 'playwright-core';
import { DEFAULT_WIDTHS, LARGE_TEXT, SCREENS, LANGUAGES, THEMES, WINDOWS, WIDTHS, HEIGHT } from './screens.ts';
import { buildMock, previewMock, productionBuildProblems } from './mock-build.ts';
import { checkInteractions } from './interactions.ts';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const screenshots = path.join(root, 'docs', 'screenshots');
const arg = (name: string) => process.argv.find((a) => a.startsWith(`--${name}`));
const onlyScreens = arg('screen=')?.split('=')[1].split(',');

// 1. text dictionary matches docs/texts.md
const texts = spawnSync(process.execPath, [path.join(root, 'tests-ui', 'texts.ts'), '--check'], { stdio: 'inherit' });
if (texts.status !== 0) process.exit(1);

// 2. build without the mock core (what the app ships), then with it (dist-mock/) and preview
if (!arg('no-build')) {
  const production = await productionBuildProblems();
  if (production.length) {
    console.log(`FAIL production build\n  ${production.join('\n  ')}`);
    process.exit(1);
  }
  await buildMock();
}
const server = await previewMock(4173);
const address = server.resolvedUrls!.local[0];

const failures: { name: string; problems: string[] }[] = [];
const seen = new Set<string>();
let checked = 0;
interface View {
  screen: string;
  scenario: string;
  width: number;
  theme: string;
  /** null - Polish (the mock's default language) */
  lang: string | null;
  /** large text (x1.15, Settings > Appearance) */
  large?: boolean;
}

function report(name: string, problems: string[]) {
  checked++;
  if (problems.length) {
    failures.push({ name, problems });
    console.log(`FAIL ${name}\n  ${problems.slice(0, 12).join('\n  ')}`);
  } else {
    console.log(`ok   ${name}`);
  }
}

/** One screen x scenario x width x theme (x language): nothing sticks out, no console errors. */
async function checkScreen(page: Page, consoleErrors: string[], v: View) {
  const { screen, scenario, width, theme, lang, large } = v;
  const name = `${screen}-${scenario.replace(/[@=]/g, '-')}-${width}-${theme}${lang ? `-${lang}` : ''}${large ? '-large' : ''}`;
  // "long@tab=ranking": scenario long plus the address parameter tab=ranking
  const [mockScenario, ...params] = scenario.split('@');
  const extra = [...params, ...(lang ? [`lang=${lang}`] : []), ...(large ? ['text=large'] : [])].map((p) => `&${p}`).join('');
  if (seen.has(name)) throw new Error(`tests-ui/screens.ts: ${name} is on the list more than once`);
  seen.add(name);
  await page.setViewportSize({ width, height: HEIGHT });
  await page.goto(`${address}?screen=${screen}&scenario=${mockScenario}&theme=${theme}${extra}`);
  await page.waitForFunction(
    (t) => document.documentElement.dataset.ready === '1' && document.documentElement.dataset.theme === t && typeof window.overflowing === 'function',
    theme,
  );
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(300); // navigation from the core (e.g. the wizard), ResizeObserver measurements

  const result = await page.evaluate((pageLang) => ({
    scroll: document.documentElement.scrollWidth - window.innerWidth,
    overflowing: window.overflowing(document.body),
    active: document.querySelector('.screen[data-state="active"]')?.getAttribute('data-screen') ?? '',
    lang: document.documentElement.lang === (pageLang ?? 'pl') ? '' : document.documentElement.lang,
  }), lang);
  report(name, [
    // a scenario that ends on another screen would check the wrong view
    ...(result.active !== screen ? [`active screen: ${result.active || 'none'} instead of ${screen}`] : []),
    ...(result.scroll > 0 ? [`horizontal page scroll: ${result.scroll} px`] : []),
    ...(result.lang ? [`document lang: ${result.lang}`] : []),
    ...result.overflowing,
    ...consoleErrors.map((k) => `console: ${k}`),
  ]);

  if (!arg('no-screenshots')) {
    // the whole content height: the window stretched to the height of the active screen's scroll column
    const full = await page.evaluate(() => {
      const e = document.querySelector('.screen[data-state="active"]');
      const p = e?.querySelector('.page-scroll');
      return p ? Math.ceil(p.getBoundingClientRect().top + p.scrollHeight) : 0;
    });
    if (full > HEIGHT) await page.setViewportSize({ width, height: Math.min(full, 6000) });
    await page.screenshot({ path: path.join(screenshots, `${name}.png`) });
  }
}

/** Collects console errors and page errors of one page into the returned array. */
function watchConsole(page: Page): string[] {
  const errors: string[] = [];
  page.on('console', (m) => m.type() === 'error' && errors.push(m.text()));
  page.on('pageerror', (e) => errors.push(String(e)));
  return errors;
}

const browser = await chromium.launch({ channel: 'msedge', headless: true });
fs.mkdirSync(screenshots, { recursive: true });

try {
  for (const theme of THEMES) {
    for (const width of WIDTHS) {
      const context = await browser.newContext({
        viewport: { width, height: HEIGHT },
        reducedMotion: 'reduce',
        colorScheme: theme === 'light' ? 'light' : 'dark',
        locale: 'pl-PL',
      });
      const page = await context.newPage();
      const consoleErrors = watchConsole(page);

      for (const { screen, scenarios, widths = DEFAULT_WIDTHS } of SCREENS) {
        if (onlyScreens && !onlyScreens.includes(screen)) continue;
        if (!widths.includes(width)) continue;
        for (const scenario of scenarios) {
          consoleErrors.length = 0;
          await checkScreen(page, consoleErrors, { screen, scenario, width, theme, lang: null });
        }
      }
      await context.close();
    }
  }

  // Other languages (docs/i18n.md): every screen and scenario in the narrowest window in English
  // and in the pseudo-language en-XA (texts ~40% longer, with accents) - nothing may stick out.
  // Last, the longest texts with large text (docs/design.md 7.2 p. 8).
  const runs = [...LANGUAGES.map((lang) => ({ lang, large: false })), { lang: LARGE_TEXT, large: true }];
  for (const { lang, large } of runs) {
    const theme = 'light';
    const context = await browser.newContext({ viewport: { width: 420, height: HEIGHT }, reducedMotion: 'reduce', colorScheme: 'light', locale: 'en-US' });
    const page = await context.newPage();
    const consoleErrors = watchConsole(page);
    const done = new Set<string>();
    for (const { screen, scenarios, widths = DEFAULT_WIDTHS } of SCREENS) {
      if (onlyScreens && !onlyScreens.includes(screen)) continue;
      const width = widths.includes(420) ? 420 : Math.min(...widths);
      for (const scenario of scenarios) {
        if (done.has(`${screen}-${scenario}-${width}`)) continue;
        done.add(`${screen}-${scenario}-${width}`);
        consoleErrors.length = 0;
        await checkScreen(page, consoleErrors, { screen, scenario, width, theme, lang, large });
      }
    }
    await context.close();
  }

  // Separate windows (popup, bubble): fixed size, preview ?demo=1 with a 16 px margin around the window
  const windowRuns: [string, string | null][] = [...THEMES.map((t): [string, null] => [t, null]), ...LANGUAGES.map((l): [string, string] => ['light', l])];
  for (const [theme, lang] of windowRuns) {
    for (const { screen, page: file, size, scenarios } of WINDOWS) {
      if (onlyScreens && !onlyScreens.includes(screen)) continue;
      const context = await browser.newContext({
        viewport: { width: size.width + 32, height: size.height + 32 },
        deviceScaleFactor: 2,
        reducedMotion: 'reduce',
        colorScheme: theme === 'light' ? 'light' : 'dark',
        locale: 'pl-PL',
      });
      const page = await context.newPage();
      const consoleErrors = watchConsole(page);
      for (const { name: scenario, query, size: scenarioSize } of scenarios) {
        const name = `${screen}-${scenario}-${theme}${lang ? `-${lang}` : ''}`;
        consoleErrors.length = 0;
        // a scenario may have its own window size (the bubble in Training)
        const s = scenarioSize ?? size;
        await page.setViewportSize({ width: s.width + 32, height: s.height + 32 });
        await page.goto(`${address}${file}?demo=1&${query}&theme=${theme}${lang ? `&lang=${lang}` : ''}`);
        await page.waitForFunction(() => document.documentElement.dataset.ready === '1' && typeof window.overflowing === 'function');
        await page.evaluate(() => document.fonts.ready);
        await page.waitForTimeout(300);
        const result = await page.evaluate(({ width, height }) => {
          const app = document.getElementById('app')!;
          const o = app.getBoundingClientRect();
          const wrongSize = Math.round(o.width) !== width || Math.round(o.height) !== height
            ? [`window ${Math.round(o.width)} × ${Math.round(o.height)} instead of ${width} × ${height}`]
            : [];
          const outside = [...app.querySelectorAll('*')]
            .filter((el) => el.checkVisibility({ visibilityProperty: true }))
            .filter((el) => {
              const r = el.getBoundingClientRect();
              return (r.width || r.height) && (r.bottom > o.bottom + 0.5 || r.top < o.top - 0.5 || r.left < o.left - 0.5);
            })
            .map((el) => `outside the window (top/bottom/left): ${el.tagName.toLowerCase()}.${el.getAttribute('class') ?? ''}`);
          return { overflowing: [...wrongSize, ...window.overflowing(app, o.right + 0.5), ...outside], elements: app.querySelectorAll('*').length };
        }, s);
        report(name, [
          ...result.overflowing,
          ...(result.elements === 0 ? ['empty window'] : []),
          ...consoleErrors.map((k) => `console: ${k}`),
        ]);
        if (!arg('no-screenshots')) await page.screenshot({ path: path.join(screenshots, `${name}.png`) });
      }
      await context.close();
    }
  }

  // 3. behaviour (clicks, failed commands, panel header) - tests-ui/interactions.ts
  if (!onlyScreens || onlyScreens.includes('interactions')) {
    for (const result of await checkInteractions(browser, address)) report(result.name, result.problems);
  }
} finally {
  await browser.close();
  await new Promise((ok) => server.httpServer.close(ok));
}

console.log(`\nViews checked: ${checked}, with problems: ${failures.length}`);
if (failures.length) process.exit(1);
