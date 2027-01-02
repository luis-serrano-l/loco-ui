//! The landing page, `/`: what the library is, the claim proved on the page itself (a live
//! component beside the code that drew it, with a switch that serves the page without the
//! script), where to start, and what is in it. The gallery of every component is
//! `/components` (`site::index`).

use crate::site::{COMPONENTS, LAYERS, frame, preview, toolbar};
use loco_ui::prelude::*;
use maud::PreEscaped;

const REPO: &str = "https://github.com/luis-serrano-l/loco-ui";

/// What one tab of the example holds: the lines to run or paste, and the way to the guide.
struct Guide {
    id: &'static str,
    what: &'static str,
    lines: &'static str,
    href: &'static str,
    label: &'static str,
}

const AXUM: Guide = Guide {
    id: "home-axum",
    what: "Add two dependencies. A handler takes a Ui and returns a Page.",
    lines: "# Cargo.toml\n[dependencies]\nmaud = \"0.27\"\n\n[dependencies.loco-ui]\ngit = \"https://github.com/luis-serrano-l/loco-ui\"\nfeatures = [\"axum\"]",
    href: "/start/axum",
    label: "The Axum guide",
};
const LOCO: Guide = Guide {
    id: "home-loco",
    what: "One command sets the app up. The generator then writes Maud views.",
    lines: "cargo install loco-ui --features cli \\\n  --bin cargo-lui \\\n  --git https://github.com/luis-serrano-l/loco-ui\ncargo lui install",
    href: "/start/loco",
    label: "The Loco guide",
};
const ANY: Guide = Guide {
    id: "home-any",
    what: "Plain functions over strings: the request goes in, HTML comes out.",
    lines: "# Cargo.toml\n[dependencies]\nmaud = \"0.27\"\n\n[dependencies.loco-ui]\ngit = \"https://github.com/luis-serrano-l/loco-ui\"",
    href: "/start/any-server",
    label: "The guide for any server",
};

fn guide(ui: &Ui, g: &Guide) -> Markup {
    let token = if g.lines.starts_with('#') {
        "toml"
    } else {
        "sh"
    };
    html! {
        p { (g.what) }
        div class="lui-doc-code" {
            div { pre id=(g.id) tabindex="0" aria-label="Install" { code { (crate::code::highlight_as(g.lines, token)) } } }
            (crate::code::copy_button(ui, g.id))
        }
        p { a href=(g.href) { (g.label) } }
    }
}

/// The hero's live component: pick a server, get its first step. It is the page's own
/// example, so the code beside it is the code that drew it.
fn start(ui: &Ui) -> Markup {
    lui! {
        // code: /
        Tabs("server") underline {
            tab "Axum" { (guide(ui, &AXUM)) }
            tab "Loco" { (guide(ui, &LOCO)) }
            tab "Any server" { (guide(ui, &ANY)) }
        }
        // end code
    }
}

/// The tabs' links as this page needs them. A tab link is a page load without the script
/// (and in the static export), which would start again at the top: each gets the
/// section's fragment, so the new page opens where the reader was. It carries the tabs'
/// own state only, so with the script off it must also keep the page that way.
fn tab_links(html: &str, script_off: bool) -> String {
    const HREF: &str = "href=\"/?tab.";
    let mut out = String::with_capacity(html.len() + 64);
    let mut rest = html;
    while let Some(i) = rest.find(HREF) {
        let end = rest[i + HREF.len()..]
            .find('"')
            .map_or(rest.len(), |j| i + HREF.len() + j);
        out.push_str(&rest[..i]);
        out.push_str(if script_off {
            "href=\"/?script=off&amp;tab."
        } else {
            HREF
        });
        out.push_str(&rest[i + HREF.len()..end]);
        out.push_str("#home-proof");
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// `draw`'s markup with its ids prefixed, so several previews share the page.
fn live(ui: &Ui, href: &str) -> Markup {
    let Some(draw) = preview(href) else {
        return html! {};
    };
    let prefix = format!("home-{}-", loco_ui::slug(href));
    PreEscaped(crate::ids::scope(&draw(ui).into_string(), &prefix, |_| {
        true
    }))
}

pub(crate) async fn landing(ui: Ui) -> Page {
    let (path, code) = crate::code::snippet("/");
    let script_off = ui.param("script") == Some("off");
    let count = |groups: &[&str]| {
        COMPONENTS
            .iter()
            .filter(|c| groups.contains(&c.group))
            .count()
    };
    let builders = loco_ui::props().len();
    let script_kb = loco_ui::enhance::served().len().div_ceil(1024);
    let content = html! {
        div class="lui-home" {
            section class="lui-home-hero" {
                h1 { span { "Interactive pages from your Rust server." } " " span { "No JavaScript required." } }
                p class="lui-home-lede" {
                    "loco-ui is a component library for Axum and Maud. A component is a function that returns HTML. "
                    "The browser's own dialog, popover and form features do the interaction, so every page works with script turned off."
                }
                div class="lui-home-actions" {
                    (ui.link_button("Get started", "/start").primary().large())
                    (ui.link_button("See the components", "/components").large())
                    a href=(REPO) { "Source on GitHub" }
                }
            }

            section class="lui-home-proof" aria-labelledby="home-proof" {
                header {
                    h2 id="home-proof" { "This is a component, and this is all of its code" }
                    nav class="lui-home-script" aria-label="Script" {
                        span { "This page's script" }
                        a href={ (ui.link_without("script")) "#home-proof" } aria-current=[(!script_off).then_some("true")] { "On" }
                        a href={ (ui.link_with("script", "off")) "#home-proof" } aria-current=[script_off.then_some("true")] { "Off" }
                    }
                }
                div class="lui-home-pair" {
                    figure class="lui-home-code" {
                        figcaption { (path) }
                        pre tabindex="0" aria-label=(path) { code { (crate::code::highlight(&code)) } }
                    }
                    div class="lui-home-live" {
                        (PreEscaped(tab_links(&start(&ui).into_string(), script_off)))
                    }
                }
                p class="lui-home-hint" {
                    @if script_off {
                        "The script is off: this page was served with " code { "script-src 'none'" } ". The tabs are links, so they still work, with a page load."
                    } @else {
                        "Switch the script off and use the tabs again. They are links, so they keep working; the script only saves the page load."
                    }
                }
            }

            section class="lui-home-claims" aria-labelledby="home-claims" {
                h2 id="home-claims" { "Things that usually need a script" }
                p class="lui-home-sub" { "Each one below is live. Try it, then try it with the script off." }
                ul {
                    li {
                        h3 { a href="/dialog" { "A dialog" } }
                        p { "Opens over the page, keeps focus inside and closes on Escape. " code { "<dialog>" } " and invoker commands do it." }
                        div class="lui-home-stage" { (live(&ui, "/dialog")) }
                    }
                    li {
                        h3 { a href="/popover" { "A menu" } }
                        p { "Opens beside its button and closes when you click away. That is the " code { "popover" } " attribute and anchor positioning." }
                        div class="lui-home-stage" { (live(&ui, "/popover")) }
                    }
                    li {
                        h3 { a href="/combobox" { "A field that suggests" } }
                        p { "Type and pick from a list. A " code { "<datalist>" } " does it; the server can narrow the list as you type." }
                        div class="lui-home-stage" { (live(&ui, "/combobox")) }
                    }
                    li class="lui-home-wide" {
                        h3 { a href="/table/minimal" { "A table that sorts, filters and pages" } }
                        p { "Every state is an address: sort it, copy the URL, send it to someone. The server does the work, so it is the same for ten rows or ten million." }
                        div class="lui-home-stage" { (live(&ui, "/table/minimal")) }
                    }
                }
            }

            section class="lui-home-how" aria-labelledby="home-how" {
                h2 id="home-how" { "How a page is answered" }
                ol {
                    li {
                        h3 { "The browser says what it supports" }
                        p { "A few CSS " code { "@supports" } " rules fetch one tiny image on the first visit. No script, no user-agent sniffing." }
                    }
                    li {
                        h3 { "The server sends one variant" }
                        p { "A " code { "<dialog>" } " where it exists, a " code { "<details>" } " where it does not. Never both, so the HTML stays small and readable." }
                    }
                    li {
                        h3 { "One optional script updates in place" }
                        p { (script_kb) " KB, the only script there is. It swaps the part of the page that changed. Block it and links and forms do the same job." }
                    }
                }
                p { a href="/docs/caps" { "How capabilities work" } " and " a href="/docs/browsers" { "which browsers are tested" } "." }
            }

            section class="lui-home-parts" aria-labelledby="home-parts" {
                h2 id="home-parts" { "What is in it" }
                p class="lui-home-sub" { (builders) " builders on " (COMPONENTS.len()) " pages, each with its code, its props and its keys." }
                dl {
                    @for (layer, blurb, groups) in LAYERS {
                        div {
                            dt { a href={ "/components#" (loco_ui::slug(layer)) } { (layer) } " " span { (count(groups)) } }
                            dd { (blurb) }
                        }
                    }
                }
                div class="lui-home-actions" {
                    (ui.link_button("See the components", "/components"))
                    a href="/examples" { "Two whole apps built with it" }
                    a href="/docs/audiences" { "Who it is for, and who it is not" }
                }
            }

            footer class="lui-home-foot" {
                p { "MIT licence. " a href=(REPO) { "GitHub" } ", " a href="/changelog" { "changelog" } ", " a href="/docs/stability" { "stability" } "." }
                (toolbar(&ui))
            }
        }
    };
    frame(&ui, "loco-ui", content).css(CSS)
}

/// The landing page's own styles. Narrow is the base; wider layouts come from the
/// container, as in the library.
const CSS: &str = r#"
/* As wide as 70rem, centred, by negative margins from <main> (52rem), as .lui-site does. */
.lui-home {
  width: min(70rem, calc(100vw - 2rem));
  margin-inline: calc((100% - min(70rem, calc(100vw - 2rem))) / 2);
  container: lui-home / inline-size;
}
/* The header lines up with the page's edge; its tagline goes, the headline says it. */
body:has(.lui-home) > .lui-site-header { max-width: calc(70rem + 2 * var(--lui-space-4)); }
body:has(.lui-home) > .lui-site-header > span { display: none; }
.lui-home > section { margin-block-end: var(--lui-space-8); padding-block-start: var(--lui-space-6); }
.lui-home h2 { margin: 0 0 var(--lui-space-2); font-size: 1.5rem; line-height: 2rem; letter-spacing: -0.015em; text-wrap: balance; }
.lui-home h3 { margin: 0 0 var(--lui-space-1); font-size: 1rem; line-height: 1.5rem; font-weight: 600; }
.lui-home h3 a { color: var(--lui-fg); text-decoration: none; }
.lui-home h3 a:hover { text-decoration: underline; text-underline-offset: 0.2em; }
.lui-home-sub { margin: 0 0 var(--lui-space-4); color: var(--lui-muted); max-width: 40rem; }

/* The hero: the headline carries the page, so it is the one large thing on it. */
.lui-home-hero { padding-block: var(--lui-space-6) var(--lui-space-2); }
.lui-home-hero h1 {
  margin: 0 0 var(--lui-space-4);
  font-size: clamp(2.125rem, 1.2rem + 4.2cqi, 4.25rem); line-height: 1.04;
  font-weight: 700; letter-spacing: -0.04em;
}
/* One sentence a line, so the claim never breaks in the middle of "No JavaScript". */
.lui-home-hero h1 span { display: block; max-width: 20ch; text-wrap: balance; }
.lui-home-lede { margin: 0 0 var(--lui-space-6); max-width: 38rem; font-size: 1.1875rem; line-height: 1.75rem; color: var(--lui-muted); }
.lui-home-actions { display: flex; flex-wrap: wrap; align-items: center; gap: var(--lui-space-3) var(--lui-space-4); }
.lui-home-actions > a:not(.lui-button) { color: var(--lui-fg); text-underline-offset: 0.2em; }

/* The proof: the code and what it draws, one frame, one rule between them. */
.lui-home-proof > header { display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: var(--lui-space-2) var(--lui-space-4); margin-block-end: var(--lui-space-3); }
.lui-home-proof > header h2 { margin: 0; scroll-margin-block-start: var(--lui-space-5); }
.lui-home-script { display: flex; align-items: baseline; gap: var(--lui-space-3); font-size: 0.875rem; }
.lui-home-script span { color: var(--lui-muted); }
.lui-home-script a { color: var(--lui-muted); text-decoration: none; font-weight: 500; }
.lui-home-script a[aria-current] { color: var(--lui-fg); text-decoration: underline; text-decoration-thickness: 2px; text-underline-offset: 0.3em; }
.lui-home-pair { display: grid; border: 1px solid var(--lui-line); border-radius: var(--lui-radius-lg); background: var(--lui-card); box-shadow: var(--lui-shadow-sm); overflow: hidden; }
.lui-home-code { margin: 0; min-width: 0; background: var(--lui-surface); border-block-end: 1px solid var(--lui-line); }
.lui-home-code figcaption { padding: var(--lui-space-2) var(--lui-space-4); border-block-end: 1px solid var(--lui-line); color: var(--lui-muted); font-family: var(--lui-font-mono); font-size: 0.75rem; }
.lui-home-code pre { margin: 0; padding: var(--lui-space-4); overflow-x: auto; line-height: 1.65; tab-size: 4; scrollbar-color: var(--lui-line) transparent; }
.lui-home-code pre code { background: none; border: 0; padding: 0; font-size: 0.8125rem; color: var(--lui-fg); }
.lui-home-live { min-width: 0; padding: var(--lui-space-4); }
.lui-home-live .lui-doc-code { margin-block: var(--lui-space-3); }
.lui-home-live p { margin: var(--lui-space-3) 0 0; }
.lui-home-hint { margin: var(--lui-space-3) 0 0; color: var(--lui-muted); font-size: 0.875rem; max-width: 44rem; }

/* The claims: no boxes around the text, only around the live thing. */
.lui-home-claims > ul { list-style: none; margin: 0; padding: 0; display: grid; gap: var(--lui-space-6); }
.lui-home-claims > ul > li { display: grid; grid-template-rows: auto auto 1fr; align-items: start; min-width: 0; max-width: none; }
.lui-home-claims > ul > li > p { margin: 0 0 var(--lui-space-3); color: var(--lui-muted); font-size: 0.9375rem; }
.lui-home-stage { min-width: 0; padding: var(--lui-space-4); border: 1px solid var(--lui-line); border-radius: var(--lui-radius); background: var(--lui-card); }
.lui-home-stage > :last-child { margin-bottom: 0; }

/* The three steps are a sequence, so they are numbered. */
.lui-home-how ol { list-style: none; counter-reset: lui-home-step; margin: var(--lui-space-4) 0; padding: 0; display: grid; gap: var(--lui-space-4); }
.lui-home-how li { counter-increment: lui-home-step; max-width: none; padding-block-start: var(--lui-space-3); border-block-start: 2px solid var(--lui-fg); }
.lui-home-how li::before { content: counter(lui-home-step); display: block; margin-block-end: var(--lui-space-2); font-size: 0.875rem; font-weight: 600; font-variant-numeric: tabular-nums; color: var(--lui-muted); }
.lui-home-how li p { margin: 0; color: var(--lui-muted); font-size: 0.9375rem; }

.lui-home-parts dl { margin: 0 0 var(--lui-space-6); display: grid; gap: 0; border-block-start: 1px solid var(--lui-line); }
.lui-home-parts dl > div { display: grid; gap: 0 var(--lui-space-4); padding-block: var(--lui-space-3); border-block-end: 1px solid var(--lui-line); }
.lui-home-parts dt { font-weight: 600; }
.lui-home-parts dt a { color: var(--lui-fg); text-decoration: none; }
.lui-home-parts dt a:hover { text-decoration: underline; text-underline-offset: 0.2em; }
.lui-home-parts dt span { color: var(--lui-muted); font-weight: 400; font-variant-numeric: tabular-nums; }
.lui-home-parts dd { margin: 0; color: var(--lui-muted); }

.lui-home-foot { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: var(--lui-space-3) var(--lui-space-4); padding-block: var(--lui-space-4) var(--lui-space-8); border-block-start: 1px solid var(--lui-line); color: var(--lui-muted); font-size: 0.875rem; }
.lui-home-foot p { margin: 0; }

@media (pointer: coarse) {
  .lui-home-script a, .lui-home-actions > a, .lui-home h3 a, .lui-home-parts dt a, .lui-home-foot a, .lui-home-how > p a, .lui-home-live p a { display: inline-flex; align-items: center; min-height: 44px; }
}
@container lui-home (width >= 30rem) {
  .lui-home-parts dl > div { grid-template-columns: 12rem minmax(0, 1fr); align-items: baseline; }
}
@container lui-home (width >= 48rem) {
  .lui-home-pair { grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); }
  .lui-home-code { border-block-end: 0; border-inline-end: 1px solid var(--lui-line); }
  .lui-home-claims > ul { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .lui-home-claims > ul > li.lui-home-wide { grid-column: 1 / -1; }
  .lui-home-how ol { grid-template-columns: repeat(3, minmax(0, 1fr)); gap: var(--lui-space-6); }
}
"#;
