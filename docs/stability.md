# Stability

What you can rely on from one release to the next, and what a release is allowed to change.
The crates are below 1.0, so under Cargo's rules a minor release (0.2 to 0.3) may break and
a patch release (0.2.0 to 0.2.1) may not. This page says what "break" covers here, because
for a component library it is more than function signatures.

## What counts as a breaking change

A change to any of these ships only in a minor release, with a migration note in the
changelog under "Breaking changes":

| What | Example |
|---|---|
| A stable builder's constructor or setters | `ui.select(name, value)` became `ui.select(name, label)` |
| A class name on a root or a part | `lui-table-edit` renamed |
| The elements and attributes a stylesheet, a test or a script can select | a `<nav>` becoming a `<div>`, an `id` scheme changing |
| The name of a `--lui-*` token | `--lui-space-4` removed |
| A query or cookie name the components read | `?sort.<key>=` renamed |
| The words of `i18n::Text` keys | a key removed or its meaning changed |
| The minimum Rust version, or the range of `axum`, `maud` or `loco-rs` accepted | Loco 1.3 became the minimum in M55 |

Adding a setter, a component, a token or a class is not breaking. The enums a release adds
to (`Component`, `Icon`, `Cap`, `i18n::Text`) are `#[non_exhaustive]`, so a `match` on one
needs a `_` arm and a new variant does not break it.

## Supported versions

| What | Supported | Tested in CI |
|---|---|---|
| Rust | 1.88 or newer; 1.94 or newer with the `loco` feature, which is what loco-rs asks for | 1.88 (`msrv`, `oldest`), 1.94 (`oldest`), stable (the rest) |
| Axum | 0.8, any patch | 0.8.0 (`oldest`) and the newest 0.8 |
| Maud | 0.27, any patch | 0.27.0 (`oldest`) and the newest 0.27 |
| Loco | 1.3 or newer, below 2 | 1.3.0 (`oldest`) and the newest 1.x, weekly |

The oldest of each is pinned exactly in two small crates, `ci/oldest-axum` and
`ci/oldest-loco`, which the `oldest` job builds and tests on the oldest Rust. The weekly
workflow updates every dependency inside its range and runs the tests again, so a new Axum
or Loco patch that breaks something opens an issue. Raising a minimum is a breaking change
(the table above); the pin in `ci/` moves in the same commit.

A new minor of Axum or Maud (0.9, 0.28) is a different crate to Cargo: support for it is a
minor release of loco-ui, and the old one is dropped in the same release.

## How it is enforced

- **The Rust API**, by `cargo-semver-checks` on `loco-ui`, `loco-ui-caps` and
  `loco-ui-macros` (`scripts/semver.sh`, the `semver` job). On every push it compares with
  what was there before: a break fails the run unless the same commits add a
  "**Breaking**" bullet to the changelog. Before a release it compares with the last
  release and fails unless the version says minor.
- **Class names, elements and attributes**, by the HTML snapshots in
  `loco-ui/tests/snapshots/`, one per builder: a change shows as a diff that has to be
  accepted by hand.
- **Setters and their documentation**, by the `PROPS` tests: a setter missing from the
  spec, or a spec entry with no setter, fails.
- **Versions**, by the `msrv` and `oldest` jobs above.

The tool reads function signatures and types. It cannot see a class that was renamed or a
layout that moved. It checks the default features, so the beta builders, which are behind
the `unstable` feature, are outside it.

## A change of look is a change

The value of a token, a default padding, a colour or a font size can alter every page of an
app without breaking a build. So:

- A visible change ships in a minor release, never in a patch.
- The changelog entry says what moved, by how much, and how to get the old look back.
- The change is checked in a browser on every demo page before and after, and the
  exceptions are written down.

The spacing scale is the example. In M56 the values of `--lui-space-4` to `-16` moved to
golden-ratio steps (16 to 20px, 24 to 32, 32 to 52). The names stayed, so every app
compiled, and every app looked different. The changelog lists the old and new values and
the rule for keeping a distance (`gap(8)` becomes `gap(6)`); the roadmap note lists the
components that kept their old size because the new one loosened them.

To keep your own look fixed across releases, set the tokens yourself: a `Tokens` value or a
`Look` layer wins over the defaults, and a default you have set cannot move under you
([theming](theming.md)).

## Stable and beta

Every builder is one or the other; `spec/components.json`, the README matrix and
`loco_ui::props()` say which.

- **Stable**: everything above holds.
- **Beta**: the builder is new. A setter may be renamed or reshaped in any release,
  including a patch, while it is tried. Its class names and its fallback behaviour without
  script follow the stable rules already. A beta builder becomes stable in a minor release,
  and the changelog says so.

Since M58 the beta builders sit behind a cargo feature, off by default, so an app uses one
only by asking:

```toml
loco-ui = { version = "0.2", features = ["axum", "unstable"] }
```

Without it the builder, its `Component` variant, its CSS and its entry in `loco_ui::props()`
are not compiled; the stylesheet is smaller by what they styled. With it everything is as
before. `cargo-semver-checks` skips a feature of that name, so the tool now holds exactly the
stable API to the rule. The 23 behind it: the layout wrappers `container`, `section`,
`inset`, `aspect_ratio`, `scroll_area`; the text pieces `code_block`,
`blockquote`, `prose`, `indicator`; `popover`, `collapsible`,
`nav_menu`, `toggle_group`; `carousel`, `timeline`, `tree`, `resizable`, `chart`,
`sortable`; the inputs `rating`, `tag_input`, `input_otp`; and the block `dashboard_page`.

Eleven more were behind it until 0.3.0 and were deleted there: `center`, `spacer`,
`hover_card`, `marquee`, `context_menu` and the blocks `pricing_page`, `inbox_page`,
`invoice_page`, `onboarding_page`, `billing_page`, `schedule_page`. The changelog says what
to write instead.

## What is never promised

- The exact HTML between the selectable parts: whitespace, the order of attributes,
  wrapper elements with no class.
- The content of the stylesheet beyond the tokens and class names: a rule's selector or
  specificity inside the `lui.*` cascade layers. Your CSS outside a layer wins over all of
  it, whatever it is.
- The enhancement script's internals. Its contract is the `data-lui` attributes and that
  every page works without it.
- Screenshots. A browser update moves pixels.

## Before 1.0, and a git dependency

Until the first crates.io release an app depends on a git revision, and `cargo update` does
nothing for it: you move the `rev` yourself, and the changelog's "Unreleased" section is
what changed since the last tag. Read it before moving.

## Deprecation

Where a stable setter is replaced, the old one stays for one minor release with
`#[deprecated]` and a note naming the new one, then goes in the next.
