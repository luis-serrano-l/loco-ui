# Roadmap

Rules: work top to bottom. A milestone is done only when every box is ticked, `cargo clippy
--all-targets` is clean, `cargo test` passes, the no-script test still passes, README's feature
matrix and findings are updated, and the work is committed. Unknowns become entries in
`FINDINGS.md`, never reasons to add script.

**Where it stands (2026-10-16, paused).** Every box that does not wait on the owner is ticked,
M1 to M46. 0.2.0 is prepared (versions, dated CHANGELOG, package and docs.rs checks) and on
main with CI green; nothing is published. What is left is in `BLOCKED.md` and in the section
"After the publish" at the end of this file.

## M1 · Capability beacons (server-side feature detection, no script)
- [x] `loco_ui::caps`: `Caps` bitset (invokers, anchor, details_content, view_transitions, popover, light_dark, streaming_dsd)
- [x] `caps::beacon_css()` emits `@supports` rules that request `/lui/caps?flag=1` as a background image
- [x] Axum route `/lui/caps` sets/extends a `loco-ui-caps` cookie; `Caps` implements `FromRequestParts`
- [x] Every component takes `&Caps` and emits only the best markup for that browser (dialog: invokers vs `:target`; popover: anchor vs centred; tabs: `::details-content` vs accordion)
- [x] Demo page `/caps` shows what the server thinks the browser supports
- [x] Screenshot verification in Firefox headless; old-Chrome-109 check confirms fallbacks render

## M2 · Out-of-order streaming without script
- [x] `loco_ui::stream`: `Streamed` response type built on `axum::body::Body::from_stream`
- [x] `slot(id, placeholder)` renders `<lui-slot><template shadowrootmode=open><slot name=id>…`
- [x] `fill(id, future)` appends the resolved chunk with `slot=id` later in the stream, any order
- [x] Demo `/stream` with three slow sections (100ms, 800ms, 2s) arriving out of order
- [x] Fallback when DSD unsupported (per `Caps`): render sequentially at the end
- [x] Test: response body is chunked and slots arrive in completion order

## M3 · State model for scriptless apps
- [x] `loco_ui::state`: `UiState` extractor merging query + cookie (open tab, open details, dialog)
- [x] `prg(redirect_to, flash)` helper: Post/Redirect/Get with a one-shot flash cookie
- [x] `flash()` component rendering and clearing the flash
- [x] `details` and `tabs` persist open state via `?open=` links generated from `UiState`
- [x] Demo: settings page with tabs + form + flash that survives a full navigation
- [x] Docs: one page "how state works with no script"

## M4 · Blitz as the test engine
- [x] `loco-ui-test` crate: render a route via `tower::oneshot`, load HTML into `blitz-dom`, resolve layout
- [x] Assertions: element exists, is visible, bounding box, computed style
- [x] Screenshot every demo route through Blitz's painter; store PNGs under `tests/shots`
- [x] CI-style script `just verify` (or `scripts/verify.sh`): build, clippy, tests, screenshots, no-script grep
- [x] File Blitz issues for anything it cannot render; link them from FINDINGS.md

## M5 · Machine-readable component spec
- [x] `spec/` JSON: per component, features used, baseline per browser, fallback, needs_js verdict
- [x] `cargo run -p demo -- spec` prints the JSON; README feature matrix is generated from it
- [x] `FINDINGS.md` consolidated: what works, what needs fallback, what is impossible without JS
- [x] Doc comment headers in every component checked against the spec by a test

## M6 · Polish for release
- [x] `<select>` with `<selectedcontent>` component, `<input type=range>` and colour with server round trip
- [x] Crate docs on docs.rs style: every pub item documented, `#![warn(missing_docs)]`
- [x] Examples in `loco-ui/examples/`
- [x] Publish dry run: `cargo publish --dry-run -p loco-ui`
- [x] Demo visual pass: one palette (`--lui-*` for light and dark, moss accent), one type scale, index grouped by platform feature, toolbar with a back link and the theme switch on every component page

## M7 · Optional enhancement script
- [x] `loco_ui::enhance`: one small script (`/lui/enhance.js`, content-hashed, immutable) that upgrades swap roots (`id` + `data-lui="swap"`) to fetch + replace, queued per root, with focus, flash, title, theme and URL synced
- [x] Counter, form, tabs, accordion, pager, theme toggle are swap roots; combobox searches as you type; range and colour mirror live; `:target` dialog fallback opens as a real modal; `<details>` popover fallback light-dismisses
- [x] Enforcement: exactly one `<script>` per page and it is the enhancement tag; no inline handlers; Blitz suite (no script engine) proves every route works without it
- [x] Headless Firefox check through geckodriver (`scripts/browser-check.mjs`, run by `scripts/verify.sh` when available)
- [x] Docs: README, CLAUDE.md, FINDINGS "with the script" section, spec entry

## M8 · Framework independence
- [x] `Caps::from_cookie_header(&str)` and `Caps::from_query(&str)` as the only entry points; the Axum extractor becomes a thin wrapper behind the `axum` feature
- [x] Every component returns `Markup` that also implements `Render`; a `string` feature (or `.into_string()` docs) shows use without Maud templates
- [x] `state::prg`, `flash` and `stream` compile without Axum: an `http` feature exposes `http::Response` builders, the `axum` feature wraps them
- [x] Example `loco-ui/examples/actix_server.rs` (or `hyper_server.rs`) rendering three components with the beacon route wired by hand
- [x] README: "Use with any server" section; CLAUDE.md workspace notes updated

## M9 · `loco-ui-caps` as its own crate
- [x] Move `caps.rs` (bitset, `@supports` beacons, cookie parsing, beacon route) into `loco-ui-caps/` in the workspace; `loco-ui` depends on it and re-exports `Caps`, `Cap`
- [x] Spec page `docs/caps.md`: how the beacons work, the first-view problem, what each flag tests, cookie format, how to add a flag
- [x] Standalone example: a raw `hyper` handler that reads `Caps` and prints one line per flag
- [x] `cargo publish --dry-run -p loco-ui-caps` passes; README of the sub-crate written for a reader who has never seen loco-ui

## M10 · Components admin panels need
- [x] `table`: server-side sort (`?sort=col&dir=asc` links in `<th>`), column filter (`<form method=get>` with `<search>`), sticky header, `aria-sort`; swap root
- [x] `paged_table`: the table plus page links (`?page=n`) and a per-page `<select>`; total and range shown; keyboard-reachable
- [x] `wizard`: multi-step form with PRG state in `UiState`, step list with the current step marked, back link that keeps entered values, review step
- [x] Demo routes `/table`, `/wizard` added to `PATHS` and `COMPONENTS`; Blitz assertions for sort links and step markers; Firefox check for in-place sort
- [x] Spec entries, README matrix regenerated, FINDINGS updated

## M11 · Options structs instead of positional arguments
- [x] Each component with more than three arguments after `id` takes an `Options` struct with `Default` (`DialogOptions { open, close_label, .. }`)
- [x] Builder-style setters (`.open(true)`) on every options struct; no macros
- [x] Old signatures removed in the same change, all call sites (demo, examples, doctests, tests) updated
- [x] Doc headers show the short form `dialog(&caps, "id", "title", body, Default::default())` and one full form

## M12 · Theming guide
- [x] `layout::Tokens` struct (`accent`, `bg`, `fg`, …, light and dark) with `Default` = ink and moss; `layout_with(&caps, title, theme, &tokens, body)` emits the overrides once per page
- [x] `docs/theming.md`: every `--lui-*` token, what it affects, contrast requirements, one worked example with a different palette
- [x] Demo `/theme-demo` (or a query flag on the index) rendering the same page under a second palette; Blitz screenshot pair `index-modern.png` vs `index-alt.png`
- [x] Test: no colour literal outside `layout.rs` (grep for `#[0-9a-f]{3,6}` in component CSS)

## M13 · Publish
- [x] `license`, `repository`, `readme`, `keywords`, `categories` in every publishable `Cargo.toml` (MIT; https://github.com/luis-serrano-l/loco-ui)
- [x] `CHANGELOG.md` with 0.1.0; version bump; `cargo publish --dry-run` for `loco-ui-caps` then `loco-ui`
      (both crates are 0.1.0; `loco-ui-caps` dry-runs clean; `loco-ui` alone cannot until `loco-ui-caps`
      is on crates.io, so `cargo package --workspace --exclude demo --exclude loco-ui-test`
      verifies both together)
- [x] docs.rs metadata (`all-features`), crate-level README rendered on docs.rs checked with `cargo doc --no-deps`
- [ ] The publish itself is an outward action: ask the owner, do not run `cargo publish` without a yes

## M14 · What htmx has that the enhancement script does not
Every item must keep the no-script path intact: the markup is the same, the script only reads
attributes. Blitz proves each route works without it; `scripts/browser-check.mjs` proves the
script does its job.
- [x] Partial swaps with explicit targets: `data-lui-target="#id"` on a form or link swaps that
  root instead of the closest one; `data-lui-swap="inner|outer|append|prepend"` chooses how.
  Without the script the same request is a full navigation to the same page.
- [x] Out-of-band updates: a response may carry extra swap roots marked `data-lui-oob`; the
  script replaces each matching `id` anywhere in the page (flash banner, counter in the header)
  and drops them from the main swap. Without the script the full page already shows them.
- [x] Request lifecycle feedback: `data-lui-busy` class on the root while a request is in flight,
  `aria-busy="true"`, submit buttons disabled, a `--lui-busy` CSS hook; optional
  `data-lui-indicator="#id"` element shown while pending. Failed requests fall back to a normal
  navigation so the user always sees the server's answer.
- [x] History and URL control: `data-lui-push="false"` keeps the URL, `data-lui-replace` uses
  `replaceState`, and Back/Forward restore the swapped roots from a cached copy instead of a
  reload; a `lui:swap` custom event fires after every swap for anything that must react.
- [x] Spec entry for the enhancement script updated, README "How the script works" section,
  Firefox checks for each attribute, FINDINGS on what the platform still cannot do.

## M15 · Components worth using
The components are too basic: each proves a platform feature but stops short of what an app
needs from it. Make each one something a real page would reach for, without giving up what
makes them simple: one function, one options struct, plain HTML you can `curl`, no script
beyond `/lui/enhance.js`, every state a URL or a form. One box per component; each box ends
with a demo route that shows the new behaviour, a Blitz assertion and (where the script is
involved) a Firefox check.
- [x] Dialog: sizes (`sm|md|lg`), a header with title and close, a footer slot for real actions
  (confirm form posting to a URL, cancel), `danger` variant, focus lands on the first field,
  `Escape` and backdrop close honour `closedby`; an optional `returns_to` so the server can
  redirect back to the page that opened it.
- [x] Popover menu: items with icons and keyboard shortcuts shown, separators and section
  headings, disabled and destructive items, a submenu that is another popover, items that are
  `<form method="post">` buttons for actions (not just links), placement options
  (`bottom-start|bottom-end|right`) via `anchor-name`, arrow keys move between items.
- [x] Tabs: lazy panels (a tab that is a link to `?tab.x=n` fetches only when opened), a badge
  count per tab, vertical orientation option, overflow to a `<select>` on narrow screens, the
  active tab underlined with a morphing `view-transition-name`.
- [x] Accordion: a "expand all / collapse all" pair of links, an item can carry a summary line
  and an icon, nested accordions, `open.<group>` accepts a list so several items can be open.
- [x] Combobox: multi-select with removable chips, grouped options (`<optgroup>` in the
  datalist), a "create new" row when nothing matches, keyboard navigation of server results,
  the current selection kept across a re-filter, async results marked with `aria-live`.
- [x] Table: row selection with checkboxes and a bulk-action form, column visibility toggles
  (`?cols=`), a per-row action menu (the popover), expandable detail rows (`<details>` in a
  cell), numeric alignment and column widths, empty and loading states, CSV link for the
  current filter.
- [x] Paged table: jump-to-page form, first/last links, ellipsis for long ranges, page size
  remembered per table in `UiState`, total row count formatted with separators.
- [x] Wizard: per-step server validation with messages beside the field and the step marked
  in error in the step list, optional steps that can be skipped, a progress bar, a summary
  that links each field back to its step, resume from the cookie after closing the tab.
- [x] Form: field groups with legends, help text and character counters (`<output>`),
  file inputs with accepted types, date/time/number inputs with min/max, textarea autosize via
  `field-sizing: content`, inline and stacked layouts, a "dirty" warning link-back is not
  possible without script and is recorded in FINDINGS.
- [x] Counter, range, color, select: stepper with min/max/step and a typed value, range with
  two thumbs (min/max pair as two inputs), colour with a preset swatch row and alpha, select
  with option groups, icons in options and a search box when it has more than ~15 options.
- [x] Flash and status: variants (`info|ok|warn|danger`), dismiss is a link that clears the
  cookie, multiple flashes stack, a `role="alert"` variant for errors, auto-hide via CSS
  animation with reduced-motion respected.
- [x] New: toast list, breadcrumbs, skeleton placeholders for streamed slots, empty states, a
  stat card, a sidebar/drawer navigation (`<dialog>` non-modal or popover), a command palette
  (search + datalist + popover) as the flagship "no script needed" demo.
- [x] Every options struct grows only setters that map to real HTML/CSS; the doc header of each
  component gains a "What it does not do without script" paragraph; README matrix, spec and
  FINDINGS updated as each box lands.

## M16 · Cut latency
Every page is one server round trip, so latency is the whole experience. Measure first, then
take the cheap wins, then the ones that cost structure. Each box records before/after numbers
in FINDINGS.md (`hyperfine` against the demo, Firefox navigation timing from
`scripts/browser-check.mjs`) so a change that does not move a number is reverted.
- [x] Measure: a `scripts/bench.sh` that starts the release demo and reports p50/p95 time to
  first byte and full response for `/`, `/table`, `/stream` cold and warm; Firefox
  `performance.getEntriesByType("navigation")` for the same routes; numbers in FINDINGS.md.
- [x] Cheap wins, server: `stylesheet()` built once (`OnceLock`) instead of per page; the
  `Tokens::css()` string cached; `Content-Length` on every response; `Cache-Control` verified
  (`no-store` on the `/lui/caps` beacons, which set a cookie; a content hash and `immutable`
  on `/lui/enhance.js`; corrected in M35, it said both were hashed); gzip/br on the demo through
  `tower-http` `CompressionLayer`; release profile with `lto = "fat"`, `codegen-units = 1`,
  `panic = "abort"` for the demo binary.
- [x] Cheap wins, page: the inline stylesheet minified (whitespace and comments stripped at
  build time, a test proves it still parses); beacons `loading="lazy"` and `fetchpriority="low"`
  so they never delay first paint; `<script defer>` stays last; `<link rel="preconnect">` not
  needed (no third party) and recorded as such; the caps cookie small enough to fit one
  `Set-Cookie`.
- [x] Cheap wins, script: `enhance.js` requests carry `Accept: text/html` and the server's
  fragment answer (`Lui-Enhance: 1`) used on every swap route in the demo, not only `/swap`,
  so a swap moves a few hundred bytes instead of the page; `fetch` with `priority: "high"`
  for user actions; prefetch on `mouseenter`/`focus` for same-origin links inside a swap root
  (`data-lui-prefetch`), cached for a few seconds and reused by the click.
- [x] Speculation rules: a `<script type="speculationrules">` is a `<script>` tag and so out
  of bounds by CLAUDE.md; instead `<link rel="prefetch">` for the index's component links and
  `<link rel="prerender">`-free; record in FINDINGS what the platform cannot prefetch without
  the rules script.
- [x] Streaming everywhere it pays: `layout` sends `<head>` and the shell before the body is
  built (an `http`-feature `Streamed` page for every demo route whose body waits on anything),
  `Transfer-Encoding: chunked` with an early flush after `</head>` so the stylesheet parses
  while the server works; measured on `/stream` and `/table`.
- [x] Structural: `Caps` from a bitset cookie is already O(1); `UiState` parse checked for
  allocations; Maud templates render into a pre-sized `String` (`html!` with capacity hints
  where a component knows its size); `paged_table` builds rows without intermediate `String`s;
  a `cargo bench` (criterion) for `layout`, `table` with 1 000 rows and `stylesheet()`.
- [x] HTTP/2 and HTTP/3 in the hyper example so many beacon images share one connection; a
  note in `docs/caps.md` on why the beacons cost nothing after the first visit (cookie) and
  how to serve them from the same origin as the page.
- [x] Docs: `docs/latency.md` with the numbers, what moved them, what did not, and the order a
  user should apply them to their own server; README gets one line pointing at it.

## M17 · Pleasant to use
Calling a component should read like describing the page. Today a call site can carry eight
positional arguments, a chain of setters and a `jar.get(...).map(...).as_deref()` just to
reach a value; the goal is call sites a newcomer reads once and understands, and that stay
short enough to scan. Every box lands with the demo and the doc headers rewritten to the new
form, and the old form kept only where removing it would break a published signature.
- [x] Audit: list every public signature and every demo call site with its argument count,
  the setters it needs, and what a reader must know to follow it; record the worst ten in
  `docs/ergonomics.md` with a proposed rewrite for each.
- [x] One obvious way in: each component has a short constructor for the common case
  (`dialog(&caps, "confirm", "Delete account", body)`) and options only for the rest;
  required text first, ids derived from it where the caller does not care.
- [x] Readable data: items, columns, fields and options built with `From` impls from plain
  tuples and `&str` where that reads better (`["Name", "Size"].into()`), without losing the
  builder form for the rare setting.
- [x] Less plumbing in handlers: extractors that hand a route the flash, the theme and the
  `UiState` together, so a route reads as "parse input, render components" in a few lines.
- [x] Fewer calls in the demo, more in the component: where a demo route stitches several
  helper calls around a component (building items, reading state, wrapping markup, formatting
  values), move that work into the component as an option so the route makes one call; the
  refactor should show how much a single component call can do, with the demo shrinking as
  proof and each moved piece covered by a test in the component's file.
- [x] Names read like HTML: option and setter names match the attribute or element they set
  (`.required()`, `.placeholder()`, `.open()`), one word where one word says it; a pass over
  every doc example so each reads top to bottom without jumping to another file.
- [x] Docs: `docs/ergonomics.md` shows before/after for each changed call site; README's
  first example is the most pleasant one the library can offer.

## M18 · Every component starts from `ui`
The owner looked at the demo after M17 and found the call sites still heavy (a 70-name import
line, `x_with(&ui, …, XOptions::default()…)`, `.state(&ui.state)` repeating `ui`, cookies parsed
by hand). Chosen shape (asked and answered): methods on `Ui` returning builders that render in
`html!` (`ui.dialog("Delete account").title(..).danger().confirm(..).body(html!{..})`), one
`use loco_ui::prelude::*`, no `_with` twins, no `XOptions`; handlers lose their cookie
plumbing through `Saved<T>` and `ui.redirect(to).ok(..).save(&value)`.
- [x] Core: `Ui` gains `page(title, body) -> Page` (an `IntoResponse` that writes back changed
  state and clears a shown flash, so no more `(ui, markup)`), `redirect(to) -> Redirect`
  (`.flash/.ok/.warn/.danger/.cookie`, `into_http`), `param`/`params` (decoded query, so
  components read their own input), `From<Caps>`, `Default`. `prg`/`prg_parts` removed.
  `dialog` is no longer remembered in the `lui-ui` cookie.
- [x] `saved.rs` (`axum` feature, serde + serde_urlencoded): `Saved<T>` extractor, cookie
  `lui-<type-name>`, `Redirect::save`/`forget`.
- [x] Every component converted to a builder with `impl Ui { fn x(..) }` in its own file:
  flash, toasts, breadcrumbs (`.link().here()`), theme_toggle, stat, skeleton, empty_state,
  counter (`.apply(op, typed)` for the handler), range/range_pair, color, select
  (`.options/.group/.groups`, `.search(action)` reads `<name>-q`), combobox (reads `?q`/`?sel`,
  results default to matching suggestions), pager (reads `?page`, `.rows(|i| ..)`), dialog
  (id = slug of trigger, `.small()/.large()`, `.cancel()`), drawer (`.nav().body()`), menu
  (`ui.menu`, item modifiers apply to the last item, `.submenu(text, items)`), tabs
  (`.tab/.lazy/.badge`), accordion (`.item/.icon/.summary`), form (`ui.form(action)`/`ui.fields()`,
  `.text/.email/.number/.pattern/.textarea/.file/.date/.time/.select/.checkbox/.hidden`,
  last-field modifiers, `.group(legend)`), wizard (`.step(title, fields|markup)`,
  `.optional()`, `.review(title)` generated from the fields, `.errors()`, `Posted::from_pairs`,
  `.link(n)`, `.current()`), table (`ui.table(id, href).column().sortable().numeric().width()`,
  reads sort/q/page/cols, `.sort()/.filter()/.visible()/.page()/.per_page()` for the route,
  `.rows()`, `.paged(total)`), palette (`.group/.command/.commands/.keywords`, `.exact()`),
  stream (`ui.stream`, `ui.slot`). lib.rs: `prelude`, slim re-exports, tests rewritten.
  Examples (render_page, axum_server, hyper_server) and the bench rewritten.
- [x] `cargo test -p loco-ui --all-features` green (38 unit, 54 doc), and the crate builds
  with no features and with `--features http`.
- [x] Demo rewrite (`demo/src/lib.rs`): one prelude import, every route in the new form, each
  handler `Page`/`Redirect`, `Saved<Settings>`/`Saved<Count>`/`Saved<Signup>`/`Saved<Inputs>`
  instead of hand-parsed cookies (cookie names change to `lui-*`: check `loco-ui-test`
  and `scripts/browser-check.mjs` for the old `count`, `settings`, `inputs`, `wizard`, `notes`
  cookies), dialog page keeps `.id("confirm")` so `/dialog?dialog=confirm` in `PATHS` still
  works, table + CSV share one `fn files_table(ui)`, palette redirects via `.exact()`,
  wizard uses `.review()` and `Posted`. Goal: the demo visibly shorter; count lines before/after.
- [x] Demo tests (`demo/src/lib.rs` tests), `loco-ui-test` (Blitz) and
  `scripts/browser-check.mjs` pass; look at `tests/shots/` (form select field and wizard
  review are new markup).
- [x] Docs: README first example and "How to read this crate" (signatures section is stale:
  describes `name`/`name_with`/`XOptions`), the "Use with any server" table (`prg` rows),
  `docs/ergonomics.md` before/after for the M18 shape, `docs/state.md`, CLAUDE.md component
  convention #5 (now: builder struct + `impl Ui` method in the component file, modifiers on
  the last item, `impl Render`), FINDINGS if Blitz changes. Grep for `_with(`, `Options`,
  `prg`, `popover_menu`, `command_palette`, `Streamed::page` across docs.
- [x] `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`,
  `scripts/verify.sh`, then one local commit "M18: every component starts from ui". Do not push.

## M19 · A demo that teaches
Asked by the owner during M18: each component page shows how it is written, and the demo
gets a second visual pass.
- [x] Code snippet on every component page, in a box under the live component: the lines
  between `// code: <href>` and `// end code` markers in `demo/src/lib.rs`, cut from the file
  itself (`include_str!`) so the page and the code cannot drift (markers instead of the planned
  const, which would have been a second copy). Highlighted on the server by `highlight()`
  (keywords, strings, numbers, types, comments, macros, methods), coloured only with
  `--lui-*` tokens (`.lui-snippet`, `.lui-hl-*` in `layout.rs`); no script. A test checks
  every component page has a snippet and that the box shows exactly that code.
- [x] Visual pass with the frontend-design skill. Plan: keep ink and moss (tokens only), spend
  the boldness on one element, the plate: the live component on a stage (`--lui-surface`)
  with the code box joined under it, one per page. Index rows became a two-column grid
  (name, then a plain-words line of what the component is for, then the chips); the same
  line is the lede under each component title; chips no longer break mid-word. Reviewed
  against the defaults: no card grid, shadows, gradients or eyebrows. Checked in Firefox
  (light and dark, 1280 and 420 wide) and the Blitz PNGs. The colour-literal test no longer
  mistakes `white-space` for a colour.
- [x] Replace the demo's hand-written `highlight()` with `syntect` (asked by the owner): a
  dependency of `demo` only (`default-syntaxes`, `regex-fancy`; no bundled themes, no
  onig C build), never of `loco-ui`. Its parser and Rust grammar decide the scopes; the
  demo maps scope prefixes to the same seven `lui-hl-*` classes coloured by `--lui-*`
  tokens, rather than `ClassedHTMLGenerator`, whose class-per-scope spans were about ten times
  the markup. Every snippet is highlighted once (`LazyLock`, warmed on a thread when the router
  is built; about 1 s in a debug build). Maud's `@if` shows `if` as a keyword and the `@` plain.
- [x] README "Run the demo" updated (index groups, the plate, the code markers, syntect) and
  CLAUDE.md notes the markers; clippy/tests/`scripts/verify.sh` green, local commit.

## M20 · The shadcn look
The owner found the M19 visual pass not good enough and asked for a modern look borrowed from
the best component libraries rather than an original one. Chosen (asked and answered): follow
shadcn/ui (MIT) closely, drop ink and moss for its neutral default, system fonts only (no web
font). References by job: shadcn/ui for tokens, spacing and states; Basecoat UI (shadcn as
plain HTML/CSS) for markup structure; Radix Colors for status scales; Pico CSS / Open Props for
native elements shadcn replaces with React (`<dialog>`, `<details>`, `<select>`, date, range);
Vercel Geist for dense tables and stats. Paid kits (Tailwind UI, Catalyst) are not copied.
Done before M21 so the primitives are born in this look.
- [x] Tokens: `Palette` gains the shadcn roles it lacks (`card`, `popover`, `secondary`,
  `accent` as hover surface, `primary`/`on_primary`, `input`, `ring`), keeping `--lui-*`
  names; `Tokens::default()` is shadcn's neutral (zinc) light and dark, primary near-black /
  near-white. `radius` 0.5rem with derived `--lui-radius-sm/-lg`. ok/warn/danger from Radix
  Colors steps 9/11. Docs and `docs/theming` updated; the "ink and moss" wording removed.
  Done: the old brand token became `--lui-primary`/`--lui-on-primary` everywhere and
  `--lui-accent` is now the hover surface. Status colours use Radix step 11 (red/green/amber),
  the text step, so each clears 4.5:1; danger buttons put `on-primary` on it (5.0 / 8.4).
  `--lui-radius-sm/-lg` are derived as radius ∓ 4px, so a radius needs a unit (`"0px"`).
- [x] Type: system stack only (`ui-sans-serif, system-ui, -apple-system, "Segoe UI", Roboto,
  "Helvetica Neue", Arial, sans-serif`, mono `ui-monospace, SFMono-Regular, Menlo, Consolas`),
  shadcn's scale (text-sm 0.875rem body in controls, 1.25/1.5 line heights, 500/600 weights),
  `-webkit-font-smoothing: antialiased`, tabular numbers in tables and stats.
  Done: the stacks are `--lui-font-sans`/`--lui-font-mono` on `:root` (base rules, not
  `Tokens` fields); every component's sizes snapped to the scale (0.75/0.875/1/1.125/1.25/1.5/
  2.25rem) and 700 weights to 600.
- [x] Base styles in `layout.rs`: shadcn heights and paddings (controls h-9 = 2.25rem, px-3/px-4),
  1px `--lui-input` borders, `shadow-xs` on controls, `shadow-lg` on dialog/popover,
  focus-visible as a 3px `--lui-ring` at 50% opacity, `aria-invalid` red ring, disabled at
  50% opacity, hover as `--lui-accent` surface. Native `<select>`, checkbox, radio, range,
  date and `<details>` restyled to match (`appearance`, `accent-color`).
  Done: `--lui-shadow-xs/-lg` are emitted by `Tokens::css()` beside the radii (rgb literals
  live there, not in component CSS); `--lui-radius-sm` became radius − 2px so controls land
  on shadcn's 6px `rounded-md`. The plain button is shadcn's outline variant. The select
  chevron is two gradients in `--lui-muted` (no data-URI SVG, which would need a literal);
  `select.rs` drops it where `appearance: base-select` draws its own picker icon.
- [x] Every existing component's CSS re-tuned to these values (dialog, drawer as shadcn sheet,
  popover/menu as dropdown-menu, tabs as the muted pill list, accordion, toast as sonner-style
  cards, table, pager as pagination, badge-like chips, skeleton, palette as command).
  Done: `Tokens::css()` also emits `--lui-overlay` (black/50, as shadcn), used by every
  backdrop; all floating layers take `--lui-popover` and `--lui-shadow-lg`. Tabs: each
  summary paints its slice of the muted pill and `.lui-tabs-mark` became the raised chip
  (the Blitz test now checks the chip, inset 3px). Toasts and flashes are neutral cards with
  a level dot. Link-as-button rules repeat the button values until M22 builds them on the
  primitive.
- [x] The demo takes the same look (index, plate, code box); syntect classes recoloured.
  Done: index groups are grids of cards (the title link stretches over the card), "built on"
  items are outline badges, the stage is a preview box over a `--lui-surface` code block, and
  the seven `lui-hl-*` classes use danger/ok/warn/muted/fg (GitHub-like, still tokens only).
- [x] Side-by-side check: for each component, a Firefox screenshot of the demo (light and dark,
  1280 and 420 wide) next to the shadcn docs page for the same component; mismatches fixed
  or noted. `tests/shots/` refreshed; the colour-literal test still passes.
  Done with `scripts/look.sh` (17 pages × light/dark × 1280/420, plus the shadcn docs page,
  into `target/look/`). Fixed: the dialog footer now stacks full width under 40rem (confirm
  on top, as shadcn's `flex-col-reverse`) and the dialog wraps under its trigger instead of
  squeezing beside it; table number cells no longer wrap and `code` in cells is plain text.
  Noted, kept: shadcn centres its preview in a tall box, the demo stage is left-aligned
  because it carries explanatory text; toasts only appear after a POST, so Firefox cannot
  shoot them (the Blitz toast shot covers them); the wizard has no shadcn counterpart.
- [x] README (screenshot, theming section) and FINDINGS updated; clippy, tests,
  `scripts/verify.sh` green; local commit.
  Done: `docs/screenshot.png` (the table demo split light/dark, from Firefox) heads the README;
  the theming bullet names the derived radius/shadow/overlay tokens, the font properties and
  `scripts/look.sh`; FINDINGS has an M20 section.

## M21 · Primitives
The owner found the library "in the middle of nowhere": 30 components, but no button (buttons
are only global element CSS in `layout.rs`) and no calendar, and components barely reuse each
other. A "React for Rust" was discussed and rejected: client-side reactivity contradicts the
no-script rule, and Leptos/Dioxus/Yew own that space. Chosen direction (asked and answered): a
layered design system: primitives → existing components rebuilt on them → flagship widgets
→ a documented way to write your own. The first thing a user looks for is a button.
- [x] `button.rs`: `ui.button(text)` with `.primary()/.danger()/.ghost()/.small()/.icon()`,
  `.submit()/.reset()`, `.command(cmd, target)` (invoker), `.popovertarget()`, `.form(id)`,
  `.name().value()`, `.disabled()`, `.loading(bool)`; `ui.link_button(text, href)` with the
  same look. The global `button {}` CSS in `layout.rs` moves into `button::CSS` as `.lui-button`.
  Done: modifiers are `lui-button-{primary,danger,ghost,small,icon}`; bare `button` and
  `button.lui-primary`/`.lui-danger` keep the same rules (same specificity as before) so
  hand-written and not-yet-migrated buttons look unchanged until M22. The button submits by
  default and becomes `type="button"` with a command or popover target; without invoker
  commands a popover command falls back to `popovertarget`/`popovertargetaction`. Also
  `.label()` (aria-label, for icon buttons) and `.class()` (a component's part name, for M22).
  A loading button is `disabled` + `aria-busy` with a CSS spinner; a disabled link loses its
  `href`.
- [x] `input.rs`: `ui.input(name, label)`, one labelled field (label, hint, error,
  `aria-describedby`), same setters as form fields; `ui.checkbox`, `ui.radio_group`,
  `ui.switch` (checkbox with `role=switch`).
  Done: the field renderer, `Field` and `FieldKind` moved out of `form.rs` into `input.rs`,
  and `ui.form` now renders its fields through it (one renderer, which is M22's second box
  done early), with the `.lui-field*` CSS. `ui.input` takes the type as a setter
  (`.email()`, `.password()` (never echoed back), `.number()`, `.pattern()`, `.textarea()`,
  `.file()`, `.date()`, `.time()`) plus `.id()`; `ui.checkbox`/`ui.switch` share the builder
  (`.checked(bool)`); `ui.radio_group(name, legend).option(value, label)` is a fieldset with
  one `required` radio. The switch is `appearance: none` with a `::before` thumb.
- [x] `badge.rs`, `card.rs` (`.header/.body/.footer`), `icon.rs` (small inline-SVG set, no
  font), `avatar.rs`.
  Done: `ui.badge(text)` (primary fill; `.secondary/.danger/.outline/.ok/.warn`, `.href`);
  `ui.card()` with `.title/.description/.header(markup)` (the header markup is the top-right
  action), `.body`, `.footer`, `.id`; `Icon` (28 Lucide shapes, ISC, in the prelude, renders
  decoratively on its own) and `ui.icon(Icon::X).label(..)` for a named one; `ui.avatar(name)`
  with `.src/.small/.large`: initials under the `<img alt="">`, so a failed load shows them
  with no `onerror` (the img overhangs the clipped circle by 2px to hide Firefox's broken-image
  frame). Found on the way: a crate using `html!` from the prelude still needs its own `maud`
  dependency, since the macro expands to `maud::` paths; M24's docs must say so.
- [x] Layout primitives: `ui.stack()`, `ui.cluster()`, `ui.grid(min)`, `ui.split()`, CSS-only,
  gaps from `--lui-space-*` tokens.
  Done: one file each (`stack.rs`, `cluster.rs`, `grid.rs`, `split.rs`); each takes its
  content as `Markup` (`ui.grid(min, content)`, `ui.split(side, main)`). `Tokens::css()`
  derives `--lui-space-{1,2,3,4,6,8}` (n × 4px by default, Tailwind's steps) and `.gap(n)`
  adds a `lui-gap-n` class from `layout.rs`; default gaps sit in `:where()` so the class
  always wins. Extras: `cluster.between()/.end()`, `split.side_width()/.side_end()`. The grid
  minimum and split width travel as a custom property in a `style` attribute (a note for
  M26's CSP box: that needs `style-src-attr`, which the inline `<style>` already implies).
- [x] Demo pages, `PATHS` entries, doctests and README matrix for each; Blitz test for button
  variants and the focus ring.
  Done: four pages in a new "Primitives" group (`/button`, `/field`, `/card`, `/layout`),
  in `PATHS` and `COMPONENTS`; ten `SPECS` entries (README matrix regenerated). Blitz tests
  `buttons_badges_and_icons` and `fields_cards_and_layouts`. The focus ring is checked in
  Firefox (`browser-check.mjs` tabs onto the button: `:focus-visible`, 3px outline), because
  Blitz never matches `:focus-visible` (#839). Found and handled: the test harness now enables
  Blitz's `svg` feature (icons were unpainted); Taffy lays out one column when a grid track
  minimum uses `min()`, so `ui.grid` only uses it under 30rem; the switch is a plain box in
  Blitz (#258). `.error("")` means no error. All in FINDINGS.

## M22 · Components rebuilt on primitives
One change to the button restyles every dialog, pager and table.
- [x] Every component that renders a `button`, `input`, label+field or chip uses the primitive
  builders internally: dialog, drawer, popover/menu, counter, pager, table, paged_table,
  form, wizard, select, combobox, color, range, theme, tabs, palette, empty_state.
  Public API unchanged.
  Done: every visible button, and every link or `<summary>` drawn as one, is `Button` (menu
  triggers, dialog/drawer open-cancel-close with `Icon::X`, counter ±/Reset/Set, "Load more",
  pagination links as ghost/outline link buttons, filter/Go/Show, bulk actions, wizard
  Back/Skip/Next, theme toggle group, colour swatches, empty-state actions, palette trigger);
  `<summary>` fallbacks carry `class="lui-button"`. Search/filter/number boxes are `Input`
  (`.hide_label()` keeps the label as `aria-label`). `Button` now holds `Caps` rather than
  `&Ui` (components holding only caps build one with `Button::new`), and gained `.content()`,
  `.id/.role/.title/.style/.aria_haspopup/.pressed/.accesskey/.aria_keyshortcuts/.rel/.current`
  and `.formmethod/.formaction/.formnovalidate`; `Input` gained `.search/.hide_label/.list/
  .autocomplete/.autofocus/.inputmode/.step/.aria_controls/.class`. A table row's menu trigger
  is a small ghost icon button (`Icon::Ellipsis`, "Row actions"). Left as they are, on purpose:
  menu items (shadcn's DropdownMenuItem is not a Button either), tab summaries, `<select>`,
  range sliders (range.rs is itself the slider primitive), row checkboxes and hidden inputs.
  The demo's own raw buttons moved to `ui.button` too.
- [x] `form.rs` fields delegate to `input.rs` (one field renderer, not two).
  Done in M21's input box: `Field`, `FieldKind` and the renderer live in `input.rs`; `form.rs`
  holds a list of `Field`s and renders each with `(f)`.
- [x] Delete the per-component button/input CSS the primitives now carry; measure
  `stylesheet()` bytes and the bench before and after.
  Done: the native-control rules (inputs, selects, checkboxes, file, focus and disabled
  states) moved from `layout.rs` into `input.rs` and `button.rs`; the copies of the button look
  in dialog, drawer, pager, paged table, table, palette and popover are gone. Component-owned
  controls got part classes (`lui-color-input`, `lui-range-input`, `lui-counter-input`,
  `lui-table-filter-input`, `lui-table-check`, `lui-palette-input`, `lui-select-filter`,
  `lui-combobox-input`, `lui-paged-table-page`), so no component CSS targets bare `button` or
  `input` any more; the wizard's and the dialog body's field rules became `.lui-field` ones
  (the demo's dialog field is `ui.input` now).
  Measured against pre-M21 (`167dfd1`), release build, same machine:
  | | pre-M21 | before this box | after |
  |---|---|---|---|
  | `stylesheet()` bytes (gzip) | 49 305 (8 702) | 51 841 (9 455) | 51 605 (9 404) |
  | `/table` HTML, 25 rows | 81 365 | 96 038 | 88 263 |
  | bench `layout` | 12.9 µs | | 12.9 µs |
  | bench `table 1000 rows` | 162 µs | | 164 µs (noise ±10%) |
  | bench `paged_table 25 of 1000` | 8.2 µs | 16.6 µs | 12.2 µs |
  The stylesheet is 2.3 KB (0.7 KB gzip) larger than before M21 for ten new primitives; the
  duplicates removed here were small because M20 had already reduced them to overrides.
  Two regressions found and cut: paged_table built a link string for every page (41) instead
  of the ~11 shown, and each row's menu carried an inline SVG ellipsis (≈330 B a row), now the
  `⋯` glyph. The remaining paged-table cost is the richer markup (ghost/outline page buttons
  with icons and attributes).
- [x] A test fails if a component's CSS styles bare `button`/`input` selectors outside
  `button.rs`/`input.rs`.
  Done: `lib.rs::tests::only_the_primitives_select_bare_buttons_and_inputs` reads every
  selector prelude of the minified component CSS (skipping at-rules), anywhere in it,
  `:is()`/`:where()` arguments included, and names the offending selector. `select`,
  `textarea` and `summary` are not covered: the box asks for buttons and inputs, and
  components still style their own `<select>` (select.rs) and `<summary>` (tabs, accordion).
- [x] CLAUDE.md component convention 8: a component builds its parts from primitives
  (`ui.button`, `ui.input`, `ui.card`…), never raw `button`/`input` with its own CSS.
  Update `docs/` and FINDINGS.
  Done: convention 8 names the primitives, the part-class rule, the test that enforces it and
  the exceptions; `docs/theming.md` says buttons and controls are styled in one place each;
  FINDINGS has an M22 section.
- [x] `tests/shots/` compared before and after; only intended visual diffs.
  Done: Blitz shots from `999e74b` (end of M21) against now, pixel-diffed (all 55 exist on
  both sides, same size). Every page differs only in the theme toggle (small ghost buttons in
  the group); beyond that: counter (± icons, ghost "Reset"), dialog (the body field is
  `ui.input`, 7px tighter), toast (buttons in a cluster), wizard (field spacing from
  `.lui-field`), table ("Columns" with a chevron, ghost `⋯` row menus instead of "⋯ ▾"),
  popover (chevron icons on the triggers), palette (search icon in the trigger), dashboard (the
  empty-state link is an outline button). All intended; nothing else moved.

## M23 · Flagship widgets
The showcase for "wait, this needs no JS?".
- [x] `calendar.rs`: server-rendered month grid, previous/next month as links (`?month=`),
  day cells as links or radio inputs, `.min/.max/.disabled(fn)`, `.events(..)`, week start;
  swap root for in-place month changes.
  Done: `ui.calendar(name)`; the picked day is `?<name>=YYYY-MM-DD`, the month
  `?month.<name>=YYYY-MM` (named like the other state keys; plain `?month=` would clash with
  two calendars on a page). `calendar::Date` is a small civil date (parse, weekday,
  add_days/add_months, today in UTC) so no date crate is needed. Setters: `.today()` (override
  the server clock), `.min/.max`, `.disabled(fn(Date) -> bool)`, `.event(date, text)` (the
  adder form of `.events`), `.sunday_first()` (Monday by default), `.radio()` and
  `.required()`. `Ui::link_with(key, value)` builds the "this URL with one parameter changed"
  links. Demo `/calendar` (weekends off, two events); in `PATHS`, `COMPONENTS` and `SPECS`.
- [x] `date_picker.rs`: calendar inside a popover (no popover → inline grid) writing a form
  field; native `input type=date` when the caller asks for `.native()`.
  Done: `ui.date_picker(name, label)` with `.value/.min/.max/.disabled/.required/.native`.
  The popover holds the calendar in radio mode (checked radio = the posted value), anchored
  under the button where anchor positioning exists. After a month link the calendar comes
  back laid out in the page, since a popover cannot arrive open. The button shows the saved
  date ("24 September 2026"); without script it does not follow a new pick until the form is
  sent. `Calendar::value()` added so a form's saved date shows. Demo: a GET form on
  `/calendar`; the browser check opens the popover and picks a day.
- [x] `table` upgrades: row selection with bulk actions (checkboxes + one form), inline edit
  row via PRG, sticky header.
  Done: selection with bulk actions (M10's `form=` checkboxes and one bulk form) and the sticky
  header were already there; inline edit is new. `Table::edit(action)` plus `.editable()` per
  column and `Row::values(..)` (the raw text of each cell): every keyed row gets an "Edit"
  link to `?edit.<id>=<key>` (all other parameters kept, page included), and that row draws
  its editable columns as text boxes tied by `form=` to one POST form after the table (a form
  cannot wrap a `<tr>`), with Save and Cancel. The route saves and redirects to the posted
  `returns_to`. Demo: `/table`'s Kind column, saved per visitor in a cookie (`/table/edit`
  only redirects back to `/table…`). Blitz test `table_row_edits_in_place`; the browser check
  edits, saves and reads the new value. `Ui::link_without` and `Input::form` added.
- [x] `upload.rs`: file input with a preview list after the round trip; progress only through
  the enhance script, no-script path intact.
  Done: `ui.upload(action, name)` with `.accept/.multiple/.hint`, `.file(name, bytes)` plus
  `.preview(src)` and `.href(url)` for the file added last, and `.remove(action)` (a Remove
  button per file posting `<name>=<file>`). A dashed drop zone around the file input, then the
  Upload button, then the list. `enhance.js` sends a multipart form holding
  `<progress data-lui-progress>` through `XMLHttpRequest` to fill the bar (the served budget
  goes from 10 to 11 KB, now 10,564 bytes). `Icon::File` added (29 icons). Demo `/upload`:
  per-visitor, capped, in memory; raster images inline, anything else as an attachment. The
  browser check uploads a real file in place.
- [x] `kanban.rs`: moving a card is a form post per column.
  Done: `ui.kanban(action)` with `.column(key, title)`, `.limit(n)` (shows `n / limit`, red past
  it; the server decides whether to refuse), `.card(key, title)` and `.note(text)` for the card
  added last. Each card has ghost arrow buttons to the neighbouring columns posting
  `card=<key>&to=<column>`; the route moves it (last in the new column) and redirects. A swap
  root, and `view-transition-name` per card where supported, so the card slides across with the
  script. The board scrolls sideways with snap on narrow screens. Demo `/kanban` (per visitor,
  in a cookie); the browser check moves a card and back.
- [x] Demo pages, Blitz screenshots, browser-check steps for the calendar swap.
  Done: `/calendar` (calendar plus a date-picker form), `/upload`, `/kanban` and the table's
  edit state are in `PATHS` (Blitz shots for each) and `COMPONENTS`. The Blitz test
  `calendar_date_picker_upload_and_kanban` checks the week rows, picked and blocked days, the
  month link, the closed popover, the in-page calendar after a month link, the multipart form
  and the kanban columns. The browser check changes month and picks a day in place, opens the
  date picker, uploads a file, moves a kanban card and edits a table row. Blitz draws no file
  picker (#258, in FINDINGS). README's summary lists the new widgets.

## M24 · Write your own component
The React idea worth keeping: a component model users extend, not a closed catalogue.
- [x] `docs/components.md`: a component from primitives in about 30 lines (builder holding
  `&Ui`, an extension trait for `impl Ui` in user crates, `impl Render`, CSS const, swap id).
  Done: a newsletter box (`ui.subscribe(action)`: a card with `ui.input` and `ui.button`,
  a thank-you state read from `?subscribed`, a swap root, a CSS const on tokens), its routes
  and assertions on the output; the whole page is included under `#[cfg(doctest)]` so its
  code runs with `cargo test`. The rules follow: extension trait, input from `ui`, primitives
  only, tokens only, an own class prefix, `Page::css`, one variant per request, swap roots,
  `Saved<T>` needs named fields, Blitz for tests, and `maud` as a direct dependency. Needed
  two helpers from the next box, added here: `loco_ui::slug` is public and `Page::css` exists.
- [x] Public helpers users need: `slug`, `enhance::swap_id`, `caps`, and a way to add CSS to
  `ui.page()` (`Ui::with_css` or `Page::css`).
  Done: `loco_ui::slug` and `Page::css` (with the guide, previous box); `enhance::swap_id`
  and `loco_ui::caps` were already public. Added `Ui::link_with(key, value)` and
  `Ui::link_without(key)` (made public, with a doctest): the "same page, one parameter
  changed" links the calendar and table use, which a user component needs just as much.
- [x] A user-land `ui.pricing_card()` in the demo crate, built only from primitives.
  Done: `demo/src/pricing.rs` holds `PricingExt` (the extension trait), `PricingCard` (`.period`,
  `.blurb`, `.feature` per line, `.cta(text, href)`, `.featured()`) and `PRICING_CSS` (classes
  `demo-*`, tokens only). The card is `ui.card` with `ui.badge`, `ui.link_button`, `ui.stack`
  and `Icon::Check`; nothing private is used. `/pricing` shows three tiers in `ui.grid`, a
  monthly/yearly switch of `ui.link_with`/`link_without` links, and adds the CSS with
  `Page::css`. It is the "Your own" group on the index. Blitz test
  `a_component_written_outside_the_library`: three cards, equal heights, the CSS inlined once,
  the featured button primary, yearly prices.

## M25 · Positioning for release
- [x] README opening: "the no-JS UI kit for Rust servers", a layers diagram first
  (primitives → components → widgets → yours), then a comparison with Leptos, Dioxus and
  htmx + hand-written Maud.
  Done: the tagline and one paragraph, `docs/layers.svg` (diagram-design skill, big-text
  profile, a standalone SVG linked from the README: five bands from the HTML/CSS platform up
  to "Yours", which is the one accent band), a paragraph on what the layering buys, and a
  table against Leptos/Dioxus and htmx + Maud (where the UI runs, required JS, behaviour with
  script blocked, components, state) with when to pick which. The screenshot and the code
  sample follow unchanged.
- [x] Demo index grouped by layer.
  Done: the index is four layers, bottom up as in `docs/layers.svg`: Primitives, Components
  (with Overlays, Disclosure, Navigation, Input, Feedback and Server state as sub-headings),
  Widgets (calendar, upload, kanban) and Your own (the pricing card), each with a one-line
  blurb; the lede counts them ("4 primitives, 19 components, 3 widgets and one of your own").
  A demo test fails if an index entry's group sits in no layer.
- [x] M13 (Publish) happens after M26.
  Recorded: M13's publish box stays on hold in BLOCKED.md (the owner's yes, never on their
  behalf), and is not taken before M26 is through; M26's naming box may still change what is
  published.

## M26 · Compete on the guarantee, not the catalogue
`maud-ui` (crates.io, MIT, 0.20.3 on 2026-09-23) already ships the same stack and look: Maud,
shadcn styling, 84 components, 31 blocks, 15 JS widget shells. It needs htmx plus an 89 KB
(24 KB gzip) script and 313 KB (44 KB gzip) of CSS, its no-script claim is untested (its docs
say the no-JS browser check "was not run"), and its API is `Props { .., ..Default::default() }`.
Do not chase its breadth or wrap JS widgets. Win on what it cannot promise: zero required
script, proven in CI, with server-side flows included.
- [x] Name: `maud-ui` rules out a generic `*-ui`; the differentiator belongs in the name.
  Proposed `nojs-ui` (+ `nojs-ui-caps`, `nojs-ui-test`, Axum stays the `axum` feature; free
  on crates.io as of 2026-09-24), or keep `axum-nojs`.
  Answered 2026-09-24: keep `axum-nojs`. Reversed 2026-09-25: renamed to `loco-ui` (prefix
  `lui-`, macro `lui!`), because "nojs" promised no JavaScript while an optional script ships;
  history kept by moving the directories in a commit of their own.
- [x] Measure and publish: bytes shipped per demo page (HTML, CSS, script = 0 required),
  `stylesheet()` size raw and gzip, next to maud-ui's numbers; a bench or test keeps them
  from regressing.
  Done: README "What a page weighs": stylesheet 57.6 KB (10.3 KB gzip), demo pages 62–80 KB
  (11.8–13.5 KB gzip) with the stylesheet inlined, 0 required script, the optional one 10.6 KB
  (3.6 KB gzip), beside maud-ui's 313 KB CSS / 89 KB script. Tests: `stylesheet()` under
  64 KB (loco-ui), every `PATHS` page under 96 KB in both caps variants (demo); the
  shadow-DOM stream carries the stylesheet twice (117 KB), gets 128 KB, and is in FINDINGS.
- [x] Strict CSP: the demo sends `Content-Security-Policy: script-src 'none'` (and `'self'`
  only when the enhancement script is on); a test asserts every route renders under it and
  README documents the header.
  Done: `enhance::CSP` (`script-src 'self'`) and `enhance::CSP_NO_SCRIPT` (`'none'`), sent by
  the `enhance::csp` middleware on HTML answers without a policy of their own; which one is
  decided by `Page::without_script()` (a response extension, nothing on the wire). The demo
  layers it and serves any page script-less with `?script=off`. Test
  `every_route_is_served_under_a_strict_csp` checks the header on every `PATHS` route and the
  `'none'` variant; the Firefox check passes with the policy in force. Styles need
  `'unsafe-inline'` (inlined stylesheet, a few `style` attributes); README documents it.
- [x] README badge line: "0 KB JavaScript required · verified by a script-less renderer (Blitz)
  in CI", linking the only-one-script test and the Blitz suite.
  Done: a text line under the title (no image badge: no third-party badge service), linking
  `loco-ui-test/tests/demo.rs` (Blitz) and `demo/src/lib.rs` (the only-one-script test), plus
  "strict CSP". True as written: `.github/workflows/rust.yml` runs `cargo test --workspace`,
  which runs both.
- [x] Comparison page in docs (`docs/comparison.md`): maud-ui, htmx + hand-written Maud,
  Leptos/Dioxus on required JS, CSP, no-script proof, API shape (builder vs `Props`), server
  state; side-by-side of `ui.button("Ship it").primary()` vs `button::render(button::Props {..})`.
  Done: a table on where the UI runs, required JS, behaviour with script blocked, proof,
  strict CSP, CSS shipped, components, server state and API shape; the button side by side
  (the Props field names marked illustrative, maud-ui's source not read here) with why the
  builder fits; when to pick which. Linked from the README.
- [x] API shape stays builders (asked and answered after the owner weighed maud-ui's
  `Props { .., ..Default::default() }`; M11 tried options structs and M18 removed them). Why:
  components read their input from `ui` (params, state, caps, swap ids), which a detached
  struct cannot; list adders with last-item modifiers (`.tab(..).badge(3)`) beat nested
  `vec![Item { .., ..Default::default() }]`; short calls stay short inside `html!`; setters
  carry meaning (no-arg switches on, `bool` from a condition, `.id()` derived by `slug`).
  Take the two things Props does better:
  - [x] Builders are plain data: every builder derives `Clone` and `Debug` so a route can
    build one in a loop, keep it in a variable, or pass it around; a test or clippy-style
    check fails on a builder missing either.
    Done: `Pager` and `Tabs` held boxed closures; they are `Rc` now, so both are `Clone`,
    with a hand-written `Debug` that prints a closure as `<fn>`. `Streamed` owns its fill
    futures and is `Debug` only (documented). Test `every_builder_is_clone_and_debug` reads
    every `pub struct` in `src/`.
  - [x] Every option discoverable in one place: each component's rustdoc groups its setters
    (required call, switches, conditions, list adders and their modifiers) on the builder
    type, and `docs/comparison.md` shows the builder next to the equivalent Props call.
    Done: 38 builders carry a "**Setters.**" paragraph grouping values and items, no-argument
    switches and `bool` conditions (the required call is the `ui.x(..)` method it names);
    test `every_setter_is_listed_on_its_builder` fails when a setter is missing from it (it
    caught 14 on the first run). `docs/comparison.md` has the side by side.
- [x] Complete flows, not just widgets: a demo "app" section with sign-in with server
  validation errors, create/edit/delete via PRG with flash, a filterable paged table, and a
  multi-step wizard, all with script off; each a Blitz test.
  Done: a "Complete flows" group on the index. `/app/signin` (server checks; mistakes
  re-render the form with messages beside the fields, the email kept and the password never
  echoed; success sets a session cookie and redirects) and `/app/notes` (add, rename in place,
  delete from the row menu, each Post/Redirect/Get with a flash; the list is a filterable,
  sortable, paged table). `Form::password` added. The wizard was already at `/wizard` with its
  Blitz test. Blitz test `a_whole_app_flow_with_no_script` walks it with a cookie jar: bad
  sign-in, good sign-in, add, edit in place, delete, rendering each state.
- [x] Close the shadcn must-have gaps M21 does not cover: `tooltip` (popover `hint` /
  `title` fallback), `alert`, `progress`/`meter`, `separator`, `textarea` field. Then stop:
  no JS widget shells (editors, grids, maps).
  Done: `tooltip.rs` (CSS only: shown on `:hover`/`:focus-within`, named by
  `aria-describedby`, off on touch screens; chosen over `popover="hint"`, which is
  Chromium-only and needs script to open on hover), `alert.rs` (neutral, danger with
  `role="alert"`, warn, ok; tone icons), `progress.rs` (styled `<progress>`, indeterminate
  when `max` is 0), `meter.rs` (`<meter>` whose low/high/optimum pick ok, warn or danger),
  `separator.rs` (`<hr>`, labelled, vertical). The textarea field already existed
  (`ui.input(..).textarea(rows)`, `Form::textarea`). Demo `/feedback`; SPECS and README matrix;
  the browser check focuses a tooltip's trigger and sees it shown. Stopped there.
- [x] Audience pages in docs: public-sector / GOV.UK-style services, strict-CSP environments,
  low bandwidth and old devices, Tor Browser "Safest", internal tools, each with the
  guarantee it relies on.
  Done: `docs/audiences.md`, one section each: the need, the guarantee it relies on, and the
  proof (which test, script or number), plus who it is not for. Linked from the README.
- [ ] Launch material: live demo host, a post "shadcn look, zero JavaScript, verified",
  crates.io keywords `no-js`, `progressive-enhancement`, `maud`, `ssr`, `components`.
  Posting to r/rust / This Week in Rust and hosting are outward actions: ask the owner first.
  Partly done: keywords set (`no-js`, `maud`, `ssr`, `components`, `axum`; the 23-character
  `progressive-enhancement` exceeds crates.io's 20-character limit, so it is in the
  description), and the post drafted in `docs/launch-post.md`.
  Hosting answered 2026-09-24: a static snapshot on GitHub Pages (no server). Posting stays
  with the owner (BLOCKED.md).
  - [x] Static snapshot: export every GET page in `PATHS` to HTML (both caps variants where
    they differ, the enhancement script off), rewrite links to relative `.html`, and add a
    banner on every page: forms, cookies and paging need the real server (`cargo run -p demo`).
    `<dialog>`, `popover`, `<details>` and tooltips keep working. A script (`scripts/snapshot.sh`)
    writes it to `target/site/`, and a test checks that every exported page has the banner and no `<script>`.
    Done: `demo/src/snapshot.rs` (`cargo run -p demo -- snapshot <dir>`, wrapped by
    `scripts/snapshot.sh`). Each path renders with every capability as `<name>.html` and with
    none as `<name>.baseline.html` where the two differ (15 of 33), linked from the banner; the
    capability beacons are stripped. Links and GET form actions to an exported path point at its
    file (the exact query if `PATHS` has it, else the route's first export); POST targets and
    `/table.csv` stay absolute and fail, as the banner says. `.nojekyll` is written too. The test
    also checks every `.html` link resolves.
  - [x] A Pages workflow (`.github/workflows/pages.yml`) that builds the snapshot and deploys it.
    Enabling Pages in the repository settings and pushing are the owner's actions.
    Done: on push to `main` (and by hand), `scripts/snapshot.sh` then
    `actions/upload-pages-artifact` and `actions/deploy-pages`. Settings → Pages → Source
    "GitHub Actions" and the push are the owner's (BLOCKED.md). `scripts/verify.sh` now also
    runs `cargo fmt --check`, as CI does.

## M27 · Loco fit (only if the owner picks Loco)
The owner thinks [Loco](https://loco.rs) (Rails-style, built on Axum) is the best home for
this library. Loco controllers are Axum handlers, so `Ui`, `Page`, `Redirect` and `Saved<T>`
should already work there; this milestone makes it a first-class fit instead of an accident.
Loco's default views are Tera templates and its scaffolds generate them, so the gap is
wiring, generators and docs, not components. Check every Loco API named below against the
loco-rs source (fetch it into `~/.cargo/registry` with a scratch crate) before relying on it.
- [x] Decision: commit to Loco as the primary target? Owner only; if no, skip this milestone.
  Answered 2026-09-24: yes, as a `loco` feature on `loco-ui` (not a separate crate), and
  the crate keeps its name (M26).
- [x] `loco` feature: an `Initializer` whose `after_routes` mounts
  `/lui/enhance.js` and the `/lui/caps` beacon route, so an app adds one line to
  `app.rs::initializers`.
  Done: `loco-ui/src/loco.rs`, feature `loco` (loco-rs 1.2, `default-features = false`,
  plus `async-trait`, which Loco's trait uses). `Box::new(loco_ui::loco::Initializer)`;
  `after_routes` merges `caps::router()` and `enhance::router()` and adds the `slim` layer
  (not `csp`: the app owns its policy). `loco::mount(router)` does the same by hand; a test
  checks both routes answer. `verify.sh` and CI run clippy and the tests with `--features loco`.
- [x] Handlers return Loco's `Result<Response>`: `Page`, `Redirect` and `Streamed` convert with
  `?`/`.into_response()`, no wrapper; a doctest shows a Loco controller using `ui: Ui`.
  Done: nothing to add, since Loco's `Error` implements `IntoResponse`: a handler returns
  `Result<Page>`/`Result<Redirect>` and uses `?`, or `Result<Response>` with `.into_response()`.
  The `loco` module doc has a controller (`Routes::new().prefix(..).add(..)`) as a doctest, and
  a test checks `Result<Page>` answers 200 with the page and 404 for `Error::NotFound`.
- [x] Validation errors: Loco models validate with the `validator` crate; a helper maps
  `ValidationErrors` into `Form::errors(..)`/`Input::error(..)` so server errors land on the
  right field.
  Done: `loco_ui::loco::FieldErrors`, `From` both `validator::ValidationErrors` and Loco's
  `ModelValidationErrors`, plus `from_error(&loco_rs::Error)`; `.pairs()` for `Form::errors`,
  `.get(field)` for `Input::error`. First message per field; a rule without `message` gets a
  sentence from its code. Doctest: a `create` controller re-rendering the form. Gotchas noted
  there: Loco's prelude makes `.validate()` ambiguous (call `Validate::validate`), and the
  pairs borrow, so build the form inside `html!`. Before this, the `loco` doctests were not run
  (`cargo test <filter>` skipped them); `verify.sh` and CI now run `--doc` explicitly.
- [x] Data: SeaORM's paginator feeds `paged_table`/`pager` (`?page=` and page size) without
  loading every row; an example query in the docs.
  Done: no new API; the table already exposes `page()`, `per_page()`, `sort()` and `filter()`.
  The `loco` module doc has `notes_table(ui, db)`: filter, sort, `paginate(db, per_page)`,
  `num_items()` and `fetch_page(page - 1)`, then `.paged(total)`. It runs against SeaORM's
  `MockDatabase` (dev-dependency `sea-orm` 2.0, Loco 1.2's version) and asserts the range
  (`11–20 of 42`) and that the SQL carries `LIMIT`/`OFFSET`. The "Load more" pager's query
  (`limit(pager.shown())`) is stated beside it.
- [x] Flash and PRG: `Redirect` + `ui.flash()` work with Loco's cookie setup (the private
  cookie key from `config/*.yaml` if we use signed cookies); no conflict with Loco's
  session or auth middleware.
  Done: our cookies are unsigned (`lui-*`), so no key is needed; Loco 1.2 core has no session
  middleware, and its JWT cookie is app-named. Test `flash_survives_locos_default_middleware`
  builds the router as Loco's boot does (routes, `default_middleware_stack`, `with_state`, our
  `after_routes`) with `tests_cfg::app::get_app_context` (dev-dependency `loco-rs` with
  `testing`), then POST → 303 + flash cookie → GET shows the flash and clears it; the script is
  served too. Documented: `secure_headers` `github` blocks the script on plain http; `owasp`'s
  `Clear-Site-Data: "cookies"` wipes every cookie per response.
- [x] Views: document Maud views beside Loco's Tera default (a `views/` module of functions
  returning `Markup`), and decide whether a Tera function bridge (`{{ lui_button(..) }}`) is
  worth it; default answer: no, Maud only, stated in the docs.
  Done: `docs/loco.md` (started here; the last box finishes it) has "Views: Maud, not Tera":
  a `src/views/notes.rs` of `fn(&Ui, data) -> Markup`, the controller calling it, Tera and
  Maud side by side per controller. Decision: no Tera bridge (a Tera function gets JSON, not
  `ui`'s caps and state; typed builder chains would become unchecked keyword arguments; output
  would need `| safe`). The `loco` module doc has the same views module as a doctest.
- [x] Generator: a scaffold override (`cargo loco generate override` templates, or our own
  template set) that emits Maud views built from `ui.*` for list/show/new/edit, PRG included.
  Done: `loco-ui/loco-templates/scaffold/api/{controller,dto}.t`, copied into an app's
  `.loco-templates/` (Loco reads overrides there by the built-in file names). `controller.t`
  writes an HTML controller (list with `.paged`, show, new, create, edit, update, delete; PRG
  and flash; the form re-rendered with values and `FieldErrors` on bad input); `dto.t` writes
  `src/views/<plural>.rs` instead of a DTO. Posts are parsed field by field with
  `loco::Submitted`. Proven by generating `examples/loco-app`'s notes with the real
  `cargo loco generate scaffold`, which found four template bugs (FINDINGS, M27).
- [x] `examples/loco-app`: a minimal Loco app (one model, CRUD, sign-in) with script off;
  Blitz renders its routes and the only-one-script test covers them.
  Done: trimmed from `loco new` (sqlite, no assets, blocking workers): users + sign up/in/out
  as forms, the JWT in an `HttpOnly` `auth` cookie (`auth.jwt.location`), the loco-ui
  initializer line, and `notes` from `cargo loco generate scaffold note title:string!
  body:text done:bool! due:date`. A workspace member, so `cargo test` and verify.sh run it.
  `tests/pages.rs` boots Loco's router: signed out → 401; sign-up/sign-in errors on the form;
  create with a missing title re-renders with values; then each GET page has exactly one
  script, the enhancement one, and renders in Blitz to `tests/shots/loco-*.png`; update and
  delete redirect. Blitz leaves the textarea and date value blank (FINDINGS; the HTML is
  asserted).
- [x] `docs/loco.md` and a README section: install, the initializer line, a controller, a
  form with validation, the generator.
  Done: `docs/loco.md` now covers install (git dependency plus `maud`), the initializer line,
  a controller (`Result<Page>`/`Result<Redirect>`, PRG, flash), a form with validation
  (`FieldErrors` and `Submitted`), sign-in without script (JWT from a cookie), the generator
  (what it writes and needs, field kinds) and the Loco settings that affect pages
  (`secure_headers` presets, `csp`). README has a "Use with Loco" section linking both the
  doc and `examples/loco-app`.

## M28 · Props written like attributes, and props you can list
The owner read maud-ui's getting-started page (2026-09-24) and liked two things: the props
(named values at the call site) and how fast its swaps feel. They want a component call to
read like the Maud element around it, `name=value` the way `a href="/tabs?tab.demo=2"` does,
instead of `.name(value)`, keeping the dot form where it reads better (a route building a
component in a loop, a value from a condition). And they want the props introspectable.
M26 kept builders over `Props { .., ..Default::default() }` for good reasons (components read
`ui`, list adders with last-item modifiers, short calls stay short); nothing here undoes that:
the attribute form must compile down to the same builder, so both forms stay one code path.
- [x] Decision (owner): which attribute form. Options shown with the `/dialog` call and a
  tabs strip built from data: A, a `lui!` macro (Maud plus components); B, public fields plus
  struct update (`Tabs { vertical: true, ..ui.tabs("demo") }`); C, builders only.
  Answered 2026-09-24: A. B was dropped because it reads longer than the dot form, freezes
  every internal field as public API (`#[non_exhaustive]` forbids struct update outside the
  crate) and brings back nested item structs. CLAUDE.md's "no macros beyond `html!`" becomes
  "no macros beyond `html!` and `lui!`".
- [x] One source of truth per component: a `PROPS: &[Prop]` const on each builder
  (`Prop { name, kind: Text | Switch | Condition | Number | Item | Modifier, default, attr,
  doc }`), where `attr` is the HTML attribute or element it maps to. The existing
  "**Setters.**" paragraph is generated from it (or checked against it by
  `every_setter_is_listed_on_its_builder`), so docs, macro and introspection cannot drift.
  Done: `props.rs` (`Prop`, `PropKind`: value, number, switch, condition, item, modifier)
  and a `PROPS` const on all 43 builders that have a **Setters.** paragraph (263 setters),
  generated once from the source and then kept by hand. `args` is the Rust argument list;
  `attr` is filled where the setter writes that attribute; `default` is `off` for switches
  and conditions and the constructor's literal where there is one. The paragraph is not
  generated (rustdoc cannot read a const); it is checked: `every_setter_is_listed_on_its_builder`
  (paragraph ↔ source) and `every_setter_is_in_props` (PROPS ↔ source: names, arguments,
  and a switch has none, a condition one `bool`). Both share one source reader. Bulk adders
  (`.options(iter)`, `.rows(iter)`) are values; items add exactly one thing.
- [x] `loco-ui-macros` (proc macro, re-exported as `loco_ui::lui` and in the prelude)
  with `lui!`, a superset of `html!` that expands to the builder chain, so the dot form and
  the attribute form are one code path. Target shape:
  ```rust
  lui! {
      Dialog("Delete account") id="confirm" title="Delete account?" small danger
          confirm=("Delete account", "/dialog/delete") cancel="Keep it" {
          p { "This cannot be undone." }
          Input("reason", "Tell us why (optional)") placeholder="Moving on";
      }
      Tabs("projects") vertical[narrow] {
          @for p in &projects {
              tab (p.name) badge=(p.open_issues) { p { (p.summary) } }
          }
          lazy "Archive" { (archive(&ui)) }
      }
  }
  ```
  Rules, each with a test:
  - A capitalized name is a component: `Tabs(..)` is `ui.tabs(..)` (snake case of the name),
    `(..)` holds the required arguments, text first as today. A user's own component (M24)
    works the same once it has an `impl Ui` method (an extension trait outside the crate).
  - `x="v"` or `x=(expr)` is `.x(v)`; `x=(a, b)` is `.x(a, b)`; a bare `x` is `.x()`;
    `x[cond]` calls `.x()` only when `cond` holds and `x=[option]` calls `.x(v)` only for
    `Some(v)` (Maud's toggle and optional syntax, checked in maud_macros 0.27).
  - Lowercase names inside a component's block are its item adders (`tab`, `item`, `link`,
    `column`, `text`..): `tab "Use" badge=3 { .. }` is `.tab("Use", html!{..}).badge(3)`, so an
    item's attributes are the last-item modifiers. An adder that takes a closure (`lazy`) gets
    `|| html!{..}` when the caller writes `lazy "Why" || { .. }`. A proc macro cannot read
    `PROPS` (a const in another crate), so the closure is marked in the markup, not looked up.
  - `@for`, `@if`, `@match` and `@let` among items expand to a fold over the builder, so items
    built from data stay inline. Plain Maud elsewhere passes through untouched, so `lui!` can
    replace `html!` in any route; a component's block that is not items becomes `.body(..)`.
  - `ui` is taken from scope by that name (documented); `lui!(ctx => ..)` names another.
  - A misspelled prop is rustc's own method-not-found error ("did you mean `vertical`?"), so
    every expanded call must keep the span of the attribute it came from; a `trybuild` test
    pins the error text for a typo, a missing required argument and a wrong value type.
  - Record in FINDINGS whatever rust-analyzer does and does not offer inside `lui!`.
  Done: `loco-ui-macros` (proc-macro2 + quote, no syn), `pub use` as `loco_ui::lui` and in
  the prelude; rules and syntax in its crate doc (with a doctest). Two rules were settled while
  building it: an item is a lowercase name followed by an argument (a literal or `(..)`; an
  item with none is `name()`), since in Maud an element name is never followed by one, which
  keeps `select`, `link`, `option`, `summary`, `time`, `header` usable both as items and as
  elements; and a component with no required arguments leaves out the parentheses
  (`Card title="Plan" { .. }`). `loco-ui/tests/lui.rs` has one test per rule, each
  comparing against the dot form: component and `;`, body block, every attribute form,
  items (arguments, modifiers, `||` closures, `()`, nested items continuing the chain in a
  kanban), `@for`/`@if`/`@else if`/`@else`/`@match`/`@let` among items, plain Maud passing
  through (a markup `@match` on `Some(..)`, brace attribute values), and `ctx =>`. `trybuild`
  pins four errors: typo, missing argument, wrong type, markup mixed into items (our own
  message). rust-analyzer: FINDINGS, M28 (hover, go to definition and setter completion work).
- [x] Both forms tested: a test renders each component once in the dot form and once in
  `lui!` and asserts identical HTML; doctests show both in every component header
  (common call first, per convention 5).
  Done: all 41 component headers (every spec module with a `ui.<name>(..)`; `enhance`,
  `layout`, `caps`, `state` and `paged_table` have none) end their main doctest with a
  `// The same in \`lui!\`:` twin and `assert_eq!` on the HTML, so the doctests are the
  per-component test; `every_component_header_shows_the_lui_form` fails when one is
  missing. Every component could be written in `lui!` (the tooltip's trigger is a nested
  `lui!`, the stream twin is `Slot(..)`). Switches sit on the component as attributes; any
  setter may also stand in an items block (`search "/shop";`) when a chain's order matters,
  now stated in the macro doc.
- [x] Introspection: `loco_ui::props()` lists every component with its `PROPS`; the M5 spec
  JSON (`spec/components.json`, `cargo run -p demo -- spec`) gains a `props` array per
  component; each demo component page shows a props table (name, kind, default, HTML
  attribute, doc) under its code snippet, generated from the same list; `Debug` on a builder
  prints only the props set away from their default.
  Done: `loco_ui::props()` returns every builder as a `props::Component` (module, builder,
  constructors as written, `PROPS`), with `.lui()` for its `lui!` name; 44 builders, a
  test (`props_lists_every_builder_and_constructor`) fails on a builder or `ui.<name>(..)`
  missing from it. `spec/components.json` gains `builders` per component (builder, lui name,
  calls, and `props` with name, kind, args, default, attr, doc). Each demo page ends with a
  "Props" section: one `<details>` per builder its snippet calls (found from `ui.<name>(`,
  `Type::new(` or the `lui!` name), the first open, a table with the doc's backticks as
  `<code>`; test `component_pages_show_their_props`. Widening the setter scan to
  `pub const fn` found two setters no list had (`Row::key`, `SelectOption::icon`).
  Not done, by choice: a `Debug` that prints only changed props. The derived `Debug` prints
  every field; a filtered one needs a hand-written impl per builder (44) that would drift
  from `PROPS`, the opposite of this milestone's one source of truth.
- [x] Swap speed: measure the enhancement script's click-to-paint on a table sort, a tab and
  a pager (Firefox via `scripts/browser-check.mjs` timings) beside an htmx swap of the same
  fragment; if ours is slower, close the gap in `enhance.rs` (answer with only the swap
  root's fragment when asked, prefetch on `pointerdown`, skip the view transition on fast
  answers). Numbers go in README "What a page weighs"; the no-script path stays as it is.
  Done: `scripts/bench-swap.mjs` (geckodriver, the release demo, a proxy serving the same
  pages with htmx 2.0.11 in place of the script and the same answers). The script was behind
  on table sort (51 vs 41 ms p50) and pager (47 vs 22); the view transition around every swap
  cost about a frame. Now an answer within 150 ms swaps directly, slower ones morph, and a
  root with `data-lui-morph` (the kanban) always morphs: table 35 vs 41, tab 13 vs 14, pager
  32 vs 22 (p90 35 vs 35; traced to frame alignment, not script work, FINDINGS M28). Fragment
  answers (`slim`) and prefetch already existed; nothing to add there. Numbers in README
  "How fast an update lands".
- [x] Demo: routes move to `lui!` where it reads better (every snippet between the `// code:`
  markers, so each component page teaches the attribute form); the dot form stays where a route
  keeps a builder in a variable. Count route lines before and after.
  Done: 41 `lui!` blocks across the route files; every component page whose snippet can be
  written that way now teaches it, including the kanban and upload (items from data through
  `@for`, `@if let` and `x=[option]` instead of a mutable builder in a loop) and the
  "write your own" page (`PricingCard(..)` from its own `impl Ui` method). Kept in the dot
  form, where a route keeps or reads a builder: `/wizard`, `/table`, the notes table,
  `/counter`, `/palette` (`.exact()`), `/stream`, the toast and settings redirects. Every
  page's HTML is byte-identical outside the snippet box (48 exported pages diffed) except
  `/settings`, which gains a Form props table now that `Form(..)` is inside its snippet.
  Route lines 1791 → 1798: nested blocks take a line more, loops a few less.
- [x] Docs: CLAUDE.md convention 5 and the macro rule (`lui!`, `PROPS`), README first example,
  `docs/ergonomics.md` before/after, `docs/comparison.md` (maud-ui's `Props` vs ours, now
  with names at the call site and a listable prop table, which maud-ui's docs say it lacks).
  Done: CLAUDE.md convention 5 (the macro rule is now `html!` and `lui!`; `PROPS`,
  `props::COMPONENTS`, the header's `lui!` twin and the tests that enforce them; demo
  snippets in `lui!` unless a builder is kept), the workspace layout lists
  `loco-ui-macros`; README's first example in `lui!` (tested as `the_readme_example`) with
  a paragraph on the attribute rules and `props()`; `docs/ergonomics.md` "M28" with the
  kanban and dialog before/after and the counts; `docs/comparison.md` gains the `lui!`
  button, names at the call site, and the listable props.


## M29 · Beat maud-ui on Loco
Evaluation of 2026-09-25 against maud-ui 0.20.3 (84 components, 31 blocks, a `/theme`
customiser; htmx plus an 89 KB script; its own README lists 21 components that need JS, among
them Dialog, Popover, Menu, Select, Sheet and Data Table; no Loco integration, no CLI; 6
stars) and the kits worth copying: shadcn/ui and templUI (a CLI and registry), Phoenix 1.8
(`phx.gen.auth`, form-bound `<.input>`), Rails ViewComponent + Lookbook + Primer (previews,
component status, accessibility linting), GOV.UK Frontend (error summary, translatable
strings), Basecoat and Oat (CSS-first, a list of what needs JS). The opening: according to
Loco's generators reference, Loco 1.0 removed the `--html`/`--htmx` scaffolds in favour of a
JSON API plus a React SPA, so server-rendered CRUD on Loco has no first-party answer. loco-ui
already beats maud-ui on the guarantee (0 KB required, proven by Blitz, strict CSP) and on Loco
wiring; it falls behind on install, ready-made pages, i18n and checked accessibility. Check
every Loco API named below against loco-rs 1.2 before relying on it, as M27 did.

### Loco adoption
- [ ] Publish: the M13 box. Everything below matters less while install is a git dependency.
  Owner only.
- [x] One-command install: a subcommand (`cargo run -p loco-ui --features loco -- install`,
  or a small `cargo-lui` binary) that writes `.loco-templates/`, adds the initializer line
  to `app.rs`, a `views/layout.rs` and the `views/mod.rs` entries; idempotent, and a test
  runs it on a fresh `loco new` copy and then `cargo check`s the result.
  Done: `cargo-lui`, a standard-library-only binary in `loco-ui` (`src/bin/cargo-lui.rs`;
  `cargo install --git .. loco-ui --bin cargo-lui`, then `cargo lui install [APP_DIR]`, or
  `cargo run -p loco-ui -- install APP_DIR` from a checkout). It writes the two scaffold
  templates (embedded with `include_str!`), `src/views/layout.rs` (`page(ui, title, body)`,
  a header then the view) plus `pub mod layout;`, puts the initializer first in
  `fn initializers`' `vec![..]`, and adds `loco-ui` (git, or `--dep-path`) and `maud` under
  `[dependencies]`. A second run prints `unchanged` for all six; an edited file is `kept`
  unless `--force`. `tests/install.rs` runs it on `tests/fresh-loco-app` (`loco new` 1.2.0,
  sqlite, blocking, no assets; trimmed to `Cargo.toml`, `Cargo.lock`, `src/`, `migration/`,
  excluded from the package), and an `--ignored` test `cargo check`s the result (about a
  minute cold), run by verify.sh and CI.
- [x] Auth generator (Phoenix's `phx.gen.auth` as the model): templates for sign-in, sign-up,
  forgot and reset password, email verification and magic link, as no-script forms with
  the JWT in an `HttpOnly` cookie (the `examples/loco-app` pattern); `examples/loco-app` is
  regenerated from them and its Blitz tests cover every page.
  Done: `cargo lui auth` (after `install`) writes `loco-templates/auth/{controller,views}.rs`
  as `src/controllers/account.rs` and `src/views/account.rs` on the starter's `users` model
  and `AuthMailer`, registers them, rewrites the starter's six mail links (JSON API and SPA
  paths) to `/verify/<token>`, `/reset/<token>`, `/magic-link/<token>`, and adds the cookie
  `location` under `auth.jwt` in each `config/*.yaml`; idempotent. Plain Rust files, not
  Tera: nothing in them varies per app. `examples/loco-app` now has the starter's full users
  model and mailers and runs these files byte for byte (a test fails on drift); its
  `tests/pages.rs` walks sign-up, verify, sign-in, forgot/reset (old password refused after),
  magic link (spent after one use), and renders sign-in, sign-up, forgot, reset, magic link
  and the expired-link page in Blitz. The fresh-app test runs `auth` too and `cargo check`s
  it. FINDINGS M29: the mail links, and `include_dir!` paths inside a workspace.
- [x] Validation that re-renders: an extractor (`loco::Valid<T>`) that gives the handler
  `Ok(T)` or `Err((FieldErrors, values))` instead of Loco's `FormValidate` error response,
  so a create/update handler is one `match`: render the form again or redirect. The scaffold
  uses it.
  Done: `loco::Valid<T>(pub Result<T, Invalid>)`, `Invalid { errors: FieldErrors, values }`
  (a named struct rather than a tuple, so the handler reads `bad.values`/`bad.errors`), for
  any `T: Deserialize + Validate`. Values are trimmed and empty ones dropped (`None` for an
  `Option`, "This field is required." otherwise); `serde_path_to_error` (new optional dep of
  `loco`) names the field a parse error is about ("Check this field."); a bad field is stood
  in for so every field is reported at once, then the `#[validate]` rules run.
  `loco::checkbox` reads `on`/`true` for `#[serde(deserialize_with)]`. `Valid::check(pairs)`
  is the same without a request. The scaffold's `Params` derives `Deserialize, Validate` and
  create/update match on `Valid<Params>`; `examples/loco-app`'s notes were regenerated with
  the real `cargo loco generate scaffold` (views unchanged). Loco-only, so no demo route.
- [x] Error summary (GOV.UK): `ui.error_summary(&errors)`, a `role="alert"` list at the top
  of the form linking to each field in error by id, focused on load via `autofocus` on its
  heading link; `Form` shows it when it has errors. Demo on `/app/signin` and `/form`.
  Done: `error_summary.rs` (`ErrorSummary`, setter `.title(..)`, default "There is a
  problem"; PROPS, spec, props entry). Links go to `#f-<name>`; inside a `Form` they use the
  field's own id and read "Label: message", and messages naming no field are listed unlinked
  (the heading then takes `tabindex="-1" autofocus` itself). `Form` renders it first when any
  message is set. The enhancement script now focuses the `autofocus` element of swapped-in
  markup (else the old focus, as before), so the enhanced submit behaves like the load.
  Demo: `/form?errors=1` (new PATHS entry, Blitz shot) shows the server's answer on GET and
  replaces the ad-hoc error line; `/app/signin` shows it on a refused post (demo test). The
  browser check asserts the focus both after an in-place swap and on a full load.
- [x] A pager fed straight from Loco: `.paged_from(&PagerMeta)` (or `From<&PageResponse<T>>`)
  instead of the hand-written `num_items` + `fetch_page`; a doctest against `MockDatabase`.
  Done: `Table::paged_from(&PagerMeta)` (feature `loco`; in PROPS), which is
  `.paged(meta.total_items)`. The handler asks Loco for the table's page with
  `query::fetch_page(db, select, &PaginationQuery { page: table.page(), page_size:
  table.per_page() })`; the `loco` module doctest does that with a sort and a filter against
  `MockDatabase` (count, then `LIMIT`/`OFFSET`). `PagerMeta` lives behind Loco's `with-db`, so
  the `loco` feature now turns `with-db` on (any app with a database has it). The scaffold's
  list uses `fetch_page` and `views::<plural>::list(ui, rows, &PagerMeta)`; the example's
  notes were regenerated with the real generator. Loco-only, so no demo route.
- [x] Scaffold field kinds: `references` fields become a select (or combobox past N rows) of
  the parent model, `bool`, `date`, `datetime`, `decimal` and enum columns get their own
  controls; check the templates against Loco 1.x's adaptive scaffold (`--no-auth`, the
  `frontend/` detection) and note the result in FINDINGS.
  Done: a reference (`<x>_id: i64`; Loco's context does not mark references, FINDINGS) is a
  select of `<x>`'s plural table, rows labelled by the new `loco::label` (name, title, label
  or email via `Serialize`), loaded by a generated `refs()` into `views::<plural>::Refs`;
  `date_time`/`tstz` are `datetime-local` and `time` is `type=time`, read by the new
  `loco::local` (browsers post no seconds; a `tstz` without offset is UTC); decimals and floats
  a number `pattern`; ints `type=number`; `bool`, `date` and enums as before. Library:
  `Form::datetime`/`Input::datetime` and `Form::select` taking `&str` or `(value, label)`
  (`input::Choice`), both in the `/form` demo. Default: a select, not a combobox past N rows
  (a combobox needs a search route per parent; the generated comment says when to swap).
  `examples/loco-app` scaffolds `task` with one field of each kind; its test posts bad and good
  values and checks the edit form round-trips them. `--no-auth` and the `frontend/` detection
  (React pages still emitted beside ours) are in FINDINGS.

### Library quality
- [x] i18n: `lang="en"` is hard-coded in `layout.rs` and built-in strings ("Next", "Close",
  "Load more", "Search", "Loading", "Page", "Cancel") are literals across components. Add
  `ui.lang()` (from `Accept-Language` or a cookie, set on `<html lang>`) and one string table
  (`Strings`, English default, overridable per app); a test fails on an English literal a
  component renders outside the table. Bridge to Loco's `fluent-templates` under `loco`.
  Done: `i18n.rs`: `Text` (113 keys, `Text::key()` = `lui-<kebab>`), `Strings` (English
  `const`, `Strings::new("es").with(Text::Next, "Siguiente")` in a `static`, `fill` with `{}`
  and `{0}` placeholders so a language can reorder), `i18n::languages(&[..])` to register,
  `Redirect::lang(tag)` for the `lui-lang` cookie. `Ui` carries `strings`; the cookie wins,
  then `Accept-Language` by `q` and primary subtag (the Axum extractor reads the header;
  `Ui::accept_language` for other servers); `ui.lang()`, `ui.text(..)`, `ui.fill(..)`;
  `<html lang>` in pages and streamed pages. 25 components moved every word they write to
  the table (month and weekday names and date order included). Test
  `components_write_no_english_outside_the_string_table` reads component code for text-like
  literals. Fluent: `Strings::from_lookup(lang, |key| LOCALES.try_lookup(..))`, no new
  dependency; documented in the `loco` module (doctest) and `docs/loco.md`. Demo: a full
  Spanish table (`demo/src/spanish.rs`, a test that nothing is left in English) and an
  English/Español switch beside the theme toggle; demo test for cookie, header and switch.
  Not covered: the form messages of `Valid`/`Submitted` (English, set your own in
  `#[validate(message)]`) and the site header line in `layout::header`.
- [x] Automated accessibility: run axe-core inside `scripts/browser-check.mjs` over every
  `PATHS` route, both caps variants, light and dark (axe is injected by the test driver only,
  never served, so the one-script rule holds); CI fails on any violation of serious or
  critical impact. Each component header gains an **Accessibility** line (roles, keyboard,
  what was checked), and README's badge line adds "axe-clean".
  Done: axe-core 4.12.1 as a test-only npm package (`scripts/package.json`, lock committed,
  `node_modules` ignored), injected by the driver into 34 routes × modern/old caps ×
  light/dark = 136 page views; serious or critical fails. CI gains a "Browser check and
  accessibility" step (the runner image has Firefox and geckodriver); verify.sh installs axe
  when missing. Fixed: keyboard access to scrollable code and props tables (demo), contrast
  of ok/warn badges, highlighter colours, palette `kbd` and unselected tabs (tones mixed with
  `--lui-fg`), `aria-pressed` on a calendar link (now hidden text), the combobox's
  listbox-of-links (now a plain list). Two patterns let through with reasons in FINDINGS:
  links filling a `<summary>` (the no-script tabs/accordion design) and the customisable
  select's button that only a forced cookie shows Firefox. 44 component headers have an
  **Accessibility** line (test `every_component_header_has_an_accessibility_line`); README
  says axe-clean.
- [x] Blocks, no script: app shell with sidebar, auth pages, settings page, record show/edit
  page, dashboard of stats, and error pages (404, 500) in Maud usable as Loco's fallback. One
  file each under `loco-ui/src/blocks/`, one demo route each, one Blitz test each.
  Done: `loco-ui/src/blocks/{app_shell,auth_page,settings_page,record_page,dashboard_page,
  error_page}.rs`, each a builder from `ui` (`ui.app_shell(name)`, `ui.error_page(status)`, …)
  with PROPS, a `props::COMPONENTS` entry, an Accessibility line and a doctest ending in its
  `lui!` twin (the source-reading tests now include `src/blocks/`); their words are in the
  i18n table (Delete, Sign out, the 404/500 texts; Spanish too). Composed from the drawer,
  avatar, button, form, stat and badge; 3.8 KB of CSS. `blocks::not_found` is a
  `Router::fallback` handler (and `ErrorPage` is `IntoResponse` with its status): the demo
  router and `examples/loco-app` (`App::before_routes`, Loco's dev fallback switched off; test)
  use it. Demo: a "Blocks" layer with `/blocks/{shell,auth,settings,record,dashboard,error}`
  (PATHS, SOURCES, props tables); Blitz test `blocks_lay_out` checks each block's parts and
  the 404 page (`Page::render_expecting` for non-200); axe covers the new routes. The DSD
  stream page budget went from 128 to 136 KB (FINDINGS).
- [x] Server-rendered SVG charts (bar, line, sparkline): `ui.chart(..)` writes `<svg>` with
  `<title>`/`<desc>` and a visually hidden data table as the accessible fallback; theme
  colours from `--lui-*` tokens. No JS, which maud-ui and most kits need here.
  Done: `chart.rs`: `ui.chart(title)` with `.point(label, value)` items, `.bar()` (default),
  `.line()`, `.sparkline()`, `.description(..)` (`<desc>`), `.unit(..)`, `.id(..)`; PROPS,
  spec, `lui!` twin. A `<figure>` with `role="img"` SVG named by `<title>`/`<desc>`, a `<title>`
  per bar and point (native tooltip), a y axis in 1/2/5 steps (negative values hang below
  zero), and the data in a visually hidden table (a sparkline, being phrasing content, is a
  `<span>` with the values as hidden text). Fills and strokes are `--lui-*` tokens in CSS,
  with presentation attributes for renderers without the page's CSS (Blitz draws inline SVG
  through usvg: FINDINGS). Demo `/chart` (bars, a line, a sparkline in a sentence), checked
  in Firefox light and dark (`look.sh` now shoots it and the blocks) and by axe. The
  stylesheet budget went from 64 to 68 KB (blocks and chart).
- [x] Missing shadcn components: sidebar, navigation menu, description list, toggle group,
  context menu (a popover on a secondary button), input OTP (one field with
  `autocomplete="one-time-code"` and `inputmode="numeric"`). Each by the component
  conventions, with PROPS, a `lui!` twin and a demo route.
  Done: `sidebar.rs` (groups, icon and badge modifiers, current path marked), `nav_menu.rs`
  (links and `.panel(..)`s reusing the popover menu), `description_list.rs` (`.stacked()`),
  `toggle_group.rs` (radios or `.multi()` checkboxes drawn as segments, pressed from the
  query), `context_menu.rs` (a thing plus the popover menu on a "More actions" button),
  `input_otp.rs` (one labelled field, `autocomplete="one-time-code"`, `inputmode="numeric"`,
  `pattern`, cells drawn by the background). Each has PROPS, a `props::COMPONENTS` entry, a
  spec entry, an Accessibility line and a doctest ending in its `lui!` twin; two new icons
  (Bold, Italic); two new texts (More actions, "{} digits", Spanish too). Demo routes
  `/sidebar`, `/nav-menu`, `/description-list`, `/toggle-group`, `/otp`, `/context-menu`
  (PATHS, index, `look.sh`); axe clean on all 47 routes. Budgets raised with the stylesheet
  (69.6 KB now): 72 KB stylesheet, 104 KB page, 152 KB shadow-DOM stream; README "What a page
  weighs" re-measured.

### Developer experience
- [x] Playground per component (Lookbook, phoenix_storybook): each demo page's props table
  becomes a GET form, generated from `PROPS`, that re-renders the component with the chosen
  props and shows the matching `lui!` snippet. Works with script off; the enhancement script
  swaps it in place.
  Done: `demo/src/playground.rs`. Rust cannot call a setter by name, so each playable builder
  has an entry: its `lui!` call, the props it offers (switch, condition, text, number) and a
  function mapping them to setters; 17 builders (Button, Badge, Alert, Card, Avatar, Progress,
  Meter, Separator, Skeleton, EmptyState, Stat, Chart, DescriptionList, InputOtp, Input,
  Range, ErrorPage). Their props table gains a "Try" column (checkboxes and text boxes built
  from the primitives) inside a GET form (`pg.<Builder>.<prop>`), then the component as chosen
  and its `lui!` line, all in one swap root; the tried builder's `<details>` opens. Builders
  fed lists, rows or markup (tabs, table, kanban, …) keep the read-only table: the default,
  since a form cannot build their data. Tests: every entry's props exist in its `PROPS`, a
  tried page renders the choice and its line; the browser check ticks a prop and sees the
  swap in place; axe clean. Blitz counts scoped to the demo stage now that previews repeat
  components.
- [x] Theme builder without script: `/theme` with colour inputs and a radius, posted to the
  server, a live preview of a few components, and a `theme.css` download of the `--lui-*`
  overrides (maud-ui's `/theme`, without its script). `docs/theming.md` links it.
  Done: `demo/src/routes/theme.rs`: `GET /theme` (the theme toggle keeps `POST /theme`), a
  form of colour inputs (`ui.color`) for nine roles (bg, fg, muted, line, primary,
  on-primary, accent, on-accent, danger) in light and dark plus a radius (`ui.range`); the
  roles it does not edit are derived (card and popover from bg, input from line, ring from
  muted, secondary from accent). Only `#rrggbb` values are accepted (a test). The preview is a
  card with an input, buttons, a badge and an alert under each scheme's values as inline
  custom properties; `/theme.css` downloads the overrides in `Tokens::css`'s cascade order
  (test). Default: a GET form rather than a post, so a theme is a shareable link and no state
  is kept. Index entry, PATHS, `docs/theming.md` links it; axe clean.
- [x] Component status (Primer): `stable | beta` in `props::COMPONENTS`, shown on the demo
  page, the index and the spec JSON; README says what each status promises.
  Done: `props::Status { Stable, Beta }` and a `status` on every `props::Component`; beta are
  the 14 builders new in M29 (the six blocks, Chart, ErrorSummary, Sidebar, NavMenu,
  DescriptionList, ToggleGroup, ContextMenu, InputOtp), the rest stable. The spec JSON's
  builders carry `"status"`; each builder's props summary shows its status, a page with a
  beta builder has a "beta" badge by its title and in the index (demo test). README
  "Component status" says what each promises (stable: breaking changes only in a breaking
  release with a note; beta: may change in any release until one release passes unchanged).
- [x] Copy-paste mode (shadcn, templUI), last: `cargo lui add <component>` vendors a
  component's file into the app, from the spec JSON as the registry. Components read `ui`, so
  first decide whether a vendored file keeps `use loco_ui::…` for `Ui` or copies it; ask
  the owner before starting.
  Done: answered by the owner on 2026-10-14 and built in M43 (`cargo lui add`, `list`,
  `info`, `eject`); a vendored file keeps `use loco_ui::…`. See BLOCKED.md "Copy-paste mode".

### Positioning
- [x] README and `docs/loco.md` lead with "server-rendered scaffolds for Loco 1.x, zero
  JavaScript"; `docs/comparison.md` gains the maud-ui numbers above and a Loco column.
  Done: README and `docs/loco.md` open with "Server-rendered scaffolds for Loco 1.x, zero
  JavaScript required" and the three commands (`cargo lui install`, `cargo loco generate
  scaffold`, `cargo lui auth`). "Required" keeps the owner's "HTML first, script optional"
  (the optional script is still there). `docs/comparison.md`'s table gains a "Loco 1.x on its
  own" column (React SPA scaffolds, no HTML ones since 1.0), rows "On Loco" and "Languages",
  maud-ui's 21 components that need JS and "no integration", and current numbers (69.6 KB CSS,
  58 builders, axe-clean); "When to pick which" gains loco-ui on Loco.
- [ ] Ask to be linked from Loco's docs or discussions once the crate is published. Outward
  action: owner only (BLOCKED.md).
  Blocked on the owner: in BLOCKED.md with a suggested message; waits for the publish.

## M30 · The Linear / Magic UI look
The owner found the shadcn look (M20) simple and useful, but wanted something more modern and
attractive. The direction was picked through questions on 2026-09-25:
- Linear / Magic UI as the reference.
- Layered shadows rather than hairlines.
- Radix-style 12-step colour scales with gradient accents.
- System fonts kept (no web font).
- Showpiece motion, CSS only.
- Every showpiece effect is an opt-in setter, so the defaults stay restrained.

Geist (flat hairlines, calm motion) was considered and dropped because it clashes with the
shadows and motion chosen. The no-script rules are unchanged:
- Every effect is CSS.
- Every effect honours `prefers-reduced-motion`.
- Every page still works in Blitz and old Chrome 109.
- Paid kits are still not copied. Magic UI (MIT) and Radix Colors (MIT) may be read for
  technique.

- [x] Tokens: replace the shadcn zinc palette with 12-step gray and accent scales in
  `layout.rs`, one set for light and one for dark. Each step has one job:
  - 1–2 backgrounds
  - 3–5 component surfaces (normal, hover, pressed)
  - 6–8 borders and the focus ring
  - 9–10 solid fills
  - 11–12 text

  The existing `Palette` roles (`card`, `popover`, `accent`, `primary`, `input`, `ring`, …)
  become aliases onto the steps, so components and `--lui-*` names do not change. Colours are
  written in oklch, and every text/background pair must still clear 4.5:1 (the existing
  contrast test).
- [x] Depth and gradient tokens:
  - `--lui-shadow-{xs,sm,md,lg}` become stacked shadows (a tight contact shadow plus a soft
    ambient one).
  - New `--lui-highlight` is an inset top highlight for raised surfaces.
  - New `--lui-gradient-primary` and `--lui-gradient-ring` are oklch gradients built from the
    accent scale.
  - Dark mode gets its own shadows and highlight (lighter edge, deeper ambient), not the light
    values reused.
- [x] Theme builder (`/theme`) and `docs/theming.md`: pick one accent and one gray, and derive
  all 12 steps from them, rather than editing nine separate colours. The preview shows the
  shadows and the gradient in both schemes, and `theme.css` still downloads as a link.
- [x] Surfaces:
  - Buttons, inputs, cards, stat tiles, dialogs, popovers, menus, sheets and toasts use the
    new shadows and highlight.
  - Primary buttons and the focus ring use the gradient.
  - Ghost and secondary buttons stay flat.
  - `scripts/look.sh` shots are compared against linear.app and magicui.design, not the
    shadcn docs.
- [x] Motion, on by default but restrained:
  - Dialog, popover, sheet, drawer, menu and toast animate in and out with `@starting-style`
    and `transition-behavior: allow-discrete`.
  - Springs use `linear()` easing, from a `--lui-ease-spring` token.
  - Tabs and page navigation use view transitions, gated on `Cap::ViewTransitions`.
  - Under `prefers-reduced-motion: reduce`, every duration is 0.
  - A Blitz test checks that the final layout is unchanged.
- [x] Showpiece setters, all opt-in. Each one gets an entry in `PROPS`, a playground control, a
  demo snippet and a `lui!` doctest:
  - `.shimmer()`: a light sweep across buttons and badges.
  - `.beam()`: a border beam on cards, drawn with a conic gradient and `@property` angle.
  - `.glow()`: a spotlight on cards, CSS only. The light sits at a fixed spot and brightens
    and grows on hover. It does not follow the pointer: the owner chose this over adding
    pointer tracking to `enhance.rs` and over a CSS grid of hover cells, which puts 64 spans
    on every card. Both alternatives were asked and answered on 2026-09-25.
  - `.gradient_border()`: a gradient border on cards and inputs.
  - `ui.marquee(..)`: a new component, a CSS-only looping row with pause on hover and focus.
  - `.reveal()`: fade and rise as the element scrolls into view, using scroll-driven
    `animation-timeline: view()`; browsers without it show the element at rest.

  Each effect has a `@supports` fallback that shows the element at rest, and Blitz shots prove
  it.
- [x] Budget: measure the stylesheet size before and after, keep the growth under 15 KB
  gzipped, and put the figure in README. Also run `cargo bench -p loco-ui` for the stylesheet.
- [x] README feature matrix, findings and `docs/comparison.md` say "Linear / Magic UI look"
  instead of "shadcn look". FINDINGS gets the Blitz gaps for `@starting-style`, `@property`
  and `animation-timeline`, each with an issue link.

## M31 · The index shows the components
The owner asked on 2026-09-25 for the main page to show the components themselves, not cards
with their names, and for the grouping and navigation to move into a sidebar.

- [x] Index as a gallery: `/` renders each component live, with the same call its own page
  shows in a small stage, under its name and linked to that page. Components that need a
  full page (dialogs, drawers, toasts, sheets) show their trigger. The page stays one
  request and readable with `curl`; a Blitz test checks that every group has a live
  component on the index.
- [x] Sidebar: the groups (layers and the index groups in `site.rs`) become a sidebar on the
  index and on every component page, listing each component under its group with the
  current one marked (`aria-current="page"`). It is a plain `<nav>` with links; on narrow
  screens it collapses into a `<details>` above the content. No script, and a Blitz shot at
  1280 and 420 wide.

## M32 · Is the API easy, simple and consistent?
The owner asked on 2026-09-25 to verify that using the components is easy, simple and
consistent.

- [x] Audit every builder in `props::COMPONENTS` against the conventions in CLAUDE.md:
  required arguments in the call (text first), everything else a setter, setter names that
  follow the HTML attribute, no-argument setters switching something on, `bool` setters only
  for conditions, adders plus last-item modifiers for lists, ids derived from the label. A
  test lists each deviation (from `props()` and the spec JSON), and each one is fixed or
  written down in `docs/api.md` with the reason.
  Done: `props_follow_the_conventions` (lib.rs) checks switch/condition arguments and
  defaults, `bool` only in conditions, a modifier's item, one shape per name, no `_with`/
  `Options`, `x` beside `xs`, lists in one call, `.id()` wherever `slug` derives one, real
  attributes named like their setter, constructor order; the allow-lists carry a reason each,
  repeated in `docs/api.md` "Kept, because". Fixed: PROPS attrs (`type`, `aria-pressed`,
  `aria-current`, `aria-label`), Palette `group` and Breadcrumbs `here` are items, `.id()` on
  Meter, Progress, Sidebar and NavMenu, ContextMenu gets Menu's adders, Select's id is
  `f-<name>` with `.error()`, `ui.select`/`ui.color`/`ui.range`/`ui.range_pair` take
  `(name, label)` and read their value from the query. The scrapers skip `#[deprecated]`.
- [x] Same idea, same name: one word per concept across components (`.label` vs `.title`,
  `.open` vs `.expanded`, `.danger` vs `.destructive`, `.size`, `.icon`, `.href`); renames keep
  the old name as `#[deprecated]` for one release.
  Done: `multiple`, `description`, `help`, `body`, `action`, `group`, `option`, `link(s)`,
  `accesskey`, `icon_only`, `aria_label`, `hide_progress`, `disabled_dates`; `.icon(..)` takes
  an `Icon` or a glyph everywhere, `.badge(..)` any `Display`; `layout_with` deprecated for
  `Page::tokens`. The before/after table is in `docs/api.md`.
- [x] Try it cold: write three small pages (a settings form, a table with filters, a dashboard)
  in `lui!` and as builder chains using only the docs, and note every place that needed the
  source, a second try or a workaround; fix those, or add a doc line where the fix is a doc.
  Done (note written in M44 from `docs/api.md`, the README and the M32 commits): the three
  pages showed the same gaps, each fixed in the library rather than documented: `Form` holds
  any control (`.body(..)`, `.switch(..)`, `.get()` for filters), `Page::invalid()` and
  `Result<Redirect, Page>` handlers for a 422, `Posted` reads a urlencoded or multipart body
  by name, `ui.page` shows a pending flash by itself, layouts take their content as a block
  in `lui!` (`Stack gap=6 { .. }`), attributes and items take markup blocks (`footer={ .. }`,
  `body { .. }`), and tables got `ui.table_query` with `sort_by`/`page_of`/`matches` and rows
  from tuples. `/table` and `/app/notes` were rewritten in `lui!` on top of these.
- [x] `docs/api.md`: the rules a caller can rely on, one page, with a before/after for each
  fix from this milestone.
  Done (note written in M44): `docs/api.md` is included as a doctest (`ApiGuide` in
  `lib.rs`), so its examples compile. Sections: getting a component, constructor arguments,
  ids, kinds of setter, one word per concept, markup in `lui!`, forms hold any control,
  answering a post, the flash, what repeated in the demo, "Kept, because" (the reason for
  each allow-list entry of `props_follow_the_conventions`) and "Before and after (M32)", a
  table with every rename and constructor change and the components it touched. M33 added
  the table query keys.
- [x] Less code in the demo: the owner still sees too much code in the demo routes (asked
  2026-09-25, "not totally sure, but worth checking"). Measure each route's code between its
  `// code:` markers, list the patterns that repeat across routes (a field with its label and
  error, a form with its submit, a card with a title and actions, a table fed from a slice,
  a page's title plus lede), and for each decide: a better default (so the common call needs no
  setter), a generator (a builder that takes a struct or slice and emits the whole thing), a
  new prop, or leave it as is because it is the caller's own content. Write the decision per
  pattern in `docs/api.md`, implement the ones that pay off, and report the line count of the
  demo snippets before and after in README.
  Done (note written in M44): the decision per pattern is the table "What repeated in the
  demo, and what became of it" in `docs/api.md`: a field with its label and error kept (the
  caller's own words); a form around other controls became `Form` with `body { .. }`; a card's
  footer packs its buttons by default; layouts take a block; the flash shows itself; posts got
  `Posted` and `Page::invalid()`; a page that is its component became the demo's `PAGES`; tables
  are covered under "Tables". README reports the counts: at the M32 merge the snippets went
  from 460 to 436 lines and the route files from 2,614 to 2,384. Measured again on 2026-10-14
  (anchored `// code:` to `// end code` across `demo/src/routes/*.rs`): 502 snippet lines in
  57 blocks, route files 2,580 lines; the growth since is new pages and snippets that show
  more (`/table/minimal`, `/table` with its handlers, the description list).

## M33 · Follow-ups from M32
- [x] A table's own query keys: `q`, `sort`, `dir`, `page` and `cols` are shared by every table
  on a page (only `per.<id>` carries the id), so two tables on one page (the /table page and
  its playground table since M32) sort, filter and page together. Prefix them with the table's
  id (`files.q`, `files.sort`, …) as tabs and dialogs already do, keep reading the bare keys
  for one release, and update PATHS, the shots, the browser check and docs/api.md.

## M34 · Components that look top class at every width
M30 changed the tokens (scales, shadows, gradients, motion) but not the components themselves.
The owner reviewed the result on 2026-09-25 and found the components neither top class nor
responsive, and expected changes in all or most of them. Firefox shots from that day showed:
- Only about 12 of ~50 component stylesheets have a `@media` rule, and none uses a container
  query.
- `/table` spills off the right edge at 420 px.
- `/form` has a boxed `<fieldset>` inside a card.
- The index nests a card inside a stage inside a card, three frames deep.
- `/wizard` shows a row of buttons over an empty grey bar.
- `/calendar` has its caption flush against the grid.
- `/dashboard` stat tiles are a label and a number, and its content is a bullet list.

Decisions, asked and answered on 2026-09-25:
- **Copy, don't invent.** Every component copies the look of one named free library, rebuilt
  in our own CSS with `--lui-*` tokens, never by pasting code.
- **Base library.** Radix Themes (MIT) is the base, since its 12-step colours are already
  ours. Where Radix Themes has no counterpart or a weaker one, the component copies Origin UI
  (MIT, coss.com/origin), shadcn/ui (MIT), Tremor (Apache-2.0) or Dice UI (MIT). The owner
  confirmed the reference for each component, and each box below names it. Magic UI stays
  for the showpiece setters.
- **Container queries.** Responsive means `@container`: a component adapts to the box it sits
  in, not to the viewport. Chrome 105+ has container queries, so Chrome 109 is covered.
- **Touch targets.** Under `@media (pointer: coarse)` every clickable part is at least 44 px
  tall. Desktop keeps the compact h-9 (2.25 rem) sizes.
- **Phone tables.** A table hides low-priority columns and scrolls inside itself. The page
  itself never scrolls sideways.
- **Order.** Work top to bottom: groundwork, then forms and inputs, then overlays and
  navigation, then data, then close.
- **Demo shell.** The owner likes its structure and simplicity; it only gets light polish.

### How to do one component box
Follow these steps for every component box below.

**Steps:**
1. Before touching the CSS, shoot the current page with
   `scripts/look.sh --only <page> --tag before`. This gives light and dark at 1280, 768 and
   420, plus the reference page.
2. Open the reference page and write down its measurements: heights, paddings, radii, gaps,
   font sizes and weights, border and shadow use, and colour steps per state. Map each onto
   our tokens (Radix steps are ours: `--lui-gray-N`, `--lui-brand-N`). If a value has no
   token, add one in `layout.rs` rather than a literal; `no_colour_literal_outside_tokens`
   still applies.
3. Rewrite the component's `CSS` const. Write the narrow layout as the base, then add
   `@container lui-<component> (width >= …)` rules for wider layouts. Use the breakpoints
   from the groundwork box, not new numbers. Keep class names (`lui-<component>-<part>`)
   unless the new parts need new ones.
4. Change the markup only where the look needs a new part (an icon slot or a connector).
   Keep every no-script behaviour, id, query key and form field as it is. A new variant is
   an opt-in setter: add it to `PROPS`, the doc header's `lui!` doctest, the demo snippet and
   the playground.
5. Style every state that applies: hover, focus-visible, active or current, disabled,
   invalid, loading and empty. Style each in light and dark.
6. Under `pointer: coarse`, raise the component's hit areas to 44 px.
7. Check the component in a 320 px container and in a 320 px viewport. Nothing may overflow
   sideways, and text wraps or truncates with an ellipsis.
8. Shoot again with `--tag after`, then compare before, after and the reference side by
   side. Fix what differs, or write the reason down in the box's "Done:" note.
9. Update the demo page if the new look needs a better example (per the "Update the demo"
   rule). Refresh that page's `tests/shots/` on purpose, then run `cargo test -p loco-ui`,
   `cargo test -p loco-ui-test` and clippy.
10. Tick the box and add a "Done:" note, as earlier milestones do: what changed, new setters,
    and anything kept different from the reference and why.

**Owner review.** The owner chose (2026-09-25) to review once at the end rather than per
group: work straight through, judge each box against the reference yourself, and keep one
after shot per component in `target/look/review/` for the final review. Delete them once the
owner has seen them.

### Groundwork
- [x] `scripts/look.sh`:
  - A 768 width beside 1280 and 420.
  - `--only <name>` shoots one page.
  - `--tag <before|after>` writes to `target/look/<tag>/`.
  - The page list gets a reference URL per component instead of the shadcn docs name. For
    example `dialog|/dialog?dialog=confirm|https://www.radix-ui.com/themes/docs/components/dialog`.
    Fill in every component's reference from the boxes below.
  - The script still runs with `--no-ref` for offline checks.
  Done: `--only`, `--tag`, `--no-ref` (`--no-shadcn` kept as an alias); 36 pages, each with
  the reference named in its box below (Radix Themes, shadcn, Origin UI, Tremor, Dice UI,
  Magic UI), shot as `<name>-ref.png`; the warm-up shots are deleted.
- [x] Container convention in `layout.rs`, written in the file's header comment:
  - Every component root sets `container: lui-<component> / inline-size`.
  - Three shared breakpoints, used everywhere and never others: narrow below 30 rem, medium
    from 30 rem, wide from 48 rem.
  - Custom properties can't be used in `@container` conditions, so write the numbers
    literally and name them in the comment.
  - Also check whether Blitz supports `@container`. If it doesn't, the narrow base layout is
    what Blitz shots show. Write that in FINDINGS with an issue link, and move any Blitz
    assertion that needs the wide layout to the browser check.
  Done: written in `layout.rs`'s header. Blitz ignores `@container` (Stylo parses it only in
  Gecko builds; servo#43346), recorded in FINDINGS; no current Blitz assertion needs a wide
  layout.
- [x] Touch sizing in `layout.rs`:
  - Add `--lui-control-h` (2.25 rem) and `--lui-hit` (2.25 rem). Under
    `@media (pointer: coarse)` both become 2.75 rem (44 px).
  - Controls use `min-block-size: var(--lui-control-h)`. Small inline targets (a menu's
    `…`, a close ×, a pager number) get at least `--lui-hit` of hit area through padding.
  Done: plus `--lui-control-h-sm` (2 rem, 2.75 rem coarse) for small buttons. Used by buttons
  (incl. icon-only and the dialog/drawer close), fields, toggle-group faces, nav-menu links,
  colour inputs and swatches; menu items reach `--lui-hit` on coarse pointers; the toast × keeps
  its 1.25 rem look with an `::after` hit area. Listed in `docs/theming.md`.
- [x] Spacing: if the reworks keep needing values outside the current scale, add
  `--lui-space-1…9` (Radix's 4, 8, 12, 16, 24, 32, 40, 48, 64 px). Decide this on the first
  form component and use it from then on.
  Done: decided up front instead: the existing half-unit scale (`--lui-space-N` is N × 4 px)
  already holds Radix's 4–32 px, so it gains `-10`, `-12`, `-16` (40, 48, 64 px) rather than a
  second, renumbered scale. Component reworks use these steps, never literals.
- [x] Test that no page scrolls sideways. In `loco-ui-test` or the browser check, render
  every path in `PATHS` at 320 px wide and fail when the document's scroll width exceeds
  its client width. Inner scrollers (the table body, tabs, kanban) are fine; only the page
  counts.
  Done: in `scripts/browser-check.mjs`, real Firefox: each route's HTML is fetched and loaded
  into a 320 px `srcdoc` iframe (WebDriver will not size a window under 500 px, and the demo
  forbids framing), both capability sets; a failure names the outermost boxes that stick out.
  Not Blitz: it has no `@container` and sizes inputs wider than browsers, so it reported pages
  that fit in Firefox. Fixed on the way: `fieldset { min-inline-size: 0 }`, the theme
  builder's and previews' `minmax(min(18rem, 100%), 1fr)`, "Built on" chips wrap, the caps
  table scrolls inside, record fields shrink, the fallback palette panel fits its box.
  Pending, each removed by its box (the check fails once the route fits): `/` (calendar,
  table), `/kanban`, the two `/table` routes.
- [x] Test that layouts respond to their container, in `lib.rs` beside
  `only_the_primitives_select_bare_buttons_and_inputs`:
  - Fail when a component whose `CSS` sets a layout (`display: grid`, `display: flex` with
    wrap, `grid-template-*`) has no `@container` rule.
  - An allow-list gives a reason for each exception (for example `stack`, which has one
    layout).
  - Also fail on any new viewport `@media (width…)` in component CSS. Media queries stay
    only for `prefers-*` and `pointer`.
  Done: `layouts_respond_to_their_container`. Three lists: `NO_BREAKPOINT` (one layout, or
  one that adapts by itself: stack, cluster, split, grid, avatar, counter, the page shell,
  auth and error pages), `VIEWPORT` (top-layer overlays and the shell: dialog, drawer, toast,
  layout) and `PENDING` (26 components, each named with its box; the test fails once one
  responds, so the entry leaves with the fix). Fixed on the way: `grid` drops its `@media`
  (auto-fill with `min(…, 100%)` is enough) and the settings page block uses `@container`.
  Blitz stacks those `min()` tracks (FINDINGS, taffy#225), so the side-by-side checks for
  `/card`, `/layout` and `/pricing` moved to the browser check.
- [x] `NOTICE`: one paragraph per reference library, with its name, licence, URL and "look
  reproduced, no code copied". Link it from README.
  Done: also credits Radix Colors (the M30 scales) and Magic UI's effects; README's License
  section links it. Add it to the crate's `include` if packaging ever filters files.
- [x] Check Dioxus components (https://dioxuslabs.com/components; asked by the owner on
  2026-09-26) against each remaining box's reference. Where a Dioxus component looks better,
  switch that box's reference to it and say why in the box; otherwise note "checked, kept".
  Only the look is copied (as for every reference), and NOTICE credits it if any is used.
  Done: Dioxus Components (MIT or Apache-2.0) is itself a shadcn-style set (neutral black and
  white, shadcn radii and spacing over Radix-like primitives), so for most boxes it repeats a
  reference we already have: checked, kept. One switch: the sortable list box takes its
  "drag and drop list" (grip, title, meta line, trailing avatar, raised row per item) as the
  reference, since Dice UI's Sortable is a headless behaviour demo. Its stat tile (delta badge,
  thin progress bar) matches what the stat box already asks. One idea added to the calendar
  box: month and year pickers in the caption. NOTICE credits it.

### Forms and inputs
- [x] Button (`button.rs`, the primitive everything uses; reference: Radix Themes Button and
  IconButton):
  - Variants: solid (primary, with the gradient), soft, surface, outline and ghost. Map the
    existing `.secondary()`/outline/ghost onto them, and keep old names as deprecated
    aliases if any are renamed.
  - Sizes 1–3 by `.size(..)`, if the reference sizes differ from our small and default.
  - Styles for the pressed state, `aria-busy` loading (a spinner that replaces the icon;
    the label stays for width) and disabled.
  - An icon-only button is square.
  Done: `.soft()` (brand-3/4/5 fill, brand-11 text) and `.surface()` (brand-2 fill in a
  brand-7 border) beside solid (`.primary()`, `.danger()`), the gray outline default and
  `.ghost()`; no renames, so no aliases. `.size(1..=3)` on 2 / 2.25 / 2.5 rem (Radix's 24 / 32 /
  40 px kept at our taller heights, 2.75 rem on touch; `.small()` stays as size 1, new token
  `--lui-control-h-lg`). Pressed: `:active` and `aria-pressed` one step deeper. Busy: the label
  stays (transparent, for width and name) under a centred spinner. Disabled: gray-3 fill,
  gray-8 text, no opacity. Icon-only is square at every size. Kept different: no per-button
  colour prop (Radix's `color`), soft/surface are brand only. Page budgets now count markup
  without the stylesheet (README "What a page weighs").
- [x] Input, textarea, checkbox, switch, radio (`input.rs`; reference: Radix Themes TextField,
  TextArea, Checkbox, Switch, RadioGroup, RadioCards):
  - Slots for a leading and trailing icon or text inside the field, drawn inside the field's
    border: `.leading(..)`, `.trailing(..)` (a unit, `https://` or a search icon).
  - Help text sits under the field in gray-11, and the error below it in danger with an icon.
    The invalid ring appears only on `:user-invalid` or a server error.
  - A switch and checkbox follow the Radix sizes and radii. The thumb slides with the spring
    token.
  - A `.cards()` variant for a radio group: each option is a selectable card with a title and
    description, laid out 1-, 2- or 3-up by container width.
  - Password and number fields keep their native affordances, styled to match.
  Done: fields take Radix's surface look (gray-7 border, no shadow, placeholder gray-10;
  disabled is a gray-2 fill with gray-11 text, not faded). `.leading(..)`/`.trailing(..)`
  take an `Icon` (decorative) or text (in `aria-describedby`, so "https://" and "kg" are
  read out) inside a `.lui-input-slots` border that takes the focus ring, invalid and
  disabled looks by `:has()`; single-line fields only. Help is 13px gray-11; the error line
  (shared with `ui.select`) leads with a warning icon. Checkbox and radio are drawn
  (`appearance: none`, 1rem, a CSS tick and dot that scale in on the spring curve); the
  switch is Radix size 2 (35 by 20px, white thumb). `RadioGroup` gains `.description(..)`
  per option and `.cards()`: bordered cards ringed in the primary colour when picked, the
  whole card the hit area, 1/2/3 across at the 30/48rem container breakpoints. Number
  fields get tabular figures; password and date keep their native parts. Rows are 44px on
  coarse pointers. Selector lists mixing `:has()`/`:user-invalid` split (FINDINGS M34).
  Stylesheet test raised to 128 KB raw (91.9 KB, 15.9 KB gzipped; M34's limit is gzip).
  Kept different: no size or variant setters on fields (Radix has 3 sizes, 3 variants); the
  demo's form is narrower than 30rem, so its cards stack.
- [x] Form layout (`form.rs`; reference: the shadcn "Forms" examples and the Radix Themes
  settings layouts):
  - A section is a heading, a description and its fields. The `<fieldset>` and `<legend>`
    stay for semantics but are drawn borderless, which removes the box inside the card.
  - Label position by container width: above the field when narrow; in a wide container with
    `.side_labels()` (or the existing option), a two-column grid of label and help beside
    the field.
  - Sections are separated by a hairline and space, not frames.
  - The submit row aligns to the end in wide containers and fills the width in narrow ones,
    with the primary action first on narrow screens.
  - The error summary sits above the first section (see Callout below).
  Done: a group is a section: its legend (floated, so it is a grid item and not drawn in the
  border; 1rem semibold), an optional `.description(..)` (new setter, `aria-describedby` on
  the fieldset) and its fields, with no frame; a hairline and 24px separate sections. The
  form is `container: lui-form`: `.inline()` (kept as the side-labels option, no rename)
  puts label and help in a column beside the field from 30rem (the control spans both rows,
  so help adds no gap beside it), and the submit button fills a narrow form and sits at the
  end of a wide one (row-reverse, so the primary action is first in both). The inline form
  may now be 48rem wide (40rem before). The error summary already comes first. The wide
  checks moved to the browser check (Blitz has no `@container`).
- [x] Select and combobox (`select.rs`, `combobox.rs`; reference: Radix Themes Select and the
  shadcn Combobox):
  - The trigger has the control height, shows the value and ends in a chevron.
  - Where `appearance: base-select` is supported, the picker is the Radix popover: item
    height 2 rem, a check on the selected item, a highlighted row on hover and focus. Native
    `<select>` elsewhere, styled to match.
  - The combobox list takes the same item look, plus an empty row ("No results").
  Done: the select trigger is the Input box's field at `--lui-control-h`, the value (with its
  icon) and a muted chevron that turns over while open (`:open`, own rule). Under
  `base-select` the picker is Radix's content panel: 2rem rows (44px on touch) with the
  `::checkmark` in a 1.5rem left gutter, the primary colour on the hovered or focused row
  (Radix's solid highlight, not shadcn's gray), group labels in gray-10 with a hairline
  between groups; the native select keeps input.rs's chevron. The combobox results take
  the same rows, a check in the gutter on an already picked one, and "No matches" is a
  centred empty row inside the panel with the Create button (now ghost) under it. Chips
  are soft brand badges. Both wrap by themselves, so they moved from PENDING to
  NO_BREAKPOINT. Not checked by eye: the `base-select` picker (Firefox and Chrome 109 lack
  it; the shots show the native path). `/inputs` puts its note in a Stack so the
  full-width Save no longer touches it.
- [x] Range and colour (`range.rs`, `color.rs`; reference: Radix Themes Slider and the
  Origin UI sliders):
  - The track fills up to the value, using the existing `--value` custom property or
    `<output>`. The thumb is round with a ring on focus.
  - Optional ticks (`.ticks()`) and a value label above the thumb, if CSS alone can place it
    (otherwise the value sits beside the slider).
  - A range pair shows two thumbs on one track.
  - The colour field shows a swatch chip beside the hex value, and presets as a row of
    round swatches.
  Done: every slider (and the colour's opacity slider) is drawn: a 6px gray-4 track filled
  in the primary colour up to `--lui-range-fill`, which the server sets inline and the
  enhancement script updates while dragging (Firefox also fills natively with
  `::-moz-range-progress`); a 1rem white thumb with a gray-7 hairline and a soft 5px focus
  ring; 1.5rem thumbs in a 44px row on touch. A pair fills between its thumbs
  (`--lui-range-lo`/`--lui-range-hi`). New `.ticks()`: min, middle and max marks under the
  track, the ends labelled. The value stays beside the slider (CSS cannot follow a moving
  thumb without script), aligned to the track. The colour field is a square picker well,
  then one chip with a round swatch (checkerboard under opacity) and the mono hex; presets
  stay round, ringed in the primary colour when chosen, 44px on touch. Both wrap or sit in
  one row by themselves (NO_BREAKPOINT). The enhancement script's source limit went from
  13 to 14 KB for the fill code (served size still under its 11 KB limit).
- [x] One-time code (`input_otp.rs`; reference: the Origin UI OTP input and the shadcn
  InputOTP):
  - Joined boxes: shared borders, rounded only at the group's ends, and an optional
    separator after a set count (`.group(3)`).
  - The active box has a ring, and the caret shows through `:focus` on the single real
    input.
  - Narrow containers shrink the boxes to fit, down to 320 px.
  Done: still one real field (paste, autofill and back-space keep working) whose background
  draws joined cells, rounded only at the ends. `.group(n)` (new) draws a 2px gray-8 divider
  after every n cells; a true gap is impossible with one field's uniform letter spacing, so
  the divider stands in for shadcn's separator dot. On `:focus-visible` the cell the next
  digit goes in gets a 2px ring over a faint tint: `--lui-otp-at` is the rendered value's
  length, and the enhancement script moves it while typing (the caret, in the primary
  colour, shows through). Cells are `min(2.5rem, 100cqi / n)` in a `lui-otp` container, so
  they shrink to fit; the digit size follows. Each background layer is a custom property, so
  ring and dividers combine without a rule per case. The redundant `2 / 6` counter is
  visually hidden (still the field's description). Demo groups 3 + 3.
- [x] One-time code overflow (`input_otp.rs`; asked by the owner on 2026-09-26): with all six
  digits typed, the field shows a strange overflow (the text shifts or the cells misalign).
  Likely the letter spacing after the last digit plus the caret need room the field's width
  does not give, so it scrolls inside itself. Reproduce in Firefox and Chrome at 1280 and
  420, fix it (for example room for the trailing spacing with the extra clipped, or no
  spacing after the last cell) so a full code sits exactly in its cells, and add a browser
  check that typing six digits leaves `scrollLeft` at 0.
  Done: the cause was the text indent plus the letter spacing after the last digit plus the
  caret, one indent wider than the cells, so the field scrolled. The field is now one cell
  wider, the extra cell clipped with `clip-path` and given back with a negative right margin;
  the last divider draws the right edge (the ring colour on focus). `browser-check.mjs` types
  six digits and asserts `scrollLeft` stays 0.
- [x] Upload (`upload.rs`; reference: the Origin UI file upload):
  - A dashed dropzone with an icon tile, a title ("Drop files or browse"), a hint with types
    and size, and a hover or `:focus-within` tint.
  - Files are listed below as rows: an icon or preview, the name (truncated with an
    ellipsis), the size and a remove button.
  Done: the drop zone keeps its dashed border and gets the upload icon in a round bordered
  tile, a gray-2 tint on hover and a brand-2 tint with the ring border while its input has
  focus (`:focus-within`), and roomier padding from 30rem (`container: lui-upload`). File rows
  put the name (one line, ellipsis, whole name in `title`) over the size in a column beside a
  bordered thumbnail, the ghost remove button at the end. Kept: the native file input stays
  visible inside the zone (it is the drop target without script) and remove keeps the trash
  icon.
- [x] Calendar and date picker (`calendar.rs`, `date_picker.rs`; reference: shadcn Calendar,
  the react-day-picker v9 look):
  - The caption has previous and next as ghost icon buttons and the month centred, with
    space between the grid and anything under it (today's bug).
  - Days are square cells. Today gets an accent surface, the selected day a solid brand fill,
    days outside the month gray-10, and disabled days gray-9 struck through but still
    legible. Event dots sit under the number in brand.
  - In a narrow container the grid fills the width with square cells.
  - The date picker trigger looks like the Select trigger with a calendar icon, and its
    popover takes the calendar.
  - Optional, from the Dioxus Components calendar: the caption's month and year as two small
    `<select>`s in a GET form (a Go button without script, submitted on change by the
    enhancement script), for jumping far without paging month by month.
  Done: the caption is a three-column grid (ghost icon buttons either side, the month centred)
  with 16px under it; days are `aspect-ratio: 1` cells in a fixed-layout table that fills
  the calendar, and the calendar is `min(100%, 17.5rem)` wide, so a narrow container gets a
  full-width grid of square cells (no container query needed: NO_BREAKPOINT). Today is the
  accent surface in semibold, the picked day the primary fill, outside days gray-11 (gray-10 fails axe contrast),
  disabled days gray-9 struck through with no fading, event dots in the primary colour
  (current colour on the picked day). The date picker trigger takes the Select trigger's
  look: field border, no shadow, muted calendar icon and prompt, a chevron at the end,
  `min(15rem, 100%)` wide. The `/calendar` page stacks its note, so nothing sits flush under
  the calendar. Not done: the optional month and year selects (kept for later; paging by
  month covers the demo).
- [x] Wizard (`wizard.rs`; reference: the Origin UI Stepper):
  - Each step is a numbered dot (a check when done) with the title and "optional" under it,
    joined by connector lines. Done connectors are brand, the rest gray-6.
  - The progress bar merges into the connectors; `.hide_progress()` still hides the bar
    variant.
  - Horizontal in a medium-or-wider container, vertical (dots in a column, titles beside
    them) in a narrow one.
  - Steps stay links to the ones you may revisit, and the current step keeps
    `aria-current="step"`.
  Done: each step is a 2rem dot (gray-3 with its number; primary with a check when done;
  primary with a soft halo when current; danger with "!" when the server sent it back)
  beside its title and "optional", joined by 2px connectors, primary after a done step and
  gray-6 after the rest. A column by default, a row from 30rem (`container: lui-wizard`;
  dots on a line, titles under them). The connectors are the on-screen progress, so the
  `<progress>` element is visually hidden but still read; `.hide_progress()` drops it. Done
  steps stay links, the current one keeps `aria-current="step"`. The Blitz test asserts the
  column; the row is checked in Firefox.
- [x] Toggle group (`toggle_group.rs`; reference: Radix Themes SegmentedControl):
  - A gray-3 track, and the current item as a raised surface chip with a shadow and
    highlight.
  - Where `Cap::ViewTransitions` is present, the chip slides like the tabs mark.
  - Items share the width evenly. A narrow container wraps or scrolls, never overflows.
  Done: a gray-3 track (2px inset) of equal-width items (`grid-auto-columns: 1fr`), gray-11
  text turning fg on hover and when picked; the picked item is a card-coloured chip with
  the small shadow, highlight and a faint line-coloured edge (without it the chip vanishes
  in dark, where card is barely lighter than the track). With one pick the chip is a single
  `::before` that slides (spring curve) to the checked item: `:has()` rules give its index
  among up to 8 items, the server sets `--lui-toggle-n`. That needs no script or view
  transition, so `Cap::ViewTransitions` plays no part (the tabs slide on navigation; a
  toggle group does not navigate). Without `:has()`, and in multiple mode, the checked face
  takes the chip look itself. A narrow container scrolls the row inside itself
  (NO_BREAKPOINT).
- [x] Callout for error summary, alert and flash (`error_summary.rs`, `alert.rs`, `flash.rs`;
  reference: Radix Themes Callout):
  - One look for all three: an icon, a title, then a body and links. Soft (tinted with steps
    3 and 11) is the default; `.surface()` and `.outline()` are the variants. Colour comes
    from the level: info brand, ok green, warn amber, danger red.
  - The error summary's links look like links in the callout colour and keep their autofocus.
  - Flash messages take the same card, with the dismiss button top-right.
  Done: one `.lui-callout` look (in `alert.rs`, taken by the other two by class): the icon in
  a 1rem column, a semibold title, then body and links underlined in the callout colour.
  Soft by default; new `.surface()` (paler fill in a border) and `.outline()` (border only)
  on `Alert`. Info uses the brand's steps 3/7/11; ok, warn and danger have one colour each,
  so their fill, line and text are `color-mix` of it with the page background and text
  (no new scales). The error summary is a danger callout with the warning icon; its title
  link keeps `autofocus`. Flash messages are callouts with a level icon and a × dismiss
  (44px hit area on touch) top-right; the message is now a `<div role>` holding a `<p>`.
  All three are an icon column beside text at any width (NO_BREAKPOINT).

### Overlays and navigation
- [x] Dialog (`dialog.rs`; reference: Radix Themes Dialog and AlertDialog):
  - Max width by `.size(..)` (Radix 1–4). The title uses the heading size and the
    description gray-11. The footer holds actions at the end, with danger actions in red
    solid.
  - In a narrow viewport the dialog takes the width minus a 16 px gutter, the footer stacks
    with the confirm action on top, and the body scrolls inside if tall.
  - The close × is an icon button top-right with a 44 px touch area.
  Done: `.size(1..=4)` (new; `.small()`/`.large()` are 1 and 3) for 20, 32, 42 and 56rem,
  padding 16, 24, 24 and 32px; large radius; the title at the heading size (1.25rem bold),
  the body gray-11; actions at the end, 12px apart, danger confirm solid red (the red title
  is gone, as in Radix AlertDialog). The dialog is the viewport less 16px either side and
  at most 100dvh − 2rem tall, a flex column whose body scrolls while title and actions
  stay; below 30rem the footer stacks, confirm on top. The × is a small ghost icon button
  top-right, 44px on coarse pointers through `--lui-control-h-sm`. Demo adds a size-3
  terms dialog with a long body. (A Firefox headless shot of `/dialog?dialog=confirm` first
  came out blank: the shot caught the `@starting-style` frame of the fade. `look.sh` now
  shoots with reduced motion, and the dialog shows.)
- [x] Popover, menu, context menu, tooltip (`popover.rs`, `context_menu.rs`, `tooltip.rs`;
  reference: Radix Themes Popover, DropdownMenu, ContextMenu, Tooltip):
  - Menu items are 2 rem tall with an 8 px inline padding and a leading icon slot. The
    shortcut hint sits right-aligned in gray-11 (`.shortcut(..)` on the last item).
  - Group labels are small gray-11 text. Separators are gray-6 hairlines, inset.
  - A danger item is red text with a red soft hover.
  - Tooltips are the inverted gray-12 chip with small text, as Radix.
  - Menus never exceed the viewport: `max-block-size` with inner scroll. Under
    `pointer: coarse`, items are 44 px.
  Done (CSS only; `.shortcut(..)` already existed on menu and context-menu items): items
  are 2rem tall (44px on coarse pointers, submenu triggers too) with 8px inline padding and
  a fixed 1rem icon slot; the highlighted item takes the primary colour (Radix's solid
  highlight, as the Select picker), icon and shortcut following it; the shortcut sits right
  in gray-11 with 16px before it. Group labels are 12px gray-11, separators inset 8px
  hairlines, danger items red with a red soft hover. A top-layer menu is at most
  `min(24rem, 100dvh − 2rem)` tall and scrolls inside (the `<details>` fallback does not, so
  its submenus are not clipped). Tooltips are the inverted gray-12 chip with gray-1 text and
  a shadow. The context menu shares the menu CSS.
- [x] Drawer and sheet (`drawer.rs`; reference: the shadcn Sheet and Drawer):
  - A side sheet with its header, body and footer as the Sheet.
  - Under a 30 rem viewport, the drawer comes from the bottom as a sheet with a grab handle
    and rounded top corners, max 85 vh, with the body scrolling inside. Keep it the same
    `<dialog>`; only the CSS changes.
  Done: the side sheet is the shadcn Sheet: 24rem (85vw at most), 24px padding, a header of
  title, new `.description(..)` (`aria-describedby`) and the ×, the navigation scrolling in
  the middle, and new `.footer(..)` pinned to the bottom; 2rem links (44px on touch). Under
  a 30rem viewport the same `<dialog>` is a bottom sheet: full width, rounded top corners,
  a gray-5 grab handle, at most 85vh, sliding up (`--lui-drawer-away` flips the slide
  axis). The sidebar mode above 60rem keeps its look with the new radius. Demo adds a
  description and a footer link. The drawer keeps viewport `@media` (it is on the VIEWPORT
  list: a top-layer sheet).
- [x] Toasts (`toast.rs`; reference: shadcn Sonner):
  - Toasts stack in depth: only the front one is full, and those behind are scaled and
    peeking. Hover or `:focus-within` on the stack fans them out, in CSS only.
  - Each toast has an icon by level, a title, a description, an optional action button and
    a close.
  - Bottom-right on desktop, full width at the bottom (16 px gutter) on narrow viewports.
  - Under reduced motion the stack is shown fanned out with no animation.
  Done: all toasts share one grid cell: the newest in front, the two before it 14px and 28px
  higher at 95% and 90% scale (explicit z-index keeps the front on top: a transformed
  toast paints over an untransformed one otherwise), older ones hidden; `:hover` or
  `:focus-within` on the stack puts each back in its own row, and reduced motion always
  shows them so. Each toast: the level's icon (info, check, warning) in its colour, the
  message, a × close with a 44px hit area; large radius, popover surface. Bottom-right with
  24px margins; under a 30rem viewport full width at the bottom, 16px from the edges (it
  used to move to the top). Kept different: no separate description or action button,
  since a toast is a flash message (level and text) and the redirect API carries nothing
  more; the Blitz motion test now checks the front toast only.
- [x] Tabs (`tabs.rs`; reference: Radix Themes Tabs and TabNav):
  - An `.underline()` variant: a hairline under the list, with the current tab marked by a
    2 px brand bar that slides with view transitions where available. Keep the existing
    pill as the default.
  - Badges on tabs keep their place.
  - In a narrow container the tab list scrolls inside itself (`overflow-x: auto`, hidden
    scrollbar, scroll-snap) with edge fades from a mask gradient. `.select_below()` stays as
    the alternative.
  Done: new `.underline()`: every title and the row's filler carry a hairline, so it runs the
  full width, and the open title is marked by a 2px primary bar (the same mark element
  restyled, so it slides with view transitions as the pill's chip does); titles muted, fg
  when open. The pill stays the default; badges keep their place after the title. The tabs
  are now their own container: `.select_below()` swaps titles for the select under 30rem of
  the tabs' width (was a 40rem viewport query). Kept different: no scrolling strip with
  edge fades. The titles are `<summary>`s whose panels are their siblings (the `<details>`
  are `display: contents` in one flex row), so there is no strip element to scroll without
  scrolling the panel; titles that do not fit wrap onto another row, which never overflows,
  and `.select_below()` remains the compact option.
- [x] Accordion (`accordion.rs`; reference: shadcn Accordion):
  - Items separated by hairlines, with no box. The summary is medium weight with a chevron
    on the right that rotates on `[open]`, and the content opens with the height transition
    where `interpolate-size` exists.
  Done: it already matched shadcn (hairline items, no box, medium summary, a rotating chevron,
  height to `auto` under `interpolate-size`); the chevron and height transitions now use the
  motion tokens, so reduced motion (which zeroes the durations) turns them off.
- [x] Breadcrumbs and pager (`breadcrumbs.rs`, `pager.rs`; reference: shadcn Breadcrumb and
  Pagination):
  - Breadcrumbs: gray-11 links, chevron separators and the current page in gray-12. In a
    narrow container the middle crumbs collapse into a `…` that opens a small popover menu
    (the existing popover, no script).
  - Pager: ghost buttons for pages, an outline chip for the current page, and previous and
    next with labels. In a narrow container it shows previous, "page X of Y" and next.
  Done: breadcrumbs have muted links, CSS chevron separators (turned borders, silent to
  screen readers) and the current page in the text colour, cut with an ellipsis. They are
  their own container: a trail with one middle crumb renders it inline and in a `…` fold
  (the existing `<details>` menu, now 2rem rows, 44px on touch), and under 30rem the fold
  replaces it; longer trails fold always, as before. The demo's first trail gains a middle
  crumb to show it. The pager part moves to the Table box: `pager.rs` is the load-more
  list (restyled there only where needed), and the numbered pages with previous/next are
  the table's page links in `table.rs`.
- [x] Sidebar and nav menu (`sidebar.rs`, `nav_menu.rs`; reference: the shadcn Sidebar block
  and NavigationMenu):
  - Sidebar: group labels, items with icons and badges, and the current item on a gray-4
    surface in medium weight. With `.collapsible()`, a `<details>`-driven icon rail where
    labels hide and tooltips show them.
  - Nav menu: trigger buttons that open a panel with a grid of links (title and one-line
    description), two columns in wide containers and one when narrow.
  Done: sidebar rows are 2rem (44px on touch) with muted icons and counts, 2rem muted group
  labels, the current row on gray-4 in medium weight. New `.collapsible()`: a `<details>`
  whose summary is a ghost icon button; closed, the content stays visible
  (`::details-content { content-visibility: visible }`) as an icon rail: headings and counts
  hide, each label becomes the inverted tooltip chip on hover or focus (still the link's
  name), and a link without an icon shows its initial in a small tile. Rendered only with
  `Cap::DetailsContent`, since a closed `<details>` would otherwise hide the navigation.
  Nav menu: menu items gain an optional description (`MenuItem::description`, or a
  `(text, href, description)` tuple), and a panel is its own container, 32rem wide at most,
  its links two across from 30rem and one below. Kept different: the rail does not stay
  folded between pages (each page renders it open).
- [x] Command palette (`palette.rs`; reference: shadcn Command and Radix Themes for the
  surface):
  - The search field sits at the top with an icon and no border, a hairline below.
  - Results are grouped with small gray-11 labels. Each row has an icon, a label and a
    right-aligned shortcut, highlighted on focus.
  - An empty state row. In a narrow viewport the palette takes the full width at the top.
  Done: the search field is borderless with a muted search icon, over a hairline. Rows are
  2rem (44px on touch): new `.icon(..)` and `.shortcut(..)` modifiers on the command added
  last give a muted icon slot and a right-aligned key hint (shown, not bound); labels cut
  with an ellipsis; the primary colour on hover and focus, as the other menus. Group labels
  are 1.75rem rows of small muted text. "Nothing by that name" is a centred empty row. Under
  a 30rem viewport the popover panel is full width at the top, rounded at the bottom only,
  at most 85vh (palette joins the VIEWPORT list: a top-layer panel). Demo shortcuts gain
  icons and key hints.

### Data
- [x] Stat (`stat.rs`; reference: the Tremor KPI cards):
  - The label is gray-11. The value is large, semibold and tabular.
  - The delta is a soft badge (green up, red down, flipped by `.down_is_good()`) with an
    arrow, not bare coloured text.
  - `.trend(..)` draws its sparkline filling the tile's bottom or right side. An optional
    `.progress(value, max)` draws a Tremor-style bar under the value.
  - A group of stats reflows from 4 to 2 to 1 by container width.
  - The `/dashboard` demo replaces its bullet list with a small table or list card.
  Done: muted medium label, a 1.875rem semibold tabular value, and the delta as a soft badge
  in its tone (ok, danger or muted, `color-mix` tints) with its arrow; `.down_is_good()`
  flips the tone as before. `.trend(..)` already meant the direction, so the sparkline is
  new `.sample(value)` (one per value, oldest first; the conventions test forbids a list
  setter): an inline SVG line over a faint area across the card's bottom edge,
  `aria-hidden` since the value says it. New `.progress(value, max)`: a Tremor-style
  `<progress>` bar named by the label. The grid is `auto-fit` of `min(12rem, 100%)`: 4, 3,
  2 or 1 across by width (`.lui-stat-grid` is the caller's div, so no container query of
  its own; NO_BREAKPOINT). `/dashboard` shows a sparkline and a progress bar and lists its
  orders in a card with a description list. The side-by-side check moved to Firefox.
- [x] Chart (`chart.rs`; reference: Tremor AreaChart, BarChart and LineChart):
  - A y axis with 3–5 rounded ticks and dashed gray-5 gridlines, x labels that thin out
    when narrow, and a legend with swatches.
  - Each mark or point is focusable, and on `:hover`/`:focus` shows its value in a small
    tooltip chip (CSS only).
  - The SVG uses `viewBox` and width 100%, so it scales with its container. In a narrow
    container, labels drop to every other one.
  - Colours use the brand scale and then the Radix categorical order.
  Done: the axis already had ~5 rounded ticks; gridlines are now dashed gray-5, labels muted,
  and a legend (swatch and title, `aria-hidden`: the SVG is named by the same title) sits
  above. Each bar and point is a `<g tabindex="0" role="img" aria-label="Mon: 12">` with a
  dark value chip (sized to its text) that CSS shows on `:hover` and `:focus-visible`,
  replacing the browser's `<title>` tooltip; the SVG is now a `role="group"` so its marks
  may take focus (a sparkline stays one image). The figure is its own container: under
  30rem every other x label goes and axis text is drawn larger to survive the scaling.
  The series is the primary colour; a chart has one series, so the categorical order
  after it is only noted in the CSS. Demo text updated.
- [x] Table and paged table (`table.rs`, `paged_table.rs`; reference: the shadcn data-table
  and the Origin UI tables):
  - `.priority(n)` on a column: 1 is always shown, 2 hides in a narrow container, 3 hides
    below medium. Hidden columns still show in the row's `<details>` detail, and the columns
    menu still toggles them. Add it to `PROPS`.
  - What remains scrolls inside `.lui-table-scroll`. The first column (or the checkbox plus
    name) is sticky, and edge fades show there is more.
  - The toolbar holds search, filters, columns and actions. In a narrow container it wraps
    to two rows, with search full width. The CSV link becomes an outline button.
  - Row actions: in narrow containers the inline "Edit" collapses into the `…` row menu.
  - Header, row hover, selected rows (brand-3), the sticky header shadow when scrolled, and
    empty and loading rows are all styled.
  - The pager takes the shadcn Pagination look (moved here from the Breadcrumbs box): ghost
    buttons for pages, an outline chip for the current one, previous and next with labels,
    and in a narrow container previous, "page X of Y" and next.
  Done: new `.priority(n)` (in PROPS): 2 hides the column when the table (its own container)
  is under 30rem, 3 under 48rem; its values then show, label and value, in a small list
  under the row's first cell, and the columns menu works as before. The table sits in
  `.lui-table-scroll`: the bordered, rounded frame scrolls sideways inside itself, the first
  column (after the checkbox when there is one) is sticky, and soft shadows show at an edge
  only while there is more that way (background-attachment `local` covers over `scroll`
  shadows, no script). Header gray-2 in small muted medium; row hover gray-2; selected rows
  brand-3 (`:has(:checked)`, its own rule). The toolbar wraps, with the search full width
  under 30rem; the CSV link is a small outline button with a download icon. Pager: page
  numbers ghost, the current one outline, previous and next labelled; under 30rem only
  previous, "Page X of Y" and next (and the page-size form). Empty and loading rows were
  styled already. The two `/table` routes left the 320px pending list; the index budget
  went from 160 to 176 KB of markup (every row carries its hidden-column list). Kept
  different: the header no longer sticks to the page (a sticky header inside a sideways
  scroller sticks to the scroller, which does not scroll vertically), and the inline Edit
  does not fold into the row's … menu (the menu is the caller's items; it stays a button).
- [x] Progress and meter (`progress.rs`, `meter.rs`; reference: Tremor ProgressBar and
  CategoryBar):
  - A label and value on one line above a rounded gray-4 track with a brand fill. The meter
    colours by its low, high and optimum ranges.
  - A `.segments(..)` category bar variant for the meter, only if it fits the existing API
    (otherwise note it and skip).
  Done: both already put the label and value on one line over a rounded bar, the meter
  coloured ok / warn / danger by `low`, `high` and `optimum`; the tracks are now gray-4 (the
  progress track was a primary tint, the meter's the secondary surface) and the fill eases
  on the motion tokens. Skipped: `.segments(..)`, since a category bar is several values
  and the meter is one native `<meter>` with one value; it would be a new component.
- [x] Description list (`description_list.rs`; reference: Radix Themes DataList):
  - In medium or wider containers, label (gray-11, fixed column) and value side by side,
    rows separated by space not borders. Stacked in narrow containers. `.stacked()` forces
    stacked.
  Done: each `<dt>`/`<dd>` pair is now wrapped in a `<div>` (valid in a `<dl>`) laid out as a
  wrapping flex row: the muted label in a fixed 10rem column, the value beside it with a
  12rem floor, rows 12px apart with no rules. Where the value no longer fits beside the
  label it moves under it, so the list stacks in a narrow box without a breakpoint (a `<dl>`
  cannot query its own width); `.stacked()` stacks always. The record page's fields take the
  same rows inside their card. Both joined NO_BREAKPOINT.
- [x] Card, avatar, badge, empty state, skeleton (`card.rs`, `avatar.rs`, `badge.rs`,
  `empty_state.rs`, `skeleton.rs`; reference: Radix Themes Card, Avatar, Badge and Skeleton;
  shadcn for the empty state):
  - Card:
    - Variants surface (default), classic (more shadow) and ghost.
    - A card inside a card drops its frame and shadow, which ends the three-deep boxes.
    - Header, body and footer spacing as Radix.
  - Avatar: sizes 1–5, the fallback initials on a soft brand tint, round or square, and a
    group with overlapping avatars (`ui.avatars(..)` if there is none).
  - Badge:
    - Soft is the default; solid, surface and outline are the variants.
    - Radix size and radius, with no wrapping inside the badge.
    - Status badges use the level colours.
  - Empty state: an icon in a soft tile, a title, one line of body and actions as buttons,
    centred in its container.
  - Skeleton: gray-4 with the shimmer, matching the shape of what it stands for, and
    disabled under reduced motion.
  Done:
  - Card: surface by default; new `.classic()` (deeper shadow, no line) and `.ghost()` (no
    frame); a card inside a card drops frame, fill, shadow and padding. The header is a
    heading block (title over description) and the action, which wraps under it when the
    card is narrow (flex-wrap; NO_BREAKPOINT).
  - Avatar: new `.size(1..=5)` (1.5 to 4rem; `.small()`/`.large()` are 1 and 4) and
    `.square()`; initials on a brand-3 tint in brand-11. New `ui.avatars(label)`: a
    labelled group of overlapping avatars ringed in the page colour, `.avatar(..)`,
    `.src(..)`, `.max(n)` with a `+n` count, `.size(..)` (in PROPS and props::COMPONENTS).
  - Badge: tone and look are separate: tone brand (default), `.secondary()` gray,
    `.danger()`, `.ok()`, `.warn()`; look soft (default, now also for the brand and danger,
    which were solid), new `.solid()` and `.surface()`, and `.outline()` (gray unless
    toned). Size 1, no wrapping, as before.
  - Empty state: the icon in a 3rem brand-3 tile, a semibold title.
  - Skeleton: gray-4 blocks with a light sweep (was an accent pulse), still under reduced
    motion.
  - Demo: badges add solid and surface, the Team card shows an avatar group, Storage is a
    classic card with a square avatar.
- [x] Kanban (`kanban.rs`; reference: Dice UI Kanban):
  - Each column is a gray-2 surface with its title, a count badge and the limit shown as
    "3/5".
  - Cards are raised and hold a title, description and meta row (note or badge).
  - Columns are side by side in wide containers. When narrow, the board scrolls sideways
    inside itself with scroll-snap per column, at 85% of the width so the next column peeks.
  Done: the board is its own container (`.lui-kanban`) around a `.lui-kanban-board` grid.
  Narrow, and where container queries are missing (Blitz), each column is 85% of the board
  and the board snaps column by column; from 48rem the columns share the width (15rem floor,
  scrolling only when there are many). Columns are gray-3 surfaces with no line (gray-2 in
  the box, but that is the demo stage's own fill since the shell box); the count is
  a gray badge reading `n` or `n/limit` (was `n / limit`), a red badge past the limit. Cards
  keep the raised look and gain a meta row: new `.badge(..)` (in PROPS) on the left, the move
  arrows on the right. The demo cards carry an area badge. Kanban left PENDING, and `/` and
  `/kanban` left the 320px list, which is now empty; a browser check asserts the wide board
  does not scroll.
- [x] Sortable list, a new component (`sortable.rs`; asked by the owner on 2026-09-26;
  reference: the Dioxus Components drag and drop list):
  - A vertical list of items, each with a grip handle, whose order the server keeps. One
    form posts `item=<key>&to=<index>`; the route saves the order and redirects back.
  - Without script, each item has "Move up" and "Move down" buttons (named, like kanban's
    arrows), and the first and last items lose the button that does nothing.
  - With the enhancement script, drag and drop by the grip (HTML drag and drop in
    `enhance.rs`, no new file) posts the same form and swaps the list in place. Keyboard:
    the buttons stay the accessible path.
  - `view-transition-name` per item, so a moved item slides. Hit areas 44 px on touch.
  - Demo route, PATHS, PROPS, `lui!` doctest, browser check (drag moves the item, the order
    survives a reload), and a Blitz test that the fallback buttons render.
  Done: new `sortable.rs`, `ui.sortable(label, action)` with `.item(key, title)` and
  `.description(..)` (PROPS, props::COMPONENTS, beta). Each row is a small raised card: a
  grip (new `Icon::GripVertical`, 32 icons), the title and small print, and a form with
  "Move … up" / "Move … down" (new `Text::MoveUp`/`MoveDown`, Spanish in the demo) posting
  `item` and `to`; the first and last rows keep an empty slot so every row's buttons line
  up. `view-transition-name` per item; the grab cursor only under `@media (scripting:
  enabled)`; touch hit areas come from `--lui-control-h-sm` (2.75rem on a coarse pointer).
  `enhance.rs`: a drag starts only from the grip (pointerdown makes the row draggable), the
  row follows the pointer through its list, a drop resubmits the row's own form through a
  hidden `to=<index>` button (so the swap, busy state and transition are the usual ones),
  and a drag that ends elsewhere puts the row back. The served script grew from 11,222 to
  12,578 bytes (4.3 KB gzipped): budget 11 to 13 KB served, source cap 14 to 16 KB, and
  README, docs and FINDINGS now say 12 KB. Demo `/sortable` (PATHS, index, look.sh);
  browser check: a synthetic drag moves the first task below the third in place, the order
  survives a reload, an up arrow moves it back one; Blitz: five rows, no dead buttons, the
  down buttons aligned. Kept different: no in-list keyboard dragging (the named buttons are
  the keyboard path, as the box says).
- [x] Marquee and the showpiece setters (`marquee.rs` and the setters on card, button, badge,
  input and stat): keep Magic UI. Re-shoot them on the new surfaces, and fix only what the
  new card and button variants broke.
  Done: re-shot `/marquee`, `/card`, `/button` and `/field` in both themes at three widths.
  Shimmer on buttons and the soft and outline badges, beam and glow on the Pro card, the
  gradient border on the Changelog card and the key field, and the marquee (at rest under
  reduced motion: a row that wraps) all hold on the new surfaces; nothing in the library
  needed a change. The one break was the demo's Team card, where the new avatar group sat
  flush on the member list: its body is now a `Stack`. Marquee joined NO_BREAKPOINT (one
  looping row, or at rest a row that wraps by its own content), so PENDING is empty.

### Close
- [x] Demo shell, light polish only. Keep the structure and simplicity the owner likes:
  - Group the language links and the Auto/Light/Dark toggle into one toolbar row, aligned
    with the page title.
  - Draw the stage (the preview box above the code) as a gray-2 surface with no border, so
    a component card inside it is the only frame.
  - The mobile "Browse components" disclosure takes the button look with a chevron.
  - Nothing else moves.
  Done: the back link stands alone on top; under it `.lui-title-bar` puts the title and one
  `.lui-toolbar` (languages, then the theme switch) on a row, the toolbar wrapping under the
  title when narrow. The stage is a borderless gray-2 surface (rounded on top, the snippet
  still joined under it), so a component's own card is the only frame; the Kanban columns
  moved to gray-3 so they still show on it. The mobile "Browse components" summary is a
  full-width `lui-button` with a chevron that turns when open. Also fixed: the light strip
  beside the sidebar was the sticky nav's scrollbar track; it is now a thin scrollbar in the
  line colour. Kept different: nothing else moved.
- [x] One snippet style (asked by the owner on 2026-09-26): the `/counter` snippet still shows
  the builder chain (`ui.counter("/counter", n).min(0).max(20).step(2).typed()`) where the
  other pages show `lui!`, so it reads differently. Go through every `// code:` block and make
  the component's markup `lui!`, as CLAUDE.md asks: today that is `/counter`, `/wizard` and
  `/palette` (found by a scan for blocks with neither `lui!` nor an element). Keep the
  builder only where the route calls a method on it afterwards (`counter(..).apply(..)`,
  `palette.exact()`), and there show the `lui!` render block beside it. Handler logic in a
  snippet (a redirect, a toast, `ui.stream`) stays Rust. Add a demo test that fails when a
  component page's first snippet block renders markup without `lui!`, with a short allow list
  for the handler-only blocks, so a new page cannot drift back.
  Progress: `/counter` is `lui!` (`Counter("/counter", n) min=(MIN) max=(MAX) step=(STEP)
  typed;`, the post handler builds its rules from the same constants). `/wizard` and
  `/palette` wait on the owner (BLOCKED.md: a builder mode for `lui!` is suggested), and the
  drift test waits with them.
  Done (M48, 2026-11-17): the owner chose the builder mode. `/wizard`, `/palette` and
  `/pagination` are `lui!(build: ..)`; `no_snippet_is_a_bare_builder_chain` in
  `demo/src/tests.rs` is the drift test. Kept different from the box: the test looks at
  every block, not the first, and fails on a block that opens with `ui.<name>(..)` rather
  than on one without `lui!`, because most blocks sit inside a `lui!` that opens above the
  marker.
- [x] Wrap-up:
  - Refresh `tests/shots/` on purpose, reviewing each changed PNG.
  - Re-measure the stylesheet size (gzipped) and write the growth in README. The budget is
    +10 KB gzipped over M30's 14.4 KB; above that, cut before shipping.
  - Update the README feature matrix (each component's reference library, and "responsive
    by container") and `docs/theming.md` (the container breakpoints, `--lui-control-h`,
    `--lui-hit` and any spacing tokens).
  - `docs/comparison.md` gets a Responsive row.
  - FINDINGS gets the M34 Blitz gaps (`@container`, `interpolate-size`, `mask`), each with
    an issue link.
  - clippy, `cargo test`, `scripts/verify.sh` and `node scripts/browser-check.mjs` all green.
  - Local commit per group.
  Done: every changed PNG under `tests/shots/` was looked at and committed with its box. The
  stylesheet is 116.9 KB, 20.0 KB gzipped (+5.6 KB over M30's 14.4 KB, inside the +10 KB),
  in README with the other page weights. The README matrix gained "Look after" and
  "Responsive by" (container, content, viewport), generated from the spec, with a test that
  checks the second against each file's CSS; the sortable list joined the spec. theming.md
  has the container breakpoints and `--lui-control-h-lg`; comparison.md a Responsive row;
  FINDINGS the M34 gaps (`@container` with servo#43346, `:has()` with servo#44902, `min()`
  tracks with taffy#225, `interpolate-size` without an issue yet, `mask` not a gap).
  `scripts/verify.sh` then found three things, all fixed: the visually hidden labels inside
  the kanban board and the table scroller hung out past them at 320px (the scrollers are now
  `position: relative`), the sortable demo's order was not saved (a bare list cannot be
  form-encoded; it is kept as pairs), and two browser checks raced the swap or ran at the
  wrong width. Clippy, `cargo test`, `verify.sh` and the browser check (axe on 50 routes x
  2 caps x 2 themes, 320px with nothing pending) are green.

## M35 · Cookies, cross-site posts and scaffold ownership
An outside review on 2026-09-28 listed concerns about cookies, cross-site posts, scaffolds,
the UI-state cookie, `Saved<T>` and caching. Each was checked against the code: no cookie had
`Secure`, nothing but `SameSite=Lax` stood against a cross-site post, generated controllers
loaded any row by id for any signed-in user, `lui-ui` had no size cap, and two `Saved` types
with one short name shared a cookie. The inline stylesheet and unsigned cookies are recorded
choices (FINDINGS, M27) and stay; the docs now say what they cost.

Decisions, asked and answered on 2026-09-28:
- **Cross-site posts.** The `Ui` extractor refuses a non-GET request whose `Origin` names
  another host, or whose `Sec-Fetch-Site` is `same-site` or `cross-site`. No tokens.
- **`Secure`.** Every cookie gets it when the request is HTTPS (the URI scheme,
  `X-Forwarded-Proto` or `Forwarded`), so plain-HTTP development keeps working.
- **`lui-ui`.** Keys stay site-wide; the cookie is capped and the docs say so.
- **`Saved<T>`.** The cookie keeps its `lui-<type>` name; `#[serde(rename)]` overrides it.

- [x] One cookie writer (`loco_ui::cookie::SetCookie`), `Secure` on HTTPS for every cookie
  loco-ui and its templates write, beacon included.
  Done: `SetCookie::new(name, value, max_age)` / `clear(name)` with `.http_only()` and
  `.secure(bool)` writes every cookie in one attribute order. `caps::is_https(scheme,
  x_forwarded_proto, forwarded)` decides HTTPS; the `Ui` and `UiState` extractors and the
  beacon route call it, other servers call `Ui::secure(bool)`. `Redirect` takes the flag from
  `ui.redirect`, so the flash, `theme`, `lang` and `Saved` cookies follow it. **Breaking:**
  `caps::beacon_cookie(query, secure)` and `caps::cookie_for(cap, secure)` take the flag. The
  auth template signs in and out through `SetCookie` with `ui.is_secure()`; the hyper
  examples, `docs/caps.md` and `docs/loco.md` show the same. A demo test checks that every
  `Set-Cookie` ends in `; Secure` behind `X-Forwarded-Proto: https` and none does over HTTP.
- [x] Refuse cross-site posts in the `Ui` extractor (403), with `cookie::same_origin` for
  other servers.
  Done: `cookie::same_origin(method, host, origin, sec_fetch_site)`. Reads pass. A request
  with `Origin` passes only when its host and port equal `X-Forwarded-Host`, `Host` or the URI
  authority, and `Origin: null` fails. Without `Origin`, `Sec-Fetch-Site: same-site` or
  `cross-site` fails, which covers sibling subdomains `SameSite=Lax` lets through. A request
  with neither header passes. **Breaking:** the `Ui` extractor's rejection is now a `Response`
  (a 403 page), no longer `Infallible`. Every demo and generated handler takes `Ui`, so all
  are covered. The hyper example runs the same check, and a demo test posts to `/counter`
  from another origin, a sibling site and `null` (403), and from this site and curl (303).
- [x] Cap `lui-ui` at 3 KB, dropping remembered keys before the ones this request set.
  Done: `state::MAX_COOKIE` is 3072. When `cookie_value()` runs past it, remembered keys
  this request's query did not set are dropped in key order until the value fits. A test
  starts from 200 remembered tab groups and checks that the new choice survives and the
  value fits. The `state.rs` header and `docs/state.md` say keys are site-wide, all browser
  tabs share one cookie, and the cap exists.
- [x] `Saved<T>` reads its cookie name from serde's container name, so `#[serde(rename)]`
  separates two types with one short name.
  Done: `saved::cookie_name` runs `T::deserialize` against a probe that records the name
  serde passes for a struct, newtype, tuple struct or enum. Unrenamed types keep today's
  name, so existing cookies survive. A type serde does not name falls back to the Rust name
  (`Vec<..>` is still `lui-vec`). **Breaking:** `Redirect::save` and `forget` need
  `T: DeserializeOwned`; every caller already had it. The header now spells out what
  "unsigned" means. The demo's `Session` says it is forgeable on purpose and points to the
  Loco example's JWT.
- [x] Scaffolds with auth and a `user_id` field scope every query to the signed-in user and
  take the owner from the session, never from the form; `examples/loco-app` regenerated.
  Done: `controller.t` computes `owned` (auth on and a `user_id` field). When it is set, the
  controller changes in four ways:
  - `Params`, `set`, `refs` and the views leave `user_id` out.
  - `owner()` finds the user by `auth.claims.pid`.
  - `load(ctx, id, owner)` and `list` filter on `Column::UserId`.
  - `create` sets the owner from the session.
  Without it, the generated header says every signed-in user sees every row. Both kinds were
  generated into `examples/loco-app` as throwaway models, passed clippy and were reverted.
  That needed `sea-orm-cli` 2, installed under the scratchpad; the machine's own is 1.1.20.
  Kept different: `tasks` and `notes` were edited to match the templates, not regenerated.
  A second run would add a duplicate migration and drop M29's hand edits (the status
  select). The page test posts a forged `user_id`, then shows a second user getting 404 on
  show, edit, update and delete, and not finding the task in the list. `loco-tasks-new.png`
  and `loco-tasks-edit.png` lose the owner select, on purpose.
- [x] Docs match the code: a README section on cookies and cross-site requests, caching and
  `Vary: cookie`, the caps header and M16's beacon line corrected, FINDINGS and CHANGELOG;
  clippy, `cargo test` and `scripts/verify.sh` green.
  Done: README has a "Cookies and cross-site requests" section, with every cookie, its
  lifetime and `HttpOnly`, why none is signed, and the Origin check. The CSP section says
  why the stylesheet stays inline and what `Vary: lui-enhance, cookie` means for a CDN;
  `docs/caps.md` repeats the latter. The caps crate's header says the first view gets
  `Caps::ASSUMED`. M16's line no longer claims a hashed beacon. FINDINGS has an M35 section,
  and CHANGELOG has entries for both crates with the breaking changes marked. `scripts/verify.sh`
  is green: fmt, clippy at every feature level, tests, rustdoc, the script grep and the browser
  check (axe on 50 routes, 320px).

## M36 · A description list that lines up, and a notes app worth copying
The owner found `examples/loco-app` plain: few components, no look of its own, and a note's
page whose fields did not line up. That page was a bare `<dl>` from the scaffold template,
and the library's own description list had a quieter version of the same fault: one flex
row per pair, `align-items: baseline`, a fixed 10rem label, so a badge, a button or an empty
value moved its label off the line.

Decisions, asked and answered on 2026-09-28:
- **Keep notes and grow them** (notebooks, tags, pinned, archive, a reading view, an
  overview, a task board) rather than switch to another kind of app.
- **Fix the view in the library and in the app**: the description list itself, the record
  page on top of it, the scaffold's show page on top of that.
- **Seed a demo account on first start** in development (asked for mid-milestone).

- [x] The description list lines up: one shared term column, tops aligned, hairlines.
  Done: from 30rem (`@container lui-description-list`) each pair sits side by side with both
  tops on one 1.25rem line; with subgrid every row shares the list's term column, sized to
  the longest term up to 16rem; without subgrid the term column is a fixed 10rem. Narrow (and
  in Blitz) each term sits above its detail. Rows are split by hairlines (Radix DataList), a
  badge or button gives back its extra height, and an empty detail shows a dash. The record
  page renders a description list in its card instead of its own copy of the CSS. A Blitz
  test checks the stacked base; `browser-check.mjs` checks the shared column and the badge
  row's alignment at 1000px. Kept different from Radix: no `size` or `orientation` props,
  the layout follows the container instead.
- [x] The scaffold's show page is `ui.record_page`.
  Done: `dto.t` folds the fields into `record_page(title).back().edit().delete()`; the copy in
  `examples/loco-app/.loco-templates` is kept identical by a new `install.rs` test. The
  notebooks scaffold in the app is fresh output of it; `tasks.rs` was edited to match.
- [x] One look for every page of an app.
  Done: `layout::Look { tokens, css, header }` and `Ui::look(&LOOK)`; the Axum extractor
  reads it from the request extensions, so `router.layer(LOOK.layer())` themes every route,
  the account pages and the 404 fallback included. `Tokens::DEFAULT` makes a look a
  `static`. `Page::header(markup)` (and `Look.header`) replaces loco-ui's site header, which
  every app page used to show. Documented in `docs/theming.md`.
- [x] The app shell's links take groups, icons and counts.
  Done: `AppShell` builds its links on the sidebar (`.group`, `.icon`, `.badge`, as
  `Sidebar`'s), rendered in a `<div>` inside the drawer's `<nav>` so there is one landmark.
  `/blocks/shell` shows a group with counts.
- [x] The account pages are `ui.auth_page` cards.
  Done: `loco-templates/auth/views.rs` wraps each form in `auth_page` with a line under the
  title and the links in its footer; the app's copy is regenerated (`install.rs` keeps them
  equal).
- [x] `examples/loco-app` is a notes app.
  Done: notebooks (generated scaffold, `user:references`), tags (generated model) and a
  `note_tags` join; notes recreated by a hand-written migration with `user_id`, an optional
  `notebook_id` (`ON DELETE SET NULL`), `pinned` and `archived` (SQLite cannot add a NOT
  NULL reference to a table with rows). Pages: the app shell with counts per list and
  notebook, a search box and the theme toggle; the overview (`dashboard_page`: stats, a
  chart of notes per week, due tasks, recent notes as cards); notes as cards or a table
  (`toggle_group`), filtered by tag (`combobox`) or text; the reading view (a serif column,
  breadcrumbs, tag badges, a details card with the description list, edit, delete behind a
  `dialog`, pin and archive in a `menu`); the note form (notebook `select`, tags as text, a
  pinned `switch`); tasks as `tabs` of a `kanban` board and a table; a notebook's page lists
  its notes. The look is a teal brand derived from one seed (a test checks the constant). A
  notebook from the form is kept only if it is the user's. `src/seed.rs` writes the demo
  account (`ada@example.com` / `analytical-engine`) with dates relative to today;
  `App::before_run` loads it when development starts with no users. The page test covers
  tags, the filter, pin, archive, the board, a second user's 404s and the look on the auth
  pages and the 404.
- [x] Docs, FINDINGS, CHANGELOG; clippy and tests green.
  Done: this entry, CHANGELOG, FINDINGS (Blitz paints a `position: relative; z-index`
  element at the page origin), the app's README and CLAUDE.md.


## M37 to M46 · The top-tier push
Planned on 2026-10-14 from three audits (library API, DX and tooling, a survey of
shadcn/ui, Radix Themes, Mantine, Base UI, templUI and Flux). The owner decided the same day:
break the API freely (unpublished; the first publish is 0.2.0), build `cargo lui add`, and
spend effort on all four areas (API, CSS, components, docs and tooling). Milestones run in
parallel worktrees and merge in the order M37, M38, M41, M45, M40a-d, M39, M42, M46, M43,
M44. Shared lists (`lib.rs`, `props::COMPONENTS`, `SPECS`, `PATHS`, `SOURCES`, the index
`COMPONENTS`, `Text`) are append-only; `layout.rs` belongs to M39 and `table.rs` to M41.

Status on 2026-10-15, after every branch merged: M37, M40, M41, M43 and M44 are done. Open
boxes: M38 Ids (the `f-<slug(name)>` control id), misfires (Table, and Form and ToggleGroup
still in `MODIFIERS_UNCHECKED`) and shims (four `#[deprecated]` setters);
M39 RTL (a Blitz shot of a right-to-left page); M42 the examples gallery; M46 per-file unit
test modules. Keyboard docs and tests (M42, M46) were done 2026-10-15; the bugs they found
are in FINDINGS ("Keyboard, 2026-10-15"). The publish (0.2.0) waits on the owner (BLOCKED.md).

## M37 · Ready for docs.rs and crates.io (small, first, blocks nothing)

Goal: the publish, when the owner says yes, works the first time.

- [x] Replace `#![cfg_attr(docsrs, feature(doc_auto_cfg))]` with
  `#![cfg_attr(docsrs, feature(doc_cfg))]` in `loco-ui/src/lib.rs:50` and
  `loco-ui-caps/src/lib.rs:50` (nightly 1.92 merged `doc_auto_cfg` into `doc_cfg`; auto
  cfg annotations are on by default under `doc_cfg` now). Add a CI job `docsrs` that runs
  `RUSTDOCFLAGS="--cfg docsrs" cargo +nightly doc --no-deps --all-features -p loco-ui -p loco-ui-caps`.
  Done: both `lib.rs:50` say `feature(doc_cfg)`. The `docsrs` job runs the docs.rs command
  with `-p loco-ui-macros` added and `-D warnings`; clean on nightly 1.98 (2026-06-12).
- [x] `rust-version = "1.88"` in all three published manifests (let-chains at
  `demo/src/site.rs:495`; verify with `cargo msrv find` or `cargo +1.88 check --workspace`),
  and an `msrv` CI job on that toolchain.
  Done: proved, not guessed. `cargo +1.88 check` of the three crates with `axum` passes;
  with `--ignore-rust-version` 1.87 fails on let-chains in `loco-ui-macros/src/lib.rs:73`
  (and the lock's `encoding_rs` asks 1.88 anyway). The `loco` feature cannot build on 1.88:
  loco-rs 1.2 declares 1.94, so the `msrv` job stops at `axum` and the manifest comment and
  README say so. `cargo msrv` is installed but not needed for this.
- [x] `#![forbid(unsafe_code)]` and `#![deny(rustdoc::broken_intra_doc_links)]` in the
  three crates. Fix the 10 default-feature rustdoc warnings: links to feature-gated items
  (`crate::Saved` at `ui.rs:32`, `wizard.rs:221`; `Look::layer` `ui.rs:130`;
  `crate::enhance::csp` `ui.rs:301`; stream header) become plain code spans with the
  feature named, or `#[cfg_attr(feature = "axum", doc = "[`Saved`](crate::Saved)")]`.
  Verify: `cargo doc --no-deps -p loco-ui` clean with no features, with `axum`, with `loco`.
  Done: ten broken links in `loco-ui` (the two `Saved`, `Look::layer`, `enhance::csp`, plus
  `not_found`, `slim`, `router` and two `csp` in `enhance.rs`, `Ui::slot` in `skeleton.rs`)
  and `router` in `loco-ui-caps`. All became code spans naming the feature, the simpler of
  the two forms. Clean with no features, `http`, `axum` and `loco`.
- [x] Manifests: `homepage` (Pages URL), `documentation` (docs.rs), `include`/`exclude`
  so each crate packages its own `LICENSE` (copy to each crate dir, or `license-file`),
  `loco-ui-macros` gets a short `README.md` of its own instead of `../README.md`.
  `cargo package -p loco-ui-caps -p loco-ui-macros -p loco-ui --allow-dirty` in CI
  (`publish-dry-run` job; `loco-ui` needs the path deps to have `version`, already set).
  Done: `homepage`, `documentation` and an explicit `include` in all three; `LICENSE` copied
  into each crate dir (and `NOTICE` into `loco-ui`), `loco-ui-macros/README.md` new. The
  `include` replaces `exclude = ["tests/fresh-loco-app"]`. `cargo package` of the three
  packages and builds them from the local registry (loco-ui: 91 files, 357 KiB compressed);
  it warns that `spin` 0.9.8 and `yoke-derive` 0.8.3 in the lock are yanked.
- [x] `cargo-deny` (`deny.toml`: licenses allow-list, advisories) and `cargo semver-checks`
  as CI jobs (semver one `continue-on-error` until 0.2 is tagged).
  Done: `deny.toml` checks loco-ui's own graph (all features, no dev-dependencies, so not
  the demo or example app): permissive licences only (MPL-2.0 for `colored` and
  CDLA-Permissive-2.0 for `webpki-roots`, both through loco-rs), advisories, sources;
  duplicate versions allowed (loco-rs brings about thirty). `cargo deny 0.20.2 ... check`
  passes locally. `semver` runs on pull requests against the base branch; cargo-semver-checks
  is not installed here, so that job is unverified.
- [x] `.github/`: `CONTRIBUTING.md` (the nine conventions in short, `scripts/verify.sh`,
  how to add a component — points at the new skill, M44), `SECURITY.md`,
  `ISSUE_TEMPLATE/{bug,component}.md`, `PULL_REQUEST_TEMPLATE.md`, `dependabot.yml`
  (cargo + npm in `scripts/`, monthly).
  Done: all six files. CONTRIBUTING names the M44 `new-component` skill as planned, since
  it does not exist yet.
- [x] README head: badges (crates.io, docs.rs, CI, MSRV, license) under the title; an
  `## Install` heading right after the first paragraph with three tabs' worth of text
  (Axum, Loco, any server); note that `cargo add loco-ui` works only after the publish and
  show the git form until then. Fix the stale `pages.yml` mention at `README.md:524` and
  `BLOCKED.md:37`.
  Done: five badges (crates.io and docs.rs show "not found" until the publish). `## Install`
  follows the three opening paragraphs rather than the demo link line, so the pitch still
  comes first: the git dependency, then one paragraph each for Axum, Loco and any server
  with the `cargo add` form "after the publish". Both stale `pages.yml` mentions now point
  at the `pages` job in `rust.yml`.
- [x] CHANGELOG: rewrite `[0.1.0]` as "unpublished prototype" and move every Unreleased
  item into `[0.2.0] - unreleased`, since the API described under 0.1.0 no longer exists.
  Decision recorded: first publish is 0.2.0.
  Done: `[0.1.0] - 2026-09-23 (unpublished prototype)` is one paragraph. The old Unreleased
  items sit under `[0.2.0] - unreleased` in milestone groups (after M36, M36, M35, M33, M32,
  M14 to M16), wording unchanged. `[Unreleased]` stays on top, holding M37 and later
  milestones, all bound for 0.2.0. Versions are still 0.1.0 in the manifests: the bump is
  the release step's (M44 `release` skill). After the merges, M37 to M46 moved under
  `[0.2.0]` as well, one block per milestone below a "Breaking changes in 0.2.0" list, and
  `[Unreleased]` is empty.

Key files: both `lib.rs:50`, three `Cargo.toml`, `.github/workflows/rust.yml`, README,
CHANGELOG. Verify: new CI jobs green locally (`cargo +nightly doc` with the flag,
`cargo package`), `scripts/verify.sh`. Parallel: yes with everything (touches only
lib.rs line 50 and manifests).



## M38 · One variant system: typed Size, Tone, Variant, Radius; loud modifier misfires

Goal: every builder speaks the same vocabulary, typed, listable in `PROPS`, and a wrong
call fails in a test instead of silently rendering.

Decisions (to confirm with the owner, defaults chosen):
- **Enums, not typestate.** `enum Size { S1, S2, S3 }` (`Size::ONE`.. with `From<u8>`
  saturating), `enum Tone { Neutral, Brand, Ok, Warn, Danger, Info }`,
  `enum Variant { Solid, Soft, Surface, Outline, Ghost }`, `enum Radius { None, Small,
  Medium, Large, Full }` in a new `loco-ui/src/variant.rs`, re-exported from the prelude.
  The switch setters stay as sugar (`.primary()` = `.tone(Tone::Brand).variant(Solid)`,
  `.danger()` = `.tone(Danger)`, `.ghost()` = `.variant(Ghost)`), so tone and variant
  compose: `Button("Delete") danger ghost` works. In `lui!` an enum prop is written
  `size=2`, `tone="danger"` or `tone=(Tone::Danger)`: the macro passes a literal int
  through `From<u8>`, a string literal through `FromStr` at compile time (macro change:
  a `PropKind::Choice` with its variant list).
- **Modifier misfires: runtime `debug_assert!` plus a test, not typestate.** Typestate
  (`Form<HasField>`) would make `lui!` expansion and the `let mut k = ..` loop pattern
  impossible and double every builder type. Instead each adder records `last: Last::{None,
  Field, Group, Separator, Column, Keep, ..}` and each modifier `debug_assert!`s the kinds
  it applies to, naming the builder and the method; release builds keep today's silent
  behaviour. `Prop` gets `applies_to: &'static [&'static str]` so the props table and the
  spec say it, and `props_follow_the_conventions` checks that every Modifier lists at
  least one item kind.

- [x] `variant.rs` with the four enums, `Display` (the class suffix), `FromStr`, `From<u8>`
  for `Size`, and `PropKind::Choice { of: &'static [&'static str] }` in `props.rs`;
  `spec write` emits the choices; the demo props table shows them as a `<select>` in the
  playground (`demo/src/playground.rs` already turns props into a form).
  Done: `loco-ui/src/variant.rs` holds `Size` (`S1`..`S3`, `Size::ONE`..), `Tone`, `Variant`
  and `Radius`, each with `ALL`, `NAMES`, `as_str`, a `const fn parse`, `Display` and
  `FromStr` (error `UnknownChoice`), in the prelude. The enums are written out by hand
  rather than with a `macro_rules!`, which the conventions keep to `html!` and `lui!`.
  `PropKind::Choice { of }` prints as `choice`; the spec JSON adds `"choices"`, the props
  table lists the names under the kind, and the playground's control for a choice is a
  small `ui.select` with the default first. `lui!` needed one rule: a string literal given
  to an attribute named `size`, `tone`, `variant` or `radius` becomes a `const` that
  matches `Type::parse("..")` and panics otherwise, so a bad name is a compile error at the
  literal (pinned in `loco-ui-macros/tests/ui/unknown_choice.rs`). A number passes through
  `impl Into<Size>` and `(expr)` as before, so neither needed a change. Tests in
  `loco-ui/tests/lui.rs` (`choices_take_a_number_a_name_or_an_expression`).
- [x] Button, LinkButton, Badge, Alert, Avatar, Dialog, Card, Tabs, Input, Select,
  ToggleGroup, Progress, Flash, Toast, Stat: `.size(Size)`, `.tone(Tone)`,
  `.variant(Variant)`, `.radius(Radius)` where the reference library has them (Radix
  Themes: Button/Badge/Card/TextField/Select/Tabs/Dialog/Callout/Avatar/Progress). CSS:
  one `[data-size]`/`[data-tone]`/`[data-variant]`/`[data-radius]` contract **in addition
  to** the classes, written in the component's own CSS from tokens (M39 provides
  `--lui-size-{1,2,3}-h`, `--lui-radius-{none,1,2,3,full}`, `--lui-info-*`). Until M39
  merges, use the existing tokens and literal rems, then rebase.
  Deprecated numeric `.size(u8)` keeps working through `From<u8>`.
  Done: `.size(impl Into<Size>)` on Button, Badge, Alert, Card, Tabs, Input, Select,
  ToggleGroup and Progress; `.tone(Tone)` on Button, Badge, Alert, Avatar and Progress;
  `.variant(Variant)` on Button, Badge, Alert, Avatar, Card, Input, Select, Progress and
  Flash; `.radius(Radius)` on Button, Badge, Avatar, ToggleGroup and Progress, each a
  `PropKind::Choice` in `PROPS` with the component's own default. A value that is not the
  default is written on the root as `data-size`/`data-tone`/`data-variant`/`data-radius`
  beside the classes, and each component's CSS styles it from existing tokens (`--lui-brand-*`,
  `--lui-gray-*`, `color-mix` of `--lui-ok`/`--lui-warn`/`--lui-danger`, the control
  heights); `data-radius` on Button, Badge and Avatar is one shared rule set in
  `variant::CSS`, ToggleGroup and Progress map it to their own custom property. Button's
  switches are sugar that composes: `.primary()` is brand solid, `.danger()` a tone (solid
  unless a variant is given), `.ghost()`/`.soft()`/`.surface()` variants (soft and surface
  brand unless toned), so `Button("Delete") danger ghost` is a red ghost button; the five
  old looks keep their class. Info is the brand scale until M39 (FINDINGS). Kept different:
  Dialog and Avatar keep `.size(u8)` (Radix gives them four and five sizes; `Size` has
  three), so Dialog gains nothing and Avatar gains tone, variant and radius. Toast and Stat
  gain nothing: their references (Sonner, Tremor) have no such props, and a toast's tone is
  each message's level. Alert, Avatar, Card, Input, Select and Progress draw the variants
  Radix lacks for them as their default. Demo: `/button` has a row of composed buttons and
  badges, `/feedback` a neutral surface alert of size 1, and the playground offers the
  choices on Button, Badge, Alert, Avatar and Progress. `table.rs` changed in one test line
  only (a small button now carries `data-size="1"`).
- [x] `data-state` contract: open/closed, checked, selected, disabled, invalid, busy,
  current, sorted as `data-state` / `data-disabled` / `data-invalid` on the root and the
  part they describe (Radix/Base UI convention); documented in `docs/api.md` as the
  styling API an app may rely on; a test greps each component's CSS for the attribute it
  sets so class and attribute never drift.
  Done: Tabs (`data-state=active|inactive` on trigger and panel, `data-orientation`),
  Accordion (`data-state=open|closed` on item, trigger and body), Button (`data-state=on|off`
  beside `aria-pressed`, `data-disabled` when disabled or busy) and menu items
  (`data-disabled`); their CSS now selects the attributes (Button's pressed and disabled
  rules, the menu's disabled item, vertical tabs). `docs/api.md` "State attributes" lists
  them with the ARIA attributes that already carry state (`aria-busy`, `aria-current`,
  `aria-invalid`, `aria-sort`). `state_attributes_are_styled_where_they_are_set` fails when a
  file sets `data-state`/`data-disabled`/`data-invalid`/`data-orientation` without selecting
  it in its own CSS. Kept different: no `data-state` on Dialog, Drawer, Popover or
  `<details>`: the browser opens them without script, so a server-written state would lie;
  the docs point to `[open]` and `:popover-open`. `data-invalid` waits for M40c's controls.
- [x] Controls: `.disabled()` and `.readonly()` on Input/Field, Select, Combobox, Range,
  Color, Counter, DatePicker, ToggleGroup option, RadioGroup option, SelectOption; a
  disabled form field renders `disabled` plus `aria-disabled`, and `Form` skips its value
  on `values()` only when readonly (a readonly value still posts). `Input::number(min,
  max)` takes `impl Into<Option<f64>>` for each bound and `step(f64)`; Range/Meter/Counter
  values become `f64` with `{}` formatting that drops `.0`. Add `tel`, `url`, `month`,
  `week` kinds, `.autocomplete` per Form adder, `.optional()` marker (text "optional" via
  `Text::Optional`).
  Done: Input gains `.disabled()`, `.readonly()`, `.optional()`, `.tel()`, `.url()`,
  `.month()`, `.week()`, `.width(..)`; `Bound` (from f64, i16, i32, u32, i64, `Option<f64>`)
  for `number(min, max)`, `step(impl Into<f64>)`, values written with `{}`. A disabled field
  is `disabled` + `aria-disabled="true"`; readonly is `readonly` on text-like controls, and a
  disabled control plus a hidden input for a checkbox, radio, select, range or colour (HTML
  has no readonly there). Select, Combobox, Range, Color, Counter, DatePicker, Number and
  Rating take both switches; ToggleGroup, RadioGroup and CheckboxGroup options and
  `SelectOption` take `.disabled()`. Form: `.disabled()`, `.readonly()`, `.autocomplete(..)`
  and `.optional()` modify the field added last, and `values()` skips a readonly field.
  Range, Meter and Counter hold `f64`; Counter keeps its `op` protocol (`inc`, `dec`, `set`,
  `reset`) and its markup, its number field is still `Input`. Kept different: a disabled
  DatePicker shows its date on a disabled button with no calendar (a calendar of disabled
  radios would read as a choice); `month` and `week` are plain text boxes in Firefox and
  Safari (FINDINGS).
- [x] Fix `Input::hide_label` (`input.rs:678-682`): render help/count/error after the
  bare control (visually-hidden label only), so `aria-describedby` points at real
  elements; a unit test asserts every id in `aria-describedby` exists in the output.
  Fix `.multiple()` then `.file()` losing `multiple` (`input.rs:393-421`): `file` keeps the
  flag. Textarea and select honour `autocomplete`, `form`, `inputmode`, `autofocus`,
  `class` (`input.rs:686-692`).
  Done: `hide_label` returns the control followed by help, count and error;
  `assert_described_ids_exist` (input.rs tests) checks every `aria-describedby` id on text,
  textarea, select, checkbox, radio and number shapes, and the rating, tag input and
  checkbox group tests reuse it. `file()` keeps an earlier `.multiple()`; textarea and select
  write `autocomplete`, `form`, `inputmode`, `autofocus` and `class`.
- [x] Ids: `slug()` keeps Unicode letters and digits (`char::is_alphanumeric`), lowercases
  with `to_lowercase`, strips combining marks is out of scope; derived ids for Dialog,
  Menu, Drawer, Tooltip, Palette get a `lui-` prefix (**Breaking** for deep links
  `?dialog=confirm`: `UiState` reads both for one release); a form control's id is
  `f-<slug(name)>` so `user[email]` is `f-user-email`. Test: `slug("Configuración") ==
  "configuración"`, two CJK labels differ.
  Partly done (M38b): `slug` is Unicode-aware and idempotent (doctests for the Spanish and
  CJK cases); Dialog, Drawer, Menu, Tooltip and Palette ids are `lui-dialog-<slug>` and so
  on; `UiState::dialog_is` opens a dialog from the old unprefixed `?dialog=` for one release
  (tested). Conformance bugs fixed: `<a>` inside `<summary>` (Tabs and Accordion rebuilt as
  links and panels) and the settings block's two forms to one action (the demo gives each an
  `.id(..)`; `docs/api.md` Ids says two forms to one action need one).
  Left: the `f-<slug(name)>` control id. M40c did not take it: `control_id` in `input.rs` still
  writes `f-<name>`, so `user[email]` is `f-user[email]`.
  Done (2026-10-15): `crate::field_id(name)` is `f-` plus `slug(name)` without trailing
  dashes, and every derived control id goes through it (Input, Select, Range, Color, Rating,
  TagInput, CheckboxGroup, DatePicker, the error summary and Form's summary links), so
  `user[email]` is `f-user-email` and `tags[]` is `f-tags` (unit test in `input.rs`).
  Kept different: the slug lowercases, so `firstName` is `f-firstname`; `.id(..)` keeps
  any spelling.
- [x] Modifier misfires loud: `Last` enum on Form, Menu, ContextMenu, Table, Kanban,
  Sortable, Palette, Sidebar, AppShell, Tabs, Accordion; `debug_assert!` with the message
  `Form::required() applies to a field, but the last item was a group`; a `#[should_panic]`
  test per builder in debug. `Form::group("x").required()` and
  `Table::column(..).keep(..).numeric()` are the pinned cases.
  Partly done (M38b): `Prop::applies_to(&[..])` names the adders a modifier may follow and
  `props::check_last` panics in debug with ``Menu::danger() applies to a link, an action or a
  submenu, but the last item was a separator``; on Menu, ContextMenu, Kanban, Sortable,
  Palette, Sidebar, AppShell, Tabs, Accordion, Avatars, Upload and Wizard, a
  `#[should_panic]` test each in `props::misfires`, and props rule 8 fails on a modifier
  without `applies_to`. The spec JSON and the demo's props tables show it. Kept different:
  the item kind is the adder's name, not a `Last` enum, so `PROPS` is the one source. Left:
  Form (M40c) and Table (M41), listed in `MODIFIERS_UNCHECKED` with ToggleGroup.
  Form half done in M40c: `enum Last { Nothing, Field, Hidden, Body, Group }` on Form; every
  field modifier goes through `last(method, hidden_ok, ..)`, whose `debug_assert!` says
  "Form::required() applies to a field, but the last item was Group" (the variant's name),
  and `.description()` asserts a group; three `#[should_panic]` tests. RadioGroup,
  CheckboxGroup and ToggleGroup option modifiers assert an option exists. `Prop` gained
  `applies_to` (default `&[]`); Form's modifiers say `applies_to(FIELD)`. The other builders
  are M38b's.
  Left: Table (`Table::last` changes the last column without a check, so
  `.column(..).keep(..).numeric()` still passes silently), and `form` and `toggle_group`
  still sit in `MODIFIERS_UNCHECKED`, so props rule 8 skips their `applies_to`.
  Done (2026-10-15): Table records the item setter called last (`column`, `keep`,
  `filter_select`, `footer`) and its six column modifiers say `applies_to(&["column"])` and
  go through `check_last`, so `.column(..).keep(..).numeric()` panics in debug with
  "Table::numeric() applies to a column, but the last item was a keep" (and changes nothing
  in release); ToggleGroup's `.icon()` and `.disabled()` do the same for `option`. Both
  pinned in `props::misfires` and out of `MODIFIERS_UNCHECKED`. Kept different: `form` stays
  listed, with the reason that its modifiers follow an item kind (field, hidden, group)
  rather than one of its twenty adders, and its own `Form::last` already asserts them.
- [x] Shared vocabulary cleanups: `ui.badge(impl Display)`; `id: &'a str` everywhere
  (Dialog, Drawer, Menu lose their `to_string`); Calendar `today/min/max/value: &'a str`;
  `Button::style` stays `Into<String>` but every other text setter becomes
  `impl Into<Cow<'a, str>>` **only if** a 30-minute spike shows `lui!` and `PROPS` arg
  strings survive it; otherwise record the decision in `docs/api.md` and keep `&'a str`.
  Add `Button::large()`, `.leading(Glyph)`/`.trailing(Glyph)`, `.block()`; `Glyph::Svg(Markup)`
  so an app's icon set works everywhere `.icon(..)` is accepted.
  Done (M38b, M40c): `ui.badge(impl Display)`; Dialog, Drawer and Menu hold `id: &'a str`,
  and so does the component template; `Button::large()`, `.block()`, `.leading(..)`,
  `.trailing(..)`; `Glyph::Svg(&Markup)` (borrowed so a `Glyph` stays `Copy`). The `Cow`
  spike on `Dialog::title` compiled and `lui!` was unaffected, but `PROPS` then lists two
  spellings of one argument and every builder would have to move at once: text stays
  `&'a str`, recorded in `docs/api.md` ("Text arguments borrow"). Calendar's `today`,
  `min`, `max` and `value` are `Option<Date>` parsed from `&str` setters, so it keeps no
  owned text.
- [x] Dialog, Menu, Tooltip, Drawer accept a styled trigger: `.trigger(Button)` (takes the
  builder, forces `command`/`popovertarget`) and `.no_trigger()` for a dialog opened by a
  link elsewhere. Dialog root gets the `lui-dialog` class (convention 4).
  Done: `.trigger(Button)` on all four; the component sets `command="show-modal"` (or a link
  to `#id` with `role="button"` and the part class without invoker commands), the menu its
  `popovertarget` (and copies the button's classes onto the `<summary>` without popover), the
  tooltip `aria-describedby` as an attribute. `.no_trigger()` on Dialog and Drawer; a tooltip
  always has a trigger and a menu without one is a submenu. The dialog's root was already a
  `div.lui-dialog`. Demo: `/dialog` opens with a red ghost button with a trash icon,
  `/popover`'s second menu with an icon button.
- [x] Remove the ~25 `#[deprecated]` shims and the bare `q/sort/dir/page/cols` table keys
  (unpublished crate; **Breaking**, listed in CHANGELOG), and the legacy
  `TableOptions`/`table_with` path (`table.rs:658-728`) once M41 lands or in M41.
  Partly done (M38b): every shim outside the control files is gone (`wizard::Posted`,
  `Text::OneMatch` and the old setters on twelve builders), callers and the Spanish strings
  updated. Left: the shims in `date_picker.rs`, `calendar.rs`, `combobox.rs`, `select.rs`,
  `toggle_group.rs` (M40c owns those files) and the table keys and `TableOptions` (M41).
  M40c removed the Calendar and DatePicker aliases, and M41 the table keys and
  `TableOptions`. Left: `Combobox::multi`, `ToggleGroup::item` and `::multi`,
  `Select::content` (`layout::layout_with` is deleted).
  Done (2026-10-15): those four are removed too; no `#[deprecated]` item is left in the
  crate, and CHANGELOG's breaking list names each with its replacement.
- [x] Docs: `docs/api.md` "Variants" section with the four enums and a table of which
  builder takes which; `docs/ergonomics.md` trimmed to the current API (move the M17 history
  under a `<details>` or delete it); demo `/button`, `/badge`, `/alert`, `/inputs` snippets
  show tone+variant composition; README matrix regenerated.
  Done: `docs/api.md` has Variants (the four enums, their attributes, which builder takes
  which, the switches as shorthand, a doctest), State attributes, the new Ids rules and the
  `&'a str` decision; `docs/ergonomics.md` opens on the current API and M28, with the M17
  audit and M18 under a `<details>` "History". `/button` shows composed tone and variant
  plus large, block, leading and trailing; `/feedback` (where alerts live) a neutral surface
  alert; `/inputs` a small soft select; there is no `/badge` or `/alert` page, badges sit on
  `/button`. README matrix regenerated with `spec write`.

Key files: new `variant.rs`, `props.rs`, `loco-ui-macros/src/lib.rs` (Choice literal),
every builder listed, `input.rs`, `lib.rs` (`slug`, tests), `docs/api.md`.
Verify: `cargo test --workspace`, `props_follow_the_conventions`, the new
describedby test, `scripts/verify.sh`, `scripts/look.sh --only button --only inputs`
(look, then `rm -rf target/look`).
Parallel: **merge order 2** (right after M37). It touches most builder files, so M40's
new components should be written against the enums from the start (M40 agents read
`variant.rs` from this branch; cherry-pick the first box's commit into their worktrees).
Conflicts with M41 (table.rs) and M42 (input.rs is not in M42; fine).



## M39 · CSS that an app can own: layers, light-dark, tokens, subsets, modes

Goal: the stylesheet behaves like a library's (overridable, cacheable, partial) and the
theme covers type, motion, depth, density, RTL and forced colours.

- [x] `@layer lui.reset, lui.tokens, lui.components, lui.blocks;` wrapping the four parts
  of `stylesheet()` (`lib.rs:234-245`); app CSS (`Look.css`) is emitted unlayered after
  it, so it always wins. `minify_css` keeps `@layer` intact (test). Document in
  `docs/theming.md`: "your CSS wins without `!important`".
  Done: `LAYERS` declares five layers, a fifth `lui.modes` last so forced colours and print beat a component; `stylesheet()` wraps reset, tokens, components, blocks and modes; `Look::css`/`Page::css` stay unlayered after it. Tests: `the_stylesheet_is_layered`, the minify test keeps `@layer`. `docs/theming.md` opens with it.
- [x] `light-dark()`: `Tokens::css()` emits `color-scheme: light dark` and one
  `--lui-x: light-dark(<light>, <dark>)` per role instead of a duplicated dark block;
  `data-theme="light|dark"` sets `color-scheme` only. Baseline 2024, so unconditional;
  the `Cap::LightDark` beacon is not needed (FINDINGS note). Size test: stylesheet shrinks
  (assert the budget, record before/after in FINDINGS).
  Done: `Tokens::css()` puts one declaration per token on `:root` (`light-dark()` only where the schemes differ), `data-theme` sets `color-scheme`. Shadows keep the light geometry in both schemes, colours in `light-dark()`. 117 240 to 111 358 bytes; budget now 112 KB. FINDINGS M39 has the table, the Chrome < 123 fallback and Blitz always resolving the light side.
- [x] Move demo-only CSS out: `.lui-site*`, `.lui-props*`, `.lui-index*`, `.lui-snippet`,
  `.lui-hl-*`, `.lui-theme-builder`, `.lui-layout-tile` (`layout.rs:709-837`) into
  `demo/src/site.rs` as `pub const CSS`, applied through `Look.css`. The default header
  text (`layout.rs:601-608`) becomes `Page::header` with no default header at all (the
  demo sets its own). Global bare-element rules (`main`, `p`, `li`, `h1-h3`, `a`, `code`,
  `table` at `layout.rs:652-702`, bare `button` at `button.rs:609`) move under
  `.lui-prose` (M40's Prose component) or into the `lui.reset` layer as a minimal
  normalisation. **Breaking** (apps that relied on styled bare `<table>`); test:
  `stylesheet()` contains no `.lui-site`.
  Done: the demo's rules and header are `demo/src/site.rs` `CSS` and `LOOK`, layered on in `router()`; `layout::header()` is gone and a page has no header unless `Look`/`Page::header` gives one. Bare-element rules are `layout::RESET` in `lui.reset` (M40a's `.lui-prose` can take `h1-h3`, `p`, `li`, `a`, `code`, `table` from there). Kept: the bare `button` rules in `button.rs` (still there after the sweep, `button, .lui-button`). Test: the stylesheet contains no `.lui-site`.
- [x] Tokens that exist: `Tokens` gains `font: Fonts { sans, mono, serif }`,
  `type_scale` (`--lui-text-1..9` Radix ramp), `size` (`--lui-size-1..3` control heights),
  `radius` becomes a `Radius` ramp (`--lui-radius-{none,1,2,3,full}` with a factor),
  `shadow: Depth` (the `DEPTH_*` consts become fields), `motion: Motion { fast, base,
  slow, ease }`, `z: ZIndex { sticky, drawer, dialog, popover, toast, tooltip }`,
  `density: Density { Compact, Comfortable }` (scales `--lui-space-*` and control heights
  by 0.85/1). The 142 literal `font-size`s become `var(--lui-text-n)`; the z-index
  literals become tokens; a `no_literal_font_size_or_z_outside_tokens` test joins
  `no_colour_literal_outside_tokens`. `--lui-info-*` role joins the palette (M38 needs it).
  Done: `Fonts`, `TypeScale`, `Sizes`, `Radius` (with `Radius::new`), `Depth`, `Motion`, `ZIndex`, `Density` and the `info`/`on_info` roles are `Tokens` fields and the `no_literal_font_size_or_z_outside_tokens` test exists. The sweep is done too: every literal `font-size` in component CSS is the nearest `--lui-text-n` (13px to step 2, 11px and 10px to step 1, 30px to step 7) and the dialog, drawer, popover, breadcrumbs, toast, tooltip and sidebar z-indexes are `--lui-z-*`; `PENDING_SWEEP` is gone.
- [x] `Tokens` owns `Cow<'static, str>` for every value so a per-tenant palette from a
  database is a `Tokens` value, not a leak; `Tokens::DEFAULT` stays `const` via `Cow::Borrowed`.
  `Look` keeps `&'static` (it is an app-level static) but gains `Look::with_tokens(Tokens)`
  for the per-request case via `Ui::tokens(..)`.
  Done: every value is `Cow<'static, str>`, `Tokens::DEFAULT` is a `const` of `Cow::Borrowed`. `Look::with_tokens` became `Ui::tokens(Tokens)` (per request, over the look's).
- [x] Per-page subset and cacheable sheet: `stylesheet_for(&[Component::Button, ..])`
  (a `Component` enum generated from `COMPONENT_CSS` order) and `Page::subset()` that
  records which builders rendered (each `Render` impl marks a thread-local or a `Cell` in
  `Ui`; pick the `Cell<u64>` bitset on `Ui` since builders hold `&Ui`), emitting only
  their CSS plus layout. Plus `/lui.css` route (axum feature; `loco::Initializer` mounts
  it) serving the full sheet with `ETag` + `immutable` and `Page::linked_stylesheet()`
  switching the inline `<style>` to a `<link>`; `enhance::csp` then drops
  `'unsafe-inline'` for `style-src` and offers `csp_hash()` (sha256 of the inline sheet)
  for the inline mode. Bench: `cargo bench -p loco-ui` stylesheet/layout before and after,
  recorded in FINDINGS (the `bench` skill).
  Done: `Component` (55 variants plus `Blocks`, `ALL`, `BASE`), `stylesheet_for` (cached per set), `Page::subset(&[..])`, `/lui.css` in `enhance::router()` with ETag, 304 and `immutable`, `Page::linked_stylesheet()`, `enhance::csp_hash` and `Page::style_hashes`; a linked page's CSP is `style-src 'self' <hashes>; style-src-attr 'unsafe-inline'`. Kept different: `Page::subset` takes an explicit list instead of recording renders (a mark in every `Render` impl would touch all 55 files under other milestones; FINDINGS). Bench in FINDINGS: stylesheet 1.52 to 0.83 ns, layout 30.0 to 20.0 µs.
- [x] Modes: `@media (forced-colors: active)` rules for checkbox, radio, switch, range
  thumb, progress, badge borders (everything drawn with `appearance: none`);
  `@media (prefers-contrast: more)` thickens borders and focus rings;
  `@media print` hides drawer, toasts, sidebar nav, palette, and unsticks the table
  header; a demo page `/modes` shows the component stage under each via `?forced=1`
  (emulated by a class, since media cannot be forced server-side) and `look.sh --tag modes`
  screenshots it.
  Done: `layout::MODES` (the `lui.modes` layer) with forced-colours rules for checkbox, radio, switch, range, progress, meter, stat progress and badges, `prefers-contrast: more`, and print; `.lui-forced`/`.lui-contrast` emulate them; `/modes` (in `PATHS` as `/modes?forced=1`). Not run here: `look.sh --tag modes` (slow checks are the merger's/CI's).
- [x] RTL: every physical `left/right/margin-left/padding-right/text-align: left/border-left`
  (≈53) becomes its logical twin; `Strings` gets `dir()`; `<html dir>` set from it;
  a `dir="rtl"` demo (`?dir=rtl` query handled by `Ui`, or an Arabic strings table in the
  demo with three strings translated) and a Blitz shot; a test greps component CSS for
  physical properties (allow-list: `translate`, transforms, `inset` shorthand).
  Partly done: `layout.rs` uses logical properties (`text-align: start`, `margin-inline-*`), and `no_physical_property_in_component_css` exists and the sweep is done: component CSS uses `inset-inline-*`, `margin-inline-*`, `padding-inline-*`, `border-inline-*`, `text-align: start/end` and `float: inline-start`; the three transform-centred parts (tooltip, switch thumb, toggle-group thumb) get a `:dir(rtl)` mirror of their `translate`, and the drawer grabber centres with `inset-inline: 0; margin-inline: auto`; `PENDING_SWEEP` is gone. M45 added `Strings::dir()`, `<html dir>`, `?dir=rtl` and an Arabic table (`pages_run_right_to_left`).
  Left: a Blitz shot of a right-to-left page; `tests/shots/` has none.
  Done (2026-10-15): `a_form_runs_right_to_left` in `loco-ui-test` renders `/form?dir=rtl`, checks `<html dir="rtl">` and that a radio sits at the form's right edge, and writes `tests/shots/form-rtl.png` (the site sidebar on the right, the text right-aligned). Blitz follows `direction` for block and inline layout, so no FINDINGS gap.
- [x] Skip link: `layout::page` emits `<a class="lui-skip" href="#main">Skip to content</a>`
  (`Text::SkipToContent`) as the first child of `<body>`, visible on focus; `<main id="main"
  tabindex="-1">`; AppShell gets the same. The enhancement script, after a swap, moves
  focus to the swapped root (or `h1`) and announces `document.title` through a
  `role=status` live region it owns (`enhance.rs:135-156`); `browser-check.mjs` asserts
  the announcement.
  Done: `a.lui-skip href=#main` (`Text::SkipToContent`, Spanish in the demo) first in `<body>`, `<main id="main" tabindex="-1">`; the app shell renders inside that `main`, so it shares the link. The script moves a lost focus to the new root's `h1` or the root and announces `document.title` in its own `role=status` region; `browser-check.mjs` asserts both (run: OK).
- [x] `docs/theming.md` rewritten around the new `Tokens` (every field, every `--lui-*`),
  `/theme` builder edits density, radius ramp and fonts and shows the live tokens table
  with swatches; CHANGELOG, FINDINGS (size table), README "What a page weighs" updated.
  Done: theming.md covers the layers, `light-dark()`, every `Tokens` field and `--lui-*` token, the linked sheet and CSP, subsets, modes and the skip link. `/theme` edits brand, gray, radius, ramp factor, density and font, and lists every colour role with light and dark swatches. CHANGELOG, FINDINGS and README "What a page weighs" updated.

Key files: `layout.rs` (owned), `lib.rs` `stylesheet*`, `enhance.rs` (csp + focus),
`ui.rs` (`Page` setters), every component's `CSS` const (mechanical token replacement).
Verify: `cargo test --workspace`, `stylesheet_stays_under_its_budget`, new lint tests,
`node scripts/browser-check.mjs` (axe both themes, 320px), `scripts/look.sh` (every page,
both themes; delete after), `cargo bench -p loco-ui` numbers in FINDINGS.
Parallel: yes, but the mechanical `font-size`/physical-property replacement across every
`CSS` const conflicts with every other branch's CSS edits. Mitigation: M39 does the
mechanical sweep LAST, as a single commit right before its merge, after M38 and M40 are
merged; everything before that stays in `layout.rs`, `lib.rs`, `ui.rs`, `enhance.rs`.



## M40 · The missing HTML/CSS-only components (4 parallel agents by group)

Goal: close the catalogue gaps that need no script, each by the nine conventions, each
copying one named reference (Radix Themes by default), each with `PROPS`, `lui!` twin,
spec entry, demo route + `PATHS` + `SOURCES` marker + `site.rs` `COMPONENTS` entry,
i18n keys, container queries, Blitz shot, README matrix.

Each box = one file `loco-ui/src/<name>.rs`, one `pub mod`, one `COMPONENT_CSS` line, one
`props::COMPONENTS` entry, one `SPECS` entry. Agents append at the end of each list.

**M40a · Typography and layout** (demo group `primitives.rs`)
- [x] `ui.heading(text)`: `size(Size1..9)`, `.as_h(1..6)`, `.weight()`, `.trim()`
  (Radix Heading). `ui.text(text)`: size, weight, `.muted()`, `.as_p()/.as_span()`,
  `.truncate()`, `.color(Tone)`. `ui.link(text, href)`: `.external()` (rel + icon),
  `.muted()`, `.underline(Always|Hover|None)`. `ui.kbd("⌘K")`, `ui.code("x")` (inline),
  `ui.code_block(text).lang("rust")`: plain `<pre><code>` (the library stays
  dependency-free; the demo keeps syntect), `.copy()` renders a `data-lui="copy"` button
  that only enhance.rs shows and wires, absent without script: "Fallback: select
  the text"). `ui.blockquote(markup).cite(..)`. `ui.prose(markup)`: the former global
  element styles, scoped (M39 moves them; coordinate: M40a creates `.lui-prose` CSS, M39
  deletes the globals).
  Done: heading.rs, text.rs, link.rs, kbd.rs, code.rs (Code and CodeBlock), blockquote.rs and
  prose.rs, demo pages `/typography`, `/code-block`, `/prose`. Kept different: sizes 1–9 are
  a `u8` (like Avatar), `Text::tone(..)` not `.color(..)` (every component says tone),
  `.as_div()` not `.as_span()` (span is the default), `ui.text(..)` takes an `i18n::Text` key
  or a `&str` through `text::TextArg`, the markup goes in `.body(..)` and not the call,
  `CodeBlock::language(..)` (a `lang` setter would read as the HTML attribute), Blockquote
  `.caption(..)` for the `<cite>` and `.cite(url)` for the attribute. The copy button is a
  ghost Button with `command="--copy"`, hidden until enhance.rs shows it (script budget
  raised to 14.5 KB served). Link underlines always by default (axe link-in-text-block).
  The globals that `.lui-prose` now scopes are listed in FINDINGS for M39 to delete.
- [x] `ui.container(markup).size(1..4)`, `ui.section(markup)`, `ui.inset(markup)`,
  `ui.aspect_ratio(markup).ratio(16, 9)`, `ui.scroll_area(markup).height(..)` (CSS
  `overflow: auto` + `scrollbar-gutter`, `scroll-state()` sticky shadow where supported),
  `ui.center(markup)`, `ui.spacer()`. Stack/Cluster gain `.align()`, `.justify()`,
  `.wrap()`, `.padding()`.
  Done: container.rs, section.rs, inset.rs, aspect_ratio.rs, scroll_area.rs, center.rs,
  spacer.rs, demo pages `/container` and `/scroll-area`; `variant::Align`, `Justify`. Kept
  different: `ui.scroll_area(label)` takes its name (a focusable region needs one), Cluster
  has `.nowrap()` (it wraps already), padding is the shared `lui-pad-N` steps beside
  `lui-gap-N`, the scroll shadows are `@container scroll-state(..)` (Chrome only).
- [x] `ui.spinner().size().label(..)` (extracted from Button's spinner, Button reuses it),
  `ui.indicator(count|dot)` (notification badge on a wrapped child).
  Done: spinner.rs (role=status, `Text::Loading`; Button's busy ring is
  `Spinner::decoration()`, and Spinner is in `Component::BASE`), indicator.rs
  (`ui.indicator(count)` with `.dot()`, `.max(n)`, `.tone(..)`, `.label(..)`; the badge is
  `ui.badge` solid and full, with no z-index for Blitz), demo page `/spinner`.

**M40b · Navigation** (demo group `navigation.rs`)
- [x] `ui.pagination(href)`: numbered pages with ellipsis, prev/next, `.page()` read from
  `?page=` (or `<id>.page`), `.total(n)`, `.per_page()`, `.window(2)`, `aria-current`;
  `Table.paged` and `paged_table.rs` reuse it (delete their own numbering). `rel=prev/next`
  links in `<head>` via `Page::link_rel`.
  Done: `loco-ui/src/pagination.rs`, shadcn/ui Pagination. Setters `.id()` (reads
  `?page.<id>=`), `.page()`, `.total()`, `.per_page()` (10), `.window()` (1, not 2: the
  table's numbering uses 1 and the two should agree), `.param(key, value)` for pairs the
  links carry, `.first_last()`; `current()`, `pages()`, `range()`, `link(n)` and
  `link_rels(page)` (through the new `Page::link_rel`). Under 30rem only first, current and
  last stay numbered. `Table.paged` and `paged_table.rs` are untouched: M41 owns those files
  and replaces their `window()` and `ul.lui-paged-table-pages` with `ui.pagination`
  (`pagination::slots` equals `window()` at 1). Demo `/pagination`; stylesheet budget
  124 KB to 132 KB, index markup budget 200 KB to 216 KB.
- [x] `ui.steps(..)`: standalone stepper (`.step(label)`, `.done()`, `.current()`,
  `.optional()`, `.vertical()`); Wizard renders its progress through it.
  Done: `loco-ui/src/steps.rs`, Origin UI Stepper. `.step(title)` with `.done()`,
  `.current()`, `.invalid()` (not `.error()`: a setter named after a state, as Input has),
  `.optional()`, `.href()`, `.description()`; `.vertical()`. Its own container: a column
  narrow, a row from 30rem. The wizard's step list is now `ui.steps()` (classes
  `lui-steps-*`). Demo `/steps`.
- [x] `ui.timeline()`: `.event(title).when(..).description(..).icon(..).tone(..)`,
  `<ol>`, line via `::before`, container query to two-column from 30rem (Flowbite Timeline).
  Done: `loco-ui/src/timeline.rs`. Also `.datetime(iso)` for a `<time datetime>`. First
  built after the Flowbite Timeline; restyled 2026-10-15 after the Origin UI Timeline
  (Flowbite is not a listed reference): a 1rem ring per event on a 2px rail, a tone fills the
  ring or the icon, and the date stays above the title at every width, so the 30rem date
  column is gone. Demo `/timeline`.
- [x] `ui.tree()`: nested `<details>`/`<summary>` with `.node(label).link(href)` adders and
  nesting via a closure or `lui!` block; `?open=` state through `UiState` like accordion;
  current node `aria-current`; indentation via `--lui-tree-depth`.
  Done: `loco-ui/src/tree.rs`, Origin UI Tree. Nesting through `.children(|t| ..)`
  (`children=(|t| ..)` in `lui!`, since a `lui!` block cannot hold items of a builder);
  `.icon()`, `.open(bool)`, `.id()` for the `?open.<id>=` key. Folders numbered in
  pre-order; the current page's folders open by themselves. A folder that is a link keeps
  the link beside its summary (no `<a>` in `<summary>`). New `Icon::Folder`. Demo `/tree`.
- [x] `ui.collapsible(trigger, body)`: single `<details>` with the button look and
  `::details-content` animation under `@supports`; `ui.hover_card(trigger, body)`:
  `interestfor` + `popover=hint` behind a new `Cap::InterestInvokers` beacon
  (`loco-ui-caps`: `@supports selector(:interest-source)`), fallback: the same popover
  opened by click via `popovertarget`. Doc the fallback.
  Done: `loco-ui/src/collapsible.rs` (shadcn/ui Collapsible: `.open()`, `.ghost()`,
  `.name()`) and `loco-ui/src/hover_card.rs` (Radix Themes HoverCard: `.href()`, `.id()`);
  `Cap::InterestInvokers` in `loco-ui-caps`, `Button::interestfor`, `Text::MoreAbout`.
  Without interest invokers a link trigger gets a chevron button beside it (a link cannot
  target a popover); without popover the card is a `<details>`. FINDINGS M40b. Demo
  `/collapsible`, `/hover-card`.
- [x] Sidebar/NavMenu/AppShell: `.current_prefix()` so `/projects/42` marks `/projects`
  (`sidebar.rs:114`, `nav_menu.rs:143`); Breadcrumbs `.max(n)` and `.separator(Glyph)`.
  Done: `sidebar::current_href` (exact first, else the longest link the path is under at a
  `/`; `/` and links with a query match only exactly), used by all three. Breadcrumbs
  `.max(n)` (4) and `.separator(glyph)`. Demo `/sidebar/work/notes`, `/nav`.

**M40c · Inputs** (demo group `input.rs`)
- [x] `ui.checkbox_group(name, legend)`: `.option(value, label).description().disabled()`,
  `.cards()`, `.value(&[..])`, error/help, posts `name[]`; Form adder `.checkboxes(..)`.
  Done: `checkbox_group.rs`, after Radix CheckboxGroup and CheckboxCards (cards 1, 2 or 3
  across by container width). Reads `name[]` from the query (`Ui::param_values`); ids are
  `f-<name>-<i>`; the group is a fieldset described by help and error. Demo `/checkbox-group`.
  Kept different: no `required` (HTML has none for a group; the server checks).
- [x] Password reveal: `Input::password().reveal()` renders a `data-lui="reveal"` button
  with the `hidden` attribute; enhance.rs unhides it and toggles the input's `type`. An
  input type cannot change without script, so the no-script page is the same field
  without the button (same pattern as the copy button). Document in the header.
  Done: `.reveal()` on a password renders `span.lui-input-reveal[data-lui=reveal][hidden]`
  with a ghost Eye button (`Text::ShowPassword`, `aria-pressed`). The script sets
  `data-lui-js` on `<html>`, which a CSS rule uses to show it, and the click flips
  `type` and `aria-pressed`. `/field` shows it; browser-check clicks it.
- [x] `ui.number(name, label)`: `<input type=number>` with `.min/.max/.step(f64)`,
  `.prefix("$")`/`.suffix("kg")` addons (`.lui-input-group`), `.steppers()` rendering two
  buttons that post `name=value±step` through a `formaction` (no script; works) and are
  upgraded by enhance.rs to `stepUp()/stepDown()` in place. Counter becomes a thin wrapper.
  Done: `number.rs` wraps Input. The steppers are submit buttons with `name=<name>
  value=<v±step>` and `formnovalidate`, placed before the field so the pressed value is the
  first pair posted (`Posted::get` and `Ui::param` read the first), shown after it with CSS
  `order`; no `formaction`, so they reach the form's own action. The script's click handler
  calls `stepUp()`/`stepDown()` and fires `input`. `ui.number(f64)` (the formatter) is now
  `ui.format_number`. Counter keeps its `op` protocol and buttons (Blitz and browser-check
  assert them) with f64 values; it already reuses `Input::number_within`. Kept different: a
  stepper is a submit button, so Enter in an earlier field presses it (FINDINGS).
- [x] `ui.search(name, label)`: `<search>` landmark, clear via a plain `href` link
  without the param, `.results_id()` for `aria-controls`.
  Done: `search.rs`, after Radix TextField with a magnifier slot and the shadcn search
  form: `<search>` holding a GET form, the field (Input `search_box` with a leading icon),
  Search, and a ghost Clear link to the page without the query. `.keep(name)` carries other
  parameters through both; `.action(..)` sends it elsewhere. Demo `/search` in a swap root,
  so the script searches as you type.
- [x] Input group addons for every Input: `.prefix(Glyph|text)`, `.suffix(..)`,
  `.addon_button(Button)`; Select gains `required`, `help`, `disabled`, `multiple`,
  `.placeholder("Choose…")`, `.hide_label()`, disabled options; `FieldKind::Select` in
  `input.rs` delegates to `select.rs` (one implementation, **Breaking** only internally).
  Done: `.prefix(Glyph)`, `.suffix(Glyph)` and `.addon_button(Button)` in a
  `.lui-input-group` (text addons are joined to `aria-describedby`). Select gains every
  setter listed, a `value=""` placeholder option, and `Select::bare` for fields;
  `FieldKind::Select`, `Radio`, `Checkboxes`, `Range` and `Color` render through their
  components. The Form select's HTML gained the `span.lui-select` wrapper (and the rich
  trigger under `base_select`); the Blitz assertions on `select#f-…` hold.
- [x] `ui.rating(name, label).max(5).value(3)`: radios + CSS stars (Origin UI), `.readonly()`.
  Done: `rating.rs`: a fieldset of radios, each in a 2rem star label (2.75rem on touch),
  named "4 stars" (`Text::Stars`, plural), filled up to the checked one and the hovered
  one with `:has()`. `.readonly()` is `role="img"` "4 out of 5" (`Text::RatingOf`) plus a
  hidden input; `.required()`, `.disabled()`, help and error. Kept different: without
  `:has()` (Blitz) only the checked star fills.
- [x] `ui.tag_input(name, label)`: chips from `.tags(&[..])` with remove links and an add
  form, posting `tags[]`; Combobox `.multiple()` reuses its chip CSS.
  Done: `tag_input.rs`: chips with hidden `name[]` inputs and remove links (the page
  without that tag), a borderless text box also named `name[]`, and an Add button with
  `formmethod="get"`, `formaction` and `formnovalidate`. Combobox chips carry
  `lui-tag-input-chip` and lost their own chip CSS. Kept different: the add "form" is the
  surrounding form's GET round trip (a form cannot nest).
- [x] DatePicker `.range()` (two names, one calendar), Calendar `.weeks()` numbers,
  `disabled_dates` takes `&'a dyn Fn(Date) -> bool` (captures allowed), `Date::today`
  takes `Ui::today()` which the app may set (`Ui::with_today(date)`), UTC default.
  Done: `Calendar::range(end)` makes the days links: the first click sets the first day,
  a later one the last, the days between get `lui-calendar-between`. `DatePicker::range(end)`
  lays that calendar in the page (a popover would close on each page load) with both days
  as hidden inputs and a "Start date / End date" line. `.weeks()` adds a row-header column
  of `Date::iso_week()`. `disabled_dates(&'a dyn Fn(Date) -> bool)` (an `Off` wrapper keeps
  `Debug`); the deprecated `.disabled(fn)` aliases are gone. `Ui::today()` /
  `Ui::with_today(date)`; Calendar's own `.today(..)` still wins.
- [x] Form: adders `radio`, `checkboxes`, `search`, `url`, `tel`, `color`, `range`,
  `number`; `.action_secondary("Cancel", href)`, `.method_override("delete")`
  (hidden `_method`, Loco/Axum reads it via a small layer in `loco.rs`), per-field
  `.autocomplete()`, `.disabled()`, `.readonly()`, `.width(Size)`.
  Done: every adder listed, `range(min, max)` and `number(min, max)` taking numbers;
  `action_secondary` is a ghost link button beside submit; `method_override` writes
  `<input type=hidden name=_method>` and `loco::method_override(router)` reads a urlencoded
  POST's `_method` (put, patch, delete) and re-dispatches (test in `loco.rs`). `/form` has a
  Contact group with the new adders and a Cancel link.

**M40d · Feedback and overlays** (demo groups `feedback.rs`, `overlays.rs`)
- [x] `ui.banner(text)`: full-width top bar, `.tone()`, `.link(..)`, `.dismiss()` via a
  cookie-backed form (`lui-dismiss-<id>`) so it stays closed without script; AppShell
  `.banner(..)` slot.
  Done: `banner.rs`, `<aside class="lui-banner">` with `.tone()`, `.link(label, href)`,
  `.id()` and `.dismiss()`; the close button posts to `/lui/dismiss` (mounted with the
  script route), which sets `lui-dismiss-<id>` for a year and redirects back (local paths
  only); `Ui::dismissed(id)` reads it. `AppShell::banner(markup)` puts it above the bar.
  Origin UI Banner look; the text centres from 30rem. Demo `/banner` with a button that
  clears the cookie.
- [x] `ui.popover(trigger, body)`: generic non-menu popover (`popover=auto`, anchor
  positioning with `position-try` fallbacks, `.side(Top|Bottom|Start|End)`, `.align()`,
  `.arrow()`), Menu/Tooltip/HoverCard reuse its positioning CSS; Tooltip gains `.side()`
  and `.delay()`.
  Done: `popover_card.rs` (the builder is `Popover`, class `lui-popover-card`, since Menu
  owns `lui-popover`): a `popover` panel with `role=dialog`, `.side(Side)`, `.align(Align)`,
  `.arrow()`, `.id()`; without the popover attribute a `<details>`. `popover_card::area`
  is the one `position-area` table, used by Menu (logical keywords now) and Tooltip, all
  with `position-try-fallbacks: flip-block, flip-inline`. Tooltip `.side()` (`.below()`
  kept as Bottom) and `.delay(ms)`. There is no HoverCard in the library, so nothing to
  reuse there; the arrow does not follow a flip (FINDINGS). Demo `/popover-card`.
- [x] Menu: `.checkbox(label, name, checked)` and `.radio(label, name, value)` items that
  post a form on change (no script: a submit button per item; with script: auto-submit
  via enhance.rs `data-lui="autosubmit"`), `.trigger(Button)`.
  Done: `.checkbox(text, action, name)` and `.radio(text, action, name, value)` with a
  `.checked(bool)` modifier (an action is needed for the form, and `checked` follows the
  modifier rule); each item is its own `<form data-lui="autosubmit">` with an Apply button
  that `[data-lui-script]` hides; `enhance.rs` submits on change (covered in
  `browser-check.mjs`). `.trigger(Button)` is M38b's and was left to it. Demo `/popover`
  View menu, state in `?grid=`/`?density=`.
- [x] Toasts: `.position(TopEnd|BottomEnd|..)`, `.duration(ms)`, `.action(label, href)`,
  `.max(n)`; Flash: `.title()`, `.action()`; Alert: `.dismiss()` (cookie form, as banner),
  `.action(Button)`, `info` tone; Skeleton: `.circle()`, `.rect(w, h)`, `.avatar_lines(n)`;
  EmptyState: several actions; Progress: `.indeterminate()` instead of `max = 0`,
  `.size()`, `.tone()`, `.show_value()`.
  Done: Toasts `.position(Position)` (six corners and edges), `.duration(ms)`,
  `.action(label, href)` on the newest, `.max(n)`; Flash `.title()`, `.action()`; Alert
  `.info()`, `.action(Button)`, `.dismiss()` (the banner's cookie form) and `.id()`;
  Skeleton `.circle()`, `.rect(w, h)`, `.avatar_lines(n)`; EmptyState keeps every `.link`
  and `.action` (posts first, the first one primary); Progress `.indeterminate()` (max 0
  still means it) and `.show_value()`; `.size()`/`.tone()` already existed from M38. The
  percentage now prints only with `.show_value()` (breaking).
- [x] `ui.carousel()`: `scroll-snap` + `.item(markup)`, prev/next as `::scroll-button()`
  under `@supports`, else anchor links to `#item-n` targets; dots via `::scroll-marker`
  with the same fallback. Document the Chromium-only parts in FINDINGS with the spec link.
  Done: `carousel.rs`, `ui.carousel(label)` (a label for `aria-label`, so it takes one),
  `.item(markup)`, `.id()`; slides `#<id>-<n>` with `role=group` and "Slide n of m";
  `::scroll-button()`/`::scroll-marker` under `@supports`, else per-slide previous/next
  links and a dots nav. Chromium-only parts and spec link in FINDINGS. Demo `/carousel`.
- [x] Drawer `.side(Start|End|Top|Bottom)` and `.size()`; Dialog `.description()`
  (`aria-describedby`), `.footer(markup)`, `.fullscreen()`; ErrorPage for 401, 403, 422,
  503 with `Text` keys.
  Done: Drawer `.side(Side)` and `.size(1..3)` (18, 24 or 32rem through
  `--lui-drawer-size`; on a phone a side drawer stays a bottom sheet); Dialog
  `.description()` (`aria-describedby`), `.footer(markup)`, `.fullscreen()`; ErrorPage maps
  401, 403, 422 and 503 to new `Text` keys (Spanish in `demo/src/spanish.rs`). Demo
  `/dialog`, `/blocks/error?status=`.

Verify (each agent): `cargo test --workspace`, `cargo test -p loco-ui --doc`,
`cargo test -p demo pages_ship_only_the_enhancement_script`, `cargo test -p loco-ui-test`
(commit the new shot only), `scripts/look.sh --only <name>` then delete, `node
scripts/browser-check.mjs` (axe on the new routes; 320px). `cargo run -p demo -- spec
write` and commit the regenerated matrix at merge time only.
Parallel: the four agents run at once in four worktrees; they conflict only on the
append-only lists (trivial). M40c conflicts with M38 on `input.rs`/`select.rs`: M40c
starts from the M38 branch (M38's first two boxes must be committed before M40c starts;
the orchestrator sequences it: M38 box 1–2 first, then spawn M40c on top).



## M41 · Data table that competes with TanStack-table pages, without script

Goal: the table page is the one visitors compare; make its feature table win.

- [x] Multi-column sort: `?files.sort=name,-size` (comma list, `-` for descending), header
  shows the sort index badge; `t.sort()` returns `&[(key, desc)]` (**Breaking**: was one
  pair); `Table::paged_from` and the Loco `paged` helper order by every key.
  Done: the key is `?sort.<id>=name,-size` (key first, as every table key since M33), and
  `dir.<id>` is gone. A header link sorts by that column alone or flips it when it is the
  first key; a `+` link (`.lui-table-then`, "Then sort by …") adds a column as the next key;
  each sorted header shows its place (`.lui-table-sort-index`) once there are two keys, and
  `aria-sort` goes on the first only. `Table::sort()` and `TableQuery::sort()` return
  `&[(&str, bool)]`; `TableQuery::sort_by` compares key by key. `paged_from` only takes the
  total, so the Loco side is a new `loco::order_by(select, sort, |key| column)` that adds one
  `ORDER BY` per key (doctest pins the SQL). The scaffold templates did not sort yet; M43
  added it.
- [x] Per-column filters: `.column(..).filter()` renders an input in a filter row (shown via
  `<details>` "Filters"), keys `files.f.<col>`; `t.filters()` for the route; `filter_select`
  joins the row. Select-all: a checkbox that submits `all=1` for the current filter (the
  bulk form carries the query), documented as "all matching", since a client-side
  select-all needs script (enhance.rs upgrades it to tick the visible boxes).
  Done: the modifier is `.filterable()` (`.filter()` already returns the search text) and
  the key `?q.<id>.<col>=`, beside the search's `q.<id>`. A `<details class="lui-table-filters">`
  "Filters" with a count badge holds a text box per filterable column and the selects; it
  stays open while a filter is set and opens as a row of its own, so it never covers the
  table. `Table::filters()`, `TableQuery::filters()` and `matches_in(key, text)`; Clear drops
  the search and every column filter. `.bulk(..).select_all()` adds a header checkbox
  (`name=all value=1`, "Select all matching") and puts the query on the bulk form's action;
  enhance.rs ticks the page's boxes when it changes. The demo's bulk handler acts on every
  matching file with `all=1`.
- [x] `<caption>` (`.caption(text)`, visually hidden by default), `<tfoot>` via
  `.total(col, text)`/`.footer(Row)`, `.striped()`, `.density(Density)` (from M39 tokens),
  `.frozen_first()` (`position: sticky; inset-inline-start: 0`), `.group_by(col)` rendering
  group header rows, `.empty(markup)` slot, `Row::disabled()` (no checkbox), row
  `.href()` whole-row link (Radix Table doesn't; copy Tremor), row tone.
  Done: all of them, shown on the /table page (caption, totals) and on a new
  `/table/rows` page (stripes, compact, groups, row links, tones, a disabled row, a footer
  row, an empty slot), kept off /table so the page stays under its 48 KB markup budget.
  Kept different: the caption is always visually hidden (no setter to show it); `.density(..)`
  takes M39's `layout::Density` (re-exported as `table::Density`), and on a table Compact
  halves the cell padding; the row tone is three switches, `Row::ok()`, `.warn()`, `.danger()`, until M38's
  `Tone`; no `.frozen_first()` setter, since the first column has been sticky by default since
  M34, and its CSS now uses `inset-inline-start`. A row link is a stretched `<a>` in a last
  cell (`.lui-table-row-link`, `::after` over the row), so the row stays a real `<tr>` and the
  cells keep their own links and checkboxes above it. `.empty()` takes any `Render`
  (**Breaking**: it took text). Group headers do not collapse.
- [x] Column resize/reorder: declared out of scope without script; `.width(col, css)` and
  `cols` order from `?files.cols=` already reorder; FINDINGS records the decision.
  Done: FINDINGS M41 records it; the /table Features matrix lists it as out of scope.
- [x] Export: `.json()` beside `.csv()`; a `table.rs` split: move the 258-line `table_in`
  into `table/{head,body,foot,toolbar}.rs` (pure refactor, same HTML, a golden test pins
  the output of `/table` before the split).
  Done: `.json(href)` writes "Download JSON" with the current query; the demo serves
  `/table.json`. The golden test (`tables_render_their_golden_markup`, `GOLDEN=write`
  rewrites `demo/tests/golden/`) landed first and passed unchanged across the split commit.
- [x] Delete the legacy `TableOptions` + `table_with` path; delete bare query keys (if
  M38 has not); `docs/api.md` table section; `/table` demo gets a "Features" matrix
  (what works without script, what the script adds, what is out of scope) and the
  `/table/minimal` snippet stays small.
  Done: `TableOptions`, `table_with` and `PagedTableOptions` are gone (**Breaking**), and so
  are the bare `q`, `sort`, `dir`, `page`, `cols` keys and `Keys::dir`. docs/api.md has the
  new keys with a doctest and a "Data table features" table. /table ends with a 14-row
  Features matrix; /table/minimal is unchanged apart from `-size`.
  Bench (noisy machine, load ~17 from parallel worktrees): table 1 000 rows 370.6 µs before,
  391.6 then 269.8 µs after; paged table 49.1 µs before, 85.1 then 45.2 µs after. Within
  the noise; no regression shown (FINDINGS M41).

Key files: `table.rs` (owned by this agent), `paged_table.rs`, `loco.rs` (`paged_from`),
`demo/src/routes/table.rs`, `scripts/browser-check.mjs` (sort test).
Verify: golden test before refactor, `cargo test`, browser-check sort/filter, Blitz
shots of `/table`, `cargo bench -p loco-ui` (table 1 000 rows, paged) unchanged ±5%.
Parallel: yes; sole owner of `table.rs`. Conflicts with M38 only on the `TableOptions`
deletion (M41 does it; M38 leaves it).



## M42 · A docs site, not a demo

Goal: the site answers "how do I install, what does this component do, what keys work,
what can I style" without leaving it, with script off, and feeds AI tools.

- [x] Getting started: `/start`, `/start/axum`, `/start/loco`, `/start/any-server`,
  rendered from `docs/start/*.md` through a small `demo/src/docs.rs` (pulldown-cmark,
  demo-only dependency; code blocks through the existing syntect highlighter; headings get
  ids for a right-hand TOC built from the headings). The same renderer serves
  `docs/{api,theming,components,state,caps,loco,comparison,audiences}.md` at
  `/docs/<name>`; a demo test renders every `docs/*.md` and fails on a broken relative
  link (link check for free).
  Done: `demo/src/docs.rs` renders `docs::DOCS` (four `docs/start/*.md` pages written for
  this box, ten guides at `/docs/<name>`, and the changelog) with pulldown-cmark, a demo-only
  dependency. Code blocks go through `code::highlight_as` (the snippets' highlighter, now
  given a language: Rust, shell, CSS, HTML, YAML; anything else plain), Rust's hidden doctest
  lines left out. Headings get GitHub's ids (`use-with-loco`, `-1` for a repeat) so links
  written for GitHub still land; h2/h3 make the "On this page" column beside the body from
  48rem of its container, above it narrower. A link to another served file becomes its page,
  any other repository path a GitHub link. Tests: `every_doc_renders_and_its_links_resolve`
  (every `docs/*.md`, `docs/start/*.md` and the changelog: each relative link names a file
  that exists, and a `#fragment` into a Markdown file a heading it has) and
  `every_doc_is_served_or_listed_as_not` (`docs/launch-post.md` is not served: it is the
  owner's draft). `docs/start/any-server.md` and `axum.md` run as doctests (`lib.rs`).
  Kept different: the guides list adds `ergonomics` and `latency`; the sidebar gains a
  "Docs" navigation above the components'.
- [x] Per-component page sections from data: "Platform" (baselines from `spec::SPECS`,
  `needs_js`), "Accessibility", "Without script", "Fallback" (parsed from the `//!` header
  at build time, as `code.rs` reads sources), "Keyboard" (new `KEYS: &[(&str, &str)]` const
  per component, listed by `props()`, enforced by a test like `PROPS`), "Anatomy" (the
  `lui-<c>-<part>` classes scraped from the component's CSS, with the tokens each part
  reads), "When to use" (one paragraph in `site.rs` `COMPONENTS`, test: non-empty).
  Partly done (the box stays open for the `KEYS` const): `demo/src/reference.rs` puts
  "When to use" (a new `when` field: `site::COMPONENTS` is now a list of `Entry` structs,
  tested non-empty), "Platform" (each feature's Chrome/Firefox/Safari version from
  `spec::SPECS`, the `needs_js` verdict, what the layout answers to), "Accessibility",
  "Without script" (the header's "What it does not do without script" plus "Without
  script") and "Fallback" (cut from each module's `//!` header, sources included at compile
  time; `every_module_has_its_source` keeps the list whole) and "Anatomy" (each class the
  module's `CSS` styles, with the `--lui-*` tokens its rules read; a class shared between
  modules is listed under the one whose CSS styles it most) under the props. The modules
  are those of the builders the page's code calls, without the layouts and primitives it
  only uses as parts. "Keyboard" is built and renders as soon as `reference::keys` returns
  something: point it at `props()` once each component carries `KEYS` (left for the last
  commit before merge, as the box says, since other milestones were editing every
  component file).
  Done 2026-10-15: `props::Key { keys, does, script }` and a `KEYS` const beside every
  builder's `PROPS`, in `Component::keys` (so `props()`, the spec JSON and the llms files
  list it). 66 builders list keys, read from the elements each renders (`.script()` on
  what only `enhance.rs` does); the Keyboard section renders them, one `<kbd>` per key.
  `builders_with_controls_list_their_keys` (`tests/snapshots.rs`) renders each header
  example and fails when one with a control other than a plain link has none, or names a
  key outside a fixed list; `HOLDS_OTHERS` exempts Cluster, Indicator and AuthPage, whose
  controls are the parts passed in. Kept different: the box's `&[(&str, &str)]` became a
  struct to carry the script flag.
- [x] Search: `/find?q=` over components, props, docs headings; the site header shows
  `ui.palette` fed from the same index (`?q=` exact lands on the page), so the component
  demonstrates itself.
  Done: `demo/src/search.rs`: one index of every component page, every docs page and
  h2/h3 heading, and every prop of the builders each page calls (linked to
  `#props-<builder>`, a new id on each props `<details>`). Matches hold every word, names
  that start with the query first; an exact component or docs name redirects. The header
  shows `ui.palette("/find")` with the components and docs pages, drawn from a `Ui`
  without the request's query so a page's own `?q=` never fills it; `site::page` sets it
  with `Page::header`, so pages not drawn through it (the 404) keep the plain header.
  Kept different: props and headings are found by `/find` but not listed in the header's
  palette, which would add about 40 KB to every page.
- [x] Stage: a "Both themes" toggle (`?themes=both`) renders the stage twice under
  `data-theme=light` and `dark`; a "Script off" toggle already exists; add a width toggle
  (narrow/medium/wide stage via `container` width class) so container queries are visible.
  Copy button on snippets: `data-lui="copy"` upgraded by enhance.rs (absent without script).
  Done: above every component's stage a row of links that keep the rest of the query:
  theme (this page's, or both: the stage twice, `data-theme=light` and `dark`, which set
  `color-scheme` so the `light-dark()` tokens follow), width (`?stage=medium|narrow`, a
  40rem or 20rem frame the components' container queries answer to) and script (on, or
  `?script=off`). The dark copy goes through `ids::scope`, which prefixes every id in a
  copy and every attribute that points at one (`for`, `aria-*`, `commandfor`,
  `popovertarget`, `href="#…"`, `data-lui-target`). The same function gives the index's
  previews (an id an earlier preview used gets the later one's prefix) and the props
  playground's copy their own ids: the M42 entries left `CONFORMANCE_BUGS`. The modes page
  gives each stage's progress bar an id. The snippets and the docs' code blocks reuse
  M40a's copy button (`code::copy_button`): a `hidden` `span[data-lui=copy]` around a
  ghost button with `command="--copy"` and `commandfor` the `<pre>`, which `enhance.rs`
  shows where `navigator.clipboard` exists, so without the script there is none. The
  script's budget is now 15.5 KB served, 19 KB of source, with every M40 and M41 addition.
- [x] `Page` head setters (library): `.description(..)`, `.canonical(..)`, `.icon(href)`,
  `.meta(name, content)`, `.og(..)`, `.link_rel(rel, href)`, `.stylesheet(href)` (for apps
  with their own CSS), `.head(markup)` escape hatch; `layout::meta()` emits them; the demo
  sets description + OG per page and a favicon (an inline SVG data URI of the mark).
  Done: the setters live on `Page` in `ui.rs` and fill a `Head` struct that `Doc::head`
  writes in two places: description, canonical, icon, meta and `og:*` right after
  `<title>`, the links (`.link_rel`, `.stylesheet`) and `.head(markup)` after the styles,
  so an app's stylesheet comes after the library's. `.og(property, content)` takes the
  property without `og:`, one call per property, rather than a fixed title/description
  pair. `.icon` adds `type="image/svg+xml"` for an `.svg` or SVG `data:` URI. The page's
  header moved into the same box, so `Page` stays under clippy's 128 bytes. `Page` has no
  `PROPS` (it is not a component builder), so the setters are in `docs/api.md` instead.
  The CSP needed no change: `img-src 'self' data:` was already there for the inline images
  and covers the favicon. The demo's `site::page` sets the description from `COMPONENTS`
  (a fixed sentence off the component pages), `og:type`, `og:site_name`, `og:title` and
  `og:description`, and the mark (three bars on indigo 9) as an SVG `data:` URI; the test
  `pages_carry_a_description_og_and_favicon` checks them.
- [x] AI-readable: `cargo run -p demo -- spec write` also writes `docs/llms.txt`
  (index), `docs/llms-full.txt` (every component: constructor, props table, keyboard,
  anatomy, the doc header, the `lui!` example) and `docs/components/<name>.md`; the demo
  serves them at `/llms.txt`, `/llms-full.txt`, `/<component>.md` (content negotiation:
  `Accept: text/markdown` on a component page returns the `.md`); the snapshot exports
  them. A `/changelog` page renders CHANGELOG.md.
  Done: `demo/src/llms.rs` makes the files from `loco_ui::props()`, `spec::SPECS` and each
  module's `//!` header. A `demo/build.rs` lists every `loco-ui/src/*.rs`, `blocks/*.rs`
  and `loco-ui-caps` as `include_str!`, so a new component is picked up with no list to
  edit. A component is every spec module (README order) plus the builder modules the spec
  leaves out (the blocks), 63 files named by the module's last part (`auth_page.md`). Each
  `.md` has the constructors with their `lui!` names, a props table per builder, the
  platform features with Chrome/Firefox/Safari versions, fallback, needs-script, the demo
  page, then the header with headings moved down, rustdoc's hidden `# ` lines dropped from
  Rust blocks and intra-doc links written as plain code. Links in `llms.txt` are relative
  (`dialog.md`), so they work on the server and in the snapshot root. Negotiation is a demo
  middleware outside `slim` and `csp`: on a component page (one whose snippet calls a
  builder), `text/markdown` listed before `text/html`, or without it, gets the Markdown of
  every module the page calls, and both answers carry `Vary: accept`. The snapshot writes
  the files beside the pages. `llms_files_are_in_step_with_the_sources` compares the
  files on disk, stale `components/*.md` included, and
  `llms_files_are_served_and_pages_answer_markdown` checks the routes, negotiation and the
  snapshot. The `/changelog` page renders CHANGELOG.md through `docs.rs`.
  Keyboard and anatomy added 2026-10-15: each `.md` has "Keyboard of `<Builder>`" (keys,
  what they do, whether the script is needed) and "Anatomy" (each class with the tokens it
  reads, from `reference::anatomy`).
- [x] Examples gallery `/examples`: screenshots of `examples/loco-app` (reuse the shots its
  `tests/pages.rs` writes, copied into `docs/examples/`), each linked to the source file.
  Done: `demo/src/examples.rs` shows ten pages of the notes app (landing, sign in, overview,
  notes as cards and as a table, a note, the note form, a notebook, the task board, an
  expired link), each a card with what it shows and a link to its view file on GitHub, in
  the site header as "Examples". Kept different: the shots are not copied into
  `docs/examples/`; the demo embeds the tracked `tests/shots/loco-*.png` and serves them at
  `/examples/<name>.png`, so there is one copy and the gallery shows what the last test run
  drew. The static snapshot writes them to `examples/` and rewrites `src`. They are Blitz
  shots, so they show the narrow layout. A test checks every linked file exists.
- [x] Blocks gallery grows with M40's banner/steps/timeline and three new blocks (pricing
  page from `demo/src/pricing.rs` promoted into `blocks/`, inbox/list-detail,
  billing/invoice). Optional ("only if time allows"); split out of the gallery box above.
  Done: `ui.pricing_page(title)` (`.tier(name, price)` with `.period`, `.blurb`,
  `.feature`, `.cta`, `.featured()`; an auto-fit grid of cards, the featured one with a
  "Popular" badge and the primary button), `ui.inbox_page(title, href)` (`.item(title,
  href)` with `.description`, `.when`, `.unread(bool)`, and `.body` for the open item: the
  item at the current path is `aria-current` and opens beside the list from 48rem, alone
  with a Back link below it) and `ui.invoice_page(title)` (`.status(Badge)`, `.from`, `.to`,
  `.meta`, `.line_item(item, quantity, price, amount)`, `.total`, `.note`, `.actions`; a
  real table whose quantity and price columns show from 30rem and sit under each line's name
  below it, the last total in bold, the actions left off paper). Demo pages
  `/blocks/pricing`, `/blocks/inbox` (and `/blocks/inbox/2`), `/blocks/invoice`, Blitz
  checks and shots, insta snapshots, eight `Text` keys with Spanish. Kept different: the
  demo's `pricing.rs` stays as the example of a component written outside the library
  (`docs/components.md` points at it) instead of moving; `.line` is `.line_item`, since
  Chart's `.line` is a switch; every figure is text the app formats, so the blocks carry no
  currency or tax rules. Not added to `cargo lui add`'s copyable list: they use the
  crate-private `check_last` (and the inbox the current-path helper). M40's banner, steps
  and timeline are components with pages of their own already.

Key files: `demo/src/site.rs`, new `demo/src/docs.rs`, `demo/src/main.rs` (spec write),
`demo/src/snapshot.rs`, `ui.rs`/`layout.rs` (head setters: coordinate with M39, which
owns layout.rs: M42 adds `Head` struct in `ui.rs` and one call in `layout::meta`),
`spec.rs`, every component (the `KEYS` const: append-only, one small commit per file).
Verify: demo tests (every PATH, one script, CSP), the new link-check test, snapshot
builds, browser-check axe on new routes, `scripts/look.sh --only start`.
Parallel: yes. The `KEYS` const per component touches every file (small, append after
`PROPS`): do it as the last commit before merge, after M38/M40 merged.



## M43 · `cargo lui add`, `cargo lui new`, and a scaffold that searches and sorts

Owner question (BLOCKED.md "Copy-paste mode"): answered **yes, option 1** on 2026-10-14
(vendor the component file whole; the app's copy keeps `PROPS` and the doc header).

- [x] `cargo lui add <name>…`: copies `loco-ui/src/<name>.rs` (from the dependency's
  source via `cargo metadata` → the crate's path, or from the spec JSON registry URL) into
  `src/ui/<name>.rs`, rewrites `crate::` paths to `loco_ui::`, adds `pub mod` to
  `src/ui/mod.rs`, appends its `CSS` to the app's `Look.css` list, and registers an
  extension trait `UiExt` so `ui.<name>()` and `lui!` keep working (`docs/components.md`
  pattern). `--dry-run`, `--diff` (against the vendored copy), `--view`, `--force`,
  `list`, `info <name>` (prints the props table), `eject` (vendor everything + replace
  the dep by a path).
  Done: `loco-ui/src/bin/cargo-lui/add.rs`. The source is the `path` the app's dependency
  names, else `cargo metadata`; no registry URL. Kept different from the box, and why: the
  copy cannot keep the name `ui.badge(..)`, since Rust calls loco-ui's inherent method
  before any trait's, so it is `src/ui/app_badge.rs` with `ui.app_badge(..)`, `AppBadge(..)`
  in `lui!` and `app-badge` classes (`--prefix acme` for another word). One `UiExt` cannot
  be split over files, so each copy's `impl Ui` becomes its own `AppBadgeExt` (the
  `SubscribeExt` pattern of `docs/components.md`) and `src/ui/mod.rs` re-exports builder and
  trait: `use crate::ui::*;` brings all. Doctests get `# use <app>::ui::*;`, unit tests
  (loco-ui internals) and `cfg(feature = ..)` lines go, the CSS joins `css: &[..]` in
  `src/views/look.rs`. Only 22 modules are copyable (`COPYABLE`): the others call
  `pub(crate)` helpers (search box, `labelled`, menu placement, `gap_class`) and do not
  compile outside the crate; `flash` is out because its cookie is named like its class.
  The ignored install test copies all 22 into a fresh Loco app, builds it and runs their
  doctests. `eject` copies loco-ui, -caps and -macros into `vendor/`, spells out
  `workspace = true` dependencies, points the dependency at the copy and excludes `vendor`
  from the app's workspace; an ignored test checks it.
- [x] `cargo lui new <app> [--axum|--loco]`: a starter with the app shell, auth (Loco),
  settings page, a seeded demo account, the strict CSP layer, a theme toggle, the 404
  fallback, `scripts/verify.sh`-style check; from a template dir
  `loco-ui/loco-templates/new/`. The `install.rs` test builds it.
  Done: `new.rs` and `loco-templates/new/{axum,loco,scripts}`. Axum (default): app shell
  with home and settings (theme toggle), 404 fallback, CSP and `Look` layers, a page test
  (200s, 404, CSP, no script but loco-ui's, theme cookie) and `scripts/check.sh` (fmt,
  clippy -D warnings, tests, `<script>` grep). `--loco` runs `loco new` (or copies
  `--from DIR`; the tests use the fixture, since no `loco` CLI is installed here), then
  `install` and `auth`, the same pages (settings behind `auth::JWT`) and a `before_run`
  that creates `demo@example.com` / `demo-password` in development through the starter's
  `create_with_password` (no guessed hash). Ignored tests build both; the Axum one also runs
  its fmt check, clippy and tests.
- [x] Scaffold: `controller.t` `list` reads `table.filter()`/`table.sort()` into a
  SeaORM `Condition`/`order_by` (text columns `LIKE`), columns `sortable`, so the search
  box the view already shows works; `.csv()` export route; a delete confirmation `Dialog`
  on the record page (if `RecordPage.delete()` lacks one, add it there); nested
  `--parent notebook` option generating `/notebooks/:id/notes`; generated controller test.
  Done: `query()` reads `ui.table_query(TABLE, SORTABLE)`: `Condition::any()` of
  `Column::X.contains(..)` over `string`/`text` fields, then `for (key, desc) in
  table.sort()` parsed into `Column` and `order_by`, then id. Since M41 merged the loop is
  `for &(key, desc) in table.sort()` over its slice of keys. Every view column is `sortable`; `/<plural>/export.csv`
  answers the same search and sort as CSV (formula characters escaped) and the table's CSV
  link points at it. `RecordPage::delete` now opens a danger dialog (`Text::DeleteConfirm`,
  `Text::CannotUndo`). `--parent` goes through `cargo lui scaffold .. --parent notebook`,
  which sets `LUI_PARENT` for the templates (`get_env`; Loco's generator takes no extra
  flags) and adds `nested_routes()`: list, new with the parent chosen, CSV. The controller
  ends with `the_list_searches_and_sorts` (the SQL built for SQLite) and a CSV cell test.
  `views::<plural>::list` takes a `base` path; the example app's template copy follows.
- [x] `install`: adds the csp layer and the 404 fallback; `--help`, `--version`,
  `--dry-run`; pins the git dep to the current commit (`rev=`) until the publish; edits
  tolerate CRLF and a dotted `[dependencies]` table (parse with `toml_edit`: one new dep
  for the binary only, behind a `cli` feature so the library stays dependency-free).
  Generated strings go through `Text` keys (`Text::New`, `Created`, `Saved`).
  Done: `before_routes` (fallback) and `after_routes` (look layer, then `csp`) go before
  `fn routes`, or a note when the app has its own hook; `src/views/look.rs` is new. The rev
  is `git rev-parse HEAD` of the installer's source, or the commit `cargo install --git`
  names its checkout after, `--rev` to override. The bin and `tests/install.rs` need
  `--features cli` (`toml_edit`, and `serde_json` for `cargo metadata`); `cargo tree -p
  loco-ui` without it lists neither. Every edit runs through `Files`, which handles CRLF
  and `--dry-run`. New keys `Text::New`, `Created`, `Saved`, `Deleted`, `DeleteConfirm`,
  `CannotUndo`, translated in the demo's Spanish table.
- [x] README "Install", `docs/loco.md`, CHANGELOG, `tests/install.rs` covers `add`,
  `new`, `--dry-run`; `examples/loco-app` regenerates nothing (hand-edited), but a
  throwaway scaffold proves the search/sort.
  Done: README "Use with Loco", `docs/loco.md` (install, a new app, copying a component,
  nested scaffolds, the generator's search and sort), CHANGELOG `#### M43`, CI runs the
  installer tests with `--features cli` (and rustfmt and clippy in the install job).
  `tests/install.rs` has 15 quick tests (dry run, CRLF, rev pin, help, add, diff, list,
  info, eject, new) and 4 ignored builds; the gadget/widget/doodad scaffolds in the
  ignored one prove search and sort through `cargo test --lib`.

Key files: `loco-ui/src/bin/cargo-lui.rs`, `loco-ui/loco-templates/**`,
`loco-ui/tests/install.rs`, `docs/loco.md`. Verify: `cargo test -p loco-ui --test install
-- --ignored` (needs sea-orm-cli; CI job), clippy with `cli` feature.
Parallel: yes, fully isolated. Needs `sea-orm-cli` 2 in the scratchpad (M35 note).



## M44 · Repo tooling: skills, an agent, hooks

- [x] `.claude/skills/new-component/SKILL.md`: the nine conventions as a checklist with
  the exact lists to append to (`lib.rs` ×3, `props.rs`, `spec.rs`, `PATHS`, `SOURCES`,
  `site.rs COMPONENTS`, i18n keys + `spanish.rs`, Blitz test, `look.sh`, FINDINGS,
  README matrix via `spec write`), the reference-library rule, the tests that will fail
  otherwise, and the done-criteria (`verify.sh`, look, delete shots). Points at the
  template file `loco-ui/src/_template.rs.txt` (new: a skeleton component with every
  section and a TODO per convention; excluded from the package).
  Done: `.claude/skills/new-component/SKILL.md` has the order (look first, the file, the
  lists, done-when) and a table of every place a component is registered, each with the test
  that fails without it, or "none: do it by hand" (Spanish strings, `look.sh`, playground,
  FINDINGS). Beyond the box's list it names the `named` list in
  `layouts_respond_to_their_container`, the spec tests' `SOURCES`, `site::preview` for a new
  route file, and that the drawing fn must take `ui: &Ui` for `lui!`. The template
  (`loco-ui/src/_template.rs.txt`, in the crate's `exclude`) is a working component: copied
  as `widget.rs` and wired in through the checklist, `cargo test -p loco-ui --lib`, the widget
  doctest, `cargo test -p demo` and the Blitz `every_` tests passed; then it was removed. The
  dry run found two traps now in the template: a `//` line between the `///` doc and
  `pub struct` hides the builder from the PROPS tests, and every spec `features` name must
  appear in the header (`doc_headers_match_the_spec`). Walking `badge` through the checklist,
  every item resolved (badge has no `Text`, so the i18n rows are N/A).
- [x] `.claude/agents/component-reviewer.md`: read-only reviewer (tools: Read, Grep,
  Glob, Bash) that takes a component name and checks the nine conventions, the
  container-query rule, 44px coarse targets, one variant per caps branch, `PROPS`/`KEYS`
  completeness, no English outside `i18n`, the doc header's four sections, reports a
  pass/fail list. The `new-component` skill ends by invoking it.
  Done: `.claude/agents/component-reviewer.md` (`tools: Read, Grep, Glob, Bash`,
  `model: inherit`) runs fifteen checks, each PASS/FAIL/N/A with `file:line`: header sections
  (the box's four plus Accessibility, and the spec features), registration in every list,
  builder shape, PROPS (runs the props tests), classes, primitives, one variant per caps
  branch, no script (runs `scripts/check-script.sh`), i18n (`Text::ALL`, `ENGLISH`, Spanish by
  grep), colour tokens, container queries, `var(--lui-hit)` coarse targets, 320px, demo and
  docs. "KEYS" in the box is read as the `Text` keys: there is no `KEYS` const in the crate.
- [x] `.claude/skills/look-check/SKILL.md`: `scripts/look.sh --only <name>` (plus `--tag`),
  read each PNG at the three widths and both themes, compare with the reference, list
  deltas, then `rm -rf target/look`.
  Done: `.claude/skills/look-check/SKILL.md`. Run on `/button` (`scripts/look.sh --only
  button`, seven PNGs): ours against Radix Themes Button matched in size steps and the soft,
  surface and outline looks; the deltas were that Radix's default variant is solid where ours
  is the outline "Cancel" look, and the snippet scrolls sideways inside its own box at 420
  (no page overflow). Then `rm -rf target/look`.
- [x] `.claude/skills/release/SKILL.md`: cut CHANGELOG, bump the three versions
  together, `cargo package` dry-run, `cargo +nightly doc --cfg docsrs`, regenerate spec +
  README matrix, check BLOCKED.md gates; **stops before publish and says so**.
  Done: `.claude/skills/release/SKILL.md`: gates (BLOCKED.md, ROADMAP), CHANGELOG cut, the
  versions and path-dependency versions bumped together, `spec write`, `verify.sh`,
  `cargo package` (checks the template and `tests/fresh-loco-app` stay out), the nightly
  docs.rs build, optional semver-checks, a commit, then a report that says "Stopped before
  publish." with the owner's publish commands. Not run end to end: the publish is on hold.
- [x] `.claude/skills/roadmap-tick/SKILL.md`: how to write the "Done:" note, the
  CHANGELOG Unreleased bullet, the FINDINGS entry (issue link), and the README matrix
  step; backfill the three M32 boxes without a Done note (`ROADMAP.md:1324-1343`) and the
  missing snippet line count (box "Less code in the demo") by measuring now.
  Done: `.claude/skills/roadmap-tick/SKILL.md` (Done note, CHANGELOG `#### M<NN>`, FINDINGS
  with an issue link, README, and the anchored `awk` that counts snippet lines). M32's three
  boxes have notes written from `docs/api.md`, README and the M32 commits. Measured on
  2026-10-14: 502 snippet lines in 57 blocks across `demo/src/routes/*.rs`, route files 2,580
  lines; README carries it beside M32's 460 to 436.
- [x] Hooks in `.claude/settings.json` (project, committed): PostToolUse on Edit/Write of
  `*.rs` → `cargo fmt --all` (quiet); PreToolUse on `git commit` → the `<script>` grep
  from `verify.sh` (extract it to `scripts/check-script.sh` so `verify.sh`, `rust.yml`
  and the hook share one copy). Use the `update-config` skill's format.
  Done: `.claude/settings.json`. PostToolUse `Edit|Write`: reads `tool_input.file_path` with
  `jq` and runs `cargo fmt --all` (output dropped, always exit 0) only for `*.rs`; other files
  cost one `jq` call. PreToolUse `Bash` with `"if": "Bash(git commit *)"` runs
  `scripts/check-script.sh` and exits 2 on a hit, which blocks the commit and shows the lines.
  `scripts/check-script.sh` is the grep from `verify.sh`, now called by `verify.sh` and the
  `lint` job in `rust.yml`. Both hooks were pipe-tested (a misformatted `fn` came back
  formatted; a planted `"<script>"` gave exit 2). They load in sessions started after the
  file exists: the session that wrote it did not pick them up.
- [x] `CLAUDE.md`: a line per new skill/agent and the hook, and "Repo tooling" in README
  Layout.
  Done: CLAUDE.md has a "Repo tooling" section (four new skills, the three older ones, the
  agent, both hooks) and `scripts/check-script.sh` under Commands; README Layout lists
  `check-script.sh`, the template and a "Repo tooling" block.

Key files: `.claude/**`, `scripts/check-script.sh`, `verify.sh`, `rust.yml`, CLAUDE.md.
Verify: run the `new-component` skill on a throwaway component in a worktree and
delete it; run `look-check` on `/button`. Parallel: yes, no code conflicts.



## M45 · i18n that survives a second language

- [x] `Strings::dir()` (`ltr`/`rtl`), set on `<html>`; `Text::Plural { one, other }` or a
  `Strings::count(Text, n)` with a per-language plural rule fn (`PluralRule::{One, Few,
  Many, Other}` CLDR categories for en/es/fr/de/ar/ru/pl as data; an app language passes
  its own fn in `i18n::languages`); `OneMatch/Matches` migrate to it.
  Done: `Dir` and `Strings::dir()`, written as `<html dir>` (one attribute in `layout.rs`
  plus a `dir` parameter of the internal `page`); `Ui` reads `?dir=ltr|rtl` and ignores any
  other value, since the table's sort direction is also called `dir`. `Strings::count(text,
  n)` with `Plural::{Zero, One, Two, Few, Many, Other}` (all six, since Arabic needs zero
  and two; the category is named `Plural`, the rule `PluralRule = fn(u64) -> Plural`). The
  rules for en, es, fr, de, ar, he, ru, pl are a small table keyed by tag; an app language
  passes its own with `Strings::with_plural` rather than through `i18n::languages`, so
  `languages` keeps its signature. A counted text writes its forms `one:..|other:..`.
  `Text::Matches` holds both forms; `Text::OneMatch` went with M38's shim removal.
- [x] Numbers: `Strings::number(f64)` with grouping and decimal separators per language
  (data in `Strings`), used by paged table range, stat, meter, counter, pagination.
  Dates: `Strings::date(Date)` long/short, weekday abbreviations as explicit arrays
  (`weekdays_short`) instead of the 2-char slice (`calendar.rs:373`); week start per
  language (`first_day`), `.sunday_first()` overrides.
  Done: `Strings::number(f64)` with group and decimal separators and CLDR
  `minimumGroupingDigits` (Spanish 1234 but 12.345); a crate-private `digits` writes any
  integer exactly (an `i64` counter at its maximum would lose digits through `f64`). Used
  by the paged table's range, page numbers and jump, the pager, counter (value, bounds,
  step), meter and stat's progress text; `paged_table::thousands` stays, English.
  `Strings::date` and `date_long`; the weekday abbreviations are seven new `Text` keys
  (`MondayShort`..) rather than a separate array, so `from_lookup` fills them too.
  `Strings::first_day()` (en and es Monday, en-US and he Sunday, ar Saturday),
  `with_first_day`, and `.sunday_first()` overrides. Spanish /calendar renders as before
  (the abbreviations match the old two letters), so no new shot.
- [x] App keys: `Text` stays `#[non_exhaustive]`; add `Strings::custom(key: &'static str)`
  with an app table (`i18n::languages` takes `&[(&str, &str)]` extras), so an app's own
  component reads `ui.text_key("notes.pinned")`; `Box::leak` in `from_lookup`
  (`i18n.rs:687-704`) replaced by a `OnceLock<Vec<Strings>>` registry.
  Done: `Strings::with_custom(&[(key, text)])`, `Strings::custom(key)` and
  `ui.text_key(key)`, which falls back to the default language's table, then the key. The
  extras live on `Strings`, not in `i18n::languages`, whose shape is unchanged. The
  registry is a fixed array of 32 slots, each three `OnceLock`s (tag, looked-up texts, the
  table pointing into them), so a table is `&'static` without `Box::leak` or `unsafe`; past
  32 languages `from_lookup` returns English. A lookup table has no custom texts: the app
  reads its own keys from the same lookup.
- [x] Required marker: `Text::Required` ("required") rendered as `<span aria-hidden>*</span>`
  plus a visually-hidden word, or `aria-required` only (the `required` attribute already
  says it): pick aria-only plus the visual star, translatable `Text::RequiredHint` in the
  form's description ("* required"). Validator fallback messages (`loco.rs:372-385`) go
  through `Text`. `Text::month(0)` guarded. Deprecated `layout()` deleted (hardcoded "en").
  Done: aria-only plus the visual star: `<span class="lui-field-required"
  aria-hidden="true">*</span>` in inputs and radio groups, and a form with a required field
  shows `Text::RequiredHint` ("* required", `.lui-form-hint`) above its button, also
  aria-hidden. The validator codes map to `Text::Field*` (and `Text::FormCheck` for an
  unreadable form); `Valid` uses the visitor's language from the request's cookie and
  `Accept-Language`, `FieldErrors::from` and `Submitted` the default one
  (`Submitted::strings(ui.strings)` for the visitor's). `Text::month(0)` is January.
  `layout()` and `layout_with()` deleted (in M45; the M39 merge brought them back, and the
  final pass deleted them again).
- [x] Demo: Spanish table completed for every new key (test exists:
  `components_write_no_english_outside_the_string_table`); add a `?dir=rtl` showcase
  shared with M39's RTL box (one of them owns `Ui` parsing of `dir`; M45 owns it, M39
  only the CSS).
  Done: Spanish covers every new key. An
  Arabic table of 11 texts joins the language buttons; `Strings::new("ar")` brings
  `dir="rtl"`, the Arabic plural rule and Saturday first. `?dir=rtl` works on any page.
  `pages_run_right_to_left` in `demo/src/tests.rs` checks both. The logical CSS is M39's.

Key files: `i18n.rs`, `calendar.rs`, `paged_table.rs`, `input.rs` (marker),
`demo/src/spanish.rs`. Verify: unit tests for plural categories and number formats,
`cargo test --workspace`, `/calendar?lang=es` shot.
Parallel: yes; `i18n.rs` `Text` enum is append-only for others.



## M46 · Tests that would have caught the audit's bugs

- [x] `proptest` (dev-dep) on `state::from_request` / `decode`, `Caps::from_query` /
  `from_cookie_header`, `Date::parse`, `href()`, `TableQuery::parse`, `slug`, the
  `lui!` token walker (random token streams must not panic: `proc_macro2` in a unit test),
  `minify_css` (idempotent, never drops a `{`). A `cargo fuzz` dir is optional; proptest
  runs in `cargo test`.
  Done: `loco-ui/tests/prop.rs`. Any path, query and cookie build a `Ui`, a `UiState` and a
  `TableQuery` (page at least 1, 1 to 50 rows); `href` reads back through `Ui::param` (so
  `encode` and the private `decode` round trip); the `lui-ui` cookie gives back the state
  it was written from; `Caps::from_query` and `from_cookie_header` read back any subset;
  `Date::parse` reads what `Display` prints and refuses days that do not exist; `slug` keeps
  the length, gives only `[a-z0-9_-]` and is idempotent; `minify_css` keeps every `{` and
  `}` and minifying twice changes nothing (comments are left out of that input, since their
  braces are dropped on purpose), and `stylesheet()` is already minified. `TableQuery` is
  reached through `ui.table_query` (it has no `parse`). The `lui!` walker gets 2048 random
  balanced token streams in a `#[cfg(test)] mod tests` in `loco-ui-macros/src/lib.rs`
  (`Cx::markup` is private). No `cargo fuzz` dir. Nothing failed.
- [x] HTML conformance over `PATHS`: `html5ever` (dev-dep in `demo`) parses every route
  with `&caps=all` and `&caps=none`, light and dark, and fails on parse errors, duplicate
  `id`s, `aria-describedby`/`aria-controls`/`for`/`commandfor`/`popovertarget` ids that
  do not exist, `<button>` inside `<a>`, nested `<form>`, interactive content in
  `<summary>`, missing `alt`. This catches the `hide_label` class of bug for every
  component at once.
  Done: `every_route_is_conforming_html` in `demo/src/tests.rs` (html5ever 0.39 with
  `markup5ever_rcdom`, `exact_errors` on), one router for all 51 routes × all/no caps ×
  light/dark, parsed on one thread per core (about 13 s, most of it the routes and
  syntect). Caps and theme travel in the cookie (`lui-cap-*`, `theme=`), not `?caps=`, so
  the links on the page stay as they are. Also checks `aria-labelledby`, `list` and `form=`
  references, and `<input>`/`<select>`/`<textarea>`/`<details>` inside `<a>`, `<button>` or
  `<summary>`. `conformance_finds_what_it_checks` proves each check fires. No parse errors
  and no dangling references on any route; the `hide_label` bug is not reached because no
  demo route combines `.hide_label()` with help, a count or an error (M38's unit test
  covers it). What it found sits in `CONFORMANCE_BUGS` with the owning milestone: links in
  `<summary>` (tabs fallback, accordion; M38, no box yet), the derived form id shared by two
  forms with one action (`/blocks/settings`; M38 "Ids"), and ids repeated by the index
  previews and the props playground (M42). The test also fails when a listed bug is fixed
  and still listed. All three are fixed now (M38 and M42) and `CONFORMANCE_BUGS` is empty.
- [x] Unit tests for the 42 untested files: one `#[cfg(test)] mod tests` per file with at
  least: default render shape, each switch changes the class or attribute it claims
  (`PROPS` attr ↔ output, generated from `PROPS` where `attr` is set: a generic test in
  `lib.rs` renders each builder with each attr-setting prop through a small per-builder
  "example call" table), the caps branch (`Caps::all()` vs `Caps::none()` render different
  markup where the header says so), and `lui!` ↔ builder equality (already in doctests).
  Generic half done: `every_attr_prop_sets_its_attribute` at the end of `lib.rs`'s tests.
  `ATTR_EXAMPLES` holds, for each of the 101 setters whose `PROPS` entry has an `attr`, the
  builder without and with it; under all and no caps the output must change and some tag
  must carry the attribute. A new attr setter without an entry fails, and so does an entry
  `PROPS` no longer backs. All pass; on the way it showed that `Menu`/`ContextMenu`
  `.disabled()` on a link drops the `href` (no `disabled` attribute, as documented) and
  `Input::multiple()` only acts on a file input, so their examples use an action and a
  file.
  Done: every component and block file now has its own `#[cfg(test)] mod tests` (61 files
  added on 2026-10-15, 242 tests, 2 to 4 each; the list had grown from 42 with M40). Each
  checks the default render shape, the main setters' behaviour, and, where the header says
  the markup depends on caps, that `Caps::all()` and `Caps::NONE` each render only their
  own variant. They found no bugs. `stream.rs` tests run only with the `http` feature,
  like the module. `blocks/mod.rs` holds only `pub mod` lines and has none.
- [x] `insta` HTML snapshots (dev-dep): `loco-ui/tests/snapshots/<component>.snap` for
  the header example of every component under both caps, reviewed with `cargo insta`;
  M38/M39 changes then show as diffs rather than surprises. CI runs `cargo insta test
  --check`.
  Done: `loco-ui/tests/snapshots.rs` with 59 `.snap` files in `loco-ui/tests/snapshots/`,
  one per builder (snake case, `date_picker.snap`), holding the header's main call (the one
  with the `lui!` twin) under `caps: all` and `caps: none`, one tag per line so a diff
  points at the element. The examples are a table in the test, copied from the headers, so
  a header change does not move the snapshot by itself; `every_builder_has_an_example`
  fails for a builder in `props()` without one (`Row` and `SelectOption` show inside
  `Table` and `Select`). The calendar's today is pinned. `cargo insta review` is in
  CLAUDE.md. The CI line is left to the merger (`.github` is outside this branch); plain
  `cargo test` already fails on a changed snapshot under `CI=true`.
- [x] Keyboard tests in `browser-check.mjs` per component that claims keys in `KEYS`
  (M42): tab order, Escape on dialog/popover/palette, arrows on tabs/menu/calendar with
  the script; without the script, Tab reaches every control (count focusable = expected).
  Done 2026-10-15: real key presses (WebDriver actions). Escape closes the drawer, popover
  card, context menu, hover card and palette (the dialog's and the menu and combobox
  arrows were already checked). With `?script=off`, Tab from the top of `<main>` reaches
  every control on all 69 component pages under both capability variants (about 16 000
  stops; a radio group counts once; a streamed page's `<main>` inside its shadow root is
  followed). Kept different: arrows on tabs and the calendar are not claimed by `KEYS`
  (tabs are links, the calendar's days one radio group), so they are not tested.
- [x] Test timing: `cargo test --workspace -- -Z unstable-options --report-time` once,
  recorded in FINDINGS; `verify.sh` skips the Blitz crate by default (`--full` runs it),
  matching the CLAUDE.md "quick verify" intent.
  Done: run with `RUSTC_BOOTSTRAP=1` on stable; FINDINGS "M46" has the numbers (Blitz
  252 s of about 385 s, the example app 69 s, doctests 25 s). `verify.sh` runs
  `cargo test --workspace --exclude loco-ui-test` and counts the screenshots only with
  `--full`; CLAUDE.md and README say so.

Key files: `loco-ui/tests/{prop,snapshots}.rs`, `demo/src/tests.rs` (conformance),
every component (test module append), `scripts/browser-check.mjs`, `verify.sh`.
Verify: the suites themselves; run the conformance test against `main` first and file
each failure as a bug fixed in the owning milestone (expect: hide_label, dialog class).
Parallel: yes, but the per-file test modules conflict with M38/M40 edits in the same
files. Mitigation: M46 writes the generic/`PROPS`-driven and conformance tests first
(touching only `lib.rs` tests, `demo/src/tests.rs`, new test files), and the per-file
modules after M38 and M40 merge.

## M47 to M54 · The next batch
Planned on 2026-11-17 from a survey of the code after 0.2.0 was prepared. The owner chose the
same day: run the cleanup, CI, accessibility-test and example-test batches; build the `lui!`
builder mode (BLOCKED.md, option 1); remove Arabic and keep Spanish only if the static
snapshot can switch to it; add four page blocks, resizable panes and an Axum-only admin
example. Worked top to bottom, one commit per milestone, nothing pushed.

## M47 · Cleanup

- [x] The bare `table`, `th, td`, `th` and `tbody tr` rules leave `layout::RESET` (the
  FINDINGS M40 note that they stay "until `table.rs` carries its own").
  Done: `table.rs` has them as `:where(.lui-table) table`, `:is(th, td)` and `th`, with no
  added weight, so `.lui-table-num` and the density rules win as before. `calendar.rs` and
  `blocks/invoice_page.rs` set the line height, tabular numbers, cell rules and header
  height they took from the reset; the demo's own tables (`.lui-props`, `.lui-reference`,
  `.lui-doc-table`, `.lui-theme-tokens`, `.lui-caps-scroll`) get the same base in
  `demo/src/site.rs`. Checked with `cargo test -p loco-ui-test`: no shot of a page with a
  table, the calendar or the capability table moved outside the site header. Kept
  different: the `tbody tr:hover` tint is not carried over (the table has its own on the
  cells; invoice lines and the table's empty row no longer tint), and a prose table's
  headers lose the reset's muted colour, 2.5rem height and `nowrap`. A bare `<table>` in an
  app is now unstyled outside `ui.prose()`.
- [x] Stale notes found by the survey.
  Done: FINDINGS said Blitz's `svg` feature is off; `loco-ui-test` has had it on since M21
  (`blitz-paint` with `features = ["svg"]`), and the entry says so. The survey also read
  `Tone::Info` "the brand scale for now" as stale because `--lui-info` exists; it is not:
  M39 added the token and no component reads it (only the toast differs, with
  `--lui-link`). The FINDINGS M38 entry now says that. Painting info with its own colour
  is a look change in eight components and is left for the owner to ask for.
- [x] `KEYS` on `paged_table`, `select`, `pagination`, `table`.
  Done: nothing to change. `paged_table.rs` has no builder (it returns a `Table`); the empty
  `KEYS` in `select.rs` and `table.rs` belong to `SelectOption` and `Row`, which render no
  control of their own, and `Select` and `Table` list theirs; `Pagination` is links, which
  M46 decided not to claim keys for.
- [x] The code-review-graph pointed at older checkouts (`axum-nojs`,
  `~/Documents/Rust/loco-ui`).
  Done: the graph follows this path and updates on each change (the hook reports it built
  at the current commit). A full rebuild through the MCP tool gave no answer for 30 minutes
  and was dropped; the incremental one covers 16 files, so it is thinner than a full one.

## M48 · `lui!` builder mode

- [x] `lui!(build: Name(..) attrs { items })` returns the builder instead of `Markup`
  (BLOCKED.md "One snippet style", option 1, answered 2026-11-17).
  Done: `loco-ui-macros/src/lib.rs` reads a leading `build:` (after `ctx =>` when there is
  one) and returns what `Cx::component` builds, without the `html!` wrapper, through the new
  `Cx::build`. Anything after the component, or markup in its place, is a compile error
  pinned in `tests/ui/build_extra.rs`. `build_returns_the_builder` in `loco-ui/tests/lui.rs`
  compares a wizard, a palette (with `ctx =>`) and a badge with the chains; the rule is in
  the macro's docs and in `docs/api.md` ("The builder from `lui!`", a doctest).
- [x] The `/wizard` and `/palette` snippets use it; a demo test keeps snippets from going
  back to builder chains; the M34 "One snippet style" box and its BLOCKED entry close.
  Done: `signup` in `demo/src/routes/input.rs` is `lui!(build: Wizard(..) values=(..)
  errors=(..) { step .. })` with each step's fields a nested `lui!(build: Fields { .. })`;
  `palette` and `pagination` in `routes/navigation.rs` are `lui!(build: ..)` too
  (`/pagination` was a third chain the M34 scan missed). The test is
  `no_snippet_is_a_bare_builder_chain`. The copy of this box under "After the publish" is
  ticked with it.

## M49 · Languages: Arabic out, Spanish on the static site

- [x] Remove Arabic: the demo's table, the `ar` locale and its plural rule, and every
  mention. Right-to-left support stays, shown by Hebrew and `?dir=rtl`.
  Done: `ARABIC` is gone from `demo/src/spanish.rs` (`LANGUAGES` is English and Spanish)
  and its button from `site::header`; `loco-ui/src/i18n.rs` drops the `ar` row of `LOCALES`
  (8 locales: en, en-US, es, fr, de, he, ru, pl) and the `arabic` plural rule, so
  `Strings::new("ar")` now gets English's data like any unknown tag. Doc comments and tests
  use Hebrew where they showed a right-to-left tag (`Strings::new("he").dir()`, `he-IL`,
  first day Sunday). `pages_run_right_to_left` keeps `?dir=rtl`. Kept: `Plural::Zero`, which
  no built-in rule returns now, for an app's own `with_plural` rule; the earlier milestones'
  notes and the 0.2.0 changelog still name Arabic, as history.
- [x] The snapshot exports every page in Spanish under `es/`, and the language buttons are
  links between the two there.
  Done: `demo/src/snapshot.rs` renders each set with the `lui-lang` cookie
  (`snapshot::LANGUAGES`: English at the root, Spanish under `es/`, each with its baseline
  variants), and `languages()` replaces the `/lang` form with two link buttons to the same
  page in each set, the current one soft with `aria-current="page"`. Links between pages
  stay inside a set; the gallery shots are shared (`../examples/..`). `write_snapshot`
  creates the directory. Tests: `the_snapshot_switches_language_with_links`, and
  `every_exported_page_has_the_banner_and_no_script` resolves links per directory and fails
  on a page that still posts to `/lang`. Measured with `scripts/snapshot.sh`: 482 files,
  92 MB, from 46 MB (each page inlines the stylesheet), under Pages' 1 GB limit.

## M50 · CI gates and stricter tests

- [x] CI runs the `examples/loco-app` tests, a link check and a benchmark gate.
  Done: the `test` job already ran the example's tests (`cargo test --workspace`; the
  crate is a workspace member), so nothing changed there. New job `links`: lychee over the
  README, CHANGELOG, FINDINGS, ROADMAP and `docs/*.md`, outside `pages`' needs, with
  crates.io, docs.rs and the Pages address left out. New job `bench` on pull requests:
  `cargo bench -p loco-ui --bench render` on the target branch as a criterion baseline,
  again on the PR, then `scripts/bench-gate.sh 25`, which reads the median change criterion
  wrote and fails over 25%. Kept different from the plan: the job is `continue-on-error`,
  because two runs of one commit differed by up to 52% here (FINDINGS). Neither job has run:
  nothing is pushed, so the YAML was only parsed and read, and the gate script was run
  locally.
- [x] `clippy::unwrap_used` and `expect_used` are denied in library code.
  Done: `#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]` in the
  three published crates' `lib.rs`, in place of workspace `[lints]`, which would also cover
  the tests, benches and examples. Five unwraps came out of `loco-ui-macros`
  (`until_brace` now returns the block it found); `loco-ui` and `loco-ui-caps` had none
  outside tests. The `cargo-lui` binary and the demo are not covered.
- [x] `every_route_is_conforming_html` checks heading order, one `main` landmark and a label
  for every visible control.
  Done: three checks in `demo/src/tests.rs::conformance`, each proved by
  `conformance_finds_what_it_checks`. Labels and `<main>` passed on every route. Heading
  order failed on 14 pages, all an `<h3>` right under the page's `<h1>`: `Card`'s title and
  `Kanban`'s column titles are now `<h2>`, with a new `.as_h(level)` on both (the name
  `Heading` uses), their classes resetting what the base `h2` rule adds; the demo's own `<h3>`s became `<h2>`, and the changelog's Unreleased
  entries sit under a `### Since 0.2.0` heading.
- [x] axe fails on moderate violations too.
  Done: `scripts/browser-check.mjs` fails on anything above minor (8 minor remain). It
  found repeated landmark names and one page with content outside landmarks. Fixed: a code
  block's `<pre>` and the docs pages' scrollers are `role="group"`, no longer a region;
  `Breadcrumbs` and `Pagination` got `.aria_label(text)` for a page with two of them, which
  `/nav` uses. Let through by route, with the reason in FINDINGS: `landmark-unique` on the
  index (it shows every preview on one page) and `region` on `/stream`. The component
  headers and the README say "no moderate, serious or critical violation".

## M51 · Example app tests

- [x] Real model tests in `examples/loco-app/tests/models/`.
  Done: the four generated "can query" placeholders gave way to 11 tests on an empty
  database: `tag_names`, `Notes::listed` (one user's notes, pinned first, tags in name
  order, the notebook, the filter), `Notes::set_tags` (replaces, reuses the user's tag),
  `updated_at` moving on a save, a tag a user, every task field kind round-tripping, and
  what the foreign keys do (a deleted notebook leaves its notes, a deleted note drops its
  pairs and keeps the tags, a deleted user takes notes and tasks along, a note for a user
  that does not exist is refused). Helpers `database`, `user`, `note`, `notebook` in
  `tests/models/mod.rs`.
- [x] `every_page_works_without_script` split by area.
  Done: six tests in `tests/pages.rs`, each booting on an empty database: signed-out
  visitors (sign-in redirect, landing, a gone session, the 404, the script route),
  accounts, notes, tasks and the board, ownership, and the Blitz shots. Shared setup:
  `world()`, `sign_up`, `ada_with_rows` and the `NOTE` and `TASK` forms. The 22 shots under
  `tests/shots/loco-*.png` came out byte for byte the same. The note card's title became
  an `<h2>` (the M50 heading-order rule; the example's pages are not under that test).

## M52 · Four page blocks

- [x] `list_page`: a title, a search box, filter links, the count and the list.
  Done: `ui.list_page(title)` with `.description`, `.actions`, `.search(label)`,
  `.filter(label, href)` + `.badge(text)`, `.count`, `.body`, `.footer`. The search is a
  GET form named `q` inside `<search>` that keeps the current filter's query keys; the
  current filter is the one whose path and query keys match the request
  (`aria-current="page"`). After the shadcn/ui Tasks page. Kept different from the plan
  line: the block does not own the table, sorting or paging; the body takes a `Table`
  (which sorts and pages itself) or an `EmptyState`, and the footer a `Pagination`, so the
  block works over any list and adds no second way to sort.
- [x] `onboarding_page`: a first-run flow on the steps.
  Done: `ui.onboarding_page(title)` with `.description`, `.at(n)`, `.step(title)` +
  `.href(href)`, `.skip(href)`, `.body`. "Step 2 of 3" before the `<h1>`, `ui.steps()`,
  the current step's form in a card, a Skip link. Steps before `at` are done and link back
  when they have an `href`; one past the last shows all done and no position. After the
  Origin UI stepper in an onboarding card. Kept different from the plan line: each step is
  a page of the app's own, not a `Wizard` (which holds every step's fields in one form);
  the demo posts each step and redirects to the next.
- [x] `billing_page`: plan, usage, payment method, invoice history.
  Done: `ui.billing_page(title)` with `.plan(name, price)`, `.renews`, `.actions`,
  `.usage(label, value, max)`, `.method(text, href)`, `.invoice(number, date, amount)` +
  `.href` + `.status(badge)`. Four sections, each with an `<h2>`; an allowance is a
  `<progress>` that turns to the danger tone when full, with "8 / 10" under it; invoices
  are a list that stacks under 30rem and is four columns from there. After the Tremor
  billing and usage blocks.
- [x] `schedule_page`: an agenda with room for a month.
  Done: `ui.schedule_page(title)` with `.period`, `.prev` / `.next` / `.today` (links),
  `.actions`, `.day(label)` + `.datetime` + `.current`, `.event(time, title)` +
  `.description` + `.href` + `.tone`, `.aside`. Each day is a `<section>` with an `<h2>`
  and `<time>`; today carries `aria-current="date"`; a day with no event says "Nothing
  planned". The aside (the demo passes a `Calendar`) sits above the days and beside them
  from 48rem. After the Origin UI event calendar's agenda view. Kept different: no week or
  month grid with events drawn by hour, which needs positions the server would have to
  compute per event; the month view is the existing `Calendar`.

  Also in M52: new words `Text::{CurrentPlan, Usage, PaymentMethod, Invoices, Today,
  NoEvents}` with Spanish; the stylesheet budget went from 180 to 184 KB and the demo
  index's from 300 to 328 KB (it shows each block live). The look check found the four
  blocks without gaps or paddings: they used `--lui-space-5`, which is not a step. Test
  `every_token_used_without_a_fallback_is_defined` now fails on that. The onboarding
  column also needed `width: 100%`: a size container with auto margins has no width of its
  own inside a grid.

## M53 · Resizable panes

- [x] `resizable.rs`: a split whose size the server keeps and a form post changes; the
  script adds dragging and arrow keys on the separator.
  Done: `ui.resizable(label)` with `.first(..)`, `.second(..)`, `.value(..)` (50),
  `.min(..)` (20), `.max(..)` (80), `.step(..)` (10) and `.id(..)`; demo at `/resizable`.
  The size is a new `UiState` key, `size.<id>`: read from the query, then remembered by
  the `lui-ui` cookie. Without the script two links on the divider move it one step
  (omitted at a limit). With it the `role="separator"` takes the focus, drags by pointer
  capture and answers the arrow keys, Home and End; letting go puts the size in the URL
  with `history.replaceState` and requests that page (`keepalive`, one request at a time)
  so the cookie has it. Kept different from the plan: links, not a form post. A size is
  view state like an open tab, which the library already changes by a GET link through
  `UiState`; a post would have needed a route in every app. Kept different from shadcn/ui
  Resizable: two panes and a vertical divider only (no nesting, no horizontal divider),
  and under 30rem the panes stack with no divider. The script grew by 1.9 KB, so its
  budgets went from 16 to 18 KB served and 20 to 22 KB of source. `.start`/`.end` were
  taken by Cluster's switches, hence `.first`/`.second`. Also fixed here: today's title
  on the schedule block failed contrast in dark mode (axe), now `--lui-brand-11`. The
  root is not a swap root (the reviewer's point): the script sets the size itself, and a
  swap root would have taken over every link and form inside the panes.

## M54 · `examples/admin`, an Axum-only admin panel

- [x] Users, roles and an audit log over SQLite, on the blocks; `tests/pages.rs`; in CI,
  the examples gallery and README.
  Done: `examples/admin`, a workspace member outside `default-members` (`cargo run -p
  admin`, port 3002). Axum handlers, `sqlx` 0.9 over SQLite (the version SeaORM already
  locks, so no second driver), Argon2id passwords, sessions as rows behind an `HttpOnly`
  cookie and an `Admin` extractor. Pages: sign-in (`auth_page`), users (`list_page` with
  search and counted status filters, `record_page` with Delete behind its dialog, a form
  with a role select and a switch), roles (a dialog holding the form, a confirm dialog per
  unused role), the audit log (`list_page`, read-only) and settings (`settings_page`).
  The first start seeds ten users and four roles with fixed dates. `tests/pages.rs` has
  six tests over an in-memory database and takes nine Blitz shots (`admin-*.png`); the
  demo's `/examples` shows seven of them under a second heading. CI needed no new job:
  the workspace test and clippy runs include the crate. Kept simple on purpose, and said
  in its README: the cookie has no `Secure` (it must work on `http://localhost`), there is
  no rate limit on sign-in, and roles are data, not permissions.

## M55 · First users

Planned on 2026-12-29: the repository had no users (not on crates.io, no stars) and the
README did not let a Loco user reach a first page. No new component is started until three
people outside the repository have run the quickstart.

- [x] README for a Loco user: one pitch, a screenshot of the example app, the quickstart,
  one code example, why, then everything else as links.
  Done: 660 lines to about 150 plus the generated matrix, folded in a `<details>`. "Run the
  demo", "How to read this crate" and "Layout" moved to `.github/CONTRIBUTING.md`; page
  weights and click-to-paint to `docs/latency.md`; CSP, cookies and cross-site posts to the
  new `docs/security.md` (`/docs/security`); "How the script works" to `docs/state.md`; the
  per-feature table to `docs/start/any-server.md`. The crates.io and docs.rs badges are out
  until the publish. The pitch says what Loco 1.0 changed as its docs and changelog put it:
  `generate scaffold` writes a JSON API (and React pages with a `frontend/`); Loco still
  renders Tera views.
- [x] The quickstart run as a stranger: both CLIs installed from scratch, `cargo lui new
  my_app --loco`, a scaffold, `cargo loco start`, then sign-in, list, create and a bad form
  by `curl`.
  Done: it failed at the scaffold. `loco new` gives Loco 1.4, whose generator moved to
  Tera 2 in 1.3, and the templates were Tera 1 (FINDINGS M55). The templates are ported, the
  `loco` feature asks for loco-rs 1.3, the workspace and the installer fixture lock 1.4, and
  `cargo lui scaffold --parent` writes the parent into the app's controller template for the
  run, since Tera 2 has no `get_env`. `loco-templates/new/axum/Cargo.toml` is now
  `Cargo.toml.t`: cargo read it as a manifest in the git dependency and printed an error on
  every command in a new app. Measured on a laptop: 36 s for Loco's CLI, 56 s for
  `cargo-lui`, 90 s for the first scaffold (it compiles the app); the README says "about
  five minutes".
- [x] One set of facts: the script is 18 KB as served, 5.7 KB gzipped (README, launch draft,
  `docs/loco.md`, `docs/comparison.md`, `docs/audiences.md` and BLOCKED.md said 12, 11, 3.6
  and 4.3); the crate description no longer says "shadcn look"; `loco` is the fifth keyword.
- [x] `docs/launch-post.md` rewritten Loco first, with the Pages link.
- [ ] Yours: the GitHub description and topics (`loco`, `axum`, `maud`, `ssr`, `no-js`,
  `components`), and Discussions on.
- [ ] Yours: hand the quickstart to two or three Loco users before any public post; what
  stops them goes back into the box above.

## M56 · A demo with no dead ends

Planned on 2026-12-30: the live demo is a static export, so every form post answered 405 and
sort, paging and filter links reloaded the page or went home; 55 of 100 builders wore a
"beta" badge; the owner asked for the golden-ratio spacing of the `phi-design` skill.

- [x] The export disables what needs the server.
  Done: `demo/src/offline.rs`, called from `snapshot.rs` on each exported page, so the real
  server and the library are untouched. A form that posts or queries becomes
  `method="dialog"` with no `action`, its submit buttons `disabled` with a `title`; a link
  to a URL that was not exported loses its `href` and gets `aria-disabled="true"`. One
  "Needs the server" tag ("Necesita el servidor") per form or group of links, merged when
  two would sit side by side; a lone icon link gets the tooltip only. Dialogs, popovers,
  disclosures, tabs by `<details>` and tooltips still work. The snapshot test fails on a
  `method="post"`, `method="get"`, `action`, `formaction` or root-relative `href`/`src` in
  an exported page, and on a page with none of the tags.
- [x] No status badge in the demo.
  Done: the "beta" badge is gone from the page title, the home index and the props tables.
  `Status` stays in `props`, `spec/components.json` and the README matrix;
  `no_page_shows_a_status_badge` replaces `beta_builders_are_marked`. The `Badge("Beta")`
  on the badge and theme pages is sample content and stays.
- [x] Golden-ratio spacing in the tokens.
  Done: `layout::SPACE_STEPS`. The names stay, the values are Fibonacci steps of the unit:
  `--lui-space-1` to `-16` are 4, 8, 12, 20, 32, 52, 84, 136 and 220px (were 4, 8, 12, 16,
  24, 32, 40, 48, 64), still multiples of `--lui-space`, so density and a custom unit scale
  them. Every rule that used 32px keeps it (now `space-6`); a rule that used 24px takes 20
  or 32 by its role (card padding and grid gaps 20, between blocks 32, between sections 52,
  the smaller step when unsure). Checked in Firefox on all 104 pages before and after: page
  overflow and elements past the viewport measured at 1366, 768, 390 and 320, and every
  pair of shots read at 1280 and 390. Nothing overflows or clips. What did not take the
  larger step, because the page grew loose with it:
  - form field gap, dialog and drawer padding, record fields, steps, chart figure margin,
    the empty rows of palette and combobox, the size 3 callout: 20, not 32;
  - upload, wizard, toast, billing rows and the dialog's actions: one step down;
  - the demo stage's padding: 32 wide (was 40) and 12 under 40rem (was 16), so a preview
    keeps its width on a phone;
  - `section.rs` keeps its literal 24, 40, 64 and 80px: they are Radix's section sizes and
    the page names them;
  - the 246 literal lengths inside component CSS (control heights, cell padding, icon
    sizes) are not on the scale and were not touched; dense parts (table cells, menus,
    tabs, pagers, calendar) use steps 1 to 3, which did not move.
  The type ramp is unchanged. The demo frame is 85rem (1360px) wide, was 84.
- [ ] Yours: push, so the Pages workflow publishes the new export.

## M57 · What an outsider checks before adopting

Planned on 2026-12-30, from a review of the repository as someone choosing a component
library for a Loco or Axum app would read it. In the order the gaps would stop them. Boxes
marked "auto" need no decision and are worked top to bottom; "Yours" wait on the owner.

- [x] auto · A stability policy in `docs/stability.md` (served at `/docs/stability`, linked
  from the README): what a breaking change is (builder signatures, class names, markup a
  test or stylesheet can select, token names and token values), that a change of look ships
  only in a minor release with a CHANGELOG entry, and what `beta` allows. The M56 spacing
  change is the worked example.
  Done: `docs/stability.md`, at `/docs/stability` and linked from the README's status
  paragraph. It lists what is breaking (stable builders, class names, selectable markup,
  token names, query and cookie names, i18n keys, MSRV and dependency ranges), says a change
  of look ships only in a minor release with the old and new values, what `beta` allows,
  what is never promised (whitespace, layer internals, script internals, pixels), and one
  minor release of `#[deprecated]` before a removal. These are promises in the owner's
  name: read them before the next release and strike what you will not keep.
- [x] auto · The browser check in Chromium and WebKit as well as Firefox.
  `scripts/browser-check.mjs` speaks WebDriver, so it takes the driver and browser from the
  environment (`chromedriver`, `safaridriver` or WebKitGTK's `WebKitWebDriver`); CI runs it
  as a matrix. A check that only one engine can pass is skipped there by name with the
  reason, and the gap goes in FINDINGS. `pages` needs Firefox and Chromium; WebKit reports
  until it is steady.
  Done: `BROWSER=firefox|chrome|webkit` picks the engine (`DRIVER_BIN` and `BROWSER_BIN`
  name a driver or browser off PATH); `ALL=1` goes on past a failure and lists them all;
  `skip(name, why)` prints a check an engine cannot pass. Chrome 159 passes 128 of the 129
  assertions unchanged, axe on every route among them; the one skipped there is the index
  prefetch (FINDINGS, M57). CI's `browser` job is a Firefox and Chrome matrix and `pages`
  waits for both; the weekly run has both. WebKit is not done: there is no WebKitGTK driver
  on the development machine, so `browser-webkit` is a new job that only reports, and its
  MiniBrowser path is a guess until the first run.
- [ ] auto · WebKit, after the first push: read the `browser-webkit` report, fix the job if
  the driver or browser path is wrong, then fix or skip by name each difference and move
  it into `pages`' needs.
- [x] auto · A browser support table in `docs/browsers.md`, generated from the `Cap` list and
  each component's "Platform features" header: per component, the first Chrome, Firefox and
  Safari version with the full behaviour, and what an older one gets (the fallback). A test
  keeps it in step with the headers, like the README matrix.
  Done: `spec::browsers_markdown()` writes `docs/browsers.md` (at `/docs/browsers`, linked
  from the README) on `spec write`, and `browsers_page_is_generated_from_this_spec` keeps
  it in step. Per component: the newest baseline among its features for each engine, "not
  yet" where the engine lacks one (13 rows), and the fallback. Above the table, what is
  promised and what is tested, and that the Safari column is read from compatibility data,
  not measured. It is generated from `SPECS`, not from the `//!` headers: the README
  matrix test already ties the two together.
- [x] auto · A scheduled CI job (weekly): `cargo update`, then the installer test against the
  newest Loco, the workspace tests on the newest stable Rust, and the browser check on the
  runners' current browsers. It opens an issue when it fails. This is the job FINDINGS M55
  asked for; it would have caught the Tera 2 break, the Rust 1.101 messages and the Firefox
  162 click a month earlier.
  Done: `.github/workflows/weekly.yml`, Mondays and on demand: `cargo update` in the
  workspace and in the installer fixture, then four checks side by side (workspace tests,
  the installer test with its scaffold, the browser check, `cargo deny`). A failing check
  opens the issue "Weekly check failed: <check>" or comments on the open one. Not run yet:
  a schedule starts only from the default branch, so its first run is after the push.
- [x] auto · `deny` is in `pages`' needs or reports on its own schedule, so an advisory does
  not sit red for a month beside a green deploy. Dependabot covers `cargo` as well as npm.
  Done: `deny` stays out of `pages`' needs, as the comment there argues, and is the fourth
  check of the weekly run, read against the committed lockfile, so an advisory becomes an
  issue within a week. Dependabot already covered `cargo` (monthly); nothing to add.
- [x] auto · Loco with Tera: find out and write down whether one component can be used in an
  app that keeps its Tera views (a Tera function that renders a builder, or a Maud fragment
  passed into the template context). If it works, `docs/start/loco.md` gets the recipe and
  the example app one Tera page that uses it; if it does not, the page says so first, with
  what moving a view to Maud costs.
  Done: it works with a fragment in the context and no new API. The controller takes
  `ui: Ui`, renders the component to a string and passes it in `data!`; the template prints
  it with `| safe`, links `layout::stylesheet_url()` and prints `caps::beacons` and
  `enhance::script_tag`. `docs/start/loco.md` has the recipe ("An app that keeps its Tera
  views") with what the template does not get (the app's `Look`, the flash, the title) and
  what moving the view to Maud costs; `docs/loco.md` points to it. The example app has
  `/about` on Loco's Tera engine with a sortable table and a dialog; its test follows the
  sort link and checks both dialog variants. Seen in Firefox: styled by `/lui.css`. Blitz
  shows it unstyled, since the test harness does not fetch a linked stylesheet. A Tera
  function per component stays left out, for the reasons in `docs/loco.md`.
- [x] auto · Stable first. Pick the twenty builders an app cannot do without (button, input,
  form, table, dialog, card, tabs, toast, select, pagination and the rest by use in the two
  example apps), run `component-reviewer` and the look check on each, fix what they find and
  mark them `stable`. The README leads with those; the rest are listed as beta.
  Done: the twenty are button, input, select, combobox, form, table, pagination, stat,
  badge, empty_state, dialog, popover (`Menu`), tabs, flash, toast, card, stack, cluster,
  grid and split. Nineteen were already stable; pagination moved from beta. Four
  `component-reviewer` runs gave 62 FAILs; the defects among them are fixed:
  - Dialog: a dialog the server opened (`?dialog=<id>`) could not be closed without
    invoker commands, since its close links went to `#` and the `open` attribute stayed.
    They now link to the page without the parameter.
  - EmptyState: `.link()` and `.action()` kept only the last call, so the demo's first
    link never showed. Both are adders now; the first action is the primary button.
  - Stat: "up", "down" and "unchanged" for screen readers were English literals; they are
    `Text::TrendUp`, `TrendDown`, `TrendFlat`, with Spanish in the demo.
  - Tabs: the swap id goes through `enhance::swap_id`; size 1 has the smaller text its
    doc promised; titles are 44px tall on a coarse pointer.
  - Menu: a submenu opener in the `<details>` fallback stayed 32px on a coarse pointer; a
    long label widened the menu past the viewport.
  - Long unbroken text (an address, a file name) now wraps in card headings, toasts,
    flash messages, field labels, help and errors, the empty state, stat tiles and dialog
    titles; a button is never wider than its container; a split's side can shrink.
  - Table: sort links, column chooser items, the detail summary and "clear" are 44px on a
    coarse pointer; `total` is listed as an item. A linked badge has a 44px hit area.
  - Headers: grid, split, flash, combobox, select, stat, empty state, popover and card
    name their library and browser versions and no longer describe old behaviour; the
    form's `inline` doc said 40rem where the CSS has 30rem.
  Measured in Chrome at 320 and 1280px on the sixteen pages that show them: no sideways
  overflow. Kept as they are, with the reason in FINDINGS (M57): tabs and table write
  the wide layout as the base; dialog and toast use a viewport query; input's root is
  `lui-field` and toast's parts are `lui-toast-*`; table spans four files; table's
  checkboxes and export links are hand-written; select, combobox and the radio group
  have no `.id()`; a `.get()` form does not fill itself from the query; combobox needs
  the caller's swap root and shares tag input's chip CSS.
- [x] auto · A threat model for what `cargo lui auth` generates, in `docs/security.md`:
  password hashing parameters, session cookie flags, session fixation and expiry, CSRF on
  the forms, sign-in timing, rate limiting (absent or not), and what the app owner must
  still do. Tests for each claim in `tests/install.rs`. Found weaknesses are fixed in the
  templates, not only written down.
  Done: `docs/security.md` has "The account pages `cargo lui auth` writes": a table of
  twelve threats that hold and a list of nine things that do not and are the owner's (rate
  limiting first, then the unrevoked JWT). It says it is a threat model, not an outside
  audit. Three weaknesses fixed in `loco-templates/auth/` and the example app: sign-up and
  reset accepted a one-character password (now 8, `MIN_PASSWORD`, checked on the server);
  an unknown email answered sign-in without running Argon2 (now one run, like a wrong
  password); a magic link signed in on GET, so a mail scanner spent it, against convention
  6 (now GET shows a button and the POST signs in; new view `magic_confirm`). The tests
  are in `examples/loco-app/tests/pages.rs`, not `tests/install.rs`: that is where the
  generated code runs behind Loco's router, and `install.rs` already fails when the
  templates drift from it. Not fixed, written down: no rate limiting, sign-out does not
  revoke the token, "That email is taken", mail sent before the answer, verification on
  GET. Those need a store or a product decision the template cannot make.
- [x] auto · Beside other tools: a page each for Tailwind (the cascade layers mean utility
  classes win; which preflight rules collide), htmx and Alpine (swap roots, what
  `enhance.js` listens for, how to turn one off), with a test page per tool in the demo's
  test suite that loads both and fails on a console error.
  Done: `docs/beside.md` (`/docs/beside`), one page with a section per tool, since the
  three rest on the same two facts (the layers, and a script that only listens on
  `document`). Measured with Tailwind 4.3.5, htmx 2.0.11 and Alpine 3.17.6. Found:
  Tailwind's Preflight beats the components (its `base` layer is declared after the
  library's), so the page says to import Tailwind without it, and then utilities win and
  nothing else moves; `hx-boost` made a link in a swap root fetch twice, fixed in
  `enhance.rs` (a click another script has cancelled is left alone, as submits already
  were); standard Alpine and `hx-on:*` are refused by `script-src 'self'`, so the page
  names Alpine's CSP build. Kept different from the box: the demo ships one script, so
  there is no demo page that loads a second one; `scripts/browser-check.mjs` puts each
  tool into a demo page, as it does axe, and fails on an uncaught error, a rejected
  promise or a policy violation. The three are exact-pinned dev dependencies of `scripts/`.
- [x] auto · `lui!` in the editor: measure what rust-analyzer gives inside the macro
  (completion of setters, go to definition, the position of an error) and record it in
  `docs/ergonomics.md`. Where spans can be improved in `loco-ui-macros`, improve them; the
  `trybuild` files pin the result.
  Done: `docs/ergonomics.md` has "`lui!` in the editor", measured at fourteen positions
  by driving rust-analyzer 1.101 over LSP on a throwaway test file (kept short: the page
  has a 96 KB budget). Hover, go to definition and the
  position of an error are exact for components, setters and items; setter and item
  completion works once a letter is typed. Two gaps, both in how rust-analyzer completes
  inside a macro, written down and not fixed: nothing on an empty place before `;`, and
  no completion of component names (the macro turns `Button` into `button`). No span in
  `loco-ui-macros` needed changing, so no `trybuild` file changed. A flat module of
  builder names would give name completion; not built, it is a hundred items for one row.
- [x] auto · The compiler-message tests no longer break with each Rust release: pin them to
  the MSRV toolchain in CI, or normalise the context lines, so `test` fails only when the
  macro's own message changes.
  Done: the messages are pinned to one release, named in `loco-ui-macros/tests/ui/RUSTC`
  (1.101). On another compiler the test prints why and skips; CI's `test` job installs
  1.101 for this one test and sets `LUI_PINNED_RUSTC=1`, which makes a mismatch a failure,
  so the cases cannot go unrun. Normalising the context lines was the other way; it would
  have hidden a real change in where an error points.
- [ ] Yours: publish to crates.io (BLOCKED.md, "The publish itself"). Until then there is no
  semver, no `cargo update` and no docs.rs page, and it is the first thing a visitor checks.
- [ ] Yours: a hosted demo server where forms, sorting and uploads work (BLOCKED.md, M26
  launch). The static export stays as the fallback. Needs an account on a host and a
  decision on resetting state; the `Dockerfile` and the reset job are auto once you choose.
- [ ] Yours: an outside security review of the generated auth code, after the threat model.
- [ ] Yours: cut the surface. If the twenty stable builders are what you will support, say
  which of the other eighty are experiments that may be removed.

## M58 · What still stops an outsider

Planned on 2026-12-31, from what M57 wrote down and kept. "auto" boxes need no decision and
are worked top to bottom; "Yours" wait on the owner. Each box is one local commit; nothing is
pushed, published or posted without the owner's yes.

- [x] auto · Close the convention gaps left in the twenty stable builders (FINDINGS, M57):
  `.id()` on select, combobox and the radio group; a `.get()` form fills itself from
  `ui.params`; combobox emits its own swap root and its own chip CSS; tabs and table write
  the narrow layout as the base; a bare checkbox in `Input`, so table stops hand-writing
  one. Each is a breaking change in a stable builder and gets a migration note in the
  changelog, as `docs/stability.md` asks.
  Done: new setters `Select::id`, `RadioGroup::id`, `Combobox::id` and `Combobox::target`;
  the ids without them did not move. A `.get()` form reads the request's query for a field
  with no value of its own (`.values(..)` wins; password and file fields are skipped). The
  combobox root is `id="lui-combobox-<name>" data-lui="swap"` and its chips are
  `lui-combobox-chip` alone, with their own CSS; `.target(id)` hands the update to a root
  of the caller's, which `examples/loco-app` needed for its notes list. Tabs and table CSS
  are narrow first. `ui.checkbox(..).hide_label()` is the bare control and the table's two
  checkboxes are built from it, markup unchanged. Found on the way and fixed: vertical
  tabs never stacked (the rule styled its own container), and a narrow table hid the edit
  box of a low-priority column. Kept: the table's CSV and JSON links are still plain
  links, and `docs/examples/` shots were not retaken. Four **Breaking** notes in the
  changelog. Checked with the unit tests, Blitz and the Firefox browser check at 400, 1000
  and 1400px; Chrome and WebKit run only in CI.
- [x] auto · `cargo-semver-checks` in CI on the three published crates, so "stable" is
  enforced by a tool and not by a document. State the MSRV and the Loco and Axum versions
  supported, and test the oldest of each in CI.
  Done: `scripts/semver.sh` runs `cargo-semver-checks` on `loco-ui`, `loco-ui-caps` and
  `loco-ui-macros`. The `semver` job runs it on every push and pull request against what
  was there before and blocks (it was pull requests only, two crates, `continue-on-error`):
  a break fails unless the same commits add a "**Breaking**" bullet to the changelog, which
  is the rule `docs/stability.md` already had. `--release` is the stricter form for the
  `release` skill: against the last release, a break passes only when the version says
  minor. Run against the "Release 0.2.0" commit it found one break, `Component::Resizable`
  added to an exhaustive enum; `Component`, `Icon` and `caps::Cap` are now
  `#[non_exhaustive]` (a **Breaking** note in the changelog). `docs/stability.md` has
  "Supported versions" (Rust 1.88, 1.94 with `loco`; Axum 0.8; Maud 0.27; Loco 1.3 or
  newer) and "How it is enforced". The new `oldest` job tests `ci/oldest-axum` (Axum 0.8.0,
  Maud 0.27.0, Rust 1.88) and `ci/oldest-loco` (Loco 1.3.0, Rust 1.94), two crates outside
  the workspace with exact pins; both passed locally on those toolchains with warnings
  denied. `pages` needs `oldest` and `semver`. Kept different from the plan: no
  `-Z direct-minimal-versions` job, because exact pins in a manifest say which versions
  are tested and need no nightly. Not done here: the manifests still say 0.2.0 although
  the tool and the changelog both say the next release breaks; which version is published
  first is the owner's (BLOCKED.md).
- [x] auto, then Yours · Shrink the surface. 54 of 100 builders are beta. For each:
  graduate it (reviewer plus browser measurement, as M57 did), move it behind a cargo
  feature, or delete it. auto: the list with a recommendation per builder, the graduations
  and the feature. Yours: which are deleted; nothing is deleted before you answer.
  Done so far (the box stays open for the deletions): each of the 54 went through
  `component-reviewer`. Twenty graduated after their findings were fixed: `heading`, `text`,
  `link`, `kbd`, `code`, `spinner`, `banner`, `steps`, `error_summary`, `description_list`,
  `checkbox_group`, `number`, `search`, `sidebar`, `app_shell`, `auth_page`, `record_page`,
  `settings_page`, `list_page`, `error_page`; 66 of 100 are stable. New setters:
  `ErrorSummary::id`, `RecordPage::id`; renamed: `Search::results_id` to `::aria_controls`.
  The other 34 are behind a new cargo feature, `unstable`, off by default: module,
  `Component` variant, CSS and `props()` entry are compiled only with it. The crate
  depends on itself with the feature as a dev-dependency, so its tests, doctests,
  snapshots and benches cover them as before; the demo, the `cli` feature and
  `examples/loco-app` (chart, dashboard block, toggle group) turn it on; `examples/admin`
  and the scaffold templates use stable builders only and do not. `code` and
  `popover_card` hold a stable and a beta builder each, so there the gate is on the items
  (`CodeBlock`, `Popover`). `spec::SPECS` is data and stays whole, so the generated docs
  list all 100 and mark the beta ones "needs `features = ["unstable"]`". verify.sh and CI
  run clippy on the library alone, where the feature is off. Kept different: the name is
  `unstable` and not `extra`, because `cargo-semver-checks` skips a feature of that name,
  which makes the tool check exactly the stable API. Of the 34, eleven are recommended
  for deletion and wait in BLOCKED.md: `center`, `spacer`, `hover_card`, `marquee`,
  `context_menu` and the six showcase blocks (pricing, inbox, invoice, onboarding,
  billing, schedule). Measured in Firefox by the browser check: no page of the twenty
  scrolls sideways at 320px in either capability variant, and axe passes in light and dark.
  One reviewer fix was undone by it: a banner named "Announcement" instead of by its text
  fails axe's `landmark-unique` with two banners on a page. Not done here: the same in
  Chrome, which needs `chromedriver`; CI's Chrome job runs it on the next push.
  Done: the owner answered on 2027-01-01, delete all eleven, the six blocks included
  (not copy-only). Gone: the five modules and six block files, their `Component`
  variants, CSS, `props()` and `spec::SPECS` entries, snapshots, demo pages and Blitz
  tests, sixteen words from `i18n::Text` that only they used, `marquee` from
  `cargo lui add`, the `--lui-marquee-duration` token, and `MenuItem::group` and
  `::separator`, which only the context menu called. 89 builders remain: 66 stable, 23
  behind `unstable`. `Cap::InterestInvokers` stays in the caps crate (a stable enum) for
  `Button::interestfor`. The changelog says what to write in place of each.
- [ ] auto, then Yours · A live demo with a real server. The Pages export disables every
  form, so a visitor never sees a round trip. auto: a deployable build of the demo and of
  `examples/loco-app` (Dockerfile, health check, reset of seeded data). Yours: the deploy.
  Done but the deploy: `demo/Dockerfile` and `examples/loco-app/Dockerfile`, two stages,
  a user without privileges, `HEALTHCHECK` on `GET /healthz` (plain `ok`; the notes app
  pings its database first). The demo binds `HOST` (default `127.0.0.1`, `0.0.0.0` in the
  image) and holds nothing to reset: uploads are in memory and capped. The notes app got
  `config/production.yaml` (`JWT_SECRET` has no default) and `DEMO_RESET_MINUTES`: seed in
  any environment, name the demo account on the landing page, and delete and reseed on
  that interval (`app::reset`); the demo account keeps a fixed public id so its session
  outlives a reset. `scripts/images.sh` builds both, waits for healthy and asks
  `/healthz`; CI's `images` job runs it. Run locally: 115 and 123 MB, both healthy; in the
  notes container a notebook added as the demo account was gone after a one-minute reset
  and the session still worked. `docs/deploy.md` has the variables. Kept different from
  the plan: the images build with `panic=unwind` and thin LTO, not the workspace's release
  profile, which aborts the process on a panic. Open: the host and the address
  (BLOCKED.md).
- [ ] auto, after a push (Yours) · Safari is read from compatibility data, never measured.
  Make the WebKit CI job block a release once it is green, and record every difference it
  finds in FINDINGS. This closes M57's open WebKit box. The job cannot be run on the
  development machine, so each round needs a push.
- [x] auto · A tutorial that builds one CRUD screen from `cargo loco new` to a sorted,
  paged, validated table in under fifteen minutes, run from nothing in a test like the
  quickstart, plus the same on plain Axum.
  Done: `docs/start/tutorial-loco.md` and `docs/start/tutorial-axum.md`, served at
  `/start/tutorial-loco` and `/start/tutorial-axum` and linked from the README and the
  three start pages. Loco: `cargo lui new --loco`, `generate scaffold book`, a
  `#[validate(range(..))]` rule, the list in the app shell, a test in the controller.
  Axum: the starter, a `books` module by hand (`ui.table_query`, `sort_by`, `page_of`,
  one form for new and edit, 422 with the page on a mistake), a test file. Each page is
  its own test: `the_loco_tutorial_runs_from_nothing` and
  `the_axum_tutorial_runs_from_nothing` (`loco-ui/tests/install.rs`, ignored, run by CI's
  `install` job) read the Markdown, run its `sh` lines and apply its "Create", "replace …
  with" and "add at the end" blocks in an empty directory, run the page's closing
  `cargo test`, then `cargo fmt --check` and clippy with warnings denied. A block that is
  none of those fails the quick test `the_tutorials_are_all_steps`, so no code on the
  page goes unrun. Measured from an empty build directory (`LUI_INSTALL_TARGET`): 20 s
  for Axum, 159 s for Loco, on the development machine; the `cargo install` lines are
  not run by the test (it uses the binary it built, and the fixture in place of
  `loco new`) and are not in those figures. Kept different from the plan: the Axum
  tutorial keeps its books in memory, not in SQLite through `sqlx`, so the page is the
  screen and nothing else; it points at `examples/admin` for the database.
- [ ] auto, then Yours · Accessibility beyond axe. auto: a keyboard-only walk of the twenty
  stable builders in the browser check (focus order, focus return after dialog and menu
  close, visible focus), and a written screen-reader test script. Yours: running that
  script by hand.
  Done but the run by hand: the walk covers all 77 component pages, not only the sixteen
  that show the twenty, under both capability variants (20 243 Tab stops in Firefox). Added
  to `scripts/browser-check.mjs`: the first visit of each control comes in document order;
  each stop shows focus (an outline of 2px or more on the control or what is drawn in its
  place, or a shadow, border, background or stroke that focus changed); dialog, menu,
  drawer, popover card, context menu, hover card and palette are opened with Enter and
  put focus back on their button after Escape; Arrow Down moves into the menu; the menu's
  `<details>` fallback does the same through the script. Nothing failed in a component.
  Kept different: the range slider is let through by class (its ring is on the thumb,
  which computed style cannot read), and a dialog without invoker commands has no focus
  return to assert (FINDINGS). `docs/screen-reader.md`: 54 steps for NVDA with Firefox and
  VoiceOver with Safari, a column to fill in for each, not served by the demo. The box
  stays open until the owner has run it (BLOCKED.md).
- [x] auto · Fix `scripts/look.sh` on the development machine (`firefox --headless
  --screenshot` hangs; drive it through WebDriver as `browser-check.mjs` does), then run
  the real look check on the twenty against their reference libraries, which M57 replaced
  with a measurement.
  Done: `scripts/look-shot.mjs` takes the shots through geckodriver, one headless Firefox
  per colour scheme kept for all its pages, the preferences that were in `user.js` passed
  as capabilities. A WebDriver window stops at 500px, so the viewport is set through
  WebDriver BiDi (`browsingContext.setViewport`), which gives a true 420. `look.sh` keeps
  its page list and arguments; `--only` now takes several names with commas, and it says
  so when the demo does not start. Fifteen pages, 105 shots, take 32 seconds (it was up to
  90 seconds a shot). The check was then run on the fifteen pages that show the twenty:
  every shot read against its reference. Fixed: the table's frame is one surface (its
  sticky columns painted `--lui-bg` over a panel of another colour, and the edge shadows'
  covers left a strip); vertical tabs, stacked in a narrow container, take the width with
  the rule under the titles; a card's header action stays beside a short title in a
  16rem card; a file field's text is centred in the control; and, off the list, the
  selected colour preset shows its colour. Kept different, each on purpose or recorded in
  FINDINGS: controls are 36px where Radix size 2 is 32px (the scale in `layout.rs`);
  select arrows are the browser's triangle; the pagination gap is a text ellipsis; the
  default tabs are a segmented strip, the underline variant is the Radix match; a card's
  padding is Radix size 3; the combobox has a Search button (the no-script path) and its
  chips sit outside the field. Not seen by a still: hover and focus, an open menu, a
  toast, the modal dialog (the shot is the server-opened one, in the flow).
- [x] auto · An upgrade path: what `cargo lui` does to an app that already ran `install` or
  `auth` on an older version, tested on `tests/fresh-loco-app`.
  Done: until now a file an older version wrote looked the same as one the owner edited:
  both differ from the new template, so both were kept and an upgrade did nothing.
  `install` and `auth` now write `.cargo-lui` in the app (a hash and a path for each of
  the six files they own) and print `upgraded` for a file whose hash is still the recorded
  one, `kept` for an edited one. An app from before the record is recognised by
  `loco-templates/history.txt`, the hash of every version of each template since the
  first (35 lines, from `git log`); a unit test fails when a template changes and its hash
  is not added. `install` also moves the `loco-ui` git pin it wrote to its own commit
  (`edit::pin_dependency`); a path, version, branch or fork stays. Nothing is stamped
  into the files: the controller template must start with the `parent` line. Tests in
  `tests/install.rs`: an older install is upgraded, an edit kept, the dry run writes
  nothing, the pin moves, a path dependency stays. Not covered: code a scaffold already
  generated, which is the app's (`docs/loco.md`, Upgrading).

## After the publish (waits on the owner's `cargo publish`)
- [ ] README "Install", `docs/loco.md` and the `cargo lui install` git `rev=` pin switch to
  the crates.io version (`cargo add loco-ui --features …`); the "not on crates.io yet" line goes.
- [x] CI `semver` job compares with the published 0.2.0 (`--baseline-version 0.2.0` instead
  of the base branch) and loses its `continue-on-error`.
  Done in M58 without the publish: the job blocks on every push, and
  `scripts/semver.sh --release` compares with the newest `v*` tag once the publish is tagged.
- [ ] Tick M13 box 4 (the publish); tag `v0.2.0`.
- [ ] Launch (M26) and the Loco link (M29), both outward: the owner posts, from
  `docs/launch-post.md` with the Pages link.
- [x] One snippet style for `/counter`, `/wizard`, `/palette` (the open box under M32's
  follow-ups), once the owner answers the `lui!` builder-mode question in BLOCKED.md.
  Done: M48.
