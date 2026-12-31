# loco-ui

[![CI](https://github.com/luis-serrano-l/loco-ui/actions/workflows/rust.yml/badge.svg)](https://github.com/luis-serrano-l/loco-ui/actions/workflows/rust.yml)
[![MSRV 1.88](https://img.shields.io/badge/MSRV-1.88-blue.svg)](loco-ui/Cargo.toml)
[![MIT licence](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**Server-rendered HTML scaffolds and components for [Loco](https://loco.rs) 1.x. Every page
works with JavaScript off.**

Since Loco 1.0, `cargo loco generate scaffold` no longer writes HTML views: it writes a JSON
API, and React pages when the app has a `frontend/`. With loco-ui the same command writes
HTML controllers and [Maud](https://maud.lambda.xyz) views instead, built from a library of
components (forms, dialogs, tables, a kanban board), with sign-in pages one command away.

**[Live demo](https://luis-serrano-l.github.io/loco-ui/)**: every component, as a static
snapshot. To see the forms post, run the server: `cargo run -p demo`, or the image in
[`docs/deploy.md`](docs/deploy.md).

![The notes list of the example app: a sidebar, a search box and a table of notes](docs/examples/loco-notes-table.png)

## Quickstart

You need Rust 1.94 or newer and Loco's CLI (Loco 1.3 or newer). About five minutes, most of
it the first compile:

```sh
cargo install loco
cargo install --git https://github.com/luis-serrano-l/loco-ui loco-ui --bin cargo-lui --features cli
cargo lui new my_app --loco
cd my_app
cargo loco generate scaffold article title:string! body:text
cargo loco start                   # http://localhost:5150
```

Sign in as the seeded account (`demo@example.com` / `demo-password`) and open `/articles`:
a list that pages, searches and sorts in the database, a form that shows its mistakes again,
a delete that asks first, and a CSV download. Turn JavaScript off and all of it still works.
[`docs/start/loco.md`](docs/start/loco.md) goes on from here, and two tutorials build one
screen step by step with its test: [on Loco](docs/start/tutorial-loco.md) and
[on plain Axum](docs/start/tutorial-axum.md). A test runs both from an empty directory.

## What a page looks like in code

A controller is an Axum handler: it takes `ui: Ui` and returns a `Page` or a `Redirect`.
`lui!` is Maud's `html!` with components written like elements.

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

`Form("/account") submit="Save" { text "name" "Name" required; }` expands to
`ui.form("/account").submit("Save").text("name", "Name").required()`, so a typo is rustc's
own "no method named `requird`" at the attribute. [`docs/api.md`](docs/api.md) has the rules.

## Why

- **It works with script off, and CI proves it.** Dialogs, menus, tabs and tables use
  `<dialog>`, `popover`, `<details>` and forms that post and redirect. Every route is rendered
  in CI by [Blitz](https://github.com/DioxusLabs/blitz), an engine with no script engine, and
  a test fails if a page ships any script but the optional one.
- **One optional script.** `/lui/enhance.js`, 18 KB (5.7 KB gzipped), makes the same forms and
  links update the page in place. Block it and nothing breaks
  ([how it works](docs/state.md#how-the-script-works)).
- **Strict Content-Security-Policy.** No inline script or handlers, so pages run under
  `script-src 'self'` ([`docs/security.md`](docs/security.md)).
- **Yours to change.** Themed by `--lui-*` tokens ([`docs/theming.md`](docs/theming.md));
  `cargo lui add <component>` copies a component's file into your app when yours differs.

It suits admin panels, dashboards, settings pages, forms and content sites, which refresh per
action. For an app that reacts on every keystroke (an editor, a live canvas), use Leptos or
Dioxus. [`docs/comparison.md`](docs/comparison.md) sets it beside maud-ui, htmx with Maud,
Leptos and Dioxus.

## More for Loco

- `cargo lui install` sets up an existing Loco app; `cargo lui auth` adds sign-in, sign-up,
  password reset, email verification and magic-link pages.
- `loco::Valid<T>` shows a bad form again with each field's message; generated lists page,
  search and sort in the database.
- [`docs/loco.md`](docs/loco.md) is the guide; [`examples/loco-app`](examples/loco-app) is a
  notes app with accounts, notebooks, tagged notes and a task board.

## Not on Loco?

The core is plain functions over strings, so it works with any Rust server.

- **Axum:** `features = ["axum"]` gives the `Ui` extractor and `IntoResponse` for `Page` and
  `Redirect` ([`docs/start/axum.md`](docs/start/axum.md)). `cargo lui new my_app` writes a
  starter app, and [`examples/admin`](examples/admin) is an admin panel on Axum and SQLite.
- **Anything else:** no features; `Ui::from_request(path, query, cookies)` gives the builders
  and `.into_string()` the HTML ([`docs/start/any-server.md`](docs/start/any-server.md)).

```toml
[dependencies]
loco-ui = { git = "https://github.com/luis-serrano-l/loco-ui", features = ["axum"] }
maud = "0.27" # `lui!` and `html!` expand to `maud::` paths, so your crate names it too
```

## What is in it

Primitives (button, input, card, badge, icon, layouts), components built from them (dialog,
tabs, table, form, menu, combobox), widgets (calendar, kanban, uploads) and whole-page
blocks (app shell, auth, settings, list, record, error pages). Each has a page in the
[demo](https://luis-serrano-l.github.io/loco-ui/) with its code, props and keyboard keys.
The browser check walks every component page with the keyboard alone (order, visible focus,
focus back on the button after a dialog or menu closes); what a screen reader says is a
script to run by hand, [`docs/screen-reader.md`](docs/screen-reader.md), not yet run.
The components' own words are translatable (`i18n::Strings`; the demo has Spanish), and
[`docs/components.md`](docs/components.md) writes a component of your own in about 30 lines.

Start with the twenty an app cannot do without. All are `stable`, and each was reviewed
against the conventions and measured in a browser at 320 and 1280px before it was listed:

| For | Builders |
|---|---|
| Layout | `stack`, `cluster`, `grid`, `split`, `card` |
| Forms | `button`, `input`, `select`, `combobox`, `form` |
| Data | `table`, `pagination`, `stat`, `badge`, `empty_state` |
| Overlays and navigation | `dialog`, `menu`, `tabs` |
| Feedback | `flash`, `toasts` |

46 more are stable, 66 in all, and those are what the crate gives you by default. A stable
builder changes only in a breaking release, with a migration note in the changelog. The
other 34 are beta: new, a setter may still be renamed, and they are compiled only when you
ask for them:

```toml
loco-ui = { version = "0.2", features = ["axum", "unstable"] }
```


What counts as breaking, including a change of look, is in
[`docs/stability.md`](docs/stability.md), with the versions supported: Rust 1.88 (1.94 with
Loco), Axum 0.8, Maud 0.27, Loco 1.3 or newer; CI builds the oldest of each and runs
`cargo-semver-checks` on every push. The first Chrome, Firefox and Safari version with each
component's full behaviour, and what is tested, is in [`docs/browsers.md`](docs/browsers.md).
An app that already uses Tailwind, htmx or Alpine keeps it:
[`docs/beside.md`](docs/beside.md) has the one setting each needs.

<details>
<summary>Every component, the platform features it uses and its fallback</summary>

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
| Grid | - | content | `repeat(auto-fill`, `min(` | 57 / 52 / 10.1; 79 / 75 / 11.1 | none needed | No |
| Split | - | content | `flex-wrap`, `min-inline-size` | 29 / 28 / 9; 57 / 41 / 12.1 | none needed | No |
| Calendar | shadcn Calendar | content | `<table>`, `aria-current="date"`, `role="radiogroup"`, `:has(:checked)` | 1 / 1 / 1; 1 / 1 / 1; 1 / 1 / 1; 105 / 121 / 15.4 | without :has() the picked radio's day is not filled in; it is still checked and posts | Partly: changing month in place and arrow-key moves between days need script |
| Date picker | shadcn Date Picker | content | `popover`, `anchor-name`, `<input type="date">` | 114 / 125 / 17; 125 / 147 / 26; 20 / 57 / 14.1 | without popover the calendar is laid out in the form; .native() is the browser's own control | Partly: writing the picked day onto the button before the form is sent needs script |
| Dialog | Radix Themes Dialog and AlertDialog | viewport | `<dialog>`, `command="show-modal"`, `<form method="dialog">`, `closedby`, `@starting-style`, `transition-behavior: allow-discrete` | 37 / 98 / 15.4; 135 / 144 / 26.2; 37 / 98 / 15.4; 134 / 141 / 26; 117 / 129 / 17.5; 117 / 129 / 17.4 | link to #id opens it through a :target rule, chosen server-side; the confirm footer is a plain form either way | No |
| Popover menu | Radix Themes Popover and DropdownMenu | content | `popover`, `anchor-name`, `@starting-style`, `transition-behavior: allow-discrete` | 114 / 125 / 17; 125 / 147 / 26; 117 / 129 / 17.5; 117 / 129 / 17.4 | no anchor: UA-centred popover; no popover: <details> dropdown (submenus nested); actions are plain post forms either way | No |
| Tabs | Radix Themes Tabs and TabNav | container | `hidden`, `view-transition-name`, `container query` | 1 / 1 / 1; 111 / 144 / 18; 105 / 110 / 16 | no view transitions: the chip appears on the new tab; the narrow-screen select has a Go button; without container queries the tabs keep their narrow layout | No |
| Accordion | shadcn Accordion | content | `hidden` | 1 / 1 / 1 | none needed: every toggle, expand and collapse is a link | No |
| Combobox | shadcn Combobox | content | `<datalist>`, `<optgroup>`, `<search>`, `aria-live` | 20 / 4 / 12.1; 20 / 4 / 12.1; 118 / 118 / 17; 1 / 1 / 1 | none needed: chips, results and the create row are links and forms | Partly: static suggestions and per-submit results; live filtering and arrow keys into the results need script |
| Load-more list | shadcn Pagination | content | `view-transition-name`, `scroll-margin` | 111 / 144 / 18; 69 / 90 / 14.1 | plain navigation to ?page=n#more | Partly: click-to-load; scroll-to-load needs script |
| Table | shadcn data table, Origin UI | container | `?sort.<id>=<col>`, `<search>`, `aria-sort`, `form attribute`, `<details>`, `<colgroup>`, `tabular-nums`, `position: sticky`, `view-transition-name`, `aria-busy`, `container query` | 1 / 1 / 1; 118 / 118 / 17; 1 / 1 / 1; 10 / 4 / 5.1; 12 / 49 / 6; 1 / 1 / 1; 52 / 34 / 9.1; 56 / 32 / 13; 111 / 144 / 18; 1 / 1 / 1; 105 / 110 / 16 | without container queries the table keeps its narrow form, low-priority columns listed under the first cell; otherwise none needed: sorting, filtering, column choice and the bulk form are plain navigations and posts; select-all posts `all=1` with the query instead of ticking boxes | No |
| Paged table | shadcn data table, Origin UI | container | `?page.<id>=n`, `<select>`, `<input type="number">`, `<output>` | 1 / 1 / 1; 1 / 1 / 1; 6 / 29 / 5.1; 10 / 4 / 7 | none needed: every control is a link or a form | No |
| Wizard | Origin UI Stepper | container | `<form method="post">`, `aria-current="step"`, `<fieldset>`, `formnovalidate`, `<progress>` | 1 / 1 / 1; 1 / 1 / 1; 1 / 1 / 1; 4 / 4 / 5; 8 / 16 / 6 | none needed: one form per step, PRG between them | No |
| Validated form | shadcn Forms, Radix Themes | container | `required`, `pattern`, `:user-invalid`, `<fieldset>`, `<output>`, `type=date`, `accept`, `field-sizing` | 4 / 4 / 5; 4 / 4 / 5; 119 / 88 / 16.5; 1 / 1 / 1; 10 / 4 / 7; 20 / 57 / 14.1; 1 / 1 / 1; 123 / no / no | server re-renders with messages; no early styling; textareas keep their rows; the counter shows the submitted length | No |
| Error summary | shadcn Alert (destructive) | content | `role="alert"`, `aria-labelledby`, `autofocus` | 1 / 1 / 1; 1 / 1 / 1; 79 / 110 / 15.4 | where autofocus only works on form controls the summary is still first in the form and read out as an alert | Partly: moving the focus into the field a link points to needs script |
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
| Sidebar | shadcn Sidebar | content | `aria-current="page"`, `::details-content` | 1 / 1 / 1; 131 / 143 / 18.4 | the plain column, with no fold button, without ::details-content | Partly: collapsing to an icon rail kept between pages needs script |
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

</details>

[`FINDINGS.md`](FINDINGS.md) lists what the platform does without script, what needs a
fallback today and what is impossible without script.

## Status

Pre-release: not on crates.io yet, so install from the repository as above. The first
published version will be 0.2.0. Issues and questions are welcome;
[`.github/CONTRIBUTING.md`](.github/CONTRIBUTING.md) covers running the demo, the layout of
the repository and the conventions.

## License

MIT, see [LICENSE](LICENSE). The component look is reproduced from Radix Themes, shadcn/ui,
Origin UI, Tremor, Dice UI and Magic UI, credited in [NOTICE](NOTICE); no code of theirs is copied.
