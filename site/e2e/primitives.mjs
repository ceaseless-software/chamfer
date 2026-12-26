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

const errors = [];
const checks = [];
function assert(cond, msg) {
  checks.push({ ok: !!cond, msg });
  console.log((cond ? 'PASS: ' : 'FAIL: ') + msg);
}

const browser = await chromium.launch({ headless: true });

try {
  const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: 'light' });
  const page = await ctx.newPage();
  page.on('console', (m) => { if (m.type() === 'error') errors.push(`console: ${m.text()}`); });
  page.on('pageerror', (e) => errors.push(`pageerror: ${e.message}`));

  await page.goto(`${BASE}/primitives`, { waitUntil: 'networkidle' });

  // 0. Zero .codePre overflow across all doc + guide cards
  const codeOverflows = await page.evaluate(() => {
    const out = [];
    for (const s of document.querySelectorAll('section[id^="kit-"], #authoring, #testing')) {
      const pre = s.querySelector('pre');
      if (pre && pre.scrollWidth > pre.clientWidth + 1) out.push({ id: s.id, sw: pre.scrollWidth, cw: pre.clientWidth });
    }
    return out;
  });
  assert(codeOverflows.length === 0, `Zero .codePre horizontal overflow (${JSON.stringify(codeOverflows)})`);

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

  // 2. Popover top-layer escaping overflow: hidden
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

  // 3. DropdownMenu hover modality + checkbox toggle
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

  // 4. Select press-drag-release + --anchor-width
  const selTrig = page.locator('#kit-select [data-select-trigger]');
  await selTrig.scrollIntoViewIfNeeded();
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

  // 5. Tooltip top-layer + zero border/overflow + warm instant handoff
  await page.locator('#kit-tooltip').scrollIntoViewIfNeeded();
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

  // 6. Collapsible open + close
  const colBtn = page.locator('#kit-collapsible [data-collapsible-trigger]');
  await colBtn.scrollIntoViewIfNeeded();
  await colBtn.click();
  await page.waitForTimeout(280);
  const colOpen = await page.evaluate(() => !document.querySelector('#kit-collapsible [data-collapsible-content]').hidden);
  await colBtn.click();
  await page.waitForTimeout(320);
  const colClosed = await page.evaluate(() => document.querySelector('#kit-collapsible [data-collapsible-content]').hidden);
  assert(colOpen && colClosed, 'Collapsible opens and closes cleanly');

  // 7. Tabs, Accordion, Switch, RadioGroup, AlertDialog, CopyButton
  await page.locator('#kit-tabs [role="tab"]').nth(1).click();
  const tabSel = await page.locator('#kit-tabs [role="tab"]').nth(1).getAttribute('aria-selected');
  await page.locator('#kit-accordion [data-accordion-trigger]').nth(1).click();
  const accExp = await page.locator('#kit-accordion [data-accordion-trigger]').nth(1).getAttribute('aria-expanded');
  await page.locator('#prim-switch').click();
  const swChk = await page.locator('#prim-switch').getAttribute('aria-checked');
  await page.locator('#kit-radio-group [role="radio"]').nth(1).click();
  const rgChk = await page.locator('#kit-radio-group [role="radio"]').nth(1).getAttribute('aria-checked');
  await page.locator('[data-open-alert-dialog="prim-alert"]').click();
  await page.waitForTimeout(180);
  const adOpen = await page.locator('dialog[role="alertdialog"]').evaluate((d) => d.open);
  await page.keyboard.press('Escape');
  await page.waitForTimeout(220);
  await page.locator('#kit-copy-button button').first().click();
  const cpState = await page.locator('#kit-copy-button button').first().getAttribute('data-state');
  assert(tabSel === 'true' && accExp === 'true' && swChk === 'true' && rgChk === 'true' && adOpen && cpState === 'copied',
    'Tabs, Accordion, Switch, RadioGroup, AlertDialog, CopyButton interactive');

  // 8. ToastRegion stacked deck + hover expand + swipe-to-dismiss
  await page.locator('#kit-toast-region').scrollIntoViewIfNeeded();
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

  // 9. #authoring & #testing guide tabs switch cleanly
  await page.locator('#authoring [role="tab"]').nth(2).click();
  const authJs = await page.locator('#authoring').innerText();
  await page.locator('#testing [role="tab"]').nth(1).click();
  const testMjs = await page.locator('#testing').innerText();
  assert(authJs.includes('class ChRating') && testMjs.includes('site/e2e/primitives.mjs'), 'Authoring & testing guide tabs switch cleanly');

  // 10. Checkbox tri-state (indeterminate -> checked -> unchecked)
  await page.locator('#kit-checkbox').scrollIntoViewIfNeeded();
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
    `Checkbox tri-state cycles cleanly (${JSON.stringify({ cbInit, cbOne, cbTwo })})`);

  // 11. Sheet opens, locks scroll, closes on Escape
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

  // 12. Combobox filters, shows empty state, selects via Enter
  const cbxIn = page.locator('#prim-combobox');
  await cbxIn.scrollIntoViewIfNeeded();
  await cbxIn.click();
  await cbxIn.fill('zzzz');
  await page.waitForTimeout(100);
  const cbxEmpty = await page.locator('#kit-combobox [data-combobox-empty]').evaluate((el) => !el.hidden);
  await cbxIn.fill('hyp');
  await page.waitForTimeout(100);
  await page.keyboard.press('Enter');
  await page.waitForTimeout(120);
  const cbxVal = await page.locator('#kit-combobox [data-combobox-value]').inputValue();
  assert(cbxEmpty && cbxVal === 'hypertext', `Combobox empty state & Enter pick (empty=${cbxEmpty}, val=${cbValSafe(cbxVal)})`);

  // 13. Command palette (Ctrl+K) filters & closes on Escape
  await page.keyboard.press('Control+k');
  await page.waitForTimeout(200);
  const cmdOpen = await page.locator('[data-command-id="prim-cmd"] dialog').evaluate((d) => d.open);
  await page.locator('[data-command-input]').fill('slider');
  await page.waitForTimeout(100);
  const visCount = await page.locator('[data-command-item]:not([hidden])').count();
  await page.keyboard.press('Escape');
  await page.waitForTimeout(450);
  const cmdClosed = await page.locator('[data-command-id="prim-cmd"] dialog').evaluate((d) => !d.open);
  assert(cmdOpen && visCount === 1 && cmdClosed, `Command palette Ctrl+K filter & Esc (vis=${visCount})`);

  // 14. Slider keyboard ArrowRight updates value, aria-valuenow & --slider-pct
  const slThumb = page.locator('#prim-slider');
  await slThumb.scrollIntoViewIfNeeded();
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

  await ctx.close();
} finally {
  await browser.close();
}

function cbValSafe(v) { return String(v); }

const failed = checks.filter((c) => !c.ok).length;
console.log(`\nConsole/page errors: ${errors.length}`);
for (const e of errors) console.error('ERROR:', e);
console.log(`Checks: ${checks.length - failed}/${checks.length} passed`);
if (errors.length > 0 || failed > 0) process.exit(1);
