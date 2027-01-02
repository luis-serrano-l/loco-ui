# Changelog

All notable changes to `loco-ui` and `loco-ui-caps`. Both crates share a version. The format
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.3.0] - 2027-01-02

The first publish: 0.2.0 was prepared and never published, and the changes since then
break its API. Changes are listed by milestone, newest first.

### Breaking changes in 0.3.0

One line each; the milestone's bullet below says what to write instead.

- M58: eleven beta builders are deleted: `center`, `spacer`, `hover_card`, `marquee`,
  `context_menu` and the blocks `pricing_page`, `inbox_page`, `invoice_page`,
  `onboarding_page`, `billing_page`, `schedule_page`.
- M58: the beta builders are behind a cargo feature, `unstable`, off by default.
- M58: `Component`, `Icon` and `caps::Cap` are `#[non_exhaustive]`.
- M58: tabs and table write the narrow layout as the base and widen it with container
  queries.
- M58: a combobox is its own swap root, and its chip is `class="lui-combobox-chip"` alone.
- M58: a `.get()` form fills its fields from the query of the request.
- M58: `Search::results_id` is `Search::aria_controls`.
- M58: a spinner's label is hidden text inside the `role="status"` element.
- M58: the record page's title is `<h1 class="lui-record-title">`.
- M50: a `Card`'s title and a `Kanban`'s column titles are `<h2>`, not `<h3>`.
- M50: a code block's `<pre>` is `role="group"`, not `role="region"`.
- M49: the `ar` locale is gone.
- M47: the stylesheet no longer styles a bare `<table>`, `<th>` or `<td>`.

### Changes by milestone

#### M58

- **Breaking** (beta builders, behind `unstable`): eleven are deleted, with their CSS,
  `Component` variants, words in `i18n::Text` and the `--lui-marquee-duration` token. 89
  builders remain, 66 stable and 23 beta. What to write instead:
  - `ui.center()`: `ui.stack().align(Align::Center).justify(Justify::Center)`.
  - `ui.spacer()` in a row: `ui.cluster().between()`, or `.end()` for one item pushed
    to the end.
  - `ui.hover_card(..)`: `ui.popover(..)`, which opens on a click and so works on a touch
    screen and from the keyboard.
  - `ui.context_menu(..)`: `ui.menu(..)` on a button beside the item; without script the
    two were the same markup.
  - `ui.marquee(..)`: nothing in the crate; it was decoration. Its CSS is in git history.
  - The blocks `pricing_page`, `inbox_page`, `invoice_page`, `onboarding_page`,
    `billing_page` and `schedule_page`: each was one page of one app. Copy the file from
    `loco-ui/src/blocks/` at commit `2117e96`, the last that has them, into your app.
  `cargo lui add marquee` is gone with it.

Five changes to stable builders, each with what to do about it.

- **Breaking**: tabs and table write the narrow layout as the base and widen it with
  `@container (width >= 30rem)` and `(width >= 48rem)`. Nothing moves in a browser with
  container queries (Chrome 105, Firefox 110, Safari 16). An older browser, and Blitz, now
  get the narrow layout: `.priority(2)` and `.priority(3)` columns are listed under the
  first cell, `.select_below()` tabs show their select, vertical tabs stack. To keep the
  wide layout there, drop `.priority(..)` and `.select_below()`.
- Fixed: vertical tabs put the panel under the titles below 30rem. The rule that did this
  was written on the tabs' own container, which a container query cannot style, so it never
  applied.
- Fixed: while a table row is being edited no column hides, so an edit box in a
  `.priority(2)` or `.priority(3)` column is in reach in a narrow table; the table scrolls
  sideways inside its frame instead. The `lui-table-p2`, `lui-table-p3` and
  `lui-table-more` classes are absent from that response.
- **Breaking**: a combobox is its own swap root: `<search class="lui-combobox"
  id="lui-combobox-<name>" data-lui="swap">`, so it filters as you type with nothing around
  it. Remove a `data-lui="swap"` wrapper written only for it. Where the search must also
  update something outside the combobox (a list it filters), name that root:
  `.target("notes-list")`, as `examples/loco-app` does; the combobox then carries
  `data-lui-target` and is not a root itself.
- **Breaking**: a combobox chip is `class="lui-combobox-chip"` alone, styled by the
  combobox's CSS; it no longer carries `lui-tag-input-chip`. `.subset(&[Component::Combobox])`
  no longer needs `Component::TagInput`. A stylesheet that restyled the chips through
  `.lui-tag-input-chip` selects `.lui-combobox-chip` instead.
- **Breaking**: a `.get()` form fills its fields from the query of the request, so a filter
  form shows what it filtered by without `.values(..)`. A field's own `.value(..)` and
  `.values(..)` still win, and password and file fields are never read from a URL. To keep
  a field empty when the query has a parameter of its name, give the field another name.
- Fixed: a tab title longer than the tabs is cut at their edge instead of overflowing; a
  checkbox with no label around it (a table's row box) takes touches in a 44px area on a
  coarse pointer.
- The demo has a landing page at `/`: what the library is, a live component beside its code
  with a switch that serves the page without the script, four things that usually need a
  script, how a page is answered, and what is in the library. The gallery of every component
  moved to `/components`, with a link to each layer at the top.
- The static export's "Static snapshot" notice is one quiet line that opens, not a yellow
  alert; on the landing page it sits above the footer, so the headline comes first.
- Fixed: in Chrome, focus on the picker button of a date or time field, and on a carousel's
  generated previous, next and dot buttons, draws a ring.
- Fixed: in WebKit, Escape closes the command palette. Its field is `type="text"` now, not
  `type="search"`: WebKit gives Escape in a search field to the field and the popover
  stayed open. The field loses the browser's clear button; a selector on
  `.lui-palette-input[type=search]` no longer matches.
- Fixed: in WebKit, a date or time field draws its focus ring (focus there is on a part
  inside the field, which matches `:focus-within` and not `:focus-visible`).
- New: `.id(..)` on `Select`, `Combobox` and `RadioGroup`, for two with one name on a page.
  The ids without it are unchanged.
- New: `ui.checkbox(..).hide_label()` and `ui.switch(..).hide_label()` render the control
  alone, the label as its `aria-label`. The table's row and select-all boxes are built this
  way; their markup is unchanged.
- **Breaking**: `Component`, `Icon` and `caps::Cap` are `#[non_exhaustive]`, so a release
  can add a component, an icon or a capability without breaking a `match`. A `match` on
  one of them outside the crate now needs a `_ => ..` arm; constructing and comparing
  variants is unchanged. `cargo-semver-checks` found it: `Component::Resizable`, added
  after the 0.2.0 release commit, was a breaking change by Cargo's rules.
- Supported versions are written down and built: Rust 1.88 (1.94 with `loco`), Axum 0.8,
  Maud 0.27, Loco 1.3 or newer (`docs/stability.md`). CI's new `oldest` job tests Axum
  0.8.0 with Maud 0.27.0 on Rust 1.88 and Loco 1.3.0 on Rust 1.94, pinned in `ci/`.
- CI's `semver` job covers `loco-ui-macros` too, runs on every push and blocks: a break in
  the Rust API fails unless the same push adds a "**Breaking**" bullet here
  (`scripts/semver.sh`; `--release` checks the version bump against the last release).
- **Breaking**: the beta builders (34 then, 23 after the deletions above) are behind a cargo feature, `unstable`, off by default.
  An app that uses one adds it: `features = ["axum", "unstable"]`. Without it the builder,
  its `Component` variant, its CSS and its `props()` entry are not compiled. They are
  `container`, `section`, `inset`, `center`, `spacer`, `aspect_ratio`, `scroll_area`,
  `code_block`, `blockquote`, `prose`, `indicator`, `popover`, `hover_card`, `context_menu`,
  `collapsible`, `nav_menu`, `toggle_group`, `carousel`, `marquee`, `timeline`, `tree`,
  `resizable`, `chart`, `sortable`, `rating`, `tag_input`, `input_otp` and the blocks
  `dashboard_page`, `pricing_page`, `inbox_page`, `invoice_page`, `onboarding_page`,
  `billing_page`, `schedule_page`. The `cli` feature turns it on, so `cargo lui add` and
  `cargo lui info` still know them.
- Twenty more builders are stable, 66 in all, each reviewed against the conventions first:
  `heading`, `text`, `link`, `kbd`, `code`, `spinner`, `banner`, `steps`, `error_summary`,
  `description_list`, `checkbox_group`, `number`, `search`, `sidebar` and the blocks
  `app_shell`, `auth_page`, `record_page`, `settings_page`, `list_page`, `error_page`.
  What the review changed in them follows.
- **Breaking**: `Search::results_id` is `Search::aria_controls`, after the attribute it
  sets. Rename the call.
- **Breaking**: a spinner's label is hidden text inside the `role="status"` element
  (`<span class="lui-sr">`), not an `aria-label`, so a screen reader announces it when the
  spinner appears. A test or stylesheet that looked for `aria-label` on `.lui-spinner`
  reads the text instead.
- **Breaking**: the record page's title is `<h1 class="lui-record-title">`; a long title
  wraps and the actions wrap under it. New `RecordPage::id` names the delete dialog
  (default `lui-record-delete`), for two record pages in one document.
- New: `ErrorSummary::id`; the title's id follows it (`<id>-title`), so two summaries on a
  page do not share one.
- New: `Text::ShowOrHide`, the name of the sidebar's fold button ("Show or hide {}"), which
  was English only. A language added with `Strings::with` should set it.
- Fixed: `Search::keep` carries every value of a repeated query key, not the first.
- Fixed: a number field writes `0.3` for 0.1 + 0.2, not `0.30000000000000004`.
- Fixed: a `"` in a chart label or title no longer ends the SVG attribute it is written in.
- Fixed: a banner and an alert derive the dismiss cookie's name the same way, and any text
  gives a name a cookie accepts.
- Fixed: a step that is done and has an error shows the error.
- Fixed: `.subset(..)` always includes the text and heading styles the other components
  lean on, and the settings page's columns cannot be pushed wider than the page.
- Fixed: 44px targets on a coarse pointer for a link outside a paragraph, the error
  summary's links and the settings page's navigation; long text wraps in an error summary,
  a description list's terms and the auth card's title.
- New: the demo and `examples/loco-app` build as container images (`demo/Dockerfile`,
  `examples/loco-app/Dockerfile`, `docs/deploy.md`), each with `GET /healthz`. The demo
  reads `HOST` for the address it binds. The notes app has a production configuration and
  `DEMO_RESET_MINUTES`, which seeds the demo account and puts the data back on that
  interval. `scripts/images.sh` and CI's `images` job build and start both.
- New: two tutorials, one CRUD screen each with its test: `docs/start/tutorial-loco.md`
  (the generator writes it) and `docs/start/tutorial-axum.md` (by hand). The installer's
  tests run every command and block of both pages from an empty directory.
- New: the browser check walks the 77 component pages with the keyboard alone, with and
  without the reported features: Tab visits the controls in the order the page is written
  in, each stop shows where focus is, and a dialog, drawer, menu, popover card, context
  menu, hover card and command palette opened with Enter put focus back on their button
  after Escape. Nothing failed, so no component changed. `docs/screen-reader.md` is a
  script of 54 steps for NVDA with Firefox and VoiceOver with Safari on the twenty; it has
  not been run.
- Fixed, from the look check on the twenty (now run: `scripts/look.sh` takes its shots
  through geckodriver): a table on a card or panel is one surface, where its sticky first
  columns and scroll shadows painted the page background; vertical tabs in a narrow
  container take the full width, with the rule under the titles; a card's header action
  no longer wraps under a short title in a narrow card; the text of a file field is
  centred in the control; the selected colour preset shows its colour, not the pressed
  button's grey.
- New: `cargo lui install` and `cargo lui auth` upgrade an app set up by an older version.
  They record what they write in `.cargo-lui` (commit it), replace a file that is still
  as written (`upgraded`), keep one you edited (`kept`, `--force` overwrites), and move
  the `loco-ui` git pin `install` wrote to the installer's commit. An app installed
  before this is recognised from the hashes of the past templates. Until now every file
  of an older install was reported as edited and kept. `docs/loco.md`, Upgrading.

#### M57

- The README leads with twenty stable builders, each reviewed and measured at 320 and
  1280px. Pagination is stable.
- Fixed: a dialog opened by the server (`?dialog=<id>`) can be closed in a browser without
  invoker commands; its close links go to the page without the parameter.
- Changed: `EmptyState::link` and `::action` add instead of replacing, so several of each
  show; the first action is the primary button.
- New: `Text::TrendUp`, `TrendDown` and `TrendFlat`, the words a screen reader hears for a
  stat's arrow. A language added with `Strings::with` should set them.
- Fixed: long unbroken text wraps in card headings, toasts, flash messages, field labels,
  help and errors, the empty state, stat tiles, menu items and dialog titles; a button is
  never wider than its container.
- Fixed: 44px targets on a coarse pointer for tab titles, table sort links, the column
  chooser, the detail summary, a linked badge and a submenu opener in the fallback menu.
- Changed: a tabs id with characters outside letters and digits is now sanitised
  (`enhance::swap_id`); size 1 tabs use the smaller text.
- New: `docs/stability.md` says what a breaking change is here, including a change of
  look, and what a beta builder may still change.
- New: `docs/browsers.md`, generated: per component, the first Chrome, Firefox and Safari
  version with its full behaviour, and what is tested.
- Fixed, in what `cargo lui auth` writes (rerun it, or copy the three changes from
  `loco-templates/auth/`): sign-up and reset refuse a password under 8 characters; sign-in
  takes as long for an unknown email as for a wrong password; a magic link opened with GET
  shows a button and only its POST signs in, so a mail scanner no longer spends the link.
- Docs: a threat model for the generated account pages in `docs/security.md`, with what is
  left to the app (rate limiting, token revocation).
- Fixed: the script leaves a link click another script has cancelled (`preventDefault`),
  as it already left submits. With htmx's `hx-boost` a link in a swap root was fetched twice.
- Docs: `docs/beside.md`, loco-ui on a page with Tailwind, htmx or Alpine; the browser
  check loads each beside the script.
- Docs: what rust-analyzer gives inside `lui!` (hover, definition, error positions,
  completion and its two gaps), in `docs/ergonomics.md`.
- Docs: components inside a Tera view of a Loco app, in `docs/start/loco.md`; the example
  app's `/about` is one.
- CI: the browser check runs in Chrome as well as Firefox (`BROWSER=chrome`); WebKitGTK
  runs it and reports.
- CI: a weekly run on the newest Rust, dependencies and Firefox (tests, installer, browser
  check, advisories) that opens an issue when one fails.
- CI: the `lui!` error messages are checked on one pinned compiler (1.101), so a new Rust
  release no longer fails the tests.

#### M56

- **Changed: the spacing tokens are golden-ratio steps.** `--lui-space-1` to `-16` are now
  4, 8, 12, 20, 32, 52, 84, 136 and 220px (were 4, 8, 12, 16, 24, 32, 40, 48, 64). The
  names are the same, so `.gap(n)`, `.padding(n)` and `var(--lui-space-n)` compile as
  before, and steps 1 to 3 did not move. In an app, `gap(4)` is 4px wider; `gap(6)` is 32
  (was 24), `gap(8)` 52 (was 32), `gap(10)` 84, `gap(12)` 136, `gap(16)` 220. To keep the
  old distance, go down one name from 8 (`gap(8)` to `gap(6)`). The list is
  `layout::SPACE_STEPS`; `docs/theming.md` says which step is for what.
- Changed: forms, dialogs, drawers and record pages have 20px gaps and padding (were 24).
- The static demo disables every form and link that needs the server and tags each with
  "Needs the server", instead of answering 405 or reloading the page.
- The demo no longer shows "beta" badges; the status is still in `spec/components.json`
  and the README matrix.

#### M55

- Fixed: `cargo loco generate scaffold` failed in every app made with Loco 1.3 or 1.4,
  whose generator uses Tera 2. The scaffold templates are ported; **the `loco` feature now
  needs loco-rs 1.3 or newer**. An app that installed the templates before runs
  `cargo lui install --force` to refresh them.
- Changed: `cargo lui scaffold --parent` writes the parent into the app's controller
  template for the run instead of the `LUI_PARENT` variable, which Tera 2 cannot read.
- Fixed: cargo no longer prints `error: missing key for inline table element` in an app
  that depends on the repository (the Axum starter's manifest template is `Cargo.toml.t`).
- README rewritten for Loco users, with a quickstart that was run from nothing. Its
  reference sections moved to `docs/security.md` (new, at `/docs/security`),
  `docs/latency.md`, `docs/state.md`, `docs/start/any-server.md` and
  `.github/CONTRIBUTING.md`.
- The script's size is stated once and the same everywhere: 18 KB as served, 5.7 KB gzipped.

#### M54

- `examples/admin`: an admin panel on plain Axum and SQLite (`sqlx`, Argon2id, sessions in
  the database), with users, roles and an audit log on the list, record, settings and auth
  blocks. `cargo run -p admin`; `cargo test -p admin` drives every page without script and
  takes Blitz shots.
- The demo's `/examples` gallery shows both example apps, each under its own heading.
- Fixed: `list_page` marks the current filter when its href's value is encoded
  (`?action=signed+in`); it compared the encoded text with the decoded parameter.
- Fixed: a `.reveal()` card or stat tile ends its fade once it is fully in view
  (`animation-range: entry 0% entry 100%`, was `cover 30%`), so one near the end of a page
  that cannot scroll further is no longer left half faded.

#### M53

- Resizable panes: `ui.resizable(label).first(..).second(..)` with `.value`, `.min`,
  `.max`, `.step` and `.id`. The first pane's share is `size.<id>` in `UiState` (query,
  then the `lui-ui` cookie). Two links move the divider a step; with the script it drags
  and answers the arrow keys, Home and End. Demo at `/resizable`.
- The enhancement script is 17.9 KB served (budget 18 KB, was 16).
- Fixed: today's title on the schedule page met contrast in light mode only.

#### M52

- Four page blocks: `ui.list_page(..)` (search box, filter links, count, the list),
  `ui.onboarding_page(..)` (position, steps, the current step in a card, Skip),
  `ui.billing_page(..)` (plan, usage bars, payment method, invoices) and
  `ui.schedule_page(..)` (an agenda by day with previous, today and next links and room for
  a month calendar). Demo pages under `/blocks/`.
- New `Text` entries: `CurrentPlan`, `Usage`, `PaymentMethod`, `Invoices`, `Today`,
  `NoEvents`. An app with its own `Strings` table adds them.
- A test fails when a `--lui-*` token is used without a fallback and never defined.

#### M51

- The Loco example's model tests assert on tags, the listing, `updated_at` and the foreign
  keys; its one long page test is six, by area.

#### M50

- **Breaking**: a `Card`'s title and a `Kanban`'s column titles are `<h2>`, not `<h3>`, so
  they never skip a level under a page's `<h1>`; `.as_h(level)` on both sets another level.
  CSS that selected `.lui-kanban-head h3` selects `.lui-kanban-column-title`.
- **Breaking**: a code block's `<pre>` is `role="group"`, not `role="region"`: a page of
  examples no longer fills the landmark list.
- `Breadcrumbs::aria_label` and `Pagination::aria_label` name the landmark on a page with two.
- The published crates deny `clippy::unwrap_used` and `expect_used` outside tests.
- Tests: every route is checked for heading order, one `<main>` and a name on every
  visible control; axe fails on moderate violations too.
- CI: a link check, and a benchmark comparison on pull requests (`scripts/bench-gate.sh`)
  that reports and does not block yet.

#### M49

- **Breaking**: the `ar` locale is gone. `Strings::new("ar")` gets English's direction,
  plural rule, separators and first day; set them with `with_dir`, `with_plural`,
  `with_number` and `with_first_day`. Hebrew (`he`) is the built-in right-to-left locale.
- The demo offers English and Spanish, and its static snapshot holds both (`es/`), with
  the language buttons as links.

#### M48

- `lui!(build: Name(..) { .. })` returns the component's builder instead of `Markup`, for a
  route that calls a method on it before rendering (`palette.exact()`, `wizard.at(step)`).
  One component only; `lui!(ctx => build: ..)` reads another `Ui`.

#### M47

- **Breaking**: the stylesheet no longer styles a bare `<table>`, `<th>` or `<td>`. `ui.table`,
  the calendar and the invoice block carry their own cell rules and look the same; a table
  an app writes by hand is unstyled unless it sits in `ui.prose()` or the app styles it.
- Rows outside `ui.table` no longer tint on hover (the reset gave every `tbody tr` one).

## [0.2.0] - 2026-10-15 (not published)

Never published to crates.io: the release was prepared and the work went on, so 0.3.0 is
the first publish. The API of the 0.1.0 prototype is gone: components are builders reached
from `ui` (M18) instead of functions taking options structs, so this section lists changes
by milestone, newest first, rather than against 0.1.0.

### Breaking changes in 0.2.0

One line each, from M32 on; the milestone's bullet says what to write instead. The M14 to
M16 entries are older still and describe options structs that M18 replaced.

- M38: a control's derived id is `f-` plus the slug of its name, lowercased and without
  trailing dashes: `user[email]` is `f-user-email`, `firstName` is `f-firstname`.
- M38: the last deprecated setters are gone: `Combobox::multi` and `ToggleGroup::multi`
  (use `.multiple()`), `ToggleGroup::item` (`.option()`), `Select::content` (`.body()`).
- M38: a Table column modifier or a ToggleGroup option modifier after another kind of item
  panics in debug builds and does nothing in release.
- M45: `Strings` gained fields, so a struct literal of it no longer compiles; its
  `PartialEq` leaves out the plural rule.
- M43: the `cargo-lui` binary needs the `cli` feature.
- M43: the scaffold's `views::<plural>::list` takes a `base` path (template copies only).
- M41: a table sorts by several keys, `?sort.<id>=name,-size`; `dir.<id>` and `Keys::dir`
  are gone and `Table::sort()` / `TableQuery::sort()` return a slice.
- M41: the bare `q`, `sort`, `dir`, `page` and `cols` table keys are no longer read.
- M41: `TableOptions`, `ui.table_with` and `PagedTableOptions` are removed; `Table::empty`
  takes any `Render`.
- M40d: Progress prints its percentage only with `.show_value()`.
- M40d: Menu positions are logical keywords (`block-end span-inline-start`).
- M40c: `ui.number(f64)`, the number formatter, is `ui.format_number(f64)`.
- M40c: Calendar and DatePicker lose the `.disabled(fn)` aliases; `disabled_dates` takes
  `&|d| ..`.
- M40b: the wizard's step list classes are `lui-steps-*`.
- M39: the stylesheet is five cascade layers.
- M39: colour tokens are `light-dark()` declarations; `layout::DEPTH_*`, `EFFECTS_*`,
  `Palette::declarations` and `DerivedScale::css` are gone.
- M39: `Tokens` values are `Cow<'static, str>` and `Tokens` has new fields.
- M39: no default header (`layout::header()` is gone).
- M38: `PropKind::Choice` is a new variant.
- M38: `Button::size` and `Badge`'s tone and look take the `variant` enums.
- M38: toned, varied and sized buttons and badges carry `data-tone`, `data-variant`,
  `data-size` in the HTML.
- M38: the `#[deprecated]` M32 names are gone (all but four, see M38).
- M38: Tabs and Accordion are links and panels, not `<details>`.
- M38: `slug` keeps letters in any script, and derived ids have a `lui-` prefix.
- M38: `Input::number(min, max)` takes `impl Into<Bound>`; Range, Meter and Counter hold
  `f64`.
- M35: the `Ui` extractor's `Rejection` is `Response`.
- M35: `Redirect::save` and `forget` need `T: DeserializeOwned`.
- M35 (`loco-ui-caps`): `beacon_cookie` and `cookie_for` take a `secure` flag.
- M32: `ui.stack()`, `ui.cluster()` and `ui.grid(min)` take their content as `.body(..)`.
- M32: `ui.select`, `ui.color`, `ui.range` and `ui.range_pair` read their value from the
  query; their `.label(..)` is gone.

### `loco-ui`

#### M46 · Tests that would have caught the audit's bugs

- A unit test module in every component and block file (242 new tests): the default render
  shape, the setters' behaviour and the caps branches.
- `loco_ui::field_id(name)` is public: the id a control posting `name` gets, which the
  error summary links to. A component copied by `cargo lui add` calls it.
- Keyboard fixes from the `KEYS` audit. Enter in a field presses the form's main button:
  the Wizard (not Skip), a `.typed()` Counter (Set, not decrement) and a `Form` whose
  `.body(..)` holds buttons start their form with a hidden copy of it. With the script,
  Escape closes the `<details>` fallback of the popovers and hides a tooltip; focus survives
  a form post that updates in place (it was lost while the busy form's buttons were
  disabled), stays with a moved Kanban or Sortable card (move buttons get ids) and lands on
  the Pager's first new row; the Combobox leaves the arrows to the datalist when it has no
  results. Browser checks for each.
- Keyboard checks in `scripts/browser-check.mjs`: Escape closes the drawer, popover card,
  context menu, hover card and palette by a real key press, and without the script Tab
  reaches every control on every component page under both capability variants.

- Property tests (`proptest`, `loco-ui/tests/prop.rs`): any path, query and cookie build a
  `Ui`, a `UiState` and a `TableQuery` without a panic; `href`, the `lui-ui` cookie, `Caps`
  (query and cookies) and `Date` read back what they write; `slug` stays id-safe and stable;
  `minify_css` keeps every brace and is idempotent. Random token streams through the `lui!`
  walker give markup or an error, never a panic.
- The demo parses every route with `html5ever` under all and no capabilities, light and
  dark, and fails on parse errors, duplicate ids, references to ids that do not exist,
  interactive content inside a link, button or `<summary>`, nested forms and `<img>`
  without `alt`. What it found (links in `<summary>`, one derived id for two forms, ids
  repeated by the index previews and the props playground) was fixed in M38 and M42, so
  `CONFORMANCE_BUGS` is empty; the test fails when a fixed bug stays listed.
- `insta` snapshots of every builder's header example under all and no capabilities in
  `loco-ui/tests/snapshots/`; review changes with `cargo insta review`.
- A test renders each setter whose `PROPS` entry names an HTML attribute and checks the
  attribute appears.
- `scripts/verify.sh` skips the Blitz crate unless given `--full`.

#### M45 · i18n that survives a second language

- `Strings` carries more than words. `Strings::new(tag)` takes CLDR data for en, es, fr, de,
  ar, he, ru and pl from the tag (English's for any other): `dir()` (written as
  `<html dir>`), a plural rule, number separators and the first day of the week, each
  overridden by `with_dir`, `with_plural`, `with_number` and `with_first_day`. `?dir=rtl` or
  `?dir=ltr` on any page overrides the direction (`ui.dir()`).
- `Strings::count(text, n)` and `ui.count(..)` pick a counted text's form: a text written
  `one:{} match|other:{} matches` holds one form per CLDR category (`Plural`), `other`
  standing in for a missing one. `Text::Matches` is written that way; `Text::OneMatch` is
  gone (M38).
- `Strings::number(f64)` and `ui.format_number(..)` (renamed from `ui.number` in M40c, which
  took the name for the number field) write `1,234.5`, `1.234,5`, `1234` / `12.345`
  (Spanish) or `1 234,5`. The paged table's range and page numbers, the pager, counter,
  meter and stat use them.
- `Strings::date` and `Strings::date_long`. The calendar's column heads come from new texts
  (`Text::MondayShort` to `SundayShort`) instead of the first two letters of the weekday,
  and its rows start on the language's first day; `.sunday_first()` still wins.
- App texts: `Strings::with_custom(&[(key, text)])`, read by `Strings::custom(key)` and
  `ui.text_key(key)` (visitor's language, then the default one, then the key).
- `Strings::from_lookup` keeps its tables in a fixed `OnceLock` registry (32 languages)
  instead of leaking a box per table.
- The star after a required label is `<span class="lui-field-required" aria-hidden="true">`;
  a form with a required field shows "* required" (`Text::RequiredHint`, also hidden from
  screen readers, which hear the `required` attribute).
- Validator messages (`FieldErrors`, `Submitted`, `Valid`) come from new `Text::Field*` and
  `Text::FormCheck` texts: `Valid` writes the visitor's language, the others the app's
  default; `Submitted::strings(ui.strings)` picks the visitor's.
- `Text::month(0)` no longer underflows. `i18n::languages(&[])` no longer panics on the next
  request.
- **Breaking:** `layout::layout` and `layout::layout_with` (both wrote `lang="en"`) are
  deleted. Use `ui.page(..)`.
- **Breaking:** `Strings` gained fields, so a struct literal of it no longer compiles (its
  fields were private already); its `PartialEq` leaves out the plural rule.

#### M44 · Repo tooling

- Skills `new-component`, `look-check`, `roadmap-tick` and `release`, the
  `component-reviewer` agent, a component template (`loco-ui/src/_template.rs.txt`, not
  packaged), hooks for `cargo fmt` and the `<script>` check, and `scripts/check-script.sh`
  shared by `verify.sh`, CI and the hook.

#### M43 · `cargo lui add`, `cargo lui new`, and a scaffold that searches and sorts

- **Breaking (installer):** the `cargo-lui` binary needs the new `cli` feature
  (`cargo install --git .. loco-ui --bin cargo-lui --features cli`). The feature brings
  `toml_edit` and `serde_json` for the binary only; `cargo tree -p loco-ui` without it lists
  no new crate.
- `cargo lui add <name>..` copies a component's file from the app's loco-ui dependency into
  `src/ui/app_<name>.rs`, whole (header, doctests, `PROPS`, `CSS`), as `ui.app_<name>(..)`
  with an `App<Name>Ext` trait, registered in `src/ui/mod.rs`, `src/lib.rs` and the `css`
  list of the app's `Look`. `--prefix`, `--dry-run`, `--diff`, `--view`, `--force`; `cargo lui
  list`, `cargo lui info <name>` (the setters), `cargo lui eject` (all of loco-ui into
  `vendor/`). 22 modules can be copied (`COPYABLE`: 17 components and the five blocks). The
  rest, dialog, drawer, tooltip and input among them, call crate-private helpers, and
  `flash` is left out because its cookie shares its class name; `cargo lui eject` copies
  everything.
- `cargo lui new <app>` writes an Axum app (app shell, settings, theme toggle, 404 page, CSP,
  `Look`, a page test, `scripts/check.sh`); `--loco` builds on `loco new` (or `--from DIR`)
  with `install`, `auth` and a demo account seeded in development.
- `cargo lui install` adds `src/views/look.rs` and the `before_routes` (404 page) and
  `after_routes` (look and strict CSP) hooks, pins the git dependency to the installer's
  commit (`--rev` overrides), edits `Cargo.toml` with `toml_edit` (CRLF and dotted tables
  kept), and takes `--dry-run`, `--help` and `--version`.
- The scaffold's list searches (`LIKE` over text columns) and sorts (every column
  `sortable`, every key of M41's multi-key sort) in SQL through `ui.table_query`, has a CSV
  download (`/<plural>/export.csv`), and ends with a generated test of its query; `cargo lui
  scaffold .. --parent <model>` adds `/<parents>/{id}/<plural>` routes. Its titles and
  flashes use `Text::New`, `Edit`, `Created`, `Saved`, `Deleted`. The scaffold's
  `views::<plural>::list` takes a `base` path (**Breaking** for a template copy that calls
  it, not for generated apps).
- `RecordPage::delete` opens a dialog that asks first ("Delete Invoice 42?",
  `Text::DeleteConfirm`, `Text::CannotUndo`) instead of posting at once.

#### M42 · A docs site, not a demo

- Three blocks: `ui.pricing_page(..)` (plans side by side, one featured), `ui.inbox_page(..)`
  (a list beside the open item, which shows alone on a narrow screen) and `ui.invoice_page(..)`
  (addresses, dates, line items, totals, print without the actions), each with a demo page.
  New `Text` keys: `Popular`, `Unread`, `Item`, `Quantity`, `Price`, `Amount`, `Sender`,
  `BilledTo`.
- An examples gallery at `/examples`: ten pages of `examples/loco-app` as their Blitz
  screenshots, each linked to the view file that renders it.
- `props::Key` and a `KEYS` const on every builder: the keys it answers to, what they do,
  and whether only the script does it. `props()`, `spec/components.json`, each component
  page's new Keyboard section and the llms files list them; the llms `.md` files also gain
  an Anatomy table. A test fails when a builder that renders a control lists no keys.

- The demo is a docs site. Getting started at `/start`, `/start/axum`, `/start/loco` and
  `/start/any-server` (new `docs/start/*.md`, the Axum and any-server pages run as
  doctests), the guides at `/docs/<name>` and the changelog at `/changelog`, rendered from
  the Markdown with a table of contents beside each page. A test checks every relative link
  and heading fragment in `docs/`.
- Each component page ends with "When to use", "Platform" (browser versions from
  `spec::SPECS`), "Accessibility", "Without script", "Fallback" (from the component's doc
  header) and "Anatomy" (the classes its CSS styles and the tokens each reads).
- Search: `/find?q=` over components, props and docs headings; the header's command
  palette (access key K; the `/palette` demo's own palette uses J, so the two never clash)
  searches the components and docs pages from every page, and an exact name goes straight
  to its page.
- The stage above a component's code shows it in both themes (`?themes=both`), at a medium
  or narrow width (`?stage=`) and without the script (`?script=off`), from a row of links.
- The demo's snippets and the docs' code blocks carry the code block's copy button from
  M40a: a `hidden` `data-lui="copy"` span around a ghost button whose `commandfor` names the
  `<pre>`. The script shows it where `navigator.clipboard` exists; without the script there
  is no button.
- The index's previews, the props playground and the both-themes stage no longer repeat
  ids (each copy's ids are prefixed by `ids::scope`).
- `Page` head setters: `.description(..)`, `.canonical(..)`, `.icon(..)` (an SVG file or
  `data:` URI gets `type="image/svg+xml"`), `.meta(name, content)`, `.og(property, content)`,
  `.link_rel(rel, href)`, `.stylesheet(href)` (linked after the library's styles) and
  `.head(markup)` for anything else. The meta follow `<title>`; the links and the markup
  close `<head>`. `Page` stays under 128 bytes: the header and these share one box.
- The demo gives every page a description (on a component page, what it is for), Open Graph
  type, site name, title and description, and the mark as an inline SVG favicon. The strict
  CSP already allows `img-src 'self' data:`, so nothing changed there.
- AI-readable docs: `cargo run -p demo -- spec write` also writes `docs/llms.txt` (an index
  in the llmstxt.org shape), `docs/llms-full.txt` and `docs/components/<name>.md` (the
  constructors, the props table, the platform features with their baselines, the fallback
  and the `//!` header with its `lui!` example). The demo serves them at `/llms.txt`,
  `/llms-full.txt` and `/<name>.md`; a component page asked for with `Accept: text/markdown`
  answers with its components' Markdown (`Vary: Accept`). The snapshot exports them, and a
  demo test fails when the files fall behind the sources.

#### M41 · Data table

- **Breaking:** a table sorts by several keys: `?sort.<id>=name,-size` (`-` for descending,
  most significant first). `dir.<id>` is gone; `Table::sort()` and `TableQuery::sort()` return
  `&[(&str, bool)]` instead of one `Option` pair; `Keys::dir` is gone. A header's `+` link adds
  its column as the next key, and each sorted header shows its place. New
  `loco::order_by(select, sort, |key| column)` orders a SeaORM query by every key.
- **Breaking:** the bare `q`, `sort`, `dir`, `page` and `cols` keys (deprecated in M33) are no
  longer read. Rewrite `?sort=size&dir=desc` as `?sort.<id>=-size`.
- **Breaking:** `TableOptions`, `ui.table_with` and `PagedTableOptions` are removed; the
  builder covers them. `Table::empty` takes any `Render`, not only text.
- Column filters: `.column(..).filterable()` adds a text box to a "Filters" panel, read from
  `?q.<id>.<col>=` (`Table::filters()`, `TableQuery::filters()`, `matches_in`).
- `.bulk(..).select_all()`: a header checkbox posting `all=1` with the query on the form, so
  the route acts on every matching row; the enhancement script ticks the page's boxes too.
- `.caption(text)`, `.total(key, text)` and `.footer(row)` (a `<tfoot>`), `.striped()`,
  `.density(Density::Compact)`, `.group_by(key)` (group header rows), `.json(href)`, and on a
  row `.href(url)` (the whole row is a link), `.disabled()`, `.ok()`, `.warn()`, `.danger()`.
- The renderer is split into `table/{toolbar,head,body,foot}.rs`, pinned by a golden test.
- Demo: /table shows the caption, totals, column filters, select-all, JSON and a Features
  matrix; the new /table/rows shows groups, row links, tones, stripes and the compact density.

#### M40 · The missing HTML/CSS-only components

##### M40a · Typography and layout

- Type: `ui.heading(text)` (Radix sizes 1–9, `.as_h(1..6)`, `.weight(..)`, `.trim()`),
  `ui.text(text)` (sizes 1–9, `.weight(..)`, `.tone(..)`, `.muted()`, `.as_p()`,
  `.as_div()`, `.truncate()`), `ui.link(text, href)` (`.external()`, `.muted()`,
  `.underline(Always | Hover | None)`), `ui.kbd(keys)`, `ui.code(text)` (tone and variant),
  `ui.code_block(text)` (`.language(..)`, `.title(..)`, `.copy()`: a ghost button with
  `command="--copy"` and `commandfor` the `<pre>`, inside a `hidden` `data-lui="copy"` span
  that only the enhancement script shows), `ui.blockquote()` (`.caption(..)`, `.cite(url)`)
  and `ui.prose()`, which styles plain HTML from Markdown or a CMS inside one block.
- Layout: `ui.container()` (Radix's four widths), `ui.section()` (four heights, `.label(..)`),
  `ui.inset()` (`.top()`, `.bottom()`), `ui.aspect_ratio()` (`.ratio(w, h)`),
  `ui.scroll_area(label)` (`.height(..)`, edge shadows from `scroll-state()` queries),
  `ui.center()` and `ui.spacer()`. Stack and Cluster take `.align(..)`, `.justify(..)` and
  `.padding(n)`; Cluster `.nowrap()`.
- `ui.spinner()` (`.size(..)`, `.label(..)`), the ring Button's busy state now draws, and
  `ui.indicator(count)` (`.dot()`, `.max(n)`, `.tone(..)`, `.label(..)`).
- `ui.text(..)` takes an `i18n::Text` key (the word, as before) or a `&str` (the component).
  New choices in `variant`: `Weight`, `Align`, `Justify`, `Underline`, written as strings in
  `lui!` (`weight="medium"`). New texts: `OpensInNewTab`, `Code`, `Copy`, `Copied`,
  `IndicatorNew`. Six demo pages: `/typography`, `/code-block`, `/prose`, `/container`,
  `/scroll-area`, `/spinner`.

##### M40b · Navigation

- `ui.pagination(href)`: numbered page links with an ellipsis over each gap, Previous and
  Next (`rel=prev/next`), `aria-current` on the page shown, read from `?page=` or
  `?page.<id>=` (`.id()`); `.total()`, `.per_page()`, `.window()`, `.param(key, value)`,
  `.first_last()`, and `current()`, `pages()`, `range()` and `link(n)` for the handler.
  Under 30rem only the first, current and last page stay numbered. `Pagination::link_rels`
  puts `<link rel="prev|next">` in the head through the new `Page::link_rel(rel, href)`.
- `ui.steps()`: a stepper of `.step(title)` with `.done()`, `.current()`, `.invalid()`,
  `.optional()`, `.href()`, `.description()`, and `.vertical()`. The wizard draws its
  progress with it: its step list's classes are now `lui-steps-*` (**Breaking** for CSS
  that selected `.lui-wizard-steps`, `-dot`, `-label`, `-done`, `-current`, `-error`); a
  done step reads "completed" to assistive tech (`Text::Completed`).
- `ui.timeline()`: `.event(title)` with `.when()`, `.datetime()` (a `<time datetime>`),
  `.description()`, `.icon()` and `.tone()`, after the Origin UI Timeline (a ring per event on
  a 2px rail, the date above the title; a tone fills the ring or the icon).
- `ui.tree(label)`: nested `<details>` folders from `.node(label)` with `.link()`,
  `.icon()`, `.children(|t| ..)` and `.open(bool)`; `?open.<id>=` opens folders, and the
  folders around the current page open by themselves. A folder that is also a link keeps
  the link beside its `<summary>`, never in it. New `Icon::Folder`.
- `ui.collapsible(trigger, body)`: one `<details>` under a button, `.open()`, `.ghost()`,
  `.name()` for an exclusive group; height animates under `@supports
  selector(::details-content)`.
- `ui.hover_card(trigger, body)`: `interestfor` and `popover="hint"` where the new
  `Cap::InterestInvokers` beacon (`@supports selector(:interest-source)`) fires; elsewhere
  the same card opens by click through `popovertarget` (a chevron button after a link
  trigger), and without popover it is a `<details>`. `.href()`, `.id()`. Button gains
  `.interestfor(id)`; `Text::MoreAbout`.
- Sidebar, NavMenu and AppShell: `.current_prefix()` marks `/projects` current on
  `/projects/42` (the longest such link wins; `/` only matches itself). Breadcrumbs:
  `.max(n)` crumbs before the middle folds (4 by default) and `.separator(glyph)` in place
  of the chevron.

##### M40c · Inputs

- New components, each with a demo page, a playground entry and a spec row:
  `ui.checkbox_group(name, legend)` (posts `name[]`, `.option(..).description(..).disabled()`,
  `.cards()`, `.value(&[..])`; Form adder `.checkboxes(..)`), `ui.number(name, label)` (`f64`
  `.min/.max/.step`, `.prefix("$")`, `.suffix("kg")`, `.steppers()`), `ui.search(name, label)`
  (a `<search>` landmark with a GET form, a Clear link, `.keep(..)`, `.results_id(..)` for
  `aria-controls`), `ui.rating(name, label)` (radios drawn as stars, `.max(n)`, `.value(n)`,
  `.readonly()` as an image named "4 out of 5") and `ui.tag_input(name, label)` (chips with
  remove links, an Add button that sends the form back with GET, posts `name[]`).
- Every Input takes addons: `.prefix(..)`, `.suffix(..)` (text is read with the field) and
  `.addon_button(Button)`, in one `.lui-input-group` row; `.width(Size)` narrows a control.
  `Input::password().reveal()` adds a show-password button that is `hidden` until the
  enhancement script runs (it marks `<html data-lui-js>` and flips the field's type).
  Number steppers post the stepped value without script and call `stepUp()`/`stepDown()`
  with it.
- Select gains `.required()`, `.help(..)`, `.placeholder(..)`, `.multiple()`,
  `.hide_label()` and disabled options (`.disabled()` and `.readonly()` are under M38); a
  Form's select renders through it (one implementation).
- Form adders `radio`, `checkboxes`, `search`, `url`, `tel`, `color`, `range` and `number`
  (bounds `impl Into<Bound>`); modifiers `.autocomplete(..)`, `.disabled()`, `.readonly()`,
  `.optional()` and `.width(..)`; `.action_secondary("Cancel", href)`; `.method_override(
  "delete")` writes a hidden `_method`, which `loco::method_override(router)` (feature `loco`)
  turns into a PUT, PATCH or DELETE before routing.
- Calendar: `.range(end)` picks a first and a last day into two names (links; the days
  between are shaded), `.weeks()` adds ISO 8601 week numbers (`Date::iso_week`), and
  `.disabled_dates(..)` borrows a closure (`&'a dyn Fn(Date) -> bool`), so it may capture.
  DatePicker gains `.range(end)`, `.disabled()` and `.readonly()`. Today is `Ui::today()`,
  which an app sets with `Ui::with_today(date)` (UTC from the clock without).
  **Breaking:** the deprecated `.disabled(fn)` aliases of `disabled_dates` are gone, and
  `disabled_dates` takes `&|d| ..` instead of a `fn`.
- Combobox gains `.disabled()` and `.readonly()`, and its chips are the tag input's
  (`lui-tag-input-chip`). ToggleGroup options take `.disabled()`. Range and InputOtp take
  `.id(..)`, so the props playground renders its copy under its own ids.
- **Breaking:** `ui.number(f64)`, the number formatter, is `ui.format_number(f64)`; `ui.number`
  is the number field.
- New texts: `ShowPassword`, `Stars`, `RatingOf`, `Add`, `WeekShort`, `WeekNumber`,
  `StartDate`, `EndDate`; icons `Eye` and `Star`.

##### M40d · Feedback and overlays

- New components: `ui.banner(text)` (a full-width bar, `.tone()`, `.link()`, `.dismiss()`
  through a POST to `/lui/dismiss` that sets `lui-dismiss-<id>`, so it stays closed without
  script; `AppShell::banner`), `ui.popover(trigger, body)` (a generic popover, module
  `popover_card`, class `lui-popover-card`: `.side()`, `.align()`, `.arrow()`, a
  `<details>` fallback) and `ui.carousel(label)` (`scroll-snap`, `.item()`, buttons and dots
  from `::scroll-button()`/`::scroll-marker` where supported, links to `#<id>-<n>` slides
  elsewhere). New prelude types `Side`, `Align` and `toast::Position`.
- Anchor positioning is shared: Menu, Popover and Tooltip take their `position-area` from one
  table (logical keywords, `block-end span-inline-start`) and flip with
  `position-try-fallbacks`. Tooltip gains `.side()` and `.delay(ms)`.
- Menu: `.checkbox(text, action, name)` and `.radio(text, action, name, value)` items with a
  `.checked(bool)` modifier, each its own form with an Apply button; with script the form
  posts on change (`data-lui="autosubmit"` in `enhance.rs`) and the button is hidden.
- Toasts `.position()`, `.duration(ms)`, `.action(label, href)`, `.max(n)`; Flash `.title()`,
  `.action()`; Alert `.info()`, `.action(Button)`, `.dismiss()`, `.id()`; Skeleton
  `.circle()`, `.rect(w, h)`, `.avatar_lines(n)`; EmptyState takes several links and
  actions; Progress `.indeterminate()` and `.show_value()`.
- Dialog `.description()` (`aria-describedby`), `.footer(markup)`, `.fullscreen()`; Drawer
  `.side()` and `.size()`; ErrorPage words for 401, 403, 422 and 503 (new `Text` keys,
  Spanish in the demo).
- **Breaking:** Progress prints its percentage only with `.show_value()`; Menu positions are
  logical keywords (`block-end span-inline-start` instead of `bottom span-left`).
- Demo: `/banner`, `/popover-card`, `/carousel`; `/blocks/error?status=` shows each page.

##### Budgets after M40

- With all four parts merged, the stylesheet budget is 176 KB (124 KB before M40), and the
  served `enhance.js` budget is 15.5 KB (13 KB before M40a's copy button, M40c's steppers
  and reveal, M40d's autosubmit and M41's select-all).

#### M39 · CSS that an app can own

- The type and z-index literals and physical properties in component CSS became tokens and
  logical properties (`--lui-text-n`, `--lui-z-*`, `inset-inline-*`, `margin-inline-*`,
  `text-align: start`). Tooltip, switch and toggle-group thumbs and a centred toast stack
  mirror in right-to-left. Checked in Firefox on the Arabic pages: a field's text slots and
  addons carry `dir="auto"` (so `https://` and `kg` keep their order), a progress or meter
  value reads left to right (`83 / 100`), and addon corners use logical radii.
- **Breaking.** The stylesheet is five cascade layers, `lui.reset, lui.tokens,
  lui.components, lui.blocks, lui.modes`; `Look::css` and `Page::css` come unlayered after
  it, so an app's rule wins without `!important`. `LAYERS` and `layout::RESET` / `MODES`
  are public.
- **Breaking.** Every colour token is one `light-dark(light, dark)` declaration on `:root`
  with `color-scheme: light dark`; `data-theme` sets only `color-scheme`. Chrome before 123
  shows the page unthemed. `layout::DEPTH_LIGHT`, `DEPTH_DARK`, `EFFECTS_LIGHT`,
  `EFFECTS_DARK`, `Palette::declarations` and `DerivedScale::css` are gone (`EFFECTS`,
  `Tokens::declarations` replace them). The stylesheet went from 117.2 to 111.4 KB
  (20.0 to 19.5 KB gzipped).
- **Breaking.** `Tokens` values are `Cow<'static, str>` (a palette from a database is a
  value) and it gains `font: Fonts`, `type_scale: TypeScale` (`--lui-text-1..9`,
  `--lui-leading-1..9`), `size: Sizes` (`--lui-size-1..3`), `radius: Radius` (a ramp
  `--lui-radius-{none,1,2,3,full}` with `--lui-radius-factor`; build one with
  `Radius::new("0.5rem")`), `shadow: Depth`, `motion: Motion`, `z: ZIndex` (`--lui-z-*`)
  and `density: Density` (`Compact` scales spacing and control heights by 0.85). `Palette`
  gains `info` and `on_info`. `Scale::new(light, dark)` builds a scale in a `const`;
  `DerivedScale` converts into a `Scale`.
- **Breaking.** No default header: `layout::header()` is gone and `Look::header: None`
  shows nothing above `<main>`. The demo's header and every demo-only rule (`.lui-site*`,
  `.lui-props*`, `.lui-index*`, `.lui-snippet`, `.lui-hl-*`, the theme builder) moved to
  the demo's own `Look` in `demo/src/site.rs`.
- `Ui::tokens(Tokens)` themes every page of one request (a tenant's palette).
- `Page::linked_stylesheet()` links `/lui.css` (served by `enhance::router()` with an ETag,
  `immutable` and 304s); `enhance::csp` then drops `'unsafe-inline'` for `<style>` and
  allows the page's other inline styles by hash. `enhance::csp_hash`, `Page::style_hashes`.
- `stylesheet_for(&[Component])` and `Page::subset(&[Component])`: only the listed
  components' CSS plus `Component::BASE` (32.3 KB raw for the base).
- Forced colours, more contrast and print rules (`layout::MODES`), with `.lui-forced` and
  `.lui-contrast` emulation classes; the demo's `/modes` page shows them.
- A skip link (`Text::SkipToContent`) first in `<body>` and `<main id="main" tabindex="-1">`.
  The enhancement script moves a lost focus into the swapped root and announces the new
  title through a `role=status` region.
- Two lint tests: `no_literal_font_size_or_z_outside_tokens` and
  `no_physical_property_in_component_css`. The sweep is done, so neither keeps a list of
  files still to fix.

#### M38 · One variant system, loud modifier misfires

- New `loco_ui::variant` with four enums in the prelude: `Size` (`S1` to `S3`, also
  `Size::ONE`.., and `From<u8>` saturating), `Tone` (neutral, brand, ok, warn, danger, info),
  `Variant` (solid, soft, surface, outline, ghost) and `Radius` (none, small, medium, large,
  full). Each has `NAMES`, `as_str`, a `const fn parse`, `Display` and `FromStr`.
- `PropKind::Choice { of }` lists a setter's names; the spec JSON writes them as `"choices"`,
  the demo's props tables show them and the playground offers them in a `<select>`.
  **Breaking** for code that matches on `PropKind` exhaustively.
- `lui!` looks up a string given to `size`, `tone`, `variant` or `radius` at compile time:
  `tone="danger"` is `.tone(Tone::Danger)`, and `tone="dangr"` is a compile error at the
  literal. `size=2` and `tone=(Tone::Danger)` work as before.
- New setters: `.size(impl Into<Size>)` on Button, Badge, Alert, Card, Tabs, Input, Select,
  ToggleGroup and Progress; `.tone(Tone)` on Button, Badge, Alert, Avatar and Progress;
  `.variant(Variant)` on Button, Badge, Alert, Avatar, Card, Input, Select, Progress and
  Flash; `.radius(Radius)` on Button, Badge, Avatar, ToggleGroup and Progress. Each value
  that is not the component's default is also written on the root as `data-size`,
  `data-tone`, `data-variant` or `data-radius`. **Breaking**: `Button::size` and `Badge`'s
  tone and look now take these types (a `u8` still works through `From<u8>`).
- Button's tone and variant compose: `.danger().ghost()` is a red ghost button and
  `.primary()` is `.tone(Tone::Brand).variant(Variant::Solid)`. The switch setters stay, and
  the five looks that had a class keep it (`lui-button-primary` and so on), now beside
  `data-tone` and `data-variant`. **Breaking** in the HTML: a primary, danger, ghost, soft or
  surface button, a small or large one, and a toned badge carry the new attributes.
- **Breaking:** the `#[deprecated]` M32 names are gone: `wizard::Posted`, `Text::OneMatch`,
  and the old setters on Accordion (`summary`, `multi`), Button (`icon`, `label`,
  `content`), ContextMenu (`items`), EmptyState (`text`, `post`), ErrorPage (`message`),
  Kanban (`note`), Palette (`command`, `commands`, `key`), Menu (`heading`), Stat (`note`),
  Upload (`hint`) and Wizard (`progress`). Calendar's and DatePicker's went in M40c. Four
  are still there: `Combobox::multi`, `ToggleGroup::item` and `::multi`, `Select`'s
  `content`.
- **Breaking (HTML):** Tabs and Accordion are links and panels, no longer `<details>`: tabs
  are `div.lui-tabs-list > a.lui-tabs-trigger[data-state=active|inactive]` and
  `div.lui-tabs-panel[data-state][hidden]`; an accordion item is
  `a.lui-accordion-trigger[aria-expanded][aria-controls]` and `div.lui-accordion-body[hidden]`,
  each with `data-state="open|closed"`. No `<a>` inside a `<summary>` any more (two
  conformance exceptions removed). The accordion's height animation is gone.
- **Breaking (ids):** `slug` keeps letters and digits in any script (`"Configuración"` is
  `configuración`); derived ids get a `lui-` prefix (`#lui-dialog-delete`,
  `#lui-menu-account`, `#lui-drawer-menu`, `#lui-palette`). `?dialog=<old id>` still opens
  the dialog for one release (`UiState::dialog_is`).
- A modifier after the wrong kind of item panics in debug builds with a message naming both:
  ``Menu::danger() applies to a link, an action or a submenu, but the last item was a
  separator``. `Prop::applies_to` lists the items, and the spec JSON writes it as
  `"applies_to"`. On Menu, ContextMenu, Kanban, Sortable, Palette, Sidebar, AppShell, Tabs,
  Accordion, Avatars, Upload and Wizard, and on Form with M40c; Table's modifiers are not
  checked yet.
- `ui.badge(impl Display)`: `ui.badge(3)` works. `Button::large()`, `.block()`,
  `.leading(icon)` and `.trailing(icon)`. `Glyph::Svg(&Markup)` puts an app's own SVG
  wherever an icon goes.
- `.trigger(Button)` on Dialog, Drawer, Menu and Tooltip: a styled opener of the caller's,
  with the command, popover target or link set by the component. `.no_trigger()` on Dialog
  and Drawer renders the overlay alone.
- State attributes as a styling API (`docs/api.md`): a toggle button carries
  `data-state="on|off"`, a disabled or busy button and a disabled menu item `data-disabled`,
  vertical tabs `data-orientation`; each component's CSS selects them, and
  `state_attributes_are_styled_where_they_are_set` keeps it so.
- Docs: `docs/api.md` gains Variants, State attributes, the new Ids rules and why text
  setters stay `&'a str` (a `Cow` spike on `Dialog::title` split `PROPS`);
  `docs/ergonomics.md` leads with the current API and keeps M17/M18 under History.
- Controls (with M40c): `.disabled()` and `.readonly()` on Input, Form fields, Select,
  Combobox, Range, Color, Counter, DatePicker, Number and Rating, and `.disabled()` on a
  ToggleGroup, RadioGroup or CheckboxGroup option and a `SelectOption`. Disabled renders
  `disabled` and `aria-disabled="true"`; readonly is `readonly` where HTML has it, else a
  disabled control plus a hidden input, so the value still posts, and `Form::values` leaves
  a readonly field's own value alone. New kinds `tel`, `url`, `month` and `week`; `.optional()`
  writes "(optional)" (`Text::Optional`) after the label. **Breaking:** `Input::number(min,
  max)` takes `impl Into<Bound>` (a number, or `None::<f64>` for no bound) and `step` takes
  `impl Into<f64>`; Range, Meter and Counter hold `f64` (`2.0` prints as `2`), and
  `Counter::apply` returns `f64`.
- `Input::hide_label()` keeps help, count and error after the bare control, so every id in
  `aria-describedby` exists (a test checks it on every field shape); `.multiple()` before
  `.file()` keeps the flag; a textarea and a select honour `autocomplete`, `form`,
  `inputmode`, `autofocus` and `class`.
- Form modifiers misfire loudly: `.required()` after `.group(..)` fails a debug assertion
  ("Form::required() applies to a field, but the last item was Group"), as does
  `.description()` after a field; `Prop::applies_to` names what a modifier applies to.

#### M37 · Ready for docs.rs and crates.io

- Ready for crates.io and docs.rs, nothing published: `rust-version = "1.88"` (the `loco`
  feature needs 1.94, as loco-rs 1.2 does), `homepage` and `documentation` in the three
  manifests, a `LICENSE` in each crate, `loco-ui-macros` with a README of its own. The
  docs.rs build uses `doc_cfg` (nightly merged `doc_auto_cfg` into it), and the three
  crates `forbid(unsafe_code)` and deny broken intra-doc links at every feature level.
- CI: `docsrs`, `msrv`, `publish-dry-run` (`cargo package`), `deny` (`deny.toml`) and
  `semver` (reports only, until 0.2.0 is tagged). `.github/` has a contributing guide, a
  security policy, issue and pull request templates and dependabot.

#### After M36: input hardening, `lui!` templates, sign-in redirects

- Fixed two panics a request could trigger. A query with a non-ASCII character right after `%`
  (`?x=%aé`) no longer panics while it is decoded. A redirect whose target holds a control
  character (`/signin?next=/%0A`) now goes to `/` instead of panicking in
  `Redirect::into_http`, and `loco::landing` refuses such a `next`. Set-Cookie values that are
  not valid header values are skipped instead of unwrapped.
- More odd input that no longer panics or overflows. `Date::new` and `Date::parse` take years
  1 to 9999 only, as `<input type="date">` does, so `?due=999999999-01-01` renders the default
  month. `ui.pager` holds `?page=` to the list's length. A streamed page with an unterminated
  `<!--lui-slot:` keeps the rest as text. `lui!` reports `rows=move` with nothing after it as
  an error instead of panicking. `cargo lui` stops with the path when it cannot read a file it
  edits, instead of writing it over as empty.
- `cargo lui auth`'s controller tells a missing account or spent link apart from a database
  error: an outage is an error page, not "Wrong email or password." or "Link expired".
  examples/loco-app does the same on its home page, and its `start -d` / `stop` report a bad
  port, a failed spawn or a failed `kill` instead of panicking or claiming success.
- The generator templates write their markup in `lui!`, as the demo does: `cargo lui auth`'s
  account pages (`AuthPage` holding a `Form`) and the scaffold's list, show and form views
  (`Table` with a `column` per field, `RecordPage` with a `field` per value, `Form` with an
  adder per field). `examples/loco-app` follows, views included; controllers keep the builder
  only where they call a method on it (`table.page()`). The HTML is unchanged. `docs/loco.md`
  and the `loco` module's examples are in `lui!` too. The installer's ignored test now
  generates three scaffolds (a field of every kind, enums required and optional, a required
  and an optional reference) and builds them; it needs `sea-orm-cli`, which CI installs.
- `Combobox::keep(name)`, as `Table::keep`: a query parameter of this page (`view`, a search
  of its own) that the search form, every result and every chip's remove link carry, so
  picking a value no longer drops it. examples/loco-app's tag box keeps the search and the
  cards/table choice.
- `loco_ui::href(path, pairs)`: another page's URL with its query parameters, each
  percent-encoded as the components' own links are (`href("/notes", [("sel", "c#")])` is
  `/notes?sel=c%23`). `ui.link_with` and `ui.link_without` build theirs with it, and
  examples/loco-app's tag links use it instead of the `form_urlencoded` crate.
- Fix: the scaffold's select for an optional enum starts with an empty "None" choice, as an
  optional reference's does; without it the browser picked the first variant and saving the
  form wrote it.
- examples/loco-app: a tag link encodes its tag (`c#`, `r&d` filtered by the wrong tag), and
  the cards/table switch keeps the search. The screenshot test fixes when each note changed
  and was created, so only the overview's shot (its chart counts back from today) still
  moves with the date.
- `loco::SignIn("/signin")`, a Loco initializer (and `loco::sign_in` for a hand-built
  router): a 401 becomes a redirect to the sign-in form with a flash
  (`Text::SignInToSee`), naming the page asked for in `?next=` on a GET; a JSON-only
  request keeps its 401. `loco::landing(ui, home)` reads `next`, same-site paths only.
  `cargo lui auth` adds the initializer, and its sign-in form and handler carry `next`, so a
  signed-out visitor lands on the page they wanted after signing in.
- Fix: the enhancement script no longer copies a urlencoded POST's fields into the URL
  (a sign-up put the password in the request line and the server log).

#### M36 · A description list that lines up, and one look per app

- The description list puts every term in one shared column (subgrid) from 30rem, both
  tops on one line, rows split by hairlines; narrower, each term sits above its detail.
  An empty detail shows a dash. **Visual change.**
- `ui.record_page` renders a description list; its `.lui-record-field` class is gone.
- `layout::Look { tokens, css, header }`, `Ui::look` and `Look::layer()`: one layer themes
  every page of an app. `Tokens::DEFAULT` is the default tokens as a constant.
- `Page::header(markup)` replaces loco-ui's site header on a page.
- `ui.app_shell` takes `.group`, `.icon` and `.badge` like `ui.sidebar`; its links are
  now a sidebar's markup.
- Templates: the scaffold's show page is `ui.record_page`; the account pages are
  `ui.auth_page` cards.

#### M35 · Cookies and cross-site posts

- `cookie::SetCookie` writes every cookie (`Path=/`, `SameSite=Lax`, optional `HttpOnly`),
  adding `Secure` when the request was HTTPS. The extractors decide that with
  `caps::is_https`; other servers call `Ui::secure(bool)`, and `Ui::is_secure()` reads it.
- The `Ui` extractor refuses a cross-site non-GET request with `403`
  (`cookie::same_origin`: `Origin`, then `Sec-Fetch-Site`). **Breaking:** its `Rejection`
  is `Response`, no longer `Infallible`.
- `lui-ui` is capped at `state::MAX_COOKIE` (3 KB). Remembered keys this request did not
  set are dropped first.
- `Saved<T>` names its cookie after serde's container name, so `#[serde(rename = "..")]`
  separates two types with one short name; unrenamed types keep their cookie. **Breaking:**
  `Redirect::save` and `forget` need `T: DeserializeOwned`.
- Scaffold templates: with auth and a `user_id` field, the owner comes from the session and
  every query is scoped to it (another user's row is a 404). Without one, the generated
  header says every signed-in user sees every row. The auth template's `auth` cookie is
  `Secure` over HTTPS.

#### M33 · Follow-ups from M32

- A table's query keys carry its id, `<key>.<id>` like `per.<id>` and `edit.<id>`:
  `q.files`, `sort.files`, `dir.files`, `page.files`, `cols.files`, so two tables on one page
  sort, filter and page on their own. `table::Keys::new(id)` spells them. The bare `q`, `sort`,
  `dir`, `page` and `cols` are deprecated and still read, for one release, when the table's own
  key is absent. The load-more `Pager` keeps its bare `page`.

#### M32 · An easy, simple and consistent API

- Less code per page: `Form` holds any control (`.body(markup)` among its fields,
  `.switch(name, label)`) and `.get()` makes it a filter; `Page::invalid()` answers 422, so a
  POST handler returns `Result<Redirect, Page>`; `Posted` (feature `axum`) reads an urlencoded
  or multipart post by name (`get`, `all`, `pairs`, `files`, and a wizard's `step`/`skip`;
  `wizard::Posted` is deprecated); `ui.page` shows a pending flash unless the body already
  does; a card's footer packs at its end. `lui!` takes a markup block as an attribute value
  (`footer={ .. }`) and `body { .. }` among items, and names the fix when an item is given a
  component. **Breaking:** `ui.stack()`, `ui.cluster()` and `ui.grid(min)` take their content
  as `.body(..)` (`Stack gap=6 { .. }` in `lui!`).
- One word per concept (`docs/api.md` has the table): `multiple` (was `multi`),
  `description` (`summary`, `note`, `message`), `help` (`hint`), `body` (`content`, EmptyState
  `text`), `action` (EmptyState `post`), `group` (Menu `heading`), `option` (ToggleGroup
  `item`), `link`/`links` (Palette `command`/`commands`), `accesskey` (Palette `key`, now a
  `&str`), `icon_only` and `aria_label` (Button `icon()` and `label`), `hide_progress()`
  (Wizard `progress(bool)`), `disabled_dates` (Calendar and DatePicker `disabled`). The old
  names are `#[deprecated]` for one release, and so is `layout_with` (use `Page::tokens`).
  `.icon(..)` takes an `Icon` or a glyph everywhere; `.badge(..)` any `Display`.
- **Breaking:** `ui.select(name, label)`, `ui.color(name, label)`, `ui.range(name, label)` and
  `ui.range_pair(name, label)` read their value from the query, with `.value(..)` (`.values(..)`
  for a pair) for a saved one; their `.label(..)` is gone. Select's id is `f-<name>` like a
  form field's, so the error summary's link reaches it, and it takes `.error(..)`.
- ContextMenu takes Menu's adders and modifiers (`.items(..)` is deprecated); `.id(..)` on
  Meter, Progress, Sidebar and NavMenu; `ErrorSummary::field(name, label)` writes "Label:
  message" as a form's summary does. `props_follow_the_conventions` keeps the API to the rules.

#### M14 to M16 · Enhancement script, component depth, latency

Written when components took options structs; M18 replaced those with builders, so the
names below are the old ones.

- Latency: `stylesheet()` built once and minified (`minify_css`); `enhance::slim` middleware
  answers an enhanced request without the inline stylesheet and sets `Vary: Lui-Enhance, Cookie`
  (`enhance::slim_html` without a framework); the script sends `Accept: text/html`, fetches
  user actions with `priority: "high"`, prefetches links under `data-lui-prefetch` on hover or
  focus and reuses the answer for a click within five seconds; `enhance::served()` is the
  script without comment lines and indentation, and the 10 KB budget applies to it.
- Enhancement script: `data-lui-target`, `data-lui-swap`, `data-lui-oob`, the `Lui-Enhance: 1`
  request header, busy state (`data-lui-busy`, `aria-busy`, disabled submit buttons,
  `data-lui-indicator`, `--lui-busy`), failed requests fall back to a navigation,
  `data-lui-push="false"`, `data-lui-replace`, Back/Forward restore from history state,
  `lui:swap` event. Size limit raised to 10 KB.
- `dialog`: `title` with a close control, `size` (`DialogSize::Sm|Md|Lg`), `danger`,
  `confirm(label, action)` footer as a real `<form method="post">`, `returns_to`,
  `cancel_label`, `closedby`. `button.lui-danger` in the base styles.
- `popover_menu` takes `&[MenuItem]` and `PopoverOptions`: links, post-form actions, headings,
  separators, nested submenus, icons, shortcut labels, disabled and danger items,
  `Placement::BottomStart|BottomEnd|Right`. The enhancement script walks an open menu with the
  arrow keys. **Breaking:** the `(text, href)` tuple form is gone.
- `tabs` takes `&[Tab]` and `TabsOptions` (`state`, `vertical`, `select_below`): badges,
  lazy tabs (`Tab::lazy`), a vertical strip, a `<select>` under 40rem, the open tab's underline carries
  `view-transition-name` (only the bar morphs, the title never moves). `UiState::path()`. **Breaking:** the `(title, body)` tuple form and
  the `Option<&UiState>` argument are gone.
- `accordion` takes `&[AccordionItem]` (`icon`, `summary` line) and `AccordionOptions`
  (`state`, `multi`, `controls`): several sections open at once through `?open.<group>=0,2`,
  "Expand all" / "Collapse all" links, nested accordions with their own key.
  `UiState::opens()` returns the list. **Breaking:** the `(title, body)` tuple form and the
  `Option<&UiState>` argument are gone.
- `combobox` takes `ComboboxOptions` (`query`, `suggestions` as `OptionGroup`s with
  `<optgroup>`, `results`, `selected`, `multi`, `create`, `label`, `placeholder`): the
  selection shows as removable chips and rides along as `sel` fields, results are links that
  select, a "Create" post row appears when nothing matches, results carry `aria-live`, and
  the enhancement script walks input and results with the arrow keys. **Breaking:** the
  `(action, name, options, value)` positional form is gone; `name` now comes before `action`.
- `UiState::link(key, "")` keeps `key=` in the URL so an explicit empty beats the cookie.
- `table` takes `&[Row]` (`key`, `detail`, `menu`) and more `TableOptions`: `cols` with
  `cols_from_query` and a "Columns" chooser, `bulk` (checkboxes owned by a post form through
  the `form` attribute), `csv`, `empty`, `loading` (skeleton rows, `aria-busy`);
  `Column::numeric` and `Column::width`. `PagedTableOptions::table` carries them through the
  pager. **Breaking:** rows were `Vec<Markup>`; `Column` has two more fields.
- `counter` takes `CounterOptions` (`min`, `max`, `step`, `typed`): buttons disabled at the
  bounds, a number field posting `op=set`, and `CounterOptions::apply` for the handler.
- `range::range_pair` (two thumbs on one track, `<name>_min`/`<name>_max`) and `range::order`.
- `color` takes `ColorOptions` (`presets` posting `<name>-preset`, `alpha` slider posting
  `<name>-alpha`); `color::hex_alpha`. The swatch paints through `--lui-color-value`.
- `select` takes `&[select::Group]` of `SelectOption` (`icon`, `content`) and `SelectOptions`
  (`search(action, query)`, `search_over`): optgroups, icons, and a GET filter box over 15
  options. The root is now a `span.lui-select` around the `<select id=name>`.
- Enhancement script: honours a submitter's `formmethod` and `formaction`; a search box
  followed by a submit button filters through it.
- **Breaking:** `counter`, `color` and `select` signatures changed.
- `flash` takes `FlashOptions` (`dismiss(href)`, `auto_hide`): levels `info|ok|warn|danger`
  from a `level:` prefix per line (`flash::stack`, `flash::parse`, `flash::Level`), several
  messages stacked, `role="alert"` for danger, a CSS fade for info and ok that reduced motion
  turns off. `--lui-warn` token (`Palette::warn`). **Breaking:** `flash` gained an argument;
  `Palette` gained a field.
- New components: `toasts` (`ToastOptions`; the flash cookie in a fixed corner stack that
  fades, pauses on hover, danger stays), `breadcrumbs` (folds the middle of a long trail
  into `<details>`), `skeleton` (`SkeletonOptions`; shimmer bars with `aria-busy`, used as the
  streamed slot placeholder in the demo), `empty_state` (`EmptyOptions`: icon, text, link,
  post), `stat` (`StatOptions`, `Trend`; `.lui-stat-grid`), `drawer` (`DrawerOptions`;
  sidebar above 60rem, modal drawer below, `:target` fallback) and `command_palette`
  (`palette::Command`, `PaletteOptions`, `palette::exact`, `palette::matches`; popover +
  datalist + GET, `accesskey`).
- Enhancement script: carries the toast list across a swap like the flash.
- `form` takes `&[FieldGroup]` (a `<fieldset>` and `<legend>` each, or `FieldGroup::plain`)
  and `FormOptions` (`submit`, `layout: FormLayout::Stacked|Inline`). `Field::new` with
  `value`, `error`, `required`, `help` (tied by `aria-describedby`) and `max_len` (a
  `maxlength` with an `<output>` counter). New `FieldKind`s: `Textarea` (grows with
  `field-sizing: content`), `File` (`accept`, `multiple`; the form becomes multipart), `Date`,
  `Time`. **Breaking:** the signature and `Field` changed.
- Enhancement script: an `<output for>` of a field with `maxlength` counts its characters;
  multipart forms are sent as `FormData`, so files survive an in-place submit.
- `wizard`: `Step::new` with `optional` (a `formnovalidate` Skip button posting `skip=1`) and
  `error` (marked in the step list and on the fieldset), a `<progress>` bar
  (`WizardOptions::progress`, on by default), a "Picked up where you left off" notice with
  Start over when the step came from the cookie (`UiState::remembered`), and
  `wizard::summary` for a review whose values link back to their steps. **Breaking:** `Step`
  has two more fields; build it with `Step::new`.
- `paged_table`: First and Last links, an ellipsis past seven pages, a jump-to-page form,
  counts with thousands separators (`paged_table::thousands`), and `PagedTableOptions::state`
  to remember the page size per table as `per.<id>` (`UiState::per_page`). The whole block is
  now the swap root, so the page links follow an in-place sort.

### `loco-ui-caps`

#### M35

- `is_https(scheme, x_forwarded_proto, forwarded)`; the beacon cookie is `Secure` over
  HTTPS. **Breaking:** `beacon_cookie(query, secure)` and `cookie_for(cap, secure)` take the
  flag. The header now says the first view gets `Caps::ASSUMED`, not the bare fallback.

## [0.1.0] - 2026-09-23 (unpublished prototype)

Never published to crates.io. 0.1.0 named the first working prototype: `loco-ui-caps`
(capability beacons, one cookie per feature), out-of-order streaming through declarative
shadow DOM, query-and-cookie UI state, the optional enhancement script with the test that
allows no other `<script>`, seventeen components as functions taking options structs, the
machine-readable spec, and the Blitz test harness. The guarantees carried over to 0.2.0;
the API did not.
