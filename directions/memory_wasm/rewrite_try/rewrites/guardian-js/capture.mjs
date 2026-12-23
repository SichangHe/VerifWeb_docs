/** Markup and style rules that the original only creates in the browser (the served HTML lacks them). Runs the original from the
 * recording, brings each part into the state that shows them and returns them for build.mjs, which keeps them in data/guardian/client.json.
 * Nothing here is committed output. Needs a browser: run through ./one.sh. */
import { launch, sleep } from "../../mem.mjs";
import { openSite, settle } from "../../replay.mjs";

export const capture = async () => {
  const browser = await launch(), out = {};
  try {
    const [page] = await browser.pages(), st = await openSite(page, "guardian", "original");
    await sleep(3000); await settle(page, st);
    const html = (sel, i = 0) => page.evaluate((sel, i) => document.querySelectorAll(sel)[i]?.outerHTML ?? null, sel, i);
    const show = async (sel, i = 0) => {
      await page.evaluate((sel, i) => document.querySelectorAll(sel)[i]?.scrollIntoView({ block: "center", inline: "center", behavior: "instant" }), sel, i);
      await sleep(1000); await settle(page, st);
    };
    const click = async (sel, i = 0) => {
      await show(sel, i);
      const r = await page.evaluate((sel, i) => { const r = document.querySelectorAll(sel)[i]?.getBoundingClientRect(); return r && [r.x + r.width / 2, r.y + r.height / 2]; }, sel, i);
      if (!r) throw new Error("capture: nothing to click at " + sel);
      await page.mouse.click(...r); await sleep(800); await settle(page, st);
    };
    // top bar: the sign-in link and the class of its wrapper, which appear after hydration
    out.signin = await page.evaluate(() => { const a = document.querySelector('gu-island[name="TopBar"] a[href*="/signin?"]'); return { link: a.outerHTML, wrapper: a.parentElement.className }; });
    // edition dropdown
    const toggle = '[data-testid="dropdown-button"]';
    const dropdown = () => page.evaluate((sel) => { const b = document.querySelector(sel); return { html: b.outerHTML + b.nextElementSibling.outerHTML, button: b.className, panel: b.nextElementSibling.className }; }, toggle);
    const closed = await dropdown(); await click(toggle); const open = await dropdown(); await page.keyboard.press("Escape");
    out.edition = { html: closed.html, openButton: open.button, openPanel: open.panel };
    // slideshow dots: at the fourth of ten slides every kind of dot is present (plain, current, small, hidden)
    const big = 'gu-island[name="SlideshowCarousel"]';
    for (let i = 0; i < 3; i++) await click(`${big} [aria-label="Next slide"]`);
    const dots = await page.evaluate((big) => [...document.querySelector(big).querySelector(".slideshow-carousel-footer span").parentElement.children].map((d) => d.className), big);
    out.dots = [dots[2], dots[3], dots[5], dots[6]];
    // highlights: the "backwards" button exists only after scrolling
    await click('[aria-label="Move highlight stories forwards"]'); await sleep(1500);
    out.highlightsPrev = await page.evaluate(() => document.querySelector('[aria-label="Move highlight stories backwards"]').parentElement.outerHTML);
    // sound buttons of the looping video: a "pause" event makes the player show them even where the file cannot play
    const loop = 'video#video-collection-24-feature-1';
    await show(loop); await sleep(2000);
    await page.evaluate((s) => document.querySelector(s).dispatchEvent(new Event("pause")), loop); await sleep(800);
    const soundButton = () => page.evaluate((s) => document.querySelector(s).parentElement.querySelector('[data-testid$="mute-icon"]').parentElement.outerHTML, loop);
    out.unmute = await soundButton();
    await click('[data-testid="unmute-icon"]'); out.mute = await soundButton();
    out.playButton = await html(`${loop} ~ .controls-container .play-pause-icon`);
    // YouTube without consent: what a click on the poster leaves
    const yt = 'gu-island[name="YoutubeBlockComponent"]';
    await click(`${yt} button`); await sleep(1500);
    out.youtube = await page.evaluate((yt) => { const box = document.querySelector(yt).querySelector('[data-component="youtube-atom"]'); return { html: box.innerHTML }; }, yt);
    // support links in the footer
    const footer = 'gu-island[name="FooterReaderRevenueLinks"]';
    await show(footer); await sleep(1500);
    out.footerSupport = await page.evaluate((s) => document.querySelector(s).innerHTML, footer);
    out.css = await page.evaluate(() => [...document.styleSheets].flatMap((s) => { try { return [...s.cssRules].map((r) => r.cssText); } catch { return []; } }));
  } finally { await browser.close(); }
  return out;
};
