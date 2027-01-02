//! What a static host cannot do, switched off in the snapshot (M56). GitHub Pages answers a
//! POST with 405, ignores a query string and has none of the routes that are not pages, so
//! the exported demo was full of buttons that led to an error page or back to where they
//! started. [`disable`] goes over an exported page once:
//!
//! - every form but a `method="dialog"` one loses its `action` and becomes `method="dialog"`
//!   (outside a `<dialog>` that submits nothing), and its submit buttons are `disabled`;
//! - every link `snapshot::rewrite` marked with [`DEAD`] becomes a disabled link without `href`;
//! - each form, and each `nav`, table or list holding such links, gets one tag saying why;
//!   the controls carry the same words as a `title`.
//!
//! The pages are Maud output, so a tag never holds a raw `>` and a plain scan is enough; only
//! `<style>` is skipped whole.

use loco_ui::prelude::*;
use std::collections::HashSet;

/// What `snapshot::rewrite` leaves in place of `href` on a link that cannot work.
pub const DEAD: &str = "data-static-dead";

/// The class of the tag (the test looks for it).
pub const TAG: &str = "lui-static-tag";

/// The rules for the tag and the disabled links, added to the exported page only.
pub const CSS: &str = r#"<style>
.lui-static-tag { display: inline-flex; align-self: center; justify-self: start; inline-size: fit-content; margin: var(--lui-space-1); vertical-align: middle; white-space: nowrap; }
a[aria-disabled="true"] { opacity: 0.55; cursor: not-allowed; text-decoration: none; }
.lui-static-note { margin-block-end: var(--lui-space-4); color: var(--lui-muted); font-size: 0.875rem; }
.lui-static-note > summary { inline-size: fit-content; cursor: pointer; }
.lui-static-note > p { max-inline-size: 65ch; margin-block: var(--lui-space-2) 0; }
.lui-home .lui-static-note { margin-block: var(--lui-space-6) var(--lui-space-3); }
@media (pointer: coarse) { .lui-static-note > summary { min-block-size: 44px; align-content: center; } }
</style>"#;

/// An open element the scan keeps track of.
struct Group {
    name: &'static str,
    /// A form that cannot be sent.
    dead: bool,
    /// Whether its closing tag gets the tag.
    tag: bool,
}

/// How many bytes of HTML one tag covers: about a toolbar or a pager with its icons.
const NEAR: usize = 1500;

/// The elements a dead link's tag is put after, once for all the links inside.
const GROUPS: [&str; 4] = ["nav", "table", "ul", "ol"];

/// `html` with everything that needs the server disabled and tagged with `text`.
pub fn disable(html: &str, text: &str) -> String {
    let badge = html! { span class=(TAG) { (Ui::default().badge(text).outline()) } }.into_string();
    let off = format!(r#" disabled title="{text}""#);
    let link = format!(r#"role="link" aria-disabled="true" title="{text}""#);
    let mut out = String::with_capacity(html.len() + 4096);
    let mut stack: Vec<Group> = Vec::new();
    let mut seen = HashSet::new();
    let mut lone = false;
    // Where the last tag went: a control this close to it (the next button of a toolbar, a
    // pager under its table) is covered by that one and its own tooltip.
    let mut last: Option<usize> = None;
    let mut mark = |out: &mut String| {
        if last.is_none_or(|at| out.len() - at > NEAR) {
            out.push_str(&badge);
            last = Some(out.len());
        }
    };
    let mut rest = html;
    while let Some(i) = rest.find('<') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(end) = rest.find('>') else { break };
        let tag = &rest[..=end];
        rest = &rest[end + 1..];
        let closing = tag.starts_with("</");
        let name: String = tag[if closing { 2 } else { 1 }..]
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect();
        let in_dead_form = stack.iter().any(|g| g.dead);
        match (name.as_str(), closing) {
            ("style", false) => {
                let close = rest.find("</style>").map_or(rest.len(), |j| j + 8);
                out.push_str(tag);
                out.push_str(&rest[..close]);
                rest = &rest[close..];
            }
            ("form", false) if tag.contains(r#"method="dialog""#) => {
                stack.push(Group {
                    name: "form",
                    dead: false,
                    tag: false,
                });
                out.push_str(tag);
            }
            ("form", false) => {
                // The same form again (a row's move buttons, a table's bulk actions) is not
                // tagged twice.
                let action = attr(tag, "action").unwrap_or("");
                let route = action.split('?').next().unwrap_or(action);
                let first = seen.insert(format!("{route} {}", attr(tag, "class").unwrap_or("")));
                let tag = without(&without(tag, "action"), "method");
                out.push_str(&tag.replacen("<form", r#"<form method="dialog""#, 1));
                stack.push(Group {
                    name: "form",
                    dead: true,
                    tag: first,
                });
            }
            ("button" | "input", false) => {
                let outside = tag.contains(" form=\"") || tag.contains(" formaction=\"");
                let submits = if name == "input" {
                    tag.contains(r#"type="submit""#) || tag.contains(r#"type="image""#)
                } else {
                    ![
                        "type=\"button\"",
                        "type=\"reset\"",
                        "popovertarget=",
                        "commandfor=",
                    ]
                    .iter()
                    .any(|a| tag.contains(a))
                };
                if (in_dead_form || outside) && submits && !tag.contains(" disabled") {
                    let tag = without(&without(tag, "formaction"), "formmethod");
                    let at = 1 + name.len();
                    out.push_str(&tag[..at]);
                    out.push_str(&off);
                    out.push_str(&tag[at..]);
                } else {
                    out.push_str(tag);
                }
            }
            // `rel="prev"` and `rel="next"` name pages only the server has.
            ("link", false) if tag.contains("href=\"/") => {}
            ("a", false) if tag.contains(DEAD) => {
                out.push_str(&tag.replacen(DEAD, &link, 1));
                if !in_dead_form {
                    let nav = stack.iter().position(|g| g.name == "nav");
                    let group = nav.or_else(|| stack.iter().rposition(|g| g.name != "form"));
                    match group {
                        Some(g) => stack[g].tag = true,
                        // An icon button on its own sits in a tight row (the calendar's
                        // month arrows): the tooltip says it.
                        None => lone = !tag.contains("lui-button-icon"),
                    }
                }
            }
            ("a", true) => {
                out.push_str(tag);
                if std::mem::take(&mut lone) {
                    mark(&mut out);
                }
            }
            (n, false) if GROUPS.contains(&n) => {
                let name = GROUPS.iter().find(|g| **g == n).copied().unwrap_or("nav");
                stack.push(Group {
                    name,
                    dead: false,
                    tag: false,
                });
                out.push_str(tag);
            }
            (n, true) if n == "form" || GROUPS.contains(&n) => {
                let group = stack
                    .iter()
                    .rposition(|g| g.name == n)
                    .map(|at| stack.split_off(at).swap_remove(0));
                let tagged = group.is_some_and(|g| g.tag);
                // Inside a form or a nav, where its layout puts the last item; after a
                // list or a table, which take no other child.
                let inside = matches!(n, "form" | "nav");
                if tagged && inside {
                    mark(&mut out);
                }
                out.push_str(tag);
                if tagged && !inside {
                    mark(&mut out);
                }
            }
            _ => out.push_str(tag),
        }
    }
    out.push_str(rest);
    out
}

/// The value of ` name="…"` in an opening tag.
fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let open = format!(" {name}=\"");
    let start = tag.find(&open)? + open.len();
    let end = tag[start..].find('"')?;
    Some(&tag[start..start + end])
}

/// The opening tag without its ` name="…"`.
fn without(tag: &str, name: &str) -> String {
    let open = format!(" {name}=\"");
    let Some(start) = tag.find(&open) else {
        return tag.to_string();
    };
    let end = tag[start + open.len()..]
        .find('"')
        .map_or(tag.len(), |j| start + open.len() + j + 1);
    format!("{}{}", &tag[..start], &tag[end..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_form_is_switched_off_and_tagged_once() {
        let html = r#"<form method="post" action="/x" class="f"><input name="q"><button class="lui-button">Save</button><button type="button" popovertarget="m">More</button></form><form method="post" action="/x" class="f"><button>Save</button></form>"#;
        let out = disable(html, "Needs the server");
        assert!(out.starts_with(r#"<form method="dialog" class="f"><input name="q"><button disabled title="Needs the server" class="lui-button">Save</button><button type="button" popovertarget="m">More</button><span class="lui-static-tag">"#), "{out}");
        assert_eq!(out.matches(TAG).count(), 1, "{out}");
        assert_eq!(out.matches(" disabled").count(), 2, "{out}");
        assert!(!out.contains("action="));
    }

    #[test]
    fn a_dialog_form_still_closes_its_dialog() {
        let html = r#"<dialog><form method="dialog"><button>Close</button></form></dialog>"#;
        assert_eq!(disable(html, "x"), html);
    }

    #[test]
    fn dead_links_share_one_tag_per_group() {
        let far = "<p>text</p>".repeat(200);
        let html = format!(
            r#"<nav><ul><li><a {DEAD} class="p">1</a></li><li><a {DEAD}>2</a></li></ul></nav>{far}<p><a {DEAD}>csv</a> <a {DEAD}>json</a> and <a href="a.html">a</a></p>"#
        );
        let out = disable(&html, "Off");
        assert!(
            out.contains(r#"<a role="link" aria-disabled="true" title="Off" class="p">1</a>"#),
            "{out}"
        );
        assert!(
            out.contains("</ul><span class=\"lui-static-tag\">"),
            "{out}"
        );
        // The second link beside the first is covered by its tag.
        assert!(
            out.contains("csv</a><span class=\"lui-static-tag\">"),
            "{out}"
        );
        assert_eq!(out.matches(TAG).count(), 2, "{out}");
        assert!(out.ends_with(r#"<a href="a.html">a</a></p>"#));
    }
}
