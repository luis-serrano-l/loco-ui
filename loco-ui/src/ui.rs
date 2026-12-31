//! # Ui
//!
//! The one value a handler needs: the browser's [`Caps`], the [`Theme`] from its cookie and
//! the [`UiState`] (with the flash). Every component starts from it, so a route reads like the
//! page it describes:
//!
//! ```rust
//! use loco_ui::prelude::*;
//!
//! let ui = Ui::from_request("/account", "dialog=delete-account", "lui-flash=Saved.");
//! let page = ui.page("Account", html! {
//!     (ui.dialog("Delete account")
//!         .title("Delete account?")
//!         .danger()
//!         .confirm("Delete", "/account/delete")
//!         .body(html! { p { "This cannot be undone." } }))
//! });
//! let html = page.into_string();
//! assert!(html.contains("Saved.") && html.contains(" open>"), "the flash shows and ?dialog= opens it");
//! ```
//!
//! The page shows a pending flash at the top of the body by itself; place `(ui.flash())`
//! (or [`Ui::toasts`]) in the body to show it somewhere else, or with its setters.
//!
//! A component is a builder that renders where `html!` splices it. The id, the caps, the open
//! state and where a form returns to all come from `ui`; a setter is needed only for what the
//! page says differently.
//!
//! **Responses.** [`Ui::page`] is the whole document; as an Axum response it also writes back
//! the UI state the query changed and clears a flash it showed. [`Ui::redirect`] answers a
//! form post (Post/Redirect/Get) with a flash and, with the `axum` feature, values kept in a
//! cookie (`Saved`).
//!
//! **Any server.** [`Ui::from_request`] takes the path, the query string and the whole
//! `Cookie:` header, and `Ui::from(caps)` works where there is no request at all. The `axum`
//! feature adds the extractor and the `IntoResponse` impls.

use std::ops::Deref;

use maud::{Markup, Render};

use crate::{
    Caps, Theme, UiState,
    cookie::SetCookie,
    flash::{Level, stack},
    i18n::{self, Dir, Strings, Text},
    layout::{Doc, Look, Sheet, Tokens},
    state::{FLASH_COOKIE, decode, encode},
    theme::THEME_COOKIE,
};

/// Caps, theme and UI state for one request.
#[derive(Clone, Debug, Default)]
pub struct Ui {
    /// What the browser supports.
    pub caps: Caps,
    /// The theme from the `theme` cookie, `Auto` without one.
    pub theme: Theme,
    /// Query and `lui-ui` cookie state, and the flash.
    pub state: UiState,
    /// The visitor's language: its texts and tag ([`crate::i18n`]).
    pub strings: &'static Strings,
    /// Whether the `lui-lang` cookie chose the language (then `Accept-Language` does not).
    lang_from_cookie: bool,
    /// `?dir=rtl` or `?dir=ltr`, over the language's own direction.
    dir: Option<Dir>,
    /// Every query parameter, decoded, in order: what components read their own input from.
    params: Vec<(String, String)>,
    /// The app's own look, applied by [`Ui::page`].
    look: Option<&'static Look>,
    /// This request's own tokens, over the look's ([`Ui::tokens`]).
    tokens: Option<Box<Tokens>>,
    /// The ids of the `lui-dismiss-<id>` cookies: banners and alerts closed for good.
    dismissed: Vec<String>,
    /// The visitor's today, set by the app ([`Ui::with_today`]); UTC from the clock without.
    today: Option<crate::calendar::Date>,
}

/// A request with no state: only what the browser supports.
impl From<Caps> for Ui {
    fn from(caps: Caps) -> Ui {
        Ui {
            caps,
            ..Ui::default()
        }
    }
}

impl Ui {
    /// Build from a raw request: path, query string and the whole `Cookie:` header value.
    /// Caps come from `?caps=` first, then the beacon cookies.
    pub fn from_request(path: &str, query: &str, cookie_header: &str) -> Ui {
        let theme = cookie_header
            .split(';')
            .filter_map(|pair| pair.trim().split_once('='))
            .find(|(k, _)| *k == THEME_COOKIE)
            .map_or(Theme::Auto, |(_, v)| Theme::parse(v));
        let lang = cookie_header
            .split(';')
            .filter_map(|pair| pair.trim().split_once('='))
            .find(|(k, _)| *k == i18n::LANG_COOKIE)
            .map(|(_, v)| v);
        let strings = i18n::choose(lang, "");
        let params: Vec<(String, String)> = query
            .split('&')
            .filter(|p| !p.is_empty())
            .map(|p| p.split_once('=').unwrap_or((p, "")))
            .map(|(k, v)| (decode(k).into_owned(), decode(v).into_owned()))
            .collect();
        // `dir` is also a sort direction's name (`asc`, `desc`): only the two writing
        // directions count.
        let dir = (params.iter())
            .filter(|(k, _)| k == "dir")
            .find_map(|(_, v)| Dir::parse(v));
        Ui {
            dir,
            strings,
            lang_from_cookie: lang.is_some_and(|l| strings.lang().eq_ignore_ascii_case(l.trim())),
            caps: Caps::from_query(query)
                .unwrap_or_else(|| Caps::from_cookie_header(cookie_header)),
            theme,
            state: UiState::from_request(path, query, cookie_header),
            params,
            look: None,
            tokens: None,
            dismissed: cookie_header
                .split(';')
                .filter_map(|pair| pair.trim().split_once('='))
                .filter_map(|(k, _)| k.strip_prefix(crate::banner::DISMISS_COOKIE))
                .map(str::to_string)
                .collect(),
            today: None,
        }
    }

    /// Whether the banner or alert `id` was dismissed: its `lui-dismiss-<id>` cookie is set
    /// (by the form [`crate::banner::DISMISS_PATH`] answers).
    pub fn dismissed(&self, id: &str) -> bool {
        self.dismissed.iter().any(|d| d == id)
    }

    /// Pick the language from an `Accept-Language` header, unless the `lui-lang` cookie
    /// already did. The Axum extractor calls it; other servers pass the header themselves.
    pub fn accept_language(mut self, header: &str) -> Ui {
        if !self.lang_from_cookie {
            self.strings = i18n::choose(None, header);
        }
        self
    }

    /// Mark the request as HTTPS, so every cookie this request writes is `Secure`. The Axum
    /// extractor does it from the request ([`crate::caps::is_https`]); other servers call it.
    pub fn secure(mut self, secure: bool) -> Ui {
        self.state = self.state.secure(secure);
        self
    }

    /// Render every page of this request under the app's [`Look`]: its tokens and CSS. The Axum
    /// extractor does it when the request carries one (`Look::layer`, feature `axum`); other servers call it.
    pub fn look(mut self, look: &'static Look) -> Ui {
        self.look = Some(look);
        self
    }

    /// Render every page of this request under `tokens`, over the [`Look`]'s: a theme that
    /// changes per request, such as a tenant's palette read from a database.
    ///
    /// ```rust
    /// use loco_ui::{layout::{Palette, Tokens}, prelude::*};
    /// let brand = String::from("#0f766e");
    /// let light = Palette { primary: brand.into(), ..Tokens::DEFAULT.light };
    /// let ui = Ui::default().tokens(Tokens { light, ..Tokens::DEFAULT });
    /// assert!(ui.page("T", html! {}).into_string().contains("--lui-primary: light-dark(#0f766e,"));
    /// ```
    pub fn tokens(mut self, tokens: Tokens) -> Ui {
        self.tokens = Some(Box::new(tokens));
        self
    }

    /// Today for this request: what [`Ui::with_today`] set (the visitor's day in their time
    /// zone), else today in UTC from the server's clock. Calendars and date pickers mark it.
    pub fn today(&self) -> crate::calendar::Date {
        self.today.unwrap_or_else(crate::calendar::Date::today)
    }

    /// Set today for this request: the app knows the visitor's time zone (a profile setting,
    /// a cookie) and the server's UTC day would be wrong near midnight; a test pins a day.
    ///
    /// ```rust
    /// use loco_ui::{calendar::Date, prelude::*};
    /// let day = Date::parse("2026-09-24").unwrap();
    /// let ui = Ui::default().with_today(day);
    /// assert_eq!(ui.today(), day);
    /// assert!(ui.calendar("due").render().into_string().contains("September 2026"));
    /// ```
    pub fn with_today(mut self, date: crate::calendar::Date) -> Ui {
        self.today = Some(date);
        self
    }

    /// The look this request renders under, if any.
    #[cfg(feature = "http")]
    pub(crate) fn current_look(&self) -> Option<&'static Look> {
        self.look
    }

    /// Whether the request was HTTPS: an app adds `; Secure` to its own cookies when it is.
    pub fn is_secure(&self) -> bool {
        self.state.is_secure()
    }

    /// The visitor's language tag, as `<html lang>` says it.
    pub fn lang(&self) -> &'static str {
        self.strings.lang()
    }

    /// Which way the page runs, as `<html dir>` says it: `?dir=rtl` or `?dir=ltr` when the
    /// query has one, else the language's own ([`Strings::dir`]).
    ///
    /// ```rust
    /// use loco_ui::{i18n::Dir, prelude::*};
    /// assert_eq!(Ui::from_request("/", "", "").dir(), Dir::Ltr);
    /// let ui = Ui::from_request("/", "dir=rtl", "");
    /// assert_eq!(ui.dir(), Dir::Rtl);
    /// assert!(ui.page("RTL", html! {}).into_string().contains(r#"<html lang="en" dir="rtl""#));
    /// ```
    pub fn dir(&self) -> Dir {
        self.dir.unwrap_or(self.strings.dir())
    }

    /// The app's own text `key` ([`Strings::with_custom`]) in the visitor's language, else
    /// in the app's default language, else `key` itself, so a missing text shows.
    ///
    /// ```rust
    /// use loco_ui::i18n::{self, Strings};
    /// use loco_ui::prelude::*;
    /// static ENGLISH: Strings = Strings::ENGLISH.with_custom(&[("notes.pinned", "Pinned"), ("notes.new", "New note")]);
    /// static SPANISH: Strings = Strings::new("es").with_custom(&[("notes.pinned", "Fijada")]);
    /// static LANGUAGES: [&Strings; 2] = [&ENGLISH, &SPANISH];
    /// i18n::languages(&LANGUAGES);
    /// let ui = Ui::from_request("/", "", "lui-lang=es");
    /// assert_eq!(ui.text_key("notes.pinned"), "Fijada");
    /// assert_eq!(ui.text_key("notes.new"), "New note");
    /// assert_eq!(ui.text_key("notes.gone"), "notes.gone");
    /// ```
    pub fn text_key<'a>(&self, key: &'a str) -> &'a str {
        (self.strings.custom(key))
            .or_else(|| i18n::default_strings().custom(key))
            .unwrap_or(key)
    }

    /// The counted text's form for `n` in the visitor's language ([`Strings::count`]).
    pub fn count(&self, text: Text, n: u64) -> String {
        self.strings.count(text, n)
    }

    /// `n` with the visitor's language's separators ([`Strings::number`]).
    pub fn format_number(&self, n: f64) -> String {
        self.strings.number(n)
    }

    /// A component text in the visitor's language, its placeholders filled.
    pub fn fill(&self, text: Text, args: &[&dyn std::fmt::Display]) -> String {
        self.strings.fill(text, args)
    }

    /// Every query parameter of the request, in order: what a `.get()` form fills itself from.
    pub(crate) fn query_slice(&self) -> &[(String, String)] {
        &self.params
    }

    /// The first value of the query parameter `key`.
    pub fn param(&self, key: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// Every query parameter as `(key, value)`, in order: for keys a component names by a
    /// prefix (a table's column filters, `q.<id>.<column>`).
    pub(crate) fn query_pairs(&self) -> impl Iterator<Item = (&str, &str)> {
        self.params.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }

    /// Every value of the query parameter `key`, in order (`?sel=a&sel=b`).
    pub fn params<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a str> + 'a {
        self.params
            .iter()
            .filter(move |(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// Every query parameter as `(key, value)`, in order: what a component rebuilds a link
    /// from when it drops one value of a repeated key.
    pub(crate) fn param_pairs(&self) -> impl Iterator<Item = (&str, &str)> {
        (self.params.iter()).map(|(k, v)| (k.as_str(), v.as_str()))
    }

    /// Every value of the query parameter `key`, in order, for a key built on the spot
    /// (`tags[]`): [`Ui::params`] with the key borrowed only while it runs.
    pub(crate) fn param_values(&self, key: &str) -> Vec<&str> {
        (self.params.iter())
            .filter(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
            .collect()
    }

    /// This page's URL with the query parameter `key` set to `value` (added last when absent)
    /// and every other parameter kept in order: a link that changes one thing, the way the
    /// calendar's month links and the table's "Edit" links are built.
    ///
    /// ```rust
    /// use loco_ui::prelude::*;
    /// let ui = Ui::from_request("/orders", "sort=date&page=2", "");
    /// assert_eq!(ui.link_with("page", "3"), "/orders?sort=date&page=3");
    /// assert_eq!(ui.link_with("q", "late fee"), "/orders?sort=date&page=2&q=late%20fee");
    /// assert_eq!(ui.link_without("page"), "/orders?sort=date");
    /// ```
    pub fn link_with(&self, key: &str, value: &str) -> String {
        self.link_changing(key, Some(value))
    }

    /// This page's URL without the query parameter `key` (the path alone when nothing is left).
    pub fn link_without(&self, key: &str) -> String {
        self.link_changing(key, None)
    }

    fn link_changing(&self, key: &str, value: Option<&str>) -> String {
        let kept = (self.params.iter())
            .filter(|(k, _)| k != key)
            .map(|(k, v)| (k.as_str(), v.as_str()));
        crate::href(self.state.path(), kept.chain(value.map(|v| (key, v))))
    }

    /// A whole page titled `title` in this request's theme. A flash a [`Ui::redirect`] left
    /// shows at the top of `body` unless `body` already shows it (`ui.flash()` placed
    /// elsewhere, with its setters, or as [`Ui::toasts`]).
    pub fn page(&self, title: &str, body: Markup) -> Page {
        let shown = |body: &Markup| {
            let html = body.0.as_str();
            html.contains(r#"class="lui-flash""#) || html.contains(r#"class="lui-toasts""#)
        };
        let body = if self.state.flash().is_some() && !shown(&body) {
            maud::html! { (self.flash()) (body) }
        } else {
            body
        };
        let page = Page {
            caps: self.caps,
            theme: self.theme,
            strings: self.strings,
            dir: self.dir(),
            title: title.into(),
            tokens: None,
            head: None,
            linked: false,
            subset: None,
            body,
            cookies: self.state.set_cookies().into(),
            css: Box::default(),
            script: true,
            status: 200,
        };
        let page = match self.look {
            Some(look) => {
                // The default tokens are in the stylesheet already: no second copy.
                let page = if look.tokens == Tokens::DEFAULT {
                    page
                } else {
                    page.tokens(&look.tokens)
                };
                let page = (look.css.iter()).fold(page, |p, css| p.css(css));
                match look.header {
                    Some(header) => page.header(header()),
                    None => page,
                }
            }
            None => page,
        };
        match &self.tokens {
            Some(tokens) => page.tokens(tokens),
            None => page,
        }
    }

    /// Post/Redirect/Get: a `303 See Other` to `to`. Add messages with [`Redirect::flash`]
    /// and friends; they show on the next page through [`Ui::flash`] or [`Ui::toasts`].
    pub fn redirect(&self, to: &str) -> Redirect {
        Redirect {
            to: to.to_string(),
            messages: Vec::new(),
            cookies: Vec::new(),
            secure: self.is_secure(),
        }
    }

    /// The `Set-Cookie` values to send back; see [`UiState::set_cookies`].
    pub fn set_cookies(&self) -> Vec<String> {
        self.state.set_cookies()
    }
}

impl Deref for Ui {
    type Target = Caps;

    fn deref(&self) -> &Caps {
        &self.caps
    }
}

/// A whole HTML document, made by [`Ui::page`]. Renders the layout (head, stylesheet, header,
/// `<main>`, beacons, the optional script); as an Axum response it also carries the
/// `Set-Cookie` values of the request's state.
#[derive(Clone, Debug)]
pub struct Page {
    caps: Caps,
    strings: &'static Strings,
    dir: Dir,
    theme: Theme,
    title: Box<str>,
    tokens: Option<Box<Tokens>>,
    // Boxed where rarely set so `Result<Redirect, Page>` stays under clippy's
    // `result_large_err` limit (128 bytes). The header rides in the same box.
    head: Option<Box<Head>>,
    body: Markup,
    cookies: Box<[String]>,
    // A boxed slice, not a `Vec`: 8 bytes fewer, for the limit above.
    css: Box<[&'static str]>,
    script: bool,
    status: u16,
    // The sheet as two small fields, not a `Sheet`, to stay under the 128 bytes above.
    linked: bool,
    subset: Option<&'static &'static str>,
}

impl Page {
    /// Answer `422 Unprocessable Content`: the form comes back with its messages, so a POST
    /// handler returns `Result<Redirect, Page>`, `Ok` for Post/Redirect/Get and
    /// `Err(page.invalid())` for the form again.
    ///
    /// ```rust
    /// use loco_ui::prelude::*;
    /// let ui = Ui::default();
    /// let page = ui.page("Sign up", html! { p { "Check the fields." } }).invalid();
    /// assert_eq!(page.status(), 422);
    /// assert_eq!(ui.page("Sign up", html! {}).status(), 200);
    /// ```
    pub fn invalid(mut self) -> Self {
        self.status = 422;
        self
    }

    /// The HTTP status this page answers with: 200, or 422 after [`Page::invalid`].
    pub fn status(&self) -> u16 {
        self.status
    }

    /// Leave out the enhancement script: the page is exactly what Blitz renders, and
    /// `enhance::csp` (feature `axum`) answers it with `script-src 'none'`
    /// ([`crate::enhance::CSP_NO_SCRIPT`]).
    pub fn without_script(mut self) -> Self {
        self.script = false;
        self
    }

    /// Whether the page carries the enhancement script tag.
    pub fn has_script(&self) -> bool {
        self.script
    }

    /// Add a stylesheet to this page's `<head>`, after the library's: a component of your own
    /// ships its `CSS` const this way (see `docs/components.md`). Call it once per component;
    /// each is minified and inlined once.
    pub fn css(mut self, css: &'static str) -> Self {
        if !self.css.contains(&css) {
            let mut list = std::mem::take(&mut self.css).into_vec();
            list.push(css);
            self.css = list.into_boxed_slice();
        }
        self
    }

    /// Show `header` above `<main>`, after the skip link. A page has none until this or the
    /// [`Look`] sets one.
    pub fn header(mut self, header: Markup) -> Self {
        self.head_mut().header = Some(header);
        self
    }

    fn head_mut(&mut self) -> &mut Head {
        self.head.get_or_insert_with(Box::default)
    }

    /// `<meta name="description">`: the sentence a search result or a link preview shows.
    ///
    /// ```rust
    /// use loco_ui::prelude::*;
    /// let html = Ui::default()
    ///     .page("Dialog", html! {})
    ///     .description("A modal with no script.")
    ///     .canonical("https://example.com/dialog")
    ///     .icon("/favicon.svg")
    ///     .meta("theme-color", "#5b5bd6")
    ///     .og("title", "Dialog")
    ///     .link_rel("alternate", "/dialog.md")
    ///     .stylesheet("/app.css")
    ///     .head(html! { meta name="robots" content="noindex"; })
    ///     .into_string();
    /// assert!(html.contains(r#"<meta name="description" content="A modal with no script.">"#));
    /// assert!(html.contains(r#"<link rel="canonical" href="https://example.com/dialog">"#));
    /// assert!(html.contains(r#"<link rel="icon" href="/favicon.svg" type="image/svg+xml">"#));
    /// assert!(html.contains(r##"<meta name="theme-color" content="#5b5bd6">"##));
    /// assert!(html.contains(r#"<meta property="og:title" content="Dialog">"#));
    /// assert!(html.contains(r#"<link rel="alternate" href="/dialog.md">"#));
    /// assert!(html.contains(r#"<link rel="stylesheet" href="/app.css">"#));
    /// assert!(html.contains(r#"<meta name="robots" content="noindex"></head>"#));
    /// ```
    pub fn description(mut self, text: &str) -> Self {
        self.head_mut().description = Some(text.into());
        self
    }

    /// `<link rel="canonical">`: the one URL this page should be known by.
    pub fn canonical(mut self, href: &str) -> Self {
        self.head_mut().canonical = Some(href.into());
        self
    }

    /// `<link rel="icon">`, the tab's icon. An `.svg` file or an SVG `data:` URI gets
    /// `type="image/svg+xml"`; [`crate::enhance::CSP`] allows `img-src data:`, so an inline
    /// SVG works under it.
    pub fn icon(mut self, href: &str) -> Self {
        self.head_mut().icon = Some(href.into());
        self
    }

    /// One `<meta name content>`; call it once per name.
    pub fn meta(mut self, name: &str, content: &str) -> Self {
        self.head_mut().meta.push((name.into(), content.into()));
        self
    }

    /// One Open Graph `<meta property="og:…">`, `property` without the `og:` prefix
    /// (`.og("title", ..)`, `.og("image", ..)`).
    pub fn og(mut self, property: &str, content: &str) -> Self {
        self.head_mut().og.push((property.into(), content.into()));
        self
    }

    /// One `<link rel href>` of any other kind: `prev` and `next` for a paged list (see
    /// [`crate::pagination::Pagination::link_rels`]), `alternate`, `manifest`, `preload`.
    ///
    /// ```rust
    /// use loco_ui::prelude::*;
    /// let ui = Ui::default();
    /// let html = ui.page("Page 2", html! {}).link_rel("prev", "/list?page=1").into_string();
    /// assert!(html.contains(r#"<link rel="prev" href="/list?page=1">"#));
    /// ```
    pub fn link_rel(mut self, rel: &str, href: &str) -> Self {
        self.head_mut().links.push((rel.into(), href.into()));
        self
    }

    /// Link an app's own stylesheet after the library's. A cross-origin one needs its origin
    /// in your `style-src`.
    pub fn stylesheet(mut self, href: &str) -> Self {
        self.head_mut()
            .links
            .push(("stylesheet".into(), href.into()));
        self
    }

    /// Anything else for `<head>`, written last in it. The escape hatch: what a setter above
    /// covers belongs there.
    pub fn head(mut self, markup: Markup) -> Self {
        let head = self.head_mut();
        head.extra = Some(match head.extra.take() {
            Some(before) => maud::html! { (before) (markup) },
            None => markup,
        });
        self
    }

    /// Render under other [`Tokens`] (a palette is a value, see `docs/theming.md`).
    pub fn tokens(mut self, tokens: &Tokens) -> Self {
        self.tokens = Some(Box::new(tokens.clone()));
        self
    }

    /// Link the stylesheet (`<link rel="stylesheet" href="/lui.css?v=…">`) instead of
    /// inlining it: the browser caches it across pages, each page is about 120 KB smaller,
    /// and [`crate::enhance::csp`] answers it without `'unsafe-inline'` for `<style>`
    /// elements (the token overrides and the app's CSS, still inline, go in by hash). The
    /// Axum feature's [`crate::enhance::router`] serves the file.
    ///
    /// ```rust
    /// use loco_ui::prelude::*;
    /// let html = Ui::default().page("T", html! {}).linked_stylesheet().into_string();
    /// assert!(html.contains(r#"<link rel="stylesheet" href="/lui.css?v="#) && !html.contains("<style>"));
    /// ```
    pub fn linked_stylesheet(mut self) -> Self {
        self.linked = true;
        self
    }

    /// Inline only the CSS of `components`, plus the layout and the primitives every page
    /// needs ([`crate::Component::BASE`]), instead of the whole stylesheet: see
    /// [`crate::stylesheet_for`]. A component left out renders unstyled, so list every one
    /// the page shows.
    ///
    /// ```rust
    /// use loco_ui::{Component, prelude::*};
    /// let ui = Ui::default();
    /// let html = ui.page("T", html! { (ui.dialog("Hi")) }).subset(&[Component::Dialog]).into_string();
    /// assert!(html.contains(".lui-dialog") && !html.contains(".lui-kanban"));
    /// ```
    pub fn subset(mut self, components: &[crate::Component]) -> Self {
        self.subset = Some(crate::subset_sheet(components));
        self
    }

    /// The `'sha256-…'` sources of the `<style>` elements this page inlines, for a
    /// `style-src` of your own; [`crate::enhance::csp`] uses them for a linked page.
    pub fn style_hashes(&self) -> Vec<String> {
        (self.doc().styles().iter())
            .map(|(_, text)| crate::enhance::csp_hash(text))
            .collect()
    }

    /// Whether the stylesheet is linked ([`Page::linked_stylesheet`]).
    pub fn is_linked(&self) -> bool {
        self.linked
    }

    fn doc(&self) -> Doc<'_> {
        Doc {
            caps: &self.caps,
            strings: self.strings,
            dir: self.dir,
            title: &self.title,
            theme: self.theme,
            tokens: self.tokens.as_deref(),
            css: &self.css,
            header: self.head.as_ref().and_then(|h| h.header.as_ref()),
            head: self.head.as_deref(),
            script: self.script,
            sheet: match (self.linked, self.subset) {
                (true, _) => Sheet::Linked,
                (false, Some(css)) => Sheet::Subset(css),
                (false, None) => Sheet::Inline,
            },
        }
    }

    /// The `Set-Cookie` values this page sends: changed UI state, and the shown flash cleared.
    pub fn set_cookies(&self) -> &[String] {
        &self.cookies
    }

    /// The document as a string, for any server.
    pub fn into_string(self) -> String {
        self.render().into_string()
    }
}

impl Render for Page {
    fn render(&self) -> Markup {
        self.doc().render(self.body.clone())
    }
}

/// What a [`Page`] rarely carries, boxed together: its header and what its setters add to
/// `<head>` (description, canonical, icon, meta, Open Graph, links, raw markup).
#[derive(Clone, Debug, Default)]
pub(crate) struct Head {
    header: Option<Markup>,
    description: Option<Box<str>>,
    canonical: Option<Box<str>>,
    icon: Option<Box<str>>,
    meta: Vec<(Box<str>, Box<str>)>,
    og: Vec<(Box<str>, Box<str>)>,
    links: Vec<(Box<str>, Box<str>)>,
    extra: Option<Markup>,
}

impl Head {
    /// What goes right after the title: description, canonical, icon, meta and Open Graph.
    pub(crate) fn meta(&self) -> Markup {
        let svg = |href: &str| href.ends_with(".svg") || href.starts_with("data:image/svg+xml");
        maud::html! {
            @if let Some(text) = &self.description { meta name="description" content=(text); }
            @if let Some(href) = &self.canonical { link rel="canonical" href=(href); }
            @if let Some(href) = &self.icon { link rel="icon" href=(href) type=[svg(href).then_some("image/svg+xml")]; }
            @for (name, content) in &self.meta { meta name=(name) content=(content); }
            @for (property, content) in &self.og { meta property={ "og:" (property) } content=(content); }
        }
    }

    /// What goes after the library's styles: the links (an app's stylesheets win over the
    /// library's) and the raw markup.
    pub(crate) fn links(&self) -> Markup {
        maud::html! {
            @for (rel, href) in &self.links { link rel=(rel) href=(href); }
            @if let Some(extra) = &self.extra { (extra) }
        }
    }
}

/// A `303 See Other` answering a form post, made by [`Ui::redirect`]. Messages ride along in
/// the one-shot `lui-flash` cookie; each call adds one, and they show stacked in call order.
#[derive(Clone, Debug)]
pub struct Redirect {
    to: String,
    messages: Vec<(Level, String)>,
    cookies: Vec<String>,
    secure: bool,
}

impl Redirect {
    /// A neutral message.
    pub fn flash(self, message: &str) -> Self {
        self.say(Level::Info, message)
    }

    /// Something worked.
    pub fn ok(self, message: &str) -> Self {
        self.say(Level::Ok, message)
    }

    /// Worked, but look at this.
    pub fn warn(self, message: &str) -> Self {
        self.say(Level::Warn, message)
    }

    /// Something failed: announced at once and never faded.
    pub fn danger(self, message: &str) -> Self {
        self.say(Level::Danger, message)
    }

    fn say(mut self, level: Level, message: &str) -> Self {
        self.messages.push((level, message.to_string()));
        self
    }

    /// Send one more `Set-Cookie` value with the redirect.
    pub fn cookie(mut self, set_cookie: String) -> Self {
        self.cookies.push(set_cookie);
        self
    }

    /// Where the browser goes next.
    pub fn location(&self) -> &str {
        &self.to
    }

    /// A cookie for this answer, `Secure` when the request was HTTPS: what `save`, `theme`
    /// and `lang` write through.
    pub(crate) fn set_cookie<'a>(&self, cookie: SetCookie<'a>) -> SetCookie<'a> {
        cookie.secure(self.secure)
    }

    /// Every `Set-Cookie` value: the flash first, then the rest in call order.
    pub fn set_cookies(&self) -> Vec<String> {
        let flash = (!self.messages.is_empty()).then(|| {
            let pairs: Vec<(Level, &str)> = self
                .messages
                .iter()
                .map(|(l, m)| (*l, m.as_str()))
                .collect();
            let text = match pairs.as_slice() {
                [(Level::Info, m)] => m.to_string(),
                _ => stack(&pairs),
            };
            let text = encode(&text);
            self.set_cookie(SetCookie::new(FLASH_COOKIE, &text, 60))
                .to_string()
        });
        flash
            .into_iter()
            .chain(self.cookies.iter().cloned())
            .collect()
    }

    /// As an `http::Response` with an empty body, for any server built on the `http` crate.
    #[cfg(feature = "http")]
    pub fn into_http<B: From<String>>(self) -> http::Response<B> {
        use http::{HeaderValue, header};
        let mut response = http::Response::new(B::from(String::new()));
        *response.status_mut() = http::StatusCode::SEE_OTHER;
        // A target with a control character (say from `?next=/%0A`) is no header value: go home.
        let location = HeaderValue::try_from(&self.to).unwrap_or(HeaderValue::from_static("/"));
        response.headers_mut().insert(header::LOCATION, location);
        for cookie in self.set_cookies() {
            if let Ok(value) = HeaderValue::try_from(cookie) {
                response.headers_mut().append(header::SET_COOKIE, value);
            }
        }
        response
    }
}

#[cfg(feature = "axum")]
pub(crate) use axum_glue::is_https;

#[cfg(feature = "axum")]
mod axum_glue {
    use super::{Look, Page, Redirect, Ui};
    use axum::{
        extract::FromRequestParts,
        http::{HeaderValue, header, request::Parts},
        response::{Html, IntoResponse, IntoResponseParts, Response, ResponseParts},
    };
    use maud::Render;

    /// A thin wrapper over [`Ui::from_request`] that first refuses a cross-site post
    /// ([`crate::cookie::same_origin`]) with `403 Forbidden`, so no handler taking `Ui` runs
    /// for a form another site submitted. A handler without `Ui` is not checked.
    impl<S: Send + Sync> FromRequestParts<S> for Ui {
        type Rejection = Response;

        async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Ui, Self::Rejection> {
            let header = |name: &str| parts.headers.get(name).and_then(|v| v.to_str().ok());
            let host = header("x-forwarded-host")
                .or(header("host"))
                .or(parts.uri.authority().map(|a| a.as_str()));
            if !crate::cookie::same_origin(
                parts.method.as_str(),
                host,
                header("origin"),
                header("sec-fetch-site"),
            ) {
                let body = "<!doctype html><title>Refused</title><p>This form was sent from another site, so it was refused. Go back, reload the page and send it again.</p>";
                return Err((axum::http::StatusCode::FORBIDDEN, Html(body)).into_response());
            }
            let cookies = parts
                .headers
                .get_all(header::COOKIE)
                .iter()
                .filter_map(|v| v.to_str().ok())
                .collect::<Vec<_>>()
                .join("; ");
            let accept = parts
                .headers
                .get(header::ACCEPT_LANGUAGE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("");
            let ui = Ui::from_request(parts.uri.path(), parts.uri.query().unwrap_or(""), &cookies)
                .accept_language(accept)
                .secure(is_https(parts));
            Ok(match parts.extensions.get::<&'static Look>() {
                Some(look) => ui.look(look),
                None => ui,
            })
        }
    }

    impl Look {
        /// The layer that gives every request this look, read by the [`Ui`] extractor:
        /// `router.layer(LOOK.layer())` with `LOOK` a `static`.
        pub fn layer(&'static self) -> axum::Extension<&'static Look> {
            axum::Extension(self)
        }
    }

    /// [`crate::caps::is_https`] of a request: its URI scheme, `X-Forwarded-Proto`, `Forwarded`.
    pub(crate) fn is_https(parts: &Parts) -> bool {
        let header = |name: &str| parts.headers.get(name).and_then(|v| v.to_str().ok());
        crate::caps::is_https(
            parts.uri.scheme_str(),
            header("x-forwarded-proto"),
            header("forwarded"),
        )
    }

    /// Returning `(ui, response)` persists changed state and clears the flash.
    impl IntoResponseParts for Ui {
        type Error = std::convert::Infallible;

        fn into_response_parts(self, parts: ResponseParts) -> Result<ResponseParts, Self::Error> {
            self.state.into_response_parts(parts)
        }
    }

    fn with_cookies(mut response: Response, cookies: impl IntoIterator<Item = String>) -> Response {
        for cookie in cookies {
            if let Ok(value) = HeaderValue::try_from(cookie) {
                response.headers_mut().append(header::SET_COOKIE, value);
            }
        }
        response
    }

    impl IntoResponse for Page {
        fn into_response(self) -> Response {
            let mut response = Html(self.render().into_string()).into_response();
            *response.status_mut() =
                axum::http::StatusCode::from_u16(self.status).unwrap_or(axum::http::StatusCode::OK);
            if !self.script {
                // For `enhance::csp`: this page may be served under `script-src 'none'`.
                response.extensions_mut().insert(crate::enhance::NoScript);
            }
            if self.is_linked() {
                // For `enhance::csp`: no inline stylesheet, so `<style>` needs no 'unsafe-inline'.
                let hashes = self.style_hashes().join(" ");
                response
                    .extensions_mut()
                    .insert(crate::enhance::StyleHashes(hashes));
            }
            with_cookies(response, self.cookies)
        }
    }

    impl IntoResponse for Redirect {
        fn into_response(self) -> Response {
            self.into_http()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Cap;

    #[cfg(feature = "http")]
    #[test]
    fn a_redirect_to_a_control_character_goes_home() {
        let ui = Ui::from_request("/", "", "");
        let response = ui.redirect("/\n").into_http::<String>();
        assert_eq!(response.status(), 303);
        assert_eq!(response.headers()[http::header::LOCATION], "/");
    }

    #[test]
    fn page_fits_in_a_result_err_under_clippys_limit() {
        // A newer clippy than the one run locally fails `Result<Redirect, Page>` past 128 bytes.
        assert!(
            std::mem::size_of::<Page>() < 128,
            "{}",
            std::mem::size_of::<Page>()
        );
    }

    #[test]
    fn one_value_carries_caps_theme_state_and_flash() {
        let ui = Ui::from_request("/t", "tab.t=1&caps=popover", "theme=light; lui-ui=open.f=2");
        assert!(
            ui.has(Cap::Popover) && !ui.has(Cap::Invokers),
            "?caps= wins and Deref reaches Caps"
        );
        assert_eq!(
            (ui.theme, ui.state.tab("t"), ui.state.open("f")),
            (Theme::Light, 1, Some(2))
        );
        let q = Ui::from_request("/", "q=a+b&sel=x&sel=y%2Cz", "");
        assert_eq!(
            (q.param("q"), q.params("sel").collect::<Vec<_>>()),
            (Some("a b"), vec!["x", "y,z"])
        );
        let bare = Ui::from_request("/", "", "");
        assert_eq!(bare.theme, Theme::Auto);
        assert_eq!(bare.caps, Caps::from_cookie_header(""));
    }

    #[test]
    fn a_page_carries_the_state_it_changed() {
        let ui = Ui::from_request("/t", "tab.t=1", "theme=dark; lui-flash=Saved.");
        let page = ui.page("T", maud::html! { p { "body" } });
        assert_eq!(
            page.set_cookies().len(),
            2,
            "tab.t remembered, the flash cleared"
        );
        let html = page.tokens(&Tokens::default()).into_string();
        assert!(
            html.contains(r#"data-theme="dark""#)
                && html.contains("<title>T</title>")
                && html.contains("lui-tokens")
        );
    }

    #[test]
    fn a_page_shows_a_pending_flash_once() {
        let ui = Ui::from_request("/t", "", "lui-flash=Saved.");
        let count = |body: Markup| {
            let html = ui.page("T", body).into_string();
            html.matches(r#"class="lui-flash""#).count()
                + html.matches(r#"class="lui-toasts""#).count()
        };
        assert_eq!(count(maud::html! { p { "body" } }), 1, "shown by the page");
        assert_eq!(
            count(maud::html! { p { "x" } (ui.flash().dismiss()) }),
            1,
            "the body's own"
        );
        assert_eq!(count(maud::html! { (ui.toasts()) }), 1, "as toasts");
        let none = Ui::default()
            .page("T", maud::html! { p { "body" } })
            .into_string();
        assert!(!none.contains("lui-flash\""), "no message, no banner");
    }

    #[test]
    fn redirect_messages_stack_in_call_order() {
        let ui = Ui::default();
        let plain = ui.redirect("/s").flash("Saved.");
        assert_eq!(
            plain.set_cookies(),
            ["lui-flash=Saved.; Path=/; Max-Age=60; SameSite=Lax"]
        );
        let two = ui
            .redirect("/s")
            .ok("Saved.")
            .warn("Look.")
            .cookie("x=1".into());
        let cookies = two.set_cookies();
        assert!(
            cookies[0].starts_with("lui-flash=ok%3ASaved.%0Awarn%3ALook.") && cookies[1] == "x=1"
        );
        assert!(ui.redirect("/s").set_cookies().is_empty());
    }
}
