//! Every demo route through Blitz: layout assertions plus a PNG under `target/shots/` (not tracked).

use loco_ui_test::Page;

const MODERN: &str = "lui-cap-probed=1; lui-cap-invokers=1; lui-cap-anchor=1; lui-cap-details_content=1; lui-cap-view_transitions=1; lui-cap-popover=1; lui-cap-light_dark=1; lui-cap-streaming_dsd=1; lui-cap-base_select=1; lui-cap-interest_invokers=1";
const OLD: &str = "lui-cap-probed=1";

fn shot(page: &mut Page, name: &str) {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../target/shots");
    page.screenshot(format!("{dir}/{name}.png")).unwrap();
}

/// The same index under the second palette from `docs/theming.md`: `index-alt.png` next to
/// `index-modern.png` is the proof that a theme is a value passed to `Page::tokens`.
#[tokio::test]
async fn index_under_another_palette() {
    let mut page = Page::render(demo::router(), "/components?palette=linen", MODERN).await;
    assert!(
        page.exists("style.lui-tokens"),
        "Page::tokens emits the token overrides"
    );
    assert!(page.is_visible("h1"));
    shot(&mut page, "index-alt");
}

/// The index is a gallery: every group (one list each, as many as the sidebar's headings) has
/// a component rendered live on a stage, with a box, not just its name.
#[tokio::test]
async fn every_group_on_the_index_has_a_live_component() {
    let page = Page::render_at(demo::router(), "/components", MODERN, 1280, 900).await;
    let groups = page.count(".lui-index > ul");
    // The components sidebar heads its overview link "Components" (M42), then one per group.
    let headings =
        page.count(".lui-site-nav .lui-sidebar[aria-label=Components] .lui-sidebar-heading");
    assert_eq!(groups + 1, headings);
    assert!(groups >= 10, "{groups} groups");
    for i in 1..=groups {
        let live = format!(".lui-index > ul:nth-of-type({i}) .lui-index-stage > [class*='lui-']");
        assert!(
            page.is_visible(&live),
            "group {i}: no live component on its stage"
        );
    }
    assert!(
        page.is_visible(".lui-index-stage .lui-dialog > .lui-button"),
        "a dialog shows its trigger"
    );
}

/// The sidebar lists every component beside the page from 60rem, the current one marked, and
/// folds into a `<details>` above the page on a phone. Shots at 1280 and 420 wide.
#[tokio::test]
async fn the_sidebar_is_a_column_when_wide_and_folds_when_narrow() {
    for path in ["/components", "/dialog"] {
        let name = if path == "/components" {
            "index"
        } else {
            "dialog"
        };
        let mut wide = Page::render_at(demo::router(), path, MODERN, 1280, 900).await;
        let nav = wide
            .bbox(".lui-site-nav .lui-sidebar")
            .expect("the sidebar");
        let main = wide.bbox(".lui-site-main").unwrap();
        assert!(
            nav.x + nav.width <= main.x,
            "{path}: the sidebar is beside the page: {nav:?} {main:?}"
        );
        assert!(
            main.width > 832.0 || path != "/components",
            "{path}: the index is wider than 52rem: {main:?}"
        );
        assert_eq!(
            wide.display(".lui-site-menu").as_deref(),
            Some("none"),
            "{path}"
        );
        assert!(
            wide.is_visible(&format!(".lui-sidebar a[aria-current=page][href='{path}']")),
            "{path}"
        );
        shot(&mut wide, &format!("{name}-1280"));
        let mut narrow = Page::render_at(demo::router(), path, MODERN, 420, 900).await;
        assert!(
            narrow.is_visible(".lui-site-menu summary"),
            "{path}: the fold"
        );
        assert!(
            !narrow.is_visible(".lui-site-nav .lui-sidebar"),
            "{path}: folded until opened"
        );
        let menu = narrow.bbox(".lui-site-menu").unwrap();
        assert!(
            menu.y < narrow.bbox("h1").unwrap().y,
            "{path}: the fold is above the page"
        );
        shot(&mut narrow, &format!("{name}-420"));
    }
}

/// Screenshot every route twice: as a modern browser and as one that supports nothing.
#[tokio::test]
async fn every_route_renders_and_is_captured() {
    for path in demo::PATHS {
        let name = path
            .trim_start_matches('/')
            .replace(['/', '?', '=', '.'], "-");
        let name = if name.is_empty() {
            "index".to_string()
        } else {
            name
        };
        for (suffix, cookie) in [("modern", MODERN), ("fallback", OLD)] {
            let mut page = Page::render(demo::router(), path, cookie).await;
            // Blitz has no declarative shadow DOM: see `blitz_has_no_declarative_shadow_dom`.
            let inside_shadow_root = path == "/stream" && suffix == "modern";
            if !inside_shadow_root {
                assert!(page.is_visible("h1"), "{path} ({suffix}) has no visible h1");
                assert!(
                    page.is_visible(".lui-site-header"),
                    "{path} ({suffix}) has no header"
                );
            }
            shot(&mut page, &format!("{name}-{suffix}"));
        }
    }
}

#[tokio::test]
async fn dialog_variants_follow_caps() {
    let page = Page::render(demo::router(), "/dialog", MODERN).await;
    assert!(page.is_visible("button[command=show-modal]"));
    assert!(!page.exists(".lui-dialog-open"));
    assert!(!page.is_visible("dialog"), "closed dialog must not render");

    let page = Page::render(demo::router(), "/dialog", OLD).await;
    assert!(page.is_visible(".lui-dialog-open"));
    // The snippet's copy button keeps its command in every variant (hidden; the script runs it).
    assert!(!page.exists("button[command]:not([command=\"--copy\"])"));

    let page = Page::render(demo::router(), "/dialog?dialog=confirm", OLD).await;
    assert!(
        page.is_visible("dialog[open]"),
        "server-opened dialog renders"
    );
    assert_eq!(page.text("dialog h2").as_deref(), Some("Delete account?"));
    assert!(page.exists("dialog.lui-dialog-sm[aria-labelledby='confirm-title']"));
    assert!(
        page.is_visible(
            ".lui-dialog-danger form[method=post][action='/dialog/delete'] button.lui-button-danger"
        ),
        "confirm is a real form"
    );
    assert!(page.exists("form input[type=hidden][name=returns_to][value='/dialog']"));
    assert!(
        page.is_visible("a.lui-dialog-cancel[href='/dialog']")
            && page.is_visible("a.lui-dialog-close[href='/dialog']"),
        "a server-opened dialog closes through links to the page without ?dialog="
    );
    let page = Page::render(demo::router(), "/dialog?dialog=confirm", MODERN).await;
    assert!(
        page.is_visible("button[command=close][commandfor=confirm]"),
        "cancel is an invoker"
    );
    assert!(
        page.exists("dialog > .lui-dialog-close:last-child"),
        "close control is last so focus lands on the field"
    );
}

#[tokio::test]
async fn tabs_strip_and_vertical() {
    // The strip is measured on /settings: its tabs have no `.select_below()`, so the titles
    // show at every width. Blitz has no container queries and draws the narrow base, where
    // the /tabs demo shows its select instead (asserted below).
    let strip = Page::render(demo::router(), "/settings", MODERN).await;
    let first = strip.bbox("#lui-tabs-settings .lui-tabs-trigger").unwrap();
    let second = strip
        .bbox("#lui-tabs-settings .lui-tabs-trigger:nth-child(2)")
        .unwrap();
    assert!(
        (first.y - second.y).abs() < 1.0,
        "tab titles share a row: {first:?} {second:?}"
    );
    assert!(second.x > first.x + first.width - 1.0);
    let panel = strip
        .bbox("#lui-tabs-settings .lui-tabs-panel[data-state='active']")
        .unwrap();
    assert!(
        panel.y >= first.y + first.height - 2.0,
        "open panel sits below the strip: {panel:?} vs {first:?}"
    );
    let modern = Page::render(demo::router(), "/tabs?tab.demo=1", MODERN).await;
    assert!(
        modern.exists("#lui-tabs-demo .lui-tabs-panel:nth-of-type(2)[hidden]")
            && !modern.is_visible("#lui-tabs-demo .lui-tabs-panel:nth-of-type(2)"),
        "closed panel hidden"
    );
    assert_eq!(
        modern
            .text("#lui-tabs-demo .lui-tabs-trigger[aria-current] .lui-tabs-badge")
            .as_deref(),
        Some("3")
    );
    assert!(
        modern.exists("#lui-tabs-demo .lui-tabs-panel[hidden] .lui-tabs-lazy"),
        "lazy tab has no body until opened"
    );
    assert!(modern.exists("#lui-tabs-demo .lui-tabs-trigger[data-state='active'] .lui-tabs-mark[style*='view-transition-name: lui-tabs-demo']"), "only the chip carries the name");
    let mark = strip
        .bbox("#lui-tabs-settings .lui-tabs-trigger[data-state='active'] .lui-tabs-mark")
        .unwrap();
    let open_title = strip
        .bbox("#lui-tabs-settings .lui-tabs-trigger[data-state='active']")
        .unwrap();
    // The mark is shadcn's active-tab chip: it fills the open title inside the pill's padding.
    assert!(
        (mark.width - open_title.width).abs() < 1.0
            && (mark.height - open_title.height).abs() < 1.0
            && (mark.x - open_title.x).abs() < 1.0,
        "chip fills the open title inside the pill: {mark:?} {open_title:?}"
    );
    let list = strip.bbox("#lui-tabs-settings .lui-tabs-list").unwrap();
    assert!(
        (first.x - list.x - 3.0).abs() < 1.0,
        "the pill pads its titles by 3px: {first:?} {list:?}"
    );
    // The narrow base: the select stands in for the titles. The browser check proves the
    // titles come back from 30rem.
    assert!(modern.exists("#lui-tabs-demo form.lui-tabs-select select[name='tab.demo'] option[value='1'][selected]") && modern.is_visible("#lui-tabs-demo .lui-tabs-select"), "the select shows in the narrow base");
    assert!(
        !modern.is_visible("#lui-tabs-demo .lui-tabs-list"),
        "and the titles give way to it"
    );
    let lazy = Page::render(demo::router(), "/tabs?tab.demo=2", MODERN).await;
    assert!(
        lazy.is_visible("#lui-tabs-demo .lui-tabs-panel[data-state='active'] p"),
        "lazy tab rendered once open"
    );
    let side_first = modern.bbox("#lui-tabs-side .lui-tabs-trigger").unwrap();
    let side_second = modern
        .bbox("#lui-tabs-side .lui-tabs-trigger:nth-child(2)")
        .unwrap();
    let side_panel = modern
        .bbox("#lui-tabs-side .lui-tabs-panel[data-state='active']")
        .unwrap();
    assert!(
        side_second.y > side_first.y + side_first.height - 1.0,
        "vertical titles stack"
    );
    // The narrow base stacks the panel under the titles; the browser check proves it sits
    // beside them from 30rem.
    assert!(
        side_panel.y >= side_second.y + side_second.height - 1.0
            && (side_panel.x - side_first.x).abs() < 2.0,
        "vertical panel sits under the titles in the narrow base: {side_panel:?} {side_first:?}"
    );

    // Without any capability the markup is the same strip.
    let old = Page::render(demo::router(), "/settings", OLD).await;
    let first = old.bbox("#lui-tabs-settings .lui-tabs-trigger").unwrap();
    let second = old
        .bbox("#lui-tabs-settings .lui-tabs-trigger:nth-child(2)")
        .unwrap();
    assert!(
        (first.y - second.y).abs() < 1.0,
        "the same strip: {first:?} {second:?}"
    );
}

#[tokio::test]
async fn accordion_multi_open_with_controls_and_nesting() {
    let page = Page::render(
        demo::router(),
        "/accordion?open.faq=0,2&open.faq-more=0",
        MODERN,
    )
    .await;
    assert_eq!(
        page.count("#lui-accordion-faq > .lui-accordion-item[data-state='open']"),
        2,
        "two sections open at once"
    );
    assert_eq!(
        page.count("#lui-accordion-faq > .lui-accordion-item > .lui-accordion-body[hidden]"),
        1,
        "the closed section's body is hidden"
    );
    assert!(
        page.exists("#lui-accordion-faq-more > .lui-accordion-item[data-state='open']"),
        "nested group is open"
    );
    assert!(
        page.is_visible("#lui-accordion-faq-more"),
        "nested accordion sits inside the open third section"
    );
    assert_eq!(
        page.text(".lui-accordion-controls a:first-child")
            .as_deref(),
        Some("Expand all")
    );
    assert!(
        page.exists(
            ".lui-accordion-controls a[href='/accordion?open.faq=0%2C1%2C2&open.faq-more=0']"
        ),
        "expand all links to every index and keeps the nested key"
    );
    assert!(
        page.exists(".lui-accordion-controls a[href='/accordion?open.faq=&open.faq-more=0']"),
        "collapse all sets the key to nothing, explicitly, so the cookie cannot reopen them"
    );
    assert!(page.exists("#lui-accordion-faq > .lui-accordion-item:nth-of-type(2) > a[aria-expanded='false'][href='/accordion?open.faq=0%2C1%2C2&open.faq-more=0']"), "a closed title adds itself to the list");
    assert!(page.exists("#lui-accordion-faq > .lui-accordion-item:nth-of-type(1) > a[aria-expanded='true'][href='/accordion?open.faq=2&open.faq-more=0']"), "an open title removes itself");
    assert!(
        page.is_visible(
            "#lui-accordion-faq > .lui-accordion-item:nth-of-type(2) .lui-accordion-summary"
        ),
        "summary line shows on a closed section"
    );
    assert!(
        !page.is_visible(
            "#lui-accordion-faq > .lui-accordion-item:nth-of-type(1) > a .lui-accordion-summary"
        ),
        "summary line hidden once open"
    );
    assert!(
        page.is_visible(
            "#lui-accordion-faq > .lui-accordion-item:nth-of-type(1) .lui-accordion-icon"
        )
    );
    let outer = page
        .bbox("#lui-accordion-faq > .lui-accordion-item:nth-of-type(3) > a")
        .unwrap();
    let inner = page
        .bbox("#lui-accordion-faq-more > .lui-accordion-item:nth-of-type(1) > a")
        .unwrap();
    assert!(
        inner.x > outer.x + 8.0 && inner.y > outer.y + outer.height,
        "nested titles are indented below the outer title: {inner:?} {outer:?}"
    );
}

#[tokio::test]
async fn combobox_chips_results_and_create_row() {
    let page = Page::render(demo::router(), "/combobox?q=ru&sel=Zig", MODERN).await;
    assert_eq!(
        page.count(".lui-combobox-chip"),
        1,
        "one chip for the selection"
    );
    assert!(
        page.exists(".lui-combobox-chip input[type=hidden][name=sel][value=Zig]"),
        "the chip rides along with the next search"
    );
    assert!(
        page.exists(".lui-combobox-chip a[href='/combobox?q=ru'][aria-label='Remove Zig']"),
        "the chip's link removes it"
    );
    assert!(
        page.exists("datalist optgroup[label=Systems] option[value=Rust]"),
        "grouped suggestions"
    );
    assert_eq!(
        page.count(".lui-combobox-list > li"),
        2,
        "Rust and Ruby match"
    );
    assert!(
        page.exists(".lui-combobox-list a[href='/combobox?q=ru&sel=Zig&sel=Rust']"),
        "a result adds itself after the selection"
    );
    assert!(page.exists("#q-results[aria-live=polite]"));
    assert_eq!(
        page.text(".lui-combobox-status").as_deref(),
        Some("2 matches")
    );
    let chip = page.bbox(".lui-combobox-chip").unwrap();
    let input = page.bbox("main input[type=search]").unwrap();
    assert!(
        (chip.y + chip.height / 2.0 - (input.y + input.height / 2.0)).abs() < 6.0
            && chip.x < input.x,
        "chip sits on the input's row, before it: {chip:?} {input:?}"
    );

    let none = Page::render(demo::router(), "/combobox?q=elixir&sel=Zig", MODERN).await;
    assert_eq!(
        none.text(".lui-combobox-status").as_deref(),
        Some("No matches.")
    );
    assert!(
        none.exists(
            "form.lui-combobox-create[action='/combobox/new'] input[name=name][value=elixir]"
        ),
        "create row posts the text"
    );
    assert!(
        none.exists("form.lui-combobox-create input[name=sel][value=Zig]"),
        "and keeps the selection"
    );
    assert!(none.is_visible("form.lui-combobox-create button"));
    let picked = Page::render(demo::router(), "/combobox?q=zig&sel=Zig", MODERN).await;
    assert!(
        picked.exists(".lui-combobox-chosen") && !picked.exists(".lui-combobox-chosen a"),
        "an already selected result is not a link"
    );
}

#[tokio::test]
async fn popover_variants() {
    let modern = Page::render(demo::router(), "/popover", MODERN).await;
    assert!(modern.is_visible("button[popovertarget]"));
    assert!(
        !modern.is_visible("nav[popover]"),
        "closed popover is hidden"
    );
    assert_eq!(
        modern.count("#lui-menu-account [role=menuitem]"),
        7,
        "links, submenu button, action and the disabled link"
    );
    assert!(
        modern.exists("#lui-menu-account .lui-popover-heading")
            && modern.count("#lui-menu-account .lui-popover-sep") == 2
    );
    assert!(
        modern.exists("#lui-menu-account a[aria-disabled=true]:not([href])"),
        "disabled link has no href"
    );
    assert!(
        modern.exists(
            "#lui-menu-account form[method=post][action='/popover/signout'] button.lui-popover-danger"
        ),
        "action is a post form"
    );
    assert!(
        modern.exists("#lui-menu-account nav#lui-menu-account-theme[popover]")
            && modern.exists("#lui-menu-account button[popovertarget=lui-menu-account-theme]"),
        "submenu is a nested popover"
    );
    assert!(modern.exists("#lui-menu-account kbd.lui-popover-kbd"));
    assert!(
        modern.exists(".lui-popover-end nav#lui-menu-more[popover]"),
        "placement class"
    );
    let old = Page::render(demo::router(), "/popover", OLD).await;
    assert!(old.is_visible(".lui-popover-details summary"));
    assert!(
        !old.is_visible(".lui-popover-details nav"),
        "closed details hides the menu"
    );
    assert!(
        old.exists("details#lui-menu-account details#lui-menu-account-theme"),
        "submenu is a nested details"
    );
}

#[tokio::test]
async fn settings_flash_and_form_values() {
    let cookie = format!(
        "{MODERN}; lui-flash=ok%3ASettings%20saved.%0Awarn%3ANo%20releases.%0Adanger%3AReserved.; lui-settings=name%3DAda%26notify%3Dtrue; lui-ui=tab.settings=1"
    );
    let page = Page::render(demo::router(), "/settings", &cookie).await;
    assert_eq!(
        page.text(".lui-flash-ok .lui-flash-text").as_deref(),
        Some("Settings saved.")
    );
    assert!(page.is_visible(".lui-flash"));
    // Stacked in order, one per level, danger announced as an alert, each with a dismiss link.
    let (ok, warn, danger) = (
        page.bbox(".lui-flash-ok").unwrap(),
        page.bbox(".lui-flash-warn").unwrap(),
        page.bbox(".lui-flash-danger").unwrap(),
    );
    assert!(
        ok.y + ok.height <= warn.y + 1.0 && warn.y + warn.height <= danger.y + 1.0,
        "messages stack top to bottom"
    );
    assert!(
        page.exists(".lui-flash-danger[role=alert]") && page.exists(".lui-flash-ok[role=status]")
    );
    assert!(
        page.exists(".lui-flash-ok.lui-flash-auto")
            && !page.exists(".lui-flash-danger.lui-flash-auto"),
        "only calm levels auto-hide"
    );
    assert!(page.exists(".lui-flash-warn a.lui-flash-dismiss[href='/settings']"));
    assert!(page.is_visible(".lui-flash-dismiss"));
    assert!(
        page.is_visible("input[type=checkbox][name=notify]"),
        "notifications tab is open"
    );
    assert!(
        !page.is_visible("input[name=name][id]"),
        "profile tab is closed"
    );
    let flash = page.bbox(".lui-flash").unwrap();
    let tabs = page.bbox(".lui-tabs").unwrap();
    assert!(
        flash.y + flash.height <= tabs.y + 1.0,
        "flash sits above the tabs"
    );
}

#[tokio::test]
async fn caps_table_lists_every_flag() {
    let page = Page::render(demo::router(), "/caps", MODERN).await;
    assert_eq!(page.count(".lui-caps-table tbody tr"), 10);
    assert_eq!(page.count(".lui-yes"), 10);
    let old = Page::render(demo::router(), "/caps", OLD).await;
    assert_eq!(old.count(".lui-no"), 9);
    assert!(!old.exists(".lui-caps"), "probed browser gets no beacons");
    let fresh = Page::render(demo::router(), "/caps", "").await;
    assert_eq!(
        fresh.count(".lui-cap"),
        10,
        "unknown browser gets one beacon per flag"
    );
}

/// Documented limitation (FINDINGS.md, M4): Blitz parses `<template>` as inert and does not
/// attach declarative shadow roots, so a DSD page has no rendered body. The fallback variant
/// of the same page renders fully. When this test fails, Blitz has gained DSD: drop the
/// exception in `every_route_renders_and_is_captured`.
#[tokio::test]
async fn blitz_has_no_declarative_shadow_dom() {
    let dsd = Page::render(demo::router(), "/stream", MODERN).await;
    assert!(dsd.html.contains("<template shadowrootmode=\"open\">"));
    assert!(
        !dsd.is_visible("h1"),
        "Blitz now renders declarative shadow DOM; update the tests"
    );
    let fallback = Page::render(demo::router(), "/stream", OLD).await;
    assert!(fallback.is_visible("h1"));
    assert_eq!(fallback.count(".lui-stream-section"), 3);
    let boxes: Vec<_> = (1..=3)
        .map(|i| {
            fallback
                .bbox(&format!(".lui-stream-section:nth-of-type({i})"))
                .unwrap()
        })
        .collect();
    assert!(
        boxes[0].y < boxes[1].y && boxes[1].y < boxes[2].y,
        "sections stack in document order"
    );
}

#[tokio::test]
async fn table_sort_links_and_pages() {
    let page = Page::render(
        demo::router(),
        "/table?sort.files=-size&q.files=a&per.files=5&page.files=2&cols.files=name,size",
        MODERN,
    )
    .await;
    assert_eq!(
        page.count(".lui-table thead th a:not(.lui-table-then)"),
        2,
        "every visible column header is a sort link"
    );
    assert!(
        page.exists("th[aria-sort=descending] a[href*='sort.files=size&']"),
        "sorted column flips direction"
    );
    assert!(
        page.exists(
            "th a[href*='sort.files=name'][href*='q.files=a'][href*='per.files=5'][href*='cols.files=name%2Csize']"
        ),
        "other links keep filter, page size and columns"
    );
    assert_eq!(
        page.count("#lui-table-files tbody tr"),
        5,
        "one page of rows"
    );
    assert!(
        !page.exists("th a[href*='sort.files=kind']"),
        "the hidden column has no header"
    );
    assert!(
        page.exists(".lui-table-cols a[aria-pressed=false][href*='cols.files=name%2Csize%2Ckind']"),
        "the chooser links to showing Kind again"
    );
    assert!(
        page.exists(".lui-table-cols a[aria-pressed=true][href*='cols.files=size']"),
        "and to hiding Name"
    );
    assert!(page.exists("a.lui-table-csv[download][href='/table.csv?sort.files=-size&q.files=a&per.files=5&cols.files=name%2Csize']"), "CSV link carries the whole state");
    assert_eq!(
        page.count("tbody input[type=checkbox][name=row][form='lui-table-files-bulk']"),
        5,
        "a checkbox per row, owned by the bulk form"
    );
    assert!(page.exists("form#lui-table-files-bulk[method=post][action^='/table/bulk?sort.files=-size'] button[name=action][value=archive]"));
    assert_eq!(
        page.count("tbody .lui-table-menu .lui-popover"),
        5,
        "a menu per row"
    );
    assert_eq!(
        page.count("tbody details.lui-table-detail"),
        5,
        "a detail block per row"
    );
    assert!(
        !page.is_visible("tbody details.lui-table-detail .lui-table-detail-body"),
        "detail closed by default"
    );
    let size_head = page.bbox("th.lui-table-num").unwrap();
    let size_cell = page.bbox("tbody tr td.lui-table-num").unwrap();
    assert!(
        (size_head.x + size_head.width - (size_cell.x + size_cell.width)).abs() < 2.0,
        "numeric cells end where their header ends: {size_head:?} {size_cell:?}"
    );
    assert!(
        page.exists("colgroup col[style*='width: 7rem']"),
        "column width in the colgroup"
    );
    assert!(page.is_visible(".lui-site-main a[aria-current=page]"));
    assert_eq!(
        page.text(".lui-site-main a[aria-current=page]").as_deref(),
        Some("2")
    );
    assert!(
        page.exists("a[rel=prev][href*='page.files=1'][href*='cols.files=name%2Csize']")
            && page.exists("a[rel=next][href*='page.files=3']")
    );
    assert_eq!(
        page.text(".lui-paged-table-range").as_deref(),
        Some("6–10 of 21")
    );
    assert!(page.exists("select[name='per.files'] option[value='5'][selected]"));
    assert!(
        page.exists(".lui-paged-table-per input[name='cols.files'][value='name,size']"),
        "the page-size form keeps the columns"
    );
    assert!(
        page.exists("a.lui-paged-table-end[href*='page.files=1']")
            && page.exists("a.lui-paged-table-end[href*='page.files=5']"),
        "first and last links"
    );
    assert!(
        page.exists(
            ".lui-paged-table-jump input[type=number][name='page.files'][max='5'][value='2']"
        ),
        "jump-to-page form"
    );
    assert!(
        page.exists(".lui-paged-table-jump input[type=hidden][name='per.files'][value='5']"),
        "the jump keeps the page size"
    );
    assert!(page.is_visible(".lui-paged-table-jump button"));

    // 36 files at 5 a page is 8 pages: page 5 numbers 1 … 4 5 6 7 8.
    let long = Page::render(
        demo::router(),
        "/table?page.files=5",
        "lui-cap-probed=1; lui-ui=per.files=5",
    )
    .await;
    assert_eq!(
        long.text(".lui-paged-table-range").as_deref(),
        Some("21–25 of 36"),
        "page size from the lui-ui cookie"
    );
    assert_eq!(
        long.count(".lui-paged-table-gap"),
        1,
        "one ellipsis before the current page's neighbours"
    );
    assert!(
        long.exists("a.lui-paged-table-end[href='/table?per.files=5&page.files=8']"),
        "Last names the remembered size"
    );
    let rows = page.bbox(".lui-table tbody").unwrap();
    let nav = page.bbox(".lui-paged-table-nav").unwrap();
    assert!(
        nav.y >= rows.y + rows.height - 1.0,
        "pager sits under the rows: {nav:?} vs {rows:?}"
    );
    // Blitz paints sticky header cells at the viewport top (FINDINGS.md); the row still exists.
    assert!(page.exists(".lui-table thead th"));

    let empty = Page::render(demo::router(), "/table?q.files=zzz", MODERN).await;
    assert_eq!(
        empty.text(".lui-table-empty").as_deref(),
        Some("No files match this filter.")
    );
    let loading = Page::render(demo::router(), "/table?loading=1", MODERN).await;
    assert!(
        loading.exists("tbody[aria-busy=true]") && loading.count("tr.lui-table-skeleton") == 3,
        "loading body is marked busy and drawn as skeleton rows"
    );
}

/// `/swap`: the controls that name a target sit outside every swap root, and the page is
/// still complete without the script (count shown, list rendered from the cookie).
#[tokio::test]
async fn swap_targets_render_without_script() {
    let page = Page::render(
        demo::router(),
        "/swap?n=3",
        "lui-cap-probed=1; lui-notes=note%3Done%26note%3Dtwo",
    )
    .await;
    assert_eq!(page.text("#count").as_deref(), Some("3"));
    assert_eq!(page.count("#log li"), 2);
    assert_eq!(
        page.text("#note-count").as_deref(),
        Some("2"),
        "the count is plain markup on the full page"
    );
    assert!(page.exists("a[data-lui-target='#count']"));
    assert!(page.exists("form[data-lui-target='#log'][data-lui-swap='append']"));
    assert!(
        !page.exists("form [data-lui=swap]"),
        "the form is not inside a root"
    );
    assert!(
        page.exists("a[data-lui-push='false'][data-lui-target='#count']"),
        "the quiet link is a plain link"
    );
    assert!(
        page.exists("form[data-lui-indicator='#saving']") && !page.is_visible("#saving"),
        "indicator hidden without the script"
    );
    assert!(
        !page.exists("[data-lui-busy], [aria-busy]"),
        "nothing is busy without the script"
    );
}

/// `/counter` and `/inputs`: bounds switch the stepper off, the pair shares one track, presets
/// and opacity sit beside the picker, and a long select gets a filter box and groups.
#[tokio::test]
async fn counter_and_inputs() {
    let top = Page::render(
        demo::router(),
        "/counter",
        &format!("{MODERN}; lui-count=n%3D20"),
    )
    .await;
    assert!(
        top.exists(".lui-counter button[value=inc][disabled]")
            && !top.exists(".lui-counter button[value=dec][disabled]"),
        "+ is off at the maximum"
    );
    assert!(top.is_visible(
        ".lui-counter input[type=number][name=value][min='0'][max='20'][step='2'][value='20']"
    ));
    assert_eq!(
        top.text(".lui-counter-bounds").as_deref(),
        Some("0 to 20, in steps of 2")
    );

    let page = Page::render(demo::router(), "/inputs", &format!("{MODERN}; lui-inputs=size%3Dl%26volume%3D40%26accent%3D%2523b3261e%26accent-alpha%3D60%26price_min%3D10%26price_max%3D90%26country%3Djp")).await;
    let (lo, hi) = (
        page.bbox("#f-price_min").unwrap(),
        page.bbox("#f-price_max").unwrap(),
    );
    assert!(
        (lo.x - hi.x).abs() < 1.0 && (lo.y - hi.y).abs() < 1.0 && (lo.width - hi.width).abs() < 1.0,
        "both thumbs on one track: {lo:?} {hi:?}"
    );
    assert_eq!(page.text("output[for=f-price_min]").as_deref(), Some("10"));
    assert_eq!(page.count(".lui-color-presets button"), 5);
    assert!(
        page.exists(".lui-color-presets button[aria-pressed=true][value='#b3261e']"),
        "the saved colour is the pressed preset"
    );
    assert_eq!(
        page.text(".lui-color code").as_deref(),
        Some("#b3261e99"),
        "opacity 60% in the code"
    );
    assert!(page.exists(".lui-color input[type=range][name=accent-alpha][value='60']"));
    assert_eq!(page.count("#f-country optgroup"), 3, "grouped countries");
    assert!(page.exists("#f-country option[value=jp][selected]"));
    assert!(
        page.is_visible(".lui-select-search input[name=country-q]")
            && page.exists(".lui-select-search button[formmethod=get][formaction='/inputs']"),
        "21 options: a filter box"
    );
    assert!(
        !page.exists(".lui-select-search input[name=size-q]"),
        "3 options: none"
    );
    assert!(
        page.exists("#f-size option[value=l] .lui-select-icon"),
        "icons in options"
    );

    let filtered = Page::render(demo::router(), "/inputs?country=es&country-q=arg", MODERN).await;
    assert!(
        filtered.exists("#f-country option[value=es]")
            && filtered.exists("#f-country option[value=ar]")
            && !filtered.exists("#f-country option[value=jp]"),
        "filter keeps matches and the selected option"
    );
}

/// `/form`: groups with legends, help and counters tied to their fields, a multipart form for
/// the file field, and labels beside the fields in the inline layout.
#[tokio::test]
async fn form_groups_help_counters_and_layouts() {
    let page = Page::render(demo::router(), "/form", MODERN).await;
    assert_eq!(
        page.count("form.lui-form fieldset.lui-form-group > legend"),
        3,
        "three groups with legends"
    );
    assert!(page.exists("form.lui-form[enctype='multipart/form-data'] input[type=file][accept='image/png,image/jpeg']"), "file field makes the form multipart");
    assert_eq!(
        page.text("output.lui-field-count[for=f-bio]").as_deref(),
        Some("0 / 160")
    );
    assert!(
        page.exists("textarea#f-bio[maxlength='160'][aria-describedby='f-bio-help f-bio-count']")
    );
    assert!(
        page.exists("input[type=date][min='2026-01-01'][max='2027-12-31']")
            && page.exists("input[type=time][min='09:00'][max='17:00']")
    );
    let label = page.bbox("label[for=f-name]").unwrap();
    let input = page.bbox("#f-name").unwrap();
    assert!(
        input.y > label.y + label.height - 1.0,
        "stacked: label above the field: {label:?} {input:?}"
    );

    // Side labels come from a container query, which Blitz lacks (FINDINGS, M34): here the
    // inline form keeps the narrow base, label above; `scripts/browser-check.mjs` checks the
    // wide layout in Firefox.
    let inline = Page::render(demo::router(), "/form?layout=inline", MODERN).await;
    let label = inline.bbox("label[for=f-name]").unwrap();
    let input = inline.bbox("#f-name").unwrap();
    assert!(
        input.y > label.y + label.height - 1.0,
        "Blitz: the inline form's narrow base stacks: {label:?} {input:?}"
    );
}

#[tokio::test]
async fn wizard_marks_steps() {
    let page = Page::render(demo::router(), "/wizard?step.signup=1", MODERN).await;
    assert_eq!(page.count(".lui-steps li"), 3);
    assert_eq!(
        page.text("li[aria-current=step] .lui-steps-label")
            .as_deref(),
        Some("Newsletter (optional)")
    );
    assert!(
        page.exists(".lui-steps-done a[href='/wizard?step.signup=0']"),
        "done step links back"
    );
    assert!(
        !page.exists(".lui-steps li:nth-child(3) a"),
        "future step is not a link"
    );
    assert!(
        page.is_visible("input[type=hidden][name=step][value='1'] ~ fieldset")
            || page.is_visible(".lui-wizard-form fieldset")
    );
    assert!(page.exists("a.lui-wizard-back[href='/wizard?step.signup=0']"));
    let steps: Vec<_> = (1..=3)
        .map(|i| page.bbox(&format!(".lui-steps li:nth-child({i})")).unwrap())
        .collect();
    // A row from 30rem is a container query, which Blitz lacks (FINDINGS, M34): here the
    // narrow base, a column; `scripts/browser-check.mjs` checks the row in Firefox.
    assert!(
        steps[0].y < steps[1].y && steps[1].y < steps[2].y,
        "Blitz: steps stack in a column"
    );
    let first = Page::render(demo::router(), "/wizard", MODERN).await;
    assert_eq!(
        first
            .text("li[aria-current=step] .lui-steps-label")
            .as_deref(),
        Some("Account")
    );
    assert!(
        !first.exists(".lui-wizard-back"),
        "no Back on the first step"
    );
    assert!(
        first.is_visible("progress.lui-wizard-progress[value='0'][max='2']"),
        "progress bar"
    );
    assert!(!first.exists(".lui-wizard-resume"), "nothing to resume");
    assert!(
        page.exists(".lui-steps li:nth-child(2) small"),
        "the optional step says so"
    );
    assert!(
        page.is_visible("button[name=skip][value='1'][formnovalidate]"),
        "and can be skipped"
    );

    // Coming back to the bare path: the cookie resumes at the review, every value links back.
    let back = Page::render(
        demo::router(),
        "/wizard",
        &format!(
            "{MODERN}; lui-ui=step.signup=2; wizard=name=Ada&email=ada@example.org&digest=weekly"
        ),
    )
    .await;
    assert_eq!(
        back.text("li[aria-current=step] .lui-steps-label")
            .as_deref(),
        Some("Review")
    );
    assert!(
        back.is_visible(".lui-wizard-resume a[href='/wizard?step.signup=0']"),
        "resume notice with Start over"
    );
    assert_eq!(
        back.count(".lui-wizard-review dd a.lui-wizard-edit"),
        4,
        "an Edit link per value"
    );
    assert!(
        back.exists("a.lui-wizard-edit[aria-label='Edit Topics'][href='/wizard?step.signup=1']")
    );
    assert_eq!(
        back.text(".lui-wizard-review dd:nth-of-type(4) .lui-note")
            .as_deref(),
        Some("(skipped)")
    );
}

#[tokio::test]
async fn toasts_stack_in_the_corner() {
    let cookie = format!("{MODERN}; lui-flash=ok%3AInvite%20sent.%0Adanger%3ASync%20failed.");
    let page = Page::render(demo::router(), "/toast", &cookie).await;
    assert_eq!(page.count(".lui-toast"), 2);
    assert!(
        page.exists(".lui-toast-danger[role=alert]") && page.exists(".lui-toast-ok[role=status]")
    );
    assert!(page.exists(".lui-toast a.lui-toast-close[href='/toast']"));
    let (list, h1) = (page.bbox(".lui-toasts").unwrap(), page.bbox("h1").unwrap());
    assert!(
        list.x > h1.x + 100.0,
        "toasts sit at the right edge, out of the flow"
    );
    let empty = Page::render(demo::router(), "/toast", MODERN).await;
    assert!(!empty.exists(".lui-toasts"));
}

#[tokio::test]
async fn drawer_is_a_sidebar_when_wide_and_breadcrumbs_fold() {
    let page = Page::render(demo::router(), "/nav", MODERN).await;
    assert!(page.exists("button.lui-drawer-open[command=show-modal][commandfor=site]"));
    assert!(
        page.is_visible(".lui-drawer-panel nav a[aria-current=page]"),
        "wide viewport: the closed dialog shows as a sidebar"
    );
    assert!(
        !page.is_visible(".lui-drawer-open"),
        "wide viewport: no menu button"
    );
    let (side, content) = (
        page.bbox(".lui-drawer-panel").unwrap(),
        page.bbox(".lui-drawer-content").unwrap(),
    );
    assert!(
        side.x + side.width <= content.x + 1.0,
        "sidebar left of the content"
    );
    assert_eq!(page.count(".lui-breadcrumbs"), 3);
    assert!(page.exists(".lui-breadcrumbs li:last-child [aria-current=page]"));
    assert!(
        page.exists(".lui-breadcrumbs-fold details"),
        "the long trail folds"
    );
    assert!(
        !page.is_visible(".lui-breadcrumbs-fold ol"),
        "folded middle is closed"
    );
    let old = Page::render(demo::router(), "/nav", OLD).await;
    assert!(
        old.exists("a.lui-drawer-open[href='#site']"),
        "fallback opener is a :target link"
    );
}

#[tokio::test]
async fn stats_and_empty_state() {
    let page = Page::render(demo::router(), "/dashboard?orders=none", MODERN).await;
    assert_eq!(page.count(".lui-stage .lui-stat"), 4);
    let (a, b) = (
        page.bbox(".lui-stat-grid > :nth-child(1)").unwrap(),
        page.bbox(".lui-stat-grid > :nth-child(2)").unwrap(),
    );
    // Side by side is checked in Firefox (`scripts/browser-check.mjs`): Blitz puts `auto-fit`
    // tracks of `minmax(min(12rem, 100%), 1fr)` in one column (FINDINGS, M34).
    assert!(b.y > a.y, "Blitz: the stat cards stack");
    assert!(
        page.exists(".lui-stat-good") && page.exists(".lui-stat-bad"),
        "down_is_good flips the colour"
    );
    assert!(
        page.exists("a.lui-stat[href='/table']"),
        "a card can be a link"
    );
    assert!(page.is_visible(".lui-empty-title"));
    assert!(page.exists(".lui-empty-actions form[action='/dashboard'] button"));
    let full = Page::render(demo::router(), "/dashboard", MODERN).await;
    assert!(!full.exists(".lui-stage .lui-empty"));
}

#[tokio::test]
async fn command_palette_suggests_and_lists_matches() {
    let page = Page::render(demo::router(), "/palette?q=ta", MODERN).await;
    assert!(page.exists("button.lui-palette-open[popovertarget=cmd][accesskey=j]"));
    assert!(page.exists("#cmd[popover] input[type=search][list=cmd-list][autofocus]"));
    assert!(page.count("datalist#cmd-list option") >= 19);
    assert!(!page.is_visible("#cmd"), "the popover is closed on arrival");
    assert!(
        page.is_visible(".lui-palette-results a[href='/table']"),
        "results for a partial query"
    );
    let old = Page::render(demo::router(), "/palette?q=ta", OLD).await;
    assert!(
        old.exists("details#cmd[open] input[name=q]"),
        "fallback is an open disclosure after a search"
    );
}

#[tokio::test]
async fn table_row_edits_in_place() {
    let page = Page::render(
        demo::router(),
        "/table?per.files=5&edit.files=src/build.rs",
        MODERN,
    )
    .await;
    assert!(page.is_visible(
        ".lui-table-editing .lui-table-edit-input[name=kind][form='lui-table-files-edit']"
    ));
    assert!(page.exists("form#lui-table-files-edit[method=post][action='/table/edit'] input[name=key][value='src/build.rs']"));
    assert_eq!(
        page.count(".lui-table-edit-input"),
        1,
        "only the edited row, only its editable column"
    );
    let row = page.bbox(".lui-table-editing").unwrap();
    let other = page.bbox("tbody tr:first-child").unwrap();
    assert!(
        (row.width - other.width).abs() < 1.0,
        "the edited row keeps the table's columns"
    );
    assert!(
        page.exists("tbody tr:not(.lui-table-editing) a.lui-button[href*='edit.files=']"),
        "other rows link to their edit"
    );
}

#[tokio::test]
async fn buttons_badges_and_icons() {
    let mut page = Page::render(demo::router(), "/button?loading=1", MODERN).await;
    shot(&mut page, "button-variants");
    let bg = |sel: &str| {
        let id = page.node(sel).unwrap();
        let style = page.doc().get_node(id).unwrap().primary_styles().unwrap();
        format!("{:?}", style.clone_background_color())
    };
    let outline = page
        .bbox("main .lui-cluster > .lui-button:nth-child(2)")
        .unwrap();
    let primary = page.bbox("main .lui-button-primary").unwrap();
    assert!(
        (outline.height - 36.0).abs() < 1.0,
        "h-9 buttons: {outline:?}"
    );
    assert!(
        (primary.height - outline.height).abs() < 1.0,
        "same height in every tone"
    );
    assert_ne!(
        bg("main .lui-button-primary"),
        bg("main .lui-cluster > .lui-button:nth-child(2)"),
        "primary is filled, outline is not"
    );
    assert_ne!(
        bg("main .lui-button-danger"),
        bg("main .lui-button-primary")
    );
    // The cluster stretches nothing (align-items: center), so small and icon keep their size.
    let small = page.bbox("main .lui-button-small").unwrap();
    assert!((small.height - 32.0).abs() < 1.0, "small is h-8: {small:?}");
    let icon = page.bbox("main .lui-button-icon").unwrap();
    assert!(
        (icon.width - icon.height).abs() < 1.0,
        "an icon button is square: {icon:?}"
    );
    assert!(
        page.is_visible("main .lui-button-primary .lui-spinner"),
        "?loading=1 shows the spinner"
    );
    assert!(page.html.contains(r#"aria-busy="true" disabled"#));
    assert!(
        page.is_visible("a.lui-button[href='/']"),
        "a link can look like a button"
    );
    assert_eq!(page.count(".lui-stage .lui-badge"), 13);
    let svg = page.bbox(".lui-stage svg.lui-icon").unwrap();
    assert!(
        (svg.width - 16.0).abs() < 1.0 && (svg.height - 16.0).abs() < 1.0,
        "icons are 1rem: {svg:?}"
    );
    assert_eq!(
        page.count(".lui-stage svg.lui-icon"),
        37,
        "every icon in Icon::ALL, and two leading or trailing a button"
    );
}

#[tokio::test]
async fn fields_cards_and_layouts() {
    let mut page = Page::render(demo::router(), "/field?email=ada", MODERN).await;
    shot(&mut page, "field-error");
    assert!(
        page.is_visible("#f-email-error"),
        "the server's error shows under the field"
    );
    assert!(page.html.contains(r#"aria-describedby="f-email-error""#));
    assert!(page.is_visible("input.lui-switch[role=switch]"));
    assert_eq!(page.count(".lui-radio-group input[type=radio]"), 3);
    let (slot, input) = (
        page.bbox("#f-site-leading").unwrap(),
        page.bbox("#f-site").unwrap(),
    );
    assert!(
        slot.x + slot.width <= input.x && (slot.y - input.y).abs() < input.height,
        "the leading slot sits inside the border, left of the text"
    );

    let mut page = Page::render(demo::router(), "/card", MODERN).await;
    shot(&mut page, "card");
    // Side by side at 1000px is checked in Firefox (`scripts/browser-check.mjs`): Blitz puts
    // `auto-fill` tracks of `minmax(min(15rem, 100%), 1fr)` in one column (FINDINGS, M34).
    let (a, b) = (
        page.bbox(".lui-grid > .lui-card:nth-child(1)").unwrap(),
        page.bbox(".lui-grid > .lui-card:nth-child(2)").unwrap(),
    );
    assert!(b.y > a.y, "Blitz: the cards stack");
    let action = page.bbox(".lui-card-action").unwrap();
    let title = page.bbox(".lui-card-title").unwrap();
    assert!(
        action.x > title.x + title.width,
        "the header action sits right of the title"
    );
    let avatar = page.bbox(".lui-avatar").unwrap();
    assert!((avatar.width - 32.0).abs() < 1.0 && page.text(".lui-avatar").as_deref() == Some("AL"));

    let mut page = Page::render(demo::router(), "/layout", MODERN).await;
    shot(&mut page, "layout");
    let side = page.bbox(".lui-split-side").unwrap();
    let main = page.bbox(".lui-split-main").unwrap();
    assert!(
        (side.y - main.y).abs() < 1.0 && main.x > side.x && main.width > side.width,
        "split: side beside a wider main"
    );
    // Blitz stacks the grid's columns (FINDINGS, M34), so the gap is measured between rows;
    // columns side by side are checked in Firefox.
    let first = page.bbox(".lui-grid > :nth-child(1)").unwrap();
    let second = page.bbox(".lui-grid > :nth-child(2)").unwrap();
    assert!(
        (second.y - (first.y + first.height) - 8.0).abs() < 1.0,
        "grid.gap(2) is 8px"
    );
}

/// The showpiece setters (M30) at rest: Blitz has no `@property` and no scroll-driven
/// animations (FINDINGS.md), and paints the page once, so each effect must leave its element
/// laid out, opaque and readable, as a browser without the feature or a visitor asking for
/// reduced motion sees it.
#[tokio::test]
async fn showpieces_rest_without_their_features() {
    let opacity = |page: &Page, sel: &str| {
        let id = page.node(sel).unwrap();
        let style = page.doc().get_node(id).unwrap().primary_styles().unwrap();
        style.clone_opacity()
    };
    // Every effect above the fold on one page, for the shot.
    let ui = loco_ui::Ui::default();
    let body = loco_ui::lui! {
        Cluster {
            Button("Upgrade") primary shimmer; Button("What's new") shimmer;
            Badge("New") shimmer; Badge("Beta") outline shimmer;
        }
        Grid("14rem") {
            Card title="Plain" description="No effect." { p { "The card at rest." } }
            Card title="Beam and glow" description="beam glow" beam glow { p { "No beam, no glow." } }
            Card title="Gradient border" description="gradient_border" gradient_border { p { "Drawn in Blitz." } }
            Card title="Reveal" description="reveal" reveal { p { "Shown in place." } }
        }
        Input("key", "API key") gradient_border placeholder="sk-live-...";
        div class="lui-stat-grid" { Stat("Visitors", "12,480") delta="+8.2%" reveal; }
        Marquee("Customers") { text "Acme"; text "Globex"; text "Initech"; text "Umbrella"; }
    };
    let mut page = Page::from_html(ui.page("Showpieces", body).into_string());
    shot(&mut page, "showpieces-rest");
    for sel in [
        ".lui-card-beam",
        ".lui-card-glow",
        ".lui-card-gradient-border",
        ".lui-card-reveal",
    ] {
        assert!(page.is_visible(sel), "{sel} is laid out and visible");
        assert_eq!(opacity(&page, sel), 1.0, "{sel} is fully opaque at rest");
    }
    assert!(page.is_visible(".lui-card-reveal .lui-card-title"));
    let plain = page.bbox(".lui-card:not([class*=' '])").unwrap();
    for sel in [".lui-card-beam", ".lui-card-reveal"] {
        let b = page.bbox(sel).unwrap();
        assert!(
            (plain.width - b.width).abs() < 1.0 && (plain.height - b.height).abs() < 1.0,
            "{sel} adds no size: {plain:?} {b:?}"
        );
    }
    assert!(page.is_visible(".lui-button-shimmer.lui-button-primary"));
    assert_eq!(page.text(".lui-button-shimmer").as_deref(), Some("Upgrade"));
    assert!(page.is_visible(".lui-badge-shimmer"));
    assert!(page.is_visible("input.lui-input-gradient-border"));
    assert_eq!(opacity(&page, ".lui-stat-reveal"), 1.0);

    let mut page = Page::render(demo::router(), "/marquee", MODERN).await;
    shot(&mut page, "marquee-rest");
    assert_eq!(page.count(".lui-stage .lui-marquee"), 2);
    assert!(page.is_visible(".lui-marquee-item"));
    let first = page.bbox(".lui-marquee-item").unwrap();
    let row = page.bbox(".lui-marquee").unwrap();
    assert!(
        first.x >= row.x - 1.0,
        "the loop starts at rest, the first item at the start: {first:?} in {row:?}"
    );
    assert_eq!(page.text(".lui-marquee-item").as_deref(), Some("Acme"));
}

#[tokio::test]
async fn calendar_date_picker_upload_and_kanban() {
    let page = Page::render(
        demo::router(),
        "/calendar?month.day=2026-09&day=2026-09-17",
        MODERN,
    )
    .await;
    assert_eq!(
        page.count("#lui-calendar-day .lui-calendar-grid thead th"),
        7
    );
    let (mo, tu) = (
        page.bbox("#lui-calendar-day .lui-calendar-grid tbody tr:first-child td:nth-child(1)")
            .unwrap(),
        page.bbox("#lui-calendar-day .lui-calendar-grid tbody tr:first-child td:nth-child(2)")
            .unwrap(),
    );
    assert!(
        (mo.y - tu.y).abs() < 1.0 && tu.x > mo.x,
        "a week is one row of seven cells"
    );
    assert!(
        page.is_visible("#lui-calendar-day a.lui-calendar-picked[href*='day=2026-09-17']"),
        "the picked day is drawn"
    );
    assert!(
        page.exists("#lui-calendar-day span.lui-calendar-off[aria-disabled=true]"),
        "weekends cannot be picked"
    );
    assert!(page.exists("#lui-calendar-day a[aria-label='Next month'][href*='month.day=2026-10']"));
    assert!(
        page.is_visible("#f-due[popovertarget='f-due-calendar']"),
        "the date picker is a button with a popover"
    );
    assert!(
        !page.is_visible("#f-due-calendar"),
        "the popover starts closed"
    );

    let page = Page::render(demo::router(), "/calendar?month.due=2026-10", MODERN).await;
    assert!(
        page.is_visible(".lui-date-picker > .lui-calendar"),
        "after a month link the picker's calendar is in the page"
    );

    let page = Page::render(demo::router(), "/upload", MODERN).await;
    assert!(page.exists(
        "form[method=post][enctype='multipart/form-data'] input[type=file][name=file][multiple]"
    ));
    assert!(
        page.exists("progress[data-lui-progress][hidden]"),
        "the progress bar waits for the script"
    );
    assert!(page.is_visible(".lui-upload-drop"));

    let page = Page::render(demo::router(), "/kanban", MODERN).await;
    assert_eq!(page.count(".lui-kanban-column"), 3);
    let (a, b) = (
        page.bbox(".lui-kanban-column:nth-child(1)").unwrap(),
        page.bbox(".lui-kanban-column:nth-child(2)").unwrap(),
    );
    assert!(
        (a.y - b.y).abs() < 1.0 && b.x > a.x + a.width,
        "columns side by side"
    );
    assert!(
        page.exists(".lui-kanban-over"),
        "Doing is past its limit in the starting board"
    );
    assert!(
        page.exists(
            ".lui-kanban-column:nth-child(1) .lui-kanban-card button[name=to][value=doing]"
        )
    );
    assert!(
        !page.exists(".lui-kanban-column:nth-child(1) .lui-kanban-card button[value=todo]"),
        "no arrow off the board"
    );

    let page = Page::render(demo::router(), "/sortable", MODERN).await;
    assert_eq!(page.count(".lui-sortable-item"), 5);
    assert!(page.is_visible(".lui-sortable-item:nth-child(1) button[name=to][value='1']"));
    assert!(
        !page.exists(".lui-sortable-item:nth-child(1) button[value='0']")
            && !page.exists(".lui-sortable-item:nth-child(5) button[value='5']"),
        "no up on the first item, no down on the last"
    );
    let (first, second) = (
        page.bbox(".lui-sortable-item:nth-child(1) button[value='1']")
            .unwrap(),
        page.bbox(".lui-sortable-item:nth-child(2) button[value='2']")
            .unwrap(),
    );
    assert!(
        (first.x - second.x).abs() < 1.0,
        "the down buttons line up: an empty slot stands in for the first item's up"
    );
}

#[tokio::test]
async fn a_component_written_outside_the_library() {
    let page = Page::render(demo::router(), "/pricing?billing=yearly", MODERN).await;
    assert_eq!(
        page.count(".demo-pricing .lui-card"),
        3,
        "built from ui.card"
    );
    assert!(
        page.html.contains("<style class=\"lui-user\">")
            && page.html.matches(".demo-pricing-cta{").count() == 1,
        "Page::css inlines its CSS once"
    );
    let (a, b) = (
        page.bbox("#demo-pricing-hobby").unwrap(),
        page.bbox("#demo-pricing-pro").unwrap(),
    );
    // Side by side is checked in Firefox: Blitz stacks `ui.grid` columns (FINDINGS, M34).
    assert!(b.y > a.y, "Blitz: the tiers stack");
    assert!(
        page.exists(".demo-pricing-featured a.lui-button-primary"),
        "the featured tier's button is primary"
    );
    assert!(
        page.text("#demo-pricing-pro .demo-pricing-price")
            .unwrap()
            .contains("$120"),
        "yearly prices"
    );
    assert!(page.exists("a.lui-button[aria-current=page][href='/pricing?billing=yearly']"));
}

/// A form post through the demo router: status, the `Set-Cookie` pairs and the body.
async fn post(path: &str, cookie: &str, form: &str) -> (u16, Vec<String>, String) {
    use tower::ServiceExt;
    let req = axum::http::Request::post(path)
        .header("cookie", cookie)
        .header("content-type", "application/x-www-form-urlencoded")
        .body(axum::body::Body::from(form.to_string()))
        .unwrap();
    let res = demo::router().oneshot(req).await.unwrap();
    let status = res.status().as_u16();
    let cookies = res
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|v| v.to_str().ok()?.split(';').next().map(str::to_string))
        .collect();
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    (status, cookies, String::from_utf8_lossy(&body).into_owned())
}

/// Keeps what the server set, like a browser's cookie jar (an empty value clears).
fn jar(cookies: &mut Vec<String>, set: Vec<String>) {
    for c in set {
        let name = c.split('=').next().unwrap_or("").to_string();
        cookies.retain(|k| !k.starts_with(&format!("{name}=")));
        if !c.ends_with('=') {
            cookies.push(c);
        }
    }
}

#[tokio::test]
async fn a_whole_app_flow_with_no_script() {
    // Sign in wrong: the server answers 422 with the form, its messages beside the fields.
    let (status, _, html) = post("/app/signin", MODERN, "email=ada&password=short").await;
    assert_eq!(status, 422);
    let mut page = Page::from_html(html);
    shot(&mut page, "app-signin-errors");
    assert!(page.is_visible("#f-email-error") && page.is_visible("#f-password-error"));
    assert!(
        page.exists("input[name=email][value=ada]"),
        "the email comes back"
    );
    assert!(
        !page.html.contains("value=\"short\""),
        "the password never does"
    );

    // Sign in right: a redirect and a session cookie.
    let mut cookies = vec![MODERN.to_string()];
    let (status, set, _) = post(
        "/app/signin",
        MODERN,
        "email=ada%40example.org&password=long-enough",
    )
    .await;
    assert_eq!(status, 303);
    jar(&mut cookies, set);

    // Add a note: Post/Redirect/Get, the list shows it.
    let (status, set, _) = post("/app/notes", &cookies.join("; "), "text=Buy+milk").await;
    assert_eq!(status, 303);
    jar(&mut cookies, set);
    let page = Page::render(demo::router(), "/app/notes", &cookies.join("; ")).await;
    assert!(page.text("tbody").unwrap().contains("Buy milk") && page.html.contains("Signed in as"));

    // Edit it in place, then delete it.
    let mut page = Page::render(
        demo::router(),
        "/app/notes?edit.notes=1",
        &cookies.join("; "),
    )
    .await;
    shot(&mut page, "app-notes-edit");
    assert!(page.is_visible(".lui-table-editing .lui-table-edit-input[name=text]"));
    let (_, set, _) = post(
        "/app/notes/edit",
        &cookies.join("; "),
        "key=1&text=Buy+oat+milk&returns_to=%2Fapp%2Fnotes",
    )
    .await;
    jar(&mut cookies, set);
    let page = Page::render(demo::router(), "/app/notes", &cookies.join("; ")).await;
    assert!(page.text("tbody").unwrap().contains("Buy oat milk"));
    let (_, set, _) = post("/app/notes/delete?id=1", &cookies.join("; "), "").await;
    jar(&mut cookies, set);
    let page = Page::render(demo::router(), "/app/notes", &cookies.join("; ")).await;
    assert!(page.text("tbody").unwrap().contains("No notes yet"));
}

/// Each block lays out as a page: its parts are there and visible without script.
#[tokio::test]
async fn blocks_lay_out() {
    let checks: [(&str, &[&str]); 15] = [
        (
            "/blocks/shell",
            &[
                ".lui-app-shell-links a[aria-current=page]",
                ".lui-app-shell-links .lui-sidebar-heading",
                ".lui-app-shell-links .lui-sidebar-badge",
                ".lui-app-shell-user",
            ],
        ),
        (
            "/blocks/auth",
            &[
                ".lui-auth-card h1",
                ".lui-auth-card input[type=email]",
                ".lui-auth-footer",
            ],
        ),
        (
            "/blocks/settings",
            &[
                ".lui-settings-page-nav a",
                "#settings-email h2",
                "#settings-email input[type=email]",
            ],
        ),
        (
            "/blocks/record",
            &[
                ".lui-record-fields dt",
                ".lui-record-actions button",
                ".lui-badge-ok",
            ],
        ),
        (
            "/blocks/dashboard",
            &[".lui-dashboard .lui-stat-grid", ".lui-stat"],
        ),
        (
            "/blocks/error",
            &[".lui-error-page h1", ".lui-error-page .lui-button"],
        ),
        (
            "/no-such-page",
            &[".lui-error-page h1", ".lui-error-page-status"],
        ),
        (
            "/blocks/pricing",
            &[
                ".lui-pricing-page h1",
                ".lui-pricing-page-tier[data-featured] .lui-badge",
                ".lui-pricing-page-features li",
                ".lui-pricing-page-cta",
            ],
        ),
        (
            "/blocks/inbox",
            &[".lui-inbox-list nav", ".lui-inbox-item[data-unread]"],
        ),
        (
            "/blocks/inbox/2",
            &[".lui-inbox-detail h2", ".lui-inbox-back"],
        ),
        (
            "/blocks/invoice",
            &[
                ".lui-invoice h1",
                ".lui-invoice-party address",
                ".lui-invoice-line .lui-invoice-each",
                ".lui-invoice-due th",
            ],
        ),
        (
            "/blocks/list",
            &[
                ".lui-list-page h1",
                ".lui-list-page .lui-search",
                ".lui-list-page-filter[aria-current]",
                ".lui-list-page-count",
                ".lui-list-page-body table",
            ],
        ),
        (
            "/blocks/onboarding",
            &[
                ".lui-onboarding-progress",
                ".lui-onboarding .lui-steps",
                ".lui-onboarding .lui-card form",
                ".lui-onboarding-skip",
            ],
        ),
        (
            "/blocks/billing",
            &[
                ".lui-billing-plan-name",
                ".lui-billing-usage-item progress",
                ".lui-billing-invoice a",
                ".lui-billing-invoice-amount",
            ],
        ),
        (
            "/blocks/schedule",
            &[
                ".lui-schedule-nav a",
                ".lui-schedule-day[aria-current] h2",
                ".lui-schedule-event-time",
                ".lui-schedule-empty",
            ],
        ),
    ];
    for (path, parts) in checks {
        let status = if path == "/no-such-page" { 404 } else { 200 };
        let mut page = Page::render_expecting(demo::router(), path, MODERN, status).await;
        for part in parts {
            assert!(page.is_visible(part), "{path}: {part} is not visible");
        }
        match path {
            "/no-such-page" => shot(&mut page, "blocks-not-found"),
            "/blocks/pricing" => shot(&mut page, "blocks-pricing"),
            "/blocks/inbox/2" => shot(&mut page, "blocks-inbox"),
            "/blocks/invoice" => shot(&mut page, "blocks-invoice"),
            "/blocks/list" => shot(&mut page, "blocks-list"),
            "/blocks/onboarding" => shot(&mut page, "blocks-onboarding"),
            "/blocks/billing" => shot(&mut page, "blocks-billing"),
            "/blocks/schedule" => shot(&mut page, "blocks-schedule"),
            _ => {}
        }
    }
}

/// `html` with every `@starting-style{..}` block cut out of its (minified) styles: the page
/// without the first frames that M30's motion animates from.
fn without_starting_style(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = rest.find("@starting-style{") {
        out.push_str(&rest[..at]);
        let open = at + rest[at..].find('{').unwrap();
        let mut depth = 0;
        let mut end = rest.len();
        for (i, c) in rest[open..].char_indices() {
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                end = open + i + 1;
                break;
            }
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// M30 motion: dialogs, menus, toasts and the drawer animate in through `@starting-style` and
/// out through `allow-discrete` transitions, and none of it may change where they end up. Each
/// open element renders visible, fully opaque, untranslated and unscaled, at the same box as
/// the same page with its starting styles cut out. Blitz parses `@starting-style` and leaves
/// it out of the cascade (Stylo resolves starting styles only in its Gecko build), so what it
/// lays out is the final frame (FINDINGS, M30).
#[tokio::test]
async fn motion_leaves_the_final_layout_unchanged() {
    let toasts = format!("{MODERN}; lui-flash=ok%3AInvite%20sent.%0Adanger%3ASync%20failed.");
    let html = |path: &'static str, cookie: String| async move {
        Page::render(demo::router(), path, &cookie).await.html
    };
    let menu = html("/popover", OLD.to_string()).await.replacen(
        "<details class=\"lui-popover lui-popover-details",
        "<details open class=\"lui-popover lui-popover-details",
        1,
    );
    let toast = html("/toast", toasts).await;
    let cases = [
        (
            html("/dialog?dialog=confirm", MODERN.to_string()).await,
            "dialog[open]",
        ),
        // The front toast; those behind it are offset and scaled on purpose (the depth stack).
        (toast, ".lui-toast:last-child"),
        (menu, ".lui-popover-details[open] > nav"),
        (html("/nav", MODERN.to_string()).await, ".lui-drawer-panel"),
    ];
    for (html, sel) in cases {
        assert!(
            html.contains("@starting-style{"),
            "{sel}: the page has motion"
        );
        let (moving, still) = (
            Page::from_html(html.clone()),
            Page::from_html(without_starting_style(&html)),
        );
        assert!(moving.is_visible(sel), "{sel} is visible");
        assert_eq!(moving.opacity(sel), Some(1.0), "{sel} is fully opaque");
        let at_rest = moving.translate_scale(sel);
        assert_eq!(at_rest, still.translate_scale(sel), "{sel}: same transform");
        assert_eq!(at_rest.as_deref(), Some("None None"), "{sel} is not moved");
        assert_eq!(moving.bbox(sel), still.bbox(sel), "{sel} at its final box");
    }
}

/// The narrow base Blitz draws (it has no `@container`): each term above its detail, rows
/// split by space, and an empty detail shown as a dash rather than a collapsed row.
#[tokio::test]
async fn description_list_stacks_each_term_above_its_detail() {
    let page = Page::render(demo::router(), "/description-list", MODERN).await;
    let row = ".lui-description-list > .lui-description-list-item";
    for n in 1..=4 {
        let dt = page.bbox(&format!("{row}:nth-child({n}) dt")).unwrap();
        let dd = page.bbox(&format!("{row}:nth-child({n}) dd")).unwrap();
        assert!(
            dd.y >= dt.y + dt.height - 0.5,
            "row {n}: the detail sits under its term"
        );
        assert!(
            (dd.x - dt.x).abs() < 1.0,
            "row {n}: term and detail share a left edge"
        );
    }
    let (a, b) = (
        page.bbox(&format!("{row}:nth-child(1)")).unwrap(),
        page.bbox(&format!("{row}:nth-child(2)")).unwrap(),
    );
    assert!(b.y >= a.y + a.height, "rows follow each other");
    let empty = page.bbox(&format!("{row}:nth-child(7) dd")).unwrap();
    assert!(
        empty.height > 10.0,
        "an empty detail keeps a line (its dash)"
    );
}

/// M40a: the type scale grows with its size, a truncated text stays on one line inside its
/// cell, the copy button is absent without script, the inset reaches its card's edges, the
/// scroll area scrolls inside itself and an indicator sits on its button's corner.
#[tokio::test]
async fn typography_and_layout_primitives() {
    let page = Page::render(demo::router(), "/typography", MODERN).await;
    let big = page
        .bbox(".lui-stage .lui-heading[data-size=\"8\"]")
        .unwrap();
    let small = page
        .bbox(".lui-stage .lui-heading[data-size=\"2\"]")
        .unwrap();
    assert!(
        big.height > small.height * 1.5,
        "size 8 is taller than size 2: {big:?} {small:?}"
    );
    let cut = page.bbox(".lui-stage .lui-text-truncate").unwrap();
    assert!(
        cut.height < 30.0,
        "a truncated text keeps one line: {cut:?}"
    );
    assert!(page.is_visible(".lui-stage .lui-kbd") && page.is_visible(".lui-stage .lui-code"));
    assert!(page.is_visible(".lui-stage .lui-blockquote-caption"));

    let page = Page::render(demo::router(), "/prose", MODERN).await;
    let stage = page.bbox(".lui-stage").unwrap();
    let table = page.bbox(".lui-stage .lui-prose table").unwrap();
    let h1 = page.bbox(".lui-stage .lui-prose h1").unwrap();
    assert!(
        table.width <= stage.width + 1.0,
        "the table stays in the stage: {table:?}"
    );
    assert!(h1.height >= 36.0, "the prose h1 takes size 8: {h1:?}");

    let page = Page::render(demo::router(), "/code-block", MODERN).await;
    assert!(page.is_visible(".lui-stage .lui-code-block-pre"));
    assert!(
        !page.is_visible(".lui-stage .lui-code-block-copy"),
        "the copy button waits for the script"
    );
    let block = page.bbox(".lui-stage .lui-code-block").unwrap();
    let stage = page.bbox(".lui-stage").unwrap();
    assert!(
        block.width <= stage.width + 1.0,
        "a long line scrolls inside the block: {block:?}"
    );

    let page = Page::render(demo::router(), "/container", MODERN).await;
    let card = page.bbox(".lui-stage .lui-card").unwrap();
    let inset = page.bbox(".lui-stage .lui-inset").unwrap();
    assert!(
        (inset.x - card.x).abs() < 2.0 && (inset.y - card.y).abs() < 2.0,
        "the inset meets the card's corner: {inset:?} {card:?}"
    );
    assert!(page.is_visible(".lui-stage .lui-center"));
    let spacer = page.bbox(".lui-stage .lui-spacer").unwrap();
    assert!(
        spacer.width > 40.0,
        "the spacer takes the free room: {spacer:?}"
    );

    let page = Page::render(demo::router(), "/scroll-area", MODERN).await;
    let area = page.bbox(".lui-stage .lui-scroll-area").unwrap();
    assert!((area.height - 192.0).abs() < 2.0, "12rem tall: {area:?}");

    // Blitz has no container queries, so the panes are stacked (the narrow base) and the
    // divider is not shown; the size the query asks for is in the markup all the same.
    let page = Page::render(demo::router(), "/resizable?size.files=70", OLD).await;
    assert_eq!(page.count(".lui-stage .lui-resizable-pane"), 2);
    assert!(!page.is_visible(".lui-stage .lui-resizable-divider"));
    let root = page.bbox(".lui-stage .lui-resizable").unwrap();
    let first = page.bbox(".lui-stage .lui-resizable-pane").unwrap();
    assert!(
        first.width > root.width - 4.0,
        "stacked: a pane takes the width: {first:?} {root:?}"
    );
    assert!(
        page.exists(
            r#".lui-stage .lui-resizable[style*="70%"] .lui-resizable-handle[aria-valuenow="70"]"#
        ),
        "the query sets the size"
    );
    assert!(
        page.exists(r#".lui-stage a.lui-resizable-step[href*="size.files=60"]"#)
            && page.exists(r#".lui-stage a.lui-resizable-step[href*="size.files=80"]"#),
        "a link each way, one step"
    );

    let page = Page::render(demo::router(), "/spinner", MODERN).await;
    assert_eq!(page.count(".lui-stage .lui-spinner"), 4);
    assert_eq!(page.count(".lui-stage .lui-indicator-badge"), 2);
    let button = page.bbox(".lui-stage .lui-indicator .lui-button").unwrap();
    let badge = page.bbox(".lui-stage .lui-indicator-badge").unwrap();
    assert!(
        badge.y < button.y + 2.0,
        "the badge sits on the top edge: {badge:?} {button:?}"
    );
    assert_eq!(
        page.text(".lui-stage .lui-indicator-badge").as_deref(),
        Some("3")
    );
}
/// Banners span the stage; a dismissed one is gone, the others stay.
#[tokio::test]
async fn banners_span_the_page_and_stay_closed_once_closed() {
    let page = Page::render(demo::router(), "/banner", MODERN).await;
    assert_eq!(page.count("aside.lui-banner"), 3);
    assert!(page.exists("aside.lui-banner form[action='/lui/dismiss'] input[name=id][value=v0-2]"));
    let (banner, h1) = (
        page.bbox("aside.lui-banner").unwrap(),
        page.bbox("h1").unwrap(),
    );
    assert!(
        banner.width >= h1.width,
        "a banner is as wide as the page's content"
    );
    let closed = Page::render(
        demo::router(),
        "/banner",
        &format!("{MODERN}; lui-dismiss-v0-2=1"),
    )
    .await;
    assert_eq!(
        closed.count("aside.lui-banner"),
        2,
        "the dismiss cookie hides the first"
    );
}

/// The popover's trigger shows and its panel stays hidden until opened; without the popover
/// attribute it is a closed `<details>`.
#[tokio::test]
async fn popover_panels_wait_for_their_button() {
    let page = Page::render(demo::router(), "/popover-card", MODERN).await;
    assert!(page.is_visible(".lui-popover-card > button[popovertarget=share]"));
    assert!(!page.is_visible("#share"), "a closed popover is not drawn");
    let old = Page::render(demo::router(), "/popover-card", OLD).await;
    assert!(old.is_visible("details.lui-popover-card > summary"));
    assert!(!old.is_visible("details.lui-popover-card > .lui-popover-card-panel"));
}

/// The carousel shows one slide at a time in a row that scrolls; the fallback links are there.
#[tokio::test]
async fn carousel_shows_one_slide_and_its_links() {
    let page = Page::render(demo::router(), "/carousel", MODERN).await;
    assert_eq!(page.count(".lui-carousel-item"), 4);
    let (first, second) = (
        page.bbox("#steps-1").unwrap(),
        page.bbox("#steps-2").unwrap(),
    );
    assert!(second.x >= first.x + first.width, "slides sit side by side");
    assert_eq!(page.count(".lui-carousel-dots a[href^='#steps-']"), 4);
    assert!(page.exists("#steps-1 a.lui-carousel-next[href='#steps-2']"));
}

/// Pagination: page 7 is current, and the head links the pages before and after (M40b).
#[tokio::test]
async fn pagination_marks_the_page_and_links_its_neighbours() {
    let page = Page::render(demo::router(), "/pagination?page.posts=7", MODERN).await;
    assert!(page.is_visible(".lui-pagination a[aria-current=page]"));
    assert_eq!(
        page.text(".lui-pagination a[aria-current=page]").as_deref(),
        Some("7")
    );
    assert!(page.exists("link[rel=prev][href='/pagination?page.posts=6']"));
    assert!(page.exists("link[rel=next][href='/pagination?page.posts=8']"));
    assert!(page.is_visible(".lui-pagination a[rel=next]"));
    assert!(page.is_visible("ol.lui-pager-list li"));
}

/// Steps: the current step is marked, done ones are links, the vertical list stacks (M40b).
#[tokio::test]
async fn steps_mark_done_and_current() {
    let page = Page::render(demo::router(), "/steps", OLD).await;
    assert_eq!(page.count("ol.lui-steps"), 2);
    assert!(page.is_visible(".lui-steps-current .lui-steps-dot"));
    assert!(page.exists(".lui-steps-done a[href='/steps']"));
    assert!(page.exists(".lui-steps-vertical .lui-steps-error"));
    let a = page.bbox(".lui-steps-vertical > li:nth-child(1)").unwrap();
    let b = page.bbox(".lui-steps-vertical > li:nth-child(2)").unwrap();
    assert!(b.y >= a.y + a.height - 1.0, "the vertical steps stack");
}

/// Timeline: every event has a dot or an icon before its title (M40b).
#[tokio::test]
async fn timeline_draws_a_dot_per_event() {
    let page = Page::render(demo::router(), "/timeline", OLD).await;
    assert_eq!(page.count(".lui-timeline > li"), 4);
    assert_eq!(page.count(".lui-timeline-dot"), 4);
    let dot = page
        .bbox(".lui-timeline > li:nth-child(4) .lui-timeline-dot")
        .unwrap();
    let title = page
        .bbox(".lui-timeline > li:nth-child(4) .lui-timeline-title")
        .unwrap();
    assert!(
        dot.x + dot.width <= title.x,
        "the dot sits before the title"
    );
    assert!(page.exists("time[datetime='2026-10-14']"));
}

/// Tree: the folders around the current page are open, its link is current, a folder that is
/// a link keeps the link outside its summary, and `?open.files=2` opens one more (M40b).
#[tokio::test]
async fn tree_opens_the_folders_of_the_current_page() {
    let page = Page::render(demo::router(), "/tree?open.files=2", OLD).await;
    assert!(page.is_visible(".lui-tree a[aria-current=page]"));
    assert_eq!(
        page.text(".lui-tree a[aria-current=page] .lui-tree-label")
            .as_deref(),
        Some("tree.rs")
    );
    assert!(page.is_visible("a.lui-tree-row[href='/tree?f=src']"));
    assert!(!page.exists(".lui-tree summary a"));
    let outer = page
        .bbox("a.lui-tree-row[href='/tree?f=lib.rs'] .lui-tree-label")
        .unwrap();
    let inner = page
        .bbox(".lui-tree a[aria-current=page] .lui-tree-label")
        .unwrap();
    assert!(inner.x > outer.x, "a deeper node is indented");
    assert!(page.is_visible("a.lui-tree-row[href='/tree?f=demo.rs']"));
}

/// Collapsible: closed by default, its trigger a button (M40b).
#[tokio::test]
async fn collapsible_starts_closed() {
    let page = Page::render(demo::router(), "/collapsible", OLD).await;
    assert_eq!(page.count("details.lui-collapsible"), 3);
    assert!(page.is_visible("details.lui-collapsible > summary.lui-button"));
    assert!(!page.is_visible("details.lui-collapsible .lui-collapsible-body li"));
}

/// Hover card: with interest invokers the triggers carry `interestfor`; without them a
/// button opens the same popover by click (M40b).
#[tokio::test]
async fn hover_card_falls_back_to_a_click() {
    let modern = Page::render(demo::router(), "/hover-card", MODERN).await;
    assert!(modern.exists("[interestfor='lui-hover-card-ada']"));
    assert!(modern.exists("#lui-hover-card-ada[popover=hint]"));
    assert!(!modern.is_visible("#lui-hover-card-ada"));
    let cookie = "lui-cap-probed=1; lui-cap-popover=1";
    let old = Page::render(demo::router(), "/hover-card", cookie).await;
    assert!(!old.exists("[interestfor]"));
    assert!(old.is_visible("button[popovertarget='lui-hover-card-release-notes']"));
    assert!(old.exists("#lui-hover-card-ada[popover=auto]"));
}

/// `current_prefix`: on `/sidebar/work/notes` the sidebar's "Work" link is current (M40b).
#[tokio::test]
async fn sidebar_marks_the_link_above_the_path() {
    let page = Page::render(demo::router(), "/sidebar/work/notes", OLD).await;
    assert!(page.is_visible("main a[href='/sidebar/work'][aria-current=page]"));
}

/// M40c's inputs without script: the steppers sit after the number (CSS `order`, first in
/// the markup so a stepper's value posts first), the password's reveal button stays hidden,
/// stars line up in one row, chips share the tag box with its text field.
#[tokio::test]
async fn number_rating_tags_and_reveal() {
    let mut page = Page::render(demo::router(), "/number?qty=3", MODERN).await;
    shot(&mut page, "number-steppers");
    let (field, steppers) = (
        page.bbox("#f-qty").unwrap(),
        page.bbox(".lui-input-steppers").unwrap(),
    );
    assert!(
        steppers.x >= field.x + field.width - 1.0,
        "the steppers come after the field"
    );
    assert!(
        page.html
            .matches(r#"name="qty" value="4" aria-label="increment""#)
            .count()
            == 1
            && page
                .html
                .contains(r#"name="qty" value="2" aria-label="decrement""#),
        "the steppers post the value one step up and down"
    );
    let (prefix, price) = (
        page.bbox("#f-price-prefix").unwrap(),
        page.bbox("#f-price").unwrap(),
    );
    assert!(
        prefix.x + prefix.width <= price.x + 1.0 && (prefix.y - price.y).abs() < price.height,
        "$ sits before the price"
    );

    let page = Page::render(demo::router(), "/field", MODERN).await;
    assert!(
        page.exists(".lui-input-reveal[hidden]") && !page.is_visible(".lui-input-reveal"),
        "no reveal without the script"
    );

    let mut page = Page::render(demo::router(), "/rating?stars=4", MODERN).await;
    shot(&mut page, "rating-stars");
    let (one, five) = (
        page.bbox("label[for=f-stars-1]").unwrap(),
        page.bbox("label[for=f-stars-5]").unwrap(),
    );
    assert!(
        (one.y - five.y).abs() < 1.0 && five.x > one.x,
        "five stars in a row"
    );
    assert!(page.exists("#f-stars-4[checked]"));
    assert!(
        page.exists("[role=img][aria-label='4 out of 5']"),
        "the read-only average is an image"
    );

    let mut page = Page::render(
        demo::router(),
        "/tag-input?tags%5B%5D=rust&tags%5B%5D=web",
        MODERN,
    )
    .await;
    shot(&mut page, "tag-input-chips");
    let (boxed, chip) = (
        page.bbox(".lui-tag-input-box").unwrap(),
        page.bbox(".lui-tag-input-chip").unwrap(),
    );
    assert!(
        chip.y >= boxed.y && chip.y + chip.height <= boxed.y + boxed.height + 1.0,
        "chips sit inside the box"
    );
    assert_eq!(page.count("form .lui-tag-input-chip a[href]"), 2);

    let page = Page::render(demo::router(), "/checkbox-group?topics%5B%5D=rust", MODERN).await;
    assert!(page.exists("#f-topics-0[checked]") && page.exists("input[name='topics[]'][disabled]"));
    let page = Page::render(demo::router(), "/search?find=rust", MODERN).await;
    assert!(
        page.is_visible("search.lui-search") && page.exists("a.lui-button[href='/search']"),
        "Clear drops the query"
    );
}

/// `?dir=rtl` lays a form out right to left: a radio sits at the form's right edge, its
/// label to the left of it. `form-rtl.png` is the right-to-left shot.
#[tokio::test]
async fn a_form_runs_right_to_left() {
    let mut page = Page::render(demo::router(), "/form?dir=rtl", MODERN).await;
    assert!(page.exists(r#"html[dir="rtl"]"#));
    let form = page.bbox(".lui-form").expect("the form");
    let radio = page.bbox(".lui-form input[type=radio]").expect("a radio");
    assert!(
        radio.x > form.x + form.width / 2.0 && radio.x + radio.width > form.x + form.width - 48.0,
        "radio {radio:?} should sit at the right edge of form {form:?}"
    );
    shot(&mut page, "form-rtl");
}
