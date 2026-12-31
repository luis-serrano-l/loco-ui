//! # Button
//!
//! The one button every other component builds on, drawn after Radix Themes' Button and
//! IconButton: a neutral outline by default, then any [`Tone`] in any
//! [`Variant`] (`.tone(..)`, `.variant(..)`), with switches for the
//! common ones: solid (`.primary()` with the brand gradient, `.danger()`), `.soft()`,
//! `.surface()` and `.ghost()`, which compose (`.danger().ghost()` is a red ghost button);
//! three sizes (`.size(1..=3)`, `.small()` for 1); `.radius(..)`; a square icon button. Pressed, busy and disabled each have their own look: a busy
//! button keeps its width and shows a spinner over its label, a disabled one turns gray.
//! `ui.link_button` gives a link the same look, for actions that are a navigation (GET) rather
//! than a post.
//!
//! **Platform features:** `<button>` with its `type`, `name`/`value` (sent with the form that
//! submits it), `form=` (submit a form elsewhere on the page), invoker commands
//! (`command`/`commandfor`, Chrome 135, Firefox 144, Safari 26.2) and `popovertarget`
//! (Chrome 114, Firefox 125, Safari 17). A loading button is `disabled` and `aria-busy`, with a
//! CSS-only spinner that slows down under `prefers-reduced-motion`. `.shimmer()` sweeps a light
//! across the button: an `::after` layer over the button's own background, moved with the
//! `translate` property (Chrome 104, Firefox 72, Safari 14.1) under `@supports (translate: 100%)`
//! and `prefers-reduced-motion: no-preference`; the colours are `--lui-shimmer` over a filled
//! tone and `--lui-shimmer-surface` over the others, the pace `--lui-shimmer-duration`.
//!
//! **Accessibility:** a native `<button>` or `<a>` (Enter and Space, or Enter for a link); an
//! icon button carries `aria-label`, a busy one `aria-busy` and `aria-disabled`, a toggle
//! `aria-pressed`, a menu trigger `aria-haspopup`. Checked by axe-core in headless Firefox on
//! every demo route, both capability variants, light and dark (no moderate, serious or critical
//! violation).
//!
//! **What it does not do without script:** turn itself into a loading button while its form
//! posts; the server sets `.loading(true)` on the page it renders (the enhancement script
//! marks a posting form `aria-busy` on its own).
//!
//! **Fallback:** a popover command (`toggle-popover`, `show-popover`, `hide-popover`) in a
//! browser without invoker commands is written as `popovertarget` and `popovertargetaction`,
//! which popover browsers have had since 2023. Other commands (`show-modal`, `close`) have
//! no attribute fallback; the dialog component uses a `:target` link there instead. A
//! `.shimmer()` button without `translate`, or under `prefers-reduced-motion: reduce`, is the
//! same button at rest, with no sweep.
//!
//! ```rust
//! use loco_ui::prelude::*;
//! let ui = Ui::from(Caps::all());
//! let save = ui.button("Save").primary().render().into_string();
//! assert!(save.contains(r#"class="lui-button lui-button-primary""#) && save.contains(r#"type="submit""#));
//! // The same in `lui!`:
//! let same = lui! { Button("Save") primary; };
//! assert_eq!(same.into_string(), save);
//! // A small ghost icon button that toggles a popover, and a link that looks like a button.
//! let more = ui.button("\u{22ef}").ghost().small().icon_only().aria_label("More").command("toggle-popover", "menu");
//! let more = more.render().into_string();
//! assert!(more.contains(r#"commandfor="menu""#) && more.contains(r#"aria-label="More""#));
//! let docs = ui.link_button("Read the docs", "/docs").render().into_string();
//! assert!(docs.starts_with("<a") && docs.contains(r#"href="/docs""#));
//! // The server knows the job is still running, so the page it renders says so.
//! let busy = ui.button("Export").loading(true).render().into_string();
//! assert!(busy.contains("disabled") && busy.contains(r#"aria-busy="true""#));
//! // Radix's quieter variants and sizes.
//! let soft = ui.button("Invite").soft().size(3).render().into_string();
//! assert!(soft.contains(r#"class="lui-button lui-button-soft lui-button-large""#));
//! assert_eq!(lui! { Button("Invite") soft size=3; }.into_string(), soft);
//! // Opt-in motion: a light sweeps across it, CSS only.
//! let shiny = ui.button("Upgrade").primary().shimmer().render().into_string();
//! assert!(shiny.contains(r#"class="lui-button lui-button-primary lui-button-shimmer""#));
//! assert_eq!(lui! { Button("Upgrade") primary shimmer; }.into_string(), shiny);
//! // Tone and variant compose; each one set is also a `data-*` attribute on the root.
//! let remove = ui.button("Remove").danger().ghost().radius(Radius::Full).render().into_string();
//! assert!(remove.contains(r#"data-tone="danger" data-variant="ghost" data-radius="full""#));
//! assert_eq!(lui! { Button("Remove") danger ghost radius="full"; }.into_string(), remove);
//! // Icons around the text, a larger size, the container's full width.
//! let next = ui.button("Continue").primary().large().block().trailing(Icon::ArrowRight).render().into_string();
//! assert!(next.contains("lui-button-large lui-button-block") && next.contains(r#"data-icon="arrow-right""#));
//! assert_eq!(lui! { Button("Continue") primary large block trailing=(Icon::ArrowRight); }.into_string(), next);
//! ```

use maud::{Markup, Render, html};

use crate::icon::Glyph;
use crate::props::{Key, Prop, PropKind};
use crate::variant::{Radius, Size, Tone, Variant};
use crate::{Cap, Caps, Ui};

/// A `<button>` or a link that looks like one, made by [`Ui::button`] or [`Ui::link_button`].
///
/// **Setters.** Values and items: `.command(..)`, `.popovertarget(..)`, `.form(..)`,
/// `.name(..)`, `.value(..)`, `.aria_label(..)`, `.class(..)`, `.body(..)`, `.id(..)`,
/// `.role(..)`, `.title(..)`, `.style(..)`, `.aria_haspopup(..)`, `.accesskey(..)`,
/// `.aria_keyshortcuts(..)`, `.formmethod(..)`, `.formaction(..)`, `.rel(..)`, `.interestfor(..)`,
/// `.size(..)`, `.tone(..)`, `.variant(..)`, `.radius(..)`, `.leading(..)`, `.trailing(..)`; switches: `.primary()`, `.danger()`, `.ghost()`, `.soft()`, `.surface()`,
/// `.small()`, `.large()`, `.block()`, `.icon_only()`, `.submit()`, `.reset()`,
/// `.disabled()`, `.formnovalidate()`, `.shimmer()`; from a condition: `.loading(bool)`, `.pressed(bool)`,
/// `.current(bool)`.
#[derive(Clone, Debug)]
pub struct Button<'a> {
    caps: Caps,
    text: &'a str,
    content: Option<Markup>,
    href: Option<&'a str>,
    tone: Option<Tone>,
    variant: Option<Variant>,
    size: Size,
    radius: Option<Radius>,
    icon: bool,
    kind: Option<&'static str>,
    command: Option<(&'a str, &'a str)>,
    popovertarget: Option<&'a str>,
    form: Option<&'a str>,
    name: Option<&'a str>,
    value: Option<&'a str>,
    label: Option<&'a str>,
    class: Option<&'a str>,
    disabled: bool,
    loading: bool,
    shimmer: bool,
    block: bool,
    leading: Option<Glyph<'a>>,
    trailing: Option<Glyph<'a>>,
    attrs: Attrs<'a>,
}

impl Button<'_> {
    /// The keys it answers to, listed by [`crate::props()`] and shown on its docs page.
    pub const KEYS: &'static [Key] = &[
        Key::new("Tab / Shift+Tab", "Moves focus to the button or past it."),
        Key::new(
            "Enter / Space",
            "Presses the button: submits its form, runs its command or opens its popover.",
        ),
        Key::new(
            "Enter",
            "Follows the link when the button is drawn as a link.",
        ),
        Key::new(
            "Alt / Alt+Shift",
            "Presses the button when held with its `.accesskey()` character; the modifier depends on the browser and system.",
        ),
    ];

    /// Every setter with its kind, arguments, default and the HTML attribute it sets; listed by
    /// [`crate::props()`] and kept in step with the setters by a test.
    pub const PROPS: &'static [Prop] = &[
        Prop::new("primary", PropKind::Switch, "")
            .doc("The main action of a form or page."),
        Prop::new("danger", PropKind::Switch, "")
            .doc("Destroys or removes something."),
        Prop::new("ghost", PropKind::Switch, "")
            .doc("No border or fill until hovered."),
        Prop::new("soft", PropKind::Switch, "")
            .doc("A quiet tinted fill in the brand colour, for a secondary action."),
        Prop::new("surface", PropKind::Switch, "")
            .doc("A pale brand fill inside a brand border."),
        Prop::new("size", PropKind::Choice { of: Size::NAMES }, "size: impl Into<Size>").default("2")
            .doc("1 (2rem tall), 2 (2.25rem) or 3 (2.5rem); 2.75rem each on a touch screen."),
        Prop::new("tone", PropKind::Choice { of: Tone::NAMES }, "tone: Tone").default("neutral")
            .doc("The colour; a tone other than neutral makes the button solid unless a variant is given."),
        Prop::new("variant", PropKind::Choice { of: Variant::NAMES }, "variant: Variant").default("outline")
            .doc("How the tone is painted: solid, soft, surface, outline or ghost."),
        Prop::new("radius", PropKind::Choice { of: Radius::NAMES }, "radius: Radius").default("small")
            .doc("The corners, from square to a pill."),
        Prop::new("small", PropKind::Switch, "")
            .doc("Size 1: 2rem tall instead of 2.25rem."),
        Prop::new("large", PropKind::Switch, "")
            .doc("Size 3: 2.5rem tall, larger text."),
        Prop::new("block", PropKind::Switch, "")
            .doc("As wide as its container."),
        Prop::new("leading", PropKind::Value, "icon: impl Into<Glyph<'a>>")
            .doc("An icon, or a glyph or emoji, before the text, hidden from assistive tech."),
        Prop::new("trailing", PropKind::Value, "icon: impl Into<Glyph<'a>>")
            .doc("An icon, or a glyph or emoji, after the text, hidden from assistive tech."),
        Prop::new("icon_only", PropKind::Switch, "")
            .doc("Square, for a glyph or an icon."),
        Prop::new("submit", PropKind::Switch, "")
            .attr("type")
            .doc("`type=\"submit\"`, the default unless a command or popover target is set."),
        Prop::new("reset", PropKind::Switch, "")
            .attr("type")
            .doc("`type=\"reset\"`."),
        Prop::new("command", PropKind::Value, "command: &'a str, target: &'a str").attr("command")
            .doc("An invoker command (`command`, `commandfor`)."),
        Prop::new("popovertarget", PropKind::Value, "id: &'a str").attr("popovertarget")
            .doc("Toggle the popover with this id (`popovertarget`)."),
        Prop::new("form", PropKind::Value, "id: &'a str").attr("form")
            .doc("Submit the form with this id, wherever the button sits in the page (`form=`)."),
        Prop::new("name", PropKind::Value, "name: &'a str").attr("name")
            .doc("Sent as `name=value` with the form when this button submits it."),
        Prop::new("value", PropKind::Value, "value: &'a str").attr("value")
            .doc("The submitted `value` that goes with `name`."),
        Prop::new("aria_label", PropKind::Value, "label: &'a str")
            .attr("aria-label")
            .doc("`aria-label`."),
        Prop::new("class", PropKind::Value, "class: &'a str").attr("class")
            .doc("One more class after the button's own, for a component's part name."),
        Prop::new("disabled", PropKind::Switch, "").attr("disabled")
            .doc("Greyed out and not clickable."),
        Prop::new("loading", PropKind::Condition, "on: bool")
            .doc("A spinner before the text, `disabled` and `aria-busy`, while `on`."),
        Prop::new("body", PropKind::Value, "markup: Markup")
            .doc("Markup to show instead of the text."),
        Prop::new("id", PropKind::Value, "id: &'a str").attr("id")
            .doc("The element's `id`."),
        Prop::new("role", PropKind::Value, "role: &'a str").attr("role")
            .doc("`role`, for a button that is a menu item or a tab, or a link that acts as a button."),
        Prop::new("title", PropKind::Value, "title: &'a str").attr("title")
            .doc("`title`."),
        Prop::new("style", PropKind::Value, "style: impl Into<String>").attr("style")
            .doc("Inline `style`, for a per-element custom property or anchor name."),
        Prop::new("aria_haspopup", PropKind::Value, "kind: &'a str").attr("aria-haspopup")
            .doc("`aria-haspopup` (`\"menu\"`, `\"dialog\"`)."),
        Prop::new("pressed", PropKind::Condition, "on: bool")
            .attr("aria-pressed")
            .doc("`aria-pressed`, for a toggle button."),
        Prop::new("accesskey", PropKind::Value, "key: &'a str").attr("accesskey")
            .doc("`accesskey`."),
        Prop::new("aria_keyshortcuts", PropKind::Value, "keys: &'a str").attr("aria-keyshortcuts")
            .doc("`aria-keyshortcuts`, the shortcut spelled out for assistive technology."),
        Prop::new("formmethod", PropKind::Value, "method: &'a str").attr("formmethod")
            .doc("`formmethod`."),
        Prop::new("formaction", PropKind::Value, "action: &'a str").attr("formaction")
            .doc("`formaction`."),
        Prop::new("formnovalidate", PropKind::Switch, "").attr("formnovalidate")
            .doc("`formnovalidate`."),
        Prop::new("rel", PropKind::Value, "rel: &'a str").attr("rel")
            .doc("`rel` of a link (`\"prev\"`, `\"next\"`)."),
        Prop::new("current", PropKind::Condition, "on: bool")
            .attr("aria-current")
            .doc("`aria-current=\"page\"`."),
        Prop::new("interestfor", PropKind::Value, "id: &'a str")
            .attr("interestfor")
            .doc("Show the popover with this id while the button or link has the pointer or focus (`interestfor`)."),
        Prop::new("shimmer", PropKind::Switch, "")
            .doc("A light sweeps across the button, over its own background."),
    ];
}

/// The less common attributes, each set by the setter of the same name.
#[derive(Clone, Debug, Default)]
struct Attrs<'a> {
    id: Option<&'a str>,
    role: Option<&'a str>,
    title: Option<&'a str>,
    style: Option<String>,
    aria_haspopup: Option<&'a str>,
    aria_pressed: Option<bool>,
    accesskey: Option<&'a str>,
    aria_keyshortcuts: Option<&'a str>,
    formmethod: Option<&'a str>,
    formaction: Option<&'a str>,
    formnovalidate: bool,
    rel: Option<&'a str>,
    current: bool,
    interestfor: Option<&'a str>,
    /// Set by a component that names its own tooltip, never by a caller.
    aria_describedby: Option<&'a str>,
    /// A component's part class (`lui-dialog-open`), kept beside the caller's `.class(..)`.
    part: Option<&'static str>,
}

impl Ui {
    /// A button reading `text`. It submits its form unless it is given a command or a
    /// popover target, which make it a plain `type="button"`.
    pub fn button<'a>(&self, text: &'a str) -> Button<'a> {
        Button::new(self.caps, text)
    }

    /// A link to `href` that looks like a button. The button-only setters (`.submit()`,
    /// `.command()`, `.form()`, `.name()`, `.value()`, `.popovertarget()`) do nothing on it.
    pub fn link_button<'a>(&self, text: &'a str, href: &'a str) -> Button<'a> {
        Button {
            href: Some(href),
            ..self.button(text)
        }
    }
}

/// A hidden copy of a form's main submit button, put first in the form. Enter in a field
/// presses the form's first submit button in tree order (implicit submission,
/// <https://html.spec.whatwg.org/multipage/form-control-infrastructure.html#implicit-submission>),
/// so a component whose other submit buttons come earlier (Skip, a stepper, a decrement)
/// starts its form with this one. It is out of the tab order and hidden from assistive tech;
/// people still press the visible button.
pub(crate) fn default_submit(pair: Option<(&str, &str)>) -> Markup {
    html! {
        button type="submit" class="lui-sr" tabindex="-1" aria-hidden="true"
            name=[pair.map(|p| p.0)] value=[pair.map(|p| p.1)] {}
    }
}

impl<'a> Button<'a> {
    /// A button for a component that holds only `caps` (they decide the popover fallback).
    pub(crate) fn new(caps: Caps, text: &'a str) -> Self {
        Button {
            caps,
            text,
            content: None,
            href: None,
            tone: None,
            variant: None,
            size: Size::S2,
            radius: None,
            icon: false,
            kind: None,
            command: None,
            popovertarget: None,
            form: None,
            name: None,
            value: None,
            label: None,
            class: None,
            disabled: false,
            loading: false,
            shimmer: false,
            block: false,
            leading: None,
            trailing: None,
            attrs: Attrs::default(),
        }
    }

    /// The same button as a link to `href` with `role="button"`: a component's trigger
    /// where the browser has no invoker commands.
    pub(crate) fn linking(mut self, href: &'a str) -> Self {
        self.href = Some(href);
        self.attrs.role = self.attrs.role.or(Some("button"));
        self
    }

    /// A component's part class beside the caller's own `.class(..)`.
    pub(crate) fn part(mut self, class: &'static str) -> Self {
        self.attrs.part = Some(class);
        self
    }

    /// `aria-describedby`, for a tooltip that names its trigger.
    pub(crate) fn describedby(mut self, id: &'a str) -> Self {
        self.attrs.aria_describedby = Some(id);
        self
    }

    /// What the button shows: its body, or its text.
    pub(crate) fn face(&self) -> Markup {
        html! { @if let Some(m) = &self.content { (m) } @else { (self.text) } }
    }

    /// A link for a component that holds only `caps`.
    pub(crate) fn link(caps: Caps, text: &'a str, href: &'a str) -> Self {
        Button {
            href: Some(href),
            ..Button::new(caps, text)
        }
    }

    /// The main action of a form or page: the brand tone, solid (`--lui-primary` with its
    /// gradient).
    pub fn primary(self) -> Self {
        self.tone(Tone::Brand).variant(Variant::Solid)
    }

    /// Destroys or removes something: the danger tone, solid unless a variant says otherwise
    /// (`.danger().ghost()` is a red ghost button).
    pub fn danger(self) -> Self {
        self.tone(Tone::Danger)
    }

    /// No border or fill until hovered: toolbars, row menus, close buttons.
    pub fn ghost(self) -> Self {
        self.variant(Variant::Ghost)
    }

    /// A quiet tinted fill (Radix "soft"), in the brand colour unless a tone is given, for a
    /// secondary action beside a primary one.
    pub fn soft(self) -> Self {
        self.variant(Variant::Soft)
    }

    /// A pale fill inside a border of the tone (Radix "surface"), brand unless a tone is given.
    pub fn surface(self) -> Self {
        self.variant(Variant::Surface)
    }

    /// The colour: neutral (the default), brand, ok, warn, danger or info. A tone other than
    /// neutral makes the button solid unless [`Self::variant`] says otherwise.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    /// How the tone is painted: solid, soft, surface, outline (the default) or ghost. Soft,
    /// surface and solid take the brand tone unless [`Self::tone`] gives another.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// The corners: none, small (the default), medium, large or full (a pill).
    pub fn radius(mut self, radius: Radius) -> Self {
        self.radius = Some(radius);
        self
    }

    /// 1 (2rem tall, smaller text), 2 (the default, 2.25rem) or 3 (2.5rem, larger text); on a
    /// coarse pointer every size is at least 2.75rem. A number above 3 is size 3.
    pub fn size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }

    /// Size 1: 2rem tall instead of 2.25rem.
    pub fn small(self) -> Self {
        self.size(Size::S1)
    }

    /// Size 3: 2.5rem tall, larger text.
    pub fn large(self) -> Self {
        self.size(Size::S3)
    }

    /// As wide as its container (`lui-button-block`), for the one action of a narrow form.
    pub fn block(mut self) -> Self {
        self.block = true;
        self
    }

    /// An icon, or a glyph or emoji, before the text, hidden from assistive tech: an
    /// [`Icon`](crate::Icon), a `&str`, or an app's own SVG as `&Markup`.
    pub fn leading(mut self, icon: impl Into<Glyph<'a>>) -> Self {
        self.leading = Some(icon.into());
        self
    }

    /// An icon, or a glyph or emoji, after the text (a chevron, an external-link arrow),
    /// hidden from assistive tech.
    pub fn trailing(mut self, icon: impl Into<Glyph<'a>>) -> Self {
        self.trailing = Some(icon.into());
        self
    }

    /// Square, for a glyph or an icon; give it a `.aria_label()` for screen readers.
    pub fn icon_only(mut self) -> Self {
        self.icon = true;
        self
    }

    /// `type="submit"`, the default unless a command or popover target is set.
    pub fn submit(mut self) -> Self {
        self.kind = Some("submit");
        self
    }

    /// `type="reset"`: puts the form's fields back to the values the page was served with.
    pub fn reset(mut self) -> Self {
        self.kind = Some("reset");
        self
    }

    /// An invoker command (`command`, `commandfor`): `"show-modal"`, `"close"`,
    /// `"toggle-popover"` and the like on the element with id `target`.
    pub fn command(mut self, command: &'a str, target: &'a str) -> Self {
        self.command = Some((command, target));
        self
    }

    /// Toggle the popover with this id (`popovertarget`).
    pub fn popovertarget(mut self, id: &'a str) -> Self {
        self.popovertarget = Some(id);
        self
    }

    /// Submit the form with this id, wherever the button sits in the page (`form=`).
    pub fn form(mut self, id: &'a str) -> Self {
        self.form = Some(id);
        self
    }

    /// Sent as `name=value` with the form when this button submits it.
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = Some(name);
        self
    }

    /// See [`Button::name`].
    pub fn value(mut self, value: &'a str) -> Self {
        self.value = Some(value);
        self
    }

    /// `aria-label`: what an icon button does, for screen readers.
    pub fn aria_label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    /// One more class after the button's own, for a component's part name.
    pub fn class(mut self, class: &'a str) -> Self {
        self.class = Some(class);
        self
    }

    /// Greyed out and not clickable; a disabled link loses its `href`.
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }

    /// A spinner before the text, `disabled` and `aria-busy`, while `on`.
    pub fn loading(mut self, on: bool) -> Self {
        self.loading = on;
        self
    }

    /// Markup to show instead of the text: an icon beside it, a count, a formatted string.
    pub fn body(mut self, markup: Markup) -> Self {
        self.content = Some(markup);
        self
    }

    /// The element's `id`.
    pub fn id(mut self, id: &'a str) -> Self {
        self.attrs.id = Some(id);
        self
    }

    /// `role`, for a button that is a menu item or a tab, or a link that acts as a button.
    pub fn role(mut self, role: &'a str) -> Self {
        self.attrs.role = Some(role);
        self
    }

    /// `title`: the tooltip.
    pub fn title(mut self, title: &'a str) -> Self {
        self.attrs.title = Some(title);
        self
    }

    /// Inline `style`, for a per-element custom property or anchor name.
    pub fn style(mut self, style: impl Into<String>) -> Self {
        self.attrs.style = Some(style.into());
        self
    }

    /// `aria-haspopup` (`"menu"`, `"dialog"`).
    pub fn aria_haspopup(mut self, kind: &'a str) -> Self {
        self.attrs.aria_haspopup = Some(kind);
        self
    }

    /// `aria-pressed`, for a toggle button; set from the state it shows.
    pub fn pressed(mut self, on: bool) -> Self {
        self.attrs.aria_pressed = Some(on);
        self
    }

    /// `accesskey`.
    pub fn accesskey(mut self, key: &'a str) -> Self {
        self.attrs.accesskey = Some(key);
        self
    }

    /// `aria-keyshortcuts`, the shortcut spelled out for assistive technology.
    pub fn aria_keyshortcuts(mut self, keys: &'a str) -> Self {
        self.attrs.aria_keyshortcuts = Some(keys);
        self
    }

    /// `formmethod`: submit the form with this method instead of its own.
    pub fn formmethod(mut self, method: &'a str) -> Self {
        self.attrs.formmethod = Some(method);
        self
    }

    /// `formaction`: submit the form to this URL instead of its own.
    pub fn formaction(mut self, action: &'a str) -> Self {
        self.attrs.formaction = Some(action);
        self
    }

    /// `formnovalidate`: submit without the browser's constraint checks.
    pub fn formnovalidate(mut self) -> Self {
        self.attrs.formnovalidate = true;
        self
    }

    /// `rel` of a link (`"prev"`, `"next"`).
    pub fn rel(mut self, rel: &'a str) -> Self {
        self.attrs.rel = Some(rel);
        self
    }

    /// `aria-current="page"`: the link to the page being shown; set from a condition.
    pub fn current(mut self, on: bool) -> Self {
        self.attrs.current = on;
        self
    }

    /// Show the popover with this id while the button or link has the pointer or focus
    /// (`interestfor`, Chrome 142): a hover card. Check `Cap::InterestInvokers` first; a
    /// browser without it ignores the attribute.
    pub fn interestfor(mut self, id: &'a str) -> Self {
        self.attrs.interestfor = Some(id);
        self
    }

    /// A light sweeps across the button, over its own background: an opt-in showpiece for
    /// the one action a page wants noticed. At rest without `translate` or under
    /// `prefers-reduced-motion: reduce`.
    pub fn shimmer(mut self) -> Self {
        self.shimmer = true;
        self
    }

    /// The tone and variant the button is painted in: a tone alone is solid, a soft,
    /// surface or solid variant alone is brand, and neither is a neutral outline.
    fn look(&self) -> (Tone, Variant) {
        let variant = self.variant.unwrap_or(match self.tone {
            Some(Tone::Neutral) | None => Variant::Outline,
            Some(_) => Variant::Solid,
        });
        let tone = self.tone.unwrap_or(match variant {
            Variant::Solid | Variant::Soft | Variant::Surface => Tone::Brand,
            Variant::Outline | Variant::Ghost => Tone::Neutral,
        });
        (tone, variant)
    }

    /// `data-tone` and `data-variant`, unless the button is the default neutral outline.
    fn look_attrs(&self) -> Option<(Tone, Variant)> {
        Some(self.look()).filter(|look| *look != (Tone::Neutral, Variant::Outline))
    }

    /// The `aria-label` set with [`Button::aria_label`], for a part that copies the button's
    /// look onto another element (a menu's `<summary>`).
    pub(crate) fn label(&self) -> Option<&'a str> {
        self.label
    }

    pub(crate) fn classes(&self) -> String {
        let mut c = String::from("lui-button");
        // The looks that had a class before tones and variants composed keep it.
        match self.look() {
            (Tone::Brand, Variant::Solid) => c.push_str(" lui-button-primary"),
            (Tone::Danger, Variant::Solid) => c.push_str(" lui-button-danger"),
            (Tone::Neutral, Variant::Ghost) => c.push_str(" lui-button-ghost"),
            (Tone::Brand, Variant::Soft) => c.push_str(" lui-button-soft"),
            (Tone::Brand, Variant::Surface) => c.push_str(" lui-button-surface"),
            _ => {}
        }
        match self.size {
            Size::S1 => c.push_str(" lui-button-small"),
            Size::S3 => c.push_str(" lui-button-large"),
            Size::S2 => {}
        }
        if self.icon {
            c.push_str(" lui-button-icon");
        }
        if self.shimmer {
            c.push_str(" lui-button-shimmer");
        }
        if self.block {
            c.push_str(" lui-button-block");
        }
        if let Some(part) = self.attrs.part {
            c.push(' ');
            c.push_str(part);
        }
        if let Some(extra) = self.class {
            c.push(' ');
            c.push_str(extra);
        }
        c
    }
}

/// `toggle-popover` → `toggle`, the `popovertargetaction` with the same effect.
fn popover_action(command: &str) -> Option<&'static str> {
    match command {
        "toggle-popover" => Some("toggle"),
        "show-popover" => Some("show"),
        "hide-popover" => Some("hide"),
        _ => None,
    }
}

impl Render for Button<'_> {
    fn render(&self) -> Markup {
        let class = self.classes();
        let attrs = &self.attrs;
        let look = self.look_attrs();
        let tone = look.map(|(t, _)| t.as_str());
        let variant = look.map(|(_, v)| v.as_str());
        let size = (self.size != Size::S2).then(|| self.size.as_str());
        let radius = self.radius.map(Radius::as_str);
        let text = html! {
            @if let Some(g) = self.leading { (g.hidden()) }
            @if let Some(m) = &self.content { (m) } @else { (self.text) }
            @if let Some(g) = self.trailing { (g.hidden()) }
        };
        // Busy: the label stays (for the width and the accessible name) under the spinner.
        let text = if self.loading {
            html! { span class="lui-button-label" { (text) } }
        } else {
            text
        };
        let spinner = html! { @if self.loading { (crate::spinner::Spinner::decoration()) } };
        if let Some(href) = self.href {
            let off = self.disabled || self.loading;
            return html! {
                a class=(class) data-size=[size] data-tone=[tone] data-variant=[variant] data-radius=[radius] href=[(!off).then_some(href)] role=[attrs.role.or(off.then_some("link"))]
                    aria-disabled=[off.then_some("true")] data-disabled[off] aria-busy=[self.loading.then_some("true")]
                    aria-label=[self.label] aria-describedby=[attrs.aria_describedby] id=[attrs.id] title=[attrs.title] style=[attrs.style.as_deref()]
                    rel=[attrs.rel] aria-current=[attrs.current.then_some("page")] interestfor=[attrs.interestfor]
                    accesskey=[attrs.accesskey] aria-keyshortcuts=[attrs.aria_keyshortcuts] { (spinner) (text) }
            };
        }
        // Without invoker commands, a popover command becomes the older popovertarget pair.
        let (command, fallback) = match self.command {
            Some((cmd, target)) if !self.caps.has(Cap::Invokers) => match popover_action(cmd) {
                Some(action) => (None, Some((target, action))),
                None => (self.command, None),
            },
            other => (other, None),
        };
        let target = self.popovertarget.or(fallback.map(|(t, _)| t));
        let kind = self
            .kind
            .unwrap_or(if command.is_some() || target.is_some() {
                "button"
            } else {
                "submit"
            });
        html! {
            button type=(kind) class=(class) data-size=[size] data-tone=[tone] data-variant=[variant] data-radius=[radius]
                command=[command.map(|c| c.0)] commandfor=[command.map(|c| c.1)]
                popovertarget=[target] popovertargetaction=[fallback.map(|(_, a)| a)]
                form=[self.form] name=[self.name] value=[self.value] aria-label=[self.label] aria-describedby=[attrs.aria_describedby]
                aria-busy=[self.loading.then_some("true")] disabled[self.disabled || self.loading] data-disabled[self.disabled || self.loading]
                id=[attrs.id] role=[attrs.role] title=[attrs.title] style=[attrs.style.as_deref()]
                aria-haspopup=[attrs.aria_haspopup] aria-pressed=[attrs.aria_pressed.map(|p| if p { "true" } else { "false" })]
                data-state=[attrs.aria_pressed.map(|p| if p { "on" } else { "off" })]
                accesskey=[attrs.accesskey] aria-keyshortcuts=[attrs.aria_keyshortcuts]
                formmethod=[attrs.formmethod] formaction=[attrs.formaction] formnovalidate[attrs.formnovalidate]
                interestfor=[attrs.interestfor]
                { (spinner) (text) }
        }
    }
}

/// Styles for this component; included in [`crate::stylesheet`]. Bare `button` keeps the
/// outline look (and `button.lui-primary`/`.lui-danger` their fills) so a hand-written
/// button in a page matches; components build theirs with [`Ui::button`].
pub const CSS: &str = r#"
button, .lui-button {
  display: inline-flex; align-items: center; justify-content: center; gap: 0.5rem;
  min-height: var(--lui-control-h); max-width: 100%; padding: 0.375rem 1rem; white-space: nowrap; cursor: pointer;
  font-family: inherit; font-size: var(--lui-text-2); line-height: 1.25rem; font-weight: 500; color: inherit;
  background: var(--lui-bg); border: 1px solid var(--lui-input); border-radius: var(--lui-radius-sm);
  box-shadow: var(--lui-shadow-xs); transition: background-color 0.15s, color 0.15s, box-shadow 0.15s;
}
.lui-button { color: var(--lui-fg); text-decoration: none; box-sizing: border-box; }
button:hover, .lui-button:hover { background: var(--lui-accent); color: var(--lui-on-accent); }
/* Tone and variant (data-tone, data-variant). The tone sets six colours, the variant paints
   with them. Brand and info use the brand scale; ok, warn and danger have one colour each, so
   their tints are mixed from it. The class rules below (primary, danger, ghost, soft,
   surface) come later and keep their own look for those five combinations. */
.lui-button[data-tone] {
  --lui-button-fill: var(--lui-primary); --lui-button-on: var(--lui-on-primary); --lui-button-text: var(--lui-brand-11);
  --lui-button-tint: var(--lui-brand-3); --lui-button-tint-hover: var(--lui-brand-4); --lui-button-pale: var(--lui-brand-2); --lui-button-line: var(--lui-brand-7);
}
.lui-button[data-tone=neutral] {
  --lui-button-fill: var(--lui-gray-12); --lui-button-on: var(--lui-gray-1); --lui-button-text: var(--lui-fg);
  --lui-button-tint: var(--lui-gray-3); --lui-button-tint-hover: var(--lui-gray-4); --lui-button-pale: var(--lui-gray-2); --lui-button-line: var(--lui-input);
}
.lui-button[data-tone=danger] { --lui-button-fill: var(--lui-danger); --lui-button-on: var(--lui-on-danger); --lui-button-text: color-mix(in srgb, var(--lui-danger) 85%, var(--lui-fg)); }
.lui-button[data-tone=ok] { --lui-button-fill: var(--lui-ok); --lui-button-on: var(--lui-gray-1); --lui-button-text: color-mix(in srgb, var(--lui-ok) 80%, var(--lui-fg)); }
.lui-button[data-tone=warn] { --lui-button-fill: var(--lui-warn); --lui-button-on: var(--lui-gray-1); --lui-button-text: color-mix(in srgb, var(--lui-warn) 80%, var(--lui-fg)); }
.lui-button:is([data-tone=danger], [data-tone=ok], [data-tone=warn]) {
  --lui-button-tint: color-mix(in srgb, var(--lui-button-fill) 12%, transparent); --lui-button-tint-hover: color-mix(in srgb, var(--lui-button-fill) 18%, transparent);
  --lui-button-pale: color-mix(in srgb, var(--lui-button-fill) 6%, transparent); --lui-button-line: color-mix(in srgb, var(--lui-button-fill) 45%, transparent);
}
.lui-button[data-variant=solid] { background: var(--lui-button-fill); color: var(--lui-button-on); border-color: transparent; box-shadow: var(--lui-shadow-xs), var(--lui-highlight); }
.lui-button[data-variant=solid]:hover { background: color-mix(in srgb, var(--lui-button-fill) 90%, transparent); color: var(--lui-button-on); }
.lui-button[data-variant=soft] { background: var(--lui-button-tint); color: var(--lui-button-text); border-color: transparent; box-shadow: none; }
.lui-button[data-variant=soft]:hover, .lui-button[data-variant=ghost]:hover { background: var(--lui-button-tint-hover); color: var(--lui-button-text); }
.lui-button[data-variant=surface] { background: var(--lui-button-pale); color: var(--lui-button-text); border-color: var(--lui-button-line); }
.lui-button:is([data-variant=surface], [data-variant=outline]):hover { background: var(--lui-button-tint); color: var(--lui-button-text); }
.lui-button[data-variant=outline] { background: transparent; color: var(--lui-button-text); border-color: var(--lui-button-line); box-shadow: none; }
.lui-button[data-variant=ghost] { background: transparent; color: var(--lui-button-text); border-color: transparent; box-shadow: none; }
.lui-button:where([data-variant]):is(:active:not(:disabled), [data-state=on]) { filter: brightness(0.94); }
/* Primary: the brand gradient over the flat fill (Chrome before 111 keeps the fill), lit from
   above; hover lays a veil of the text colour over both so it still visibly changes. */
button.lui-primary, .lui-button.lui-button-primary {
  background-color: var(--lui-primary); background-image: var(--lui-gradient-primary); color: var(--lui-on-primary);
  border-color: transparent; box-shadow: var(--lui-shadow-xs), var(--lui-highlight);
}
button.lui-primary:hover, .lui-button.lui-button-primary:hover {
  background-color: color-mix(in srgb, var(--lui-primary) 90%, transparent); color: var(--lui-on-primary);
  background-image: linear-gradient(color-mix(in srgb, var(--lui-on-primary) 12%, transparent), color-mix(in srgb, var(--lui-on-primary) 12%, transparent)), var(--lui-gradient-primary);
}
button.lui-danger, .lui-button.lui-button-danger { background: var(--lui-danger); color: var(--lui-on-danger); border-color: transparent; box-shadow: var(--lui-shadow-xs), var(--lui-highlight); }
button.lui-danger:hover, .lui-button.lui-button-danger:hover { background: color-mix(in srgb, var(--lui-danger) 90%, transparent); color: var(--lui-on-danger); }
.lui-button.lui-button-ghost { background: transparent; border-color: transparent; box-shadow: none; }
.lui-button.lui-button-ghost:hover { background: var(--lui-accent); }
/* Radix "soft" and "surface" in the brand scale: step 3/4/5 fills (rest, hover, pressed) or a
   step 2 fill in a step 7 border (8 on hover), step 11 text. */
.lui-button.lui-button-soft { background: var(--lui-brand-3); color: var(--lui-brand-11); border-color: transparent; box-shadow: none; }
.lui-button.lui-button-soft:hover { background: var(--lui-brand-4); color: var(--lui-brand-11); }
.lui-button.lui-button-surface { background: var(--lui-brand-2); color: var(--lui-brand-11); border-color: var(--lui-brand-7); }
.lui-button.lui-button-surface:hover { background: var(--lui-brand-3); color: var(--lui-brand-11); border-color: var(--lui-brand-8); }
/* Pressed (held down, or a toggle that is on): one step deeper, no lift. */
.lui-button:where(:not(.lui-button-primary, .lui-button-danger, .lui-button-ghost, .lui-button-soft, .lui-button-surface, [data-variant])):is(:active:not(:disabled), [data-state=on]) { background: var(--lui-gray-4); box-shadow: none; }
.lui-button.lui-button-ghost:active:not(:disabled), .lui-button.lui-button-ghost[data-state=on] { background: var(--lui-gray-4); }
.lui-button.lui-button-soft:active:not(:disabled), .lui-button.lui-button-soft[data-state=on] { background: var(--lui-brand-5); }
.lui-button.lui-button-surface:active:not(:disabled), .lui-button.lui-button-surface[data-state=on] { background: var(--lui-brand-4); }
.lui-button:is(.lui-button-primary, .lui-button-danger):active:not(:disabled) { background-image: none; filter: brightness(0.92); }
/* Sizes: Radix 1 to 3, on the shared control heights (all 2.75rem on a touch screen). */
.lui-button.lui-button-small { min-height: var(--lui-control-h-sm); padding: 0.25rem 0.75rem; gap: 0.375rem; font-size: var(--lui-text-2); }
.lui-button.lui-button-block { inline-size: 100%; }
.lui-button.lui-button-large { min-height: var(--lui-control-h-lg); padding: 0.5rem 1.25rem; gap: 0.625rem; font-size: var(--lui-text-3); line-height: 1.5rem; }
.lui-button.lui-button-icon { width: var(--lui-control-h); min-width: var(--lui-control-h); padding: 0; }
.lui-button.lui-button-icon.lui-button-small { width: var(--lui-control-h-sm); min-width: var(--lui-control-h-sm); }
.lui-button.lui-button-icon.lui-button-large { width: var(--lui-control-h-lg); min-width: var(--lui-control-h-lg); }
button:focus-visible, .lui-button:focus-visible { border-color: var(--lui-ring); }
/* Where gradients take oklch, a focused outline button draws its border in the ring gradient
   (a padding-box fill over a border-box gradient: same width, no shift) inside the solid ring.
   :where keeps it at two classes, so a component that paints its own buttons still wins. */
@supports (background-image: linear-gradient(in oklch, currentColor, transparent)) {
  .lui-button:where(:not(.lui-button-primary, .lui-button-danger, .lui-button-ghost, .lui-button-soft, .lui-button-surface, [data-variant])):focus-visible {
    border-color: transparent;
    background: linear-gradient(var(--lui-bg), var(--lui-bg)) padding-box, var(--lui-gradient-ring) border-box;
  }
  .lui-button:where(:not(.lui-button-primary, .lui-button-danger, .lui-button-ghost, .lui-button-soft, .lui-button-surface, [data-variant])):focus-visible:hover {
    background: linear-gradient(var(--lui-accent), var(--lui-accent)) padding-box, var(--lui-gradient-ring) border-box;
  }
}
/* Disabled (Radix): a --lui-gray-3 fill, --lui-gray-8 text, no border colour, gradient or shadow. A busy
   button is disabled too but keeps its own look under the spinner. */
button:disabled { opacity: 0.5; cursor: not-allowed; }
.lui-button:is(:disabled, [data-disabled]):not([aria-busy=true]) {
  opacity: 1; cursor: not-allowed; background: var(--lui-gray-3); background-image: none; color: var(--lui-gray-8);
  border-color: transparent; box-shadow: none; filter: none;
}
.lui-button:is(.lui-button-ghost, [data-variant=ghost]):is(:disabled, [data-disabled]):not([aria-busy=true]) { background: transparent; }
.lui-button[data-disabled] { pointer-events: none; }
/* Busy: the label keeps its place (and the button's width and name) under a centred spinner. */
.lui-button[aria-busy=true] { position: relative; cursor: progress; opacity: 1; }
.lui-button[aria-busy=true] > .lui-button-label { opacity: 0; }
/* The ring is ui.spinner's (spinner.rs), aria-hidden here since the button says aria-busy. */
.lui-button[aria-busy=true] > .lui-spinner { position: absolute; inset: 0; margin: auto; }
/* .shimmer(): a light sweeping across, drawn by ::after over the button's own background (so a
   gradient fill underneath stays). At rest without translate or under reduced motion. */
.lui-button.lui-button-shimmer { --lui-sweep: var(--lui-shimmer-surface); }
.lui-button.lui-button-shimmer:is(.lui-button-primary, .lui-button-danger, [data-variant=solid]) { --lui-sweep: var(--lui-shimmer); }
@media (prefers-reduced-motion: no-preference) {
  @supports (translate: 100%) {
    .lui-button.lui-button-shimmer { position: relative; overflow: hidden; isolation: isolate; }
    .lui-button-shimmer::after {
      content: ""; position: absolute; inset: 0; pointer-events: none;
      background: linear-gradient(110deg, transparent 25%, var(--lui-sweep) 50%, transparent 75%);
      translate: -100% 0; animation: lui-shimmer var(--lui-shimmer-duration) ease-in-out infinite;
    }
  }
}
@keyframes lui-shimmer { 0% { translate: -100% 0; } 60%, 100% { translate: 100% 0; } }
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Caps;

    #[test]
    fn a_popover_command_falls_back_to_popovertarget() {
        let modern = Ui::from(Caps::all());
        let m = modern
            .button("Menu")
            .command("toggle-popover", "m")
            .render()
            .into_string();
        assert!(m.contains(r#"command="toggle-popover""#) && !m.contains("popovertarget"));
        let old = Ui::from(Caps::default().with(Cap::Popover));
        let o = old
            .button("Menu")
            .command("toggle-popover", "m")
            .render()
            .into_string();
        assert!(
            o.contains(r#"popovertarget="m""#) && o.contains(r#"popovertargetaction="toggle""#)
        );
        assert!(!o.contains("command=") && o.contains(r#"type="button""#));
        // No attribute says "show-modal" without invokers; the command is written as asked.
        let d = old
            .button("Open")
            .command("show-modal", "d")
            .render()
            .into_string();
        assert!(d.contains(r#"command="show-modal""#));
    }

    #[test]
    fn setters_become_attributes() {
        let ui = Ui::default();
        let b = ui
            .button("Delete")
            .danger()
            .form("f")
            .name("op")
            .value("rm")
            .disabled();
        let b = b.render().into_string();
        for part in [
            "lui-button-danger",
            r#"form="f""#,
            r#"name="op""#,
            r#"value="rm""#,
            "disabled",
            r#"type="submit""#,
        ] {
            assert!(b.contains(part), "{part} missing in {b}");
        }
        let r = ui
            .button("Undo")
            .reset()
            .class("lui-x")
            .render()
            .into_string();
        assert!(r.contains(r#"type="reset""#) && r.contains("lui-button lui-x"));
        let off = ui
            .link_button("Next", "/p/2")
            .disabled()
            .render()
            .into_string();
        assert!(!off.contains("href") && off.contains(r#"aria-disabled="true""#));
    }
}
