//! # Grid
//!
//! As many equal columns as fit, each at least a given width: cards, stats, a gallery. It
//! drops to fewer columns on a narrow screen on its own.
//!
//! **Platform features:** `grid-template-columns: repeat(auto-fill, minmax(<min>, 1fr))`
//! (CSS Grid: Chrome 57, Firefox 52, Safari 10.1); the minimum travels in a `--lui-grid-min`
//! custom property on the element and is capped at the grid's own width with
//! `min(<min>, 100%)` (Chrome 79, Firefox 75, Safari 11.1), so a wide minimum never overflows
//! a narrow box. (Taffy, Blitz's layout engine, lays out a single column whenever a track
//! minimum uses `min()`, so the Blitz shots show one column: FINDINGS, M34.)
//!
//! **Accessibility:** layout only: no roles, reading order is source order. Checked by axe-core
//! in headless Firefox on every demo route, both capability variants, light and dark (no moderate,
//! serious or critical violation).
//!
//! **What it does not do without script:** nothing is missing.
//!
//! **Fallback:** none needed.
//!
//! ```rust
//! use loco_ui::prelude::*;
//! let ui = Ui::default();
//! let m = ui.grid("15rem").body(html! { (ui.card().title("A")) (ui.card().title("B")) });
//! let m = m.render().into_string();
//! assert!(m.starts_with(r#"<div class="lui-grid" style="--lui-grid-min: 15rem">"#));
//! let m = ui.grid("10rem").gap(2).body(html! { p { "x" } }).render().into_string();
//! assert!(m.contains("lui-grid lui-gap-2"));
//! // The same in `lui!`, where the block is the body:
//! let same = lui! { Grid("10rem") gap=2 { p { "x" } } };
//! assert_eq!(same.into_string(), m);
//! ```

use maud::{Markup, Render, html};

use crate::Ui;
use crate::props::{Prop, PropKind};

/// A responsive grid, made by [`Ui::grid`].
///
/// **Setters.** Values and items: `.body(..)`, `.gap(..)`.
#[derive(Clone, Debug)]
pub struct Grid<'a> {
    min: &'a str,
    content: Markup,
    gap: Option<u8>,
}

impl Grid<'_> {
    /// The keys it answers to, listed by [`crate::props()`] and shown on its docs page.
    pub const KEYS: &'static [crate::props::Key] = &[];

    /// Every setter with its kind, arguments, default and the HTML attribute it sets; listed by
    /// [`crate::props()`] and kept in step with the setters by a test.
    pub const PROPS: &'static [Prop] = &[
        Prop::new("body", PropKind::Value, "markup: Markup")
            .doc("What is laid out: each top-level element is a cell."),
        Prop::new("gap", PropKind::Number, "n: u8")
            .doc("The gap as a step of the `--lui-space-*` scale."),
    ];
}

impl Ui {
    /// A grid: the top-level elements of its [`Grid::body`] in columns at least `min` wide
    /// (any CSS length: `"15rem"`, `"240px"`), 16px apart by default.
    pub fn grid<'a>(&self, min: &'a str) -> Grid<'a> {
        Grid {
            min,
            content: Markup::default(),
            gap: None,
        }
    }
}

impl Grid<'_> {
    /// What is laid out: each top-level element is a cell.
    pub fn body(mut self, markup: Markup) -> Self {
        self.content = markup;
        self
    }

    /// The gap as a step of the `--lui-space-*` scale: 0, 1, 2, 3, 4, 6 or 8.
    pub fn gap(mut self, n: u8) -> Self {
        self.gap = Some(n);
        self
    }
}

impl Render for Grid<'_> {
    fn render(&self) -> Markup {
        html! {
            div class={ "lui-grid" @if let Some(n) = self.gap { " " (crate::gap_class(n)) } }
                style={ "--lui-grid-min: " (self.min) } { (self.content) }
        }
    }
}

/// Styles for this component; included in [`crate::stylesheet`].
pub const CSS: &str = r#"
/* The minimum is capped at the grid's own width, so a wide one cannot overflow a narrow box. */
.lui-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(var(--lui-grid-min, 15rem), 100%), 1fr)); }
:where(.lui-grid) { gap: var(--lui-space-4); }
.lui-grid > * { margin: 0; min-width: 0; }
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_minimum_travels_in_a_custom_property() {
        let ui = Ui::default();
        let m = ui.grid("240px").render().into_string();
        assert_eq!(
            m, r#"<div class="lui-grid" style="--lui-grid-min: 240px"></div>"#,
            "{m}"
        );
    }

    #[test]
    fn the_body_is_the_content_of_the_root() {
        let ui = Ui::default();
        let m = ui
            .grid("10rem")
            .body(html! { p { "A" } p { "B" } })
            .render()
            .into_string();
        assert!(m.ends_with("<p>A</p><p>B</p></div>"), "{m}");
    }

    #[test]
    fn a_gap_adds_the_spacing_class_to_the_root() {
        let ui = Ui::default();
        let m = ui.grid("10rem").gap(4).render().into_string();
        assert!(m.contains(r#"class="lui-grid lui-gap-4""#), "{m}");
        let none = ui.grid("10rem").render().into_string();
        assert!(!none.contains("lui-gap"), "{none}");
    }
}
