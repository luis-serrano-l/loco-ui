//! One page that stays a Tera view (`assets/views/about.html`) and still uses loco-ui
//! components: the controller renders each one to a string and the template prints it with
//! `| safe`. The template owns the document, so it also links the stylesheet and prints the
//! capability beacons and the script tag, which `ui.page` does on every other page.
#![allow(clippy::unused_async)]
use loco_rs::prelude::*;
use loco_ui::{prelude::*, table::Row};

/// What each page of the app is built from: the rows of the table.
const PAGES: [(&str, &str, &str); 4] = [
    ("Notes", "/notes", "Hand-written Maud views"),
    ("Notebooks", "/notebooks", "Scaffold, then edited"),
    ("Tasks", "/tasks", "Scaffold, then edited"),
    ("About", "/about", "Tera view with two components"),
];

#[debug_handler]
async fn show(ui: Ui, ViewEngine(v): ViewEngine<TeraView>) -> Result<Response> {
    // The table reads the sort from `ui` (the query), as it does on a Maud page.
    let sort = ui
        .table("pages", "/about")
        .column("page", "Page")
        .sortable()
        .column("how", "Built with")
        .sortable()
        .sort()
        .first()
        .copied();
    let mut pages = PAGES;
    if let Some((key, descending)) = sort {
        pages.sort_by_key(|(name, _, how)| if key == "how" { *how } else { *name });
        if descending {
            pages.reverse();
        }
    }
    let rows = pages
        .iter()
        .map(|(name, href, how)| Row::new([html! { a href=(href) { (name) } }, html! { (how) }]));
    let pages = lui! {
        Table("pages", "/about") rows=(rows) hide_search {
            column "page" "Page" sortable;
            column "how" "Built with" sortable;
        }
    };
    let credits = lui! {
        Dialog("Credits") {
            p { "Loco, SeaORM, Tera, Maud and loco-ui." }
        }
    };
    format::render().view(
        &v,
        "about.html",
        data!({
            "stylesheet": loco_ui::layout::stylesheet_url(),
            "pages": pages.into_string(),
            "credits": credits.into_string(),
            "beacons": loco_ui::caps::beacons(&ui.caps).into_string(),
            "script": loco_ui::enhance::script_tag().into_string(),
        }),
    )
}

pub fn routes() -> Routes {
    Routes::new().add("/about", get(show))
}
