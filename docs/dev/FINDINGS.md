# Findings

What the HTML/CSS platform can and cannot do for a server-rendered app with no script, as
learned building and testing this crate. Three lists first; the milestone notes with the
reasons follow. The per-component feature matrix (with per-browser versions) is generated
from `loco_ui::spec` into `spec/components.json` and README.

## 1. What works with no script

- **Dialog, popover, tabs, accordion:** open, close, exclusivity, light dismiss, Escape, focus
  trapping and the top layer all come from the platform. Zero round trips.
- **Server-side feature detection:** `@supports` beacons plus one cookie per capability let
  the server emit only the markup a browser needs. Verified Firefox 155 (all flags) and
  Chrome 109 (none).
- **Out-of-order streaming:** a declarative shadow root on `<body>` with named slots; chunks
  appended in completion order land in place. Verified with `curl -N` timings and Firefox.
- **State without a framework:** the URL holds what you look at, a cookie remembers it, POST
  changes data, `303 See Other` plus a one-shot cookie carries the flash. Reload-safe.
- **View transitions across navigations:** counters morph and lists grow without a flash in
  Chrome and Safari; Firefox navigates normally. The root does not cross-fade (see "Feel"
  below): the default 0.25 s fade made every click feel slow.
- **Validation UX:** `required`/`pattern` block bad input; `:user-invalid` styles only after
  interaction. The server re-checks and re-renders with messages.
- **Testing without a browser:** Blitz renders every route headless with real layout, so
  "it has a box and sits below the strip" is a unit test, and every route has a PNG.
- **Admin tables and multi-step forms:** sort, filter and page are links and GET forms, every
  state is a URL; a wizard is one POST per step with the entered values on the server and
  the current step in `UiState`. Verified in Firefox with and without the script.

## 2. What needs a fallback today

| Feature | Missing in | Fallback (chosen server-side from `Caps`) |
|---|---|---|
| Invoker commands (`command`/`commandfor`) | Chrome < 135, Firefox < 144, Safari < 26.2 | link to `#id` + `:target` overlay |
| Anchor positioning | Chrome < 125, Firefox < 147, Safari < 26 | UA-centred popover |
| `popover` attribute | Chrome < 114, Firefox < 125, Safari < 17 | `<details>` dropdown, no light dismiss |
| `::details-content` | Chrome < 131, Firefox < 143, Safari < 18.4 | tabs render as an accordion |
| `<details name>` | Chrome < 120, Firefox < 130, Safari < 17.2 | several sections can be open |
| `@view-transition` (cross-document) | Firefox (unshipped) | plain navigation |
| Declarative shadow DOM | Chrome < 111, Firefox < 123, Safari < 16.4 | in-order streaming, spliced in place |
| `light-dark()` | Chrome < 123, Firefox < 120, Safari < 17.5 | not used: media query + `data-theme` instead |
| First page view of any browser | everyone | the beacons have not fired yet; `Caps::ASSUMED` (popover only) |

## 3. What is impossible without script

Each of these is now covered by the optional enhancement script (`loco_ui::enhance`,
section 4). The list stays true for a browser with script disabled.

- Filtering results as you type against server data. `<datalist>` covers static suggestions;
  results update per submit. Choosing, removing (chips) and creating are links and forms, so
  they need nothing; only the arrow keys into the result list are script.
- Mirroring a slider or colour picker while it moves. The `<output>` and the swatch show the
  value the server last saved; they update on submit.
- Infinite scroll. Cumulative pages with one click per page is the ceiling.
- A modal opened on page load. `<dialog open>` is visible but not modal; only `showModal()`
  gives a backdrop and focus trap. `#id` + `:target` fakes the overlay.
- Persisting a native `<details>` toggle. The title link now fills the summary so every
  click is a navigation; an instant client-only toggle would be undone by the next render.
- Clicking faster than a document reloads. Every counter press is POST, 303, GET and a fresh
  document; a click that lands while the old one is unloading is dropped. The floor is the
  browser's reload time, tens of milliseconds on localhost, and nothing in HTML batches it.
  The transition overlay at least no longer swallows clicks (`::view-transition {
  pointer-events: none }`).
- Optimistic UI, offline behaviour, undo without a round trip.
- Drag and drop, resizable panes, canvas or charts drawn from data.
- Feature-detecting HTML attributes. CSS can only test CSS; `invokers` and `streaming_dsd`
  use CSS features that shipped in the same releases as proxies (see M1 below).

**Verdict:** content sites, admin panels, forms, settings pages and dashboards that refresh per
action need no script. Editors, real-time collaboration and per-keystroke reactions do.

## 4. What the optional script adds

One 12 KB file, no framework, no build step, `script-src 'self'` compatible. It never changes
what the server sends; it changes what the browser does with it.

- **Swap roots.** A root with `id` and `data-lui="swap"` has its forms and links fetched in the
  background; the response document is parsed and only the root (plus flash, title, theme and
  URL) is replaced, inside `document.startViewTransition` when available. Requests on one root
  are queued, so five fast counter clicks count five.
- **Targets and modes.** `data-lui-target="#id"` lets a control anywhere name its root;
  `data-lui-swap` picks outer, inner, append or prepend; `data-lui-oob` elements in the answer
  update their twin anywhere on the page. The `Lui-Enhance: 1` header lets a handler answer
  with a fragment. Without the script the same request is the full page, which shows all of it.
- **Lifecycle.** `data-lui-busy` and `aria-busy` on the root and form while a request runs,
  submit buttons disabled, a `data-lui-indicator` element shown, `--lui-busy` for the fade. A
  failed request becomes the navigation the browser would have made.
- **History.** Links push an entry, forms replace it, `data-lui-push="false"` keeps the URL and
  `data-lui-replace` rewrites the entry. Every swap stores a copy of the roots in the entry, so
  Back and Forward restore in place with no request. `lui:swap` fires after every swap.
- **Search as you type** in a combobox inside a swap root, debounced, focus and caret kept.
- **Live mirroring** of range output and colour swatch while the control moves.
- **Real modal** for the `:target` dialog fallback; light dismiss for the `<details>` popover
  fallback.

Proven by `scripts/browser-check.mjs`: headless Firefox 155 through geckodriver, asserting
`performance.getEntriesByType("navigation").length` stays at 1 across every action.

What stays impossible even with it, because the script owns no state and never runs before
the server answers: offline behaviour and retry queues; optimistic updates (the counter shows
the new value when the server says so, not on click); client-side validation beyond what
`required`, `pattern` and `:user-invalid` give; polling or server push (`data-lui-oob` only
rides on a request the user made; a `<meta http-equiv="refresh">` or a streamed page is the
no-script answer); drag and drop, keyboard shortcuts and anything driven by pointer position;
a "dirty form" warning before leaving; and restoring scroll position or form input inside a
root that Back and Forward replaced from the cached copy (the copy is the markup as swapped,
not what the user typed since).

## Notes by milestone

### M1 · Capability beacons

**One cookie per flag, not one list cookie.** The beacons load in parallel. Seven responses
each setting `lui-caps=<old list + me>` would overwrite one another and keep one flag. Separate
cookies `lui-cap-<name>=1` cannot race. The roadmap's "sets/extends a `loco-ui-caps` cookie" is
implemented as this prefix family.

**Proxies for HTML attributes** (versions from MDN browser-compat-data, September 2026):

| Flag | Real feature | Proxy `@supports` test | Error band |
|---|---|---|---|
| `invokers` | `button[command]`: Chrome 135, Firefox 144, Safari 26.2 | `selector(::picker(select))` (Chrome 135, Safari 27) or `(-moz-appearance: none) and (view-transition-class: x)` (Firefox 144) | Safari 26.2 reported as lacking invokers, gets the `:target` dialog (still works) |
| `streaming_dsd` | `<template shadowrootmode>`: Chrome 111, Firefox 123, Safari 16.4 | `selector(:popover-open)`: Chrome 114, Firefox 125, Safari 17 | Chrome 111-113, Firefox 123-124, Safari 16.4-16.x reported as lacking DSD, get in-order streaming |

Both err on the conservative side: they never claim a feature the browser lacks.

**`view_transitions` means same-document names.** `@view-transition` for cross-document
navigations is Chrome 126 / Safari 18.2 and not in Firefox; `@supports at-rule()` does not
exist in Firefox either. The flag tests `view-transition-class`, and the layout always emits
the at-rule, which browsers without it ignore.

**`light_dark` is informational.** Before M1 the theme variables used `light-dark()` and
Chrome 109 rendered unstyled buttons. A media query plus `data-theme` costs a few lines more
CSS and works everywhere.

**The first view used to be all fallbacks.** A `<meta http-equiv=refresh>` could force a reload
but would double the first-load cost for `curl` and crawlers too, so it is not done. Instead an
unprobed browser gets `Caps::ASSUMED`: `popover` only, at baseline in every engine since early
2024. Everything younger (invokers, `::details-content`, anchors) still waits for the cookie,
so the first and second page view differ only where the fallback is harmless.

**Cookie lifetime is 30 days.** No negative cache: an unsupported feature simply has no cookie,
and `probed` says the beacons ran. Once `probed` is set the beacon elements are not emitted.

### M2 · Out-of-order streaming

**The host must be an ancestor of the late chunks.** Slots only match direct light-DOM
children of the host. A per-section `<lui-slot>` host cannot receive a chunk appended at the end
of the document, so the roadmap's per-slot host became one host: `<body>`. `slot()` emits a
plain `<slot name>` inside it.

**Shadow trees do not see document stylesheets.** The page inside the shadow root needs its
own `<style>`; the slotted chunks are light DOM and need the document one. The stylesheet is
inlined twice in DSD mode (about 12 KB extra). A `<link>` to a cached `/lui.css` in both places
would cost one fetch instead; not done because the layout's contract is one inline stylesheet.

**Fallback is still streaming.** Without DSD `slot()` leaves `<!--lui-slot:id-->` and the
response is spliced in document order: the bytes before the first marker leave immediately,
each section as soon as it and its predecessors resolve. A slow first section delays the rest.

### M3 · State model

**The `lui-ui` cookie is written on GET.** Preference state has no other trigger without script:
the tab link is a GET. It is idempotent and never touches application data, which stays
POST-only. `UiState` only emits `Set-Cookie` when the query actually changed something.

**Title links versus summary toggles.** A `<summary>` toggles on click without a round trip; a
link inside it navigates. The title is the persisted link, the padding around it the instant
toggle. The open accordion title links to `open.<group>=` (close), so it always toggles too.

**"Collapse all" that did nothing.** `UiState::link(key, "")` used to drop the key from the
URL; with the key gone the cookie's memory (`open.faq=0,2`) won and every section stayed open.
Closing the open section in an exclusive accordion had the same hole. The empty value now stays
in the link as `open.faq=`: an explicit nothing beats the cookie and is remembered as such.

**Saved values are percent-encoded twice.** `Saved<T>` form-encodes the value
(`name=Ada&notify=true`) and then percent-encodes that for the cookie
(`name%3DAda%26notify%3Dtrue`), so a `#` in a colour reads `%2523` in the raw header. Tests
that look at raw `Set-Cookie` headers must expect that. `serde_urlencoded` writes a newtype
(`struct Notes(Vec<(String, String)>)`) but refuses to read one back, so `Saved` reads through
a small deserializer that unwraps newtypes (`saved.rs`).

### M4 · Blitz as the test engine

`loco-ui-test` renders any demo route through `tower::oneshot`, parses it with `blitz-html`,
resolves Stylo styles and Taffy layout, and paints it with `vello_cpu`. Every route is
screenshotted twice (modern and no-capability cookies) into `tests/shots/`. Blitz has no script
engine, so passing there is proof the page needs none.

**What Blitz 0.3.0-beta.2 cannot render, with issues:**

| Symptom here | Blitz issue |
|---|---|
| `/stream` in DSD mode renders nothing: `<template shadowrootmode>` is inert | [#923](https://github.com/DioxusLabs/blitz/issues/923) (filed), related [#889](https://github.com/DioxusLabs/blitz/issues/889), [#892](https://github.com/DioxusLabs/blitz/pull/892) |
| Theme toggle buttons stay lowercase: `text-transform: capitalize` ignored | [#924](https://github.com/DioxusLabs/blitz/issues/924) (filed) |
| The form's `type=number` field is an 18 px strip | [#925](https://github.com/DioxusLabs/blitz/issues/925) (filed) |
| Tables with `border-collapse: collapse` get a 2 px black grid on every edge | [#386](https://github.com/DioxusLabs/blitz/issues/386), [#504](https://github.com/DioxusLabs/blitz/issues/504) |
| `<dialog open>` is 114 px wide: absolutely positioned box sized by its DOM parent | [#764](https://github.com/DioxusLabs/blitz/issues/764) |
| Header reads "loco-ui· zero": leading space of a span after an inline is trimmed | [#857](https://github.com/DioxusLabs/blitz/pull/857) (open PR, whitespace collapsing across spans) |
| `/tabs` vertical strip: the panel's left rule spans one row, not the column: Blitz builds boxes only for `::before`/`::after` (`blitz-dom/src/layout/construct.rs`), so `::details-content` never gets one; the panel's own padding is what keeps the shot readable | tracked under [#119](https://github.com/DioxusLabs/blitz/issues/119) (roadmap: pseudo-elements); no dedicated issue |
| `/inputs`: selects render as an empty box (option text and `<selectedcontent>` not drawn), range inputs as a plain box with no thumb, the colour input as a blank box; the two-thumb pair shows only its track. `blitz-paint` `render/form_controls.rs` draws only checkboxes and radios. The Blitz test asserts on attributes and geometry (both thumbs share one track) instead | [#258](https://github.com/DioxusLabs/blitz/issues/258) ("Tracking: Form controls") |
| `loco-notes-edit.png` (the Loco example): the textarea and the `type=date` field are blank though the HTML carries `>Hello</textarea>` and `value="2026-10-01"`. `blitz-dom` `layout/construct.rs` `create_text_editor` seeds the editor from the `value` attribute only (a textarea's text child is ignored), and `date` is not among the input types that get an editor. `examples/loco-app/tests/pages.rs` asserts the prefilled values on the HTML instead | [#258](https://github.com/DioxusLabs/blitz/issues/258) ("Tracking: Form controls") |
| `/chart`: bars and points paint black and the labels in a serif face. `blitz-dom` `layout/construct.rs` serialises an inline `<svg>` and renders it as an image through usvg, so the page's CSS (the `--lui-*` fills and strokes) never reaches it; the chart's presentation attributes (`fill="none"`, `currentColor`, `font-family`) keep it legible. Firefox shots show the themed colours | no dedicated issue (inline SVG as an image is by design in 0.3) |
| `/table`: the sticky header cells paint at the top of the viewport, leaving an empty row in the table | `stylo_taffy::convert::position` maps `sticky` to `relative` with a `TODO`; tracked under [#389](https://github.com/DioxusLabs/blitz/issues/389) ("position sticky") |

The DSD gap is pinned by a test (`blitz_has_no_declarative_shadow_dom`) that fails the day
Blitz gains it, so the exception in the screenshot loop gets removed then. Do not expect that
soon: the published beta.2 has no shadow DOM at all (every shadow hook in its Stylo glue
returns `None`), shadow roots and slots arrive in the open PR #892, and the declarative
`<template shadowrootmode>` step is explicitly out of that PR's scope. Once #892 merges the
remaining work is one `TreeSink::attach_declarative_shadow` implementation in `html_sink.rs`
(html5ever 0.39 already routes the template's children through `get_template_contents`),
so the fix will reach a crates.io release only after both land. Until then `/stream` stays
tested through Firefox screenshots, not Blitz. Blitz's `svg`
feature was off at first (`usvg 0.48` wants `base64 ^0.23`, which the local index did not
resolve); `loco-ui-test` has had it on since M21 (`blitz-paint` with `features = ["svg"]`).

### M6 · Polish

**Customisable `<select>` is a real detection, not a proxy.** `@supports
selector(::picker(select))` is exactly the feature `<selectedcontent>` ships with (Chrome 135,
Safari 27; Firefox behind two flags), so `Cap::BaseSelect` has no error band. Older parsers
drop a `<button>` inside `<select>`, which is why the enhanced markup is only sent to browsers
that asked for it. Neither Firefox 155 nor Chrome 109 on this machine has it, so both got the
plain select; the markup branch is covered by the unit tests.

**Blitz and form controls.** Blitz 0.3.0-beta.2 paints `<select>` and `<input type=color>` as
empty boxes and `<input type=range>` as an inert box ([#456](https://github.com/DioxusLabs/blitz/issues/456);
all three under the form-controls tracking issue [#258](https://github.com/DioxusLabs/blitz/issues/258)).
The `/inputs` screenshot therefore shows the layout, not the controls.

**Publishing.** `cargo publish --dry-run -p loco-ui` packages and builds cleanly. A real
publish still needs a `license` field, which is a decision for the owner (see `BLOCKED.md`).

### Feel · why navigations felt slow

The server answers in under a millisecond; every delay was client-side CSS.

**The root cross-fade was the cost.** `@view-transition { navigation: auto }` with the default
`::view-transition-old/new(root)` animation freezes the old page, waits for the new one and
fades for 0.25 s on every click, redirect included. Now the root swaps instantly and only named
parts (counter, list) morph for 160 ms. `<link rel="expect" href="#main" blocking="render">`
holds the transition until `<main>` is parsed; streamed pages omit it because their parse ends
with the last slot. Firefox has no cross-document transitions at all (MDN: unshipped), so it
always did a plain reload.

**A named button is a moving block.** The pager's "Load more" link carried its own
`view-transition-name`. On every load the old snapshot of the button morphed from its old spot
to its new one, 8 rows lower, sliding over the freshly added rows (seen frame by frame in
Firefox 155 with the animation slowed to 4 s). Only the list keeps a name now: the new rows
fade in under the old ones and the button simply re-renders where it belongs.

**A named tab title is the same block, sideways.** The first tabs morph put the name on the
open `<summary>`; every switch slid the old title's snapshot, text included, across the strip
and cross-faded it into the new one: a flicker and a bounce to the left. The name now sits on an
empty `.lui-tabs-mark` (then a 2px underline, since M20 shadcn's raised chip behind the open
title), so the highlight glides and the titles stay still. Rule of
thumb: name the highlight, never the thing that holds text.

**Two behaviours on one summary.** The tab and accordion titles were links inside a padded
summary: clicking the text navigated, clicking the padding toggled `<details>` natively and the
next server render snapped it back. The link now fills the summary. The accordion draws its own
marker with `::before` because a block-level link pushed the native marker onto its own line.

**`height: auto` does not interpolate.** The `::details-content` transition snapped open while
`content-visibility ... allow-discrete` still delayed the close. `interpolate-size:
allow-keywords` (Chrome 129) makes both directions animate; elsewhere it snaps symmetrically.

**Theme toggle went home.** The demo redirected to `/` after every theme change. It now
redirects to the same-origin `Referer` path, `/` when there is none.

### M5 · Machine-readable spec

`loco_ui::spec::SPECS` is the single source: `spec/components.json` and the README matrix
are generated from it (`cargo run -p demo -- spec write`) and tests fail when they drift. A
test also reads every component's `//!` header and requires each spec feature name to appear
in it verbatim, so the header and the spec cannot disagree about which features a component
uses.

### M10 · Components admin panels need

**Everything the table does is a URL.** Sort (`?sort=size&dir=desc`), filter (`?q=a`), page
(`?page=2`) and page size (`?per=5`) are all query keys, so a view can be bookmarked or sent
to a colleague, and the browser's Back button is the undo. The component never sorts or
filters: it renders rows it is given and emits links that ask for others. That keeps it usable
from `curl` and keeps the data path (a database query) in the handler where it belongs.
The `<search>` form keeps the sort in hidden inputs and the sort links keep the filter in the
query, so no action forgets the others; `paged_table` threads `per` through both. Since M33
each key carries the table's id (`sort.files`, `q.files`, `page.files`, `cols.files`, like
`per.files`): two tables on one page (the /table page and its playground) had sorted, filtered
and paged together. The bare keys are still read for one release.

**A remembered page size that still shares.** With a `UiState` the size is the state key
`per.<table>`, so the `lui-ui` cookie brings back the size a visitor picked. Every page link
still names it, so a URL someone sends shows the same rows for everyone; only a bare `/table`
differs per visitor.

**"You have unsaved changes" cannot be done without script.** Warning before leaving a
half-filled form needs a `beforeunload` listener and a comparison of the fields with what was
loaded; no attribute or CSS state says "this form differs from its defaults", and the server
never learns of edits that were not submitted. The honest no-script substitute is to make
leaving cheap: the wizard stores each step as it is posted and resumes from the cookie. The
character counter is the same shape of problem: `maxlength` enforces the limit natively, but
the `<output>` only moves while typing when the enhancement script is there.

**A long select filters through the form it lives in.** A search box cannot live inside a
`<select>` picker, and a second `<form>` cannot nest inside the one that saves, so the filter
is a button with `formmethod="get"` and `formaction`: it re-requests the page with every field
of the form in the query, unsaved, and the server renders only the matching options (plus the
selected one). The enhancement script had to learn to honour a submitter's `formmethod` and
`formaction`; before that it would have posted, and saved, on every keystroke.

**Two thumbs, two inputs.** There is no native dual-thumb range. Two range inputs in one grid
cell with `pointer-events: none` on the inputs and `auto` on their thumbs give it without
script; the thumbs can cross, so the server orders the pair (`range::order`). The fill between
them would need the live values, so the track stays neutral.

**`field-sizing: content` is Chrome only (123).** Firefox and Safari keep the textarea at its
`rows` with a vertical resize handle, which is the fallback and needs no branch on `Caps`.

**A wizard step that fails answers, it does not redirect.** A valid step is stored and
redirected (PRG); an invalid one answers `422` with the same step, the typed values and the
messages beside the fields, because a redirect would need the messages parked somewhere for
one request. The enhancement script swaps the `422` body like any other, so the in-place path
and the no-script path show the same thing. Skipping an optional step uses `formnovalidate`,
so the browser does not demand its fields first.

**Resuming is the cookie doing its job.** The step already lived in the `lui-ui` cookie; a bare
visit to the wizard lands on it. `UiState::remembered` tells the two apart (the key came from
the cookie, not the link), so the page can say "Picked up where you left off" and offer Start
over. The entered values need their own persistent cookie (the demo keeps them a week) or a
session store; a session cookie would be lost with the browser.

**The pager went stale behind an in-place sort.** The table was the swap root and the pager
sat outside it, so after a sort through the enhancement script the page links still carried
the old sort. The paged table is now the swap root and its inner table is not, so a sort,
filter, page or size change replaces both.

**Sticky headers are one line of CSS and one Blitz gap.** `position: sticky; top: 0` on
`thead th` keeps the columns labelled while a long table scrolls. `stylo_taffy` maps
`sticky` to `relative` with a `TODO` and Blitz then paints the cells at the viewport top,
leaving an empty row in the table (screenshot `table-*.png`; tracked under
[#389](https://github.com/DioxusLabs/blitz/issues/389)). Firefox renders it correctly.

**A wizard is three forms, not one.** Each step is its own `<form method="post">` carrying
`step=<n>`; the handler merges the fields into stored data and answers with PRG to the next
step's URL. Refresh never re-submits, the browser's Back returns to the previous step with
its values, and the "Back" link is the same URL. The current step is a `step.<id>` key in
`UiState`, so it travels in the query and the `lui-ui` cookie like a tab; the entered values
are application data and live in the app's store (a cookie in the demo). Putting them in
the URL would leak names and emails into history and logs.

**Not possible without script, still:** inline cell editing, drag to reorder columns, row
selection that survives paging without a form round trip, and "unsaved changes" warnings
when leaving a wizard step.

**A flash stack is one cookie.** Several messages travel as one `lui-flash` value, one line
each, prefixed with their level (`ok:Saved.\nwarn:Look.`); plain text stays `info`, so a lone
`ui.redirect(to).flash("Saved.")` sends the text as is. Dismiss is a link back to the page: reading the
flash already queued the cookie's deletion, so the next render is clean. Auto-hide is a CSS
animation on info and ok only (an error that vanishes before it is read is worse than one that
stays), and `prefers-reduced-motion: reduce` turns it off. Blitz renders the first frame of an
animation, so the Blitz shots always show the message; Firefox confirms the computed
`animation-name` in `scripts/browser-check.mjs`. What it cannot do without script is vanish
in place when dismissed: the dismiss link is a navigation.

**A command palette needs no script, only a server that answers "what did they mean".**
The palette is a `popover` holding a GET `<search>` form whose input has a `<datalist>` of
every command, so the browser filters suggestions as the user types. Enter sends `q`: an
exact name answers `303` to its page (`palette::exact`), anything else renders the matches
(`palette::matches`). The opener carries `accesskey="k"`, so Alt+Shift+K opens it with no
key handler. A popover cannot arrive open, so the results of a search are rendered in the
page below the opener; without `Popover` the palette is a `<details>` that arrives open with
the results inside. What still needs script: arrow keys through a live list and a global
Ctrl+K.

**A sidebar and a drawer are one `<dialog>`.** Above 60rem a media query shows the closed
dialog in a grid column and hides the menu button; below, the button opens it as a modal
with `command="show-modal"`, sliding in through `@starting-style`. Blitz renders the sidebar
(the closed `<dialog>` with `display: block` lays out like any block), so the layout is
asserted there; the modal and the slide are checked in Firefox.

**Toasts are flashes in another place.** Same cookie, same `level:` lines, rendered as a
`position: fixed` list. Danger never fades; the others pause on `:hover`/`:focus-within`.
Blitz paints them at the right edge of its viewport as Firefox does.

### M16 · Latency baseline

`scripts/bench.sh` (release demo on 3001, 30 samples, x86_64 with 12 cores, loopback) before any
M16 change. Cold is a new connection per request; warm is one kept-alive connection.

| Route | Cold TTFB p50 / p95 | Warm TTFB p50 / p95 | Full response p50 | Firefox responseStart / DOMContentLoaded / load |
|---|---|---|---|---|
| `/` | 0.73 / 1.73 ms | 0.33 / 0.45 ms | 0.81 ms | 1 / 66 / 66 ms |
| `/table` | 0.93 / 2.64 ms | 0.42 / 0.61 ms | 1.01 ms | 1 / 41 / 54 ms |
| `/stream` | 0.93 / 1.27 ms | 0.68 / 0.87 ms | 2905 ms | 2 / 2010 / 2010 ms |

On loopback the server is under a millisecond; almost all of what a person waits for is the
browser parsing and painting (tens of ms), and on `/stream` the deliberate slot delays. So the
cheap wins that count are the ones that shrink the page (inline stylesheet, compression) and
the swap payload, not the handler. `/stream` finishes at about 2.9 s in curl but DOMContentLoaded
fires at 2.0 s in Firefox: the slots Firefox gets depend on its caps cookie, and the last slot
arrives after the document it cares about has been parsed.

**Server cheap wins.** `stylesheet()` is built once in a `OnceLock` and returned as
`&'static str` (it held the `Tokens::default().css()` string too, so that is cached with it);
the demo router gets `tower-http`'s `CompressionLayer` for gzip and br, restricted to bodies
with a known size so `/stream` keeps its chunks (gzip would hold them until its buffer
fills); the release profile is `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`.
Every non-streamed response already carries `Content-Length` (axum sets it from the body's
exact size; a test checks it). `/lui/enhance.js` is served `immutable` under a `?v=<hash>`
URL, verified. The `/lui/caps` beacons stay `no-store` on purpose: each one sets a cookie, and a
cached answer would never set it again after the cookie is cleared; they are only requested
while the cookie lacks the flag, so they cost nothing after the first visit.

| Route | Warm TTFB p50 before → after | Cold TTFB p50 | Bytes plain / gzip / br | Firefox DOMContentLoaded |
|---|---|---|---|---|
| `/` | 0.33 → 0.17 ms | 0.73 → 0.32 ms | 48 906 / 10 479 / 11 135 | 66 → 33 ms |
| `/table` | 0.42 → 0.19 ms | 0.93 → 0.37 ms | 58 140 / 11 103 / 11 714 | 41 → 41 ms |
| `/stream` | 0.68 → 0.59 ms | unchanged | not compressed | unchanged |

Pages are about 80 % inline stylesheet, so compression shrinks them to a fifth; br at
`tower-http`'s default quality comes out slightly larger than gzip here. Firefox on loopback
barely notices the bytes; on a real network the fifth-size page is the win that counts.

**Page cheap wins.** `stylesheet()` now runs through `minify_css` once per process: comments
out, whitespace collapsed outside quoted strings, a space kept only between two words and
before a `:` (so `.a :focus` keeps its meaning). A test checks a sample byte for byte, that
braces and parentheses stay balanced, that no comment survives and that minifying twice
changes nothing; the Blitz layout assertions and the Firefox browser check pass on the
minified sheet, which is the proof that it still parses. `/` goes from 48 906 to 41 847 bytes
(8 806 gzipped, was 10 479) and `/table` from 58 140 to 51 081 (9 419 gzipped, was 11 103).

The rest of the box, checked and left as is:
- The beacons are CSS `background-image`s on 1px `<i>` elements inside `@supports`, not
  `<img>`, so `loading="lazy"` and `fetchpriority` do not apply. Background images never block
  first paint, browsers fetch them at low priority after layout, and the whole block is gone
  once `lui-cap-probed` is set.
- `<script src="/lui/enhance.js?v=…" defer>` is the last element of `<body>` (unchanged).
- `<link rel="preconnect">` is not needed: the page has no third-party origin.
- Caps travel as one cookie per flag (`lui-cap-<name>=1`, nine flags, about 170 bytes on every
  request once all are set), and each beacon answer is exactly one `Set-Cookie`. Folding them
  into a single bitset cookie would need the server to merge flags, and the beacons fire in
  parallel, so two answers would race and one flag would be lost; the per-flag cookies stay.

**Script cheap wins.** Every request from `enhance.js` sends `Lui-Enhance: 1` and
`Accept: text/html`, and user actions fetch with `priority: "high"`. Rather than a
hand-written fragment per route, one middleware (`enhance::slim`, on the whole demo router)
answers any enhanced request with the page minus its inline stylesheet, which the requesting
document already has; every HTML answer says `Vary: Lui-Enhance`. `/swap` keeps its own
smaller answer. Links under `data-lui-prefetch` (the demo's first tab strip) are fetched at
low priority on hover or focus and a click within five seconds reuses the answer; the browser
check proves one request, no reload. Links to the page already shown are not prefetched: after
a swap the link under the pointer is a new element and gets a fresh `mouseover`.

| Swap request | Full page | Enhanced answer | Enhanced + gzip |
|---|---|---|---|
| `/tabs?tab.demo=1` | 39 904 B | 3 226 B | 1 153 B |
| `/table?page=2` | 51 289 B | 14 611 B | 2 392 B |
| `/counter` | 38 900 B | 2 222 B | 926 B |

The script grew past 10 KB with prefetch; it is now served without comment lines and
indentation (`enhance::served()`, 9 398 bytes) and the budget applies to that, while the
source keeps its comments (a second test caps the source at 12 KB).

**Prefetch without speculation rules.** `<script type="speculationrules">` is a `<script>` tag,
so it is out. The index instead emits one `<link rel="prefetch">` per component page (body-ok
`link`, baseline in Firefox and Chrome, not Safari). In Firefox the click on `/dialog` then
comes from the cache: navigation `transferSize` 0 and `responseStart` 0 ms, against 8.9 KB and
24–46 ms without the hints (debug build, loopback). The cost is the 19 pages fetched at idle
priority on each index view, about 170 KB gzipped.

A first try served a stale page: after switching to dark on the index, `/dialog` came from the
prefetch cache still light. Every page depends on cookies (caps, theme, flash), so
`enhance::slim` now sends `Vary: Lui-Enhance, Cookie` on every HTML answer; with it the cached
copy is dropped when the cookie changes and the page is fetched fresh (checked by hand in
Firefox; the browser check covers the cache hit).

What the platform cannot do without the rules script: **prerender** (`<link rel="prerender">`
is gone from every engine; only speculation rules prerender, in Chromium), eagerness levels
(`moderate` = on hover, `conservative` = on pointer down) and document rules that match links
by selector. The hover-time version lives in `enhance.js` as `data-lui-prefetch`; `rel=prefetch`
is all-or-nothing at page load.

**Streaming where it pays.** `Streamed::into_stream` now yields the document up to `</head>`
as its own first chunk, so the stylesheet parses while the shell is written and the slow
fills wait; the Axum response adds `X-Accel-Buffering: no` so an nginx in front passes chunks
on instead of buffering them. `/stream` in Firefox: first contentful paint at 50 ms while
DOMContentLoaded waits 2 009 ms for the slowest slot, TTFB 0.9 ms cold (`scripts/bench.sh`
now reports first paint).

`/table` stays a whole response on purpose. Its body waits on nothing (rows are built in
memory in well under a millisecond: 0.44 ms cold TTFB, 37 ms first paint), and streaming it
would drop `Content-Length` and, through the compression predicate, gzip: 51 KB on the wire
instead of 9 KB. The rule for a real server: stream a route only when its body awaits I/O
(a database, another service); give it a `slot` per slow part, or one `slot` around the whole
body if nothing can be shown early, and the head still goes out first.

**Structural.** `cargo bench -p loco-ui` (criterion, `loco-ui/benches/render.rs`), before
→ after on this machine:

| bench | before | after | what changed |
|---|---|---|---|
| `stylesheet()` | 1.6 ns | 1.0 ns | nothing: already a `OnceLock` read |
| `layout` (whole page, 42 KB) | 15.6 µs | 11.9 µs | one `Reserve` splice sizes the buffer for the stylesheet and body; the head is no longer a separate `Markup` copied in |
| `table`, 1 000 rows | 45.2 µs | 41.7 µs | none kept (see below) |
| `paged_table`, page 20 of 1 000 | 4.9 µs | 4.2 µs | page numbers and page links render through `Display` straight into the buffer; carried pairs borrow instead of cloning |
| `UiState::from_request` | 884 ns | 596 ns | keys are checked before decoding, and `decode` borrows when there is no `%` or `+` |

`Caps` from the cookie is a fixed loop over the flags into a bitset: nothing to do. Maud's
`html!` already starts from `String::with_capacity(<template literal size>)`, so a size hint
only pays where splices dwarf the literals, which is the page shell. A hint on the 1 000-row
table made it 12% *slower*: the estimate overshot, touching pages it never filled, while a
growing `String` above a page reallocates in place (`mremap`) without copying. Not kept.

### M20 · The shadcn look

Every component now takes shadcn/ui's neutral theme through tokens alone: the palette grew to
shadcn's roles (`card`, `popover`, `secondary`, `accent` as the hover surface, `primary` as the
brand, `input`, `ring`), and `Tokens::css()` derives the small/large radii, two shadows and the
backdrop overlay, so component CSS still names no colour. Three things learned on the way:

- **The colour-literal test reads comments too.** It greps all component CSS for `#hex`,
  `rgb(`, and colour words, and a comment saying a border "turns red" or a backdrop is
  "black/50" fails it. Kept as is: rewording a comment is cheaper than parsing CSS.
- **Tabs' moving mark became shadcn's raised chip.** It is the same element carrying the view
  transition name, now inset 3px inside the open summary instead of a 2px underline; Blitz
  lays it out correctly and the test checks the inset.
- **What `scripts/look.sh` cannot see.** Toasts only exist after a POST, so a Firefox
  `--screenshot` of a URL never shows one; the Blitz toast shot is the only picture. The
  demo stage is left-aligned where shadcn centres its preview, on purpose, because it carries
  prose. No new Blitz gaps. The sticky header is still the known one
  ([#389](https://github.com/DioxusLabs/blitz/issues/389)); the 2 px black grid
  ([#386](https://github.com/DioxusLabs/blitz/issues/386)) no longer shows on `/table`, because
  the framed table now uses `border-collapse: separate` with row rules only.

### M21 · Primitives

Button, input, badge, card, icon, avatar and four layout helpers. Everything renders in
Blitz with no script. The Blitz tests and the Firefox check found three things:

- **The keyboard focus ring can only be checked in Firefox.** Blitz hard-codes
  `:focus-visible` to false (`blitz-dom` `stylo.rs`,
  [#839](https://github.com/DioxusLabs/blitz/issues/839)). `scripts/browser-check.mjs` now
  tabs onto the primary button and asserts `:focus-visible` and a 3px outline. The Blitz test
  covers the variants' sizes and fills.
- **The switch is a plain box in Blitz.** It is a checkbox with `appearance: none`, and its
  thumb is an `::before` pseudo-element. Blitz paints neither the custom look nor the pseudo
  on the `<input>`: it is still a working checkbox, only its drawing differs (form controls
  are tracked in [#258](https://github.com/DioxusLabs/blitz/issues/258)). Firefox draws the
  track and thumb.
- **Taffy picks one column when a grid track minimum uses `min()`.**
  `repeat(auto-fill, minmax(min(16rem, 100%), 1fr))` gives one column at any width, while
  `minmax(16rem, 1fr)` and `minmax(var(--m), 1fr)` are fine
  ([taffy#225](https://github.com/DioxusLabs/taffy/issues/225)). At the time `ui.grid`
  avoided it with the plain minimum and a cap only under `@media (max-width: 30rem)`; since
  M34 it uses `min(<min>, 100%)` at every width and the Blitz shots show one column (see
  the M34 entry).
  Inline SVG needs Blitz's `svg` feature. The test harness had turned it off, so icons were
  laid out but not painted; `loco-ui-test` now enables it (a first-party inline-SVG plan
  is [#701](https://github.com/DioxusLabs/blitz/issues/701)).

A crate that uses `html!` from the prelude still needs its own `maud` dependency, because
the macro expands to `maud::` paths (M24's guide must say so). `.error("")` on a field is
now "no error", so a route can pass `if bad { "…" } else { "" }` without wrapping the
builder in a branch.

### M22 · Components rebuilt on the primitives

Every component now draws its buttons with `Button` and its search, filter and number boxes
with `Input`. One change to `button.rs` restyles every dialog, menu, pager, table and form,
and a test keeps component CSS from styling a bare `button` or `input` again.

- **A primitive has to work without a `Ui`.** Several components (menus, counter, pager, table,
  form, theme, colour, empty state) hold only `Caps`, or nothing. `Button` therefore keeps a
  `Caps` rather than `&Ui`; components call `Button::new(caps, ..)`.
- **A primitive needs escape hatches for real markup.** Rebuilding 17 components on `Button`
  needed `.content(markup)` (icon plus text, formatted counts) and a dozen attribute setters
  (`role`, `aria-haspopup`, `aria-pressed`, `accesskey`, `formaction`, `rel`, `aria-current`).
  `Input` needed `.hide_label()`: a toolbar filter has no visible label, but it still needs one
  for screen readers, so the label becomes its `aria-label`.
- **Not everything that looks like a button should be one.** Menu items stay menu items
  (shadcn's DropdownMenuItem isn't a Button either), tab titles stay `<summary>` links, and
  a row menu's trigger uses the `⋯` text character rather than an SVG icon, because it repeats
  on every row: the icon cost about 330 bytes a row and 15% of `/table`.
- **Bytes and time.** Measured against the code before M21: the stylesheet is 2.3 KB larger
  (0.7 KB gzipped) for ten primitives. Deleting the duplicated CSS saved only 0.2 KB, because
  M20 had already cut most copies down to overrides. `paged_table` renders in 12.2 µs instead
  of 8.2 µs, because of the richer page buttons. The 1,000-row table is unchanged. The table
  in ROADMAP M22 has the numbers.

### M23 · Calendar

A month grid needs no script. Every day is a link (`?day=2026-09-17`) or a radio in a form,
and the month is a link too (`?month.day=2026-10`). The enhancement script swaps it in place
because it is a swap root. Dates are about 60 lines of civil-calendar arithmetic (Howard
Hinnant's `days_from_civil`), so the crate still depends only on `maud`.

- **Never put `:has()` in a selector list with a selector that must work everywhere.** A
  browser that cannot parse one selector drops the whole list. That includes Blitz, and
  browsers from before `:has()`: Chrome < 105, Firefox < 121. The first draft wrote
  `.lui-calendar-picked, .lui-calendar-day:has(:checked) { … }`, and Blitz lost the picked
  day's fill. The two now have separate rules.
- **What it cannot do without script:** move between days with the arrow keys (Tab walks them
  in order), or keep a form's other unsaved fields when a month link is followed in radio mode.

### M23 · Upload

A file upload needs no script: a multipart `<form>`, `<input type="file" accept multiple>`
(a file dropped on the input is picked like a chosen one), Post/Redirect/Get, and a list of
what the server kept. The script adds only a progress bar. `fetch` cannot report upload
progress, so a form holding `<progress data-lui-progress>` is sent through `XMLHttpRequest`
and the bar fills as the body goes out. That took the script from about 10.2 KB to
10,564 bytes served, and its budget from 10 KB to 11 KB (README updated).

- **A demo that stores uploads has to be careful about serving them.** `/upload` keeps at most
  3 files of 200 KB per visitor, for 100 visitors, in memory. It serves PNG, JPEG, GIF and
  WebP inline and everything else as `Content-Disposition: attachment`, so an uploaded HTML
  or SVG file never runs in the demo's origin.
- **Blitz has no file-picker widget.** `<input type="file">` paints as an empty box, so the
  upload page's Blitz shot shows the drop zone around nothing. The markup is asserted instead
  (multipart form, `name`, `multiple`, the hidden progress bar). Form controls are tracked in
  [blitz#258](https://github.com/DioxusLabs/blitz/issues/258).
- **`Saved<T>` needs a struct with named fields.** The cookie is URL-encoded, so a newtype such
  as `Uploader(String)` does not serialise and is silently not saved (a sequence of pairs,
  `Kinds(Vec<(String, String)>)`, does work). The fix is `struct Uploader { id: String }`;
  whether `Saved` should fail loudly instead is a question for M24's docs.

### M26 · What a page weighs

A demo page is 62–80 KB raw and 11.8–13.5 KB gzipped, with the whole stylesheet (57.6 KB,
10.3 KB gzipped) inlined and no script required. The exception is the streamed page when it
uses declarative shadow DOM. Styles do not cross a shadow root, so the stylesheet has to go
both in `<head>` (for the slotted fills, which are light DOM) and inside the
`<template shadowrootmode>`. That doubles it to 117 KB. Gzip only looks back 32 KB, so the
second copy still costs 9.4 KB compressed (20.4 KB against 11.2 KB for the fallback
variant). Brotli's larger window could make the copy nearly free. The fix within the no-script
rule would be a `<link rel="stylesheet">` inside the shadow root to a cached CSS URL, which
costs a request on the first view. Not done: the demo is the only streamed page, and the
budget test gives that variant 128 KB.

### M27 · Loco

Generating `examples/loco-app` with the scaffold templates (`cargo loco generate scaffold note
title:string! body:text done:bool! due:date`, the real generator reading `.loco-templates/`)
found four bugs that rendering through `rrgen` alone had not:

- `new` takes no `State`, so `#[debug_handler]` assumed state `()` and `auth::JWT` (which
  needs `AppContext: FromRef<S>`) failed. The template now writes
  `#[debug_handler(state = AppContext)]` there.
- `ActiveModel::default()` is ambiguous: SeaORM's `ActiveModelTrait::default` and `Default`.
  The template writes `ActiveModel { ..Default::default() }`.
- Loco's `prelude_use` lists the timestamp types too, which the controller never names: the
  import is `#[allow(unused_imports)]`.
- The list, show and form views had no `<h1>`; the Blitz test (`is_visible("h1")`) caught it.

What an app needs besides the templates: `maud` as a direct dependency (`html!` expands to
`maud::` paths), a `tests/models/mod.rs` for the model generator to inject into, and
sea-orm-cli 2 for `db entities` (1.1 is refused). Signed out, a scaffolded route answers
Loco's JSON 401, not a page; the example links to `/signin` from its front page rather than
adding a redirect layer. The sign-in token travels in an `HttpOnly` cookie
(`auth.jwt.location: {from: Cookie, name: auth}`), so no page needs script to send it.

### M28 · `lui!` in the editor

Checked with rust-analyzer 1.96 over LSP (hover, go to definition and completion at
positions in `loco-ui/tests/lui.rs`), since the macro keeps the span of every name it
turns into a call:

- Hover works on a component (`Dialog` shows `Ui::dialog` and its doc), on an attribute
  (`small`, `confirm`, `maxlength`) and on an item and its modifiers (`tab`, `badge`), each
  with the setter's signature and first doc line. Go to definition lands on the method.
- Completion works after a component or an item: typing `sm` after `Dialog(..)` offers the
  builder's setters (`small`, `large`, `danger`, `closedby`..). The list also carries the
  trait methods every builder has (`render`, `clone`, `into`) and is not sorted by name.
- Nothing is offered for a component name itself (`Dia` does not complete to `Dialog`):
  the name is a method on `Ui` only once it has been expanded.
- rustfmt does not format inside `lui!`, as with `html!`.

Compiler errors are rustc's own at the written token (pinned by the `trybuild` tests in
`loco-ui-macros/tests/ui/`): a misspelled attribute gives "no method named `vertcal` …
there is a method `vertical` with a similar name", a missing argument "this method takes 1
argument but 0 arguments were supplied" under `Tabs()`, a wrong value "expected `i64`,
found `&str`" under the value. The `.stderr` files follow rustc's wording, so a new stable
release can require `TRYBUILD=overwrite` once.

### M28 · Swap speed against htmx

`scripts/bench-swap.mjs` times click → new state on the page → two animation frames, in
headless Firefox, with the demo's release build on 3002 and a proxy on 3003 serving the same
pages with htmx 2.0.11 (`hx-boost`, `hx-select`, `hx-swap="outerHTML"` on each swap root) in
place of the script, its requests carrying `Lui-Enhance: 1` so both sides get the same bytes.

First run (20 each, p50 / p90 ms): table sort 51 / 58 against htmx 41 / 49, tab 16 / 30
against 18 / 25, pager 47 / 61 against 22 / 35. With `startViewTransition` removed the
script's table and pager were 37 and 31: the transition's old-state capture costs about a
frame on every swap. Fix: an answer within 150 ms of the click swaps directly; slower answers
still morph (on a real network the morph hides the wait), and `data-lui-morph` on a root
(the kanban) keeps it always. After: table 35 / 50 against 41 / 51, tab 13 / 18 against
14 / 26, pager 32 / 35 against 22 / 35.

The pager stays about 10 ms behind at the median and level at p90. Traced with resource
timing: the request takes 1–4 ms and the swap lands 6–12 ms after the click; the rest is the
two frames until paint, so the gap is frame alignment, not work the script does (the history
snapshot costs 0.4 ms, parsing the 4 KB answer under 1 ms). Left as measured.

### M29 · Account pages on the starter

`cargo lui auth` runs on what `loco new` (1.2.0, with a database) already has: the `users`
model (tokens and expiry for verification, reset and magic link) and `AuthMailer`. Three
things in the starter needed handling:

- Its mails link to the JSON API (`/api/auth/verify/<token>`, `/api/auth/magic-link/<token>`)
  and to an SPA route (`/reset#<token>`), none of which a browser without script can use.
  The command rewrites those six links (`src/mailers/auth/*/{html,text}.t`) to the pages.
- `auth.jwt` reads a bearer header by default; a `location: {from: Cookie, name: auth}` is
  added to each `config/*.yaml` (the starter only has it as a comment).
- `AuthMailer` uses `include_dir!("src/mailers/auth/welcome")`, which include_dir 0.7
  resolves against the compiler's working directory, not the crate: fine in a standalone app,
  "is not a directory" once the app is a workspace member (as `examples/loco-app` is). The
  example writes `$CARGO_MANIFEST_DIR/src/mailers/..`; a lone app needs no change.

The JSON API (`controllers::auth`, `/api/auth/*`) stays mounted beside the pages. Sign-in does
not wait for a verified email, as in the starter.

### M29 · Scaffold field kinds against Loco 1.2's adaptive scaffold

Every field kind (`task title:string! user:references done:bool! due_on:date
starts_at:date_time remind_at:tstz price:decimal status:enum:todo,doing,done! size:int`)
compiled with the M27 templates, but four were text boxes: the reference, both date-times and
the decimal. Now each has its control (docs/loco.md has the table). What was found:

- Loco's field context does not mark a reference: `user:references` arrives as `user_id` with
  `input_kind: "number"` and `rust_type: "i64"`, the same as `user_id:int`. The templates take
  an `i64` named `<x>_id` for a reference to `<x>`'s plural (rrgen's `plural` filter), which
  misreads a plain integer of that name.
- `<input type=datetime-local>` posts `2026-01-31T09:00` and `type=time` posts `09:00`, without
  seconds; chrono's `FromStr` (what serde uses) refuses both, so `loco::local` reads them.
  `tstz` has no offset in the form: taken as UTC.
- SQLite keeps a `decimal` as a real, so `12.50` comes back as `12.5`.
- `--no-auth` drops the `auth::JWT` extractors; checked by generating with and without it.
- Adaptive scaffold: Loco renders `scaffold/frontend` (React pages and a `routes.tsx`
  injection) when `frontend/src/routes.tsx` exists. Those templates are not overridden, so an
  app with a clientside frontend gets both the loco-ui pages and React pages calling a JSON API
  that the loco-ui controller does not serve. Use loco-ui in a server-side app (`loco new
  --assets serverside` or `none`).
- Blitz paints the task form's select and the date and date-time values blank (the `<select>`
  and date entries above); the HTML is asserted instead.

### M29 · axe-core over every route

`scripts/browser-check.mjs` injects axe-core 4.12.1 (a test-only npm package under `scripts/`,
never served) into every `PATHS` route in headless Firefox, with the modern and the old
capability cookies, light and dark: 136 page views. The first run found, and this milestone
fixed:

- Scrollable code and props tables were not reachable by keyboard: they take `tabindex="0"`
  and a name (demo).
- Contrast under AA: the ok and warn badges, the number and type colours of the code
  highlighter, the palette's `kbd`, and the text of unselected tabs, each on its tint. Each
  now mixes its tone with `--lui-fg`, so it darkens in light and lightens in dark.
- `aria-pressed` on the calendar's picked day, a link: not allowed there. The picked state is
  now in the day's hidden text.
- The combobox's results were a `listbox` of `option`s holding links (nested interactive). A
  listbox cannot be operated without script anyway; they are a plain list of links named
  "Results".

Let through, with the reason, and nothing else:

- `nested-interactive` on a `<summary>` that holds a link: the tabs, accordion and settings
  design until M38, which dropped the `<details>` for plain links and `hidden` panels (see
  M38 below); no longer let through.
- `button-name` on the `<button><selectedcontent>` of a customisable select: Firefox does not
  support it (so it never gets that variant for real) and shows it empty only because the
  check forces the capability cookie.

24 findings of minor or moderate impact are counted, not failed.

### M29 · Blocks

- Loco turns on its own `fallback` middleware outside production ("Welcome to Loco!", 404),
  and it is applied after `App::before_routes`, so it replaces a fallback installed there.
  `examples/loco-app` sets `server.middlewares.fallback.enable: false` in its development and
  test configs; `docs/loco.md` says so.
- M29 grew the one stylesheet from 57.6 to 69.6 KB (10.3 to 12.3 KB gzipped): blocks 3.8 KB,
  chart 1 KB, the six shadcn components, the rest small fixes. The budgets moved with it:
  stylesheet 72 KB, demo pages 104 KB, the shadow-DOM stream (which carries the stylesheet
  twice) 152 KB. Splitting the stylesheet per page would bring them back down, at the cost of
  the one-stylesheet rule; not done.

### M30 · The Linear / Magic UI look

**Motion is CSS only and lands where the page already was.** Dialogs, sheets, menus and toasts
come in through `@starting-style` and leave through `transition-behavior: allow-discrete` on
`display` and `overlay`, so a closing modal or popover keeps its top-layer box until its fade
ends. Browsers without `allow-discrete` (Chrome before 117, Firefox before 129) drop the whole
`transition` declaration and open and close at once; `--lui-ease-spring` is `ease-out` until
`@supports (transition-timing-function: linear(0, 1))` swaps in the spring. Under
`prefers-reduced-motion: reduce` every duration is `0s`, `::backdrop` included (`*` does not
match it). Tabs name their chip only with `Cap::ViewTransitions`, and `<link rel="expect">`
is sent only then, since without transitions it would only hold the first paint. The test
`motion_leaves_the_final_layout_unchanged` renders an open dialog, both toasts, an open menu
and the drawer sidebar twice, as served and with every `@starting-style` block cut out, and
asserts the same box, opacity 1 and no translate or scale; every PNG in `tests/shots/` came out
byte-identical.

**What Blitz 0.3.0-beta.2 does with the motion:**

- `@starting-style` is parsed and kept out of the cascade, but Stylo resolves starting styles
  only in its Gecko build (`maybe_resolve_starting_style` is `cfg(feature = "gecko")`), so
  Blitz never runs an entry transition and lays out the final frame (no upstream issue yet;
  the owner files it).
- `:modal` and `:popover-open` always match false (`blitz-dom` `stylo.rs`), so a modal dialog
  or an open popover cannot be rendered there; the tests use the server-opened `<dialog open>`
  and the `<details>` menu instead (issue: https://github.com/DioxusLabs/blitz/issues/196).
- Transitions start only on a later style change and a Blitz test renders once, so exit
  transitions and the `transitionend` they end with are not observable there either (issue:
  https://github.com/DioxusLabs/blitz/issues/863).
- `get_client_bounding_rect` ignores `translate` and `scale`, so the test reads them from the
  computed style rather than trusting the box (no upstream issue yet; the owner files it).

The showpiece setters (`.shimmer()` on buttons and badges; `.beam()`, `.glow()`,
`.gradient_border()` and `.reveal()` on cards; `.gradient_border()` on inputs; `.reveal()` on
stat tiles) are proved at rest in Blitz by
`showpieces_rest_without_their_features` (`tests/shots/showpieces-rest.png`). `ui.marquee`
was removed in 0.3.0; what this section says of it is kept as history. What Blitz does with
them:

| Gap | Upstream |
|---|---|
| `@property` is not supported: a registered property's `initial-value` is ignored, so `var(--x)` of an unset registered property is invalid, and `@keyframes` cannot animate it. The `.beam()` angle is written `var(--lui-beam-angle, 0deg)` so the gradient stays valid anyway. | (no upstream issue yet; the owner files it) |
| `@supports (animation-timeline: view())` is true (Stylo parses the property), but no scroll timeline runs. A page cannot rely on `@supports` alone to keep a scroll-driven animation from a renderer that will not drive it; `.reveal()` is also inside `@media (prefers-reduced-motion: no-preference)`, which saves it here. | (no upstream issue yet; the owner files it) |
| `@media (prefers-reduced-motion: no-preference)` does not match: every moving effect, and the marquee's loop, is off, so the shots show the reduced-motion path, the same markup at rest. It is also why no effect needs a Blitz-only override. | (no upstream issue yet; the owner files it) |
| The `.glow()` light, a `z-index: -1` `::after` inside an `isolation: isolate` card with a sized `radial-gradient`, is not painted, although its `@supports (color-mix())` matches. The card is drawn without it, which is its at-rest look anyway; the cause is not isolated yet. | (no upstream issue yet; the owner files it) |

Blitz paints `.gradient_border()` (the padding-box over border-box layers and the
`in oklch` gradient) as a browser does. `@supports (mask-composite: exclude)` matches; the beam
is not drawn only because it sits behind the motion query.

### M34 · Components that respond to their container

- **Blitz ignores `@container`.** Stylo 0.20 parses the rule only in Gecko builds
  (`stylesheets/rule_parser.rs`, `"container" if cfg!(feature = "gecko")`) and ships
  `layout.container-queries.enabled = false`; Servo tracks the work in
  [servo#43346](https://github.com/servo/servo/issues/43346). So Blitz shots show each
  component's narrow base layout at every width, which is why the base is written narrow.
  An assertion that needs a wide layout belongs in `scripts/browser-check.mjs`, not in
  `loco-ui-test`.
- **The 320 px check runs in Firefox, not Blitz.** Besides lacking `@container`, Blitz gives
  an `<input>` a wider intrinsic size than browsers do, so a grid of fields that fits a
  320 px phone in Firefox reported up to 88 px of sideways overflow in Blitz.
  `scripts/browser-check.mjs` loads each route into a 320 px `srcdoc` iframe instead
  (WebDriver keeps a Firefox window at least 500 px wide, and the demo's
  `frame-ancestors 'none'` refuses an ordinary iframe).
- **Blitz stacks `repeat(auto-fill, minmax(min(15rem, 100%), 1fr))` into one column.** It is
  the standard way to let a grid's minimum give way in a narrow box, and Firefox lays two or
  three columns at 1000 px; Blitz (Taffy) gives one. `ui.grid` and the theme builder use it
  anyway, and the side-by-side assertions for `/card` and `/pricing` moved to the browser
  check. Taffy has no `calc()`/`min()` track sizes yet:
  [taffy#225](https://github.com/DioxusLabs/taffy/issues/225).
- **Blitz has no `:has()`, and Chrome 109 no `:user-invalid`.** Stylo's Servo build answers
  `parse_has() -> false` (`servo/selector_parser.rs`), tracked in
  [servo#44902](https://github.com/servo/servo/issues/44902). So Blitz shots of `/field`
  show neither a field's red label on a server error (the label comes before its input, so
  only `:has()` can reach it) nor the ring on a picked radio card; the `aria-invalid` border
  and the error line under it do show. The Input box also split every selector list that
  mixed `:has()` or `:user-invalid` (Chrome 119) with plain selectors: in one list, a
  browser that cannot parse one drops the whole rule. Before M34, Chrome 109 lost the
  `aria-invalid` border that way (the calendar lesson in M23, one more time).
- **Stylo does not know `interpolate-size`.** Stylo 0.20 has no such property (nothing in
  its source parses it), so the accordion's `interpolate-size: allow-keywords` is dropped and
  a panel would snap open. Blitz shots are static, so nothing shows; Firefox lacks it too,
  and the accordion is written to snap there. (No upstream issue yet; the owner files it.)
- **`mask` is not a gap.** Blitz 0.3 paints CSS masks (`blitz-paint`'s `mask` module pushes
  an isolation layer per masked element), so the card's gradient border and the marquee's
  faded edges render as in a browser wherever their `@supports` and motion queries let them.
- **The drag in the sortable list is tested with synthetic events.** WebDriver cannot drive
  native HTML drag and drop in Firefox, so `browser-check.mjs` dispatches `pointerdown`,
  `dragstart`, `dragover`, `drop` and `dragend` with one `DataTransfer`; the script decides
  on its own `drop` flag rather than `dropEffect`, which a constructed `DataTransfer` leaves
  at `none`. The move buttons, the no-script path, are clicked for real.
- **The enhancement script grew past 11 KB.** Drag and drop for the sortable list took it
  from 11,222 to 12,578 bytes served (4.3 KB gzipped); the budget went to 13 KB served and
  16 KB of source, and the docs say 12 KB.

### M35 · Cookies, cross-site posts and owned rows

- **`Secure` depends on the proxy.** A server behind a TLS proxy sees plain HTTP. Cookies
  get `Secure` only when the proxy sends `X-Forwarded-Proto: https` or `Forwarded:
  proto=https`, which Caddy, nginx (with `proxy_set_header`) and most hosted platforms do.
  A proxy that sends neither leaves every cookie without `Secure`. That is the old behaviour,
  not a break.
- **The cross-site check trusts requests with neither header.** Every engine sends `Origin`
  on a POST form (Chrome 1, Firefox 70, Safari 3), and `Sec-Fetch-Site` has been at baseline
  since Safari 16.4 (2023). A request with neither comes from curl, a test or an old
  browser, and `SameSite=Lax` still keeps a browser's cookies off a cross-site POST. So it
  passes. No token was added, because one would need a hidden field in every form and a
  cookie to check it against. The header check refuses what a token would refuse, in every
  browser we support.
- **`X-Forwarded-Host` is trusted for the host.** A page cannot set that header on a
  cross-site form post (a form sends no custom headers, and `fetch` with one needs a CORS
  preflight the app never grants). So it cannot be used to fake a same-origin match.
- **The `lui-ui` cap drops remembered keys in key order, not by age.** The cookie holds no
  timestamps. Adding them would cost bytes on every key to handle a case a person reaches
  only after opening a few hundred differently named tab groups.
- **`Saved<T>` reads its name from serde.** A probe `Deserializer` records the name serde
  passes to `deserialize_struct` (or the newtype, tuple, unit or enum form) and stops. A
  `#[serde(transparent)]` type has no name there and falls back to its Rust name.
- **Regenerating a scaffold is not repeatable.** `cargo loco generate scaffold` skips
  existing controllers and views and always writes a new migration. So after a template
  change, `examples/loco-app/src/controllers/tasks.rs` is edited to match, and throwaway
  models (one with `user:references`, one without) prove the templates compile. The entities
  step needs `sea-orm-cli` 2 (`cargo install sea-orm-cli --root <dir>` keeps a 1.x install
  untouched).

### M36 · A description list that lines up, and the notes app

- **Blitz draws only the stacked description list.** It has no `@container`, so the
  side-by-side layout and the subgrid rules (both inside the container query) never apply
  there; `browser-check.mjs` checks them in Firefox instead. Keeping subgrid inside the
  query also keeps it from Taffy, since Stylo reports `@supports (grid-template-columns:
  subgrid)` as true.
- **Blitz paints a `position: relative` element with a `z-index` at the page origin**, not in
  its place: the toggle group's items (in `toggle-group-*.png`) and the tag badges
  on the app's note cards (`loco-notes.png`), which sit above the card's stretched link. A
  browser draws them in place. (no upstream issue yet; the owner files it)
- **SQLite cannot add a NOT NULL reference column to a table with rows**, so Loco's
  `AddUserRefToNotes` migration fails there. The app's notes table is recreated instead,
  which drops the notes written before it (development data only).

### M46 · Tests that would have caught the audit's bugs

- **Where `cargo test --workspace` spends its time** (2026-10-14, 12 cores, warm debug build,
  `RUSTC_BOOTSTRAP=1 cargo test --workspace -- -Z unstable-options --report-time`): the
  Blitz crate's `every_route_renders_and_is_captured` 248 s (all of `loco-ui-test/tests/demo.rs`
  252 s), the example app's `every_page_works_without_script` 69 s, the library's doctests
  25 s, the `lui!` `trybuild` errors 19 s, the demo's unit tests 13 s (the conformance test is
  all of it), the rest under 5 s each. Proptest and the snapshots take under 1 s. So
  `scripts/verify.sh` leaves the Blitz crate to `--full` and CI. `RUSTC_BOOTSTRAP` changes
  the build fingerprint and rebuilds the whole workspace once.
- **html5ever finds no parse error on any route.** Maud's output is well formed; what the
  conformance test catches are document-level problems (repeated ids, links in
  `<summary>`) that no single component's doctest can see.



### M38 · One variant system

- **`Tone::Info` is the brand scale for now.** The palette has one colour each for ok, warn
  and danger and full scales only for gray and the brand, so `tone="info"` paints like
  `tone="brand"` until M39 adds `--lui-info-*`. (M39 added one colour, `--lui-info`, with
  `--lui-on-info`; no component reads it yet, so info still paints as brand, and only the
  toast differs, with `--lui-link`.) Ok, warn and danger tints are
  `color-mix(in srgb, ..)` of their one colour, as the alert's callout already did.
- **`Size` has three values; Radix gives Dialog four and Avatar five.** `Dialog::size` and
  `Avatar::size` keep their `u8` (1 to 4 and 1 to 5), so `size=4` on a dialog still means
  Radix's size 4. Every other `.size(..)` takes `impl Into<Size>`.
- **A choice's string is checked by name, not by type.** `lui!` sees tokens, not types, so it
  treats a string given to an attribute named `size`, `tone`, `variant` or `radius` as a
  name in `loco_ui::variant`. A component with a string setter of one of those names would
  need `x=("..")` in `lui!`; none has one.
- **A link inside `<summary>` is not conforming, and the `<details>` gave nothing.** The tabs
  and accordion titles were links filling a `<summary>` so that every click went to the
  server; html-aria gives `<summary>` an implicit button, and axe's `nested-interactive`
  and the demo's conformance test both flag a link inside it. Since the server decided what
  was open anyway, both now render Radix's structure without `<details>`: a trigger link
  (`aria-current` on a tab, `aria-expanded` and `aria-controls` on an accordion title) and a
  panel that is `hidden` unless open, each with `data-state`. Lost: the accordion's
  `interpolate-size` height animation, which only ran on a native toggle a click never made.
  Gained: the tabs need no `::details-content` and no `Caps::DetailsContent` branch, so the
  strip renders the same in every browser and in Blitz.
### M39 · CSS that an app can own

- **Stylesheet size and speed.** Before (`23e9e06`): 117 240 bytes, 19 967 gzipped (level 9).
  After: 111 358 bytes, 19 546 gzipped; the base subset (`stylesheet_for(Component::BASE)`)
  is 32 251 bytes, 6 990 gzipped. `cargo bench -p loco-ui --bench render`: `stylesheet`
  1.52 ns to 0.83 ns, `layout` 30.0 µs to 20.0 µs (Ryzen 5 5600H; the before run shared the
  machine with other builds, so the layout gain is partly noise).
- **`light-dark()` is used unconditionally.** It is Baseline 2024 (Chrome 123, Firefox 120,
  Safari 17.5, https://caniuse.com/mdn-css_types_color_light-dark). An older browser drops
  every colour token and shows the default black on white: readable, not themed. The
  `Cap::LightDark` beacon is informational only; no markup branches on it.
- **Blitz always takes the light side of `light-dark()`.** Stylo's servo device answers
  `is_dark_color_scheme` with `false`, so a `data-theme="dark"` page lays out light in
  `tests/shots/` (https://github.com/servo/stylo/blob/main/style/device/servo.rs; no upstream
  issue yet, the owner files it). Layout is unaffected.
- **`style-src-attr`** (Chrome 75, Firefox 108, Safari 15.4,
  https://caniuse.com/mdn-http_headers_content-security-policy_style-src-attr) lets a linked
  page keep `style=""` attributes while `<style>` elements need a hash. A browser without it
  falls back to `style-src` and refuses the attributes: computed widths (progress, range
  fill) fall back to their CSS defaults.
- **`Page::subset` takes an explicit list** instead of recording which builders rendered.
  Recording needs a mark in every `Render` impl (55 files, all being edited by other
  milestones); a list is one call and cannot miss a component built outside `ui`.
- **Naming against M38.** Control heights are `--lui-size-1..3` (M38's plan said
  `--lui-size-n-h`) and the ramp type is `layout::Radius` (M38 has `variant::Radius`); the
  merge picks one. `Look::with_tokens` was folded into `Ui::tokens`. Shadows have one
  geometry for both schemes (the light one) with colours in `light-dark()`.

### M41 · Data table

- **Resizing and dragging columns need script; they stay out.** A resize handle needs pointer
  events, and dragging a header needs drag events. Without script a table chooses its
  columns and their order with `?cols.<id>=name,size` and sets widths with `.width(..)`;
  the /table Features matrix says so.
- **"Select all" without script selects all matching, not all visible.** A checkbox cannot
  tick others without script, so the header box posts `all=1` and the bulk form carries the
  query; the route acts on every row that matches. The enhancement script also ticks the
  visible boxes so the page shows what will happen.
- **A whole-row link is a stretched link, not a linked `<tr>`.** A `<tr>` cannot be an `<a>`.
  The last cell holds a real link whose `::after` covers the row, which needs the `<tr>` to be
  a containing block (`position: relative` on table rows: Firefox 30, Chrome 91; Safari not
  checked here; no upstream issue filed yet, the owner files it). Where it is not, the
  link still works from its own cell.
- **Bench, measured on a loaded machine (load ~17, seven worktrees building).** Criterion
  `table 1 000 rows`: 370.6 µs before M41, 391.6 µs and 269.8 µs on two runs after.
  `paged_table 25 of 1000`: 49.1 µs before, 85.1 µs and 45.2 µs after. The spread between
  runs is wider than the ±5% the box asks for, so the numbers show no regression but do not
  prove ±5%; rerun on an idle machine before release.

- **Blitz paints the sticky first column, and now the group rows and tinted rows, at the
  page origin** (the M36 `position` gap; `tests/shots/table-*.png`, `table-rows-*.png`). A
  browser draws them in place; `browser-check.mjs` and `look.sh` check the real layout.
  (no upstream issue yet; the owner files it)
### M40a · Typography and layout

- **Nine sizes are a `u8`.** `Heading::size` and `Text::size` take Radix's type ramp 1 to 9,
  and `Container::size` and `Section::size` Radix's four widths and heights, as `u8`
  (clamped), like Avatar and Dialog: `variant::Size` stays at three steps so the controls
  keep their `From<u8>` saturation. `Kbd` and `Spinner` have three sizes and take `Size`.
- **`ui.text(..)` does two things.** Given an `i18n::Text` key it is the component word it
  always was; given a `&str` it is the Text component, through the `text::TextArg` trait.
  Rust has no overloading, and the plan asked for `ui.text(text)` while every component
  already reads its words with `ui.text(Text::X)`; the trait keeps both spellings.
- **`text-box` is not in Firefox.** `.trim()` on a heading uses `text-box: trim-both cap
  alphabetic` (Chrome 133, Safari 18.2) under `@supports`; Firefox keeps the half-leading
  above and below (https://bugzilla.mozilla.org/show_bug.cgi?id=1816038).
- **`text-wrap: pretty` is not in Firefox**
  (https://caniuse.com/mdn-css_properties_text-wrap_pretty): prose paragraphs break
  greedily there.
- **Scroll-state queries are Chrome only.** The scroll area's edge shadows are
  `@container scroll-state(scrollable: top | bottom)` (Chrome 133,
  https://caniuse.com/mdn-css_at-rules_container_scroll-state_queries); Firefox, Safari and
  Blitz show the scrollbar alone.
- **The copy button is a custom invoker command.** The Button primitive is `type="submit"`
  unless it has a command or a popover target, and a code block can sit inside a form, so
  the copy button is `.command("--copy", <pre id>)`: `type="button"`, and `commandfor` names
  the block the script copies. A browser with invoker commands fires a `command` event at
  the `<pre>` that nothing handles (https://open-ui.org/components/invokers.explainer/).
- **Blitz paints a positioned element with a `z-index` at the page origin** (the M36 entry):
  the indicator's badge has no `z-index` and stays on its corner by source order.
- **Bare-element styles that left `layout::RESET`.** `ui.prose()` scopes `p, li { max-width }`,
  `h1`, `h2`, `h3`, `p { margin }`, `a` and `code`. The bare `table`, `th, td`, `th` and
  `tbody tr` rules went in M47: `table.rs` carries them under `:where(.lui-table)`, the
  calendar and the invoice set what they used, and a bare `<table>` in an app is unstyled
  outside `ui.prose()`. Two things changed with it: a prose table's headers are no longer
  muted, 2.5rem tall and unwrapped (prose's own bold, bordered cells show), and rows outside
  `ui.table` lost the accent hover tint the reset gave every `tbody tr` (the invoice lines,
  and the table's "no rows" row, which had asked for no hover).
### M40d · Feedback and overlays

- **Anchor positioning with `position-try-fallbacks`** (Chrome 128, Firefox 147, Safari 26,
  https://caniuse.com/css-anchor-positioning) places Menu, Popover and Tooltip panels and
  flips them when they would leave the window. It is used unconditionally: a browser
  without it shows the popover in the top layer at its default place (centred for a
  `popover`), still usable. The no-popover fallbacks (`<details>`) do not use it.
- **A popover's arrow does not follow a flip.** The arrow is drawn for the chosen side;
  turning it when `position-try` picks a fallback needs anchored container queries
  (`@container anchored(fallback: …)`, Chromium only so far,
  https://drafts.csswg.org/css-anchor-position-2/#anchored-container-queries). Until the
  others ship it, a flipped panel's arrow points away from its button.
- **`::scroll-button()` and `::scroll-marker` are Chromium-only** (Chrome 135,
  https://drafts.csswg.org/css-overflow-5/#scroll-buttons). The carousel draws its buttons and dots
  with them under `@supports selector(::scroll-button(*))` and `selector(::scroll-marker)`;
  elsewhere each slide carries previous/next links and a dots `<nav>` links to `#<id>-<n>`,
  which scrolls the row without script.
- **Blitz has no `popover`, `::scroll-button()` or `::scroll-marker`.** The `/popover-card`
  shot shows the buttons only and `/carousel` shows the link fallback; the tests assert
  that the closed panels are not drawn and the slides sit side by side. No upstream issue
  yet (https://github.com/DioxusLabs/blitz/issues); the owner files it.


### M40b · Navigation

- **`interestfor` is Chromium-only.** Interest invokers shipped in Chrome 142 with
  `popover="hint"` (Chrome 133); Firefox and Safari have neither yet
  (https://open-ui.org/components/interest-invokers.explainer/,
  https://caniuse.com/?search=interestfor). `Cap::InterestInvokers` tests
  `selector(:interest-source)`, the pseudo-class that shipped with the attribute, so it is a
  real test rather than a proxy. Without it the hover card is `popover="auto"` opened by
  click through `popovertarget`: on a link trigger a small chevron button follows the link,
  since a link cannot target a popover.
- **The hover card is phrasing content.** (The hover card was removed in 0.3.0; this and
  the entry above are kept as history.) Its root and card are `<span>`s so it can sit in a
  sentence; a body with block elements (`<p>`, `<div>`) inside a `<p>` would end the
  paragraph. The `<details>` fallback (no `popover`) is flow content and should not sit in a
  `<p>` either.
- **Blitz places an absolutely positioned `<summary>` at its static position.** The tree's
  folder that is also a link puts its chevron summary over the start of the link's row
  (`position: absolute; top: 0` against the `<li>`); Firefox and Chrome draw it there, Blitz
  one row lower, so `tests/shots/tree-*` show the chevron beside the first child (no
  upstream issue yet, the owner files it at https://github.com/DioxusLabs/blitz/issues).
- **The tree's indent is a `style` attribute** (`--lui-tree-depth`). A page that links its
  stylesheet under a hashed CSP keeps it only where `style-src-attr` is supported (see M39);
  elsewhere every level sits flush.
- **A folder opened by hand is not remembered without script.** A `<summary>` toggles on the
  client; the server only learns `?open.<id>=` from links. Putting a link in the summary
  (as the accordion does) is invalid HTML (`<a>` inside `<summary>`), so the tree leaves the
  toggle native and opens the current page's folders itself.

### M40c · Inputs

- **`<input type="month">` and `type="week"` are text boxes in Firefox and desktop Safari.**
  Chrome and Edge draw pickers; Firefox and Safari show a plain text field that accepts any
  text, so `Input::month()` and `.week()` validate on the server like any text
  (https://caniuse.com/input-datetime). The field still posts `YYYY-MM` or `YYYY-Www` when
  typed that way.
- **A number's steppers are submit buttons, so Enter in an earlier field presses one.** The
  HTML spec's implicit submission clicks the form's first submit button
  (https://html.spec.whatwg.org/multipage/form-control-infrastructure.html#implicit-submission),
  and the steppers come before the form's own button, so Enter in any field of the form
  steps the number up. Give a stepped number a form of its own, or put a submit button
  before it (the demo's /number uses two forms). Without script there is no way to make a button
  that posts but is never the default; the colour presets and the counter's buttons have the
  same trait.
- **A stepper's value travels as the first of two pairs with one name.** The pressed button
  is earlier in tree order than the field, so `qty=4&qty=3` arrives; `Posted::get` and
  `Ui::param` take the first. A derived serde struct behind `Form<T>` rejects the repeat
  (`duplicate field`), and an extractor that keeps the last value reads the old number: read
  a stepped field with `Posted` or the query, as the demo's `/number` does.
- **A password cannot be revealed without script.** An input's `type` can only change from
  script, so the reveal button is `hidden` in the markup and shown by a CSS rule keyed on
  `data-lui-js`, which the enhancement script sets on `<html>`.
- **Blitz has no `:has()`** (see M34), so `tests/shots/rating-*.png` show only the checked
  star filled, not the ones before it; Firefox fills them (`look.sh --only rating`).
- **A calendar range cannot sit in a popover without script.** Each pick is a link (two
  values cannot come from one radio group), and a page load closes a popover, so a range
  DatePicker lays its calendar in the page.

### Final pass after M37 to M46 (2026-10-15)

- **Bench on a quiet machine (load ~1), `cargo bench -p loco-ui`:** `stylesheet` 0.97 ns (a
  cached `&'static str`), `layout` 25.9 µs, `table 1 000 rows` 280.9 µs, `paged_table 25 of
  1000` 21.8 µs, `UiState::from_request` 0.66 µs. The paged table is half the 45 to 49 µs the
  loaded M41 runs gave. The full table is 280 µs against 41.7 µs before M41's features
  (sort badges, filters, select-all, groups, totals, data attributes per cell): about 0.28 µs
  a row, still far under a request's network time, but the one number that grew. The page
  with all 1 000 rows is the case to profile if it matters.
- **Every page carries the full sidebar and the header search palette.** Component pages are
  about 90 KB of markup and the index about 290 KB (budgets in `demo/src/tests.rs`: 96 and
  300). Shrinking the sidebar (a collapsed group per layer, or the palette alone on narrow
  pages) is the obvious next weight win.
- **One pixel of font rounding at 320 px.** On the CI runner's fonts the index's OTP field
  and popover card measure a sub-pixel past 320 that rounds to 1; `browser-check.mjs` allows
  1 px. Local Firefox measures 0.
- **Blitz 0.3.0-beta.3 (with anyrender 0.14, anyrender_vello_cpu 0.18), 2026-10-15.** The
  43 Blitz tests pass unchanged; 199 shots changed. The 420px index no longer paints a
  stray file list over the page, and docs tables lose the heavy borders beta.2 drew. The
  beta.2 notes above stand as history; recheck them against beta.3 before filing upstream.

### Keyboard, 2026-10-15

Writing `KEYS` for every builder meant reading what each one's markup does with keys. The
gaps found, and what came of them:

- **Enter submitted through the wrong button; fixed.** Implicit submission presses a form's
  first submit button in tree order
  (https://html.spec.whatwg.org/multipage/form-control-infrastructure.html#implicit-submission).
  The Wizard put Skip before Next, a `.typed()` Counter its decrement before Set, and a
  stepper, the TagInput Add button or the Select filter button in a `Form`'s `.body(..)`
  came before the form's own button. Each of these forms now starts with a hidden copy of
  its main button (`button::default_submit`: `.lui-sr`, `tabindex=-1`, `aria-hidden`), which
  Firefox presses on Enter like any submit button (browser-check drives it). A number or tag
  input in a form the app writes itself still needs the app's own button first.
- **No Escape on the fallbacks; half fixed.** Without popover support the menus, palette,
  hover card, popover card and date picker fall back to `<details>`, which Escape does not
  close: the script now closes it and focuses its summary. Without invoker commands and
  without the script a dialog or drawer opens through `:target`, which is not modal (no
  Escape, focus not kept inside); nothing without script can change that, and `KEYS` says so.
- **Tooltip could not be dismissed; fixed with the script.** WCAG 1.4.13 asks for Escape: the
  script marks the tooltip `data-lui-dismissed` until its trigger loses focus and the pointer
  leaves. Without script there is still no way.
- **Focus after a swap; fixed.** The script disables a busy form's buttons, which drops
  focus, so after any form post that swapped in place focus fell to the root: it now keeps
  the focus it saw when the request started. Kanban and Sortable move buttons get an id per
  card and side, so focus stays with the moved card (or its other button at the board's
  edge). A response URL loses its fragment, so the Pager's `#more` is kept from the link and
  focus lands on the first new row.
- **Combobox with the script; fixed.** It prevented the default on ArrowDown/ArrowUp, so the
  datalist suggestions could not be walked; with no result links it leaves the arrows alone.
- **Smaller:** the OTP's highlighted cell follows the value's length, not the caret; a
  Chart makes every bar a tab stop (30 points, 30 presses); the Kanban board scrolls only
  when focus lands on a card's button, so an empty column is unreachable; the calendar's
  days are one radio group, so ArrowUp/ArrowDown move a day, not a week.

### M50 · Stricter checks, 2026-11-17

- **Skip link on a streamed page; open.** `/stream` renders into a declarative shadow root
  on `<body>`, and the skip link and `<main id="main">` are both inside it. axe (rule
  `region`) does not take the link for a skip link there and reports it as content outside
  a landmark; the browser check lets that rule through on `/stream` only. Whether a
  fragment link reaches an id inside the same shadow root was not tested in a browser, so
  the link itself may not work on streamed pages. No issue filed.
- **Landmark names on the index; let through.** The index shows every component's preview
  on one page, so it holds three breadcrumb trails and four "Pages" navigations. The
  browser check skips `landmark-unique` on `/` only. A real page names them apart with
  `Breadcrumbs::aria_label` and `Pagination::aria_label`; a `Table`'s own pager has no such setter
  yet, so a page with two paged tables would still repeat "Pages".
- **Bench noise.** Two runs of `cargo bench -p loco-ui --bench render` on one commit, on
  a laptop, differed by -52% to +21% in the median (`UiState::from_request` -48%,
  `paged_table` -41%, `table 1000 rows` +21%, `stylesheet` +15%, `layout` +2%). A 25% gate
  would fail on noise there, so the CI job reports without blocking. `stylesheet` returns
  a constant in under a nanosecond and says nothing either way.
- **Full graph rebuild.** The code-review-graph's full rebuild gave no answer for 30
  minutes on this repository and was dropped; the incremental graph is what the tools read.

### M53 · Resizable panes, 2026-11-17

- **Dragging a divider needs script.** CSS `resize` puts a handle in a box's corner, not
  on the edge between two panes, cannot be reached by keyboard, has no minimum or maximum
  beyond `min-width`/`max-width`, and its result cannot reach the server. There is no
  splitter element in HTML (the Open UI group has discussed one; nothing has shipped, and
  no issue was filed from here). So
  the no-script path is two links that move the divider a step, and the script adds the
  drag and the keys on the `role="separator"`.
- **Blitz shows the stacked panes only.** No `@container` in Blitz
  ([servo#43346](https://github.com/servo/servo/issues/43346)), so
  `tests/shots/resizable-*.png` show the narrow base; the side-by-side layout and the
  drag are checked in Firefox by `scripts/browser-check.mjs`.
- **A save lost to a navigation.** The request that lets the cookie remember a dragged
  size was dropped when a navigation followed at once; it is sent with `keepalive`
  (Firefox 133) now. In older Firefox the size is still in the URL, only the cookie may
  miss the last change. No issue: it is the browser doing what `fetch` says.

### M55 · The quickstart, run from nothing, 2026-12-29

- **Loco's generator moved to Tera 2 in 1.3, and the scaffold templates stopped parsing.**
  Tera 2 takes test arguments by name (`is containing(pat="x")`, not `is containing("x")`)
  and has no `concat`, `trim_end_matches` or `get_env`. Every test here passed because the
  workspace and the installer fixture locked loco-rs 1.2, while `loco new` gives a stranger
  the latest. The templates now build no arrays (a flag and the last field name in
  `set_global`, loops over `fields`) and use `replace`; they need Loco 1.3 or newer. No
  issue: Loco's changelog lists the move.
- **A template option cannot come from the environment any more.** `--parent` was read
  with `get_env`. `cargo lui scaffold` now rewrites the first line of the app's
  `.loco-templates/scaffold/api/controller.t` for the run and restores it.
- **A `Cargo.toml` anywhere in a git dependency is read as a manifest.** The Axum starter's
  template manifest has placeholders, so cargo printed `error: missing key for inline table
  element` on every command in an app that depends on the repository. `cargo package` also
  leaves out a directory that holds a `Cargo.toml`: `cargo package --list` had none of
  `loco-templates/new/axum/`, so `cargo-lui` from crates.io would not have compiled, and the
  `publish-dry-run` job did not see it because it builds without the `cli` feature. The file
  is `Cargo.toml.t` now.
- **A lockfile hides this kind of break.** Nothing in CI builds against the newest Loco.
  A scheduled job that runs the installer test after `cargo update -p loco-rs` would have
  caught it; not built yet.

### M56 · A static export and a spacing scale, 2026-12-30

- **A static host turns every form into a dead end.** GitHub Pages answers a POST with 405
  and ignores the query of a GET form, so 198 post forms and 126 query forms in the export
  did nothing or broke. No HTML attribute says "this form goes nowhere": the export sets
  `method="dialog"` (Enter in a field then does nothing outside a dialog) and disables the
  submit buttons. A link has no `disabled`; the export removes `href` and sets
  `aria-disabled="true"`, which keeps it in the reading order and out of the tab order.
- **Not everything suits a ratio scale.** Moving 24px to 32 loosened forms, dialogs and
  drawers; they took 20. Control heights, table cells and menus sit on steps that did not
  move or on literals. The exceptions are in the M56 note of the ROADMAP.
- **Blitz has no `@container`**, so its shots show only the narrow base; the before and
  after comparison was done in Firefox.

### M57 · Other engines and newer releases, 2026-12-30

- **Firefox 162: a table cell cannot be hit just after a navigation.** On the second and
  later loads of a page, for up to half a second, `document.elementFromPoint` at a button
  inside `.lui-table-scroll` returns the `<table>`, and WebDriver's click fails with "could
  not be scrolled into view". It needs both the root's `container: lui-table / inline-size`
  and the wrapper's `overflow-x: auto`; removing either makes the hit correct at once, and
  Firefox 161 is correct from the start. After 500 ms it is correct with both. A person
  would have to click within that half second to notice. The browser check retries the
  click for a second. Not reduced to a small page and not reported upstream yet.
- **Chrome reuses a `<link rel="prefetch">` only within the page's cache lifetime.** The
  index prefetches every component page. Firefox serves the click from that copy whatever
  the headers say (`transferSize` 0); Chrome fetched all 77 and then fetched `/dialog`
  again on the click, because the pages send no `Cache-Control`. With
  `private, max-age=60` Chrome served it from the cache (`deliveryType: "cache"`). The
  pages stay without a lifetime: one that shows server state must not come back stale after
  a post and redirect. So in Chrome the index's prefetch saves nothing, and the check skips
  that one assertion there by name.
- **Chrome passes everything else**: the other 128 assertions of the browser check, among
  them axe-core on every route, without a change to a component.
- **rustc rewords its notes each release.** 1.100 and 1.101 each changed how many source
  lines an error shows around the span, which failed two of the eight pinned `lui!` errors
  with the macro unchanged. The pinned text now belongs to one release.
- **WebKit is not measured.** WebKitGTK's driver is not installed on the development
  machine; the CI job that runs it is new and reports only.
- **A link to `#` cannot close a dialog that carries `open`.** It only clears `:target`.
  A dialog the server opened therefore needs a close link to the page without
  `?dialog=`, which is what the fallback now writes.
- **Where the twenty stable builders still differ from the conventions**, found by the
  review and kept, since each fix would rename a class or change behaviour in a stable
  builder:
  - ~~Tabs and table write the wide layout as the base and narrow it with
    `@container (width < …)`, so Blitz and a browser without container queries show the
    wide layout. Turning them round changes what those browsers get.~~ Closed in M58.
  - Dialog and toast use a viewport `@media (max-width: 30rem)`: both sit in the top
    layer or at the viewport's corner, where the viewport is the container.
  - Input's root class is `lui-field` (shared with select and the radio group), with
    `lui-error` and `lui-switch` beside it; toast's parts are `lui-toast-*` under a
    `lui-toasts` root; `.lui-swatch` in select's CSS is styled but never emitted.
  - Table spans `table.rs` and four files under `table/`; its CSV and JSON links are
    hand-written. ~~Its row checkboxes are too, since `Input` has no bare checkbox.~~
    Closed in M58.
  - ~~Select, combobox and the radio group derive their ids from the field name and have
    no `.id()`, so two with one name on a page collide.~~ Closed in M58.
  - ~~A `.get()` form shows only the values passed to `.values(..)`, not `ui.params`.~~
    Closed in M58.
  - ~~Combobox submits as you type only inside a swap root the caller writes, and its
    chips are styled by tag input's CSS, so `.subset(&[Component::Combobox])` must name
    `TagInput` too.~~ Closed in M58.
  - The layouts (stack, cluster, grid, split) name no library: their look is spacing
    alone. `.lui-pad-*` lives in `stack.rs` and cluster borrows it.
  - A fallback submenu opens beside a menu at least 14rem wide and can leave a 320px
    viewport; there is no `position-try` without anchor positioning.

### M58 · What still stops an outsider, 2026-12-31

- **A container query cannot style its own container.** `@container lui-tabs (…)` matches
  for the descendants of the element that sets `container: lui-tabs`, never for that
  element. Tabs had `.lui-tabs[data-orientation=vertical] { display: block; }` inside
  such a query since M34, so vertical tabs never stacked in a narrow container, and no test
  noticed: Blitz has no `@container` (see M34 above) and the browser check only looked at
  the select. The root is now a two-column grid at every width and the query moves the
  children (`grid-column: 1 / -1` in the base, `1` and `2` from 30rem). A scan of every
  `@container lui-<c>` block against the selector that sets `container: lui-<c>` found no
  other case. When a root itself must change, either wrap it or lay its children out.
- **Narrow as the base costs Blitz the wide shots.** With tabs and table turned round,
  Blitz draws priority columns as lines under the first cell and `.select_below()` tabs as
  a select. The Blitz assertions for the strip moved to `/settings` (tabs with no select)
  and the wide layouts are asserted in the browser check at 1400 and 400px instead. The
  tracked shots under `docs/examples/` were taken before this and still show the wide
  tables, which is what a browser shows; a refresh from Blitz would show the narrow ones.
- **A hidden column hides its edit box.** In a narrow table a `.priority(2)` column that
  is `.editable()` is `display: none`, and so was its text box while its row was edited:
  the value posted unchanged and the user could not reach it. This was true below 30rem
  before M58 and became the base with it. `:has(.lui-table-editing)` would fix it in CSS
  but Blitz has no `:has()` (see M34 above), so the server leaves the priority classes out
  of a response that edits a row.
- **Kept from the M58 review of tabs and table**, each a class or markup change in a stable
  builder: the tabs root carries a second class (`lui-tabs-underline`, and
  `lui-tabs-vertical`, which no rule selects); a tab's count is a hand-written
  `lui-tabs-badge`, not `ui.badge`; a `.priority(2)` first column hides the cell that holds
  the lines of the hidden columns; skeleton rows and the totals row have no such lines; a
  stale `?edit.<id>=` key that matches no row still shows every column.
- **What cargo-semver-checks sees of a component library.** It reads the Rust API:
  against the 0.2.0 release commit it found one break in 32 commits, a variant added to the
  exhaustive `Component` enum, and none of the eight the changelog lists, which are
  classes, markup, layout and behaviour. So it guards the signatures and the snapshots
  guard the HTML; neither sees a layout that moved, which is what the browser check and
  the look check are for. It also cannot tell a stable builder from a beta one, so in CI
  a beta setter was held to the stable rule
  ([cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks) has no
  per-item opt-out; the `unstable` feature below is one).
- **A check on every push needs a rule for a break made on purpose.** With the version
  unchanged the tool fails any break, and the version is bumped only at a release. The
  rule in `scripts/semver.sh`: a break passes when the same commits add a "**Breaking**"
  bullet to the changelog; at a release the version has to say it.
- **One search box, two roots.** The nearest swap root wins, so a combobox that became its
  own root stopped updating the list it filters in `examples/loco-app` (the notes page).
  `.target(id)` names the caller's root through `data-lui-target`, and the script's
  type-ahead now also runs for a search box under `[data-lui-target]`.
- **A feature named `unstable` is the per-item opt-out.** cargo-semver-checks leaves out
  features named `unstable`, `nightly`, `bench` or `no_std` (and any with a `_` or
  `unstable-` prefix) when it builds the API to compare. With the 34 beta builders behind
  `unstable`, the tool checks the stable API and nothing else, which closes the gap noted
  two entries up.
- **Testing code behind an off-by-default feature.** The crate lists itself as a
  dev-dependency with the feature on (`loco-ui = { path = ".", features = ["unstable"] }`),
  so `cargo test`, the doctests and the benches compile the beta builders with no flag.
  Cargo strips a path dev-dependency with no version when it packages, so the published
  manifest is unchanged. The price: any `--all-targets` build has the feature on, so a
  break in the library without it shows only in `cargo clippy -p loco-ui --lib`, which
  verify.sh and CI now run.
- **rustdoc links to a gated item fail without the feature.** `cargo doc -p loco-ui` with
  no features warns on two links from stable modules to `CodeBlock` and `Popover` (and, as
  before M58, on links to the `axum` items). docs.rs and CI's `docs` job build with all
  features, where they resolve; the links stay.
- **What the review of the 54 beta builders found most often**, in the twenty that
  graduated: English written into the markup instead of `Text` (sidebar); an id
  with no `.id()` override where two on a page collide (error summary, record page); a
  grid track of `1fr` where `minmax(0, 1fr)` was meant, so a long word widened the page
  (settings page); targets under 44px on a coarse pointer (link, error summary, settings
  navigation); a label given as `aria-label` on a `role="status"` element, which a screen
  reader does not announce when the element appears (spinner).
- **A reviewer's fix that axe refused.** The review asked for the banner's landmark to be
  named "Announcement" instead of by its text, which a screen reader then reads twice. Two
  banners on one page then share a role and a name, and axe-core fails `landmark-unique`
  (moderate) on `/banner`. The name stays the banner's text.
- **Loco reads the JWT secret as base64.** A secret with a `-` in it (a UUID, a URL-safe
  token) starts the app and then fails every sign-in with a 500,
  `Jwt(InvalidSecret(InvalidByte(..)))`; the health check stays green. Found by running
  the image, not by a test: the tests use the development secret. `docs/deploy.md` says
  letters and digits only and gives `openssl rand -hex 32`.
- **`panic = "abort"` in the release profile is wrong for a server.** The workspace sets it
  for the benchmarks and the binary size. In a server one handler that panics would end
  the process and every other request with it, so the two Dockerfiles override it
  (`CARGO_PROFILE_RELEASE_PANIC=unwind`) and Axum answers that one request with a 500.
- **A reset has to keep the demo account's id.** Loco's session cookie names the user by
  `pid`, and `create_with_password` draws a new one, so the first version of the reset
  signed the demo account out every interval. The seed now sets a fixed `pid`.
- **A tutorial that is its own test has to be written for the test.** Each edit on the two
  tutorial pages is one of three sentences ("Create `file`:", "In `file`, replace … with",
  "In `file`, add at the end:") so a test can apply it, and every block must be one of
  them. What that caught on the first runs: rustfmt wraps the pasted test code differently
  at the Loco app's depth of nesting than it reads on the page (five places), and
  `loco_rs::testing::prelude::*` is an unused import beside `use super::*` in a controller
  (the scaffold already imports Loco's prelude). A reader who ran the starter's
  `scripts/check.sh` would have hit both.
- **The scaffold's pages are not in the starter's app shell.** `cargo lui new --loco`
  writes a shell with a sidebar and `generate scaffold` writes bare pages, so `/books`
  has no navigation until the list is wrapped by hand (step 4 of the Loco tutorial). The
  templates cannot know the app has a shell; the tutorial says so instead.
- **Visible focus cannot be read from the outline alone.** The keyboard walk asks at each
  Tab stop for an outline of 2px or more on the control or on what is drawn in its place
  (a label, a sibling, a wrapper). Three parts show focus another way and failed that
  rule: the OTP field (a ring on the active cell, drawn in its background), a chart mark
  (a stroke on the bar or dot inside the focused `<g>`) and the range slider (a ring on
  the thumb). The walk now also accepts a shadow, border, background or stroke that
  differs from the unfocused control, which covers the first two. The thumb is
  `::-moz-range-thumb` / `::-webkit-slider-thumb`, which `getComputedStyle` does not
  answer for, so `.lui-range-input` is let through by class and step 2.6 of
  `docs/screen-reader.md` asks a person to look at it.
- **Screen readers: untested.** axe and the keyboard walk are what a program can check.
  `docs/screen-reader.md` is the script; until its "What was run" table has a row, no
  claim about NVDA or VoiceOver is made anywhere. Tabs are links with `aria-current`, not
  ARIA tabs, so a reader says "link, current", which the script states as expected.
- **`firefox --headless --screenshot` hangs; a WebDriver window stops at 500px.** The
  one-shot screenshot flag never returned on the development machine (Firefox 162, a snap),
  so M57 measured instead of looking. `scripts/look-shot.mjs` drives geckodriver. Set
  Window Rect answers 500 for any narrower width, with or without `--width` on the
  command line and whatever `layout.css.devPixelsPerPx` says; WebDriver BiDi's
  `browsingContext.setViewport` sets a 420px viewport, and media and container queries
  see it. It needs node 22 (the built-in `WebSocket`).
- **What the look check on the twenty left as it is** (2026-12-31, Firefox, light and dark,
  1280, 768 and 420). Against Radix Themes: controls 36px for 32px and 16px side padding
  for 12px; the warn soft button is a duller tint than Radix orange; a badge's tint is
  one step off the soft button's, dimmer in dark (4.8:1); the solid danger button turns
  salmon with dark text in dark; table header labels are muted, not ink; sort headers
  show no arrow until sorted; body rows are 49px for 41px (the row menu button sets it);
  the stat grid at 768 is 3 + 1; the vertical tabs' bar is ink where the underline's is
  the brand colour. Placeholder contrast is 3.6:1 light and 4.15:1 dark, the same grey
  as Radix's. Off the list: overlapping avatars cover the end of each other's initials,
  and a range's last tick sits 2px past its track. None is a defect of layout; each is a
  change of look, which `docs/stability.md` keeps for a minor release.
- **A still cannot show** hover, focus, an open menu, a toast (it exists only after a
  post) or a modal dialog: `/dialog?dialog=confirm` is the server-opened dialog, which
  sits in the flow with no backdrop by design. Those are covered by the browser check's
  assertions, not by eye.
- **An installer cannot tell its own old file from an edited one without a record.** Both
  differ from the new template. `cargo lui` keeps `.cargo-lui` in the app (hash and path)
  and, for apps older than that, the hash of every past template. What stays out of
  reach: code `cargo loco generate scaffold` already wrote into the app from an old
  template, and the lines added to `src/app.rs`, which are only ever added, not revised.
  A hash is of the text with LF line ends, so a checkout with CRLF still counts as
  untouched.
- **A dialog without invoker commands has no focus return to test.** It opens by a page
  load (`?dialog=<id>`) and closes by a link to the page without it, so focus starts at
  the top of the page both times. The walk asserts only that it comes open.
- **WebKitGTK 2.52, first full run of the browser check** (WebKitWebDriver and MiniBrowser
  under Xvfb, the driver unpacked from its `.deb`, nothing installed). Two faults in the
  library, fixed:
  - Escape in an `<input type="search">` goes to the field and never reaches the popover
    around it, so the command palette could not be closed from the keyboard. Its field is
    `type="text"` now. The filter boxes of the table, select and combobox are still
    `type="search"`; none sits in a popover that Escape must close.
  - Focus in a date or time field is on a part inside it (the day, the month). The field
    matches `:focus-within`, not `:focus-visible`, so it drew no ring. Those five types
    take the ring on `:focus-within`.

  What the engine does differently, each skipped by name in the check:
  - Invoker commands are not detected (the `@supports` beacon for `Cap::Invokers` asks for
    `::picker(select)`), so the dialog arrives as the `:target` link fallback. With the
    cookie forced, `command="show-modal"` works there: the detection is stricter than it
    needs to be, and the fallback is what its visitors get.
  - The first Enter in a field with an open `<datalist>` list closes the list; the second
    submits. In Firefox and Chrome one Enter submits.
  - `<link rel="prefetch">` is not acted on.
  - `popover="hint"` is read as `manual`. The hover card only sends it with interest
    invokers, which are not detected either.
  - `<input type="color">` is not a Tab stop.
- **WebKitWebDriver beside geckodriver and chromedriver.** Add Cookie answers with success
  and stores nothing (the check writes cookies from the page there). A string evaluated from an injected script is held to the page's
  Content-Security-Policy (`unsafe-eval`), so axe and the other tools are written into the
  injected script itself. "stale element reference" comes with an empty message, and a
  click just after a navigation can answer "element not interactable" or find the
  navigation not yet made; the check retries those.
