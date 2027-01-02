//! The static snapshot for GitHub Pages: every GET page in [`PATHS`] rendered to a file, with
//! the enhancement script taken out, links rewritten to relative `.html` files and a banner
//! saying what needs the real server. `cargo run -p demo -- snapshot <dir>` (or
//! `scripts/snapshot.sh`) writes it; `<dialog>`, `popover`, `<details>` and tooltips keep
//! working there because they never needed the server.
//!
//! Each page is rendered twice, as a browser with every capability and as one with none. The
//! modern render is `<name>.html`; where the baseline render differs it is written beside it
//! as `<name>.baseline.html`, and the banner links the two.
//!
//! The whole set is exported again in Spanish under `es/`. The language buttons post to
//! `/lang` on the server; here each is a link to the same page in the other set.

use crate::{PATHS, router};
use axum::{body::Body, http::Request};
use loco_ui::caps::Cap;
use loco_ui::prelude::*;
use tower::ServiceExt;

/// The text every exported page carries (the test looks for it).
pub const BANNER: &str = "Static snapshot";

/// One exported file: its name under the output directory and its HTML (or text, for the
/// `llms` files).
pub struct File {
    pub name: String,
    pub html: String,
}

/// The languages of the snapshot: the tag, the button's text and the directory its pages
/// are written under. English is the root; the demo's other language sits beside it.
const LANGUAGES: [(&str, &str, &str); 2] = [("en", "English", ""), ("es", "Español", "es/")];

/// Every page of the snapshot: for each language, modern variants in [`PATHS`] order with a
/// baseline beside each one that differs; then `llms.txt`, `llms-full.txt` and each
/// component's `.md` ([`crate::llms::files`]).
pub async fn pages() -> Vec<File> {
    let modern = Cap::ALL
        .map(|c| format!("lui-cap-{}=1", c.name()))
        .join("; ");
    let names = names();
    let mut files = Vec::new();
    for (tag, _, dir) in LANGUAGES {
        let lang = format!("{}={tag}", loco_ui::i18n::LANG_COOKIE);
        for (path, name) in PATHS.iter().zip(&names) {
            let rich = render(path, &format!("{lang}; {modern}")).await;
            let plain = render(path, &lang).await;
            let baseline = (plain != rich).then(|| format!("{name}.baseline"));
            let other = baseline.as_deref();
            files.push(File {
                name: format!("{dir}{name}.html"),
                html: finish(&rich, &names, other, false, (tag, name)),
            });
            if let Some(b) = other {
                files.push(File {
                    name: format!("{dir}{b}.html"),
                    html: finish(&plain, &names, Some(name), true, (tag, name)),
                });
            }
        }
    }
    // The AI-readable docs beside the pages, at the paths the server answers them on.
    for (path, text) in crate::llms::files() {
        let name = path
            .strip_prefix("components/")
            .unwrap_or(&path)
            .to_string();
        files.push(File { name, html: text });
    }
    files
}

/// The file name (without `.html`) for each entry of [`PATHS`]: `/` is `index`, `/app/signin`
/// is `app-signin`, and a route that appears again with another query gets `-2`, `-3`.
pub fn names() -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for path in PATHS {
        let route = route(path);
        let base = match route.trim_matches('/') {
            "" => "index".to_string(),
            r => r.replace('/', "-"),
        };
        let seen = PATHS
            .iter()
            .take_while(|p| **p != path)
            .filter(|p| self::route(p) == route)
            .count();
        names.push(if seen == 0 {
            base
        } else {
            format!("{base}-{}", seen + 1)
        });
    }
    names
}

fn route(path: &str) -> &str {
    path.split(['?', '#']).next().unwrap_or(path)
}

async fn render(path: &str, cookie: &str) -> String {
    let request = Request::get(path)
        .header("cookie", cookie)
        .body(Body::empty())
        .unwrap();
    let response = router().oneshot(request).await.unwrap();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let html = String::from_utf8(body.to_vec()).unwrap();
    // The capability beacons ask `/lui/caps` for a cookie; a static host has neither.
    let beacons = r#"<div class="lui-caps" aria-hidden="true">"#;
    match html.find(beacons) {
        Some(i) => {
            let end = i + html[i..].find("</div>").map_or(0, |j| j + "</div>".len());
            format!("{}{}", &html[..i], &html[end..])
        }
        None => html,
    }
}

/// Drop the script, rewrite `href`/`action`, turn the language buttons into links and put
/// the banner at the top of `<main>`. `page` is the page's language tag and file name.
fn finish(
    html: &str,
    names: &[String],
    other: Option<&str>,
    baseline: bool,
    page: (&str, &str),
) -> String {
    let up = LANGUAGES
        .iter()
        .find(|(tag, ..)| *tag == page.0)
        .map_or("", |(_, _, dir)| if dir.is_empty() { "" } else { "../" });
    let html = html.replace(&loco_ui::enhance::script_tag().into_string(), "");
    let html = rewrite(&html, "href=\"", names, up);
    let html = rewrite(&html, "action=\"", names, up);
    let html = rewrite(&html, "src=\"", names, up);
    let html = languages(&html, page, up);
    let html = crate::offline::disable(&html, needs_server(page.0));
    let html = html.replacen("</head>", &format!("{}</head>", crate::offline::CSS), 1);
    // The landing page keeps its headline first: the note goes above its footer. Every
    // other page has it at the top of `<main>`, before the buttons it explains.
    let at = html
        .find("<footer class=\"lui-home-foot\"")
        .or_else(|| {
            html.find("<main")
                .or_else(|| html.find("<body"))
                .and_then(|i| html[i..].find('>').map(|j| i + j + 1))
        })
        .unwrap_or(0);
    format!(
        "{}{}{}",
        &html[..at],
        banner(other, baseline).into_string(),
        &html[at..]
    )
}

/// Point every root-relative URL that names an exported page (or a gallery shot) at its file: the exact path and
/// query if [`PATHS`] has it, else the export of that route when the link has no query. A
/// link to anything else (`/table.csv`, a sort, a page number) is marked for
/// [`crate::offline::disable`] to switch off.
fn rewrite(html: &str, attr: &str, names: &[String], up: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(i) = rest.find(attr) {
        let start = i + attr.len();
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let end = rest.find('"').unwrap_or(rest.len());
        let url = &rest[..end];
        let link = out.rfind('<').is_some_and(|i| out[i..].starts_with("<a "));
        match target(url, names, up) {
            Target::Page(file) => out.push_str(&file),
            // A link that cannot work loses its `href`; `offline::disable` does the rest.
            Target::Dead if link => {
                out.truncate(out.len() - attr.len());
                out.push_str(crate::offline::DEAD);
                rest = &rest[(end + 1).min(rest.len())..];
                continue;
            }
            // A form's `action` goes with the form; anything else is for the test to find.
            Target::Dead | Target::Elsewhere => out.push_str(url),
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// Where a URL of the served demo leads in the snapshot.
enum Target {
    /// Not the demo's: another site, a fragment, a relative file.
    Elsewhere,
    /// An exported file.
    Page(String),
    /// A route that is not exported, or an exported page asked with a query no export has
    /// (a sort, a page number, a stage toggle): a static host would answer 404 or the page
    /// unchanged.
    Dead,
}

/// `up` is the way from the page's directory to the snapshot's root (`../` under `es/`):
/// pages link to their own language's files, the shots are shared.
fn target(url: &str, names: &[String], up: &str) -> Target {
    if !url.starts_with('/') || url.starts_with("//") {
        return Target::Elsewhere;
    }
    // The gallery's shots, written beside the pages by `crate::examples::images`.
    if url.starts_with("/examples/") && url.ends_with(".png") {
        return Target::Page(format!("{up}{}", &url[1..]));
    }
    let url = url.replace("&amp;", "&");
    let (without_fragment, fragment) = match url.split_once('#') {
        Some((path, fragment)) => (path, format!("#{fragment}")),
        None => (url.as_str(), String::new()),
    };
    let exact = PATHS.iter().position(|p| *p == without_fragment);
    // A link to the bare route of a page exported with a query (`/button` for
    // `/button?loading=1`) shows that page.
    let bare = || {
        (!without_fragment.contains('?'))
            .then(|| PATHS.iter().position(|p| route(p) == without_fragment))
            .flatten()
    };
    match exact.or_else(bare) {
        Some(index) => Target::Page(format!("{}.html{fragment}", names[index])),
        None => Target::Dead,
    }
}

/// The words on the tag and in the tooltips of what is switched off.
fn needs_server(language: &str) -> &'static str {
    match language {
        "es" => "Necesita el servidor",
        _ => "Needs the server",
    }
}

/// The language form (`site::header`) as links: each language's copy of this page, the
/// current one marked. A static host cannot keep the `lui-lang` cookie the form sets.
fn languages(html: &str, (current, name): (&str, &str), up: &str) -> String {
    let open = r#"<form method="post" action="/lang" class="lui-lang">"#;
    let Some(start) = html.find(open) else {
        return html.to_string();
    };
    let Some(end) = html[start..]
        .find("</form>")
        .map(|i| start + i + "</form>".len())
    else {
        return html.to_string();
    };
    let ui = Ui::default();
    let links = html! {
        div class="lui-lang" {
            @for (tag, text, dir) in LANGUAGES {
                @let href = format!("{up}{dir}{name}.html");
                @if tag == current { (ui.link_button(text, &href).small().soft().current(true)) }
                @else { (ui.link_button(text, &href).small().ghost()) }
            }
        }
    };
    format!("{}{}{}", &html[..start], links.into_string(), &html[end..])
}

fn banner(other: Option<&str>, baseline: bool) -> Markup {
    // One quiet line that opens, not an alert: it is a note about the host, not a warning
    // about the page.
    html! {
        details class="lui-static-note" {
            summary { (BANNER) ": buttons that need the server are switched off here" }
            p { "Forms, cookies, sorting and paging need the real server, so their buttons are switched off here and marked. Clone the repository and run "
                code { "cargo run -p demo" } " to use them. Dialogs, popovers, disclosures and tooltips work here." }
            @if let Some(other) = other {
                p { a href={ (other) ".html" } {
                    @if baseline { "See this page as a current browser gets it." }
                    @else { "See this page as a browser without the newer CSS features gets it." }
                } }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn every_exported_page_has_the_banner_and_no_script() {
        let pages = pages().await;
        assert!(pages.len() >= PATHS.len());
        let names: Vec<&str> = pages.iter().map(|p| p.name.as_str()).collect();
        // The pages; `llms.txt` and the `.md` files are text.
        for page in pages.iter().filter(|p| p.name.ends_with(".html")) {
            assert!(page.html.contains(BANNER), "{}: no banner", page.name);
            assert!(
                !page.html.contains(r#"action="/lang""#),
                "{}: the language form posts to a server",
                page.name
            );
            assert_eq!(page.html.matches("<script").count(), 0, "{}", page.name);
            // Nothing asks the host for what it cannot do (M56): no form is sent, and no
            // URL leaves the snapshot for the site's root.
            // Tags only: the docs quote `<form method="post">` in their prose, escaped.
            for tag in page
                .html
                .split('<')
                .filter_map(|t| t.split_once('>'))
                .map(|t| t.0)
            {
                for dead in [
                    "method=\"post\"",
                    "method=\"get\"",
                    " action=\"",
                    "formaction=\"",
                    " href=\"/",
                    " src=\"/",
                ] {
                    assert!(!tag.contains(dead), "{}: <{tag}>", page.name);
                }
            }
            assert!(
                page.html.contains(crate::offline::TAG),
                "{}: no tag",
                page.name
            );
            assert!(
                !page.html.contains(r#"class="lui-caps""#),
                "{}: beacons",
                page.name
            );
            // Every link to a page is to a file that exists.
            for (i, _) in page.html.match_indices("href=\"") {
                let url = &page.html[i + 6..];
                let url = &url[..url.find('"').unwrap()];
                let file = url.split('#').next().unwrap();
                if file.ends_with(".html") {
                    // Relative to the page's own directory (`es/` for the Spanish set).
                    let dir = page.name.rsplit_once('/').map_or("", |(dir, _)| dir);
                    let file = match (file.strip_prefix("../"), dir) {
                        (Some(rest), _) => rest.to_string(),
                        (None, "") => file.to_string(),
                        (None, dir) => format!("{dir}/{file}"),
                    };
                    assert!(
                        names.contains(&file.as_str()),
                        "{}: {url} is not exported",
                        page.name
                    );
                }
            }
        }
    }

    /// The Spanish set sits under `es/`, in Spanish, and each set links the other's copy of
    /// the same page.
    #[tokio::test]
    async fn the_snapshot_switches_language_with_links() {
        let pages = pages().await;
        let page = |name: &str| &pages.iter().find(|p| p.name == name).unwrap().html;
        let (english, spanish) = (page("calendar.html"), page("es/calendar.html"));
        assert!(english.contains(r#"<html lang="en""#) && spanish.contains(r#"<html lang="es""#));
        assert!(english.contains(r#"href="es/calendar.html""#));
        assert!(spanish.contains(r#"href="../calendar.html""#));
        assert!(spanish.contains(r#"href="../es/calendar.html" aria-current="page""#));
        assert!(spanish.contains("Mes anterior") && english.contains("Previous month"));
        // The shots are shared, one directory up from the Spanish set.
        assert!(page("es/examples.html").contains(r#"src="../examples/"#));
        let per_language = pages.iter().filter(|p| p.name.ends_with(".html")).count();
        assert_eq!(per_language % 2, 0, "both sets hold the same pages");
    }
}
