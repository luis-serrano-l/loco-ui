# loco-ui

[![crates.io](https://img.shields.io/crates/v/loco-ui.svg)](https://crates.io/crates/loco-ui)
[![docs.rs](https://img.shields.io/docsrs/loco-ui)](https://docs.rs/loco-ui)
[![CI](https://github.com/luis-serrano-l/loco-ui/actions/workflows/rust.yml/badge.svg)](https://github.com/luis-serrano-l/loco-ui/actions/workflows/rust.yml)
[![MSRV 1.88](https://img.shields.io/badge/MSRV-1.88-blue.svg)](loco-ui/Cargo.toml)
[![MIT licence](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**[Live demo](https://luis-serrano-l.github.io/loco-ui/)** (every component, static snapshot on
GitHub Pages) · **[Source on GitHub](https://github.com/luis-serrano-l/loco-ui)**

**HTML first, script optional** · every page works with JavaScript off, checked in CI by a
script-less renderer ([Blitz](loco-ui-test/tests/demo.rs)) and
[a test that allows one optional script and nothing inline](demo/src/tests.rs) · strict CSP ·
axe-clean: no moderate, serious or critical violation on any demo route, both capability variants,
light and dark ([browser check](scripts/browser-check.mjs), in CI)

**Server-rendered scaffolds for Loco 1.x, zero JavaScript required.** Loco 1.0 replaced its
HTML scaffolds with a JSON API and a React SPA; with loco-ui, `cargo lui install` and then
`cargo loco generate scaffold` write HTML controllers and Maud views instead, `cargo lui auth`
adds the account pages, and every page works with script off.

**Server-rendered UI components for Loco and Axum.** Buttons, forms, dialogs, tables, a
calendar, uploads and a kanban board, written in Maud, in a Linear / Magic UI look (Radix-style colour scales, layered shadows,
gradient accents and CSS-only motion). The HTML and CSS
platform does the interactive work (`<dialog>`, `popover`, `<details>`, forms that post and
redirect). One optional 12 KB script makes those forms and links update the page in place
instead of reloading it; block it and every page still works. On Loco, a scaffold generates
HTML controllers and Maud views for a model. The core is plain functions over strings, so it
also works with any other Rust server.

## Install

loco-ui is not on crates.io yet. Until the publish (0.2.0), depend on the repository:

```toml
[dependencies]
loco-ui = { git = "https://github.com/luis-serrano-l/loco-ui", features = ["axum"] }
maud = "0.27" # `lui!` and `html!` expand to `maud::` paths, so your crate names it too
```

After the publish, `cargo add` does the same. Pick the line for your server:

**Axum.** `cargo add loco-ui --features axum` and `cargo add maud`. Handlers take `ui: Ui`
and return `Page` or `Redirect`; `enhance::router()` and `caps::router()` serve the script
and the beacon route.

**Loco.** `cargo add loco-ui --features loco` and `cargo add maud`, then
`loco_ui::loco::Initializer` in `App::initializers` mounts both routes. Or let the installer
do all of it, scaffold templates included: `cargo install --git
https://github.com/luis-serrano-l/loco-ui loco-ui --bin cargo-lui`, then `cargo lui install`
in the app ("Use with Loco" below). The `loco` feature needs Rust 1.94, which loco-rs 1.2
asks for; the rest builds on 1.88.

**Any server.** `cargo add loco-ui` and `cargo add maud`, with no features: the crate then
depends on Maud and its own two crates only. `Ui::from_request(path, query, cookies)` gives
the builders and `.into_string()` the HTML; `--features http` adds `http::Response` and
streaming ("Use with any server" below).

![Five layers, bottom to top: the HTML and CSS platform; primitives such as button, input and card; components such as dialog, tabs and table; widgets such as calendar and kanban; and components you write in your own crate](docs/layers.svg)

Each layer is built only from the ones below it: components from primitives, widgets from
components and primitives, and yours from any of them (`docs/components.md`), so one change to
the button restyles every dialog, table and form, including yours.

| | loco-ui | Leptos, Dioxus | htmx + hand-written Maud |
|---|---|---|---|
| Where the UI runs | server, HTML out | Rust compiled to WebAssembly in the browser, rendered first on the server | server |
| JavaScript needed for it to work | none; one optional 12 KB script updates the page in place | the WASM bundle and its JS glue, to hydrate | the htmx library, for every `hx-` attribute |
| With script blocked | every page works; CI proves it with a script-less renderer (Blitz) | server-rendered HTML shows; interactivity stops | whatever you wrote as plain links and forms |
| Components | primitives, components and widgets, themed by tokens | from the ecosystem, or your own | your own |
| State | URL, cookies, form posts (Post/Redirect/Get) | signals in the browser, server functions | on the server, swapped fragments |

`docs/comparison.md` goes further, with maud-ui, CSP and the API shape side by side, and
`docs/audiences.md` says who it is for and which guarantee each of them relies on.
Pick Leptos or Dioxus for an app that reacts on every keystroke (an editor, a live canvas).
Pick this for the admin panels, dashboards, settings pages, forms and content sites that
refresh per action, where it gives the same components with nothing to hydrate.

Every component starts from `ui`, the one value a handler extracts, and renders where `html!`
splices it. Interactivity comes from the HTML/CSS platform and ordinary form round trips. One
optional 12 KB script (`/lui/enhance.js`) makes the same markup update in place; see "How the
script works" below. Every page works identically with the script blocked; that is the only
`<script>` tag allowed, and a test enforces it.

![The table demo, light on the left and dark on the right](docs/screenshot.png)

```rust
use axum::{Form, Router, routing::get};
use loco_ui::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Default, Deserialize, Serialize)]
struct Settings { name: String }

// `Ui` is what the server knows about this browser, its theme and the page's UI state.
// `lui!` is Maud's `html!` with components written like elements. A flash left by a redirect
// shows at the top of the page by itself.
fn account(ui: &Ui, s: &Settings, errors: &[(&str, &str)]) -> Page {
    ui.page("Account", lui! {
        Form("/account") submit="Save" errors=(errors) { text "name" "Name" required value=(&s.name); }
        Dialog("Delete account") danger confirm=("Delete", "/account/delete") {
            p { "This cannot be undone." }
        }
    })
}

async fn show(ui: Ui, Saved(s): Saved<Settings>) -> Page {
    account(&ui, &s, &[])
}

// Post/Redirect/Get: a 303 back with a flash and the value kept in a cookie, or the form
// again with its message and a 422.
async fn save(ui: Ui, Form(s): Form<Settings>) -> Result<Redirect, Page> {
    if s.name.trim() == "admin" {
        return Err(account(&ui, &s, &[("name", "That name is taken.")]).invalid());
    }
    Ok(ui.redirect("/account").ok("Saved.").save(&s))
}

let app = Router::new()
    .route("/account", get(show).post(save))
    .merge(loco_ui::caps::router())     // the beacons that tell the server what the browser supports
    .merge(loco_ui::enhance::router()); // the optional script
```

Each element is the builder a route could also chain by hand, and `lui!` expands to exactly
that: `Form("/account") submit="Save" { text "name" "Name" required; }` is
`ui.form("/account").submit("Save").text("name", "Name").required()`. Attributes are setters
(`x="v"`, a bare `x` switches on, `x[cond]` only when `cond`, `x=[option]` only for `Some`),
items take their modifiers as attributes, and `@for`/`@if` build items from data. A typo is
rustc's own "no method named `requird` … did you mean `required`" at the attribute.
`loco_ui::props()` lists every component's setters with kind, arguments, default and the
HTML attribute they set; the demo shows them as a table on each page.

The dependencies: `loco-ui` with the `axum` feature (see Install), `maud` (`lui!` expands to
`maud::html!`, so the crate that calls it needs `maud` itself), plus `axum` and `serde` with
`derive`. A handler that reads a post by name, or one with a file field, takes `posted:
Posted` (urlencoded or multipart) instead of `Form<T>`: `posted.get("email")`,
`posted.files()`, and `posted.pairs()` to give the form back its values. Without Axum,
`Ui::from_request(path, query, cookies)` or `Ui::from(Caps::all())` gives the same builders
and `.render().into_string()` the HTML; `loco-ui/examples/hyper_server.rs` shows a raw hyper
server.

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
cannot render is listed with issue links in `FINDINGS.md`. `scripts/browser-check.mjs` drives
headless Firefox through geckodriver to check the enhancement script (in-place counter, tabs,
search as you type, in-place table sort, wizard steps, live range output, theme).

## Use with Loco

`cargo lui` is the installer:

```sh
cargo install --git https://github.com/luis-serrano-l/loco-ui loco-ui --bin cargo-lui --features cli
cargo lui new my_app               # a new Axum app; `--loco` for a Loco one with accounts
cargo lui install                  # in an existing Loco app
cargo lui add badge record_page    # copy components into src/ui/, yours to edit
```

On [Loco](https://loco.rs), `cargo lui install` sets an app up in one command: the
dependency with the `loco` feature (pinned to the installer's commit until the crate is
published), the scaffold templates, a layout view, the app's `Look`, the 404 page, the strict
CSP layer and this line in `App::initializers`; controllers then take `ui: Ui` like any Axum
handler and return `Result<Page>` or `Result<Redirect>`:

```rust
async fn initializers(_ctx: &AppContext) -> Result<Vec<Box<dyn Initializer>>> {
    Ok(vec![Box::new(loco_ui::loco::Initializer)])
}
```

`loco::Valid<T>` is a form extractor that hands the handler `Ok(T)` or every field's
message plus what was typed, so a bad form is shown again instead of answered with an error
(`loco::FieldErrors` does the same for Loco's model validation), and `loco-ui/loco-templates/` makes
`cargo loco generate scaffold` write an HTML controller and Maud views (Post/Redirect/Get,
paging, a search box and sortable columns that query the database, a CSV download,
validation, a delete that asks first; `cargo lui scaffold .. --parent notebook` nests the
list under its parent) instead of a JSON API. `cargo lui add` copies a component's file
into the app as `ui.app_<name>(..)`, the whole file with its docs and CSS, for when yours
differs; `cargo lui eject` copies all of loco-ui. `cargo lui auth` adds sign-in, sign-up, forgot and
reset password, email verification and magic-link pages, all forms, with Loco's JWT in an
`HttpOnly` cookie. [`examples/loco-app`](examples/loco-app) is a generated app, tested through
Loco's router and Blitz; [`docs/loco.md`](docs/loco.md) covers install, controllers, forms,
sign-in, the generator and the Loco settings that affect pages.

Without Loco, [`examples/admin`](examples/admin) is an admin panel on plain Axum and SQLite
(`sqlx`, Argon2id sessions): users, roles and an audit log on the list, record, settings and
auth blocks, with dialogs before anything is deleted. `cargo run -p admin`, then sign in as
the seeded account its README names.

## Blocks

Whole pages from the components, each a builder like any component and one file under
`loco-ui/src/blocks/` to copy when yours differs: `ui.app_shell(..)` (sidebar navigation that
is a drawer on narrow screens, who is signed in), `ui.auth_page(..)`, `ui.settings_page(..)`,
`ui.record_page(..)`, `ui.dashboard_page(..)`, `ui.pricing_page(..)`, `ui.inbox_page(..)` (a
list beside the open item), `ui.invoice_page(..)`, `ui.list_page(..)` (search, filter links,
the list), `ui.onboarding_page(..)`, `ui.billing_page(..)`, `ui.schedule_page(..)` (an agenda)
and `ui.error_page(404 | 500)`.
`loco_ui::blocks::not_found` is a `Router::fallback` handler, so unknown paths get the 404
page in the site's look (the demo and `examples/loco-app` use it).

## Languages

The words components write themselves ("Next", "Load more", "Rows per page", month names)
come from one table, `i18n::Strings`, picked per request from the `lui-lang` cookie or
`Accept-Language`; `<html lang>` follows. English is built in; an app adds a language with
`Strings::new("es").with(Text::Next, "Siguiente")…` or fills one from Loco's fluent files
(`Strings::from_lookup`). The demo has Spanish (the switch beside the theme toggle; the
static snapshot holds a Spanish copy of every page under `es/`), and a test fails when a
component writes English outside the table.

## Use with any server

The crate depends on Maud alone. Axum is an optional feature, and everything it does is a
thin wrapper over plain functions on strings, so any server can do the same in a few lines:

| You need | Without a framework | With `--features http` | With `--features axum` |
|---|---|---|---|
| What the browser supports | `Caps::from_query(query)` then `Caps::from_cookie_header(cookies)` | same | `caps: Caps` extractor |
| The beacon route `GET /lui/caps?flag=x` | `caps::beacon_cookie(query, secure)` → 204 + `Set-Cookie`, or 404 | same | `caps::router()` |
| Caps, theme, tab/accordion/dialog state, query | `Ui::from_request(path, query, cookies)` | same | `ui: Ui` extractor |
| A whole page | `ui.page(title, body).into_string()`, `page.set_cookies()` | same | return the `Page` |
| Post/Redirect/Get with a flash | `ui.redirect(to).ok(msg)`: `.location()`, `.set_cookies()` | `.into_http()` → `http::Response<B>` | return the `Redirect` |
| A value kept in a cookie | | | `Saved<T>` extractor, `redirect.save(&value)` |
| Out-of-order streaming | | `Streamed::into_stream()` → chunks | `impl IntoResponse for Streamed` |
| The optional script | serve `enhance::JS` at `enhance::SCRIPT_PATH` | same | `enhance::router()` |

`loco-ui/examples/hyper_server.rs` is the whole of it on raw hyper: three components, the
beacon route, a POST answered with PRG, the script served by hand. `.into_string()` on any
component gives the HTML to another template engine.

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
  `/?palette=linen` in the demo is the same index under a second palette.
  `scripts/look.sh` shoots every demo page (light and dark, 1280, 768 and 420 wide) beside the
  reference library page it copies (Radix Themes, shadcn, Origin UI, Tremor, Dice UI, Magic UI),
  for comparing by eye; `--only <name>` shoots one page, `--tag before` writes to its own
  folder, and `--no-ref` skips the reference shots.
  A test fails if any component CSS names a colour instead of a token.

## What a page weighs

Measured on the demo (M34; the stylesheet rows at M39), gzip at level 9. By default every page
inlines the whole stylesheet, so there is no second request for CSS, and no script is required;
`Page::linked_stylesheet()` links `/lui.css` instead (cached, ETag) and `Page::subset(..)`
inlines only the components a page lists.

| | raw | gzip |
|---|---|---|
| The whole stylesheet, every component and block (`stylesheet()`) | 111.4 KB | 19.5 KB |
| The base subset: layout, primitives and modes (`stylesheet_for(Component::BASE)`) | 32.3 KB | 7.0 KB |
| A demo page, stylesheet, sidebar and props tables included (`/nav` … `/calendar`) | 136–160 KB | 22.9–26.0 KB |
| `/stream` with declarative shadow DOM (the stylesheet twice: once for the shadow root) | 249 KB | 41.8 KB |
| The index, every component live on it | 292 KB | 47.1 KB |
| JavaScript required | 0 | 0 |
| The optional script, `/lui/enhance.js` (cached forever) | 13.8 KB | 4.6 KB |

For comparison, `maud-ui` 0.20.3 (the same stack, in shadcn's look) ships 313 KB of CSS (44 KB gzipped)
and needs an 89 KB script (24 KB gzipped) plus htmx. Two tests keep these numbers honest: the
stylesheet stays under 112 KB (128 KB until M39, 88 KB until M34), and every demo page's markup, the inlined stylesheet not
counted (nor the demo's own CSS, its `Look` since M39), under 80 KB (224 KB for the index with every component live on it; 48 and 184 until M42 added the header search, the docs sidebar and each component page's reference sections) in `cargo test`.
Until M34 the second test counted whole pages (128, 180 and 224 KB), so every stylesheet change
moved it too. M30's look
(the 12-step scales, depth and gradient tokens, motion and the opt-in effects) grew the
stylesheet by 2.3 KB gzipped, from 12.1 KB (68.7 KB raw) at `cba5165`, under the 15 KB it was
allowed. M34 (every component after its reference library, laid out by its own container)
grew it by 5.6 KB gzipped, from 14.4 to 20.0 KB (82.6 to 116.9 KB raw), under the 10 KB it
was allowed; `stylesheet()` is built once and then costs about 1 ns (`cargo bench -p loco-ui`). The sidebar
of every component adds about 6.5 KB to each page since M31. (Before M29 added the blocks, the chart and six more components, the
same limits were 64, 96 and 128 KB; M30's colour scales, depth tokens and motion raised them
from 72, 104 and 152 KB.)

### How fast an update lands

With the optional script, a click updates its part of the page in place. Measured from the
click to the frame that shows the new state, in headless Firefox against the release demo on
the same machine, beside htmx 2.0.11 swapping the same server answer into the same element
(`scripts/bench-swap.mjs`, 30 runs each, median / 90th percentile, ms):

| Update | loco-ui script | htmx 2 |
|---|---|---|
| Sort a table (26 KB answer) | 35 / 50 | 41 / 51 |
| Open a tab | 13 / 18 | 14 / 26 |
| Load more rows (4 KB answer) | 32 / 35 | 22 / 35 |

An answer that arrives within 150 ms lands at once; a slower one morphs in a view transition
(a root marked `data-lui-morph`, like the kanban board, always morphs). Without the script
each of these is an ordinary page load of the same URL.

## Strict Content-Security-Policy

Nothing is inline but styles, so pages run under a strict policy. `enhance::csp` is an Axum
middleware that sends it on every HTML answer (the demo layers it):

```text
default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:;
object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'
```

`script-src 'self'` allows exactly one file, `/lui/enhance.js`; there are no inline scripts,
`on*` handlers or `javascript:` URLs (a test checks every route). A page built with
`Page::without_script()` has no script tag at all and gets `script-src 'none'`
(`enhance::CSP_NO_SCRIPT`); in the demo, add `?script=off` to any page. Styles need
`'unsafe-inline'`: the stylesheet is inlined once per page, and a few per-element values (a
grid's minimum width, a view-transition name) travel in `style` attributes. The Firefox check
(`scripts/browser-check.mjs`) runs every enhanced interaction under this policy.

The inline stylesheet is a choice, not an oversight (FINDINGS, M26): no second request
blocks the first paint, at about 20 KB gzipped on every full navigation. Swapped updates skip
it. Pages vary by the caps cookies (`Vary: lui-enhance, cookie`), so a CDN caches HTML per
cookie set or not at all; `docs/caps.md` has the details.

## Cookies and cross-site requests

Every cookie loco-ui writes goes through `cookie::SetCookie`: `Path=/`, `SameSite=Lax`, and
`Secure` when the request came over HTTPS. The Axum extractors read that from the URI
scheme, `X-Forwarded-Proto` or `Forwarded`, so a TLS proxy must send one of the two headers.
Other servers pass `caps::is_https(..)` to `Ui::secure`.

| Cookie | Holds | Lifetime | `HttpOnly` |
|---|---|---|---|
| `lui-ui` | tabs, open sections, wizard steps, page sizes (capped at 3 KB) | 30 days | no |
| `lui-flash` | the message after a redirect | 60 s | no |
| `theme`, `lui-lang` | the visitor's theme and language | a year | no |
| `lui-cap-<name>` | one detected browser feature each | 30 days | no |
| `lui-<type>` | a `Saved<T>` value | a year | yes |
| `auth` (the Loco templates) | the JWT | the JWT's expiry | yes |

None is signed, on purpose: they hold view preferences and values a handler checks like any
other input. What must not be forged, like who is signed in, lives in a signed token (the
Loco app's JWT) or on the server.

The `Ui` extractor refuses a cross-site form post before the handler runs: any method but
GET, HEAD and OPTIONS answers `403` when `Origin` names another host, or when there is no
`Origin` and `Sec-Fetch-Site` says `same-site` or `cross-site`. That backs up `SameSite=Lax`
and also covers sibling subdomains, which `SameSite` counts as the same site. A request with
neither header, such as curl or a test, passes. `cookie::same_origin(..)` is the same check
for other servers. Generated Loco controllers scope rows to the signed-in user when the model
has a `user_id` (`docs/loco.md`).

## How the script works

`/lui/enhance.js` is one file, plain ES2020, served with a content hash so it caches forever
and compatible with `script-src 'self'`. It never changes what the server sends: it reads a
few `data-lui-*` attributes and does in place what the browser would have done as a full
navigation. Without it every attribute is inert and every control is a normal form or link.

| Attribute | On | What the script does | Without the script |
|---|---|---|---|
| `id` + `data-lui="swap"` | a root element | Forms and links inside it are fetched; the element of the same `id` in the answer replaces the root. Flash, `<title>`, `data-theme` and the URL follow. Requests on one root are queued. | Normal navigation to the same URL. |
| `data-lui-target="#id"` | a form or link, or an ancestor | Swaps that root instead of the closest one, so a control can sit anywhere. | Same navigation. |
| `data-lui-swap="outer\|inner\|append\|prepend"` | with `data-lui-target` | How the answer lands: replace the root, replace its children, add at the end or the start. | Same navigation; the full page already shows the result. |
| `data-lui-oob="outer\|inner\|…"` | an element in the answer | Replaces the element of the same `id` anywhere in the page and is dropped from the main swap. | The full page shows it in place. |
| `Lui-Enhance: 1` | the request header | Sent on every enhanced request, so a handler may answer with only the fragment it needs to (`/swap` does). | Not sent; the handler returns the page. |
| `data-lui-busy` + `aria-busy="true"` | set by the script on the root and the form | Present while a request is in flight; submit buttons are disabled meanwhile; `[data-lui-busy]` fades to `--lui-busy` (0.6). | Never set. |
| `data-lui-indicator="#id"` | a form or link | The named element (authored with `hidden`) is shown while the request runs. | Stays hidden. |
| `data-lui-push="false"` | a form or link | The URL does not change. Links push a history entry by default, forms replace it. | Normal navigation. |
| `data-lui-replace` | a form or link | `replaceState` instead of `pushState`. | Normal navigation. |
| Back and Forward | | Each swap stores a copy of every root in the history entry; Back and Forward restore from it with no request. Entries without a copy are re-fetched. | Normal history. |
| `lui:swap` | a bubbling `CustomEvent` on the swapped root | `detail` is `{ id, url, mode }`, for anything that must react; no listener ships with the crate. | Never fires. |

A request that fails (network down, the answer has no element of that `id`) becomes the
navigation the browser would have made, so the server's answer is always seen. The script also
mirrors `<input type=range>` and `type=color` values while they move, opens the `:target`
dialog fallback as a real modal, closes the `<details>` popover fallback on outside click, and
searches a combobox as you type. `scripts/browser-check.mjs` proves each of these in headless
Firefox; the Blitz suite proves every route with no script engine at all.

## Component status

Every builder is `stable` or `beta` (`loco_ui::props()`, the spec JSON, a badge on its demo
page and in the index):

- **stable**: its constructor, setters and markup change only in a breaking release, with a
  migration note in the changelog.
- **beta**: new in the last milestone (the blocks, the chart, the error summary, sidebar,
  navigation menu, description list, toggle group, context menu and one-time code). It works
  and is tested like the rest, but a setter may be renamed or reshaped in any release while
  it is tried; it becomes stable after a release without such a change.

## Feature matrix

Generated from `loco_ui::spec::SPECS` by `cargo run -p demo -- spec write` (a test fails if it
drifts). Versions are the first release of each engine with the feature, from MDN
browser-compat-data; `no` means unshipped, so that browser gets the fallback.

<!-- matrix:start -->
| Component | Look after | Responsive by | Platform features | Chrome / Firefox / Safari | Fallback | Needs JS? |
|---|---|---|---|---|---|---|
| Enhancement script | - | - | `fetch`, `history.pushState`, `document.startViewTransition`, `CustomEvent`, `HTML drag and drop`, `setPointerCapture` | 42 / 39 / 10.1; 5 / 4 / 5; 111 / 144 / 18; 15 / 11 / 6; 4 / 3.5 / 3.1; 55 / 59 / 13 | none needed: without the script every form and link is a normal navigation and every data-lui-* attribute is inert | No |
| Layout | Radix Themes scales and depth, a Linear / Magic UI finish | content | `@view-transition`, `prefers-color-scheme`, `custom properties`, `@layer`, `light-dark()`, `forced-colors` | 126 / no / 18.2; 76 / 67 / 12.1; 49 / 31 / 9.1; 99 / 97 / 15.4; 123 / 120 / 17.5; 89 / 89 / 16 | plain navigations (root never cross-fades); without light-dark() the page is unthemed black on white | No |
| Capability beacons | - | - | `@supports`, `selector()`, `background images`, `cookies` | 28 / 22 / 9; 83 / 69 / 14.1; 1 / 1 / 1; 1 / 1 / 1 | unknown browser gets every fallback; the first view always does | No |
| Button | Radix Themes Button | content | `invoker commands`, `popovertarget`, `aria-busy`, `prefers-reduced-motion`, `translate` | 135 / 144 / 26.2; 114 / 125 / 17; 1 / 1 / 1; 74 / 63 / 10.1; 104 / 72 / 14.1 | a popover command becomes popovertarget; other commands need the component's own fallback; a shimmer button is at rest without translate | No |
| Input, checkbox, switch, radio group | Radix Themes TextField, Checkbox, Switch, RadioGroup and RadioCards | container | `constraint validation`, `type=date`, `:user-invalid`, `role="switch"`, `appearance: none`, `<fieldset>`, `linear-gradient(in oklch` | 10 / 4 / 10.1; 20 / 57 / 14.1; 119 / 88 / 16.5; 1 / 1 / 1; 84 / 80 / 15.4; 1 / 1 / 1; 111 / 127 / 16.2 | none needed: native controls; the switch stays a checkbox without appearance: none; a gradient border is a plain one without in oklch gradients | Partly: a live character count while typing needs the enhancement script |
| Badge | Radix Themes Badge | content | `<span>`, `translate` | 1 / 1 / 1; 104 / 72 / 14.1 | none needed; a shimmer badge is at rest without translate | No |
| Card | Radix Themes Card | content | `grid`, `conic-gradient`, `@property`, `mask-composite`, `color-mix()`, `linear-gradient(in oklch`, `animation-timeline: view()` | 57 / 52 / 10.1; 69 / 83 / 12.1; 85 / 128 / 16.4; 120 / 53 / 15.4; 111 / 113 / 16.2; 111 / 127 / 16.2; 115 / no / 26 | none needed; each showpiece effect is at rest without its feature or under reduced motion | No |
| Icon | Lucide | content | `<svg>`, `role="img"` | 4 / 3 / 3.2; 1 / 1 / 1 | none needed | No |
| Avatar | Radix Themes Avatar | content | `alt=""`, `loading="lazy"`, `role="img"` | 1 / 1 / 1; 77 / 75 / 15.4; 1 / 1 / 1 | the initials are the fallback | No |
| Stack | - | content | `gap` | 84 / 63 / 14.1 | none needed | No |
| Cluster | - | content | `flex-wrap`, `gap` | 29 / 28 / 9; 84 / 63 / 14.1 | none needed | No |
| Grid | - | content | `repeat(auto-fill`, `@media` | 57 / 52 / 10.1; 1 / 1 / 1 | none needed | No |
| Split | - | content | `flex-wrap`, `min-inline-size` | 29 / 28 / 9; 57 / 41 / 12.1 | none needed | No |
| Calendar | shadcn Calendar | content | `<table>`, `aria-current="date"`, `role="radiogroup"`, `:has(:checked)` | 1 / 1 / 1; 1 / 1 / 1; 1 / 1 / 1; 105 / 121 / 15.4 | without :has() the picked radio's day is not filled in; it is still checked and posts | Partly: changing month in place and arrow-key moves between days need script |
| Date picker | shadcn Date Picker | content | `popover`, `anchor-name`, `<input type="date">` | 114 / 125 / 17; 125 / 147 / 26; 20 / 57 / 14.1 | without popover the calendar is laid out in the form; .native() is the browser's own control | Partly: writing the picked day onto the button before the form is sent needs script |
| Dialog | Radix Themes Dialog and AlertDialog | viewport | `<dialog>`, `command="show-modal"`, `<form method="dialog">`, `closedby`, `@starting-style`, `transition-behavior: allow-discrete` | 37 / 98 / 15.4; 135 / 144 / 26.2; 37 / 98 / 15.4; 134 / 141 / 26; 117 / 129 / 17.5; 117 / 129 / 17.4 | link to #id opens it through a :target rule, chosen server-side; the confirm footer is a plain form either way | No |
| Popover menu | Radix Themes Popover and DropdownMenu | content | `popover`, `anchor-name`, `@starting-style`, `transition-behavior: allow-discrete` | 114 / 125 / 17; 125 / 147 / 26; 117 / 129 / 17.5; 117 / 129 / 17.4 | no anchor: UA-centred popover; no popover: <details> dropdown (submenus nested); actions are plain post forms either way | No |
| Tabs | Radix Themes Tabs and TabNav | container | `hidden`, `view-transition-name` | 1 / 1 / 1; 111 / 144 / 18 | no view transitions: the chip appears on the new tab; the narrow-screen select has a Go button | No |
| Accordion | shadcn Accordion | content | `hidden` | 1 / 1 / 1 | none needed: every toggle, expand and collapse is a link | No |
| Combobox | shadcn Combobox | content | `<datalist>`, `<optgroup>`, `<search>`, `aria-live` | 20 / 4 / 12.1; 20 / 4 / 12.1; 118 / 118 / 17; 1 / 1 / 1 | none needed: chips, results and the create row are links and forms | Partly: static suggestions and per-submit results; live filtering and arrow keys into the results need script |
| Load-more list | shadcn Pagination | content | `view-transition-name`, `scroll-margin` | 111 / 144 / 18; 69 / 90 / 14.1 | plain navigation to ?page=n#more | Partly: click-to-load; scroll-to-load needs script |
| Table | shadcn data table, Origin UI | container | `?sort.<id>=<col>`, `<search>`, `aria-sort`, `form attribute`, `<details>`, `<colgroup>`, `tabular-nums`, `position: sticky`, `view-transition-name`, `aria-busy` | 1 / 1 / 1; 118 / 118 / 17; 1 / 1 / 1; 10 / 4 / 5.1; 12 / 49 / 6; 1 / 1 / 1; 52 / 34 / 9.1; 56 / 32 / 13; 111 / 144 / 18; 1 / 1 / 1 | none needed: sorting, filtering, column choice and the bulk form are plain navigations and posts; select-all posts `all=1` with the query instead of ticking boxes | No |
| Paged table | shadcn data table, Origin UI | container | `?page.<id>=n`, `<select>`, `<input type="number">`, `<output>` | 1 / 1 / 1; 1 / 1 / 1; 6 / 29 / 5.1; 10 / 4 / 7 | none needed: every control is a link or a form | No |
| Wizard | Origin UI Stepper | container | `<form method="post">`, `aria-current="step"`, `<fieldset>`, `formnovalidate`, `<progress>` | 1 / 1 / 1; 1 / 1 / 1; 1 / 1 / 1; 4 / 4 / 5; 8 / 16 / 6 | none needed: one form per step, PRG between them | No |
| Validated form | shadcn Forms, Radix Themes | container | `required`, `pattern`, `:user-invalid`, `<fieldset>`, `<output>`, `type=date`, `accept`, `field-sizing` | 4 / 4 / 5; 4 / 4 / 5; 119 / 88 / 16.5; 1 / 1 / 1; 10 / 4 / 7; 20 / 57 / 14.1; 1 / 1 / 1; 123 / no / no | server re-renders with messages; no early styling; textareas keep their rows; the counter shows the submitted length | No |
| Error summary | Radix Themes Callout | content | `role="alert"`, `aria-labelledby`, `autofocus` | 1 / 1 / 1; 1 / 1 / 1; 79 / 110 / 15.4 | where autofocus only works on form controls the summary is still first in the form and read out as an alert | Partly: moving the focus into the field a link points to needs script |
| Counter | - | - | `<form method="post">`, `<button name value>`, `<input type="number">`, `cookie` | 1 / 1 / 1; 1 / 1 / 1; 6 / 29 / 5.1; 1 / 1 / 1 | none needed | No |
| Theme toggle | Radix Themes SegmentedControl | content | `prefers-color-scheme`, `color-scheme`, `cookie` | 76 / 67 / 12.1; 81 / 96 / 13; 1 / 1 / 1 | OS preference | No |
| Flash | Radix Themes Callout | content | `cookie`, `role="status"`, `role="alert"`, `@keyframes`, `prefers-reduced-motion` | 1 / 1 / 1; 1 / 1 / 1; 1 / 1 / 1; 43 / 16 / 9; 74 / 63 / 10.1 | without CSS animations the message stays | No |
| UI state | - | - | `links`, `cookies`, `303 See Other` | 1 / 1 / 1; 1 / 1 / 1; 1 / 1 / 1 | without cookies, state still travels in links on one page | No |
| Select | Radix Themes Select | content | `<selectedcontent>`, `appearance: base-select`, `<optgroup label>`, `formmethod` | 135 / no / 27; 135 / no / 27; 1 / 1 / 1; 9 / 4 / 5.1 | plain <select>, chosen server-side | No |
| Range | Radix Themes Slider | content | `<input type="range">`, `<datalist>`, `pointer-events` | 4 / 23 / 3.1; 20 / 110 / 12.1; 1 / 1 / 1 | ticks not drawn | Partly: value shown after submit; live mirroring needs script |
| Color | Radix Themes TextField | content | `<input type="color">`, `color-mix()` | 20 / 29 / 12.1; 111 / 113 / 16.2 | text field accepting #rrggbb | No |
| Streaming | Radix Themes Skeleton | - | `<template shadowrootmode="open">`, `<slot name`, `Chunked transfer` | 111 / 123 / 16.4; 53 / 63 / 10; 1 / 1 / 1 | in-order streaming with in-place splicing | No |
| Upload | Origin UI file upload | container | `<input type="file" accept multiple>`, `<progress>`, `loading="lazy"` | 1 / 1 / 1; 6 / 6 / 6; 77 / 75 / 15.4 | none needed: a plain multipart post; the progress bar needs the enhancement script | Partly: upload progress and a preview before sending need script |
| Kanban | Dice UI Kanban | container | `<form method="post">`, `scroll-snap-type`, `view-transition-name`, `@container` | 1 / 1 / 1; 69 / 68 / 11; 111 / 144 / 18; 105 / 110 / 16 | without view transitions a moved card is simply in its new column; without container queries the board keeps its narrow, snapping form | Partly: drag and drop and reordering within a column need script |
| Sortable list | Dioxus Components drag and drop list | content | `<form method="post">`, `view-transition-name`, `@media (scripting: enabled)` | 1 / 1 / 1; 111 / 144 / 18; 120 / 113 / 17 | without view transitions a moved item is simply in its new place | Partly: dragging needs the script; the named buttons move items one place at a time without it |
| Alert | Radix Themes Callout | content | `role="alert"`, `role="status"` | 1 / 1 / 1; 1 / 1 / 1 | none needed | No |
| Progress | Tremor ProgressBar | content | `<progress>`, `appearance: none` | 6 / 6 / 6; 84 / 80 / 15.4 | without the pseudo-elements a browser draws its own bar | Partly: moving on its own needs a streamed page or the script |
| Meter | Tremor CategoryBar colours | content | `<meter>` | 6 / 16 / 6 | without the pseudo-elements a browser draws its own meter | No |
| Tooltip | Radix Themes Tooltip | content | `:focus-within`, `@media (hover: none)` | 60 / 52 / 10.1; 41 / 64 / 9 | none needed | Partly: Escape to close needs script |
| Separator | Radix Themes Separator | content | `<hr>`, `aria-orientation` | 1 / 1 / 1; 1 / 1 / 1 | none needed | No |
| Toast | shadcn Sonner | viewport | `position: fixed`, `role="status"`, `role="alert"`, `@keyframes`, `prefers-reduced-motion`, `@starting-style` | 1 / 1 / 1; 1 / 1 / 1; 1 / 1 / 1; 43 / 16 / 9; 74 / 63 / 10.1; 117 / 129 / 17.5 | without CSS animations toasts stay until the next page | No |
| Breadcrumbs | shadcn Breadcrumb | container | `aria-current="page"`, `::before`, `<details>` | 1 / 1 / 1; 1 / 1 / 1; 12 / 49 / 6 | none needed | No |
| Skeleton | Radix Themes Skeleton | content | `aria-busy`, `role="status"`, `@keyframes`, `prefers-reduced-motion` | 1 / 1 / 1; 1 / 1 / 1; 43 / 16 / 9; 74 / 63 / 10.1 | without CSS animations the bars are still | No |
| Empty state | shadcn Empty | content | `<form method="post">` | 1 / 1 / 1 | none needed | No |
| Stat | Tremor KPI cards | content | `repeat(auto-fit`, `animation-timeline: view()` | 57 / 52 / 10.1; 115 / no / 26 | none needed; a reveal tile is shown in place without animation-timeline | No |
| Chart | Tremor AreaChart, BarChart, LineChart | container | `<svg>`, `role="img"`, `<title>`, `CSS custom properties in SVG` | 7 / 4 / 5.1; 1 / 1 / 1; 1 / 1 / 1; 49 / 31 / 9.1 | none needed | Partly: zoom, pan and a crosshair that follows the pointer need script |
| Sidebar | shadcn Sidebar | content | `aria-current="page"` | 1 / 1 / 1 | none needed | Partly: collapsing to an icon rail kept between pages needs script |
| Navigation menu | shadcn Navigation Menu | container | `popover`, `aria-current="page"` | 114 / 125 / 17; 1 / 1 / 1 | a <details> dropdown without popover; a centred panel without anchor positioning | Partly: opening a panel on hover needs script |
| Description list | Radix Themes DataList | container | `<dl>`, `@container`, `subgrid` | 1 / 1 / 1; 105 / 110 / 16; 117 / 71 / 16 | without container queries the terms stay above their details; without subgrid the term column is a fixed 10rem | No |
| Toggle group | Radix Themes SegmentedControl | content | `<fieldset>`, `:checked`, `:focus-visible` | 1 / 1 / 1; 1 / 1 / 1; 86 / 85 / 15.4 | none needed | Partly: applying a choice the moment it is pressed needs script (or the form's submit) |
| Context menu | Radix Themes ContextMenu | content | `popover`, `popovertarget` | 114 / 125 / 17; 114 / 125 / 17 | that of the popover menu: a <details> dropdown | Partly: opening on right-click or a long press needs script |
| One-time code | shadcn Input OTP, Origin UI | content | `autocomplete="one-time-code"`, `inputmode="numeric"`, `pattern` | 84 / no / 12; 66 / 95 / 12.1; 4 / 4 / 5 | a plain spaced-out field; without autocomplete the code is typed or pasted | No |
| Drawer | shadcn Sheet and Drawer | viewport | `<dialog>`, `command="show-modal"`, `closedby`, `@starting-style`, `transition-behavior: allow-discrete`, `@media` | 37 / 98 / 15.4; 135 / 144 / 26.2; 134 / 141 / 26; 117 / 129 / 17.5; 117 / 129 / 17.4; 1 / 1 / 1 | link to #id and a :target rule; open from the server | No |
| Command palette | shadcn Command | viewport | `popover`, `<datalist>`, `<search>`, `accesskey` | 114 / 125 / 17; 20 / 4 / 12.1; 118 / 118 / 17; 1 / 1 / 1 | a <details> disclosure with the same form | Partly: arrow keys through live results and a global Ctrl+K need script |
| Marquee | Magic UI Marquee | content | `inert`, `translate`, `animation-play-state`, `mask-image` | 102 / 112 / 15.5; 104 / 72 / 14.1; 43 / 16 / 9; 120 / 53 / 15.4 | at rest: the items wrap and the copy is hidden, without translate or under reduced motion | No |
| Heading | Radix Themes Heading | - | `<h1>`, `text-wrap: balance`, `text-box` | 1 / 1 / 1; 114 / 121 / 17.5; 133 / no / 18.2 | untrimmed line box without text-box; greedy line breaks without balance | No |
| Text | Radix Themes Text | - | `text-overflow: ellipsis` | 1 / 7 / 1.3 | none needed | No |
| Link | Radix Themes Link | - | `<a href>`, `text-underline-offset`, `target="_blank"` | 1 / 1 / 1; 87 / 70 / 12.1; 1 / 1 / 1 | none needed | No |
| Kbd | Radix Themes Kbd | - | `<kbd>`, `box-shadow` | 1 / 1 / 1; 10 / 4 / 5.1 | none needed | No |
| Code | Radix Themes Code, shadcn/ui docs code block | content | `<pre>`, `overflow-x: auto`, `tab-size`, `navigator.clipboard` | 1 / 1 / 1; 1 / 1 / 1; 21 / 91 / 7; 66 / 63 / 13.1 | select the text: the copy button is hidden until the script shows it | Partly: the copy button needs script; without it the code is selected by hand |
| Blockquote | Radix Themes Blockquote | - | `<figure>`, `border-inline-start` | 1 / 1 / 1; 87 / 66 / 14.1 | none needed | No |
| Prose | shadcn/ui Typography | content | `:where()`, `text-wrap: pretty` | 88 / 78 / 14; 117 / no / 26 | greedy line breaks without text-wrap: pretty | No |
| Container | Radix Themes Container | content | `max-width`, `min()` | 1 / 1 / 1; 79 / 75 / 11.1 | none needed | No |
| Section | Radix Themes Section | - | `<section>`, `padding-block` | 1 / 1 / 1; 87 / 66 / 14.1 | none needed | No |
| Inset | Radix Themes Inset | - | `overflow: clip` | 90 / 81 / 16 | overflow: hidden cuts the same corners | No |
| Aspect ratio | Radix Themes AspectRatio | content | `aspect-ratio`, `object-fit: cover` | 88 / 89 / 15; 32 / 36 / 10 | the box takes its content's height | No |
| Scroll area | Radix Themes ScrollArea | content | `scrollbar-gutter: stable`, `scrollbar-width`, `scroll-state()` | 94 / 97 / 18.2; 121 / 64 / 18.2; 133 / no / no | no edge shadows without scroll-state(): the scrollbar alone shows there is more | No |
| Center | Radix Themes Flex align=center justify=center | content | `place-items: center` | 59 / 45 / 11 | none needed | No |
| Spacer | Radix Themes Box flexGrow=1 | content | `flex: 1 1 auto` | 29 / 28 / 9 | an empty block outside a flex container | No |
| Spinner | Radix Themes Spinner | - | `@keyframes`, `prefers-reduced-motion` | 1 / 1 / 1; 74 / 63 / 10.1 | none needed | No |
| Indicator | Origin UI notification badge | - | `inset-inline-end`, `translate` | 87 / 63 / 14.1; 104 / 72 / 14.1 | none needed | No |
| Banner | Origin UI Banner | container | `<aside>`, `cookie`, `<form method="post">` | 1 / 1 / 1; 1 / 1 / 1; 1 / 1 / 1 | none needed | No |
| Popover | Radix Themes Popover | content | `popover`, `anchor-name`, `position-try-fallbacks`, `@starting-style` | 114 / 125 / 17; 125 / 147 / 26; 128 / 147 / 26; 117 / 129 / 17.5 | centred in the viewport without anchor positioning; a <details> disclosure without popover | No |
| Carousel | shadcn/ui Carousel | container | `scroll-snap-type`, `::scroll-button()`, `::scroll-marker` | 69 / 68 / 11; 135 / no / no; 135 / no / no | fragment links to each slide's id stand in for the scroll buttons and markers | No |
| Pagination | shadcn/ui Pagination | container | `<nav>`, `aria-current="page"`, `rel="prev"`, `<link rel>`, `@container` | 1 / 1 / 1; 1 / 1 / 1; 1 / 1 / 1; 1 / 1 / 1; 105 / 110 / 16 | none needed: every page is a link | No |
| Steps | Origin UI Stepper | container | `<ol>`, `aria-current="step"`, `@container` | 1 / 1 / 1; 1 / 1 / 1; 105 / 110 / 16 | none needed: a list of links | No |
| Timeline | Origin UI Timeline | content | `<ol>`, `<time datetime>`, `:has()` | 1 / 1 / 1; 62 / 22 / 7; 105 / 121 / 15.4 | none needed | No |
| Tree | Origin UI Tree | content | `<details>`, `aria-current="page"`, `--lui-tree-depth` | 12 / 49 / 6; 1 / 1 / 1; 49 / 31 / 9.1 | none needed: <details> works everywhere | Partly: arrow keys between nodes (the WAI-ARIA tree pattern) need script |
| Collapsible | shadcn/ui Collapsible | - | `<details>`, `<details name`, `::details-content` | 12 / 49 / 6; 120 / 130 / 17.2; 131 / 143 / 18.4 | opens and closes at once without ::details-content | No |
| Hover card | Radix Themes HoverCard | - | `interestfor`, `popover="hint"`, `popovertarget`, `position-area` | 142 / no / no; 133 / no / no; 114 / 125 / 17; 125 / 147 / 26 | without interestfor a click opens the card (popovertarget); without popover a <details> | No |
| Checkbox group | Radix Themes CheckboxGroup and CheckboxCards | container | `<fieldset>`, `appearance: none`, `:has()` | 1 / 1 / 1; 84 / 80 / 15.4; 105 / 121 / 15.4 | none needed: native checkboxes; a ticked card shows no ring without :has() | Partly: requiring at least one tick needs the server: HTML has no required for a group |
| Number | Origin UI number inputs | content | `type="number"`, `formnovalidate`, `:has()` | 6 / 29 / 5.1; 4 / 4 / 5; 105 / 121 / 15.4 | none needed: a native number field; a stepper posts the stepped value | Partly: stepping in place without a round trip needs the enhancement script |
| Search | Radix Themes TextField, shadcn search form | container | `<search>`, `type="search"`, `aria-controls` | 118 / 118 / 17; 5 / 4 / 5; 1 / 1 / 1 | none needed: an unknown <search> is a block holding the same GET form | Partly: searching as you type needs script |
| Rating | Origin UI star rating | content | `type="radio"`, `:has()` | 1 / 1 / 1; 105 / 121 / 15.4 | only the picked star is filled, and hovering fills nothing, without :has() | No |
| Tag input | Origin UI tag input, shadcn Badge | content | `formmethod`, `formnovalidate`, `:has()` | 9 / 4 / 5.1; 4 / 4 / 5; 105 / 121 / 15.4 | none needed: Add and remove are page loads that keep the tags in the URL | Partly: a chip on Enter or a comma, and removing one in place, need script |
| Resizable panes | shadcn/ui Resizable | container | `role="separator"`, `container query`, `setPointerCapture` | 1 / 1 / 1; 105 / 110 / 16; 55 / 59 / 13 | under 30rem the panes stack and there is no divider | Partly: the size changes a step at a time by links; dragging and the arrow keys need script |
<!-- matrix:end -->

## Findings

The short version. `FINDINGS.md` has the reasons, the proxies, the error bands and the Blitz
issues.

- **Works with no script:** dialog, popover, tabs, accordion, server-side feature detection,
  out-of-order streaming, URL + cookie state with Post/Redirect/Get, cross-navigation view
  transitions, constraint validation with `:user-invalid`, sortable/filterable/paged tables,
  multi-step wizards, a month calendar and a date picker, file uploads, table rows edited in
  place, a kanban board whose moves are form posts, headless layout tests through Blitz.
- **Needs a fallback today:** invoker commands, anchor positioning, `popover`,
  `::details-content`, `<details name>`, cross-document view transitions in Firefox,
  declarative shadow DOM, and the first page view of every browser (beacons not fired yet).
  All fallbacks are chosen server-side from `Caps`; a page never carries both variants.
- **Impossible without script:** filtering as you type against server data, mirroring a
  slider's value while it moves, and a modal opened on load (the optional script adds these
  three and moving the arrow keys into combobox results), infinite scroll, persisting client-side `<details>` toggles, optimistic UI, offline,
  undo, drag and drop, inline cell editing, canvas, and feature-detecting HTML attributes from CSS.

**Verdict:** for content sites, admin panels, forms, settings pages and dashboards that refresh
per action, the platform is enough. For editors, real-time collaboration, and anything that
reacts per keystroke, it is not.

## Layout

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
docs/layers.svg             the layers diagram at the top of this file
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
loco-ui/src/_template.rs.txt  a component skeleton with a TODO per convention (not packaged)
FINDINGS.md                 what works, what needs a fallback, what is impossible without JS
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

## License

MIT, see [LICENSE](LICENSE). The component look is reproduced from Radix Themes, shadcn/ui,
Origin UI, Tremor, Dice UI and Magic UI, credited in [NOTICE](NOTICE); no code of theirs is copied.
