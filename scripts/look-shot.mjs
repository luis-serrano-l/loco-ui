#!/usr/bin/env node
// The screenshots of scripts/look.sh, taken through geckodriver as browser-check.mjs drives
// Firefox (`firefox --headless --screenshot` hangs on the development machine: FINDINGS, M58).
// One headless Firefox per colour scheme, kept for all its shots. The viewport is set
// through WebDriver BiDi (`browsingContext.setViewport`), because a window will not go
// narrower than 500 px and the look check wants 420.
// Usage: node scripts/look-shot.mjs <warm-url> < jobs
//        one job a line: scheme|width|height|file.png|url   (scheme: light or dark)
//        <warm-url> is visited first in each browser, so the server knows its capabilities.
import { spawn } from "node:child_process";
import { writeFileSync } from "node:fs";
import { setTimeout as sleep } from "node:timers/promises";
import { text as read } from "node:stream/consumers";

const DRIVER = "http://127.0.0.1:4446";
const warm = process.argv[2];
const jobs = (await read(process.stdin)).split("\n").filter(Boolean).map((line) => {
  const [scheme, width, height, file, ...url] = line.split("|");
  return { scheme, width: Number(width), height: Number(height), file, url: url.join("|") };
});
// What look.sh wrote into a profile's user.js before. Reduced motion: every duration is
// zero, so a shot never catches an opening dialog, drawer or menu at its first frame.
const PREFS = {
  light: { "layout.css.prefers-color-scheme.content-override": 1, "ui.prefersReducedMotion": 1 },
  dark: { "layout.css.prefers-color-scheme.content-override": 0, "ui.systemUsesDarkTheme": 1, "ui.prefersReducedMotion": 1 },
};

const driver = spawn("geckodriver", ["--port", "4446"], { stdio: "ignore" });
async function wd(method, path, body) {
  const res = await fetch(DRIVER + path, { method, headers: { "content-type": "application/json" }, body: body && JSON.stringify(body) });
  const json = await res.json();
  if (json.value && json.value.error) throw new Error(`${method} ${path}: ${json.value.message}`);
  return json.value;
}
async function ready(url) {
  for (let i = 0; i < 50; i++) { try { await fetch(url); return; } catch { await sleep(100); } }
  throw new Error("not reachable: " + url);
}

let failed = 0;
try {
  await ready(DRIVER + "/status");
  for (const scheme of Object.keys(PREFS)) {
    const mine = jobs.filter((job) => job.scheme === scheme);
    if (!mine.length) continue;
    const { sessionId, capabilities } = await wd("POST", "/session", { capabilities: { alwaysMatch: {
      browserName: "firefox", webSocketUrl: true, timeouts: { pageLoad: 45000 },
      "moz:firefoxOptions": { args: ["-headless"], prefs: PREFS[scheme] },
    } } });
    const S = "/session/" + sessionId;
    const socket = new WebSocket(capabilities.webSocketUrl);
    await new Promise((ok, no) => { socket.onopen = ok; socket.onerror = () => no(new Error("no BiDi socket")); });
    const waiting = new Map();
    socket.onmessage = (e) => { const m = JSON.parse(e.data); waiting.get(m.id)?.(m); waiting.delete(m.id); };
    let sent = 0;
    const bidi = (method, params) => new Promise((ok) => { waiting.set(++sent, ok); socket.send(JSON.stringify({ id: sent, method, params })); });
    const context = await wd("GET", S + "/window");
    try {
      if (warm) await wd("POST", S + "/url", { url: warm });
      for (const job of mine) {
        try {
          const set = await bidi("browsingContext.setViewport", { context, viewport: { width: job.width, height: job.height } });
          if (set.type !== "success") throw new Error("setViewport: " + set.message);
          // A reference page that never finishes loading is shot as far as it got.
          await wd("POST", S + "/url", { url: job.url }).catch((e) => { if (!/timeout/i.test(e.message)) throw e; });
          await wd("POST", S + "/execute/async", { script: "var done = arguments[arguments.length - 1]; document.fonts.ready.then(function () { requestAnimationFrame(function () { requestAnimationFrame(done); }); });", args: [] }).catch(() => {});
          writeFileSync(job.file, Buffer.from(await wd("GET", S + "/screenshot"), "base64"));
        } catch (e) {
          failed++;
          console.error(`no shot of ${job.url} (${scheme} ${job.width}): ${e.message}`);
        }
      }
    } finally {
      socket.close();
      await wd("DELETE", S).catch(() => {});
    }
  }
} finally {
  driver.kill();
}
process.exit(failed ? 1 : 0);
