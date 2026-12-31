//! # Blocks
//!
//! Whole pages built from the components: an app shell with a sidebar, a sign-in or sign-up
//! card, a settings page, a record's show page, a dashboard of numbers, a pricing page, an
//! inbox (a list beside the open item), an invoice, a list page (search, filters, the list),
//! an onboarding page, a billing page, a schedule, and the error pages. Each is a builder reached from `ui` like a component, so a route fills one in and
//! wraps it in `ui.page(..)`; none adds a platform feature or a line of script of its own,
//! and each is one file to read and copy when yours needs to differ.
//!
//! ```rust
//! use loco_ui::prelude::*;
//! let ui = Ui::from_request("/reports", "", "");
//! let shell = ui.app_shell("Acme")
//!     .link("Dashboard", "/")
//!     .link("Reports", "/reports")
//!     .body(html! { h1 { "Reports" } });
//! let m = shell.render().into_string();
//! assert!(m.contains(r#"<a href="/reports" aria-current="page">"#) && m.contains(">Reports</span>"));
//! // The same in `lui!`:
//! let same = lui! { AppShell("Acme") { link "Dashboard" "/"; link "Reports" "/reports"; body (html! { h1 { "Reports" } }); } };
//! assert_eq!(same.into_string(), m);
//! ```

pub mod app_shell;
pub mod auth_page;
#[cfg(feature = "unstable")]
pub mod billing_page;
#[cfg(feature = "unstable")]
pub mod dashboard_page;
pub mod error_page;
#[cfg(feature = "unstable")]
pub mod inbox_page;
#[cfg(feature = "unstable")]
pub mod invoice_page;
pub mod list_page;
#[cfg(feature = "unstable")]
pub mod onboarding_page;
#[cfg(feature = "unstable")]
pub mod pricing_page;
pub mod record_page;
#[cfg(feature = "unstable")]
pub mod schedule_page;
pub mod settings_page;

#[cfg(feature = "axum")]
pub use error_page::not_found;

/// The blocks' styles, appended to the stylesheet after the components'.
pub(crate) const CSS: &[&str] = &[
    app_shell::CSS,
    auth_page::CSS,
    settings_page::CSS,
    record_page::CSS,
    #[cfg(feature = "unstable")]
    dashboard_page::CSS,
    error_page::CSS,
    #[cfg(feature = "unstable")]
    pricing_page::CSS,
    #[cfg(feature = "unstable")]
    inbox_page::CSS,
    #[cfg(feature = "unstable")]
    invoice_page::CSS,
    list_page::CSS,
    #[cfg(feature = "unstable")]
    onboarding_page::CSS,
    #[cfg(feature = "unstable")]
    billing_page::CSS,
    #[cfg(feature = "unstable")]
    schedule_page::CSS,
];
