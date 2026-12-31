//! # Combobox
//!
//! A text input with native suggestions, a server-filtered result list, and a selection
//! shown as removable chips, no script. Suggestions can be grouped, several values can be
//! selected, a "create" row appears when nothing matches, and the selection survives every
//! re-filter because it travels in the form as hidden fields. After shadcn Combobox.
//!
//! **Platform features:**
//! - `<input list>` + `<datalist>` (Chrome 20, Firefox 4, Safari 12.1) gives native type-ahead from a fixed list
//!   the server already knows; `<optgroup>` inside it (Chrome 20, Firefox 4, Safari 12.1)
//!   groups the suggestions where the browser draws them grouped.
//! - `<search>` element (Chrome 118, Firefox 118, Safari 17) for semantics; the results are a plain list of links
//!   (a `listbox` of options cannot hold links, and without script it could not be operated
//!   as one), named "Results", with `aria-live="polite"` so a swapped list is announced.
//! - Submitting the form (Enter or the button) re-renders with the server's results. Every
//!   result is a link that adds it to the selection (or replaces it, unless `multiple`), every
//!   chip has a link that removes it, and the "create" row is a plain post form.
//!
//! **Accessibility:** a `<search>` form: a labelled search input with a datalist, results a
//! plain list of links named "Results" in an `aria-live` region, chips removable by named
//! links. Checked by axe-core in headless Firefox on every demo route, both capability
//! variants, light and dark (no moderate, serious or critical violation).
//!
//! **What it does not do without script:** filter as you type against the server or move
//! through results with arrow keys and a live `aria-activedescendant`; suggestions come from
//! the `<datalist>` sent with the page.
//!
//! **Fallback:** none needed.
//!
//! **Without script:** results update per round trip and the arrow keys do not move into
//! the list (Tab does). With the enhancement script the form is submitted as you type and
//! ArrowDown/ArrowUp walk the input and the results. The combobox is its own swap root
//! (`id="lui-combobox-<name>"`), so only it is replaced; where the selection filters
//! something beside it, `.target("list")` names the caller's swap root to replace instead.
//!
//! ```rust
//! use loco_ui::prelude::*;
//! // The text is `?q=` and the selection `?sel=`, read from the request.
//! let ui = Ui::from_request("/langs", "q=ru&sel=Zig", "");
//! let m = ui.combobox("q", "/langs")
//!     .group("Systems", ["Rust", "Zig"])
//!     .options(["Ruby"])
//!     .multiple()
//!     .create("/langs/new")
//!     .label("Language")
//!     .placeholder("Type a language");
//! let html = m.render().into_string();
//! assert!(html.contains("<optgroup label=\"Systems\">"));
//! assert!(html.contains("name=\"sel\" value=\"Zig\""), "the selection rides along with the next search");
//! assert!(html.contains("href=\"/langs?q=ru&amp;sel=Zig&amp;sel=Rust\""), "a result adds itself");
//! assert!(html.contains("href=\"/langs?q=ru\" aria-label=\"Remove Zig\""), "a chip removes itself");
//! // The same in `lui!`:
//! let same = lui! { Combobox("q", "/langs") group=("Systems", ["Rust", "Zig"])
//!     options=(["Ruby"]) multiple create="/langs/new" label="Language"
//!     placeholder="Type a language"; };
//! assert_eq!(same.into_string(), html);
//! ```

use maud::{Markup, Render, html};

use crate::i18n::Text;
use crate::input::Input;
use crate::props::{Key, Prop, PropKind};
use crate::{Icon, Ui};

/// A search form sending `name` (the text) and `sel` (the selection) by GET, made by
/// [`Ui::combobox`]. Single choice, labelled "Search", unless told otherwise.
///
/// **Setters.** Values and items: `.options(..)`, `.group(..)`, `.results(..)`, `.create(..)`,
/// `.label(..)`, `.placeholder(..)`, `.keep(..)`, `.id(..)`, `.target(..)`; switches: `.multiple()`, `.disabled()`, `.readonly()`.
#[derive(Clone, Debug)]
pub struct Combobox<'a> {
    ui: &'a Ui,
    name: &'a str,
    action: &'a str,
    suggestions: Vec<(Option<&'a str>, Vec<&'a str>)>,
    results: Option<Vec<&'a str>>,
    multi: bool,
    create: Option<&'a str>,
    label: &'a str,
    placeholder: &'a str,
    keep: Vec<&'a str>,
    disabled: bool,
    readonly: bool,
    id: Option<&'a str>,
    target: Option<&'a str>,
}

impl Combobox<'_> {
    /// The keys it answers to, listed by [`crate::props()`] and shown on its docs page.
    pub const KEYS: &'static [Key] = &[
        Key::new(
            "Tab / Shift+Tab",
            "Moves between the search field, the Search button, the result links and the remove links.",
        ),
        Key::new(
            "ArrowDown / ArrowUp",
            "Opens the suggestion list under the field and moves through it.",
        ),
        Key::new(
            "Enter",
            "Fills in the highlighted suggestion, or searches for the typed text when none is highlighted.",
        ),
        Key::new("Escape", "Closes the suggestion list."),
        Key::new(
            "ArrowDown / ArrowUp",
            "Moves focus between the search field and the result links; with no results the arrows walk the suggestions as without the script.",
        )
        .script(),
    ];

    /// Every setter with its kind, arguments, default and the HTML attribute it sets; listed by
    /// [`crate::props()`] and kept in step with the setters by a test.
    pub const PROPS: &'static [Prop] = &[
        Prop::new(
            "options",
            PropKind::Value,
            "values: impl IntoIterator<Item = &'a str>",
        )
        .doc("Suggestions with no `<optgroup>`."),
        Prop::new(
            "group",
            PropKind::Value,
            "label: &'a str, values: impl IntoIterator<Item = &'a str>",
        )
        .doc("Suggestions under `<optgroup label>`."),
        Prop::new(
            "results",
            PropKind::Value,
            "results: impl IntoIterator<Item = &'a str>",
        )
        .doc("The server's own results for the query."),
        Prop::new("multiple", PropKind::Switch, "")
            .doc("Results add to the selection instead of replacing it."),
        Prop::new("create", PropKind::Value, "action: &'a str")
            .doc("A \"Create\" row posting to `action` when the query matches nothing."),
        Prop::new("label", PropKind::Value, "label: &'a str")
            .default("Search")
            .attr("aria-label")
            .doc("Accessible name of the input."),
        Prop::new("placeholder", PropKind::Value, "placeholder: &'a str")
            .default("Type to search…")
            .doc("Placeholder of the input."),
        Prop::new("keep", PropKind::Item, "name: &'a str")
            .doc("A query parameter of this page (`view`) carried, with the request's value, by the search form, every result and every chip's remove link."),
        Prop::new("disabled", PropKind::Switch, "")
            .attr("disabled")
            .doc("The box and its button disabled, the chips without remove links, no results."),
        Prop::new("readonly", PropKind::Switch, "")
            .doc("The box `readonly`, the chips without remove links, no results."),
        Prop::new("id", PropKind::Value, "id: &'a str")
            .attr("id")
            .doc("What its ids are built from instead of `name`, for two comboboxes with one name on a page."),
        Prop::new("target", PropKind::Value, "id: &'a str")
            .doc("The id of a swap root of the caller's that the script updates instead of the combobox alone (`data-lui-target`)."),
    ];
}

impl Ui {
    /// A combobox whose text is the query parameter `name` and whose selection is every
    /// `sel`, both read from this request; the form goes to `action`.
    pub fn combobox<'a>(&'a self, name: &'a str, action: &'a str) -> Combobox<'a> {
        Combobox {
            ui: self,
            name,
            action,
            suggestions: Vec::new(),
            results: None,
            multi: false,
            create: None,
            label: self.text(Text::Search),
            placeholder: self.text(Text::TypeToSearch),
            keep: Vec::new(),
            disabled: false,
            readonly: false,
            id: None,
            target: None,
        }
    }
}

impl<'a> Combobox<'a> {
    /// Suggestions with no `<optgroup>`.
    pub fn options(mut self, values: impl IntoIterator<Item = &'a str>) -> Self {
        self.suggestions.push((None, values.into_iter().collect()));
        self
    }

    /// Suggestions under `<optgroup label>`.
    pub fn group(mut self, label: &'a str, values: impl IntoIterator<Item = &'a str>) -> Self {
        self.suggestions
            .push((Some(label), values.into_iter().collect()));
        self
    }

    /// The server's own results for the query. Without this, the results are the
    /// suggestions containing the query, ignoring case.
    pub fn results(mut self, results: impl IntoIterator<Item = &'a str>) -> Self {
        self.results = Some(results.into_iter().collect());
        self
    }

    /// Results add to the selection instead of replacing it.
    pub fn multiple(mut self) -> Self {
        self.multi = true;
        self
    }

    /// A "Create" row posting to `action` when the query matches nothing; it receives the
    /// text as `name` and the selection as `sel`.
    pub fn create(mut self, action: &'a str) -> Self {
        self.create = Some(action);
        self
    }

    /// A query parameter of this page (`view`, a search of its own) carried, with the
    /// request's value, by the search form, every result and every chip's remove link, so
    /// picking a value keeps what else the page shows. Absent or empty, it is not carried.
    pub fn keep(mut self, name: &'a str) -> Self {
        self.keep.push(name);
        self
    }

    /// Accessible name of the input.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    /// Placeholder of the input.
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// Shown, not usable: the box and its Search button are `disabled`, the chips keep no
    /// remove link and no results are listed.
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }

    /// Shown and its text selectable, not changeable: the box is `readonly`, the Search
    /// button off, the chips keep no remove link and no results are listed.
    pub fn readonly(mut self) -> Self {
        self.readonly = true;
        self
    }

    /// What its ids are built from instead of `name` (`<id>-input`, `<id>-options`,
    /// `<id>-results` and the root's `lui-combobox-<id>`), for two comboboxes with one name
    /// on a page.
    pub fn id(mut self, id: &'a str) -> Self {
        self.id = Some(id);
        self
    }

    /// The id of a swap root of the caller's (`id` + `data-lui="swap"`) that the script
    /// updates instead of the combobox alone: a list beside it that the selection filters.
    /// The combobox is then not a swap root itself.
    pub fn target(mut self, id: &'a str) -> Self {
        self.target = Some(id.trim_start_matches('#'));
        self
    }
}

impl Render for Combobox<'_> {
    fn render(&self) -> Markup {
        let Combobox {
            ui,
            name,
            action,
            ref suggestions,
            ref results,
            multi,
            create,
            label,
            placeholder,
            ref keep,
            disabled,
            readonly,
            id,
            target,
        } = *self;
        let base = id.unwrap_or(name);
        let root_id = crate::enhance::swap_id("lui-combobox", base);
        let target = target.map(|t| format!("#{t}"));
        let still = disabled || readonly;
        let query = ui.param(name).unwrap_or("");
        let selected: Vec<&str> = ui.params("sel").collect();
        let needle = query.trim().to_lowercase();
        let results: Vec<&str> = match results {
            _ if still => Vec::new(),
            Some(r) => r.clone(),
            None if needle.is_empty() => Vec::new(),
            None => suggestions
                .iter()
                .flat_map(|(_, v)| v.iter().copied())
                .filter(|v| v.to_lowercase().contains(&needle))
                .collect(),
        };
        let list_id = format!("{base}-options");
        let results_id = format!("{base}-results");
        let input_id = format!("{base}-input");
        let kept: Vec<(&str, &str)> = (keep.iter())
            .filter_map(|&k| Some((k, ui.param(k).filter(|v| !v.is_empty())?)))
            .collect();
        let link = |typed: &str, chosen: &[&str]| {
            let chosen = chosen.iter().map(|&s| ("sel", s));
            crate::href(
                action,
                [(name, typed)]
                    .into_iter()
                    .chain(chosen)
                    .chain(kept.iter().copied()),
            )
        };
        let add = |v: &str| -> String {
            let mut chosen: Vec<&str> = if multi { selected.clone() } else { Vec::new() };
            chosen.push(v);
            link(query, &chosen)
        };
        let remove = |v: &str| -> String {
            let chosen: Vec<&str> = selected.iter().copied().filter(|s| *s != v).collect();
            link(query, &chosen)
        };
        let nothing = results.is_empty() && !query.is_empty() && !still;
        let field = (Input::search_box(name, label, query).id(&input_id))
            .list(&list_id)
            .aria_controls(&results_id)
            .placeholder(placeholder)
            .autocomplete("off")
            .class("lui-combobox-input");
        let field = match (disabled, readonly) {
            (true, _) => field.disabled(),
            (_, true) => field.readonly(),
            _ => field,
        };
        let search = ui.button(ui.text(Text::Search)).primary();
        let search = if still { search.disabled() } else { search };
        html! {
            search class="lui-combobox" id=(root_id) data-lui=[target.is_none().then_some("swap")]
                data-lui-target=[target.as_deref()] {
                form method="get" action=(action) {
                    @for (k, v) in &kept { input type="hidden" name=(k) value=(v); }
                    @if !selected.is_empty() {
                        ul class="lui-combobox-chips" aria-label=(ui.text(Text::Selected)) {
                            @for v in &selected {
                                li class="lui-combobox-chip" {
                                    (v)
                                    input type="hidden" name="sel" value=(v);
                                    @if !still {
                                        a href=(remove(v)) aria-label=(ui.fill(Text::RemoveValue, &[v])) { "\u{d7}" }
                                    }
                                }
                            }
                        }
                    }
                    (field)
                    datalist id=(list_id) {
                        @for (group, values) in suggestions {
                            @match group {
                                Some(l) => optgroup label=(l) { @for v in values { option value=(v) {} } },
                                None => { @for v in values { option value=(v) {} } },
                            }
                        }
                    }
                    (search)
                }
                div id=(results_id) class="lui-combobox-results" aria-live="polite" {
                    @if !results.is_empty() {
                        p class="lui-combobox-status" { (crate::palette::count(ui, results.len())) }
                        ul class="lui-combobox-list" aria-label=(ui.text(Text::Results)) {
                            @for r in &results {
                                @let picked = selected.contains(r);
                                li class=[picked.then_some("lui-combobox-chosen")] {
                                    @if picked { (Icon::Check) (r) span class="lui-combobox-picked" { (ui.text(Text::IsSelected)) } }
                                    @else { a href=(add(r)) { (r) } }
                                }
                            }
                        }
                    } @else if nothing {
                        div class="lui-combobox-list" {
                            p class="lui-combobox-status lui-combobox-empty" { (ui.text(Text::NoMatches)) }
                            @if let Some(to) = create {
                                form method="post" action=(to) class="lui-combobox-create" {
                                    @for v in &selected { input type="hidden" name="sel" value=(v); }
                                    input type="hidden" name="name" value=(query);
                                    (ui.button(ui.text(Text::Create)).ghost().body(html! { (Icon::Plus) (ui.fill(Text::CreateValue, &[&query])) }))
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
/// Styles for this component; included in [`crate::stylesheet`].
pub const CSS: &str = r#"
/* One row of chips, search box and button that wraps by itself. */
.lui-combobox form { display: flex; flex-wrap: wrap; gap: var(--lui-space-2); align-items: center; }
.lui-combobox-input { flex: 1; min-width: min(10rem, 100%); }
.lui-combobox-chips { display: contents; list-style: none; }
/* Picked values: soft badges with a remove link, the look of the tag input's chips. */
.lui-combobox-chip {
  display: inline-flex; align-items: center; gap: 0.25rem; max-width: 100%; padding-block: 0.125rem; padding-inline: 0.5rem 0.25rem;
  border-radius: var(--lui-radius-sm); background: var(--lui-brand-3); color: var(--lui-brand-11);
  font-size: var(--lui-text-1); line-height: var(--lui-leading-1); font-weight: 500; overflow-wrap: anywhere;
}
.lui-combobox-chip a { color: inherit; text-decoration: none; padding: 0 0.25rem; border-radius: var(--lui-radius-sm); }
.lui-combobox-chip a:hover { background: var(--lui-brand-5); }
@media (pointer: coarse) {
  .lui-combobox-chip a { display: inline-grid; place-items: center; min-width: var(--lui-hit); min-height: var(--lui-hit); }
}
/* Results take the Select picker's look (Radix Themes Select content): a raised panel of
   2rem rows, a check in the left gutter on the picked one, the primary colour on hover and
   focus, and an empty row when nothing matches. */
.lui-combobox-results { margin: var(--lui-space-2) 0 var(--lui-space-4); }
.lui-combobox-status { margin: 0 0 var(--lui-space-2); font-size: var(--lui-text-2); color: var(--lui-muted); }
.lui-combobox-list {
  list-style: none; margin: 0; padding: var(--lui-space-1); background: var(--lui-popover);
  border: 1px solid var(--lui-line); border-radius: var(--lui-radius); box-shadow: var(--lui-shadow-md), var(--lui-highlight);
}
.lui-combobox-list > li { max-width: none; font-size: var(--lui-text-2); }
.lui-combobox-list a, .lui-combobox-list > .lui-combobox-chosen {
  display: flex; align-items: center; gap: var(--lui-space-2); min-height: 2rem; box-sizing: border-box;
  padding: 0 0.75rem 0 1.5rem; border-radius: var(--lui-radius-sm); text-decoration: none; color: inherit;
}
.lui-combobox-list a:hover, .lui-combobox-list a:focus-visible { background: var(--lui-primary); color: var(--lui-on-primary); outline: none; }
.lui-combobox-list > .lui-combobox-chosen { position: relative; }
.lui-combobox-chosen > .lui-icon { position: absolute; inset-inline-start: 0.375rem; width: 0.875rem; height: 0.875rem; }
.lui-combobox-picked { margin-inline-start: auto; color: var(--lui-muted); font-size: var(--lui-text-1); }
.lui-combobox-empty { margin: 0; padding: var(--lui-space-4) 0; text-align: center; }
.lui-combobox-create { display: flex; justify-content: center; padding-bottom: var(--lui-space-1); }
@media (pointer: coarse) { .lui-combobox-list a, .lui-combobox-list > .lui-combobox-chosen { min-height: var(--lui-hit); } }
"#;

#[cfg(test)]
mod tests {
    use crate::Ui;
    use maud::Render;

    #[test]
    fn it_is_its_own_swap_root_unless_it_names_the_callers() {
        let ui = Ui::from_request("/langs", "q=ru&sel=Zig", "");
        let own = ui.combobox("q", "/langs").render().into_string();
        assert!(
            own.contains(r#"<search class="lui-combobox" id="lui-combobox-q" data-lui="swap">"#),
            "{own}"
        );
        assert!(
            own.contains(r#"<li class="lui-combobox-chip">"#) && !own.contains("lui-tag-input"),
            "its chips carry its own class only: {own}"
        );
        let named = (ui.combobox("q", "/langs").id("lang").target("list"))
            .render()
            .into_string();
        assert!(
            named.contains(
                r##"<search class="lui-combobox" id="lui-combobox-lang" data-lui-target="#list">"##
            ),
            "{named}"
        );
        assert!(!named.contains(r#"data-lui="swap""#), "one root, not two");
        for id in ["lang-input", "lang-options", "lang-results"] {
            assert!(named.contains(&format!(r#"id="{id}""#)), "no {id}: {named}");
        }
    }

    #[test]
    fn its_css_stands_alone_in_a_subset() {
        let css = crate::stylesheet_for(&[crate::Component::Combobox]);
        assert!(
            css.contains(".lui-combobox-chip"),
            "the chips are styled without TagInput"
        );
    }

    #[test]
    fn keep_carries_a_parameter_through_the_form_and_every_link() {
        let ui = Ui::from_request("/notes", "tag=ru&sel=go&view=list&q=late%20fee&page=2", "");
        let html = (ui.combobox("tag", "/notes").options(["rust"]).multiple())
            .keep("view")
            .keep("q")
            .keep("missing")
            .render()
            .into_string();
        assert!(
            html.contains(r#"<input type="hidden" name="view" value="list">"#),
            "{html}"
        );
        assert!(
            html.contains(r#"<input type="hidden" name="q" value="late fee">"#),
            "{html}"
        );
        let add = "/notes?tag=ru&amp;sel=go&amp;sel=rust&amp;view=list&amp;q=late%20fee";
        let remove = "/notes?tag=ru&amp;view=list&amp;q=late%20fee";
        assert!(html.contains(add) && html.contains(remove), "{html}");
        assert!(
            !html.contains("page") && !html.contains("missing"),
            "{html}"
        );
    }
}
