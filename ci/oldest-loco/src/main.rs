//! The `loco` feature on the oldest Loco loco-ui supports: the initializer's routes, a
//! validated form and a table paged from Loco's own answer. `cargo test` is the point.

use loco_rs::controller::views::pagination::PagerMeta;
use loco_rs::prelude::*;
use loco_ui::loco::{Initializer, Valid, mount};
use loco_ui::prelude::*;
use loco_ui::table::Row;
use serde::Deserialize;

#[derive(Deserialize, Validate)]
struct NewNote {
    #[validate(length(max = 8, message = "At most 8 characters."))]
    title: String,
    #[serde(default, deserialize_with = "loco_ui::loco::checkbox")]
    done: bool,
}

/// What a scaffolded controller does with a posted form.
async fn create(ui: Ui, Valid(note): Valid<NewNote>) -> Response {
    match note {
        Ok(note) => ui
            .redirect("/notes")
            .ok(&format!("Saved {}.", note.title))
            .into_response(),
        Err(bad) => {
            let errors = bad.errors.pairs();
            let body = html! {
                (ui.form("/notes").values(&bad.values).errors(&errors)
                    .text("title", "Title").required()
                    .checkbox("done", "Done"))
            };
            ui.page("New note", body).into_response()
        }
    }
}

fn notes(ui: &Ui, meta: &PagerMeta) -> Markup {
    let rows = ["One", "Two"].map(|title| Row::new([html! { (title) }]));
    html! { (ui.table("notes", "/notes").column("title", "Title").rows(rows).paged_from(meta)) }
}

fn main() {
    let _ = (Initializer, create, notes);
    let _ = mount(axum::Router::new());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn posted(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn a_form_is_validated_on_the_oldest_loco() {
        let bad = Valid::<NewNote>::check(posted(&[("title", "far too long")])).0;
        let bad = bad.err().expect("the title is too long");
        assert_eq!(bad.errors.get("title"), Some("At most 8 characters."));
        let ok = Valid::<NewNote>::check(posted(&[("title", "Plan"), ("done", "on")])).0;
        let ok = ok.ok().expect("a short title passes");
        assert!(ok.title == "Plan" && ok.done);
    }

    #[test]
    fn a_table_pages_from_the_oldest_loco() {
        let ui = Ui::from_request("/notes", "page.notes=2", "");
        let meta = PagerMeta {
            page: 2,
            page_size: 10,
            total_items: 25,
            total_pages: 3,
        };
        let html = notes(&ui, &meta).into_string();
        assert!(html.contains("class=\"lui-table"), "{html}");
        assert!(html.contains("page.notes=3"), "{html}");
    }
}
