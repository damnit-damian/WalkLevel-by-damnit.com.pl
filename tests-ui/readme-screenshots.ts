// README screenshots (docs/readme/*.png) with the mock core: node tests-ui/readme-screenshots.ts [file ...]
// Vite dev server (no build, dist/ untouched), Microsoft Edge through playwright-core.
// The page clock is moved forward by `minutes`, so the mock's session counter shows steps,
// distance and time (the moment is picked so that the gauge is in the walking zone).
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';
import { chromium } from 'playwright-core';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const target = path.join(root, 'docs', 'readme');

const SHOTS = [
  { file: 'main-window-dark', screen: 'main', scenario: 'treadmill', theme: 'dark', width: 720, minutes: 17.58 },
  { file: 'history-dark', screen: 'history', scenario: 'panel-off', theme: 'dark', width: 480, clicks: ['Ten miesiąc'] },
  { file: 'achievements-dark', screen: 'achievements', scenario: 'panel-off', theme: 'dark', width: 480 },
  { file: 'ranking-dark', screen: 'online', scenario: 'panel-off', theme: 'dark', width: 480, clicks: ['Ranking'] },
  { file: 'settings-dark', screen: 'settings', scenario: 'panel-off', theme: 'dark', width: 480, clicks: ['Gry i sterowanie'] },
  { file: 'main-window-light', screen: 'main', scenario: 'keyboard', theme: 'light', width: 720, minutes: 26 + 4 / 60 },
];
const HEIGHT = 860;
const only = process.argv.slice(2);

const server = await createServer({ root, logLevel: 'warn', server: { port: 5191, strictPort: false } });
await server.listen();
const address = server.resolvedUrls!.local[0];
const browser = await chromium.launch({ channel: 'msedge', headless: true });
fs.mkdirSync(target, { recursive: true });

try {
  for (const { file, screen, scenario, theme, width, minutes = 0, clicks = [] } of SHOTS) {
    if (only.length && !only.includes(file)) continue;
    const context = await browser.newContext({
      viewport: { width, height: HEIGHT },
      deviceScaleFactor: 2,
      reducedMotion: 'reduce',
      colorScheme: theme === 'light' ? 'light' : 'dark',
      locale: 'pl-PL',
    });
    const page = await context.newPage();
    await page.clock.install();
    await page.goto(`${address}?screen=${screen}&scenario=${scenario}&theme=${theme}`);
    await page.clock.runFor(1000);
    await page.waitForFunction(() => document.documentElement.dataset.ready === '1', null, { polling: 100 });
    await page.evaluate(() => document.fonts.ready);
    for (const text of clicks) {
      await page.getByText(text, { exact: true }).first().click();
      await page.clock.runFor(500);
    }
    if (minutes) await page.clock.runFor(minutes * 60_000);
    await page.clock.runFor(1000);
    await page.screenshot({ path: path.join(target, `${file}.png`) });
    console.log(`ok   ${file}`);
    await context.close();
  }
} finally {
  await browser.close();
  await server.close();
}
