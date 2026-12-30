# Any server

Without a framework feature the crate depends on Maud and its own two crates only. Every
part of the Axum glue is a plain function over strings, so any server, or a program that
writes static files, can do the same in a few lines.

## Install

```toml
[dependencies]
loco-ui = { git = "https://github.com/luis-serrano-l/loco-ui" }
maud = "0.27"
```

Add `features = ["http"]` for `http::Response` answers and streamed pages.

## A page from a request

`Ui::from_request` takes the path, the query string and the `Cookie:` header, and gives the
same `ui` an Axum handler gets. `into_string()` is the HTML to send; `set_cookies()` the
`Set-Cookie` values to send with it.

```rust
use loco_ui::prelude::*;

let ui = Ui::from_request("/", "tab.intro=1", "theme=dark");
let page = ui.page("Home", lui! {
    h1 { "Hello" }
    Tabs("intro") {
        tab "First" { p { "One" } }
        tab "Second" { p { "Two" } }
    }
});
let cookies: Vec<String> = page.set_cookies().to_vec();
let html = page.into_string();
assert!(html.starts_with("<!DOCTYPE html>"));
assert!(html.contains(r#"data-theme="dark""#));
assert!(cookies.iter().all(|c| c.contains('=')));
```

## A post and a redirect

`ui.redirect(to)` is a 303 with its flash and cookies: send `location()` as the `Location`
header and each of `set_cookies()` as a `Set-Cookie`.

```rust
use loco_ui::prelude::*;

let ui = Ui::from_request("/profile", "", "");
let redirect = ui.redirect("/profile").ok("Saved.");
assert_eq!(redirect.location(), "/profile");
assert!(!redirect.set_cookies().is_empty(), "the flash travels in a cookie");
```

## The two routes

- **`GET /lui/caps?flag=<name>`**: `caps::beacon_cookie(query, secure)` gives the
  `Set-Cookie` to answer with a 204, or `None` for a 404. Send `Cache-Control: no-store`.
- **`GET /lui/enhance.js`**: the body is `enhance::served()`, as `text/javascript`. Leave it
  out and every page still works; it only makes forms and links update in place.

`loco-ui/examples/hyper_server.rs` in the repository is all of this on raw hyper: three
components, the beacon route, a post answered with Post/Redirect/Get and the script served by
hand. To use the components inside another template engine, call `.render().into_string()` on
any of them.

## What each feature adds

The crate depends on Maud alone. Axum is an optional feature, and everything it does is a
thin wrapper over plain functions on strings, so any server can do the same in a few lines:

| You need | Without a framework | With `--features http` | With `--features axum` |
|---|---|---|---|
| What the browser supports | `Caps::from_query(query)` then `Caps::from_cookie_header(cookies)` | same | `caps: Caps` extractor |
| The beacon route `GET /lui/caps?flag=x` | `caps::beacon_cookie(query, secure)` → 204 + `Set-Cookie`, or 404 | same | `caps::router()` |
| Caps, theme, tab/accordion/dialog state, query | `Ui::from_request(path, query, cookies)` | same | `ui: Ui` extractor |
| A whole page | `ui.page(title, body).into_string()`, `page.set_cookies()` | same | return the `Page` |
| Post/Redirect/Get with a flash | `ui.redirect(to).ok(msg)`: `.location()`, `.set_cookies()` | `.into_http()` → `http::Response<B>` | return the `Redirect` |
| A value kept in a cookie | | | `Saved<T>` extractor, `redirect.save(&value)` |
| Out-of-order streaming | | `Streamed::into_stream()` → chunks | `impl IntoResponse for Streamed` |
| The optional script | serve `enhance::JS` at `enhance::SCRIPT_PATH` | same | `enhance::router()` |

`loco-ui/examples/hyper_server.rs` is the whole of it on raw hyper: three components, the
beacon route, a POST answered with PRG, the script served by hand. `.into_string()` on any
component gives the HTML to another template engine.
