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

const ALL_COUNT = 36;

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

  // 0. /primitives renders Overview hero with Radix/Base UI/shadcn context + sidebar links
  await page.goto(`${BASE}/primitives`, { waitUntil: 'networkidle' });
  const primNav = page.getByRole('navigation', { name: 'Primitives' });
  const navCount = await primNav.getByRole('link').count();
  const activeHref = await primNav.locator('a[aria-current="page"]').getAttribute('href');
  const heroHeading = await page.getByRole('heading', { level: 1, name: 'Headless accessible primitives for Chamfer.' }).isVisible();
  assert(heroHeading && activeHref === '/primitives' && navCount === ALL_COUNT,
    `Overview hero & sidebar active state (hero=${heroHeading}, active=${activeHref}, links=${navCount})`);

  // Navigate to Dialog via sidebar
  await primNav.getByRole('link', { name: 'Dialog', exact: true }).click();
  await page.waitForURL('**/primitives/dialog');
  const dlgActive = await primNav.locator('a[aria-current="page"]').getAttribute('href');
  assert(dlgActive === '/primitives/dialog', 'Sidebar click navigates from Overview to /primitives/dialog');

  // Verify Styles (.css) and live crate source tabs underneath preview
  await page.getByRole('tab', { name: 'Styles (.css)' }).click();
  const cssSrc = await page.getByRole('article').innerText();
  await page.getByRole('tab', { name: 'dialog.rs' }).click();
  const rsSrc = await page.getByRole('article').innerText();
  await page.getByRole('tab', { name: 'dialog.client.js' }).click();
  const jsSrc = await page.getByRole('article').innerText();
  assert(
    cssSrc.includes('.dialog') && cssSrc.includes('var(--site-surface)')
      && rsSrc.includes('pub struct Dialog') && jsSrc.includes('class ChDialog'),
    'Styles (.css) & live crate source tabs (dialog.rs, dialog.client.js) render underneath preview'
  );
  await page.getByRole('tab', { name: 'Usage (.rs)' }).click();

  const overflows = [];
  const dOv = await checkPreOverflow(page, 'dialog');
  if (dOv) overflows.push(dOv);

  // 1. Dialog zero-shift scroll lock + nested Escape stack
  const wBefore = await page.evaluate(() => document.body.getBoundingClientRect().width);
  await page.getByRole('button', { name: 'Open dialog' }).click();
  const outerDialog = page.getByRole('dialog', { name: 'Dialog primitive' });
  await outerDialog.waitFor({ state: 'visible' });
  await page.waitForTimeout(220);
  const s1 = await page.evaluate(() => ({
    overflowHidden: getComputedStyle(document.documentElement).overflow === 'hidden',
    wAfter: document.body.getBoundingClientRect().width,
  }));
  assert(s1.overflowHidden && Math.abs(s1.wAfter - wBefore) <= 1,
    `Dialog scroll lock with zero shift (${wBefore} -> ${s1.wAfter})`);

  await page.getByRole('button', { name: 'Open nested dialog' }).click();
  const innerDialog = page.getByRole('dialog', { name: 'Nested dialog' });
  await innerDialog.waitFor({ state: 'visible' });
  assert(await outerDialog.isVisible() && await innerDialog.isVisible(), 'Both outer and nested dialogs are visible');

  await page.keyboard.press('Escape');
  await innerDialog.waitFor({ state: 'hidden' });
  const stillLocked = await page.evaluate(() => getComputedStyle(document.documentElement).overflow === 'hidden');
  assert(await outerDialog.isVisible() && !(await innerDialog.isVisible()) && stillLocked,
    'First Escape closes only inner dialog');

  await page.keyboard.press('Escape');
  await outerDialog.waitFor({ state: 'hidden' });
  const unlocked = await page.evaluate(() => getComputedStyle(document.documentElement).overflow !== 'hidden');
  assert(!(await outerDialog.isVisible()) && unlocked, 'Second Escape closes outer dialog & unlocks scroll');

  // Verify real sidebar click navigation via ARIA role
  await primNav.getByRole('link', { name: 'AlertDialog' }).click();
  await page.waitForURL('**/primitives/alert-dialog');
  const adActive = await primNav.locator('a[aria-current="page"]').getAttribute('href');
  assert(adActive === '/primitives/alert-dialog', 'Sidebar click navigates to /primitives/alert-dialog');

  // 2. AlertDialog
  const adOv = await checkPreOverflow(page, 'alert-dialog');
  if (adOv) overflows.push(adOv);
  await page.getByRole('button', { name: 'Open alert dialog' }).click();
  const alertDlg = page.getByRole('alertdialog', { name: 'Delete this item?' });
  await alertDlg.waitFor({ state: 'visible' });
  await page.keyboard.press('Escape');
  await alertDlg.waitFor({ state: 'hidden' });
  assert(!(await alertDlg.isVisible()), 'AlertDialog opens and closes on Escape');

  // 3. Sheet
  await page.goto(`${BASE}/primitives/sheet`, { waitUntil: 'networkidle' });
  const shOv = await checkPreOverflow(page, 'sheet');
  if (shOv) overflows.push(shOv);
  await page.getByRole('button', { name: 'Open sheet' }).click();
  const sheetDlg = page.getByRole('dialog', { name: 'Filter results' });
  await sheetDlg.waitFor({ state: 'visible' });
  const shLocked = await page.evaluate(() => getComputedStyle(document.documentElement).overflow === 'hidden');
  await page.keyboard.press('Escape');
  await sheetDlg.waitFor({ state: 'hidden' });
  const shUnlocked = await page.evaluate(() => getComputedStyle(document.documentElement).overflow !== 'hidden');
  assert(shLocked && shUnlocked, 'Sheet opens, locks scroll, and closes on Escape');

  // 4. Command palette (Ctrl+K) — verify no clipped focus outline, filters & navigates via Enter
  await page.goto(`${BASE}/primitives/command`, { waitUntil: 'networkidle' });
  const cmdOv = await checkPreOverflow(page, 'command');
  if (cmdOv) overflows.push(cmdOv);
  await page.keyboard.press('Control+k');
  const cmdDlg = page.getByRole('dialog', { name: 'Command palette' });
  await cmdDlg.waitFor({ state: 'visible' });
  const cmdSearch = cmdDlg.getByRole('searchbox');
  const cmdOutline = await cmdSearch.evaluate((el) => getComputedStyle(el).outlineStyle);
  await cmdSearch.fill('slider');
  await page.waitForTimeout(100);
  const visCount = await cmdDlg.getByRole('option').filter({ visible: true }).count();
  await page.keyboard.press('Enter');
  await page.waitForURL('**/primitives/slider');
  assert(cmdOutline === 'none' && visCount === 1, `Command palette Ctrl+K clean focus, filter & Enter navigate (outline=${cmdOutline}, vis=${visCount})`);

  // 5. Slider keyboard ArrowRight updates aria-valuenow & hidden input
  const slOv = await checkPreOverflow(page, 'slider');
  if (slOv) overflows.push(slOv);
  const slThumb = page.getByRole('slider', { name: 'UI density' });
  await slThumb.focus();
  await page.keyboard.press('ArrowRight');
  await page.waitForTimeout(80);
  const slNow = await slThumb.getAttribute('aria-valuenow');
  const slInp = await page.locator('input[name="density"]').inputValue();
  assert(slNow === '45' && slInp === '45', `Slider ArrowRight increments value (now=${slNow}, input=${slInp})`);

  // 6. Popover top-layer escaping overflow: hidden
  await page.goto(`${BASE}/primitives/popover`, { waitUntil: 'networkidle' });
  const popOv = await checkPreOverflow(page, 'popover');
  if (popOv) overflows.push(popOv);
  await page.getByRole('button', { name: 'Open popover' }).click();
  const popContent = page.getByText(/Origin-aware floating panel/);
  await popContent.waitFor({ state: 'visible' });
  const escapes = await popContent.evaluate((el) => {
    const wrap = el.parentElement.parentElement;
    return el.matches(':popover-open') && el.getBoundingClientRect().bottom > wrap.getBoundingClientRect().bottom;
  });
  assert(escapes, 'Popover promotes to top layer & escapes overflow: hidden');
  await page.keyboard.press('Escape');
  await popContent.waitFor({ state: 'hidden' });

  // 7. DropdownMenu hover modality + checkbox toggle
  await page.goto(`${BASE}/primitives/dropdown-menu`, { waitUntil: 'networkidle' });
  const dmOv = await checkPreOverflow(page, 'dropdown-menu');
  if (dmOv) overflows.push(dmOv);
  await page.getByRole('button', { name: 'Actions' }).click();
  const editItem = page.getByRole('menuitem', { name: 'Edit' });
  await editItem.waitFor({ state: 'visible' });
  await editItem.hover();
  await page.waitForTimeout(80);
  const noFocusSteal = await editItem.evaluate((el) => document.activeElement !== el);
  assert(noFocusSteal, 'DropdownMenu hover highlights without stealing focus');
  const menuCb = page.getByRole('menuitemcheckbox', { name: 'Show line numbers' });
  const cbBefore = await menuCb.getAttribute('aria-checked');
  await menuCb.click();
  const cbAfter = await menuCb.getAttribute('aria-checked');
  assert(cbBefore === 'true' && cbAfter === 'false', `DropdownMenu checkbox toggles (${cbBefore} -> ${cbAfter})`);
  await page.keyboard.press('Escape');

  // 8. Select press-drag-release
  await page.goto(`${BASE}/primitives/select`, { waitUntil: 'networkidle' });
  const selOv = await checkPreOverflow(page, 'select');
  if (selOv) overflows.push(selOv);
  const selTrig = page.getByRole('button', { name: 'Nordic Mist' });
  const tb = await selTrig.boundingBox();
  await page.mouse.move(tb.x + tb.width / 2, tb.y + tb.height / 2);
  await page.mouse.down();
  const opt2 = page.getByRole('option', { name: 'Editorial Serif' });
  await opt2.waitFor({ state: 'visible' });
  const ob = await opt2.boundingBox();
  await page.mouse.move(ob.x + ob.width / 2, ob.y + ob.height / 2, { steps: 6 });
  await page.mouse.up();
  await page.waitForTimeout(200);
  const selVal = await page.locator('input[name="framework"]').inputValue();
  const selText = await page.getByRole('button', { name: 'Editorial Serif' }).isVisible();
  assert(selVal === 'serif' && selText, `Select press-drag-release selected serif (got ${selVal})`);

  // 9. Combobox filters, shows empty state, selects via Enter
  await page.goto(`${BASE}/primitives/combobox`, { waitUntil: 'networkidle' });
  const cbxOv = await checkPreOverflow(page, 'combobox');
  if (cbxOv) overflows.push(cbxOv);
  const cbxIn = page.getByRole('combobox');
  await cbxIn.click();
  await cbxIn.fill('zzzz');
  const cbxEmpty = await page.getByRole('listbox').getByText('No matching crate.').isVisible();
  await cbxIn.fill('hyp');
  await page.waitForTimeout(80);
  await page.keyboard.press('Enter');
  await page.waitForTimeout(100);
  const cbxLabel = await cbxIn.inputValue();
  const cbxVal = await page.locator('input[name="crate"]').inputValue();
  assert(cbxEmpty && cbxLabel === 'Hypertext' && cbxVal === 'hypertext',
    `Combobox empty state & Enter pick (empty=${cbxEmpty}, val=${cbxVal})`);

  // 10. Tooltip top-layer + zero border/overflow + warm instant handoff
  await page.goto(`${BASE}/primitives/tooltip`, { waitUntil: 'networkidle' });
  const tipOv = await checkPreOverflow(page, 'tooltip');
  if (tipOv) overflows.push(tipOv);
  await page.getByRole('button', { name: 'Hover or focus' }).hover();
  const tip1El = page.getByRole('tooltip', { name: 'Shown after 220ms delay' });
  await tip1El.waitFor({ state: 'visible' });
  const tip1 = await tip1El.evaluate((el) => {
    const cs = getComputedStyle(el);
    return el.matches(':popover-open') && cs.borderTopWidth === '0px' && cs.overflow === 'visible';
  });
  await page.getByRole('button', { name: 'Adjacent tip' }).hover();
  await page.waitForTimeout(80);
  const tip2El = page.getByRole('tooltip', { name: 'Opens instantly when warm' });
  assert(tip1 && await tip2El.isVisible(), 'Tooltip top-layer, zero border/overflow, warm instant handoff');
  await page.mouse.move(10, 10);

  // 11. Tabs
  await page.goto(`${BASE}/primitives/tabs`, { waitUntil: 'networkidle' });
  const tabsOv = await checkPreOverflow(page, 'tabs');
  if (tabsOv) overflows.push(tabsOv);
  const tokensTab = page.getByRole('tab', { name: 'Tokens' });
  await tokensTab.click();
  const tabSel = await tokensTab.getAttribute('aria-selected');
  assert(tabSel === 'true' && await page.getByRole('tabpanel', { name: 'Tokens' }).isVisible(), 'Tabs switches active tab');

  // 12. Accordion
  await page.goto(`${BASE}/primitives/accordion`, { waitUntil: 'networkidle' });
  const accOv = await checkPreOverflow(page, 'accordion');
  if (accOv) overflows.push(accOv);
  const accBtn = page.getByRole('button', { name: 'How does height animation work?' });
  await accBtn.click();
  assert((await accBtn.getAttribute('aria-expanded')) === 'true', 'Accordion expands item');

  // 13. Collapsible open + close
  await page.goto(`${BASE}/primitives/collapsible`, { waitUntil: 'networkidle' });
  const colOv = await checkPreOverflow(page, 'collapsible');
  if (colOv) overflows.push(colOv);
  const colBtn = page.getByRole('button', { name: 'Toggle details' });
  const colBody = page.getByText(/Single trigger \+ panel disclosure/);
  await colBtn.click();
  await colBody.waitFor({ state: 'visible' });
  await colBtn.click();
  await colBody.waitFor({ state: 'hidden' });
  assert(!(await colBody.isVisible()), 'Collapsible opens and closes cleanly');

  // 14. Checkbox tri-state (indeterminate -> checked -> unchecked)
  await page.goto(`${BASE}/primitives/checkbox`, { waitUntil: 'networkidle' });
  const cbOv = await checkPreOverflow(page, 'checkbox');
  if (cbOv) overflows.push(cbOv);
  const cbInput = page.getByRole('checkbox', { name: 'Select all items' });
  const cbInit = await cbInput.evaluate((el) => el.indeterminate);
  await page.locator('label').getByText('Select all items').click();
  const cbOne = await cbInput.evaluate((el) => ({ ind: el.indeterminate, checked: el.checked }));
  await page.locator('label').getByText('Select all items').click();
  const cbTwo = await cbInput.isChecked();
  assert(cbInit && !cbOne.ind && cbOne.checked && !cbTwo, 'Checkbox tri-state cycles cleanly');

  // 15. Switch
  await page.goto(`${BASE}/primitives/switch`, { waitUntil: 'networkidle' });
  const swOv = await checkPreOverflow(page, 'switch');
  if (swOv) overflows.push(swOv);
  const sw = page.getByRole('switch', { name: 'Enable notifications' });
  await sw.click();
  assert((await sw.getAttribute('aria-checked')) === 'true', 'Switch toggles aria-checked');

  // 16. RadioGroup
  await page.goto(`${BASE}/primitives/radio-group`, { waitUntil: 'networkidle' });
  const rgOv = await checkPreOverflow(page, 'radio-group');
  if (rgOv) overflows.push(rgOv);
  const proRadio = page.getByRole('radio', { name: 'Pro' });
  await proRadio.click();
  assert((await proRadio.getAttribute('aria-checked')) === 'true', 'RadioGroup selects radio option');

  // 17. Field
  await page.goto(`${BASE}/primitives/field`, { waitUntil: 'networkidle' });
  const fOv = await checkPreOverflow(page, 'field');
  if (fOv) overflows.push(fOv);

  // 18. ToastRegion stacked deck + hover expand + swipe-to-dismiss via ARIA status/alert roles
  await page.goto(`${BASE}/primitives/toast-region`, { waitUntil: 'networkidle' });
  const trOv = await checkPreOverflow(page, 'toast-region');
  if (trOv) overflows.push(trOv);
  await page.getByRole('button', { name: 'Info toast' }).click();
  await page.getByRole('button', { name: 'Success toast' }).click();
  await page.getByRole('button', { name: 'Danger toast' }).click();
  await page.waitForTimeout(280);
  const region = page.getByRole('region', { name: 'Notifications' });
  const statusCount = await region.getByRole('status').count();
  const alertCount = await region.getByRole('alert').count();
  const frontToast = region.getByRole('alert').first();
  const frontBox = await frontToast.boundingBox();
  await page.mouse.move(frontBox.x + 80, frontBox.y + 20);
  await page.waitForTimeout(220);
  const fb2 = await frontToast.boundingBox();
  await page.mouse.move(fb2.x + 60, fb2.y + fb2.height / 2);
  await page.mouse.down();
  await page.mouse.move(fb2.x + 170, fb2.y + fb2.height / 2, { steps: 6 });
  await page.mouse.up();
  await page.waitForTimeout(420);
  const remTotal = (await region.getByRole('status').count()) + (await region.getByRole('alert').count());
  assert(statusCount === 2 && alertCount === 1 && remTotal === 2,
    `Toast deck ARIA roles & swipe-to-dismiss (status=${statusCount}, alert=${alertCount}, remaining=${remTotal})`);

  // 19. CopyButton
  await page.goto(`${BASE}/primitives/copy-button`, { waitUntil: 'networkidle' });
  const cpOv = await checkPreOverflow(page, 'copy-button');
  if (cpOv) overflows.push(cpOv);
  await page.getByRole('button', { name: 'Copy install command' }).click();
  await page.getByRole('button', { name: 'Copied!' }).waitFor({ state: 'visible' });
  assert(await page.getByRole('button', { name: 'Copied!' }).isVisible(), 'CopyButton updates label to Copied!');

  // 20. Chamfer Guides (/guides/authoring & /guides/testing)
  await page.goto(`${BASE}/guides/authoring`, { waitUntil: 'networkidle' });
  const guideNav = page.getByRole('navigation', { name: 'Chamfer Guides' });
  const authActive = await guideNav.locator('a[aria-current="page"]').getAttribute('href');
  const authOv = await checkPreOverflow(page, 'authoring');
  if (authOv) overflows.push(authOv);
  await page.getByRole('tab', { name: 'rating.client.js' }).click();
  const authJs = await page.getByRole('article').innerText();

  await page.goto(`${BASE}/guides/testing`, { waitUntil: 'networkidle' });
  const testActive = await guideNav.locator('a[aria-current="page"]').getAttribute('href');
  const testOv = await checkPreOverflow(page, 'testing');
  if (testOv) overflows.push(testOv);
  await page.getByRole('tab', { name: 'Playwright (.mjs)' }).click();
  const testMjs = await page.getByRole('article').innerText();
  assert(
    authActive === '/guides/authoring'
      && testActive === '/guides/testing'
      && authJs.includes('class ChRating')
      && testMjs.includes('getByRole')
      && testMjs.includes('4 stars')
      && !testMjs.includes('data-open-dialog')
      && !testMjs.includes('data-dialog-id'),
    'Chamfer /guides/authoring & /guides/testing separate from chamfer-ui and use getByRole'
  );

  // 20a. Moved reference guide routes render cleanly with active nav & zero overflow
  for (const slug of ['cookbook', 'askama', 'compare', 'faq']) {
    await page.goto(`${BASE}/guides/${slug}`, { waitUntil: 'networkidle' });
    const gNav = page.getByRole('navigation', { name: 'Chamfer Guides' });
    const gActive = await gNav.locator('a[aria-current="page"]').getAttribute('href');
    const gNoHScroll = await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth + 1);
    const gOv = await checkPreOverflow(page, `guide-${slug}`);
    if (gOv) overflows.push(gOv);
    assert(gActive === `/guides/${slug}` && gNoHScroll,
      `Guide /guides/${slug} active nav & no page overflow (active=${gActive}, noHScroll=${gNoHScroll})`);
  }

  // 20a-home. Streamlined homepage height, Explorer fit, equal-height wire cards, and internal link integrity
  await page.goto(`${BASE}/`, { waitUntil: 'networkidle' });
  const homeMetrics = await page.evaluate(() => {
    const height = document.documentElement.scrollHeight;
    const treeBodies = [...document.querySelectorAll('#why [class*="treeBody"]')].map((el) => ({
      sw: el.scrollWidth,
      cw: el.clientWidth,
    }));
    const wireCards = [...document.querySelectorAll('#spa-vs-ssr [class*="wireProofGrid"] [class*="codeCard"]')]
      .map((el) => el.getBoundingClientRect().height);
    const hashLinks = [...document.querySelectorAll('a[href^="#"]')]
      .map((a) => a.getAttribute('href'))
      .filter((h) => h && h.length > 1);
    const missingHashes = hashLinks.filter((h) => !document.getElementById(h.slice(1)));
    const guideLinks = [...new Set([...document.querySelectorAll('a[href^="/guides/"]')].map((a) => a.getAttribute('href')))];
    return { height, treeBodies, wireCards, missingHashes, guideLinks };
  });
  const wireDelta = homeMetrics.wireCards.length === 2
    ? Math.abs(homeMetrics.wireCards[0] - homeMetrics.wireCards[1])
    : 999;
  const treesFit1440 = homeMetrics.treeBodies.length === 2 && homeMetrics.treeBodies.every((t) => t.sw <= t.cw + 1);
  assert(
    homeMetrics.height <= 10500 && treesFit1440 && wireDelta <= 2 && homeMetrics.missingHashes.length === 0,
    `Home streamlined (h=${homeMetrics.height}, treesFit1440=${treesFit1440}, treeBodies=${JSON.stringify(homeMetrics.treeBodies)}, wireDelta=${wireDelta.toFixed(1)}, missingHashes=${JSON.stringify(homeMetrics.missingHashes)})`
  );
  await page.setViewportSize({ width: 1280, height: 800 });
  const treeBodies1280 = await page.evaluate(() =>
    [...document.querySelectorAll('#why [class*="treeBody"]')].map((el) => ({ sw: el.scrollWidth, cw: el.clientWidth }))
  );
  const treesFit1280 = treeBodies1280.length === 2 && treeBodies1280.every((t) => t.sw <= t.cw + 1);
  assert(treesFit1280, `Explorer trees fit at 1280x800 (${JSON.stringify(treeBodies1280)})`);
  await page.setViewportSize({ width: 1440, height: 900 });

  // 20b. Foundational pure-Rust SSR primitives (0 extra JS bytes)
  const ssrSlugs = [
    'button', 'input', 'textarea', 'form',
    'breadcrumb', 'pagination', 'card', 'badge',
    'avatar', 'separator', 'kbd', 'skeleton', 'alert', 'progress',
  ];
  for (const slug of ssrSlugs) {
    await page.goto(`${BASE}/primitives/${slug}`, { waitUntil: 'networkidle' });
    const ov = await checkPreOverflow(page, slug);
    if (ov) overflows.push(ov);
    if (slug === 'button') {
      const dis = await page.getByRole('button', { name: 'Disabled' }).isDisabled();
      const busy = await page.getByRole('button', { name: 'Saving…' }).getAttribute('aria-busy');
      assert(dis && busy === 'true', 'Button disabled & loading aria-busy="true"');
    } else if (slug === 'progress') {
      const now = await page.getByRole('progressbar', { name: 'Uploading assets' }).getAttribute('aria-valuenow');
      assert(now === '68', `Progress role="progressbar" aria-valuenow=68 (got ${now})`);
    } else if (slug === 'alert') {
      const alertVis = await page.getByRole('alert').isVisible();
      const statusCount = await page.getByRole('status').count();
      assert(alertVis && statusCount === 2, `Alert roles (alert=${alertVis}, status=${statusCount})`);
    } else if (slug === 'breadcrumb') {
      const bcCur = await page.getByRole('navigation', { name: 'Breadcrumb' }).locator('[aria-current="page"]').innerText();
      assert(bcCur === 'Breadcrumb', `Breadcrumb aria-current="page" (${bcCur})`);
    } else if (slug === 'pagination') {
      const pagCur = await page.getByRole('navigation', { name: 'Pagination' }).first().locator('[aria-current="page"]').innerText();
      assert(pagCur === '2', `Pagination aria-current="page" (${pagCur})`);
    } else if (slug === 'form') {
      await page.getByRole('button', { name: 'Subscribe' }).click();
      const emailInput = page.getByRole('textbox', { name: 'Newsletter email' });
      const invalidAfter = await emailInput.getAttribute('aria-invalid');
      const focusedAfter = await emailInput.evaluate((el) => document.activeElement === el);
      await emailInput.fill('ada@example.com');
      const invalidCleared = await emailInput.getAttribute('aria-invalid');
      assert(
        invalidAfter === 'true' && focusedAfter && invalidCleared === null,
        `Form client validation focuses first error & clears on input (invalid=${invalidAfter}, focused=${focusedAfter}, cleared=${invalidCleared})`
      );
    }
  }

  // 20c. DataTable select-all + BulkActionBar + Clear
  await page.goto(`${BASE}/primitives/data-table`, { waitUntil: 'networkidle' });
  const dtOv = await checkPreOverflow(page, 'data-table');
  if (dtOv) overflows.push(dtOv);
  await page.getByRole('checkbox', { name: 'Select all rows' }).click();
  const bulkBar = page.getByRole('region', { name: 'Bulk actions' });
  const bulkVis = await bulkBar.isVisible();
  const bulkText = await bulkBar.innerText();
  await bulkBar.getByRole('button', { name: 'Clear' }).click();
  const bulkHidden = await bulkBar.isHidden();
  assert(
    bulkVis && bulkText.includes('3 selected') && bulkHidden,
    `DataTable select-all shows BulkActionBar (3 selected) & Clear hides it (vis=${bulkVis}, hidden=${bulkHidden})`
  );

  // 20d. FileDropzone renders native file input & label
  await page.goto(`${BASE}/primitives/file-dropzone`, { waitUntil: 'networkidle' });
  const dzOv = await checkPreOverflow(page, 'file-dropzone');
  if (dzOv) overflows.push(dzOv);
  const dzInputCount = await page.locator('input[type="file"]').count();
  const dzLabelVis = await page.locator('label').getByText('Drop files here or click to browse').isVisible();
  assert(
    dzInputCount === 1 && dzLabelVis,
    `FileDropzone renders native file input & dropzone label (inputs=${dzInputCount}, label=${dzLabelVis})`
  );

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
  await mPage.getByRole('button', { name: 'Open components menu' }).click();
  const navSheet = mPage.getByRole('dialog', { name: 'chamfer-ui' });
  await navSheet.waitFor({ state: 'visible' });
  await navSheet.getByRole('link', { name: 'Slider' }).click();
  await mPage.waitForURL('**/primitives/slider');
  const mEnd = await mPage.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);
  assert(mInit.sidebarHidden && mInit.noHScroll && mEnd,
    `Mobile 390px hides sidebar, opens left Sheet nav, navigates cleanly (${JSON.stringify({ mInit, mEnd })})`);
  await mCtx.close();
} finally {
  await browser.close();
}

const failed = checks.filter((c) => !c.ok).length;
console.log(`\nConsole/page errors: ${errors.length}`);
for (const e of errors) console.error('ERROR:', e);
console.log(`Checks: ${checks.length - failed}/${checks.length} passed`);
if (errors.length > 0 || failed > 0) process.exit(1);
