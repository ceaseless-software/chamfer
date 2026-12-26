import { pathToFileURL } from 'node:url';
import { existsSync } from 'node:fs';

async function loadPlaywright() {
  if (process.env.PLAYWRIGHT_PATH) {
    return import(pathToFileURL(process.env.PLAYWRIGHT_PATH).href);
  }
  try {
    return await import('@playwright/test');
  } catch {
    const fallback = '/home/silouan/Work/worktrees/forumshelf-ui/e2e/node_modules/@playwright/test/index.mjs';
    if (existsSync(fallback)) return import(pathToFileURL(fallback).href);
    throw new Error('Playwright not found. Set PLAYWRIGHT_PATH or install @playwright/test.');
  }
}

const { chromium } = await loadPlaywright();
const BASE = (process.env.BASE_URL || 'http://127.0.0.1:8796').replace(/\/$/, '');

const ALL_SLUGS = [
  'dialog', 'alert-dialog', 'sheet', 'command',
  'popover', 'dropdown-menu', 'select', 'combobox', 'tooltip',
  'tabs', 'accordion', 'collapsible',
  'checkbox', 'switch', 'radio-group', 'slider', 'field',
  'toast-region', 'copy-button',
  'authoring', 'testing',
];

const errors = [];
const checks = [];
function assert(cond, msg) {
  checks.push({ ok: !!cond, msg });
  console.log((cond ? 'PASS: ' : 'FAIL: ') + msg);
}

async function checkPreOverflow(page, label) {
  const overflow = await page.evaluate(() => {
    const pre = document.querySelector('article pre');
    if (!pre) return null;
    return pre.scrollWidth > pre.clientWidth + 1 ? { sw: pre.scrollWidth, cw: pre.clientWidth } : null;
  });
  return overflow ? { label, ...overflow } : null;
}

const browser = await chromium.launch({ headless: true });

try {
  const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: 'light' });
  const page = await ctx.newPage();
  page.on('console', (m) => { if (m.type() === 'error') errors.push(`console: ${m.text()}`); });
  page.on('pageerror', (e) => errors.push(`pageerror: ${e.message}`));

  // 0. /primitives renders sidebar shell with Dialog active + live crate source tabs
  await page.goto(`${BASE}/primitives`, { waitUntil: 'networkidle' });
  const shell = await page.evaluate(() => {
    const aside = document.querySelector('aside');
    const active = aside?.querySelector('a[aria-current="page"]');
    const links = aside ? aside.querySelectorAll('a[href^="/primitives/"]').length : 0;
    return { activeHref: active?.getAttribute('href'), links };
  });
  assert(shell.activeHref === '/primitives/dialog' && shell.links === ALL_SLUGS.length,
    `Sidebar active state & links (${JSON.stringify(shell)})`);

  // Verify live source tabs under preview
  await page.locator('article [role="tab"]', { hasText: 'dialog.rs' }).click();
  const rsSrc = await page.locator('article').innerText();
  await page.locator('article [role="tab"]', { hasText: 'dialog.client.js' }).click();
  const jsSrc = await page.locator('article').innerText();
  assert(rsSrc.includes('pub struct Dialog') && jsSrc.includes('class ChDialog'),
    'Live crate source tabs (dialog.rs & dialog.client.js) render underneath preview');
  await page.locator('article [role="tab"]', { hasText: 'Usage (.rs)' }).click();

  const overflows = [];
  const dOv = await checkPreOverflow(page, 'dialog');
  if (dOv) overflows.push(dOv);

  // 1. Dialog zero-shift scroll lock + nested Escape stack
  const wBefore = await page.evaluate(() => document.body.getBoundingClientRect().width);
  await page.locator('[data-open-dialog="prim-dialog"]').click();
  await page.waitForTimeout(240);
  const s1 = await page.evaluate(() => ({
    locked: document.documentElement.hasAttribute('data-ch-scroll-locked'),
    wAfter: document.body.getBoundingClientRect().width,
  }));
  assert(s1.locked && Math.abs(s1.wAfter - wBefore) <= 1, `Dialog scroll lock with zero shift (${wBefore} -> ${s1.wAfter})`);

  await page.locator('[data-open-dialog="prim-dialog-nested"]').click();
  await page.waitForTimeout(240);
  const s2 = await page.evaluate(() => {
    const outer = document.querySelector('[data-dialog-id="prim-dialog"] dialog');
    const inner = document.querySelector('[data-dialog-id="prim-dialog-nested"] dialog');
    return outer.open && inner.open && outer.hasAttribute('data-nested-dialog-open') && inner.hasAttribute('data-nested');
  });
  assert(s2, 'Nested dialog attributes synced');

  await page.keyboard.press('Escape');
  await page.waitForTimeout(260);
  const s3 = await page.evaluate(() => ({
    outerOpen: document.querySelector('[data-dialog-id="prim-dialog"] dialog').open,
    innerOpen: document.querySelector('[data-dialog-id="prim-dialog-nested"] dialog').open,
    stillLocked: document.documentElement.hasAttribute('data-ch-scroll-locked'),
  }));
  assert(s3.outerOpen && !s3.innerOpen && s3.stillLocked, 'First Escape closes only inner dialog');

  await page.keyboard.press('Escape');
  await page.waitForTimeout(260);
  const s4 = await page.evaluate(() => ({
    outerOpen: document.querySelector('[data-dialog-id="prim-dialog"] dialog').open,
    stillLocked: document.documentElement.hasAttribute('data-ch-scroll-locked'),
  }));
  assert(!s4.outerOpen && !s4.stillLocked, 'Second Escape closes outer dialog & unlocks scroll');

  // Verify real sidebar click navigation works
  await page.locator('aside a[href="/primitives/alert-dialog"]').click();
  await page.waitForURL('**/primitives/alert-dialog');
  const adActive = await page.locator('aside a[aria-current="page"]').getAttribute('href');
  assert(adActive === '/primitives/alert-dialog', 'Sidebar click navigates to /primitives/alert-dialog');

  // 2. AlertDialog
  const adOv = await checkPreOverflow(page, 'alert-dialog');
  if (adOv) overflows.push(adOv);
  await page.locator('[data-open-alert-dialog="prim-alert"]').click();
  await page.waitForTimeout(180);
  const adOpen = await page.locator('dialog[role="alertdialog"]').evaluate((d) => d.open);
  await page.keyboard.press('Escape');
  await page.waitForTimeout(220);
  assert(adOpen, 'AlertDialog opens and closes on Escape');

  // 3. Sheet
  await page.goto(`${BASE}/primitives/sheet`, { waitUntil: 'networkidle' });
  const shOv = await checkPreOverflow(page, 'sheet');
  if (shOv) overflows.push(shOv);
  await page.locator('[data-open-dialog="prim-sheet"]').click();
  await page.waitForTimeout(240);
  const shOpen = await page.evaluate(() => ({
    open: document.querySelector('[data-dialog-id="prim-sheet"] dialog').open,
    locked: document.documentElement.hasAttribute('data-ch-scroll-locked'),
  }));
  await page.keyboard.press('Escape');
  await page.waitForTimeout(260);
  const shClosed = await page.evaluate(() => ({
    open: document.querySelector('[data-dialog-id="prim-sheet"] dialog').open,
    locked: document.documentElement.hasAttribute('data-ch-scroll-locked'),
  }));
  assert(shOpen.open && shOpen.locked && !shClosed.open && !shClosed.locked, 'Sheet opens, locks scroll, and closes on Escape');

  // 4. Command palette (Ctrl+K) filters & navigates via Enter
  await page.goto(`${BASE}/primitives/command`, { waitUntil: 'networkidle' });
  const cmdOv = await checkPreOverflow(page, 'command');
  if (cmdOv) overflows.push(cmdOv);
  await page.keyboard.press('Control+k');
  await page.waitForTimeout(200);
  const cmdOpen = await page.locator('[data-command-id="prim-cmd"] dialog').evaluate((d) => d.open);
  await page.locator('[data-command-input]').fill('slider');
  await page.waitForTimeout(100);
  const visCount = await page.locator('[data-command-item]:not([hidden])').count();
  await page.keyboard.press('Enter');
  await page.waitForURL('**/primitives/slider');
  assert(cmdOpen && visCount === 1, `Command palette Ctrl+K filter & Enter navigate (vis=${visCount})`);

  // 5. Slider keyboard ArrowRight updates value, aria-valuenow & --slider-pct
  const slOv = await checkPreOverflow(page, 'slider');
  if (slOv) overflows.push(slOv);
  const slThumb = page.locator('#prim-slider');
  await slThumb.focus();
  await page.keyboard.press('ArrowRight');
  await page.waitForTimeout(80);
  const slState = await page.evaluate(() => ({
    now: document.getElementById('prim-slider').getAttribute('aria-valuenow'),
    inp: document.querySelector('#kit-slider [data-slider-input]').value,
    pct: document.querySelector('#kit-slider ch-slider').style.getPropertyValue('--slider-pct'),
  }));
  assert(slState.now === '45' && slState.inp === '45' && slState.pct === '45.00%',
    `Slider ArrowRight increments value (${JSON.stringify(slState)})`);

  // 6. Popover top-layer escaping overflow: hidden
  await page.goto(`${BASE}/primitives/popover`, { waitUntil: 'networkidle' });
  const popOv = await checkPreOverflow(page, 'popover');
  if (popOv) overflows.push(popOv);
  await page.locator('#kit-popover [data-popover-trigger]').click();
  await page.waitForTimeout(200);
  const pop = await page.evaluate(() => {
    const p = document.querySelector('#kit-popover [data-popover-content]');
    const wrap = p.closest('div[class*="clipDemo"]') || p.parentElement.parentElement;
    return {
      open: p.matches(':popover-open'),
      escapes: p.getBoundingClientRect().bottom > wrap.getBoundingClientRect().bottom,
    };
  });
  assert(pop.open && pop.escapes, 'Popover promotes to top layer & escapes overflow: hidden');
  await page.keyboard.press('Escape');
  await page.waitForTimeout(180);

  // 7. DropdownMenu hover modality + checkbox toggle
  await page.goto(`${BASE}/primitives/dropdown-menu`, { waitUntil: 'networkidle' });
  const dmOv = await checkPreOverflow(page, 'dropdown-menu');
  if (dmOv) overflows.push(dmOv);
  await page.locator('#kit-dropdown-menu [data-menu-trigger]').click();
  await page.waitForTimeout(180);
  await page.locator('#kit-dropdown-menu [role="menuitem"]').first().hover();
  await page.waitForTimeout(80);
  const mHover = await page.evaluate(() => {
    const edit = document.querySelector('#kit-dropdown-menu [role="menuitem"]');
    return edit.hasAttribute('data-highlighted') && document.activeElement?.getAttribute('role') !== 'menuitem';
  });
  assert(mHover, 'DropdownMenu hover highlights without stealing focus');
  const cb = page.locator('#kit-dropdown-menu [role="menuitemcheckbox"]');
  const cbBefore = await cb.getAttribute('aria-checked');
  await cb.click();
  const cbAfter = await cb.getAttribute('aria-checked');
  assert(cbBefore === 'true' && cbAfter === 'false', `DropdownMenu checkbox toggles (${cbBefore} -> ${cbAfter})`);
  await page.keyboard.press('Escape');
  await page.waitForTimeout(180);

  // 8. Select press-drag-release
  await page.goto(`${BASE}/primitives/select`, { waitUntil: 'networkidle' });
  const selOv = await checkPreOverflow(page, 'select');
  if (selOv) overflows.push(selOv);
  const selTrig = page.locator('#kit-select [data-select-trigger]');
  const tb = await selTrig.boundingBox();
  await page.mouse.move(tb.x + tb.width / 2, tb.y + tb.height / 2);
  await page.mouse.down();
  await page.waitForTimeout(220);
  const opt2 = await page.locator('#kit-select [role="option"]').nth(1).boundingBox();
  await page.mouse.move(opt2.x + opt2.width / 2, opt2.y + opt2.height / 2, { steps: 6 });
  await page.mouse.up();
  await page.waitForTimeout(220);
  const selVal = await page.locator('#kit-select [data-select-input]').inputValue();
  assert(selVal === 'serif', `Select press-drag-release selected serif (got ${selVal})`);

  // 9. Combobox filters, shows empty state, selects via Enter
  await page.goto(`${BASE}/primitives/combobox`, { waitUntil: 'networkidle' });
  const cbxOv = await checkPreOverflow(page, 'combobox');
  if (cbxOv) overflows.push(cbxOv);
  const cbxIn = page.locator('#prim-combobox');
  await cbxIn.click();
  await cbxIn.fill('zzzz');
  await page.waitForTimeout(100);
  const cbxEmpty = await page.locator('#kit-combobox [data-combobox-empty]').evaluate((el) => !el.hidden);
  await cbxIn.fill('hyp');
  await page.waitForTimeout(100);
  await page.keyboard.press('Enter');
  await page.waitForTimeout(120);
  const cbxVal = await page.locator('#kit-combobox [data-combobox-value]').inputValue();
  assert(cbxEmpty && cbxVal === 'hypertext', `Combobox empty state & Enter pick (empty=${cbxEmpty}, val=${cbxVal})`);

  // 10. Tooltip top-layer + zero border/overflow + warm instant handoff
  await page.goto(`${BASE}/primitives/tooltip`, { waitUntil: 'networkidle' });
  const tipOv = await checkPreOverflow(page, 'tooltip');
  if (tipOv) overflows.push(tipOv);
  await page.locator('#kit-tooltip button').nth(0).hover();
  await page.waitForTimeout(320);
  const tip1 = await page.locator('#kit-tooltip [role="tooltip"]').nth(0).evaluate((el) => {
    const cs = getComputedStyle(el);
    return el.matches(':popover-open') && cs.borderTopWidth === '0px' && cs.overflow === 'visible';
  });
  await page.locator('#kit-tooltip button').nth(1).hover();
  await page.waitForTimeout(80);
  const tip2 = await page.locator('#kit-tooltip [role="tooltip"]').nth(1).evaluate((el) => el.matches(':popover-open') && el.hasAttribute('data-instant'));
  assert(tip1 && tip2, 'Tooltip top-layer, zero border/overflow, warm instant handoff');
  await page.mouse.move(10, 10);

  // 11. Tabs
  await page.goto(`${BASE}/primitives/tabs`, { waitUntil: 'networkidle' });
  const tabsOv = await checkPreOverflow(page, 'tabs');
  if (tabsOv) overflows.push(tabsOv);
  await page.locator('#kit-tabs [role="tab"]').nth(1).click();
  const tabSel = await page.locator('#kit-tabs [role="tab"]').nth(1).getAttribute('aria-selected');
  assert(tabSel === 'true', 'Tabs switches active tab');

  // 12. Accordion
  await page.goto(`${BASE}/primitives/accordion`, { waitUntil: 'networkidle' });
  const accOv = await checkPreOverflow(page, 'accordion');
  if (accOv) overflows.push(accOv);
  await page.locator('#kit-accordion [data-accordion-trigger]').nth(1).click();
  const accExp = await page.locator('#kit-accordion [data-accordion-trigger]').nth(1).getAttribute('aria-expanded');
  assert(accExp === 'true', 'Accordion expands item');

  // 13. Collapsible open + close
  await page.goto(`${BASE}/primitives/collapsible`, { waitUntil: 'networkidle' });
  const colOv = await checkPreOverflow(page, 'collapsible');
  if (colOv) overflows.push(colOv);
  const colBtn = page.locator('#kit-collapsible [data-collapsible-trigger]');
  await colBtn.click();
  await page.waitForTimeout(280);
  const colOpen = await page.evaluate(() => !document.querySelector('#kit-collapsible [data-collapsible-content]').hidden);
  await colBtn.click();
  await page.waitForTimeout(320);
  const colClosed = await page.evaluate(() => document.querySelector('#kit-collapsible [data-collapsible-content]').hidden);
  assert(colOpen && colClosed, 'Collapsible opens and closes cleanly');

  // 14. Checkbox tri-state (indeterminate -> checked -> unchecked)
  await page.goto(`${BASE}/primitives/checkbox`, { waitUntil: 'networkidle' });
  const cbOv = await checkPreOverflow(page, 'checkbox');
  if (cbOv) overflows.push(cbOv);
  const cbInit = await page.evaluate(() => ({
    ind: document.getElementById('prim-checkbox').indeterminate,
    state: document.querySelector('#kit-checkbox ch-checkbox').dataset.state,
  }));
  await page.locator('#kit-checkbox label').click();
  const cbOne = await page.evaluate(() => ({
    ind: document.getElementById('prim-checkbox').indeterminate,
    checked: document.getElementById('prim-checkbox').checked,
    state: document.querySelector('#kit-checkbox ch-checkbox').dataset.state,
  }));
  await page.locator('#kit-checkbox label').click();
  const cbTwo = await page.evaluate(() => document.querySelector('#kit-checkbox ch-checkbox').dataset.state);
  assert(cbInit.ind && cbInit.state === 'indeterminate' && !cbOne.ind && cbOne.checked && cbOne.state === 'checked' && cbTwo === 'unchecked',
    'Checkbox tri-state cycles cleanly');

  // 15. Switch
  await page.goto(`${BASE}/primitives/switch`, { waitUntil: 'networkidle' });
  const swOv = await checkPreOverflow(page, 'switch');
  if (swOv) overflows.push(swOv);
  await page.locator('#prim-switch').click();
  const swChk = await page.locator('#prim-switch').getAttribute('aria-checked');
  assert(swChk === 'true', 'Switch toggles aria-checked');

  // 16. RadioGroup
  await page.goto(`${BASE}/primitives/radio-group`, { waitUntil: 'networkidle' });
  const rgOv = await checkPreOverflow(page, 'radio-group');
  if (rgOv) overflows.push(rgOv);
  await page.locator('#kit-radio-group [role="radio"]').nth(1).click();
  const rgChk = await page.locator('#kit-radio-group [role="radio"]').nth(1).getAttribute('aria-checked');
  assert(rgChk === 'true', 'RadioGroup selects radio option');

  // 17. Field
  await page.goto(`${BASE}/primitives/field`, { waitUntil: 'networkidle' });
  const fOv = await checkPreOverflow(page, 'field');
  if (fOv) overflows.push(fOv);

  // 18. ToastRegion stacked deck + hover expand + swipe-to-dismiss
  await page.goto(`${BASE}/primitives/toast-region`, { waitUntil: 'networkidle' });
  const trOv = await checkPreOverflow(page, 'toast-region');
  if (trOv) overflows.push(trOv);
  const tBtns = page.locator('#kit-toast-region [data-toast-trigger]');
  await tBtns.nth(0).click();
  await tBtns.nth(1).click();
  await tBtns.nth(2).click();
  await page.waitForTimeout(280);
  const deckOpen = await page.locator('ch-toast-region').evaluate((r) => r.matches(':popover-open') && r.querySelectorAll('[data-toast]').length === 3);
  const frontBox = await page.locator('[data-toast]').last().boundingBox();
  await page.mouse.move(frontBox.x + 80, frontBox.y + 20);
  await page.waitForTimeout(220);
  const expanded = await page.locator('ch-toast-region').evaluate((r) => r.hasAttribute('data-expanded'));
  const fb2 = await page.locator('[data-toast]').last().boundingBox();
  await page.mouse.move(fb2.x + 60, fb2.y + fb2.height / 2);
  await page.mouse.down();
  await page.mouse.move(fb2.x + 170, fb2.y + fb2.height / 2, { steps: 6 });
  await page.mouse.up();
  await page.waitForTimeout(400);
  const remCount = await page.locator('[data-toast]').count();
  assert(deckOpen && expanded && remCount === 2, `Toast deck, hover expand, swipe-to-dismiss (remaining=${remCount})`);

  // 19. CopyButton
  await page.goto(`${BASE}/primitives/copy-button`, { waitUntil: 'networkidle' });
  const cpOv = await checkPreOverflow(page, 'copy-button');
  if (cpOv) overflows.push(cpOv);
  await page.locator('#kit-copy-button button').first().click();
  const cpState = await page.locator('#kit-copy-button button').first().getAttribute('data-state');
  assert(cpState === 'copied', 'CopyButton sets data-state="copied"');

  // 20. Authoring & Testing guides
  await page.goto(`${BASE}/primitives/authoring`, { waitUntil: 'networkidle' });
  const authOv = await checkPreOverflow(page, 'authoring');
  if (authOv) overflows.push(authOv);
  await page.locator('#authoring [role="tab"]').nth(2).click();
  const authJs = await page.locator('#authoring').innerText();

  await page.goto(`${BASE}/primitives/testing`, { waitUntil: 'networkidle' });
  const testOv = await checkPreOverflow(page, 'testing');
  if (testOv) overflows.push(testOv);
  await page.locator('#testing [role="tab"]').nth(1).click();
  const testMjs = await page.locator('#testing').innerText();
  assert(authJs.includes('class ChRating') && testMjs.includes('site/e2e/primitives.mjs'), 'Authoring & testing guide tabs switch cleanly');

  assert(overflows.length === 0, `Zero .codePre horizontal overflow across all pages (${JSON.stringify(overflows)})`);
  await ctx.close();

  // 21. Mobile 390x844 drawer Sheet check
  const mCtx = await browser.newContext({ viewport: { width: 390, height: 844 }, colorScheme: 'light' });
  const mPage = await mCtx.newPage();
  mPage.on('console', (m) => { if (m.type() === 'error') errors.push(`mobile console: ${m.text()}`); });
  mPage.on('pageerror', (e) => errors.push(`mobile pageerror: ${e.message}`));
  await mPage.goto(`${BASE}/primitives/dialog`, { waitUntil: 'networkidle' });
  const mInit = await mPage.evaluate(() => ({
    sidebarHidden: getComputedStyle(document.querySelector('aside')).display === 'none',
    noHScroll: document.documentElement.scrollWidth <= window.innerWidth,
  }));
  await mPage.locator('[data-open-dialog="prim-nav-sheet"]').click();
  await mPage.waitForTimeout(260);
  const sheetOpen = await mPage.locator('[data-dialog-id="prim-nav-sheet"] dialog[data-side="left"]').evaluate((d) => d.open);
  await mPage.locator('[data-dialog-id="prim-nav-sheet"] a[href="/primitives/slider"]').click();
  await mPage.waitForURL('**/primitives/slider');
  const mEnd = await mPage.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);
  assert(mInit.sidebarHidden && mInit.noHScroll && sheetOpen && mEnd,
    `Mobile 390px hides sidebar, opens left Sheet nav, navigates cleanly (${JSON.stringify({ mInit, sheetOpen, mEnd })})`);
  await mCtx.close();
} finally {
  await browser.close();
}

const failed = checks.filter((c) => !c.ok).length;
console.log(`\nConsole/page errors: ${errors.length}`);
for (const e of errors) console.error('ERROR:', e);
console.log(`Checks: ${checks.length - failed}/${checks.length} passed`);
if (errors.length > 0 || failed > 0) process.exit(1);
