//! # Sidebar
//!
//! An app's navigation as a column: groups under small headings, each link with an optional
//! icon and a count, the link to the current path highlighted. Put it in a
//! [`Drawer`](crate::drawer) `.sidebar()` (or `ui.app_shell`) to have it collapse to a drawer
//! on narrow screens, or anywhere a column fits.
//!
//! **Platform features:** a `<nav>` of lists; `aria-current="page"` on the link to the current
//! path, compared on the server. `.collapsible()` is a `<details>` whose closed content stays
//! in view as the rail, through `::details-content` (Chrome 131, Firefox 143, Safari 18.4).
//!
//! **Accessibility:** a `<nav>` named by its label; each group is a list labelled by its
//! heading; the current page's link has `aria-current="page"`; icons are decorative, counts are
//! text. Checked by axe-core in headless Firefox on every demo route, both capability variants,
//! light and dark (no moderate, serious or critical violation).
//!
//! The look follows the shadcn Sidebar block: muted group labels, 2rem rows with icons and
//! counts, the current row on gray-4. `.collapsible()` adds a toggle that folds it to an icon
//! rail whose labels show as tooltips.
//!
//! **What it does not do without script:** keep the rail folded between pages (each page
//! renders it open); wrap it in a drawer for the narrow-screen case.
//!
//! **Fallback:** without `::details-content`, `.collapsible()` renders the plain column with
//! no fold button. The button is named "Show or hide &lt;label&gt;", not like the `<nav>`
//! beside it.
//!
//! ```rust
//! use loco_ui::prelude::*;
//! let ui = Ui::from_request("/inbox", "", "");
//! let m = ui.sidebar("Mail").link("Inbox", "/inbox").link("Sent", "/sent").render().into_string();
//! assert!(m.contains(r#"<a href="/inbox" aria-current="page">"#));
//!
//! let m = ui.sidebar("Mail")
//!     .group("Mail")
//!     .link("Inbox", "/inbox").icon(Icon::Mail).badge("12")
//!     .link("Sent", "/sent")
//!     .group("Labels")
//!     .link("Work", "/labels/work");
//! let html = m.render().into_string();
//! assert!(html.contains("lui-sidebar-badge\">12<") && html.contains(">Labels</p>"));
//! // The same in `lui!`:
//! let same = lui! { Sidebar("Mail") {
//!     group "Mail";
//!     link "Inbox" "/inbox" icon=(Icon::Mail) badge="12";
//!     link "Sent" "/sent";
//!     group "Labels";
//!     link "Work" "/labels/work";
//! } };
//! assert_eq!(same.into_string(), html);
//! // A toggle that folds it to an icon rail (where `::details-content` can be styled).
//! let ui = Ui::from(Caps::all());
//! let rail = ui.sidebar("Mail").collapsible().link("Inbox", "/inbox").icon(Icon::Mail).render().into_string();
//! assert!(rail.starts_with(r#"<details class="lui-sidebar-rail" open>"#));
//! assert_eq!(lui! { Sidebar("Mail") collapsible { link "Inbox" "/inbox" icon=(Icon::Mail); } }.into_string(), rail);
//! // `/projects/42` is under the link to `/projects`, which is marked current.
//! let ui = Ui::from_request("/projects/42", "", "");
//! let m = ui.sidebar("App").current_prefix().link("Home", "/").link("Projects", "/projects").render().into_string();
//! assert!(m.contains(r#"<a href="/projects" aria-current="page">"#) && !m.contains(r#"<a href="/" aria-current"#));
//! ```

use std::fmt::Display;

use maud::{Markup, Render, html};

use crate::i18n::Text;
use crate::icon::Glyph;
use crate::props::{Key, Prop, PropKind};
use crate::{Cap, Caps, Icon, Ui, slug};

/// One link: its text, where it goes, an icon and a count.
#[derive(Clone, Debug)]
struct Link<'a> {
    text: &'a str,
    href: &'a str,
    icon: Option<Glyph<'a>>,
    badge: Option<String>,
}

/// A navigation column, made by [`Ui::sidebar`].
///
/// **Setters.** Values and items: `.group(..)`, `.link(..)`, `.icon(..)`, `.badge(..)`,
/// `.id(..)`; switches: `.collapsible()`, `.current_prefix()`.
#[derive(Clone, Debug)]
pub struct Sidebar<'a> {
    label: &'a str,
    here: String,
    groups: Vec<(Option<&'a str>, Vec<Link<'a>>)>,
    id: Option<&'a str>,
    collapsible: bool,
    prefix: bool,
    caps: Caps,
    /// Inside another `<nav>` (the app shell's drawer): a `<div>`, not a second landmark.
    inner: bool,
    /// The fold button's name, "Show or hide Mail", in the visitor's language.
    toggle: String,
}

impl Sidebar<'_> {
    /// The keys it answers to, listed by [`crate::props()`] and shown on its docs page.
    pub const KEYS: &'static [crate::props::Key] = &[
        Key::new("Enter", "Follows the focused link."),
        Key::new(
            "Enter / Space",
            "Folds the sidebar to its icon rail or unfolds it, when it is collapsible.",
        ),
    ];

    /// Every setter with its kind, arguments, default and the HTML attribute it sets; listed by
    /// [`crate::props()`] and kept in step with the setters by a test.
    pub const PROPS: &'static [Prop] = &[
        Prop::new("group", PropKind::Item, "heading: &'a str")
            .doc("Start a group of links under a small heading."),
        Prop::new("link", PropKind::Item, "text: &'a str, href: &'a str")
            .attr("href")
            .doc("A link; the one to the current path is marked current."),
        Prop::new("icon", PropKind::Modifier, "icon: impl Into<Glyph<'a>>")
            .applies_to(&["link"])
            .doc("An icon before the link added last."),
        Prop::new("badge", PropKind::Modifier, "text: impl Display")
            .applies_to(&["link"])
            .doc("A count after the link added last."),
        Prop::new("id", PropKind::Value, "id: &'a str")
            .attr("id")
            .doc("The prefix of the group headings' ids instead of `lui-sidebar-<label>`."),
        Prop::new("collapsible", PropKind::Switch, "")
            .doc("A toggle that folds it to an icon rail, the labels shown as tooltips."),
        Prop::new("current_prefix", PropKind::Switch, "").doc(
            "Mark a link current also when the path is under it (`/projects` on `/projects/42`).",
        ),
    ];
}

impl Ui {
    /// Navigation named `label` (for assistive tech).
    pub fn sidebar<'a>(&self, label: &'a str) -> Sidebar<'a> {
        Sidebar {
            label,
            here: self.state.path().to_string(),
            groups: vec![(None, Vec::new())],
            id: None,
            collapsible: false,
            prefix: false,
            caps: self.caps,
            inner: false,
            toggle: self.fill(Text::ShowOrHide, &[&label]),
        }
    }
}

impl<'a> Sidebar<'a> {
    /// The setter that added the last item: `link`, or `group` before the group's first link.
    pub(crate) fn last_item(&self) -> Option<&'static str> {
        match self.groups.last() {
            Some((_, links)) if !links.is_empty() => Some("link"),
            Some((Some(_), _)) => Some("group"),
            _ => None,
        }
    }

    /// Start a group of links under a small heading.
    pub fn group(mut self, heading: &'a str) -> Self {
        self.groups.push((Some(heading), Vec::new()));
        self
    }

    /// A link; the one to the current path is marked current.
    pub fn link(mut self, text: &'a str, href: &'a str) -> Self {
        if let Some((_, links)) = self.groups.last_mut() {
            links.push(Link {
                text,
                href,
                icon: None,
                badge: None,
            });
        }
        self
    }

    /// An icon before the link added last.
    #[track_caller]
    pub fn icon(mut self, icon: impl Into<Glyph<'a>>) -> Self {
        crate::props::check_last::<Self>(Sidebar::PROPS, "icon", self.last_item());
        if let Some(l) = self.groups.last_mut().and_then(|g| g.1.last_mut()) {
            l.icon = Some(icon.into());
        }
        self
    }

    /// A count after the link added last.
    #[track_caller]
    pub fn badge(mut self, text: impl Display) -> Self {
        crate::props::check_last::<Self>(Sidebar::PROPS, "badge", self.last_item());
        if let Some(l) = self.groups.last_mut().and_then(|g| g.1.last_mut()) {
            l.badge = Some(text.to_string());
        }
        self
    }

    /// The prefix of the group headings' ids instead of `lui-sidebar-<label>`.
    pub fn id(mut self, id: &'a str) -> Self {
        self.id = Some(id);
        self
    }

    /// A toggle (a `<details>` summary) that folds the sidebar to an icon rail: labels,
    /// headings and counts hide, and each label shows as a tooltip on hover or focus. Only
    /// where the browser styles `::details-content` (a closed `<details>` would otherwise hide
    /// the whole navigation); elsewhere it is the plain column.
    pub fn collapsible(mut self) -> Self {
        self.collapsible = true;
        self
    }

    /// Mark a link current also when the path is under it: `/projects` on `/projects/42`.
    /// Of several links above the path, the longest wins; `/` only ever matches itself.
    pub fn current_prefix(mut self) -> Self {
        self.prefix = true;
        self
    }

    /// Rendered inside another `<nav>`: the same column in a `<div>`.
    pub(crate) fn inner(mut self) -> Self {
        self.inner = true;
        self
    }
}

impl Render for Sidebar<'_> {
    fn render(&self) -> Markup {
        let root = self.id.map_or_else(
            || format!("lui-sidebar-{}", slug(self.label)),
            str::to_string,
        );
        let hrefs = self.groups.iter().flat_map(|g| g.1.iter().map(|l| l.href));
        let current = current_href(&self.here, hrefs, self.prefix);
        let groups = html! {
                @for (i, (heading, links)) in self.groups.iter().enumerate().filter(|(_, g)| g.0.is_some() || !g.1.is_empty()) {
                    @let heading_id = format!("{root}-{i}");
                    div class="lui-sidebar-group" {
                        @if let Some(h) = heading { p class="lui-sidebar-heading" id=(heading_id) { (h) } }
                        ul aria-labelledby=[heading.map(|_| heading_id.as_str())] {
                            @for l in links {
                                li {
                                    a href=(l.href) aria-current=[(Some(l.href) == current).then_some("page")] {
                                        @if let Some(icon) = l.icon { (icon.hidden()) } @else {
                                            span class="lui-sidebar-initial" aria-hidden="true" { (l.text.chars().next().unwrap_or(' ')) }
                                        }
                                        span class="lui-sidebar-text" { (l.text) }
                                        @if let Some(b) = &l.badge { span class="lui-sidebar-badge" { (b) } }
                                    }
                                }
                            }
                        }
                    }
                }
        };
        let nav = if self.inner {
            html! { div class="lui-sidebar" { (groups) } }
        } else {
            html! { nav class="lui-sidebar" aria-label=(self.label) { (groups) } }
        };
        if self.collapsible && self.caps.has(Cap::DetailsContent) {
            return html! {
                details class="lui-sidebar-rail" open {
                    summary class="lui-button lui-button-ghost lui-button-small lui-button-icon lui-sidebar-toggle" aria-label=(self.toggle) {
                        (Icon::Menu)
                    }
                    (nav)
                }
            };
        }
        nav
    }
}

/// Which of `hrefs` is the current page at `here`: the one equal to it, else (with
/// `prefix`) the longest one `here` is under at a `/` boundary. An href with a query only
/// matches exactly, and `/` only matches `/`. Sidebar, NavMenu and the app shell share it.
pub(crate) fn current_href<'h>(
    here: &str,
    hrefs: impl IntoIterator<Item = &'h str>,
    prefix: bool,
) -> Option<&'h str> {
    let mut best: Option<&'h str> = None;
    for href in hrefs {
        if href == here {
            return Some(href);
        }
        let under = prefix
            && href != "/"
            && !href.contains('?')
            && here
                .strip_prefix(href.trim_end_matches('/'))
                .is_some_and(|rest| rest.starts_with('/'));
        if under && best.is_none_or(|b| b.len() < href.len()) {
            best = Some(href);
        }
    }
    best
}

/// Styles for this component; included in [`crate::stylesheet`]. shadcn Sidebar: small muted
/// group labels, full-width rows, the current one on the accent.
pub const CSS: &str = r#"
/* After the shadcn Sidebar block: small muted group labels, 2rem rows (44px on touch) with an
   icon slot and a count at the end, the current row on --lui-gray-4 in medium weight. */
.lui-sidebar { display: grid; gap: var(--lui-space-4); font-size: var(--lui-text-2); }
.lui-sidebar-group ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 0.125rem; }
.lui-sidebar-heading { display: flex; align-items: center; min-height: 2rem; margin: 0; padding: 0 0.5rem; font-size: var(--lui-text-1); font-weight: 500; color: var(--lui-muted); }
.lui-sidebar a {
  position: relative; display: flex; align-items: center; gap: var(--lui-space-2); min-height: 2rem; box-sizing: border-box; padding: 0 0.5rem;
  border-radius: var(--lui-radius-sm); color: var(--lui-fg); text-decoration: none;
}
@media (pointer: coarse) { .lui-sidebar a { min-height: var(--lui-hit); } }
.lui-sidebar a > .lui-icon { color: var(--lui-muted); }
.lui-sidebar a:hover { background: var(--lui-accent); color: var(--lui-on-accent); }
.lui-sidebar a[aria-current="page"] { background: var(--lui-gray-4); color: var(--lui-fg); font-weight: 500; }
.lui-sidebar a[aria-current="page"] > .lui-icon { color: var(--lui-fg); }
.lui-sidebar-text { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.lui-sidebar-initial { display: none; }
.lui-sidebar-badge { margin-inline-start: auto; font-size: var(--lui-text-1); font-variant-numeric: tabular-nums; color: var(--lui-muted); }
/* .collapsible(): the <details> keeps its content in view when closed, and closed it is an
   icon rail: headings and counts go, each label becomes a tooltip chip beside its icon (still
   the link's name for assistive tech). */
.lui-sidebar-rail { display: grid; gap: var(--lui-space-2); justify-items: start; }
.lui-sidebar-rail > summary { list-style: none; }
.lui-sidebar-rail > summary::-webkit-details-marker { display: none; }
.lui-sidebar-rail::details-content { content-visibility: visible; display: contents; }
.lui-sidebar-rail:not([open]) .lui-sidebar-heading, .lui-sidebar-rail:not([open]) .lui-sidebar-badge { display: none; }
.lui-sidebar-rail:not([open]) .lui-sidebar a { width: 2rem; justify-content: center; padding: 0; }
/* A link with no icon keeps its first letter in the rail, in a small tile. */
.lui-sidebar-rail:not([open]) .lui-sidebar-initial {
  display: grid; place-items: center; width: 1.25rem; height: 1.25rem; border-radius: var(--lui-radius-sm);
  background: var(--lui-gray-3); font-size: var(--lui-text-1); font-weight: 600; text-transform: uppercase;
}
.lui-sidebar-rail:not([open]) .lui-sidebar-text {
  position: absolute; z-index: var(--lui-z-tooltip); inset-inline-start: calc(100% + 0.5rem); top: 50%; translate: 0 -50%; width: max-content; max-width: 14rem;
  padding: 0.375rem 0.75rem; border-radius: var(--lui-radius-sm); font-size: var(--lui-text-1); line-height: 1rem; font-weight: 400;
  color: var(--lui-gray-1); background: var(--lui-gray-12); box-shadow: var(--lui-shadow-md);
  opacity: 0; pointer-events: none; transition: opacity var(--lui-duration-fast);
}
.lui-sidebar-rail:not([open]) .lui-sidebar a:is(:hover, :focus-visible) .lui-sidebar-text { opacity: 1; }
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nav_lists_groups_under_headings_and_marks_the_current_link() {
        let ui = Ui::from_request("/sent", "", "");
        let m = ui
            .sidebar("Mail")
            .group("Folders")
            .link("Inbox", "/inbox")
            .link("Sent", "/sent")
            .render()
            .into_string();
        assert!(
            m.starts_with(r#"<nav class="lui-sidebar" aria-label="Mail">"#),
            "{m}"
        );
        assert!(
            m.contains(r#"<p class="lui-sidebar-heading" id="lui-sidebar-mail-1">Folders</p>"#),
            "{m}"
        );
        assert!(
            m.contains(r#"<ul aria-labelledby="lui-sidebar-mail-1">"#),
            "{m}"
        );
        assert!(
            m.contains(r#"<a href="/sent" aria-current="page">"#)
                && !m.contains(r#"<a href="/inbox" aria-current"#),
            "{m}"
        );
    }

    #[test]
    fn icon_and_badge_apply_to_the_last_link_and_a_bare_link_gets_an_initial() {
        let m = Ui::default()
            .sidebar("App")
            .link("Inbox", "/i")
            .icon(Icon::Mail)
            .badge(7)
            .link("Sent", "/s")
            .render()
            .into_string();
        assert!(m.contains("lui-sidebar-badge\">7</span>"), "{m}");
        assert_eq!(m.matches("lui-sidebar-initial").count(), 1, "{m}");
        assert!(
            m.contains("<span class=\"lui-sidebar-initial\" aria-hidden=\"true\">S</span>"),
            "{m}"
        );
    }

    #[test]
    fn the_id_prefixes_the_heading_ids_and_a_prefix_match_marks_a_parent_link() {
        let ui = Ui::from_request("/projects/42", "", "");
        let m = ui
            .sidebar("App")
            .id("nav")
            .current_prefix()
            .group("G")
            .link("Home", "/")
            .link("Projects", "/projects")
            .render()
            .into_string();
        assert!(m.contains(r#"id="nav-1""#), "{m}");
        assert!(
            m.contains(r#"<a href="/projects" aria-current="page">"#)
                && !m.contains(r#"<a href="/" aria-current"#),
            "{m}"
        );
        let plain = ui
            .sidebar("App")
            .link("Projects", "/projects")
            .render()
            .into_string();
        assert!(!plain.contains("aria-current"), "{plain}");
    }

    #[test]
    fn collapsible_wraps_in_a_details_rail_only_with_details_content() {
        let on = Ui::from(Caps::all())
            .sidebar("Mail")
            .collapsible()
            .link("Inbox", "/inbox")
            .render()
            .into_string();
        assert!(
            on.starts_with(r#"<details class="lui-sidebar-rail" open>"#)
                && on.contains("lui-sidebar-toggle"),
            "{on}"
        );
        assert!(on.contains(r#"<nav class="lui-sidebar""#), "{on}");
        let off = Ui::from(Caps::NONE)
            .sidebar("Mail")
            .collapsible()
            .link("Inbox", "/inbox")
            .render()
            .into_string();
        assert!(
            off.starts_with("<nav") && !off.contains("<details"),
            "{off}"
        );
    }
}
