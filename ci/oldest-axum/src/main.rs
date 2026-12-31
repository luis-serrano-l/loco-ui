//! A page through the `Ui` extractor on the oldest Axum and Maud loco-ui supports. The test
//! below is the point: `cargo test` builds the `axum` feature against those versions and
//! serves one request.

use axum::{Router, routing::get};
use loco_ui::{caps, enhance, prelude::*};

async fn index(ui: Ui) -> Page {
    ui.page(
        "Oldest",
        html! {
            (ui.tabs("demo")
                .tab("First", html! { p { "One." } })
                .tab("Second", html! { p { "Two." } }))
            (ui.form("/").text("name", "Name").required())
        },
    )
}

fn app() -> Router {
    Router::new()
        .route("/", get(index))
        .merge(caps::router())
        .merge(enhance::router())
}

fn main() {
    let _ = app();
}

#[cfg(test)]
mod tests {
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    #[tokio::test]
    async fn a_page_renders_on_the_oldest_axum() {
        let request = Request::get("/?tab.demo=1").body(Body::empty()).unwrap();
        let response = super::app().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let html = String::from_utf8(body.to_vec()).unwrap();
        assert!(html.contains("class=\"lui-tabs\""), "{html}");
        assert!(html.contains("name=\"name\""), "{html}");
    }
}
