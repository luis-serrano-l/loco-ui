#!/usr/bin/env node
// Drives a headless browser through its WebDriver server (plain WebDriver over HTTP;
// Firefox and geckodriver unless BROWSER says chrome or webkit) to prove the
// enhancement script does its job: actions happen in place, with no navigation. Then runs
// axe-core over every PATHS route, both capability variants, light and dark; any violation of
// moderate, serious or critical impact fails; last, fails when any route scrolls sideways at 320 px.
// axe is injected by this driver into the page under test,
// never served by the demo, so the one-script rule holds.
// Usage: npm install --prefix scripts; node scripts/browser-check.mjs
//        (needs target/debug/demo built, geckodriver, firefox)
import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { setTimeout as sleep } from "node:timers/promises";

// Own ports, so a demo you are looking at on 3000 is left alone.
const DEMO = "http://127.0.0.1:3001";
const DRIVER = "http://127.0.0.1:4445";
const server = spawn("target/debug/demo", { stdio: "ignore", env: { ...process.env, PORT: "3001" } });
// BROWSER picks the engine: firefox (the default), chrome or webkit. Each is driven by its
// own WebDriver server, found on PATH or named in DRIVER_BIN; BROWSER_BIN names a browser
// that is not where the driver looks for it.
const BROWSER = process.env.BROWSER || "firefox";
const BIN = process.env.BROWSER_BIN;
const ENGINES = {
  firefox: { bin: "geckodriver", args: ["--port", "4445"], caps: { browserName: "firefox", "moz:firefoxOptions": { args: ["-headless"], ...(BIN && { binary: BIN }) } } },
  chrome: { bin: "chromedriver", args: ["--port=4445"], caps: { browserName: "chrome", "goog:chromeOptions": { args: ["--headless=new", "--window-size=1366,768"], ...(BIN && { binary: BIN }) } } },
  webkit: { bin: "WebKitWebDriver", args: ["--port=4445"], caps: { browserName: "MiniBrowser", "webkitgtk:browserOptions": { binary: BIN || "/usr/lib/x86_64-linux-gnu/webkit2gtk-4.1/MiniBrowser", args: ["--automation"] } } },
};
const ENGINE = ENGINES[BROWSER];
if (!ENGINE) { console.error("BROWSER must be one of: " + Object.keys(ENGINES).join(", ")); process.exit(2); }
const driver = spawn(process.env.DRIVER_BIN || ENGINE.bin, ENGINE.args, { stdio: "ignore" });
const quit = (code) => { server.kill(); driver.kill(); process.exit(code); };

async function wd(method, path, body) {
  const res = await fetch(DRIVER + path, { method, headers: { "content-type": "application/json" }, body: body && JSON.stringify(body) });
  const json = await res.json();
  // The error's kind goes in the message: WebKitWebDriver sends "stale element reference"
  // with an empty message, and the retries below go by the text.
  if (json.value && json.value.error) throw new Error(`${method} ${path}: ${json.value.error}: ${json.value.message}`);
  return json.value;
}
async function ready(url) {
  for (let i = 0; i < 50; i++) { try { await fetch(url); return; } catch { await sleep(100); } }
  throw new Error("not reachable: " + url);
}
// A check one engine cannot pass is skipped there by name, with the reason, never dropped.
const skip = (msg, why) => console.log(`skip ${msg} (${BROWSER}: ${why})`);
// ALL=1 goes on past a failed assertion and lists them all at the end: one run then shows
// everything another engine does differently.
const failed = [];
const assert = (ok, msg) => {
  if (ok) return console.log("ok   " + msg);
  console.error("FAIL: " + msg);
  if (!process.env.ALL) quit(1);
  failed.push(msg);
};

await ready(DEMO + "/");
await ready(DRIVER + "/status");
const { sessionId } = await wd("POST", "/session", { capabilities: { alwaysMatch: ENGINE.caps } });
const S = "/session/" + sessionId;
const go = (path) => wd("POST", S + "/url", { url: DEMO + path });
const js = (script, ...args) => wd("POST", S + "/execute/sync", { script, args });
const find = (css) => wd("POST", S + "/element", { using: "css selector", value: css })
  .then((e) => Object.values(e)[0], (e) => { throw new Error(`${e.message} (${css})`); });
// A swap can land between find and click; a stale reference just means "find it again".
// In Firefox 162, for up to half a second after a navigation, a point inside a table that
// scrolls in a query container hits the <table>, not the cell or button drawn there, and a
// click answers "could not be scrolled into view". It clears by itself (FINDINGS, M57).
const click = async (css, tries = 10) => wd("POST", S + `/element/${await find(css)}/click`, {})
  .catch(async (e) => {
    if (/stale/.test(e.message)) return click(css, tries);
    // WebKitWebDriver answers "element not interactable" for a moment after a navigation.
    if (tries > 0 && /scrolled into view|not interactable/.test(e.message)) { await sleep(100); return click(css, tries - 1); }
    throw e;
  });
// The Enter key. WebDriver has two: Return (U+E006) and Enter (U+E007, the keypad's).
// WebKitWebDriver sends no keypress for the second, so a form is not submitted; every
// engine takes the first.
const ENTER = "\ue006";
const type = async (css, text) => wd("POST", S + `/element/${await find(css)}/value`, { text });
const navigations = () => js("return performance.getEntriesByType('navigation').length");
async function until(fn, what, ms = 3000) {
  for (let t = 0; t < ms; t += 50) { if (await fn()) return; await sleep(50); }
  throw new Error("timed out waiting for " + what);
}
const text = (css) => js("return document.querySelector(arguments[0]).textContent.trim()", css);

try {
  // Counter: five clicks, each as soon as the button is enabled again (a form's submit
  // buttons are disabled while its request is in flight, so a double click sends once), all
  // counted, no page load.
  await go("/counter");
  await click("button[value=reset]");
  await until(async () => (await text(".lui-counter output")) === "0", "reset");
  for (let i = 0; i < 5; i++) {
    await until(async () => await js("return !document.querySelector('button[value=inc]').disabled"), "increment enabled", 10000);
    await click("button[value=inc]");
  }
  await until(async () => (await text(".lui-counter output")) === "10", "counter to reach 10 in steps of 2", 10000);
  assert(await navigations() === 1, "counter: 5 clicks counted in place, no reload");
  await js("document.querySelector('.lui-counter input[name=value]').value = 20");
  await click(".lui-counter button[value=set]:not(.lui-sr)");
  await until(async () => (await text(".lui-counter output")) === "20", "typed value set");
  assert(await js("return document.querySelector('.lui-counter button[value=inc]').disabled"), "counter: + switches off at the maximum");

  // Tabs: click a title, panel switches, URL updated, no reload.
  await go("/tabs");
  // The narrow layout is the base; from 30rem of the tabs' own width the titles replace the select and vertical tabs sit beside their panel.
  assert(await js("return document.querySelector('#lui-tabs-demo .lui-tabs-select').offsetParent === null && document.querySelector('#lui-tabs-demo .lui-tabs-trigger').offsetParent !== null"), "tabs: wide tabs show the titles, not the select");
  assert(await js("var t = document.querySelector('#lui-tabs-side .lui-tabs-trigger').getBoundingClientRect(), p = document.querySelector('#lui-tabs-side .lui-tabs-panel[data-state=active]').getBoundingClientRect(); return p.left >= t.right - 1 && Math.abs(p.top - t.top) < 4"), "tabs: wide vertical tabs sit beside their panel");
  // The switch comes from the script, before the answer: the strip it happens in is still the original.
  assert(await wd("POST", S + "/execute/async", { args: [], script: "var cb = arguments[0], a = document.querySelector(\"#lui-tabs-demo .lui-tabs-trigger[href*='tab.demo=1']\"); new MutationObserver(function (m, o) { if (a.getAttribute('data-state') === 'active') { o.disconnect(); cb(a.isConnected && !!a.querySelector('.lui-tabs-mark') && !document.querySelectorAll('#lui-tabs-demo .lui-tabs-panel')[1].hidden); } }).observe(a, { attributes: true }); a.click();" }), "tabs: the clicked tab opens and takes the underline before the answer");
  await until(async () => (await text("#lui-tabs-demo .lui-tabs-trigger[data-state=active]")).startsWith("Use"), "tab switch");
  await until(async () => (await js("return location.search")) === "?tab.demo=1", "tabs: URL follows the swap");
  assert(true, "tabs: URL follows the swap");
  assert(await navigations() === 1, "tabs: switched without a reload");
  assert(await js("return getComputedStyle(document.querySelector('#lui-tabs-demo .lui-tabs-trigger[data-state=active] .lui-tabs-mark')).viewTransitionName") === "lui-tabs-demo", "tabs: the underline, not the title, carries the view-transition-name");
  // M39: a swap that moved the URL says the new title through the script's role=status
  // region, and the focus, lost with the replaced strip, lands in the new root, not <body>.
  await until(async () => await js("var s = document.querySelector('body > div.lui-sr[role=status]'); return !!s && s.textContent === document.title"), "the swap announced");
  assert(true, "tabs: the swap is announced in a role=status region");
  assert(await js("return document.activeElement !== document.body && !!document.activeElement.closest('#lui-tabs-demo')"), "tabs: the focus lands in the new root, not on <body>");
  const fetched = (q) => js("return performance.getEntriesByType('resource').filter((r) => r.name.endsWith(arguments[0])).length", q);
  await js("document.querySelector(\"#lui-tabs-demo .lui-tabs-trigger[href*='tab.demo=2']\").dispatchEvent(new MouseEvent('mouseover', { bubbles: true }))");
  await until(async () => (await fetched("?tab.demo=2")) === 1, "hover prefetches the tab");
  await click("#lui-tabs-demo .lui-tabs-trigger[href*='tab.demo=2']");
  await until(async () => await js("return !!document.querySelector('#lui-tabs-demo .lui-tabs-panel[data-state=active] p')"), "prefetched tab shown");
  assert(await fetched("?tab.demo=2") === 1 && await navigations() === 1, "tabs: the click reused the prefetched answer in place, no second request");
  await until(async () => await js("return !!document.querySelector('#lui-tabs-demo .lui-tabs-panel[data-state=active] p')"), "lazy tab filled");
  assert(!(await js("return document.querySelector('#lui-tabs-demo .lui-tabs-panel[data-state=active] .lui-tabs-lazy')")), "tabs: lazy panel rendered by the request that opened it");
  await wd("POST", S + "/window/rect", { width: 500, height: 800 });
  await until(async () => await js("return document.querySelector('#lui-tabs-demo .lui-tabs-select').offsetParent !== null"), "select shown on a narrow screen");
  assert(await js("return document.querySelector('#lui-tabs-demo .lui-tabs-trigger').offsetParent === null"), "tabs: titles hidden when the select shows");
  await wd("POST", S + "/window/rect", { width: 400, height: 800 });
  await until(async () => await js("var l = document.querySelector('#lui-tabs-side .lui-tabs-list').getBoundingClientRect(), p = document.querySelector('#lui-tabs-side .lui-tabs-panel[data-state=active]').getBoundingClientRect(); return p.top >= l.bottom - 1 && Math.abs(p.left - l.left) < 2"), "tabs: narrow vertical tabs put the panel under the titles");
  assert(true, "tabs: narrow vertical tabs put the panel under the titles");
  await wd("POST", S + "/window/rect", { width: 500, height: 800 });
  await js("var s = document.querySelector('#lui-tabs-demo select'); s.value = '0'; s.dispatchEvent(new Event('change', { bubbles: true }))");
  await until(async () => (await js("return document.querySelector('#lui-tabs-demo select').value")) === "0" && (await js("return document.querySelector('#lui-tabs-demo .lui-tabs-trigger[data-state=active]').textContent")) === "Install", "select switched the tab");
  assert(await navigations() === 1 && await js("return location.search") === "?tab.demo=0", "tabs: select change swapped in place");
  await wd("POST", S + "/window/rect", { width: 1000, height: 700 });

  // Accordion: expand all, then one title, in place; several stay open.
  const opened = (id) => js("return [...document.querySelectorAll(arguments[0] + ' > .lui-accordion-item')].map(d => d.dataset.state === 'open' ? 1 : 0).join('')", id);
  await go("/accordion");
  await click(".lui-accordion-controls a");
  await until(async () => (await opened("#lui-accordion-faq")) === "111", "expand all");
  assert(await js("return location.search").then(q => q.includes("open.faq=0%2C1%2C2")), "accordion: expand all swapped in place with the list in the URL");
  await click("#lui-accordion-faq > .lui-accordion-item:nth-of-type(2) > .lui-accordion-trigger");
  await until(async () => (await opened("#lui-accordion-faq")) === "101", "toggle one of three");
  await click("#lui-accordion-faq-more > .lui-accordion-item:nth-of-type(2) > .lui-accordion-trigger");
  await until(async () => (await opened("#lui-accordion-faq-more")) === "01", "nested group toggles on its own key");
  assert(await opened("#lui-accordion-faq") === "101", "accordion: nested toggle kept the outer sections");
  await click(".lui-accordion-controls a:last-child");
  await until(async () => (await opened("#lui-accordion-faq")) === "000", "collapse all");
  assert(await navigations() === 1, "accordion: every toggle swapped without a reload");
  await go("/accordion");
  assert(await opened("#lui-accordion-faq") === "000", "accordion: collapse all beat the cookie's memory on the next visit");

  // Combobox: results as you type, focus kept.
  await go("/combobox");
  await type("main input[type=search]", "ru");
  await until(async () => (await js("return [...document.querySelectorAll('#lui-combobox-q .lui-combobox-list li')].map(l => l.textContent).join()")) === "Rust,Ruby", "search results");
  assert(await js("return document.activeElement.name") === "q", "combobox: focus stays in the input");
  await js("document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true }))");
  assert(await js("return document.activeElement.textContent") === "Rust", "combobox: ArrowDown moves from the input to the first result");
  await js("document.activeElement.click()");
  await until(async () => (await js("return [...document.querySelectorAll('.lui-combobox-chip')].map(c => c.firstChild.textContent).join()")) === "Rust", "result became a chip");
  assert(await js("return location.search") === "?q=ru&sel=Rust", "combobox: the chip is in the URL");
  await click(".lui-combobox-chip a");
  await until(async () => (await js("return document.querySelectorAll('.lui-combobox-chip').length")) === 0, "chip removed");
  assert(await navigations() === 1, "combobox: searched, picked and removed without a reload");

  // Menu: a checkbox item posts its own form on change (data-lui="autosubmit"); the Apply
  // button the script-less page needs is hidden.
  await go("/popover");
  assert(await js("return getComputedStyle(document.querySelector('.lui-popover-apply')).display") === "none", "menu: the script hides the Apply buttons");
  await js("document.querySelector('.lui-popover input[name=grid]').click()");
  await until(async () => (await js("return location.search")) === "?grid=on", "checkbox item posted");
  assert(await js("return document.querySelector('.lui-popover input[name=grid]').checked"), "menu: a checkbox item posts on change and comes back ticked");

  // Table: a sort link re-renders the rows in place, URL follows.
  await go("/table?per.files=5");
  await click(".lui-table th a[href*='sort.files=size']");
  await until(async () => (await js("return document.querySelector('.lui-table th[aria-sort]')?.textContent.trim()")) === "Size▲", "sort by size");
  assert(await js("return location.search") === "?sort.files=size&per.files=5", "table: URL follows the sort");
  assert(await navigations() === 1, "table: sorted without a reload");
  assert(await js("return document.querySelector('a[rel=next]').href.includes('sort.files=size')"), "table: the pager's links follow the sort swapped in place");
  await click(".lui-table-cols summary");
  await click(".lui-table-cols a[href*='cols.files=name%2Csize']");
  await until(async () => (await js("return document.querySelectorAll('.lui-table thead th a:not(.lui-table-then)').length")) === 2, "column hidden");
  assert(await js("return location.search").then(q => q.includes("cols.files=name%2Csize")), "table: hidden column swapped in place with ?cols.files= in the URL");
  await js("document.querySelector('tbody tr:nth-child(2) input[type=checkbox]').click(); document.querySelector('#lui-table-files-bulk button[value=archive]').click()");
  await until(async () => (await js("return document.querySelector('.lui-flash')?.textContent || ''")).includes("archive: 1 file"), "bulk form posted and redirected with a flash");
  await js("document.querySelector('tbody tr:first-child .lui-table-detail summary').click()");
  assert(await js("return document.querySelector('tbody tr:first-child .lui-table-detail').open"), "table: a row's detail opens natively");
  // Paged table: the page size picked on one visit is remembered on the next (lui-ui cookie).
  await go("/table");
  assert(await text(".lui-paged-table-range") === "1–5 of 36", "table: page size remembered from the earlier visit");
  await js("const f = document.querySelector('.lui-paged-table-jump'); f.elements['page.files'].value = 7; f.requestSubmit()");
  await until(async () => (await js("return document.querySelector('.lui-paged-table-range')?.textContent")) === "31–35 of 36", "jump to page 7");
  assert(await js("return location.search").then(q => q.includes("page.files=7")), "table: the jump is in the URL");
  assert(await navigations() === 1, "table: jumped without a reload");
  // Multi-sort: the "+" beside Name adds it as the second key.
  await go("/table?sort.files=kind");
  await click(".lui-table th a.lui-table-then[href*='sort.files=kind,name']");
  await until(async () => (await js("return location.search")).includes("sort.files=kind,name"), "then by name");
  assert(await js("return document.querySelectorAll('.lui-table-sort-index').length") === 2, "table: both sort keys show their place");
  // A column filter from the Filters panel narrows the rows in place.
  await js("const f = document.querySelector('.lui-table-filter form'); f.querySelector('details').open = true; f.elements['q.files.kind'].value = 'video'; f.requestSubmit()");
  await until(async () => (await js("return document.querySelector('.lui-paged-table-range')?.textContent")) === "1–3 of 3", "filter by kind");
  assert(await js("return location.search").then(q => q.includes("q.files.kind=video")), "table: the column filter is in the URL");
  // Select all matching: the script ticks the page's boxes, and the post acts on every match.
  await click(".lui-table-all");
  assert(await js("return [...document.querySelectorAll('.lui-table-check')].every(c => c.checked)"), "table: select-all ticks the visible boxes");
  await js("document.querySelector('#lui-table-files-bulk button[value=archive]').click()");
  await until(async () => (await js("return document.querySelector('.lui-flash')?.textContent || ''")).includes("archive: 3 file"), "select-all posted every matching row");

  // Wizard: Next posts, PRG lands on step 2 in place, Back keeps the value.
  await go("/wizard?step.signup=0");
  await type("input[name=name]", "Ada");
  await type("input[name=email]", "ada@example.com");
  await click(".lui-wizard button.lui-button-primary");
  await until(async () => (await js("return document.querySelector('#f-email-error')?.textContent || ''")).includes("example.com"), "server message beside the field");
  assert(await js("return document.querySelector('.lui-steps li[aria-current=step]').classList.contains('lui-steps-error')"), "wizard: the step is marked in error");
  await js("const e = document.querySelector('input[name=email]'); e.value = ''");
  await type("input[name=email]", "ada@example.org");
  await click(".lui-wizard button.lui-button-primary");
  await until(async () => (await text(".lui-wizard li[aria-current=step] .lui-steps-label")) === "Newsletter (optional)", "wizard step 2");
  assert(await navigations() === 1, "wizard: advanced without a reload");
  await click(".lui-wizard-back");
  await until(async () => (await js("return document.querySelector('input[name=name]')?.value")) === "Ada", "wizard back keeps the name");
  await click(".lui-wizard button.lui-button-primary");
  await until(async () => (await text(".lui-wizard li[aria-current=step] .lui-steps-label")) === "Newsletter (optional)", "wizard step 2 again");
  await click(".lui-wizard button[name=skip]");
  await until(async () => (await js("return document.querySelector('.lui-wizard-review')?.textContent || ''")).includes("(skipped)"), "skipped straight to the review");
  await go("/wizard");
  assert(await js("return !!document.querySelector('.lui-wizard-resume')") && await text(".lui-wizard li[aria-current=step] .lui-steps-label") === "Review", "wizard: a new visit resumes at the review");

  // Form: the counter follows typing; a multipart post with a file lands as a flash in place.
  await go("/form");
  await type("#f-bio", "Hello there");
  assert(await text("output[for=f-bio]") === "11 / 160", "form: the counter follows typing");
  await type("#f-name", "Ada");
  await type("#f-email", "ada@example.org");
  await type("#f-age", "36");
  await type("#f-handle", "ada_l");
  await type("#f-avatar", process.cwd() + "/loco-ui-test/tests/fixture.png");
  await click(".lui-form-actions button");
  await until(async () => (await js("return document.querySelector('.lui-flash')?.textContent || ''")).includes("fixture.png"), "file posted as multipart and named in the flash");
  assert(await navigations() === 1, "form: submitted with a file without a reload");

  // Swap targets: a link outside any root updates only #count; a form appends to #log.
  await go("/swap");
  await click("a[data-lui-target='#count']");
  await until(async () => (await text("#count")) === "2", "count swapped by target");
  assert(await js("return location.search") === "?n=2", "swap: URL follows the targeted link");
  const before = await js("return document.querySelectorAll('#log li').length");
  await type("input[name=note]", "hello");
  await click("form[data-lui-target='#log'] button");
  await until(async () => (await js("return document.querySelectorAll('#log li').length")) === before + 1, "note appended");
  assert(await js("return document.querySelector('#log li:last-child').textContent") === "hello", "swap: appended the fragment only");
  assert((await text("#note-count")) === String(before + 1), "swap: out-of-band count updated outside the target");
  assert(!(await js("return document.querySelector('[data-lui-oob]')")), "swap: oob element not left in the page");
  assert(await navigations() === 1, "swap: target and append without a reload");
  // Busy state is observable synchronously right after the submit is dispatched.
  await type("input[name=note]", "again");
  const busy = await js(`var f = document.querySelector("form[data-lui-target='#log']"); f.requestSubmit();
    return [document.querySelector('#log').hasAttribute('data-lui-busy'), f.getAttribute('aria-busy'), f.querySelector('button').disabled, !document.querySelector('#saving').hidden]`);
  assert(busy.every(Boolean), "busy: root marked, form aria-busy, button disabled, indicator shown while pending");
  await until(async () => (await js("return document.querySelectorAll('#log li').length")) === before + 2, "second note appended");
  const idle = await js("return [!document.querySelector('[data-lui-busy],[aria-busy],[data-lui-disabled]'), !document.querySelector('form button').disabled, document.querySelector('#saving').hidden]");
  assert(idle.every(Boolean), "busy: everything restored after the swap");
  // A failed fetch becomes the navigation the browser would have made.
  await js("window.fetch = function () { return Promise.reject(new Error('down')); }");
  await click("a[data-lui-target='#count']");
  await until(async () => await js("return !/down/.test(String(window.fetch))"), "document reloaded after the failed fetch");
  assert(await js("return location.search") === "?n=2" && (await text("#count")) === "2", "busy: failed request fell back to a full navigation");
  // History: Back and Forward restore the root from the entry's copy, with no request; lui:swap fires.
  await js("window.__swaps = []; addEventListener('lui:swap', function (e) { window.__swaps.push(e.detail); })");
  await click("a[data-lui-target='#count']:not([data-lui-push])");
  await until(async () => (await text("#count")) === "3", "count pushed to 3");
  await js("window.__fetch = window.fetch; window.fetch = function () { return Promise.reject(new Error('down')); }; history.back()");
  await until(async () => (await text("#count")) === "2", "count restored by Back");
  assert(await js("return location.search") === "?n=2" && await navigations() === 1, "history: Back restored the root from the cached copy");
  await js("history.forward()");
  await until(async () => (await text("#count")) === "3", "count restored by Forward");
  assert(await js("return location.search") === "?n=3", "history: Forward restored the root too");
  assert(await js("return window.__swaps.filter(function (d) { return d.id === 'count'; }).length") === 3, "history: lui:swap fired for the swap and both restores");
  await js("window.fetch = window.__fetch");
  await click("a[data-lui-push='false']");
  await until(async () => (await text("#count")) === "12", "count swapped with the URL kept");
  assert(await js("return location.search") === "?n=3", "history: data-lui-push=false keeps the URL");
  const len = await js("var a = document.querySelector('a[data-lui-push]'); a.removeAttribute('data-lui-push'); a.setAttribute('data-lui-replace', ''); return history.length");
  const swapsBefore = await js("return window.__swaps.length");
  await click("a[data-lui-replace]");
  await until(async () => (await js("return window.__swaps.length")) === swapsBefore + 1, "swap with replace");
  assert(await js("return history.length") === len && await js("return location.search") === "?n=12", "history: data-lui-replace rewrites the entry");

  // Dialog: opens modal from the invoker, focus on the first field, Escape closes, confirm posts.
  await go("/dialog");
  // An engine whose beacons do not report invoker commands (WebKitGTK 2.52) is sent the
  // `:target` link instead of the button; Blitz checks that fallback (loco-ui-test).
  if (!(await js("return !!document.querySelector('button[command=show-modal]')"))) {
    skip("dialog: opens from the invoker, Escape closes, confirm posts", "the server sent the :target link fallback, no invoker commands detected");
  } else {
  await click("button[command=show-modal]");
  await until(async () => await js("return document.querySelector('dialog').open"), "dialog open");
  assert(await js("return document.activeElement.name") === "reason", "dialog: focus landed on the first field");
  await type("input[name=reason]", "\uE00C"); // Escape
  await until(async () => !(await js("return document.querySelector('dialog').open")), "dialog closed by Escape");
  await click("button[command=show-modal]");
  await until(async () => await js("return document.querySelector('dialog').open"), "dialog open again");
  await click("dialog button.lui-button-danger");
  await until(async () => (await js("return document.querySelector('.lui-flash')?.textContent")) || "").then(() => {}, () => {});
  await until(async () => /Account deleted/.test(await js("return document.querySelector('.lui-flash')?.textContent || ''")), "flash after confirm");
  assert(await js("return location.pathname") === "/dialog" && !(await js("return document.querySelector('dialog').open")), "dialog: confirm posted and the server came back");
  }

  // Popover: arrow keys walk the items, submenu opens inside, an action posts and comes back.
  await go("/popover");
  await click("button[popovertarget=lui-menu-account]");
  await until(async () => await js("return document.querySelector('#lui-menu-account').matches(':popover-open')"), "menu open");
  await type("button[popovertarget=lui-menu-account]", ""); // ArrowDown from the button
  assert(await js("return document.activeElement.querySelector('.lui-popover-text').textContent") === "Profile", "popover: ArrowDown focuses the first item");
  await js("document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true }))");
  assert(await js("return document.activeElement.querySelector('.lui-popover-text').textContent") === "Settings", "popover: ArrowDown moves to the next item");
  await click("button[popovertarget=lui-menu-account-theme]");
  await until(async () => await js("return document.querySelector('#lui-menu-account-theme').matches(':popover-open') && document.querySelector('#lui-menu-account').matches(':popover-open')"), "submenu open with parent");
  await click("#lui-menu-account form button");
  await until(async () => /Signed out/.test(await js("return document.querySelector('.lui-flash')?.textContent || ''")), "flash after the action");

  // Flash: saving with notifications off stacks ok + warn; ok fades by CSS; dismiss clears both.
  await go("/settings?tab.settings=1");
  await click(".lui-tabs-panel[data-state=active] button[type=submit]");
  await until(async () => (await js("return document.querySelectorAll('.lui-flash-item').length")) === 2, "flash: ok and warn stacked");
  assert(await js("return getComputedStyle(document.querySelector('.lui-flash-ok')).animationName") === "lui-flash-hide", "flash: ok auto-hides by CSS animation");
  assert(await js("return getComputedStyle(document.querySelector('.lui-flash-warn')).animationName") === "none", "flash: warn stays");
  await click(".lui-flash-warn .lui-flash-dismiss");
  await until(async () => (await js("return document.querySelectorAll('.lui-flash-item').length")) === 0, "flash: dismiss link clears the stack");

  // Command palette: the popover opens with the caret in the box; an exact name redirects.
  await go("/palette");
  await click("main .lui-palette-open");
  await until(async () => await js("return document.querySelector('#cmd').matches(':popover-open') && document.activeElement.name === 'q'"), "palette: opens focused");
  await type("#cmd input[name=q]", "Toasts" + ENTER);
  // WebKitGTK 2.52 gives the first Enter to the field's open <datalist> list (it closes
  // it) and sends no keypress; the second one submits the form (FINDINGS, M58).
  if (BROWSER === "webkit") {
    await sleep(500);
    if ((await js("return location.pathname")) === "/palette") {
      skip("palette: one Enter goes to the page", "the first Enter closes the datalist suggestions, the second submits");
      await type("#cmd input[name=q]", ENTER);
    }
  }
  await until(async () => (await js("return location.pathname")) === "/toast", "palette: exact name goes to its page");

  // Toasts: posted, stacked in the corner, calm ones fade, danger stays.
  await click("button[value=all]");
  await until(async () => (await js("return document.querySelectorAll('.lui-toast').length")) === 3, "toasts: three stacked");
  assert(await js("return getComputedStyle(document.querySelector('.lui-toasts')).position") === "fixed", "toasts: out of the flow");
  assert(await js("return getComputedStyle(document.querySelector('.lui-toast-ok')).animationName") === "lui-toast-out", "toasts: ok fades");
  assert(await js("return getComputedStyle(document.querySelector('.lui-toast-danger')).animationName") === "none", "toasts: danger stays");

  // Range: output mirrors while moving, before any submit.
  await go("/inputs");
  await type("#f-volume", ""); // ArrowRight
  assert((await text(".lui-range output")) !== "40", "range: output mirrors the slider live");
  await type("#f-price_max", ""); // ArrowLeft
  assert((await text("output[for=f-price_max]")) === "75", "range pair: the high thumb mirrors into its own output");
  assert(await js("return document.querySelector('#f-volume').style.getPropertyValue('--lui-range-fill')") !== "40%", "range: the track's fill follows the thumb");
  assert(await js("return document.querySelector('.lui-range-track').style.getPropertyValue('--lui-range-hi')") === "75%", "range pair: the fill ends at the high thumb");
  // One-time code: the ringed cell follows the digits typed.
  await go("/otp");
  await type("#f-code", "123");
  assert(await js("return document.querySelector('#f-code').style.getPropertyValue('--lui-otp-at')") === "3", "otp: the active cell moves as digits are typed");
  await type("#f-code", "456");
  assert(await js("return document.querySelector('#f-code').scrollLeft") === 0, "otp: a full code stays in its cells (the field does not scroll)");
  await go("/inputs");
  // Select: typing in the filter re-renders the options through a GET, nothing is saved.
  await type("input[name=country-q]", "jap");
  await until(async () => (await js("return [...document.querySelectorAll('#f-country option')].map(o => o.value).join()")) === "es,jp", "filtered to Japan plus the selected Spain");
  assert(await js("return location.search").then(q => q.includes("country-q=jap")), "select: the filter is a GET in the URL");
  assert(await navigations() === 1, "select: filtered in place");
  await click(".lui-color-presets button[value='#b3261e']");
  await until(async () => (await js("return document.querySelector('.lui-color-presets button[aria-pressed=true]')?.value")) === "#b3261e", "preset saved");
  assert(/Inputs saved/.test(await js("return document.querySelector('.lui-flash')?.textContent || ''")), "color: a preset posts the form");

  // Number: the up stepper steps the field in place, nothing is sent (M40c).
  await go("/number?qty=3");
  await click(".lui-input-group:has(#f-qty) [data-lui=steppers] button");
  assert(await js("return document.querySelector('#f-qty').value") === "4", "number: the up stepper steps in place");
  assert(await navigations() === 1 && (await js("return location.search")) === "?qty=3", "number: no request");
  // Password: the reveal button the script shows switches the field to text and back.
  await go("/field");
  assert(await js("return getComputedStyle(document.querySelector('.lui-input-reveal')).display") !== "none", "reveal: the script shows the button");
  await click(".lui-input-reveal button");
  assert(await js("return document.querySelector('#f-password').type") === "text", "reveal: the password shows");
  assert(await js("return document.querySelector('.lui-input-reveal button').getAttribute('aria-pressed')") === "true", "reveal: the button is pressed");

  // Button: Tab onto the primary button (past the stage toggles); the keyboard focus ring is a 3px outline (Blitz
  // cannot check this: :focus-visible never matches there, blitz#839).
  await go("/button");
  await js("document.querySelector('.lui-back').focus()");
  const tab = () => wd("POST", S + "/actions", { actions: [{ type: "key", id: "kb", actions: [{ type: "keyDown", value: "\ue004" }, { type: "keyUp", value: "\ue004" }] }] });
  for (let i = 0; i < 40 && !(await js("return document.activeElement.matches('.lui-button-primary')")); i++) await tab();
  assert(await js("return document.activeElement.matches('.lui-button-primary:focus-visible')"), "button: reached by Tab, :focus-visible");
  assert(await js("return getComputedStyle(document.activeElement).outlineWidth") === "3px", "button: the focus ring is a 3px outline");

  // Table: edit a row in place; Save posts, the redirect comes back with the new value.
  // Priorities: every column at this width, none hidden behind the narrow base.
  await go("/table?per.files=5");
  await wd("POST", S + "/window/rect", { width: 1400, height: 700 });
  await until(async () => await js("return [...document.querySelectorAll('#lui-table-files th.lui-table-p2, #lui-table-files th.lui-table-p3')].every(c => getComputedStyle(c).display === 'table-cell') && [...document.querySelectorAll('#lui-table-files .lui-table-more')].every(m => getComputedStyle(m).display === 'none')"), "table: a wide table shows its priority columns");
  assert(await js("return document.querySelectorAll('#lui-table-files th.lui-table-p2, #lui-table-files th.lui-table-p3').length > 0"), "table: a wide table shows its priority columns and no lines under the first cell");
  assert(await js("var cols = [...document.querySelectorAll('#lui-table-files col.lui-table-p2, #lui-table-files col.lui-table-p3')]; return cols.length > 0 && cols.every(c => getComputedStyle(c).display === 'table-column')"), "table: a shown priority column's <col> is still a column, not a cell");
  await wd("POST", S + "/window/rect", { width: 400, height: 700 });
  await until(async () => await js("return [...document.querySelectorAll('#lui-table-files th.lui-table-p2, #lui-table-files th.lui-table-p3')].every(c => getComputedStyle(c).display === 'none') && getComputedStyle(document.querySelector('#lui-table-files .lui-table-more')).display === 'grid'"), "table: a narrow table hides them");
  assert(true, "table: a narrow table hides its priority columns and lists their values under the first cell");
  await wd("POST", S + "/window/rect", { width: 1000, height: 700 });
  await go("/table?per.files=5&edit.files=src/build.rs");
  await js("const i = document.querySelector('.lui-table-edit-input'); i.value = 'rust'");
  await click(".lui-table-editing .lui-button-primary");
  await until(async () => /Saved src\/build.rs/.test(await js("return document.querySelector('.lui-flash')?.textContent || ''")), "table: row saved");
  assert(await js("return !document.querySelector('.lui-table-edit-input') && [...document.querySelectorAll('td')].some(td => td.textContent.trim() === 'rust')"), "table: an edited row is saved and shown");

  // Upload: a real file through the enhancement script (XMLHttpRequest, progress bar), in place.
  await go("/upload");
  await type(".lui-upload-input", process.cwd() + "/loco-ui/src/upload.rs");
  await click(".lui-upload-form .lui-button-primary");
  await until(async () => /Uploaded 1/.test(await js("return document.querySelector('.lui-flash')?.textContent || ''")), "upload: the file arrived");
  assert(await js("return [...document.querySelectorAll('.lui-upload-name')].some(n => n.textContent.trim() === 'upload.rs')"), "upload: the list shows what the server kept");
  assert(await navigations() === 1, "upload: sent in place, no reload");

  // Kanban: an arrow posts the move; the card lands in the next column in place.
  await go("/kanban");
  const board = "const b = document.querySelector('.lui-kanban-board'); return b.scrollWidth > b.clientWidth";
  assert(await js(board), "kanban: in a narrow board (under 48rem) the columns snap and scroll");
  await wd("POST", S + "/window/rect", { width: 1400, height: 700 });
  assert(!(await js(board)), "kanban: in a wide board the three columns share the width, nothing to scroll");
  await wd("POST", S + "/window/rect", { width: 1000, height: 700 });
  await click(".lui-kanban-card:has(input[value=docs]) button[value=doing]");
  await until(async () => await js("return !!document.querySelector('.lui-kanban-column:nth-child(2) input[value=docs]')"), "kanban: card moved");
  assert(await navigations() === 1, "kanban: moved in place, no reload");
  await sleep(600); // let the card's view transition finish before the next click
  await click(".lui-kanban-card:has(input[value=docs]) button[value=todo]");
  await until(async () => await js("return !!document.querySelector('.lui-kanban-column:nth-child(1) input[value=docs]')"), "kanban: card moved back");
  assert(true, "kanban: and back again");

  // Sortable list: dragging the first task by its grip below the third posts to=2 and the
  // list is replaced in place; the order survives a reload; an arrow moves it one place.
  await go("/sortable");
  const order = () => js("return [...document.querySelectorAll('.lui-sortable-item input[name=item]')].map(i => i.value).join()");
  await js("document.querySelector('.lui-sortable').dataset.old = '1'");
  await js(`const items = [...document.querySelectorAll('.lui-sortable-item')], a = items[0], b = items[2], dt = new DataTransfer();
    const r = b.getBoundingClientRect(), ev = (el, type, y) => el.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: dt, clientY: y }));
    a.querySelector('.lui-sortable-grip').dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }));
    ev(a, 'dragstart'); ev(b, 'dragover', r.bottom - 2); ev(b, 'drop'); ev(a, 'dragend');`);
  // The drag already reorders the rows, so wait for the server's list to replace the old one.
  await until(async () => (await js("return !document.querySelector('.lui-sortable[data-old]')")) && (await order()).startsWith("api,tests,design"), "sortable: the drop posted the new place");
  assert(await navigations() === 1, "sortable: dragged in place, no reload");
  await go("/sortable");
  assert((await order()).startsWith("api,tests,design"), "sortable: the order survives a reload");
  await click(".lui-sortable-item:has(input[value=design]) button[value='1']");
  await until(async () => (await order()).startsWith("api,design,tests"), "sortable: the up arrow moved it one place");
  assert(true, "sortable: and one place up with the arrow");

  // Resizable panes: the separator drags with the pointer and moves with the arrow keys; the
  // size lands in the URL without a load, and the cookie has it on the next visit.
  await wd("POST", S + "/window/rect", { width: 1280, height: 800 });
  await go("/resizable");
  const share = () => js("return document.querySelector('.lui-stage .lui-resizable-handle').getAttribute('aria-valuenow')");
  const pane = () => js("const r = document.querySelector('.lui-stage .lui-resizable'), p = r.querySelector('.lui-resizable-pane'); return Math.round(p.getBoundingClientRect().width * 100 / r.getBoundingClientRect().width)");
  assert(await share() === "40", "resizable: starts at the value the route gave");
  assert(await js("const h = document.querySelector('.lui-stage .lui-resizable-handle'); return h.tabIndex === 0 && getComputedStyle(document.querySelector('.lui-stage .lui-resizable-step')).display === 'none'"), "resizable: with the script the separator takes the focus and the step links are hidden");
  const [bx, by, bw] = await js("const h = document.querySelector('.lui-stage .lui-resizable-handle').getBoundingClientRect(), r = document.querySelector('.lui-stage .lui-resizable').getBoundingClientRect(); return [Math.round(h.x + h.width / 2), Math.round(h.y + h.height / 2), r.width]");
  await wd("POST", S + "/actions", { actions: [{ type: "pointer", id: "mouse", parameters: { pointerType: "mouse" }, actions: [
    { type: "pointerMove", x: bx, y: by }, { type: "pointerDown", button: 0 },
    { type: "pointerMove", x: Math.round(bx + bw * 0.2), y: by, duration: 50 }, { type: "pointerUp", button: 0 }] }] });
  await until(async () => Math.abs((await share()) - 60) <= 1 && Math.abs((await pane()) - 60) <= 2, "resizable: dragging the separator a fifth of the width makes the first pane 60%");
  await until(async () => /size\.files=(59|60|61)/.test(await js("return location.search")), "resizable: the size is in the URL");
  assert(await navigations() === 1, "resizable: dragged in place, no reload");
  const arrow = (key) => wd("POST", S + "/actions", { actions: [{ type: "key", id: "kb", actions: [{ type: "keyDown", value: key }, { type: "keyUp", value: key }] }] });
  await arrow("\ue011"); // Home
  assert(await share() === "20", "resizable: Home goes to the minimum");
  await arrow("\ue014"); // ArrowRight
  assert(await share() === "30", "resizable: ArrowRight adds a step");
  await until(async () => (await js("return location.search")).includes("size.files=30"), "resizable: the keys name the size in the URL");
  await until(async () => (await js("return document.cookie")).includes("size.files=30"), "resizable: the cookie has the size");
  await go("/resizable");
  assert(await share() === "30", "resizable: the size survives a visit without the query");

  // Calendar: the next-month link swaps the calendar in place; picking a day follows.
  await go("/calendar?month.day=2026-09");
  await click("#lui-calendar-day a[aria-label='Next month']");
  await until(async () => (await text("#lui-calendar-day .lui-calendar-title")) === "October 2026", "calendar: next month");
  assert(await navigations() === 1 && (await js("return location.search")).includes("month.day=2026-10"), "calendar: month changed in place, URL follows");
  await click("#lui-calendar-day a[href*='day=2026-10-15']");
  await until(async () => await js("return !!document.querySelector('.lui-calendar-picked[href*=\"2026-10-15\"]')"), "calendar: day picked");
  assert(await navigations() === 1, "calendar: a day picked in place");

  // Error summary: a refused sign-in swaps the form in place and the summary takes the focus;
  // a full load of the same answer focuses it through autofocus.
  await go("/app/signin");
  await type("#f-email", "ada@example.com");
  await type("#f-password", "short");
  await click(".lui-form-actions button");
  await until(async () => await js("return !!document.querySelector('.lui-error-summary')"), "error summary shown");
  assert(await js("return document.activeElement.closest('.lui-error-summary') !== null") && await navigations() === 1, "error summary: swapped in place and focused");
  await go("/form?errors=1");
  assert(await js("return document.activeElement.getAttribute('href')") === "#f-email", "error summary: focused on load by autofocus");

  // Playground: tick a prop, press Try, the component and its lui! line change in place.
  await go("/button?pg.Button.small=true");
  await js("document.querySelector(\"#pg-button input[name='pg.Button.danger']\").click()");
  await js("document.querySelector('#pg-button form .lui-button-primary').click()");
  await until(async () => await js("return !!document.querySelector('#pg-button .lui-playground-preview .lui-button-danger')"), "playground re-rendered");
  assert(await navigations() === 1 && (await js("return location.search")).includes("pg.Button.danger=true"), "playground: re-rendered in place, the choice in the URL");

  // Tooltip: hidden until its trigger has focus (or the pointer), then shown; named by aria-describedby.
  await go("/feedback");
  assert(await js("return getComputedStyle(document.querySelector('.lui-tooltip-text')).visibility") === "hidden", "tooltip: hidden at rest");
  await js("document.querySelector('.lui-tooltip button').focus()");
  await until(async () => (await js("return getComputedStyle(document.querySelector('.lui-tooltip-text')).visibility")) === "visible", "tooltip shows on focus");
  assert(await js("return document.activeElement.getAttribute('aria-describedby') === document.querySelector('.lui-tooltip-text').id"), "tooltip: shown on focus and named by aria-describedby");

  // Date picker: the button opens the calendar popover; a day is a radio the form posts.
  await go("/calendar?due=2026-09-24");
  await click("#f-due");
  await until(async () => await js("return document.querySelector('#f-due-calendar').matches(':popover-open')"), "date picker: popover opens");
  assert(true, "date picker: the button opens the calendar");
  await click("#f-due-calendar label:has(input[value='2026-09-25'])");
  assert(await js("return document.querySelector(\"#f-due-calendar input[value='2026-09-25']\").checked"), "date picker: clicking a day checks its radio");

  // Theme: applied in place.
  await click(".lui-theme button[value=dark]");
  await until(async () => (await js("return document.documentElement.dataset.theme")) === "dark", "theme");
  assert(await navigations() === 1, "theme: switched without a reload");

  // Copy buttons (M42): the markup carries each one `hidden` and the script shows it, on a
  // component's snippet and on a docs page's code blocks.
  await go("/dialog");
  assert(await js("return document.querySelectorAll('.lui-snippet > [data-lui=copy]:not([hidden])').length") === 1, "copy: the snippet has its button");
  await go("/start/axum");
  assert(await js("const b = document.querySelectorAll('.lui-doc-code'); return b.length > 0 && [...b].every((f) => f.querySelector('[data-lui=copy]:not([hidden]) [commandfor]'))"), "copy: every docs code block has its button");

  // Index prefetch: a component page opens from the cache with the current theme. (A copy
  // prefetched before a theme change is not reused: Vary: Cookie; checked by hand, see FINDINGS.)
  await go("/components");
  await sleep(1000);
  await click(".lui-index a[href='/dialog']");
  await until(async () => (await js("return location.pathname")) === "/dialog", "dialog opened");
  // Chrome keeps a prefetched page only as long as its cache headers allow, and these pages
  // have none (a page that depends on server state must not be reused), so there the click
  // fetches again (FINDINGS, M57).
  if (BROWSER === "chrome") skip("index: the prefetched page came from the cache", "Chrome does not reuse a prefetch that has no freshness lifetime");
  else if (BROWSER === "webkit") skip("index: the prefetched page came from the cache", "WebKit does not act on <link rel=prefetch>; the click fetches the page");
  else assert(await js("return performance.getEntriesByType('navigation')[0].transferSize") === 0, "index: the prefetched page came from the cache");
  assert(await js("return document.documentElement.dataset.theme") === "dark", "index: the cached copy follows the theme cookie");
  await click(".lui-theme button[value=auto]");
  await until(async () => (await js("return document.documentElement.dataset.theme")) === "auto", "theme back");

  // Grids lay out side by side when there is room (moved from Blitz in M34: it stacks
  // `auto-fill` tracks sized with `min(…, 100%)`).
  await wd("POST", S + "/window/rect", { width: 1000, height: 700 });
  const sideBySide = (a, b) => js("const [p, q] = [arguments[0], arguments[1]].map((s) => document.querySelector(s).getBoundingClientRect()); return Math.abs(p.top - q.top) < 1 && q.left > p.left && Math.abs(p.height - q.height) < 1", a, b);
  await go("/card");
  assert(await js("const [p, q] = ['.lui-grid > .lui-card:nth-child(1)', '.lui-grid > .lui-card:nth-child(2)'].map((s) => document.querySelector(s).getBoundingClientRect()); return Math.abs(p.top - q.top) < 1 && q.left > p.left"), "card: two cards side by side at 1000px");
  await go("/layout");
  assert(await js("const [p, q] = ['.lui-grid > :nth-child(1)', '.lui-grid > :nth-child(2)'].map((s) => document.querySelector(s).getBoundingClientRect()); return Math.abs(p.top - q.top) < 1 && Math.abs(q.left - p.right - 8) < 1"), "layout: grid columns side by side, gap(2) is 8px");
  await go("/pricing?billing=yearly");
  assert(await sideBySide("#demo-pricing-hobby", "#demo-pricing-pro"), "pricing: tiers side by side, equal height");
  await go("/dashboard");
  // offsetTop, not the painted box: the first tile has .reveal(), which a Firefox with
  // animation-timeline: view() draws part-way through its rise.
  assert(await js("const [p, q] = ['.lui-stat-grid > :nth-child(1)', '.lui-stat-grid > :nth-child(2)'].map((s) => document.querySelector(s)); return p.offsetTop === q.offsetTop && q.offsetLeft > p.offsetLeft"), "stat: cards side by side when there is room");
  // The form is its own container (M34): side labels and an end-aligned button once it is
  // 30rem wide, which Blitz cannot show (no @container).
  await go("/form?layout=inline");
  assert(await js("const [l, i] = ['label[for=f-name]', '#f-name'].map((s) => document.querySelector(s).getBoundingClientRect()); return i.left >= l.right - 1 && Math.abs(i.top - l.top) < 20"), "form: inline labels beside the fields in a wide form");
  assert(await js("const b = document.querySelector('.lui-form-actions > .lui-button').getBoundingClientRect(), f = document.querySelector('.lui-form').getBoundingClientRect(); return Math.abs(b.right - f.right) < 1 && b.width < f.width / 2"), "form: the submit button sits at the end of a wide form");
  await go("/wizard?step.signup=1");
  assert(await js("const [a, b] = ['.lui-steps li:nth-child(1)', '.lui-steps li:nth-child(2)'].map((s) => document.querySelector(s).getBoundingClientRect()); return Math.abs(a.top - b.top) < 1 && b.left > a.right - 1"), "wizard: the steps lie in a row in a wide container");

  // The description list is its own container (M36): from 30rem every term sits in one shared
  // column (subgrid) with its detail's top on the same line, even when the detail is a badge,
  // a button or empty.
  await go("/description-list");
  assert(await js(`const rows = [...document.querySelector('.lui-description-list').children].map((r) => [r.querySelector('dt'), r.querySelector('dd')].map((e) => e.getBoundingClientRect()));
    const [dt0, dd0] = rows[0];
    return rows.every(([t, d]) => Math.abs(t.left - dt0.left) < 1 && Math.abs(t.right - dt0.right) < 1 && Math.abs(d.left - dd0.left) < 1 && Math.abs(t.top - d.top) < 1.5)`), "description list: one term column, each term level with its detail");
  await go("/blocks/record");
  assert(await js("const [t, d] = ['.lui-record-fields dt', '.lui-record-fields dd'].map((s) => document.querySelector(s).getBoundingClientRect()); return d.left > t.right && Math.abs(t.top - d.top) < 1"), "record page: fields side by side in the card");

  // Beside other tools (docs/beside.md): Tailwind, htmx and Alpine loaded into a demo page,
  // each with the enhancement script running, under the demo's Content-Security-Policy. The
  // demo ships one script, so this driver puts the other in, as it does axe. Any uncaught
  // error, rejected promise or policy violation fails.
  const tool = (file) => readFileSync(new URL("./node_modules/" + file, import.meta.url), "utf8");
  // WebKitWebDriver holds a string evaluated from an injected script to the page's policy
  // (no 'unsafe-eval'), where geckodriver and chromedriver let it through. There the
  // source is written into the injected script itself, which the policy does not cover.
  const inline = BROWSER === "webkit";
  const evaluate = (source) => inline ? `(function () {\n${source}\n}).call(window);` : "(0, eval)(arguments[0]);";
  const load = (source) => wd("POST", S + "/execute/sync", {
    args: inline ? [] : [source],
    script: `const note = (m) => { document.documentElement.dataset.errors = (document.documentElement.dataset.errors || "") + m + "\\n"; };
      addEventListener("error", (e) => note(e.message));
      addEventListener("unhandledrejection", (e) => note(String(e.reason)));
      addEventListener("securitypolicyviolation", (e) => note("csp: " + e.violatedDirective));
      ${evaluate(source)}`,
  });
  const errors = () => js("return document.documentElement.dataset.errors || ''");
  const style = (css, prop) => js("return getComputedStyle(document.querySelector(arguments[0]))[arguments[1]]", css, prop);
  const requests = (kind) => js("return performance.getEntriesByType('resource').filter((r) => r.initiatorType === arguments[0] && r.name.includes('sort.files')).length", kind);
  const sorted = async () => (await js("return document.querySelector('.lui-table th[aria-sort]')?.textContent.trim()")) === "Size▲";
  const sort = "document.querySelector(\".lui-table th a[href*='sort.files=size']\").click()";

  // Tailwind 4, its browser build. Imported without Preflight, a component keeps its look
  // and a utility class on it wins; with Preflight (the default import) the button loses
  // its padding and border, which is why the page says to leave it out.
  const tailwind = async (css) => {
    await go("/button");
    const before = [await style("main .lui-button", "paddingLeft"), await style("main h1", "fontSize")];
    await js(`const s = document.createElement("style"); s.type = "text/tailwindcss"; s.textContent = arguments[0]; document.head.append(s);
      const d = document.createElement("div"); d.id = "tw"; d.className = "pl-8"; document.querySelector("main").append(d);`, css);
    await load(tool("@tailwindcss/browser/dist/index.global.js"));
    await until(async () => (await style("#tw", "paddingLeft")) === "32px", "Tailwind compiled its utilities");
    return before;
  };
  let [padding, heading] = await tailwind('@import "tailwindcss/theme.css" layer(theme); @import "tailwindcss/utilities.css" layer(utilities);');
  assert(await style("main .lui-button", "paddingLeft") === padding && await style("main .lui-button", "borderTopWidth") === "1px" && await style("main h1", "fontSize") === heading, "Tailwind without Preflight: buttons and headings keep their look");
  await js("document.querySelector('main .lui-button').classList.add('p-8', 'rounded-none')");
  await until(async () => (await style("main .lui-button", "paddingLeft")) === "32px", "a utility on a button");
  assert(await style("main .lui-button", "borderTopLeftRadius") === "0px", "Tailwind: a utility class wins over the component's rule");
  assert(await errors() === "", "Tailwind: no error beside the script");
  [padding] = await tailwind('@import "tailwindcss";');
  assert(padding !== "0px" && await style("main .lui-button", "paddingLeft") === "0px" && await style("main .lui-button", "borderTopWidth") === "0px", "Tailwind with Preflight: its reset beats the components (the documented collision)");

  // htmx 2. Unmarked, it leaves a swap root to the script: one fetch, no reload. An element
  // with hx-get works on the same page.
  await go("/table");
  await js(`const b = document.createElement("button"); b.id = "hx"; b.type = "button"; b.setAttribute("hx-get", "/button"); b.setAttribute("hx-select", "h1"); b.setAttribute("hx-target", "#hx-out");
    const o = document.createElement("div"); o.id = "hx-out"; document.querySelector("main").append(b, o);`);
  await load(tool("htmx.org/dist/htmx.min.js"));
  await js(sort);
  await until(sorted, "sorted beside htmx");
  assert(await requests("fetch") === 1 && await requests("xmlhttprequest") === 0 && await navigations() === 1, "htmx: a swap root is still the script's, one request");
  await js("document.querySelector('#hx').click()");
  await until(async () => (await js("return document.querySelector('#hx-out').textContent")) === "Buttons and badges", "hx-get answered");
  assert(await errors() === "", "htmx: no error beside the script");
  // hx-boost on the body: htmx cancels the click and the script stands back, so the page is
  // fetched once, by htmx. The script's own behaviour still works in the body htmx put in.
  await go("/table");
  await js("document.body.setAttribute('hx-boost', 'true')");
  await load(tool("htmx.org/dist/htmx.min.js"));
  await js(sort);
  await until(sorted, "sorted through hx-boost");
  assert(await requests("xmlhttprequest") === 1 && await requests("fetch") === 0, "htmx: a boosted link is fetched once, by htmx");
  assert(await errors() === "", "htmx: no error with hx-boost");

  // Alpine 3, the CSP build (the standard build evaluates strings, which the policy
  // refuses). State outside a swap root survives a swap.
  await go("/table");
  await js(`const d = document.createElement("div"); d.id = "alpine"; d.setAttribute("x-data", "{ n: 1 }");
    d.innerHTML = '<button type="button" x-on:click="n++">+</button><output x-text="n"></output>'; document.querySelector("main").prepend(d);`);
  await load(tool("@alpinejs/csp/dist/cdn.min.js"));
  await js("document.querySelector('#alpine button').click()");
  await until(async () => (await js("return document.querySelector('#alpine output').textContent")) === "2", "Alpine counted");
  await js(sort);
  await until(sorted, "sorted beside Alpine");
  assert(await js("return document.querySelector('#alpine output').textContent") === "2" && await navigations() === 1, "Alpine: its state outside a swap root survives the swap");
  assert(await errors() === "", "Alpine (CSP build): no error beside the script");

  // Accessibility: axe-core on every route, as each visitor variant sees it.
  // Runs in the page: load axe, check, answer the violations. One pattern is let through
  // (FINDINGS, M29): the <button><selectedcontent> of a customisable select, which Firefox
  // cannot fill and only gets here because the check forces the capability cookie.
  // Two more are let through by route (FINDINGS, M50): the index repeats landmark names
  // because it shows every component's preview on one page, and /stream's skip link sits in
  // the shadow root the page streams into, where axe does not take it for a skip link.
  // Entry transitions (M30 motion) are jumped to their end first, so contrast is read on the
  // settled page, not mid-fade; long or looping animations (toast timers, marquee) are left.
  // A scroll-driven one (.reveal(), where the browser has view timelines) is cancelled: it
  // has no end to jump to, and without it the tile is as it is once scrolled into view.
  function audit(source, done) {
    if (source) (0, eval)(source);
    for (const a of document.getAnimations()) {
      if (a.timeline && a.timeline !== document.timeline) { a.cancel(); continue; }
      const end = a.effect && a.effect.getComputedTiming().endTime;
      if (end !== undefined && end < 1000) a.finish();
    }
    axe.run(document, { resultTypes: ["violations"] }).then((r) => done(r.violations.map((v) => {
      const nodes = v.nodes.filter((n) => !(v.id === "button-name" && /<selectedcontent/.test(n.html)));
      return nodes.length ? { id: v.id, impact: v.impact, help: v.help, nodes: nodes.slice(0, 3).map((n) => n.target.join(" ")) } : null;
    }).filter(Boolean)), (e) => done([{ id: "axe-error", impact: "critical", help: String(e), nodes: [] }]));
  }
  const axe = readFileSync(new URL("./node_modules/axe-core/axe.min.js", import.meta.url), "utf8");
  const lib = readFileSync(new URL("../demo/src/lib.rs", import.meta.url), "utf8");
  const paths = [...lib.slice(lib.indexOf("pub const PATHS")).split("];")[0].matchAll(/"([^"]+)"/g)].map((m) => m[1]);
  const caps = {
    modern: "lui-cap-probed=1; lui-cap-invokers=1; lui-cap-anchor=1; lui-cap-details_content=1; lui-cap-view_transitions=1; lui-cap-popover=1; lui-cap-light_dark=1; lui-cap-streaming_dsd=1; lui-cap-base_select=1; lui-cap-interest_invokers=1",
    old: "lui-cap-probed=1",
  };
  const setCookies = async (pairs) => {
    await wd("DELETE", S + "/cookie");
    // WebKitWebDriver answers Add Cookie with success and stores nothing; there the page
    // writes them (they are plain cookies of the page's own origin).
    if (BROWSER === "webkit") return js("arguments[0].split('; ').forEach(function (c) { document.cookie = c + '; path=/'; })", pairs);
    for (const pair of pairs.split("; ")) {
      const [name, value] = pair.split("=");
      await wd("POST", S + "/cookie", { cookie: { name, value, path: "/" } });
    }
  };
  let serious = [], minor = 0;
  for (const [variant, cookie] of Object.entries(caps)) {
    for (const theme of ["light", "dark"]) {
      await go("/caps");
      await setCookies(`${cookie}; theme=${theme}`);
      for (const path of paths) {
        await go(path);
        const found = await wd("POST", S + "/execute/async", {
          args: inline ? [] : [axe],
          script: inline
            ? evaluate(axe) + "(" + audit + ")(null, arguments[arguments.length - 1]);"
            : "(" + audit + ")(arguments[0], arguments[arguments.length - 1]);",
        });
        for (const v of found) {
          if (((path === "/" || path === "/components") && v.id === "landmark-unique") || (path === "/stream" && v.id === "region")) continue;
          if (v.impact !== "minor") serious.push(`${path} [${variant}, ${theme}] ${v.impact} ${v.id}: ${v.help} at ${v.nodes.join(", ")}`);
          else minor++;
        }
      }
    }
  }
  if (serious.length) console.error(serious.join("\n"));
  assert(serious.length === 0, `axe: no moderate, serious or critical violations on ${paths.length} routes x 2 caps x 2 themes (${minor} minor)`);

  // No page scrolls sideways at 320 px (M34): the document may not be wider than its
  // viewport. Inner scrollers (a table body, a tab list, the kanban board) are fine; only the
  // page counts. WebDriver will not make a window narrower than 500 px and the demo refuses
  // to be framed (`frame-ancestors 'none'`), so each route is fetched and its HTML loaded into
  // a 320 px `srcdoc` iframe, whose media and container queries see 320. Both capability
  // variants, since the fallbacks lay out differently.
  function measure(path, done) {
    fetch(path).then((r) => r.text()).then((html) => {
      const frame = document.createElement("iframe");
      frame.style.cssText = "width: 320px; height: 900px; border: 0";
      frame.onload = () => {
        const doc = frame.contentDocument, root = doc.documentElement, edge = root.clientWidth + 0.5;
        // Name the outermost boxes that stick out, outside any scroller, to say where to look.
        const out = (el) => el.getBoundingClientRect().right > edge;
        const clipped = (el) => { for (let a = el.parentElement; a; a = a.parentElement) if (getComputedStyle(a).overflowX !== "visible") return true; return false; };
        const names = [...doc.body.querySelectorAll("*")]
          .filter((el) => out(el) && !(el.parentElement && out(el.parentElement)) && !clipped(el))
          .slice(0, 3).map((el) => el.localName + (el.className && typeof el.className === "string" ? "." + el.className.trim().split(/\s+/).join(".") : ""));
        done([frame.contentWindow.innerWidth, root.scrollWidth - root.clientWidth, names.join(", ")]);
      };
      frame.srcdoc = html;
      document.body.replaceChildren(frame);
    }, (e) => done([0, String(e)]));
  }
  // Routes still wider than 320, each until its M34 box lands; the check fails when one of
  // them fits, so the entry is removed with the fix. Empty by the M34 wrap-up.
  const pending = {};
  const wide = [];
  let inner = 0;
  for (const [variant, cookie] of Object.entries(caps)) {
    await go("/caps");
    await setCookies(cookie);
    for (const path of paths) {
      await go("/caps");
      const [width, over, where] = await wd("POST", S + "/execute/async", {
        args: [path],
        script: "(" + measure + ")(arguments[0], arguments[arguments.length - 1]);",
      });
      inner = width;
      if (pending[path]) {
        if (over === 0) wide.push(`${path} [${variant}]: fits now, remove it from pending (${pending[path]})`);
      // One pixel is rounding, not a page that scrolls: the CI runner's fonts put the index's
      // OTP field and popover card a sub-pixel past 320 that rounds up to 1.
      } else if (over > 1) wide.push(`${path} [${variant}]: ${over}px wider than ${width} (${where})`);
    }
  }
  if (wide.length) console.error(wide.join("\n"));
  assert(inner === 320 && wide.length === 0, `320px: no page scrolls sideways on ${paths.length} routes x 2 caps (frame ${inner}px; ${Object.keys(pending).length} pending M34 boxes)`);

  // Keyboard (M46): Escape closes each overlay the KEYS say it closes, with real key presses
  // (WebDriver actions), modern capabilities.
  const press = (key) => wd("POST", S + "/actions", { actions: [{ type: "key", id: "kb", actions: [{ type: "keyDown", value: key }, { type: "keyUp", value: key }] }] });
  await go("/caps");
  await setCookies(caps.modern);
  // M58: each is opened from the keyboard too (focus on its button, Enter), focus goes into
  // a dialog, and after Escape it is back on the button that opened it.
  const overlays = [
    ["/dialog", "main button[commandfor=confirm][command=show-modal]", "#confirm", "dialog"],
    ["/popover", "main button[popovertarget=lui-menu-account]", "#lui-menu-account", "menu"],
    ["/dialog", "main button[commandfor=filters][command=show-modal]", "#filters", "drawer"],
    ["/popover-card", "main button[popovertarget=share]", "#share", "popover card"],
    ["/context-menu", "main button[popovertarget=ctx-report-pdf]", "#ctx-report-pdf", "context menu"],
    ["/hover-card", "main button[popovertarget=lui-hover-card-ada]", "#lui-hover-card-ada", "hover card"],
    ["/palette", "main .lui-palette-open", "#cmd", "command palette"],
  ];
  const isOpen = (sel) => js("var e = document.querySelector(arguments[0]); return e.localName === 'dialog' ? e.open : e.matches(':popover-open')", sel);
  for (const [path, trigger, panel, name] of overlays) {
    await go(path);
    // The forced cookies ask for popover="hint", which an engine without it treats as
    // "manual" (no Escape). Its own visitors never get that variant: it is not detected.
    if (await js("var p = document.querySelector(arguments[0]); return p.getAttribute('popover') === 'hint' && p.popover !== 'hint'", panel)) {
      skip(`keyboard: Escape closes the ${name}`, "no popover=hint in this engine; the server only sends it on a detected capability");
      continue;
    }
    await click(trigger);
    await until(() => isOpen(panel), `${name} open`);
    await press("\ue00c");
    await until(async () => !(await isOpen(panel)), `${name} closed by Escape`);
    assert(true, `keyboard: Escape closes the ${name}`);
    await js("document.querySelector(arguments[0]).focus()", trigger);
    await press(ENTER);
    await until(() => isOpen(panel), `${name} opened by Enter`);
    const inside = await js("var p = document.querySelector(arguments[0]); return p.localName !== 'dialog' || p.contains(document.activeElement)", panel);
    await press("\ue00c");
    await until(async () => !(await isOpen(panel)), `${name} closed by Escape after Enter`);
    assert(inside && await js("return document.activeElement === document.querySelector(arguments[0])", trigger), `keyboard: Enter opens the ${name}${panel && inside ? "" : " (focus stayed outside it)"}, Escape puts focus back on its button`);
  }
  // In a menu the arrow keys move between the items (the script), and Escape from an item
  // still puts focus back on the button.
  await go("/popover");
  await js("document.querySelector('main button[popovertarget=lui-menu-account]').focus()");
  await press(ENTER);
  await until(() => isOpen("#lui-menu-account"), "menu opened by Enter");
  await press("\ue015");
  const onItem = await js("return !!document.activeElement.closest('#lui-menu-account')");
  await press("\ue00c");
  await until(async () => !(await isOpen("#lui-menu-account")), "menu closed from an item");
  assert(onItem && await js("return document.activeElement.matches('main button[popovertarget=lui-menu-account]')"), "keyboard: Arrow Down moves into the menu, Escape from an item puts focus back on its button");
  {
    // The same menu without popover support: a <details>, closed by the script.
    await go("/caps");
    await setCookies(caps.old);
    await go("/popover");
    await js("document.querySelector('main #lui-menu-account > summary').focus()");
    await press(ENTER);
    await until(() => js("return document.querySelector('main #lui-menu-account').open"), "menu fallback opened by Enter");
    await press("\ue004");
    const within = await js("return !!document.activeElement.closest('#lui-menu-account') && document.activeElement.localName !== 'summary'");
    await press("\ue00c");
    await until(async () => !(await js("return document.querySelector('main #lui-menu-account').open")), "menu fallback closed by Escape");
    assert(within && await js("return document.activeElement === document.querySelector('main #lui-menu-account > summary')"), "keyboard: the menu's <details> fallback opens with Enter, Tab goes into it, Escape puts focus back on its summary");
    // A dialog without invoker commands is a page load (`?dialog=confirm`): it comes open,
    // and its close link, reached by Tab, leads back to the page without it.
    await go("/dialog?dialog=confirm");
    assert(await js("return document.querySelector('#confirm').open"), "keyboard: without invoker commands the dialog comes open from the server");
    await go("/caps");
    await setCookies(caps.modern);
  }

  // Keyboard: without popover support the script closes the <details> fallback on Escape.
  await go("/caps");
  await setCookies(caps.old);
  await go("/popover-card");
  await click("main details.lui-popover-card-details > summary");
  await until(() => js("return document.querySelector('main details.lui-popover-card-details').open"), "popover card fallback open");
  await press("\ue00c");
  await until(async () => !(await js("return document.querySelector('main details.lui-popover-card-details').open")), "fallback closed by Escape");
  assert(await js("return document.activeElement.localName === 'summary'"), "keyboard: Escape closes a popover's <details> fallback and focuses its summary");
  await go("/caps");
  await setCookies(caps.modern);

  // Keyboard: Enter in a field presses the form's main button, not a Skip or decrement
  // that comes first in the markup (a hidden default button leads the form).
  await go("/wizard");
  if (!(await js("return !!document.querySelector('input[name=name]')"))) {
    await click(".lui-wizard-resume a");
    await until(() => js("return !!document.querySelector('input[name=name]')"), "wizard back at its first step");
  }
  await type("input[name=name]", "Ada");
  await type("input[name=email]", "ada@lovelace.dev" + ENTER);
  await until(() => js("return !!document.querySelector('input[name=topics]')"), "wizard on its optional step");
  await type("input[name=topics]", "rust" + ENTER);
  await until(() => js("return !!document.querySelector('.lui-wizard-review')"), "wizard on its review step");
  assert((await text(".lui-wizard-review")).includes("rust"), "keyboard: Enter on an optional wizard step goes on with its answers, not Skip");
  await go("/counter");
  const was = await text(".lui-counter output"), want = was === "6" ? "8" : "6";
  await js("document.querySelector('.lui-counter input[name=value]').value = ''");
  await type(".lui-counter input[name=value]", want + ENTER);
  await until(async () => (await text(".lui-counter output")) === want, `counter set to ${want} by Enter`);
  assert(true, "keyboard: Enter in a typed counter sets the value, not the decrement");

  // Keyboard: focus stays with the moved card and lands on the first new row of a pager.
  await go("/kanban");
  const moved = await js("return document.querySelector('.lui-kanban-move button').id");
  await click(".lui-kanban-move button");
  await until(() => js("return document.activeElement.closest('.lui-kanban-card') && document.activeElement.id.startsWith(arguments[0].replace(/-\\w+$/, '-'))", moved), "kanban: focus on the moved card");
  assert(true, "keyboard: after a Kanban move, focus stays on the moved card's button");
  // WebKitWebDriver sometimes answers this navigation while the page is still the board
  // (the move's swap was just applied); asked again, it goes.
  await until(async () => { await go("/list"); return (await js("return location.pathname")) === "/list"; }, "the list page opened");
  await click(".lui-pager-more");
  await until(() => js("return document.activeElement.id === 'more'"), "pager: focus on the first new row");
  assert(true, "keyboard: Load more moves focus to the first new row");

  // Keyboard: Escape hides a focused tooltip (WCAG 1.4.13), with the script.
  await go("/feedback");
  const tipShown = () => js("return getComputedStyle(document.querySelector('.lui-tooltip .lui-tooltip-text')).visibility === 'visible'");
  await js("document.querySelector('.lui-tooltip button').focus()");
  await until(tipShown, "tooltip shown on focus");
  await press("\ue00c");
  await until(async () => !(await tipShown()), "tooltip hidden by Escape");
  assert(true, "keyboard: Escape hides a focused tooltip");

  // Keyboard (M46): without the script, Tab from the top of <main> reaches every control
  // in it on each component page, under both capability variants. A control is what the
  // browser puts in the tab order and draws: links, buttons, fields, summaries and
  // tabindex=0, not disabled, not tabindex=-1, not inside a closed popover, dialog or
  // details. A radio group is one stop (the checked radio, else any). Firefox also stops on
  // scrollers; extra stops are fine, a control never reached is not.
  const site = readFileSync(new URL("../demo/src/site.rs", import.meta.url), "utf8");
  const pages = [...site.slice(site.indexOf("pub(crate) const COMPONENTS")).split("\n];")[0].matchAll(/href: "([^"]+)"/g)].map((m) => m[1]);
  const mark = () => {
    // A streamed page puts <main> inside a declarative shadow root.
    const main = document.querySelector("main") || [...document.querySelectorAll("*")].map((e) => e.shadowRoot && e.shadowRoot.querySelector("main")).find(Boolean);
    if (!main) return -1;
    window.__ktMain = main;
    // What focus may change instead of an outline: the control's shadow, border and
    // background (the OTP field's active cell), and the stroke of the shapes in it (a chart mark).
    window.__ktLook = (el) => [el, ...el.querySelectorAll("rect, circle, path")].slice(0, 4).map((e) => {
      const s = getComputedStyle(e);
      return [s.boxShadow, s.borderTopColor, s.backgroundImage, s.stroke, s.strokeWidth].join("|");
    }).join("||");
    const sel ="a[href], button, input:not([type=hidden]), select, textarea, summary, [tabindex]";
    const groups = new Map();
    let n = 0;
    for (const el of main.querySelectorAll(sel)) {
      if (el.matches(":disabled, [tabindex='-1'], [inert] *") || (el.localName === "summary" && el.parentElement.firstElementChild !== el)) continue;
      if (el.hasAttribute("tabindex") && !el.matches("a[href], button, input, select, textarea, summary") && el.tabIndex < 0) continue;
      if (!el.checkVisibility({ visibilityProperty: true })) continue;
      if (el.type === "radio" && el.name) {
        const key = (el.form ? "f" : "") + el.name;
        if (!groups.has(key)) groups.set(key, n++);
        el.dataset.kt = groups.get(key);
      } else el.dataset.kt = n++;
      el.dataset.ktLook = window.__ktLook(el);
    }
    main.focus();
    return n;
  };
  // Where focus is: null outside <main>, else the control's number ("" for a stop that is
  // not one, a scroller), whether focus can be seen there, and its name. Seen means an
  // outline at least 2px wide and not transparent on the control, or on what is drawn in
  // its place when the control itself is hidden (its label, its next sibling, a wrapper),
  // or a shadow, border, background or stroke that focus changed (M58). A range slider
  // draws its ring on the thumb, a pseudo-element computed style does not answer for
  // (`::-moz-range-thumb`, `::-webkit-slider-thumb`): it is let through by class, and the
  // screen-reader script (docs/screen-reader.md) has a line for looking at it.
  const probe = () => {
    let a = document.activeElement;
    while (a && a.shadowRoot && a.shadowRoot.activeElement) a = a.shadowRoot.activeElement;
    if (!window.__ktMain.contains(a)) return null;
    const drawn = (el) => {
      if (!el) return false;
      const s = getComputedStyle(el);
      return s.outlineStyle !== "none" && parseFloat(s.outlineWidth) >= 2 && !/transparent|, 0\)$/.test(s.outlineColor);
    };
    const up = a.parentElement;
    const seen = [a, a.nextElementSibling, a.closest("label"), up, up && up.parentElement].some(drawn)
      || (a.dataset.ktLook !== undefined && window.__ktLook(a) !== a.dataset.ktLook)
      || a.matches(".lui-range-input")
      // Chrome: focus on a part the page cannot address (a date field's picker button, a
      // carousel's ::scroll-button or ::scroll-marker). The element reported as active does
      // not match :focus then; the ring is on the part, by the component's own rule.
      || !a.matches(":focus");
    const name = a.localName + (a.id ? "#" + a.id : "") + (typeof a.className === "string" && a.className ? "." + a.className.trim().split(/\s+/)[0] : "") + (a.name ? `[name=${a.name}]` : "");
    return [(a.closest("[data-kt]") || a).dataset.kt ?? "", seen, name];
  };
  const describe = (i) => {
    const el = window.__ktMain.querySelector(`[data-kt="${i}"]`);
    return el.localName + (el.id ? "#" + el.id : "") + (el.className && typeof el.className === "string" ? "." + el.className.trim().split(/\s+/)[0] : "") + (el.name ? `[name=${el.name}]` : "") + " " + (el.textContent || el.value || "").trim().slice(0, 20);
  };
  const unreached = [];
  const disordered = [];
  const unseen = new Set();
  let stops = 0;
  for (const [variant, cookie] of Object.entries(caps)) {
    await go("/caps");
    await setCookies(cookie);
    for (const path of pages) {
      await go(path + (path.includes("?") ? "&" : "?") + "script=off");
      const total = await js("return (" + mark + ")()");
      if (total < 0) { unreached.push(`${path} [${variant}]: no <main> (${await js("return location.href")})`); continue; }
      const reached = new Set();
      let furthest = -1;
      for (let i = 0; i < total * 2 + 20; i++) {
        await tab();
        const stop = await js("return (" + probe + ")()");
        if (stop === null) break;
        const [at, seen, name] = stop;
        if (at !== "") {
          // The first visit of each control comes in the order the page is written in.
          if (!reached.has(at) && Number(at) < furthest) disordered.push(`${path} [${variant}]: ${name} (${at}) after ${furthest}`);
          furthest = Math.max(furthest, Number(at));
          reached.add(at);
          if (!seen) unseen.add(`${path} [${variant}]: ${name}`);
        }
        stops++;
      }
      for (let i = 0; i < total; i++) if (!reached.has(String(i))) unreached.push(`${path} [${variant}]: ${await js("return (" + describe + ")(arguments[0])", i)}`);
    }
  }
  // WebKitGTK leaves <input type="color"> out of the Tab order (a click or the label opens
  // its picker); nothing in the page decides that (FINDINGS, M58).
  if (BROWSER === "webkit") {
    const colours = unreached.filter((u) => u.includes("input") && u.includes(".lui-color-input"));
    if (colours.length) {
      skip(`keyboard: Tab reaches ${colours.length} colour fields`, "WebKitGTK does not stop Tab on a colour field");
      unreached.splice(0, unreached.length, ...unreached.filter((u) => !colours.includes(u)));
    }
  }
  if (unreached.length) console.error(unreached.join("\n"));
  assert(unreached.length === 0, `keyboard: without the script, Tab reaches every control on ${pages.length} component pages x 2 caps (${stops} stops)`);
  if (disordered.length) console.error(disordered.join("\n"));
  assert(disordered.length === 0, "keyboard: Tab visits the controls in the order the page is written in");
  if (unseen.size) console.error([...unseen].join("\n"));
  assert(unseen.size === 0, "keyboard: every control Tab stops on shows where focus is (an outline of 2px or more, or a changed shadow, border, background or stroke)");
} catch (e) {
  console.error("FAIL: " + e.message);
  await wd("DELETE", S).catch(() => {});
  quit(1);
}
await wd("DELETE", S);
if (failed.length) { console.error(`${failed.length} failed in ${BROWSER}`); quit(1); }
console.log("browser check OK");
quit(0);
