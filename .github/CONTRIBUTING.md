# Contributing to loco-ui

The full rules are in [`CLAUDE.md`](../CLAUDE.md), written for people and coding agents
alike. This page is the short version.

## Before you open a pull request

```sh
scripts/verify.sh        # format check, clippy, tests, the <script> grep
```

CI also runs clippy at every feature level, rustdoc, the docs.rs build, the 1.88 MSRV check,
the oldest Axum and Loco supported (`ci/`), `cargo-semver-checks` (`scripts/semver.sh`: a
break in the Rust API needs a "**Breaking**" bullet in the changelog in the same push),
`cargo package`, `cargo deny`, the installer test and headless Firefox. You do not need to
run those locally.

Never format Rust by hand: run `cargo fmt --all`. Blitz screenshots land in the untracked
`target/shots/`; only the gallery copies in `docs/examples/` are committed, and only on purpose.

## The rule that matters most

Every page works with JavaScript off. The one script, `loco-ui/src/enhance.rs`, only makes
swap roots update in place; a test fails if any page ships another `<script>`.

## Component conventions, in short

1. One component, one file `loco-ui/src/<name>.rs`, registered in `lib.rs`.
2. The file starts with a `//!` header: what it does, platform features with browser
   versions, what it does not do without script, the fallback, and a runnable example.
3. CSS sits beside it as `pub const CSS` and is added to `stylesheet()`. Colours come only
   from the `--lui-*` tokens in `layout.rs`.
4. The root element has one `lui-<component>` class; parts use `lui-<component>-<part>`.
5. A builder holding `&Ui`, reached as `ui.<name>(required…)`, with one chained setter per
   option, each listed in `PROPS`. The header example ends with the same call in `lui!` and
   an `assert_eq!` on the HTML.
6. Server state travels in a cookie or the query; changes are a `<form method="post">` and
   a redirect, never a GET with side effects.
7. Update the README feature matrix (`cargo run -p demo -- spec write`) and `docs/dev/FINDINGS.md`
   when a component or its fallback changes.
8. Build parts from the primitives (`ui.button`, `ui.input`, `ui.badge`, the layouts),
   never a raw `<button>` or visible `<input>` with its own CSS.
9. Responsive means container queries at the three breakpoints in `layout.rs`; nothing
   overflows sideways at 320px.

Every library change also lands in the demo (`demo/src/routes/`) in the same commit, with
a new route added to `PATHS`.

## Adding a component

Follow the nine conventions above; the tests in `loco-ui/src/lib.rs` check most of them and
name the one you missed. A `new-component` skill under `.claude/skills/` (ROADMAP M44) will
walk through them as a checklist.

## Run the demo

```sh
cargo run -p demo      # http://127.0.0.1:3000: every component live on the index, a sidebar of them on every page
cargo dev              # same, restarted when Rust source changes (cargo install cargo-watch)
cargo test             # includes: only the enhancement <script> on any route, and Blitz layout tests
scripts/verify.sh      # fmt + clippy -D warnings + tests + <script> grep; --full adds the Blitz
                       # screenshots; CI adds every feature level, the installer test, rustdoc
                       # and the Firefox check
scripts/snapshot.sh    # static snapshot of every page into target/site/ (no script, relative links, a banner)
```

The index is a gallery: every component rendered live on a small stage, in groups (overlays,
disclosure, navigation, input, feedback, server state), under its name, which links to its
page, and one line on what it is for. Each is the same call its page shows: a function beside
the route (`PREVIEWS` in each `demo/src/routes/<group>.rs`) that the page calls around its
`// code:` markers and the index calls too; dialogs, drawers and toasts show their trigger. A
sidebar lists every component under its group on the index and every page, the current one
marked `aria-current="page"`; below 60rem it folds into a `<details>` above the page, with no
script.
A component page shows the live component with the code that drew it joined underneath: the
lines between `// code: <href>` and `// end code` in `demo/src/routes/`, cut from those files at
compile time so the page and the code cannot drift, and highlighted on the server by
[syntect](https://crates.io/crates/syntect), a dependency of the demo only, coloured with the
`--lui-*` tokens. To show more of a handler, move its markers.

Under the code, every builder on the page has its props table, generated from its `PROPS`. For
17 builders (button, badge, alert, card, input, chart, …) the table is a playground: a GET form
with a control per switch, text or number prop that re-renders the component with the chosen
props and writes the matching `lui!` line (`demo/src/playground.rs`). It works with script off
(the choice is in the URL, `?pg.Button.primary=true`), and the enhancement script swaps it in
place. Builders fed lists, rows or markup keep a read-only table.

Below the props, each component page says when to use it and, from the library itself, the
browser versions it needs (`spec::SPECS`), its accessibility, what it does without script
and its fallback (its `//!` header) and its anatomy (the classes its CSS styles, with the
tokens each reads). Links above the stage show it in both themes, at a narrower width, or
without the script. The demo is also the docs site: getting started at `/start`, the guides
in `docs/` at `/docs/<name>` and `CHANGELOG.md` at `/changelog`, rendered from the Markdown
(`demo/src/docs.rs`, pulldown-cmark), and `/search` over components, props and docs
headings, which the command palette in the header searches from every page.

`loco-ui-test` renders every route through [Blitz](https://github.com/DioxusLabs/blitz)
(Stylo + Taffy + vello_cpu, no script engine) and writes a PNG per route and capability level
to `target/shots/` (not tracked), which is also the proof that every route works with no script. What Blitz
cannot render is listed with issue links in `docs/dev/FINDINGS.md`. `scripts/browser-check.mjs` drives
headless Firefox through geckodriver to check the enhancement script (in-place counter, tabs,
search as you type, in-place table sort, wizard steps, live range output, theme).

## How to read this crate

- One component = one file in `loco-ui/src/`. Each starts with a `//!` header: what it does,
  the platform features it uses (with browser baseline), the fallback, a usage example.
- One import, `use loco_ui::prelude::*`. Every component is a method on `Ui` returning a
  builder: required arguments in the call, everything else a chained setter named after what
  it changes (`ui.dialog("Delete account").title("Delete account?").danger()`). Setters such as
  `.required()`, `.icon(..)`, `.badge(..)` apply to the item added last (a field, a menu item, a
  tab). Ids come from the label; state (`?tab.x=`, `?dialog=`, `?page.<id>=`, `?sort.<id>=`) is read
  from `ui`, so a route passes only what the page says differently. No macros beyond `html!`
  and `lui!`. `docs/api.md` has the rules (form controls take `(name, label)`, one word per
  concept), the few exceptions with their reasons, and the renames of M32. M32 also wrote three
  pages from the docs alone and fixed what got in the way (forms that hold any control,
  `Page::invalid()`, `Posted`, the flash that shows itself, layouts and markup blocks in `lui!`,
  `ui.table_query` with `sort_by`/`page_of`, rows from tuples): the demo's visible snippets went
  from 460 to 436 lines while showing more (the forms now sit inside them), and its route files
  from 2,614 to 2,384 lines. Measured again on 2026-10-14 (M44), after later pages such as
  `/table/minimal` and the description list: 502 snippet lines in 57 blocks, route files
  2,580 lines.
- Primitives come first: `ui.button`/`ui.link_button`, `ui.input`/`ui.checkbox`/`ui.switch`/
  `ui.radio_group`, `ui.badge`, `ui.card`, `Icon` (32 Lucide shapes as inline SVG),
  `ui.avatar`, and the layouts `ui.stack()`, `ui.cluster()`, `ui.grid(min)` (their content is
  `.body(..)`, a block in `lui!`: `Stack gap=6 { .. }`) and `ui.split(side, main)`, with
  `.gap(n)` on a `--lui-space-*` scale. Components are built from them (`ui.form`
  renders its fields through `input.rs`), and so can yours: `docs/components.md` writes one in
  about 30 lines (an extension trait on `Ui`, `impl Render`, a CSS const passed to
  `Page::css`), and its code runs as a doctest.
- `Caps` is server-side feature detection with no script: `@supports` beacons set one cookie per
  capability, and each component emits only the variant that browser needs (see `/caps`).
  `?caps=popover,anchor` on any URL forces a set. The protocol is three plain functions
  (`Caps::from_cookie_header`, `Caps::from_query`, `caps::beacon_cookie`); Axum only wraps them.
- Output HTML is semantic with one `lui-<component>` class per root. `curl` any page and read it.
- CSS lives beside its component as `const CSS`. Theming is via `--lui-*` custom properties only
  (two 12-step scales after Radix Colors, `--lui-gray-1…12` and `--lui-brand-1…12`, written in
  oklch and emitted as hex; shadcn/ui's roles alias their steps: `bg`, `fg`, `muted`, `line`,
  `surface`, `card`, `popover`, `secondary`, `accent`, `on-accent`, `primary`, `on-primary`,
  `input`, `ring`, `link`, `danger`, `on-danger`, `ok`, `warn`, plus `radius` and `space`; the
  default is Radix slate and indigo, with system fonts and Radix step-11 status colours, and a
  test holds every text role to 4.5:1 on every surface in both schemes).
  `Tokens::css()` also derives `--lui-radius-sm`/`-lg`, `--lui-shadow-xs`/`-lg` and
  `--lui-overlay` from them; `--lui-font-sans` and `--lui-font-mono` can be overridden on `:root`.
  `layout::Tokens` holds them for light and dark, `ui.page(..).tokens(&t)` applies another set
  once per page, and `docs/theming.md` says what each one affects and which pairs must keep contrast.
  `/components?palette=linen` in the demo is the same index under a second palette.
  `scripts/look.sh` shoots every demo page (light and dark, 1280, 768 and 420 wide) beside the
  reference library page it copies (Radix Themes, shadcn, Origin UI, Tremor, Dice UI, Magic UI),
  for comparing by eye; `--only <name>` shoots one page, `--tag before` writes to its own
  folder, and `--no-ref` skips the reference shots.
  A test fails if any component CSS names a colour instead of a token.

## Where things are

```
loco-ui/src/lib.rs        crate docs, re-exports, stylesheet()
loco-ui-caps/src/lib.rs          Caps bitset, @supports beacons, cookie parsing, /lui/caps route (own crate)
loco-ui-caps/examples/hyper.rs   the beacons on raw hyper, one line per flag
loco-ui/src/layout.rs     page shell + base CSS + beacons
loco-ui/src/stream.rs     Streamed response: DSD slots out of order, in-order fallback (http feature)
loco-ui/src/state.rs      UiState (query + cookie), the flash cookie
loco-ui/src/ui.rs         Ui: caps, theme and UiState in one extractor; ui.flash(), ui.layout()
loco-ui/src/flash.rs      one-shot status banners: levels, stacked, dismiss, auto-hide
loco-ui/src/select.rs     <select> with <selectedcontent> where supported
loco-ui/src/range.rs      <input type=range> with ticks and a server-rendered <output>
loco-ui/src/color.rs      <input type=color> with a swatch of the saved value
loco-ui/src/spec.rs       SPECS: features, per-browser baselines, fallback, needs_js
loco-ui/examples/         render_page (no server), axum_server (--features axum), hyper_server (--features http)
spec/components.json        generated from SPECS (cargo run -p demo -- spec write)
docs/llms.txt               for AI tools: an index of every component, generated with the spec
docs/llms-full.txt          every component in one file: constructors, props, platform, doc header
docs/components/<name>.md   one component's page of llms-full.txt; the demo serves /<name>.md
docs/state.md               how state works with no script
docs/caps.md                how the beacons work, cookie format, the first view, adding a flag
docs/theming.md             every --lui-* token, contrast pairs, a second palette as a Tokens value
docs/components.md          write your own component from the primitives (a doctest)
docs/api.md                 the rules a caller can rely on, the exceptions and why, M32's renames (a doctest)
docs/comparison.md          against maud-ui, htmx + Maud, Leptos and Dioxus; builders against Props
docs/audiences.md           who it is for (public services, strict CSP, low bandwidth, Tor, internal tools) and the proof each relies on
docs/layers.svg             the layers diagram (the demo index follows it)
docs/ergonomics.md          audit of every call site and how M17 makes them shorter
docs/latency.md             what made pages faster, what did not, and the order to apply it to your server
loco-ui/src/<name>.rs     one component each: dialog, popover, tabs, accordion, table, paged_table, wizard,
                            combobox, pager, form, counter, theme, toast, breadcrumbs, skeleton,
                            empty_state, stat, drawer, palette (command palette)
demo/src/lib.rs             PATHS and router(), which merges each group's routes()
demo/src/routes/<group>.rs  Axum routes, ≤15 lines each, one file per index group (overlays, input, table…)
demo/src/site.rs            the component index, the page shell, the index page and the theme switch
demo/src/code.rs            the code under each component page: SOURCES, snippet(), syntect highlighting
demo/src/tests.rs           the no-script test, strict CSP, snippets, state round trips
demo/src/snapshot.rs        the static snapshot for GitHub Pages (scripts/snapshot.sh)
demo/src/llms.rs            llms.txt, llms-full.txt and the .md per component; Accept: text/markdown
.github/workflows/rust.yml  CI jobs; `pages` deploys the snapshot to GitHub Pages
loco-ui/loco-templates/   Loco scaffold overrides: HTML controller + Maud views, Post/Redirect/Get
examples/loco-app/          Loco app (sign-in, scaffolded notes); tests/pages.rs: one script, Blitz shots loco-*.png
examples/admin/             admin panel on plain Axum + SQLite (users, roles, audit log); tests/pages.rs: Blitz shots admin-*.png
loco-ui-test/src/lib.rs   Page: render a route through Blitz, assert layout, screenshot
loco-ui-test/tests/       every route rendered and captured; layout assertions
loco-ui-test/examples/probe.rs   render any HTML file through Blitz, print boxes
docs/examples/              the /examples gallery's Blitz shots of the two example apps
scripts/verify.sh           the local verification pass (CI runs the slow checks)
scripts/check-script.sh     the <script> grep, shared by verify.sh, CI and the commit hook
scripts/semver.sh           cargo-semver-checks on the three crates; `--release` before a release
ci/oldest-axum, oldest-loco the oldest Axum, Maud and Loco supported, pinned; CI's `oldest` job
loco-ui/src/_template.rs.txt  a component skeleton with a TODO per convention (not packaged)
docs/status.md              what is supported, what may change, what is not checked yet
docs/dev/FINDINGS.md        what works, what needs a fallback, what is impossible without JS
docs/dev/ROADMAP.md         the work queue; BLOCKED.md beside it holds the owner's questions
CHANGELOG.md                what each version added; both crates share the version
```

Repo tooling, for Claude Code (plain Markdown that a person or another agent can follow too):

```
.claude/skills/new-component/   add a component: the template, every list to append to, the test behind each
.claude/skills/look-check/      shoot a page with scripts/look.sh, compare with its reference, delete the PNGs
.claude/skills/roadmap-tick/    close a ROADMAP box: the Done note, CHANGELOG, FINDINGS, README
.claude/skills/release/         prepare a release up to, and not including, cargo publish
.claude/skills/bench/, plain-writing/, rust-practices/   benchmarks, prose, Rust rules
.claude/agents/component-reviewer.md   read-only check of one component against the nine conventions
.claude/settings.json           hooks: cargo fmt after a .rs edit, scripts/check-script.sh before a commit
```

## Licence

Contributions are published under the MIT licence in [`LICENSE`](../LICENSE).
