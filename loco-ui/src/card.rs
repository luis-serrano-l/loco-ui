//! # Card
//!
//! A bordered box with a header (title, description, and anything else such as an action),
//! a body and a footer: shadcn's Card, in Radix Themes Card's variants (surface, `.classic()`,
//! `.ghost()`) and three of its sizes (`.size(..)`, the padding). Settings panels, pricing
//! tiers, sign-in boxes.
//!
//! **Platform features:** plain `<div>`s and a heading; the header is a wrapping flex row (title and description a grid inside it), so an
//! action put in `.header(..)` sits at the top right beside the title and drops under it
//! when there is no room. Four opt-in showpiece
//! effects, CSS only, each off under `prefers-reduced-motion: reduce` where it moves:
//! - `.beam()`: a light running round the border, a `conic-gradient` (Chrome 69, Firefox 83,
//!   Safari 12.1) whose start angle is an `@property` (Chrome 85, Firefox 128, Safari 16.4)
//!   animated by `@keyframes`, cut to a 1px ring with `mask-composite: exclude` (Chrome 120,
//!   Firefox 53, Safari 15.4), in `--lui-beam`, once round every `--lui-beam-duration`.
//! - `.glow()`: a spotlight at the top centre, `--lui-glow` in a `radial-gradient`, that
//!   brightens and grows on `:hover`; it does not follow the pointer. Behind
//!   `@supports` for `color-mix()` (Chrome 111, Firefox 113, Safari 16.2).
//! - `.gradient_border()`: the border drawn with `--lui-gradient-ring`, a padding-box layer
//!   over a border-box one, behind `@supports` for `linear-gradient(in oklch, ..)`
//!   (Chrome 111, Firefox 127, Safari 16.2).
//! - `.reveal()`: fades and rises as it scrolls into view, a scroll-driven animation with
//!   `animation-timeline: view()` (Chrome 115, Firefox no, Safari 26).
//!
//! **Accessibility:** a `<div>` of ordinary markup; its title is an `<h2>` (`.as_h(3)` under a
//! section that has its own `<h2>`), so it shows in the outline. Checked by axe-core in headless Firefox on every
//! demo route, both capability variants, light and dark (no moderate, serious or critical violation).
//!
//! **What it does not do without script:** nothing is missing.
//!
//! **Fallback:** none needed. Each effect sits inside `@supports` for the feature it needs,
//! and in `@media (prefers-reduced-motion: no-preference)` when it moves, so a browser without
//! it, or a visitor who asked for less motion, gets the card at rest: a plain border, no beam,
//! no glow, and shown in place from the start (a `.reveal()` card is never left hidden).
//!
//! ```rust
//! use loco_ui::prelude::*;
//! let ui = Ui::default();
//! let m = ui.card().title("Team").body(html! { p { "3 members" } }).render().into_string();
//! assert!(m.contains(r#"<h2 class="lui-card-title">Team</h2>"#) && m.contains("3 members"));
//! // The same in `lui!`:
//! let same = lui! { Card title="Team" { p { "3 members" } } };
//! assert_eq!(same.into_string(), m);
//! // A description, an action in the header, and a footer of buttons.
//! let m = ui.card()
//!     .title("Plan")
//!     .description("Billed monthly.")
//!     .header(html! { (ui.badge("Current").secondary()) })
//!     .body(html! { p { "Pro, 12 seats" } })
//!     .footer(html! { (ui.button("Change plan").primary()) });
//! let m = m.render().into_string();
//! assert!(m.contains("lui-card-description") && m.contains("lui-card-action") && m.contains("lui-card-footer"));
//! // Opt-in showpieces, one class each on the root.
//! let m = ui.card().title("Pro").beam().glow().gradient_border().reveal().render().into_string();
//! assert!(m.starts_with(r#"<div class="lui-card lui-card-beam lui-card-glow lui-card-gradient-border lui-card-reveal">"#));
//! assert_eq!(lui! { Card title="Pro" beam glow gradient_border reveal; }.into_string(), m);
//! // Tighter padding, and no frame.
//! let m = ui.card().title("Note").size(1).variant(Variant::Ghost).render().into_string();
//! assert!(m.starts_with(r#"<div class="lui-card lui-card-ghost" data-size="1" data-variant="ghost">"#));
//! assert_eq!(lui! { Card title="Note" size=1 variant="ghost"; }.into_string(), m);
//! ```

use maud::{Markup, Render, html};

use crate::Ui;
use crate::props::{Prop, PropKind};
use crate::variant::{Size, Variant};

/// A card, made by [`Ui::card`].
///
/// **Setters.** Values and items: `.title(..)`, `.as_h(..)`, `.description(..)`, `.header(..)`, `.body(..)`,
/// `.footer(..)`, `.id(..)`, `.size(..)`, `.variant(..)`; switches: `.classic()`, `.ghost()`, `.beam()`, `.glow()`,
/// `.gradient_border()`, `.reveal()`.
#[derive(Clone, Debug, Default)]
pub struct Card<'a> {
    title: Option<&'a str>,
    level: Option<u8>,
    description: Option<&'a str>,
    header: Option<Markup>,
    body: Option<Markup>,
    footer: Option<Markup>,
    id: Option<&'a str>,
    variant: Option<Variant>,
    classic: bool,
    size: Size,
    beam: bool,
    glow: bool,
    gradient_border: bool,
    reveal: bool,
}

impl Card<'_> {
    /// The keys it answers to, listed by [`crate::props()`] and shown on its docs page.
    pub const KEYS: &'static [crate::props::Key] = &[];

    /// Every setter with its kind, arguments, default and the HTML attribute it sets; listed by
    /// [`crate::props()`] and kept in step with the setters by a test.
    pub const PROPS: &'static [Prop] = &[
        Prop::new("title", PropKind::Value, "title: &'a str")
            .doc("The heading at the top (an `<h2>`; see `as_h`)."),
        Prop::new("as_h", PropKind::Number, "level: u8")
            .default("2")
            .doc("The title's element, `<h1>` to `<h6>`: its level in the page's outline."),
        Prop::new("description", PropKind::Value, "text: &'a str")
            .doc("Muted text under the title."),
        Prop::new("header", PropKind::Value, "markup: Markup")
            .doc("More header content, placed at the top right beside the title."),
        Prop::new("body", PropKind::Value, "markup: Markup").doc("The main content."),
        Prop::new("footer", PropKind::Value, "markup: Markup")
            .doc("A row at the bottom, usually buttons, packed at its end like a dialog's."),
        Prop::new("id", PropKind::Value, "id: &'a str")
            .attr("id")
            .doc("The root's id, for a link to the card or a swap target."),
        Prop::new("beam", PropKind::Switch, "")
            .doc("A light runs round the border, drawn with a conic gradient."),
        Prop::new("glow", PropKind::Switch, "")
            .doc("A spotlight at the top centre that brightens and grows on hover."),
        Prop::new("gradient_border", PropKind::Switch, "")
            .doc("The border drawn with `--lui-gradient-ring`."),
        Prop::new("reveal", PropKind::Switch, "").doc("Fades and rises as it scrolls into view."),
        Prop::new("classic", PropKind::Switch, "")
            .doc("Radix's classic card: a deeper shadow and no border line."),
        Prop::new("ghost", PropKind::Switch, "")
            .doc("No frame, fill or shadow: only the card's spacing."),
        Prop::new(
            "size",
            PropKind::Choice { of: Size::NAMES },
            "size: impl Into<Size>",
        )
        .default("2")
        .doc("The padding and gaps: 1rem, 1.5rem (the default) or 2rem."),
        Prop::new(
            "variant",
            PropKind::Choice { of: Variant::NAMES },
            "variant: Variant",
        )
        .default("surface")
        .doc("Surface or ghost, as in Radix; the others draw as surface."),
    ];
}

impl Ui {
    /// An empty card; give it a `.title()`, a `.body()` and so on.
    pub fn card<'a>(&self) -> Card<'a> {
        Card::default()
    }
}

impl<'a> Card<'a> {
    /// The heading at the top (an `<h2>`; see `as_h`).
    pub fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    /// The title's element, `<h1>` to `<h6>` (clamped): its level in the page's outline.
    /// `<h2>` by default, right under a page's `<h1>`; a card inside a section with its own
    /// `<h2>` takes 3.
    pub fn as_h(mut self, level: u8) -> Self {
        self.level = Some(level.clamp(1, 6));
        self
    }

    /// Muted text under the title.
    pub fn description(mut self, text: &'a str) -> Self {
        self.description = Some(text);
        self
    }

    /// More header content, placed at the top right beside the title: a badge, a menu, a
    /// link.
    pub fn header(mut self, markup: Markup) -> Self {
        self.header = Some(markup);
        self
    }

    /// The main content.
    pub fn body(mut self, markup: Markup) -> Self {
        self.body = Some(markup);
        self
    }

    /// A row at the bottom, usually buttons, packed at its end like a dialog's and wrapping
    /// when narrow; no cluster needed around them.
    pub fn footer(mut self, markup: Markup) -> Self {
        self.footer = Some(markup);
        self
    }

    /// The root's id, for a link to the card or a swap target.
    pub fn id(mut self, id: &'a str) -> Self {
        self.id = Some(id);
        self
    }

    /// Radix's classic card: a deeper shadow and no border line, for a card that should
    /// stand out from a surface of cards.
    pub fn classic(mut self) -> Self {
        self.classic = true;
        self.variant = None;
        self
    }

    /// No frame, fill or shadow: the card's spacing and header only, to group content that
    /// already sits in a frame.
    pub fn ghost(self) -> Self {
        self.variant(Variant::Ghost)
    }

    /// Surface (the default) or ghost, Radix's card variants besides classic; solid, soft
    /// and outline draw as surface.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = Some(variant);
        self.classic = false;
        self
    }

    /// The padding and gaps: 1rem at size 1, 1.5rem at 2 (the default), 2rem at 3.
    pub fn size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }

    /// A light runs round the border, drawn with a conic gradient whose angle is an
    /// `@property`: the one card a page wants noticed. At rest without `mask-composite` or
    /// under `prefers-reduced-motion: reduce`.
    pub fn beam(mut self) -> Self {
        self.beam = true;
        self
    }

    /// A spotlight at the top centre that brightens and grows on hover. It stays where it is:
    /// following the pointer would need script.
    pub fn glow(mut self) -> Self {
        self.glow = true;
        self
    }

    /// The border drawn with `--lui-gradient-ring`; a plain border without `in oklch`
    /// gradients.
    pub fn gradient_border(mut self) -> Self {
        self.gradient_border = true;
        self
    }

    /// Fades and rises as it scrolls into view, with `animation-timeline: view()`; shown in
    /// place where that is missing or under `prefers-reduced-motion: reduce`.
    pub fn reveal(mut self) -> Self {
        self.reveal = true;
        self
    }
}

impl Render for Card<'_> {
    fn render(&self) -> Markup {
        let has_header =
            self.title.is_some() || self.description.is_some() || self.header.is_some();
        let mut class = String::from("lui-card");
        if self.classic {
            class.push_str(" lui-card-classic");
        }
        if self.variant == Some(Variant::Ghost) {
            class.push_str(" lui-card-ghost");
        }
        let size = (self.size != Size::S2).then(|| self.size.as_str());
        for (on, name) in [
            (self.beam, " lui-card-beam"),
            (self.glow, " lui-card-glow"),
            (self.gradient_border, " lui-card-gradient-border"),
            (self.reveal, " lui-card-reveal"),
        ] {
            if on {
                class.push_str(name);
            }
        }
        html! {
            div class=(class) data-size=[size] data-variant=[self.variant.map(Variant::as_str)] id=[self.id] {
                @if has_header {
                    div class="lui-card-header" {
                        @if self.title.is_some() || self.description.is_some() {
                            div class="lui-card-heading" {
                                @if let Some(t) = self.title { (crate::heading::title(self.level.unwrap_or(2), "lui-card-title", None, t)) }
                                @if let Some(d) = self.description { p class="lui-card-description" { (d) } }
                            }
                        }
                        @if let Some(h) = &self.header { div class="lui-card-action" { (h) } }
                    }
                }
                @if let Some(b) = &self.body { div class="lui-card-body" { (b) } }
                @if let Some(f) = &self.footer { div class="lui-card-footer" { (f) } }
            }
        }
    }
}

/// Styles for this component; included in [`crate::stylesheet`]. shadcn: py-6, gap-6, px-6.
pub const CSS: &str = r#"
/* After Radix Themes Card: surface by default (the card fill, a hairline, a small shadow),
   .classic() a deeper shadow and no line, .ghost() no frame at all; 24px padding, the
   header a title over its description with the action beside it (under it once the title
   needs the room). A card inside a card drops its frame, fill and shadow, so boxes never
   nest three deep. */
.lui-card {
  display: flex; flex-direction: column; gap: 1.5rem; padding-block: 1.5rem;
  background: var(--lui-card); color: var(--lui-fg);
  border: 1px solid var(--lui-line); border-radius: var(--lui-radius-lg); box-shadow: var(--lui-shadow-sm), var(--lui-highlight);
}
.lui-card-header { display: flex; flex-wrap: wrap; align-items: flex-start; gap: var(--lui-space-2) var(--lui-space-4); padding-inline: 1.5rem; }
.lui-card-heading { display: grid; gap: 0.375rem; flex: 1 1 12rem; min-width: 0; overflow-wrap: anywhere; }
.lui-card-title { margin: 0; font-size: var(--lui-text-3); line-height: 1.25; letter-spacing: 0; font-weight: 600; }
.lui-card-description { margin: 0; color: var(--lui-muted); font-size: var(--lui-text-2); }
.lui-card-action { flex: none; margin-inline-start: auto; }
.lui-card.lui-card-classic { border-color: transparent; box-shadow: var(--lui-shadow-md), var(--lui-highlight); }
.lui-card.lui-card-ghost, .lui-card .lui-card { background: transparent; border-color: transparent; box-shadow: none; }
.lui-card .lui-card { padding-block: 0; }
.lui-card .lui-card > * { padding-inline: 0; }
.lui-card-body { padding-inline: 1.5rem; }
.lui-card-body > :first-child { margin-top: 0; }
.lui-card-body > :last-child { margin-bottom: 0; }
.lui-card-footer { display: flex; align-items: center; justify-content: flex-end; flex-wrap: wrap; gap: 0.5rem; padding-inline: 1.5rem; }
/* .size(1) and .size(3): Radix's card sizes 2 and 4 (16 and 32px); the default is its 3. */
.lui-card[data-size="1"] { gap: 1rem; padding-block: 1rem; }
.lui-card[data-size="1"] > :is(.lui-card-header, .lui-card-body, .lui-card-footer) { padding-inline: 1rem; }
.lui-card[data-size="3"] { gap: 2rem; padding-block: 2rem; }
.lui-card[data-size="3"] > :is(.lui-card-header, .lui-card-body, .lui-card-footer) { padding-inline: 2rem; }
/* Showpieces, each opt-in by its setter and each at rest without its feature. */
.lui-card:is(.lui-card-beam, .lui-card-glow) { position: relative; isolation: isolate; }
/* .beam(): a conic gradient on ::before, cut to the 1px border ring by the mask, its start
   angle a registered property so the keyframes can turn it. */
@property --lui-beam-angle { syntax: "<angle>"; inherits: false; initial-value: 0deg; }
@media (prefers-reduced-motion: no-preference) {
  @supports (mask-composite: exclude) {
    .lui-card-beam::before {
      content: ""; position: absolute; inset: -1px; z-index: 1; pointer-events: none;
      padding: 1px; border-radius: inherit;
      background: conic-gradient(from var(--lui-beam-angle, 0deg), transparent 0 70%, var(--lui-beam) 88%, transparent 96%);
      mask: linear-gradient(var(--lui-fg) 0 0) content-box, linear-gradient(var(--lui-fg) 0 0);
      mask-composite: exclude;
      animation: lui-beam var(--lui-beam-duration) linear infinite;
    }
  }
}
@keyframes lui-beam { to { --lui-beam-angle: 1turn; } }
/* .glow(): a radial light behind the content, centred on the top edge; hover makes it brighter
   and larger. It does not follow the pointer. */
@supports (color: color-mix(in srgb, currentColor, transparent)) {
  .lui-card-glow::after {
    content: ""; position: absolute; inset: 0; z-index: -1; pointer-events: none; border-radius: inherit;
    background: radial-gradient(closest-side, var(--lui-glow), transparent) no-repeat center top -6rem / 70% 12rem;
    opacity: 0.6;
  }
  .lui-card-glow:hover::after { opacity: 1; background-size: 100% 20rem; background-position: center top -10rem; }
  @media (prefers-reduced-motion: no-preference) {
    .lui-card-glow::after { transition: opacity 0.4s, background-size 0.4s, background-position 0.4s; }
  }
}
/* .gradient_border(): the card's fill on the padding box over the ring gradient on the border box. */
@supports (background: linear-gradient(in oklch, currentColor, transparent)) {
  .lui-card.lui-card-gradient-border {
    border-color: transparent;
    background: linear-gradient(var(--lui-card), var(--lui-card)) padding-box, var(--lui-gradient-ring) border-box;
  }
}
/* .reveal(): fade and rise over the first part of the card's way into the viewport. The
   keyframes are shared with the stat tile's .reveal(). */
@media (prefers-reduced-motion: no-preference) {
  @supports (animation-timeline: view()) {
    .lui-card-reveal { animation: lui-reveal linear both; animation-timeline: view(); animation-range: entry 0% entry 100%; }
  }
}
@keyframes lui-reveal { from { opacity: 0; translate: 0 1.5rem; } }
"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn html_of(c: Card) -> String {
        c.render().into_string()
    }

    #[test]
    fn an_empty_card_is_a_bare_root_and_the_parts_appear_only_when_set() {
        let ui = Ui::default();
        assert_eq!(html_of(ui.card()), r#"<div class="lui-card"></div>"#);
        let m = html_of(ui.card().title("T").body(html! { "b" }));
        assert!(m.contains(r#"<h2 class="lui-card-title">T</h2>"#), "{m}");
        assert!(m.contains(r#"<div class="lui-card-body">b</div>"#), "{m}");
        assert!(
            !m.contains("lui-card-footer")
                && !m.contains("lui-card-description")
                && !m.contains("lui-card-action"),
            "{m}"
        );
    }

    #[test]
    fn header_description_and_footer_land_in_their_parts_in_order() {
        let m = html_of(
            Ui::default()
                .card()
                .title("T")
                .description("D")
                .header(html! { "act" })
                .body(html! { "b" })
                .footer(html! { "f" }),
        );
        assert!(
            m.contains(r#"<p class="lui-card-description">D</p>"#),
            "{m}"
        );
        assert!(
            m.contains(r#"<div class="lui-card-action">act</div>"#),
            "{m}"
        );
        assert!(m.contains(r#"<div class="lui-card-footer">f</div>"#), "{m}");
        let at = |s: &str| m.find(s).unwrap();
        assert!(
            at("lui-card-header") < at("lui-card-body")
                && at("lui-card-body") < at("lui-card-footer"),
            "{m}"
        );
    }

    #[test]
    fn an_action_without_a_title_still_gets_a_header_but_no_heading() {
        let m = html_of(Ui::default().card().header(html! { "act" }));
        assert!(
            m.contains("lui-card-header") && m.contains("lui-card-action"),
            "{m}"
        );
        assert!(!m.contains("lui-card-heading"), "{m}");
    }

    #[test]
    fn variant_classic_and_size_replace_each_other_and_effects_add_classes() {
        let ui = Ui::default();
        let m = html_of(ui.card().classic());
        assert!(m.contains("lui-card lui-card-classic"), "{m}");
        let m = html_of(ui.card().classic().ghost().size(3).id("c"));
        assert!(
            m.contains("lui-card-ghost") && !m.contains("classic"),
            "{m}"
        );
        assert!(
            m.contains(r#"data-size="3""#) && m.contains(r#"id="c""#),
            "{m}"
        );
        let m = html_of(ui.card().classic().variant(Variant::Ghost).beam());
        assert!(!m.contains("classic") && m.contains("lui-card-beam"), "{m}");
        assert!(!html_of(ui.card()).contains("data-"));
    }
}
