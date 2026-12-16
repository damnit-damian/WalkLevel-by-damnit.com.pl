// Collapsing a Settings category (docs/design.md 8.5): after collapsing a category scrolled far
// down, the clicked header stays at the same place on screen (it used to run away downwards).
//   npm run test:ui && node tests-ui/settings-collapse.ts   (build with the mock core: dist-mock/)
import { chromium } from 'playwright-core';
import { previewMock } from './mock-build.ts';

const server = await previewMock(4174);
const address = server.resolvedUrls!.local[0];
const browser = await chromium.launch({ channel: 'msedge', headless: true });
const page = await browser.newPage({ viewport: { width: 740, height: 700 } });
let failed = false;
try {
  await page.goto(`${address}?screen=settings`);
  await page.locator('.accordion > .header').first().waitFor();
  // leave only one category open - then collapsing makes the page shorter than the scroll position
  for (const n of await page.locator('.accordion > .header[aria-expanded="true"]').all()) {
    await n.click();
    await page.waitForTimeout(200);
  }
  await page.evaluate(() => (document.querySelector('[data-screen=settings] .page-scroll')!.scrollTop = 0));
  const header = page.locator('.accordion > .header', { hasText: 'Gry i sterowanie' });
  await header.click();
  await page.waitForTimeout(300);
  // scroll so that the header is near the top with a lot of expanded content under it
  await header.evaluate((n) => {
    const scroller = n.closest('.page-scroll')!;
    scroller.scrollTop += n.getBoundingClientRect().top - scroller.getBoundingClientRect().top - 20;
  });
  await page.waitForTimeout(100);
  console.log('scroll', await page.evaluate(() => document.querySelector('[data-screen=settings] .page-scroll')!.scrollTop));
  const layout = () =>
    page.evaluate(() =>
      [...document.querySelectorAll('[data-screen=settings] .accordion')].map((a) => `${a.querySelector('.title')?.textContent}:${Math.round(a.getBoundingClientRect().top)}/${Math.round(a.getBoundingClientRect().height)}`).join(' | '),
    );
  console.log('before:', await layout());
  const before = await header.evaluate((n) => n.getBoundingClientRect().top);
  await header.click();
  await page.waitForTimeout(400);
  console.log('after: ', await layout());
  console.log('padding and scroll after:', await page.evaluate(() => { const o = document.querySelector('[data-screen=settings] .page-scroll')!; return [(o.firstElementChild as HTMLElement).style.paddingBottom, o.scrollTop, o.scrollHeight, o.clientHeight]; }));
  const after = await header.evaluate((n) => n.getBoundingClientRect().top);
  const shift = Math.abs(after - before);
  console.log(`header: before ${before.toFixed(1)} px, after collapsing ${after.toFixed(1)} px`);
  if (shift > 1) {
    console.log(`FAIL: the header moved by ${shift.toFixed(1)} px`);
    failed = true;
  }
  // scrolling up eats the extra padding - no empty space beyond the CSS is left at the very bottom
  await page.evaluate(() => (document.querySelector('[data-screen=settings] .page-scroll')!.scrollTop = 0));
  await page.waitForTimeout(100);
  const padding = await page.evaluate(() => document.querySelector<HTMLElement>('[data-screen=settings] .page-scroll > .content')?.style.paddingBottom ?? '');
  console.log(`padding after scrolling up: '${padding}'`);
  if (padding) failed = true;
} finally {
  await browser.close();
  server.httpServer.close();
}
process.exit(failed ? 1 : 0);
