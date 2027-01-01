//! # Command palette
//!
//! A search box that jumps anywhere: open it from a button or with an access key, type, pick
//! a suggestion, press Enter. The browser filters the suggestions as you type; the server does
//! the rest. An exact name goes straight to its page; anything else lands on a results list.
//! This is the flagship "no script needed" component.
//!
//! **Platform features:**
//! - `popover` (Chrome 114, Firefox 125, Safari 17) opened by `popovertarget`; light dismiss
//!   and Escape for free; `autofocus` puts the caret in the box when it opens.
//! - `<datalist>` bound by `list=` for as-you-type suggestions, filtered by the browser.
//! - `<search>` (Chrome 118, Firefox 118, Safari 17) around a GET `<form>`; the server
//!   redirects an exact name ([`Palette::exact`]) and lists the matches of anything else.
//! - `accesskey` on the opener (Alt+Shift+K in Chrome and Firefox, Ctrl+Option+K in Safari),
//!   announced with `aria-keyshortcuts`.
//!
//! **Fallback:** without `Caps` `Popover` the palette is a `<details>` disclosure with the
//! same form inside. A browser without `<datalist>` shows a plain search box; the results
//! page still works.
//!
//! **Accessibility:** a labelled search field with `aria-keyshortcuts`, results in a section
//! named by its heading, every command a link. Checked by axe-core in headless Firefox on every
//! demo route, both capability variants, light and dark (no moderate, serious or critical violation).
//!
//! **What it does not do without script:** arrow-key navigation through a live results list
//! and the global Ctrl+K shortcut (the access key stands in for it).
//!
//! ```rust
//! use loco_ui::prelude::*;
//! // A search for "new" that matched no command exactly.
//! let ui = Ui::from_request("/search", "q=new", "");
//! let palette = ui.palette("/search")
//!     .group("Go to")
//!     .link("Open settings", "/settings")
//!     .link("New invoice", "/invoices/new").keywords("bill create");
//! assert_eq!(palette.exact(), None, "an exact name would redirect");
//! let m = palette.render().into_string();
//! assert!(m.contains(r#"popovertarget="lui-palette""#) && m.contains(r#"list="lui-palette-list""#));
//! assert!(m.contains("lui-palette-results") && m.contains("New invoice"));
//! // The same in `lui!`:
//! let same = lui! { Palette("/search") {
//!     group "Go to";
//!     link "Open settings" "/settings";
//!     link "New invoice" "/invoices/new" keywords="bill create";
//! } };
//! assert_eq!(same.into_string(), m);
//! let ui = Ui::from_request("/search", "q=open+settings", "");
//! assert_eq!(ui.palette("/search").link("Open settings", "/settings").exact(), Some("/settings"));
//! // An icon and a key hint on a row.
//! let m = ui.palette("/search").link("Open settings", "/settings").icon(Icon::Pencil).shortcut("⌘ ,").render().into_string();
//! assert!(m.contains(r#"<kbd class="lui-palette-shortcut">⌘ ,</kbd>"#));
//! assert_eq!(lui! { Palette("/search") { link "Open settings" "/settings" icon=(Icon::Pencil) shortcut="⌘ ,"; } }.into_string(), m);
//! ```

use maud::{Markup, Render, html};

use crate::i18n::Text;
use crate::icon::Glyph;
use crate::input::Input;
use crate::props::{Key, Prop, PropKind};
use crate::{Cap, Icon, Ui};

/// One destination in the palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Command<'a> {
    label: &'a str,
    href: &'a str,
    group: &'a str,
    keywords: &'a str,
    icon: Option<Glyph<'a>>,
    shortcut: Option<&'a str>,
}

/// The command whose label is `query`, ignoring case and outer spaces: where Enter goes.
fn exact<'c, 'a>(commands: &'c [Command<'a>], query: &str) -> Option<&'c Command<'a>> {
    let trimmed = query.trim();
    commands
        .iter()
        .find(|c| c.label.eq_ignore_ascii_case(trimmed))
}

/// Commands whose label or keywords contain every word of `query`, labels that start with it first.
fn matches<'c, 'a>(commands: &'c [Command<'a>], query: &str) -> Vec<&'c Command<'a>> {
    let trimmed = query.trim().to_lowercase();
    let words: Vec<&str> = trimmed.split_whitespace().collect();
    let mut found: Vec<&Command> = commands
        .iter()
        .filter(|c| {
            let hay = format!("{} {}", c.label, c.keywords).to_lowercase();
            words.iter().all(|w| hay.contains(w))
        })
        .collect();
    found.sort_by_key(|c| !c.label.to_lowercase().starts_with(&trimmed));
    found
}

/// A command palette submitting `q` to its action with GET, made by [`Ui::palette`]. The
/// request's `?q=` is the search; its results show below the opener.
///
/// **Setters.** Values and items: `.links(..)`, `.link(..)`, `.keywords(..)`, `.icon(..)`,
/// `.shortcut(..)`, `.group(..)`, `.label(..)`, `.accesskey(..)`, `.id(..)`.
#[derive(Clone, Debug)]
pub struct Palette<'a> {
    ui: &'a Ui,
    id: &'a str,
    action: &'a str,
    commands: Vec<Command<'a>>,
    group: &'a str,
    label: &'a str,
    accesskey: String,
    /// The setter that added the last item, for the modifiers' check.
    last: Option<&'static str>,
}

impl Palette<'_> {
    /// The keys it answers to, listed by [`crate::props()`] and shown on its docs page.
    pub const KEYS: &'static [crate::props::Key] = &[
        Key::new(
            "Alt+Shift+K / Alt+K",
            "Opens the palette from anywhere on the page: Alt+Shift+K in Firefox, Alt+K in Chrome on Windows and Linux.",
        ),
        Key::new(
            "Enter / Space",
            "Opens the palette from its button and puts focus in the search field.",
        ),
        Key::new(
            "ArrowDown / ArrowUp",
            "Moves through the command names the browser suggests for the typed text.",
        ),
        Key::new(
            "Enter",
            "Searches for the typed command, or follows the focused command link.",
        ),
        Key::new(
            "Escape",
            "Closes the suggestions, then the palette. Without popover support the script closes it; without the script either, its button does.",
        ),
    ];

    /// Every setter with its kind, arguments, default and the HTML attribute it sets; listed by
    /// [`crate::props()`] and kept in step with the setters by a test.
    pub const PROPS: &'static [Prop] = &[
        Prop::new("link", PropKind::Item, "label: &'a str, href: &'a str").doc("A destination."),
        Prop::new(
            "links",
            PropKind::Value,
            "links: impl IntoIterator<Item = (&'a str, &'a str)>",
        )
        .doc("Several `(label, href)` destinations at once."),
        Prop::new("keywords", PropKind::Modifier, "keywords: &'a str")
            .applies_to(&["link"])
            .doc("Extra words that find the command added last, space-separated."),
        Prop::new("icon", PropKind::Modifier, "icon: impl Into<Glyph<'a>>")
            .applies_to(&["link"])
            .doc("An icon before the command added last."),
        Prop::new("shortcut", PropKind::Modifier, "keys: &'a str")
            .applies_to(&["link"])
            .doc("A key hint at the end of the command added last (shown, not bound)."),
        Prop::new("group", PropKind::Item, "heading: &'a str")
            .doc("List the commands added after this under a heading."),
        Prop::new("label", PropKind::Value, "label: &'a str")
            .default("Search")
            .doc("The opener's label (default \"Search\")."),
        Prop::new("accesskey", PropKind::Value, "key: &'a str")
            .default("k")
            .attr("accesskey")
            .doc("The opener's access key (default `k`)."),
        Prop::new("id", PropKind::Value, "id: &'a str")
            .default("lui-palette")
            .attr("id")
            .doc("The palette's id instead of `lui-palette`."),
    ];
}

impl Ui {
    /// A palette `#lui-palette` whose searches go to `action`; add destinations with
    /// [`Palette::link`].
    pub fn palette<'a>(&'a self, action: &'a str) -> Palette<'a> {
        Palette {
            ui: self,
            id: "lui-palette",
            action,
            commands: Vec::new(),
            group: "",
            label: self.text(Text::Search),
            accesskey: "k".to_string(),
            last: None,
        }
    }
}

impl<'a> Palette<'a> {
    /// A destination: what the visitor types or picks, and where it goes.
    pub fn link(mut self, label: &'a str, href: &'a str) -> Self {
        self.commands.push(Command {
            label,
            href,
            group: self.group,
            keywords: "",
            icon: None,
            shortcut: None,
        });
        self.last = Some("link");
        self
    }

    /// Several `(label, href)` destinations at once.
    pub fn links(self, links: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        links
            .into_iter()
            .fold(self, |p, (label, href)| p.link(label, href))
    }

    /// Extra words that find the command added last, space-separated; never shown.
    #[track_caller]
    pub fn keywords(mut self, keywords: &'a str) -> Self {
        crate::props::check_last::<Self>(Palette::PROPS, "keywords", self.last);
        if let Some(c) = self.commands.last_mut() {
            c.keywords = keywords;
        }
        self
    }

    /// An icon before the command added last.
    #[track_caller]
    pub fn icon(mut self, icon: impl Into<Glyph<'a>>) -> Self {
        crate::props::check_last::<Self>(Palette::PROPS, "icon", self.last);
        if let Some(c) = self.commands.last_mut() {
            c.icon = Some(icon.into());
        }
        self
    }

    /// A key hint at the end of the command added last, right-aligned: shown to the visitor,
    /// not bound (the page's own keys are the app's business).
    #[track_caller]
    pub fn shortcut(mut self, keys: &'a str) -> Self {
        crate::props::check_last::<Self>(Palette::PROPS, "shortcut", self.last);
        if let Some(c) = self.commands.last_mut() {
            c.shortcut = Some(keys);
        }
        self
    }

    /// List the commands added after this under a heading.
    pub fn group(mut self, heading: &'a str) -> Self {
        self.group = heading;
        self.last = Some("group");
        self
    }

    /// The opener's label (default "Search").
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    /// The opener's access key (default `k`), shown as its shortcut.
    pub fn accesskey(mut self, key: &'a str) -> Self {
        self.accesskey = key.to_string();
        self
    }

    /// The palette's id instead of `lui-palette`.
    pub fn id(mut self, id: &'a str) -> Self {
        self.id = id;
        self
    }

    /// Where the request's search goes when it names a command exactly (ignoring case):
    /// the handler redirects there instead of rendering.
    pub fn exact(&self) -> Option<&'a str> {
        exact(&self.commands, self.ui.param("q")?).map(|c| c.href)
    }
}

impl Render for Palette<'_> {
    fn render(&self) -> Markup {
        let Palette {
            ui,
            id,
            action,
            ref commands,
            label,
            ref accesskey,
            ..
        } = *self;
        let query = ui.param("q").filter(|q| !q.trim().is_empty());
        let list_id = format!("{id}-list");
        let input_id = format!("{id}-q");
        let shortcut = format!("Alt+Shift+{}", accesskey.to_uppercase());
        let key = accesskey;
        let hint = html! { kbd class="lui-palette-kbd" { (shortcut) } };
        let popover = ui.has(Cap::Popover);
        let results = query.map(|q| {
            let found = matches(commands, q);
            html! {
                section class="lui-palette-results" aria-labelledby={ (id) "-results" } {
                    h2 id={ (id) "-results" } { (ui.fill(Text::ForQuery, &[&count(ui, found.len()), &q])) }
                    @if found.is_empty() { p class="lui-palette-empty" { (ui.text(Text::NothingByThatName)) } }
                    @else { (grouped(found)) }
                }
            }
        });
        let form = html! {
            search {
                form method="get" action=(action) class="lui-palette-form" {
                    (Icon::Search)
                    // A text field, not type="search": WebKit gives Escape in a search field
                    // to the field, and the popover around it stays open (FINDINGS, M58).
                    (Input::text_box("q", label, query.unwrap_or("")).id(&input_id).list(&list_id).autofocus().autocomplete("off").placeholder(ui.text(Text::TypeCommand)).class("lui-palette-input"))
                    (ui.button(ui.text(Text::Go)).primary().small())
                }
            }
            datalist id=(list_id) { @for c in commands { option value=(c.label) {} } }
        };
        html! {
            div class="lui-palette" {
                @if popover {
                    (ui.button(label).class("lui-palette-open").popovertarget(id).accesskey(key).aria_keyshortcuts(&shortcut).body(html! { (Icon::Search) span { (label) } (hint) }))
                    div id=(id) class="lui-palette-panel" popover { (form) (grouped(commands.iter().collect())) }
                    // A popover cannot arrive open, so the results of a search sit in the page.
                    @if let Some(r) = results { (r) }
                } @else {
                    details class="lui-palette-details" id=(id) open[query.is_some()] {
                        summary class="lui-button lui-palette-open" accesskey=(key) aria-keyshortcuts=(shortcut) { (Icon::Search) span { (label) } (hint) }
                        div class="lui-palette-panel" {
                            (form)
                            @if let Some(r) = results { (r) } @else { (grouped(commands.iter().collect())) }
                        }
                    }
                }
            }
        }
    }
}
fn grouped(commands: Vec<&Command>) -> Markup {
    let mut groups: Vec<&str> = Vec::new();
    for c in &commands {
        if !groups.contains(&c.group) {
            groups.push(c.group);
        }
    }
    html! {
        @for g in groups {
            div class="lui-palette-group" {
                @if !g.is_empty() { p class="lui-palette-heading" { (g) } }
                ul { @for c in commands.iter().filter(|c| c.group == g) { li { a href=(c.href) {
                    @if let Some(i) = c.icon { (i.hidden()) }
                    span class="lui-palette-label" { (c.label) }
                    @if let Some(k) = c.shortcut { kbd class="lui-palette-shortcut" { (k) } }
                } } } }
            }
        }
    }
}

/// "1 match" or "{n} matches" in the visitor's language; the combobox says it too.
pub(crate) fn count(ui: &Ui, n: usize) -> String {
    ui.count(Text::Matches, n as u64)
}

/// Styles for this component; included in [`crate::stylesheet`].
pub const CSS: &str = r#"
/* shadcn Command in a CommandDialog, on the Radix popover surface: a search-bar trigger with
   its shortcut; in the panel a borderless search field with its icon over a hairline, then
   groups under small muted labels of 2rem rows (icon, label, right-aligned key hint) that
   take the primary colour on hover and focus, and an empty row when nothing matches. On a
   phone the panel is full width at the top. */
/* The trigger is an outline button drawn as a search bar: muted text, the shortcut at the end. */
.lui-palette-open { min-width: 16rem; justify-content: flex-start; padding: 0.375rem 0.5rem 0.375rem 0.75rem; font-weight: 400; color: var(--lui-muted); background: var(--lui-surface); list-style: none; }
.lui-palette-open .lui-palette-kbd { margin-inline-start: auto; }
.lui-palette-open::-webkit-details-marker { display: none; }
.lui-palette-kbd {
  font-family: var(--lui-font-mono); font-size: var(--lui-text-1); font-weight: 500; padding: 0 0.375rem; line-height: 1.25rem;
  color: var(--lui-fg); background: var(--lui-secondary); border: 1px solid var(--lui-line); border-radius: var(--lui-radius-sm);
}
.lui-palette-panel {
  box-sizing: border-box; width: min(32rem, calc(100vw - 2rem)); padding: 0.25rem;
  color: var(--lui-fg); background: var(--lui-popover); border: 1px solid var(--lui-line); border-radius: var(--lui-radius);
  box-shadow: var(--lui-shadow-lg), var(--lui-highlight);
}
.lui-palette-panel[popover] { margin: 12vh auto auto; max-height: 70vh; overflow: auto; }
.lui-palette-panel[popover]::backdrop { background: var(--lui-overlay); }
.lui-palette-details .lui-palette-panel { margin-top: var(--lui-space); width: min(32rem, 100%); }
.lui-palette-form { display: flex; gap: var(--lui-space-2); align-items: center; margin: -0.25rem -0.25rem 0.25rem; padding: 0.25rem 0.5rem 0.25rem 0.75rem; border-bottom: 1px solid var(--lui-line); }
.lui-palette-form > .lui-icon { color: var(--lui-muted); }
.lui-palette-input { flex: 1; min-height: 2.75rem; padding: 0.5rem 0.25rem; border: 0; box-shadow: none; background: transparent; }
.lui-palette-input:focus-visible { outline: none; }
.lui-palette-heading { display: flex; align-items: center; min-height: 1.75rem; margin: 0; padding: 0 0.5rem; font-size: var(--lui-text-1); font-weight: 500; color: var(--lui-muted); }
.lui-palette ul { list-style: none; margin: 0; padding: 0; }
.lui-palette li { max-width: none; }
.lui-palette li a {
  display: flex; align-items: center; gap: var(--lui-space-2); min-height: 2rem; padding: 0 0.5rem; box-sizing: border-box;
  border-radius: var(--lui-radius-sm); font-size: var(--lui-text-2); color: var(--lui-fg); text-decoration: none;
}
@media (pointer: coarse) { .lui-palette li a { min-height: var(--lui-hit); } }
.lui-palette li a > .lui-icon { color: var(--lui-muted); }
.lui-palette-label { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.lui-palette-shortcut { font: inherit; font-size: var(--lui-text-1); letter-spacing: 0.1em; color: var(--lui-muted); background: none; border: 0; padding: 0; }
.lui-palette li a:hover, .lui-palette li a:focus-visible { background: var(--lui-primary); color: var(--lui-on-primary); outline: none; }
.lui-palette li a:is(:hover, :focus-visible) > :is(.lui-icon, .lui-palette-shortcut) { color: inherit; }
.lui-palette-empty { margin: 0; padding: var(--lui-space-4) 0; text-align: center; font-size: var(--lui-text-2); color: var(--lui-muted); }
@media (max-width: 30rem) {
  .lui-palette-panel[popover] { width: 100%; margin: 0 0 auto; max-height: 85vh; border-width: 0 0 1px; border-radius: 0 0 var(--lui-radius-lg) var(--lui-radius-lg); }
}
.lui-palette-results { margin-top: var(--lui-space-4); }
.lui-palette-results h2 { font-size: var(--lui-text-4); }
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Caps;

    fn palette_html(ui: &Ui) -> String {
        ui.palette("/search")
            .group("Go to")
            .link("Open settings", "/settings")
            .link("New invoice", "/invoices/new")
            .keywords("bill create")
            .render()
            .into_string()
    }

    #[test]
    fn the_popover_variant_has_an_opener_a_panel_a_search_form_and_a_datalist() {
        let ui = Ui::from(Caps::all());
        let m = palette_html(&ui);
        assert!(m.starts_with(r#"<div class="lui-palette">"#), "{m}");
        assert!(
            m.contains(r#"popovertarget="lui-palette""#) && m.contains(r#"accesskey="k""#),
            "{m}"
        );
        assert!(m.contains(r#"aria-keyshortcuts="Alt+Shift+K""#), "{m}");
        assert!(
            m.contains(r#"<form method="get" action="/search" class="lui-palette-form">"#),
            "{m}"
        );
        assert!(m.contains(r#"list="lui-palette-list""#), "{m}");
        assert!(m.contains(r#"<option value="New invoice">"#), "{m}");
        assert!(
            m.contains(r#"<p class="lui-palette-heading">Go to</p>"#),
            "{m}"
        );
        assert!(
            !m.contains("<details") && !m.contains("lui-palette-results"),
            "{m}"
        );
    }

    #[test]
    fn without_popover_the_palette_is_a_details_disclosure() {
        let m = palette_html(&Ui::from(Caps::NONE));
        assert!(
            m.contains(r#"<details class="lui-palette-details" id="lui-palette">"#),
            "{m}"
        );
        assert!(!m.contains("popover"), "{m}");
        assert!(
            m.contains("<summary") && m.contains(r#"href="/settings""#),
            "{m}"
        );
    }

    #[test]
    fn a_query_lists_the_matches_by_label_or_keyword_and_exact_names_redirect() {
        let ui = Ui::from_request("/search", "q=bill", "");
        let p = ui
            .palette("/search")
            .link("New invoice", "/invoices/new")
            .keywords("bill create")
            .link("Open settings", "/settings");
        assert_eq!(p.exact(), None);
        let m = p.render().into_string();
        assert!(m.contains(r#"<section class="lui-palette-results""#), "{m}");
        assert!(m.contains(r#"value="bill""#), "{m}");
        let results = &m[m.find("lui-palette-results").unwrap()..];
        assert!(
            results.contains("New invoice") && !results.contains("Open settings"),
            "{m}"
        );
        let ui = Ui::from_request("/search", "q=%20OPEN+settings%20", "");
        assert_eq!(
            ui.palette("/search")
                .link("Open settings", "/settings")
                .exact(),
            Some("/settings")
        );
        let ui = Ui::from_request("/search", "q=zzz", "");
        let m = ui
            .palette("/search")
            .link("Open settings", "/settings")
            .render()
            .into_string();
        assert!(m.contains("lui-palette-empty"), "{m}");
    }

    #[test]
    fn label_accesskey_id_icon_and_shortcut_change_the_opener_and_the_rows() {
        let ui = Ui::from(Caps::all());
        let m = ui
            .palette("/s")
            .label("Find")
            .accesskey("j")
            .id("pal")
            .links([("A", "/a"), ("B", "/b")])
            .icon(Icon::Pencil)
            .shortcut("G B")
            .render()
            .into_string();
        assert!(
            m.contains(r#"popovertarget="pal""#) && m.contains(r#"list="pal-list""#),
            "{m}"
        );
        assert!(
            m.contains(r#"accesskey="j""#) && m.contains("Alt+Shift+J"),
            "{m}"
        );
        assert!(m.contains("<span>Find</span>"), "{m}");
        assert!(
            m.contains(r#"<kbd class="lui-palette-shortcut">G B</kbd>"#),
            "{m}"
        );
        assert_eq!(m.matches("lui-palette-shortcut").count(), 1, "{m}");
    }
}
