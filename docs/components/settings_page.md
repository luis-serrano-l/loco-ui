# SettingsPage

`loco_ui::blocks::settings_page` · demo: `/blocks/settings`

## Constructors

| `lui!` | Constructor | Status |
|---|---|---|
| `SettingsPage` | `ui.settings_page(title: &str)` | stable |

## Props of `SettingsPage`

| Prop | Kind | Arguments | Default | HTML | What it does |
|---|---|---|---|---|---|
| `section` | item | `title: &'a str, description: &'a str, body: Markup` |  |  | A section: its title and a line on the left, `body` (a form) on the right. |

## Keyboard of `SettingsPage`

| Keys | What they do | Needs the script |
|---|---|---|
| `Enter` | Jumps to the section the focused side link names. | no |

## Anatomy

| Class | Tokens it reads |
|---|---|
| `.lui-settings-page` | `--lui-space-4` |
| `.lui-settings-page-nav` | `--lui-space-4`, `--lui-text-2`, `--lui-line`, `--lui-muted`, `--lui-fg`, `--lui-hit` |
| `.lui-settings-page-section` | `--lui-space-4`, `--lui-line`, `--lui-text-3`, `--lui-muted`, `--lui-text-2` |

## Documentation

A page of settings in sections: each has a title and a line on the left and its form on
the right (stacked on narrow screens), with a list of the sections at the top that jumps
to each.

**Platform features:** fragment links to each section's `id` (`settings-` and the slug of
its title, so two sections need two titles); a container query (Chrome 105, Firefox 110,
Safari 16) puts title and form side by side from 48rem. The look follows the shadcn/ui
settings layout.

**Accessibility:** one `<h1>`, an `<h2>` per section, the section list a `<nav>` named by
the page title; each section is a `<section>` labelled by its heading. Checked by axe-core
with the demo routes.

**What it does not do without script:** nothing is missing.

**Fallback:** without container queries the sections stay stacked.

```rust
use loco_ui::prelude::*;
let ui = Ui::default();
let m = ui.settings_page("Settings")
    .section("Profile", "How others see you.", html! { p { "form" } })
    .section("Email", "Where we write to you.", html! { p { "form" } })
    .render().into_string();
assert!(m.contains(r##"<a href="#settings-email">Email</a>"##) && m.contains(r#"<section id="settings-email""#));
// The same in `lui!`:
let same = lui! { SettingsPage("Settings") {
    section "Profile" "How others see you." (html! { p { "form" } });
    section "Email" "Where we write to you." (html! { p { "form" } });
} };
assert_eq!(same.into_string(), m);
```
