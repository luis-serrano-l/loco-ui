//! The demo's own tests: one script only, strict CSP, snippets cut from the source, state
//! round trips, and markup that follows the capabilities.

use crate::code::{SOURCES, highlight, snippet};
use crate::site::{COMPONENTS, LAYERS, preview};
use crate::{PATHS, router};
use axum::body::Body;
use axum::http::Request;
use loco_ui::prelude::*;
use tower::ServiceExt;

/// Every route answers with the strict CSP (`script-src 'self'`, nothing inline), and
/// `?script=off` with `script-src 'none'` and no script tag at all.
#[tokio::test]
async fn every_route_is_served_under_a_strict_csp() {
    let policy = |path: &'static str| async move {
        let req = Request::get(path).body(Body::empty()).unwrap();
        let res = router().oneshot(req).await.unwrap();
        let csp = res.headers()["content-security-policy"]
            .to_str()
            .unwrap()
            .to_string();
        let html = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        (csp, String::from_utf8(html.to_vec()).unwrap())
    };
    for path in PATHS {
        let (csp, _) = policy(path).await;
        assert!(
            csp.contains("script-src 'self';") && csp.contains("object-src 'none'"),
            "{path}: {csp}"
        );
    }
    let (csp, html) = policy("/dialog?script=off").await;
    assert!(csp.contains("script-src 'none'"), "{csp}");
    assert!(
        html.matches("<script").count() == 0,
        "a script-less page has no script tag"
    );
    // A linked stylesheet (M39): no 'unsafe-inline' for <style>, the demo's CSS by hash.
    let (csp, html) = policy("/dialog?css=linked").await;
    assert!(
        csp.contains("style-src 'self' 'sha256-") && csp.contains("style-src-attr 'unsafe-inline'"),
        "{csp}"
    );
    assert!(!csp.contains("style-src 'self' 'unsafe-inline'"), "{csp}");
    let user = html.split("<style class=\"lui-user\">").nth(1).unwrap();
    let user = &user[..user.find("</style>").unwrap()];
    assert!(
        csp.contains(&loco_ui::enhance::csp_hash(user)),
        "the hash is the inline CSS's"
    );
    let href = loco_ui::layout::stylesheet_url();
    assert!(html.contains(&format!("<link rel=\"stylesheet\" href=\"{href}\">")));
    let res = router()
        .oneshot(Request::get(href).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.headers()["content-type"], "text/css; charset=utf-8");
    let etag = res.headers()["etag"].clone();
    let css = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(css, loco_ui::stylesheet().as_bytes());
    let again = Request::get(href)
        .header("if-none-match", etag)
        .body(Body::empty())
        .unwrap();
    assert_eq!(router().oneshot(again).await.unwrap().status(), 304);
}

/// The index shows every component live: each has a preview beside its route, and the index
/// puts it on a stage under the component's name, linked to its page. Every page carries the
/// sidebar with every component, the current one marked.
#[tokio::test]
async fn the_index_shows_every_component_and_every_page_the_sidebar() {
    let body = |path: &'static str| async move {
        let res = router()
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    };
    let index = body("/components").await;
    for crate::site::Entry { href, title, .. } in COMPONENTS {
        assert!(
            preview(href).is_some(),
            "{href}: no preview beside its route"
        );
        let card = index
            .split(&format!(
                "<p><a href=\"{href}\">{}</a>",
                html! { (title) }.into_string()
            ))
            .nth(1)
            .unwrap_or_else(|| panic!("{href}: no card on the index"));
        let stage = card.split("class=\"lui-index-stage\">").nth(1).unwrap();
        assert!(
            stage.starts_with('<') && stage.contains("class=\"lui-"),
            "{href}: empty stage"
        );
    }
    for (path, current) in [
        ("/components", "/components"),
        ("/dialog?dialog=confirm", "/dialog"),
        ("/blocks/auth", "/blocks/auth"),
    ] {
        let html = body(path).await;
        let nav = html
            .split("<nav class=\"lui-sidebar\" aria-label=\"Components\">")
            .nth(1)
            .expect("the sidebar");
        let nav = nav.split("</nav>").next().unwrap();
        assert_eq!(
            nav.matches("<a href").count(),
            COMPONENTS.len() + 1,
            "{path}: every component and the overview"
        );
        assert_eq!(nav.matches("aria-current=\"page\"").count(), 1, "{path}");
        assert!(
            nav.contains(&format!("<a href=\"{current}\" aria-current=\"page\">")),
            "{path}"
        );
        assert!(
            html.contains("<details class=\"lui-site-menu\">"),
            "{path}: the narrow-screen fold"
        );
    }
}

#[test]
fn every_index_entry_sits_in_a_layer() {
    for crate::site::Entry { href, group, .. } in COMPONENTS {
        assert!(
            LAYERS.iter().any(|l| l.2.contains(group)),
            "{href}: group {group} is in no layer"
        );
    }
}

/// The only script on any page is the one optional enhancement tag: no inline script,
/// no handlers, no `javascript:` URLs. Blitz (no script engine) proves the pages work
/// without it.
#[tokio::test]
async fn pages_ship_only_the_enhancement_script() {
    let tag = loco_ui::enhance::script_tag().into_string();
    for path in PATHS {
        let modern = Cap::ALL
            .map(|c| format!("lui-cap-{}=1", c.name()))
            .join("; ");
        for cookie in ["", modern.as_str()] {
            let req = Request::get(path)
                .header("cookie", cookie)
                .body(Body::empty())
                .unwrap();
            let res = router().oneshot(req).await.unwrap();
            assert_eq!(res.status(), 200, "{path}");
            let body = axum::body::to_bytes(res.into_body(), usize::MAX)
                .await
                .unwrap();
            let html = String::from_utf8(body.to_vec()).unwrap();
            // The page without its stylesheet (docs/latency.md: "What a page weighs"): the stylesheet
            // is inlined once per page, or twice in a streamed page with declarative shadow
            // DOM (styles do not cross into the shadow root), and has its own budget in
            // `stylesheet_stays_under_its_budget`. Until M34 this counted whole pages, so every
            // stylesheet change moved all three numbers; the markup is what a route controls.
            // The index shows every component live since M31 (the calendar, table and theme
            // builder among them), so it gets its own budget.
            let copies = html.matches(loco_ui::stylesheet()).count();
            assert!(copies >= 1, "{path}: the stylesheet is inlined");
            // The demo's own CSS (its `Look`, M39) is a stylesheet too, not markup.
            let site = html.matches(crate::site::CSS_MINIFIED.as_str()).count();
            let markup = html.len()
                - copies * loco_ui::stylesheet().len()
                - site * crate::site::CSS_MINIFIED.len();
            // M38 added data-* variant attributes and M45 a third language button and form hints;
            // M40a-d about thirty new pages, each a link in every page's menu. M42 made the demo
            // a docs site: the search box (a palette of every page) in the header and the docs
            // in the sidebar, about 12 KB on every page, and on a component page its reference
            // sections (platform tables, anatomy). The longest guide (`/docs/api`) is 75 KB.
            let budget = match path {
                // Every component live; M52's four page blocks took it from under 300 to 319 KB.
                "/components" => 328,
                // The stage drawn twice, in each theme.
                p if p.contains("themes=both") => 112,
                // The whole CHANGELOG, which grows with every milestone.
                "/changelog" => 160,
                // The longest guide, the whole API reference.
                "/docs/api" => 112,
                // The second longest guide; M58's two tutorials, a link each in every page's
                // navigation and search box, took it from 95 to 97 KB.
                "/docs/ergonomics" => 104,
                _ => 96,
            } * 1024;
            assert!(
                markup < budget,
                "{path}: {markup} bytes of markup, over the {} KB budget",
                budget / 1024
            );
            assert_eq!(
                html.matches("<script").count(),
                1,
                "{path}: exactly one script tag"
            );
            assert!(
                html.contains(&tag),
                "{path}: the tag is the enhancement script"
            );
            // In an attribute: the guides mention `javascript:` URLs in their text.
            assert!(!html.contains("=\"javascript:"), "{path}");
            let inline_handler = html.split('<').any(|tag| {
                tag.split_whitespace()
                    .any(|a| a.starts_with("on") && a.contains('='))
            });
            assert!(!inline_handler, "{path}: inline event handler");
        }
    }
}

/// A snippet shows a component in `lui!`, never as a bare builder chain: a block whose first
/// line is `ui.<component>(..)` would read differently from every other page. Where the
/// route needs the builder (to call `.exact()` or `.at(step)` on it) the block is
/// `lui!(build: ..)`. Handler lines (`let query = ui.table_query(..)`) are not markup and stay.
#[test]
fn no_snippet_is_a_bare_builder_chain() {
    for (path, source) in SOURCES {
        let mut lines = source.lines().map(str::trim);
        while let Some(line) = lines.next() {
            let Some(href) = line.strip_prefix("// code: ") else {
                continue;
            };
            let first = lines
                .by_ref()
                .find(|l| !l.is_empty() && !l.starts_with("//"))
                .unwrap_or_default();
            assert!(
                !first.starts_with("ui.") && !first.starts_with("(ui.")
                    || first.starts_with("(ui.slot("),
                "{path}: the {href} snippet opens with a builder chain (`{first}`); write it in lui!, or lui!(build: ..) when the route needs the builder"
            );
        }
    }
}

/// Every component page shows code cut from the route files, so the snippet cannot drift from
/// what runs; every `// code:` marker is closed, names a component page, and a page's markers
/// all sit in one file.
#[tokio::test]
async fn every_component_page_shows_its_code() {
    for (path, source) in SOURCES {
        let opens = source
            .lines()
            .filter(|l| l.trim().starts_with("// code: "))
            .count();
        let closes = source.lines().filter(|l| l.trim() == "// end code").count();
        assert_eq!(opens, closes, "{path}: every // code: has its // end code");
        for l in source
            .lines()
            .filter_map(|l| l.trim().strip_prefix("// code: "))
        {
            assert!(
                // The landing page shows the code of its own example.
                l == "/" || COMPONENTS.iter().any(|c| c.href == l),
                "{path}: {l} is not a component page"
            );
        }
    }
    for crate::site::Entry { href, .. } in COMPONENTS {
        let open = format!("// code: {href}");
        let files = SOURCES
            .iter()
            .filter(|(_, s)| s.lines().any(|l| l.trim() == open))
            .count();
        assert_eq!(
            files, 1,
            "{href}: its markers are in {files} files, not one"
        );
        let (path, code) = snippet(href);
        let source = SOURCES.iter().find(|s| s.0 == path).unwrap().1;
        assert!(!code.trim().is_empty(), "{href}: no snippet");
        assert!(
            code.lines().all(|l| source.contains(l)),
            "{href}: snippet not cut from {path}"
        );
        let res = router()
            .oneshot(Request::get(*href).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let html = String::from_utf8(
            axum::body::to_bytes(res.into_body(), usize::MAX)
                .await
                .unwrap()
                .to_vec(),
        )
        .unwrap();
        // The highlighted block, tags stripped, is exactly the code.
        let pre = html
            .split("class=\"lui-snippet\"")
            .nth(1)
            .and_then(|s| s.split("<pre").nth(1))
            .and_then(|s| s.split_once('>').map(|(_, rest)| rest))
            .and_then(|s| s.split("</pre>").next());
        let text: String = pre
            .expect("{href}: no snippet box")
            .split('<')
            .map(|p| p.split_once('>').map_or(p, |(_, t)| t))
            .collect();
        assert_eq!(
            text,
            html! { (code) }.into_string(),
            "{href}: the box does not show its code"
        );
        assert!(
            pre.unwrap().contains("class=\"lui-hl-"),
            "{href}: not highlighted"
        );
    }
    let code = highlight(
        r#"let t = ui.tabs("demo").badge(3); // lazy
html! { @if x { Some(Page) } }"#,
    )
    .into_string();
    for part in [
        r#"hl-k">let<"#,
        r#"hl-f">tabs<"#,
        r#"hl-s">&quot;demo&quot;<"#,
        r#"hl-n">3<"#,
        r#"hl-c">// lazy"#,
        r#"hl-m">html!<"#,
        r#"hl-k">if<"#,
        r#"hl-t">Some<"#,
    ] {
        assert!(code.contains(part), "{part} in {code}");
    }
}

#[tokio::test]
async fn whole_pages_are_compressed_and_streams_are_not() {
    let gz = |path: &str| {
        Request::get(path)
            .header("accept-encoding", "gzip")
            .body(Body::empty())
            .unwrap()
    };
    let res = router().oneshot(gz("/table")).await.unwrap();
    assert_eq!(
        res.headers()["content-encoding"],
        "gzip",
        "a whole page is compressed"
    );
    let res = router().oneshot(gz("/stream")).await.unwrap();
    assert!(
        res.headers().get("content-encoding").is_none(),
        "a stream keeps its chunks"
    );
    let res = router()
        .oneshot(Request::get("/table").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert!(res.headers().get("content-encoding").is_none());
    assert!(
        axum::body::HttpBody::size_hint(res.body())
            .exact()
            .is_some(),
        "plain pages carry a Content-Length"
    );
}

#[tokio::test]
async fn enhanced_requests_get_the_page_without_its_stylesheet() {
    let get = |enhanced: bool| {
        let req = Request::get("/tabs?tab.demo=1");
        let req = if enhanced {
            req.header("lui-enhance", "1")
        } else {
            req
        };
        router().oneshot(req.body(Body::empty()).unwrap())
    };
    let full = get(false).await.unwrap();
    assert_eq!(full.headers()["vary"], "lui-enhance, cookie");
    let full = String::from_utf8(
        axum::body::to_bytes(full.into_body(), usize::MAX)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    let slim = get(true).await.unwrap();
    assert_eq!(slim.headers()["vary"], "lui-enhance, cookie");
    let slim = String::from_utf8(
        axum::body::to_bytes(slim.into_body(), usize::MAX)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(
        full.contains("<style>") && !slim.contains("<style>"),
        "the stylesheet stays home"
    );
    assert!(
        slim.contains("id=\"lui-tabs-demo\"") && slim.contains("<title>"),
        "the swap root and title are still there"
    );
    assert!(
        slim.len() * 3 < full.len(),
        "slim is {} of {} bytes",
        slim.len(),
        full.len()
    );
}

#[tokio::test]
async fn enhancement_script_is_served_immutable() {
    let req = Request::get(loco_ui::enhance::script_url())
        .body(Body::empty())
        .unwrap();
    let res = router().oneshot(req).await.unwrap();
    assert_eq!(res.status(), 200);
    assert_eq!(
        res.headers()["content-type"],
        "text/javascript; charset=utf-8"
    );
    assert!(
        res.headers()["cache-control"]
            .to_str()
            .unwrap()
            .contains("immutable")
    );
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(body, loco_ui::enhance::served().as_bytes());
}

#[tokio::test]
async fn a_query_that_does_not_parse_renders_the_page() {
    for path in [
        "/inputs?country-q=a&volume=abc",
        "/?x=%a%C3%A9",
        "/theme?brand=%23zzzzzz",
    ] {
        let request = Request::get(path).body(Body::empty()).unwrap();
        let response = router().oneshot(request).await.unwrap();
        assert_eq!(response.status(), 200, "{path}");
    }
}

/// The health check is plain text, not a page: a host polls it every few seconds.
#[tokio::test]
async fn the_health_check_answers_ok() {
    let req = Request::get("/healthz").body(Body::empty()).unwrap();
    let res = router().oneshot(req).await.unwrap();
    assert_eq!(res.status(), 200);
    let body = axum::body::to_bytes(res.into_body(), 64).await.unwrap();
    assert_eq!(&body[..], b"ok");
}

#[tokio::test]
async fn caps_beacon_sets_one_cookie_per_flag() {
    let req = Request::get("/lui/caps?flag=popover")
        .body(Body::empty())
        .unwrap();
    let res = router().oneshot(req).await.unwrap();
    assert_eq!(res.status(), 204);
    let cookie = res.headers().get("set-cookie").unwrap().to_str().unwrap();
    assert!(cookie.starts_with("lui-cap-popover=1;"), "{cookie}");
    let req = Request::get("/lui/caps?flag=nope")
        .body(Body::empty())
        .unwrap();
    assert_eq!(router().oneshot(req).await.unwrap().status(), 404);
}

/// Behind a TLS proxy (`X-Forwarded-Proto: https`) every cookie is `Secure`: the saved
/// values, the flash, the UI state and the beacons. Plain HTTP keeps them without it.
#[tokio::test]
async fn cookies_are_secure_over_https() {
    let cookies = |req: Request<Body>| async move {
        let res = router().oneshot(req).await.unwrap();
        res.headers()
            .get_all("set-cookie")
            .iter()
            .map(|v| v.to_str().unwrap().to_string())
            .collect::<Vec<_>>()
    };
    let post = |proto: &str| {
        Request::post("/settings")
            .header("content-type", "application/x-www-form-urlencoded")
            .header("x-forwarded-proto", proto)
            .body(Body::from("name=Ada&notify=true"))
            .unwrap()
    };
    let get = |path: &str, proto: &str| {
        Request::get(path)
            .header("x-forwarded-proto", proto)
            .header("cookie", "lui-flash=Hi")
            .body(Body::empty())
            .unwrap()
    };
    for req in [
        post("https"),
        get("/tabs?tab.demo=1", "https"),
        get("/lui/caps?flag=popover", "https"),
    ] {
        let set = cookies(req).await;
        assert!(!set.is_empty());
        assert!(set.iter().all(|c| c.ends_with("; Secure")), "{set:?}");
    }
    for req in [post("http"), get("/tabs?tab.demo=1", "http")] {
        let set = cookies(req).await;
        assert!(!set.is_empty());
        assert!(set.iter().all(|c| !c.contains("Secure")), "{set:?}");
    }
}

/// A form another site submitted is refused before its handler runs; the same form from this
/// site, or from a client that sends no browser headers, goes through.
#[tokio::test]
async fn cross_site_posts_are_refused() {
    let post = |headers: &[(&'static str, &'static str)]| {
        let mut req = Request::post("/counter")
            .header("host", "demo.example")
            .header("content-type", "application/x-www-form-urlencoded");
        for (k, v) in headers {
            req = req.header(*k, *v);
        }
        req.body(Body::from("op=inc")).unwrap()
    };
    let status =
        |req: Request<Body>| async move { router().oneshot(req).await.unwrap().status().as_u16() };
    assert_eq!(
        status(post(&[("origin", "https://evil.example")])).await,
        403
    );
    assert_eq!(status(post(&[("sec-fetch-site", "same-site")])).await, 403);
    assert_eq!(status(post(&[("origin", "null")])).await, 403);
    assert_eq!(
        status(post(&[
            ("origin", "http://demo.example"),
            ("sec-fetch-site", "same-origin")
        ]))
        .await,
        303
    );
    assert_eq!(status(post(&[])).await, 303);
    let get = Request::get("/counter")
        .header("host", "demo.example")
        .header("origin", "https://evil.example")
        .body(Body::empty())
        .unwrap();
    assert_eq!(status(get).await, 200, "reads are never refused");
}

/// Collect the body frames of `path` as they arrive.
async fn frames(path: &str, cookie: &str) -> Vec<String> {
    use http_body_util::BodyExt;
    let req = Request::get(path)
        .header("cookie", cookie)
        .body(Body::empty())
        .unwrap();
    let mut body = router().oneshot(req).await.unwrap().into_body();
    let mut out = Vec::new();
    while let Some(frame) = body.frame().await {
        let frame = frame.unwrap();
        if let Some(data) = frame.data_ref() {
            out.push(String::from_utf8(data.to_vec()).unwrap());
        }
    }
    out
}

#[tokio::test]
async fn stream_is_chunked_in_completion_order() {
    let chunks = frames("/stream", "lui-cap-probed=1; lui-cap-streaming_dsd=1").await;
    assert!(
        chunks.len() >= 6,
        "expected head + shell + 3 fills + suffix, got {}",
        chunks.len()
    );
    assert!(
        chunks[0].ends_with("</head>") && chunks[0].contains("<style>"),
        "the head, stylesheet included, goes first"
    );
    assert!(chunks[1].contains("<template shadowrootmode=\"open\">"));
    assert!(chunks[1].contains("<slot name=\"slow\">"));
    let order: Vec<&str> = chunks[2..5]
        .iter()
        .map(|c| {
            c.split("slot=\"")
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap()
        })
        .collect();
    assert_eq!(order, ["fast", "medium", "slow"]);
    assert!(
        chunks.last().unwrap().ends_with("</script></body></html>"),
        "suffix carries the enhancement tag"
    );
}

#[tokio::test]
async fn stream_fallback_is_in_document_order() {
    let chunks = frames("/stream", "lui-cap-probed=1").await;
    let html = chunks.concat();
    assert!(!html.contains("<template") && !html.contains("<slot"));
    let pos = |s: &str| html.find(s).unwrap();
    assert!(
        pos("slow</strong>") < pos("medium</strong>")
            && pos("medium</strong>") < pos("fast</strong>")
    );
    assert!(
        chunks.len() >= 5,
        "streamed in pieces, got {}",
        chunks.len()
    );
    assert!(chunks[0].ends_with("</head>"), "the head goes first");
}

#[tokio::test]
async fn palette_exact_name_redirects_and_toast_posts_stack() {
    let res = router()
        .oneshot(
            Request::get("/palette?q=largest%20FILES")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), 303);
    assert_eq!(
        res.headers().get("location").unwrap(),
        "/table?sort.files=-size"
    );
    let res = router()
        .oneshot(Request::get("/palette?q=zzz").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    let req = Request::post("/toast")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from("kind=all"))
        .unwrap();
    let res = router().oneshot(req).await.unwrap();
    let cookie = res.headers().get("set-cookie").unwrap().to_str().unwrap();
    assert!(
        cookie.starts_with("lui-flash=ok%3AInvite")
            && cookie.contains("%0Awarn%3A")
            && cookie.contains("%0Adanger%3A"),
        "{cookie}"
    );
}

#[tokio::test]
async fn state_round_trip_through_prg_and_cookies() {
    // POST → 303 with a flash cookie and the values saved; the tab is in the lui-ui cookie.
    let req = Request::post("/settings")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from("name=Ada&notify=true"))
        .unwrap();
    let res = router().oneshot(req).await.unwrap();
    assert_eq!(res.status(), 303);
    assert_eq!(res.headers().get("location").unwrap(), "/settings");
    let cookies: Vec<String> = res
        .headers()
        .get_all("set-cookie")
        .iter()
        .map(|v| v.to_str().unwrap().to_string())
        .collect();
    assert!(
        cookies
            .iter()
            .any(|c| c.starts_with("lui-flash=ok%3ASettings%20saved.")),
        "{cookies:?}"
    );
    assert!(
        cookies
            .iter()
            .any(|c| c.starts_with("lui-settings=name%3DAda%26notify%3Dtrue;")),
        "{cookies:?}"
    );
    // GET the redirect target: flash shown and cleared, tab persisted to lui-ui, values filled in.
    let req = Request::get("/settings?tab.settings=1")
        .header(
            "cookie",
            "lui-flash=Settings%20saved.; lui-settings=name%3DAda%26notify%3Dtrue",
        )
        .body(Body::empty())
        .unwrap();
    let res = router().oneshot(req).await.unwrap();
    let cookies: Vec<String> = res
        .headers()
        .get_all("set-cookie")
        .iter()
        .map(|v| v.to_str().unwrap().to_string())
        .collect();
    assert!(
        cookies
            .iter()
            .any(|c| c.starts_with("lui-ui=tab.settings=1;")),
        "{cookies:?}"
    );
    assert!(
        cookies
            .iter()
            .any(|c| c.starts_with("lui-flash=; Path=/; Max-Age=0")),
        "{cookies:?}"
    );
    let html = String::from_utf8(
        axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(
        html.contains("Settings saved.")
            && html.contains("value=\"Ada\"")
            && html.contains("checked")
    );
    assert!(
        html.contains(r#"href="/settings?tab.settings=0""#)
            && html.contains(r#"class="lui-tabs-panel" data-state="active""#)
    );
    // Coming back with only the cookie: the tab is still open, nothing is rewritten.
    let req = Request::get("/settings")
        .header("cookie", "lui-ui=tab.settings=1")
        .body(Body::empty())
        .unwrap();
    let res = router().oneshot(req).await.unwrap();
    assert!(res.headers().get("set-cookie").is_none());
    let html = String::from_utf8(
        axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(html.contains(r#"<a class="lui-tabs-trigger" href="/settings?tab.settings=1" data-state="active" aria-current="true">"#));
}

#[tokio::test]
async fn markup_follows_caps() {
    async fn body(path: &str, cookie: &str) -> String {
        let req = Request::get(path)
            .header("cookie", cookie)
            .body(Body::empty())
            .unwrap();
        let res = router().oneshot(req).await.unwrap();
        let body = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        String::from_utf8(body.to_vec()).unwrap()
    }
    let old = body("/dialog", "").await;
    // The snippet's copy button names its `<pre>` with `commandfor` in every variant: it is
    // hidden until the script shows it, and the script, not the browser, runs it.
    let invokers =
        old.matches("commandfor=\"").count() - old.matches(r#"command="--copy""#).count();
    assert!(old.contains("href=\"#confirm\"") && invokers == 0);
    assert!(old.contains("lui-caps"), "unknown browser gets beacons");
    let new = body("/dialog", "lui-cap-probed=1; lui-cap-invokers=1").await;
    assert!(new.contains("commandfor=\"confirm\"") && !new.contains("href=\"#confirm\""));
    assert!(
        !new.contains("class=\"lui-caps\""),
        "probed browser gets no beacons"
    );
    assert!(body("/popover", "").await.contains("lui-popover-details"));
    assert!(
        body("/tabs", "lui-cap-probed=1; lui-cap-view_transitions=1")
            .await
            .contains("view-transition-name: lui-tabs-demo")
    );
    assert!(
        !body("/tabs", "")
            .await
            .contains("view-transition-name: lui-tabs-demo")
    );
}

/// A component page lists what its builders accept under the snippet, from
/// `loco_ui::props()`: the tabs page has a `Tabs` table with every setter in it.
#[tokio::test]
async fn component_pages_show_their_props() {
    let res = router()
        .oneshot(Request::get("/tabs").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let html = String::from_utf8(
        axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    let section = html
        .split("class=\"lui-props\"")
        .nth(1)
        .expect("/tabs: no props section");
    assert!(section.contains("<summary><code>Tabs</code> <code>ui.tabs(name: &amp;str)</code>"));
    let tabs = loco_ui::props()
        .iter()
        .find(|c| c.builder == "Tabs")
        .unwrap();
    for p in tabs.props {
        assert!(
            section.contains(&format!("<td><code>{}</code></td>", p.name)),
            "/tabs: no row for {}",
            p.name
        );
    }
}

/// A form the server sends back starts with the error summary: one link per field in error,
/// named by its label, and the focus on its heading.
#[tokio::test]
async fn refused_forms_lead_with_an_error_summary() {
    let text = |req: Request<Body>| async {
        let res = router().oneshot(req).await.unwrap();
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    };
    let req = Request::post("/app/signin")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from("email=ada&password=short"))
        .unwrap();
    let html = text(req).await;
    assert!(
        html.contains(r##"<a href="#f-email" autofocus>There is a problem</a>"##),
        "{html}"
    );
    assert!(
        html.contains(r##"<a href="#f-password">Password: The password needs"##),
        "{html}"
    );

    let html = text(Request::get("/form?errors=1").body(Body::empty()).unwrap()).await;
    let summary = html.find("lui-error-summary").unwrap();
    assert!(
        summary < html.find(r#"id="f-name""#).unwrap(),
        "the summary comes first"
    );
    assert!(html.contains(r##"<a href="#f-handle">Handle: That handle is reserved.</a>"##));
    assert!(
        !text(Request::get("/form").body(Body::empty()).unwrap())
            .await
            .contains(r#"aria-labelledby="lui-error-summary-title""#)
    );
}

/// The components' own words follow the visitor's language: the `lui-lang` cookie, else
/// `Accept-Language`; the page's own copy stays as written.
#[tokio::test]
async fn components_speak_the_visitors_language() {
    let page = |cookie: &'static str, accept: &'static str| async move {
        let req = Request::get("/table")
            .header("cookie", cookie)
            .header("accept-language", accept)
            .body(Body::empty())
            .unwrap();
        let res = router().oneshot(req).await.unwrap();
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    };
    let spanish = page("", "es-ES,es;q=0.9").await;
    assert!(spanish.contains(r#"<html lang="es""#), "lang attribute");
    assert!(spanish.contains("Siguiente") && spanish.contains("Filas por página"));
    assert!(!spanish.contains(">Next<"));
    let english = page("lui-lang=en", "es").await;
    assert!(english.contains(r#"<html lang="en""#) && english.contains("Rows per page"));

    let req = Request::post("/lang")
        .header("content-type", "application/x-www-form-urlencoded")
        .header("referer", "http://localhost/table")
        .body(Body::from("lang=es"))
        .unwrap();
    let res = router().oneshot(req).await.unwrap();
    let set = res.headers()["set-cookie"].to_str().unwrap();
    assert!(set.starts_with("lui-lang=es;"), "{set}");
}

/// `?dir=rtl` turns any page right to left (a table whose tag is right to left, such as
/// `Strings::new("he")`, brings it itself: `i18n`'s own tests).
#[tokio::test]
async fn pages_run_right_to_left() {
    let page = |uri: &'static str, accept: &'static str| async move {
        let req = Request::get(uri)
            .header("accept-language", accept)
            .body(Body::empty())
            .unwrap();
        let res = router().oneshot(req).await.unwrap();
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    };
    let flipped = page("/calendar?dir=rtl", "en").await;
    assert!(flipped.contains(r#"<html lang="en" dir="rtl""#));
    let english = page("/calendar", "en").await;
    assert!(english.contains(r#"<html lang="en" dir="ltr""#));
}

/// A path no route answers gets the 404 block with a 404 status, in the site's look.
#[tokio::test]
async fn unknown_paths_get_the_not_found_block() {
    let res = router()
        .oneshot(Request::get("/no-such-page").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), 404);
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let html = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(html.contains("<h1>Page not found</h1>") && html.contains("lui-error-page"));
}

/// A props table the playground knows is a form: ticked switches and typed values re-render
/// the component and write its `lui!` line; every prop it offers is one of the builder's.
#[tokio::test]
async fn the_playground_renders_what_was_chosen() {
    for e in crate::playground::ENTRIES {
        let c = loco_ui::props()
            .iter()
            .find(|c| c.builder == e.builder)
            .unwrap_or_else(|| panic!("{}: not in props()", e.builder));
        for p in e.offered() {
            assert!(
                c.props.iter().any(|q| q.name == *p),
                "{}: no prop {p}",
                e.builder
            );
        }
    }
    let req = Request::get("/button?pg.Button.primary=on&pg.Button.small=on")
        .body(Body::empty())
        .unwrap();
    let res = router().oneshot(req).await.unwrap();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let html = String::from_utf8(bytes.to_vec()).unwrap();
    let preview = html
        .split("lui-playground-preview")
        .nth(1)
        .expect("a preview");
    assert!(
        preview.contains("lui-button lui-button-primary lui-button-small"),
        "{preview}"
    );
    assert!(
        html.contains("Button(&quot;Save&quot;) primary small;"),
        "the lui! line"
    );
    assert!(html.contains(r#"name="pg.Button.primary" type="checkbox" value="true" checked"#));
}

/// The theme builder's download is the chosen overrides as a CSS file.
#[tokio::test]
async fn theme_builder_downloads_its_css() {
    let req = Request::get("/theme.css?brand=%23ff5500&radius=4")
        .body(Body::empty())
        .unwrap();
    let res = router().oneshot(req).await.unwrap();
    assert_eq!(res.headers()["content-type"], "text/css; charset=utf-8");
    assert!(
        res.headers()["content-disposition"]
            .to_str()
            .unwrap()
            .contains("theme.css")
    );
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let css = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(
        css.contains("--lui-brand-9: #ff5500;")
            && css.contains("--lui-radius-2: calc(4px * var(--lui-radius-factor));"),
        "{css}"
    );
}

/// The demo shows no status badge (M56): a yellow "beta" on 55 of 100 pages read as
/// unfinished. The status stays in `props()`, the spec and the README matrix.
#[tokio::test]
async fn no_page_shows_a_status_badge() {
    for path in ["/", "/chart", "/dialog"] {
        let res = router()
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let html = String::from_utf8(bytes.to_vec()).unwrap();
        assert!(
            !html.contains(">beta</span>") && !html.contains(">stable</span>"),
            "{path}"
        );
    }
}

/// The /table page holds two tables, the files and the playground's `try`: each reads and
/// writes its own `q.<id>`, `sort.<id>` and `page.<id>`, so searching one leaves the other.
#[tokio::test]
async fn the_two_tables_on_the_table_page_filter_and_sort_on_their_own() {
    let html = |path: &'static str| async move {
        let res = router()
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    };
    let page = html("/table?q.try=zzz&sort.files=-size").await;
    // The playground's copy carries its prefix on its ids (`ids::scope`), not on its keys.
    assert!(
        page.contains(r#"id="pg-table-lui-table-try""#),
        "the playground table is on the page"
    );
    assert!(
        page.contains("1–10 of 36") && page.contains(r#"aria-sort="descending""#),
        "the files table ignores the playground's search"
    );
    assert!(
        page.contains(r#"name="q.try""#) && page.contains(r#"value="zzz""#),
        "the playground keeps its own search"
    );
    assert!(
        page.contains(r#"href="/table?sort.files=size&amp;per.files=10""#),
        "the files table's links carry only its own keys"
    );
    let page = html("/table?q.files=zzz").await;
    assert!(page.contains("No files match this filter.") && page.contains("<td>a.txt</td>"));
    // The bare keys of before M33 are no longer read (M41).
    let page = html("/table?q=zzz").await;
    assert!(page.contains("1–10 of 36"));
}

/// The markup of the `/table` and `/table/minimal` tables, pinned for a set of requests in
/// `demo/tests/golden/`: a refactor of the table must not change a byte. After an intended
/// change, `GOLDEN=write cargo test -p demo tables_render_their_golden_markup` rewrites the
/// files, and the diff is the review.
#[test]
fn tables_render_their_golden_markup() {
    use crate::routes::table::PREVIEWS;
    const CASES: &[(&str, &str, &str, &str)] = &[
        ("table-default", "/table", "", ""),
        (
            "table-sorted-filtered-paged",
            "/table",
            "sort.files=-size&q.files=s&page.files=2",
            "lui-ui=per.files=5",
        ),
        (
            "table-columns-edit",
            "/table",
            "cols.files=name,kind&edit.files=src/main.rs&sort.files=kind",
            "",
        ),
        ("table-loading", "/table", "loading=1", ""),
        (
            "table-multi-sort-column-filter",
            "/table",
            "sort.files=kind,-size&q.files.kind=source",
            "",
        ),
        ("table-empty", "/table", "q.files=zzz", ""),
        ("minimal-default", "/table/minimal", "", ""),
        (
            "minimal-sorted",
            "/table/minimal",
            "sort.minimal=-size&q.minimal=s&page.minimal=2",
            "lui-ui=per.minimal=5",
        ),
    ];
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    let write = std::env::var("GOLDEN").as_deref() == Ok("write");
    let mut changed = Vec::new();
    for (name, path, query, cookie) in CASES {
        let draw = PREVIEWS.iter().find(|(p, _)| p == path).unwrap().1;
        for (caps, suffix) in [(Caps::NONE, "none"), (Caps::all(), "all")] {
            let mut ui = Ui::from_request(path, query, cookie);
            ui.caps = caps;
            let html = draw(&ui).into_string().replace("><", ">\n<") + "\n";
            let file = dir.join(format!("{name}-{suffix}.html"));
            if write {
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::write(&file, &html).unwrap();
            } else if std::fs::read_to_string(&file).ok().as_deref() != Some(html.as_str()) {
                changed.push(file.display().to_string());
            }
        }
    }
    assert!(
        changed.is_empty(),
        "the table markup changed (GOLDEN=write rewrites it): {changed:#?}"
    );
}

/// Every route parses as HTML without errors, in both capability variants and both themes,
/// and its markup holds together: ids are unique, every id an attribute points at exists, no
/// interactive element sits inside a link, a button or a `<summary>`, no form inside a form,
/// every `<img>` has an `alt`, headings never skip a level on the way down, there is one
/// `<main>`, and every visible control has a name (a `<label>`, `aria-label`,
/// `aria-labelledby` or `title`). Known bugs are listed in [`CONFORMANCE_BUGS`] with the
/// milestone that fixes them; anything else fails.
#[tokio::test]
async fn every_route_is_conforming_html() {
    let modern = Cap::ALL
        .map(|c| format!("lui-cap-{}=1", c.name()))
        .join("; ");
    let variants = [
        ("all", "light", format!("{modern}; theme=light")),
        ("all", "dark", format!("{modern}; theme=dark")),
        ("none", "light", "lui-cap-probed=1; theme=light".to_string()),
        ("none", "dark", "lui-cap-probed=1; theme=dark".to_string()),
    ];
    let app = router();
    let mut pages = Vec::new();
    for path in PATHS {
        for (caps, theme, cookie) in &variants {
            let req = Request::get(path)
                .header("cookie", cookie.as_str())
                .body(Body::empty())
                .unwrap();
            let res = app.clone().oneshot(req).await.unwrap();
            let body = axum::body::to_bytes(res.into_body(), usize::MAX)
                .await
                .unwrap();
            pages.push((
                path,
                *caps,
                *theme,
                String::from_utf8(body.to_vec()).unwrap(),
            ));
        }
    }
    // Parsing a debug-built html5ever over 200 pages is most of the time: one thread per core.
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let found: Vec<_> = std::thread::scope(|scope| {
        let workers: Vec<_> = pages
            .chunks(pages.len().div_ceil(threads))
            .map(|chunk| {
                scope.spawn(move || {
                    let mut found = Vec::new();
                    for (path, caps, theme, html) in chunk {
                        for problem in conformance::check(html) {
                            found.push((*path, *caps, *theme, problem));
                        }
                    }
                    found
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().unwrap())
            .collect()
    });
    let mut unexpected = Vec::new();
    let mut seen = vec![false; CONFORMANCE_BUGS.len()];
    for (path, caps, theme, problem) in &found {
        let known = CONFORMANCE_BUGS
            .iter()
            .position(|(route, text)| path == route && problem.contains(text));
        match known {
            Some(i) => seen[i] = true,
            None => unexpected.push(format!("{path} (caps={caps}, {theme}): {problem}")),
        }
    }
    unexpected.dedup();
    assert!(unexpected.is_empty(), "{}", unexpected.join("\n"));
    let fixed: Vec<_> = CONFORMANCE_BUGS
        .iter()
        .zip(seen)
        .filter(|(_, seen)| !seen)
        .map(|((route, text), _)| format!("{route}: {text}"))
        .collect();
    assert!(
        fixed.is_empty(),
        "fixed, so take these off CONFORMANCE_BUGS:\n{}",
        fixed.join("\n")
    );
}

/// Known conformance bugs: the route (a `PATHS` entry) and a piece of the problem's text.
/// Each names the milestone that fixes it; the test fails once one is fixed and still listed.
const CONFORMANCE_BUGS: &[(&str, &str)] = &[];

/// The conformance checks find each kind of problem they claim to.
#[test]
fn conformance_finds_what_it_checks() {
    let page = |body: &str| format!("<!DOCTYPE html><html lang=en><title>t</title>{body}</html>");
    let problems = |body: &str| conformance::check(&page(body));
    assert_eq!(
        problems(
            "<main><h1>t</h1><h2>u</h2><h3>v</h3><h2>w</h2><p id=a>x</p><label for=a>y</label>\
             <label>n <input name=n></label><label for=b>b</label><input id=b>\
             <input aria-label=c><input type=hidden name=h><input type=submit value=Go>\
             <textarea title=d></textarea></main>"
        ),
        Vec::<String>::new()
    );
    let found = [
        ("<p id=a></p><p id=a></p>", r#"id "a" appears 2 times"#),
        (
            "<input aria-describedby=\"a b\"><p id=a></p>",
            r#"aria-describedby="b""#,
        ),
        ("<button popovertarget=m>x</button>", r#"popovertarget="m""#),
        ("<a href=/><button>x</button></a>", "<button> inside <a>"),
        (
            "<details><summary><a href=/>x</a></summary></details>",
            "<a> inside <summary>",
        ),
        ("<form><div><form></form></div></form>", "parse error"),
        ("<img src=x.png>", "<img> without alt"),
        ("<p></div>", "parse error"),
        ("<main><h1>a</h1><h3>b</h3></main>", "<h3> follows <h1>"),
        ("<h1>a</h1>", "0 <main> elements"),
        ("<main></main><main></main>", "2 <main> elements"),
        ("<main><input name=q></main>", "<input> without a label"),
        (
            "<main><select name=s></select></main>",
            "<select> without a label",
        ),
    ];
    for (body, problem) in found {
        let all = problems(body);
        assert!(all.iter().any(|p| p.contains(problem)), "{body}: {all:?}");
    }
}

/// The checks behind [`every_route_is_conforming_html`], over an `html5ever` tree.
mod conformance {
    use html5ever::tendril::TendrilSink;
    use html5ever::{ParseOpts, parse_document, tree_builder::TreeBuilderOpts};
    use markup5ever_rcdom::{Handle, NodeData, RcDom};
    use std::collections::{BTreeMap, BTreeSet};

    /// Attributes that hold one id, or (the `aria-*` ones) a space-separated list of ids.
    const REFERENCES: [&str; 8] = [
        "for",
        "list",
        "form",
        "commandfor",
        "popovertarget",
        "aria-controls",
        "aria-describedby",
        "aria-labelledby",
    ];

    /// Every problem in `html`, one line each.
    pub(super) fn check(html: &str) -> Vec<String> {
        let opts = ParseOpts {
            tree_builder: TreeBuilderOpts {
                exact_errors: true,
                ..Default::default()
            },
            ..Default::default()
        };
        let dom = parse_document(RcDom::default(), opts).one(html);
        let mut problems: Vec<String> = dom
            .errors
            .borrow()
            .iter()
            .map(|e| format!("parse error: {e}"))
            .collect();
        let mut walk = Walk::default();
        walk.visit(&dom.document, &mut Vec::new());
        for (id, count) in &walk.ids {
            if *count > 1 {
                problems.push(format!("id {id:?} appears {count} times"));
            }
        }
        for (element, attr, id) in &walk.references {
            if !walk.ids.contains_key(id.as_str()) {
                problems.push(format!("<{element} {attr}={id:?}> points at no element"));
            }
        }
        for (tag, id, described) in &walk.controls {
            let labelled = id.as_ref().is_some_and(|id| {
                walk.references
                    .iter()
                    .any(|(e, a, r)| e == "label" && *a == "for" && r == id)
            });
            if !labelled {
                problems.push(format!("<{tag}> without a label{described}"));
            }
        }
        if walk.mains != 1 {
            problems.push(format!("{} <main> elements", walk.mains));
        }
        problems.extend(walk.problems);
        problems
    }

    #[derive(Default)]
    struct Walk {
        ids: BTreeMap<String, usize>,
        references: BTreeSet<(String, &'static str, String)>,
        problems: Vec<String>,
        /// Visible controls with no name of their own: tag, id, description. One is fine
        /// when a `<label for>` points at its id.
        controls: Vec<(String, Option<String>, String)>,
        mains: usize,
        /// The level of the heading before this one, in document order.
        heading: u8,
    }

    impl Walk {
        /// `open` holds the names of the elements around `node`.
        fn visit(&mut self, node: &Handle, open: &mut Vec<String>) {
            let NodeData::Element {
                name,
                attrs,
                template_contents,
                ..
            } = &node.data
            else {
                for child in node.children.borrow().iter() {
                    self.visit(child, open);
                }
                return;
            };
            let tag = name.local.to_string();
            let attrs: Vec<(String, String)> = attrs
                .borrow()
                .iter()
                .map(|a| (a.name.local.to_string(), a.value.to_string()))
                .collect();
            let attr = |name: &str| attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v);
            if let Some(id) = attr("id") {
                *self.ids.entry(id.clone()).or_default() += 1;
            }
            for reference in REFERENCES {
                // `<label for>` and `<output for>` take ids; so does `form=` on a control, but
                // `<form>` itself has no such attribute.
                let Some(value) = attr(reference) else {
                    continue;
                };
                for id in value.split_ascii_whitespace() {
                    self.references
                        .insert((tag.clone(), reference, id.to_string()));
                }
            }
            let interactive = match tag.as_str() {
                "a" => attr("href").is_some(),
                "input" => attr("type").is_none_or(|t| t != "hidden"),
                "button" | "select" | "textarea" | "details" | "iframe" | "embed" => true,
                _ => false,
            };
            if interactive {
                for outer in ["a", "button", "summary"] {
                    if open.iter().any(|o| o == outer) {
                        self.problems
                            .push(format!("<{tag}> inside <{outer}>{}", describe(&attrs)));
                    }
                }
            }
            if tag == "form" && open.iter().any(|o| o == "form") {
                self.problems
                    .push(format!("<form> inside <form>{}", describe(&attrs)));
            }
            if tag == "main" {
                self.mains += 1;
            }
            if let Some(level) = tag.strip_prefix('h').and_then(|l| l.parse::<u8>().ok()) {
                if self.heading != 0 && level > self.heading + 1 {
                    self.problems.push(format!(
                        "<{tag}> follows <h{}>{}",
                        self.heading,
                        describe(&attrs)
                    ));
                }
                self.heading = level;
            }
            let control = match tag.as_str() {
                "input" => attr("type").is_none_or(|t| {
                    !["hidden", "submit", "button", "reset", "image"].contains(&t.as_str())
                }),
                "select" | "textarea" => true,
                _ => false,
            };
            let named = ["aria-label", "aria-labelledby", "title"]
                .iter()
                .any(|a| attr(a).is_some_and(|v| !v.trim().is_empty()));
            if control && !named && !open.iter().any(|o| o == "label") {
                self.controls
                    .push((tag.clone(), attr("id").cloned(), describe(&attrs)));
            }
            if tag == "img" && attr("alt").is_none() {
                self.problems
                    .push(format!("<img> without alt{}", describe(&attrs)));
            }
            open.push(tag);
            for child in node.children.borrow().iter() {
                self.visit(child, open);
            }
            if let Some(contents) = template_contents.borrow().as_ref() {
                self.visit(contents, open);
            }
            open.pop();
        }
    }

    /// ` (id=.., class=..)` to find the element by, or nothing.
    fn describe(attrs: &[(String, String)]) -> String {
        let keep: Vec<String> = attrs
            .iter()
            .filter(|(k, _)| k == "id" || k == "class" || k == "href" || k == "name")
            .map(|(k, v)| format!("{k}={v:?}"))
            .collect();
        if keep.is_empty() {
            String::new()
        } else {
            format!(" ({})", keep.join(", "))
        }
    }
}

/// `docs/llms.txt`, `docs/llms-full.txt` and `docs/components/*.md` are what
/// `crate::llms::files` makes from the sources, with no stale component file left over.
#[test]
fn llms_files_are_in_step_with_the_sources() {
    let docs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs");
    let files = crate::llms::files();
    for (path, text) in &files {
        let on_disk = std::fs::read_to_string(docs.join(path)).unwrap_or_default();
        assert!(
            on_disk == *text,
            "docs/{path} is stale: run `cargo run -p demo -- spec write`"
        );
    }
    let mut listed: Vec<String> = std::fs::read_dir(docs.join("components"))
        .unwrap()
        .map(|e| format!("components/{}", e.unwrap().file_name().to_string_lossy()))
        .collect();
    listed.sort();
    let mut made: Vec<String> = files
        .iter()
        .map(|f| f.0.clone())
        .filter(|p| p.starts_with("components/"))
        .collect();
    made.sort();
    assert_eq!(listed, made, "run `cargo run -p demo -- spec write`");
    let full = &files[1].1;
    for c in loco_ui::props() {
        assert!(
            full.contains(&format!("## Props of `{}`", c.builder)) || c.props.is_empty(),
            "{}",
            c.builder
        );
    }
    assert!(
        full.contains("`loco_ui::dialog`") && full.contains("**Fallback:**"),
        "the doc headers are in"
    );
    assert!(!full.contains("](crate::"), "rustdoc links are plain text");
}

/// The server answers `/llms.txt`, `/llms-full.txt` and `/<component>.md`; a component page
/// asked for with `Accept: text/markdown` answers with that Markdown, a browser's `Accept`
/// still gets HTML, and both say `Vary: Accept`.
#[tokio::test]
async fn llms_files_are_served_and_pages_answer_markdown() {
    let get = |path: &'static str, accept: &'static str| async move {
        let req = Request::get(path)
            .header("accept", accept)
            .body(Body::empty())
            .unwrap();
        let res = router().oneshot(req).await.unwrap();
        let kind = res.headers()["content-type"].to_str().unwrap().to_string();
        let vary: Vec<String> = (res.headers().get_all("vary").iter())
            .map(|v| v.to_str().unwrap().to_string())
            .collect();
        let body = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        (kind, vary, String::from_utf8(body.to_vec()).unwrap())
    };
    let files = crate::llms::files();
    let (kind, _, body) = get("/llms.txt", "*/*").await;
    assert_eq!(
        (kind.as_str(), body.as_str()),
        ("text/plain; charset=utf-8", files[0].1.as_str())
    );
    assert!(body.contains("](dialog.md)") && body.contains("(llms-full.txt)"));
    let (_, _, body) = get("/llms-full.txt", "*/*").await;
    assert_eq!(body, files[1].1);
    let (kind, _, body) = get("/dialog.md", "*/*").await;
    assert!(
        kind.starts_with("text/markdown") && body.starts_with("# Dialog\n"),
        "{kind}"
    );
    let (kind, vary, body) = get("/dialog", "text/markdown, text/html;q=0.9").await;
    assert!(
        kind.starts_with("text/markdown") && body.starts_with("# Dialog\n"),
        "{kind}"
    );
    assert!(vary.iter().any(|v| v == "accept"), "{vary:?}");
    let browser = "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8";
    let (kind, vary, body) = get("/dialog", browser).await;
    assert!(
        kind.starts_with("text/html") && body.starts_with("<!DOCTYPE html>"),
        "{kind}"
    );
    assert!(vary.iter().any(|v| v == "accept"), "{vary:?}");
    let (kind, ..) = get("/", "text/markdown").await;
    assert!(
        kind.starts_with("text/html"),
        "the index is not a component page"
    );
    let names: Vec<String> = crate::snapshot::pages()
        .await
        .into_iter()
        .map(|f| f.name)
        .collect();
    for name in ["llms.txt", "llms-full.txt", "dialog.md", "auth_page.md"] {
        assert!(names.iter().any(|n| n == name), "the snapshot has {name}");
    }
}

/// Every page says what it is to a link preview: a description (on a component page, what
/// it is for), Open Graph title and description, and the mark as an inline SVG favicon, which
/// the strict CSP's `img-src 'self' data:` allows.
#[tokio::test]
async fn pages_carry_a_description_og_and_favicon() {
    let dialog = COMPONENTS
        .iter()
        .find(|c| c.href == "/dialog")
        .unwrap()
        .what;
    for (path, what) in [("/dialog", dialog), ("/", "HTML-first")] {
        let res = router()
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let csp = res.headers()["content-security-policy"]
            .to_str()
            .unwrap()
            .to_string();
        assert!(csp.contains("img-src 'self' data:"), "{csp}");
        let body = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let html = String::from_utf8(body.to_vec()).unwrap();
        let head = &html[..html.find("</head>").unwrap()];
        assert!(
            head.contains(&format!("<meta name=\"description\" content=\"{what}")),
            "{path}"
        );
        assert!(
            head.contains("<meta property=\"og:title\" content=\""),
            "{path}"
        );
        assert!(head.contains("<meta property=\"og:description\""), "{path}");
        assert!(
            head.contains("<link rel=\"icon\" href=\"data:image/svg+xml,"),
            "{path}"
        );
        assert!(head.contains("type=\"image/svg+xml\""), "{path}");
    }
}
