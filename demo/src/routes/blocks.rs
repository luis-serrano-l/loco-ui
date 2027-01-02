//! Blocks: whole pages built from the components, one route each. Their posts land back on
//! the page with a flash; unknown paths get the 404 block through the router's fallback.

use axum::{Router, routing::post};
use loco_ui::prelude::*;

pub(crate) fn routes() -> Router {
    super::pages(PAGES)
        .route("/blocks/settings", post(saved))
        .route("/blocks/record/delete", post(deleted))
}

/// Every block's page: the block, and a note (`super::pages`).
pub(crate) const PAGES: &[super::Simple] = &[
    ("/blocks/shell", app_shell, ""),
    ("/blocks/auth", auth, ""),
    ("/blocks/settings", settings, ""),
    ("/blocks/record", record, ""),
    ("/blocks/dashboard", dashboard, ""),
    (
        "/blocks/list",
        list,
        "The search and the filters are links and a GET form: [open customers named a](/blocks/list?status=open&q=a) is an address.",
    ),
    (
        "/blocks/error",
        error,
        "Every unknown path answers with this page and a 404, [like this one](/no-such-page).",
    ),
];

fn app_shell(ui: &Ui) -> Markup {
    lui! {
        // code: /blocks/shell
        AppShell("Acme") user=("Ada Lovelace", "/app/signout") {
            link "Dashboard" "/blocks/dashboard" icon=(Icon::House);
            link "App shell" "/blocks/shell" icon=(Icon::Menu);
            link "Settings" "/blocks/settings" icon=(Icon::User);
            group "Records";
            link "Invoices" "/blocks/record" badge=42; link "Reports" "/chart" badge=7;
            body { h2 { "Welcome back" } p { "The sidebar turns into a drawer on narrow screens." } }
        }
        // end code
    }
}

fn auth(ui: &Ui) -> Markup {
    lui! {
        // code: /blocks/auth
        AuthPage("Sign in") description="Use the email you signed up with."
            footer={ "No account? " a href="/app/signin" { "Sign up" } } {
            Form("/app/signin") submit="Sign in" { email "email" "Email" required; password "password" "Password" required; }
        }
        // end code
    }
}

fn settings(ui: &Ui) -> Markup {
    lui! {
        // code: /blocks/settings
        SettingsPage("Settings") {
            section "Profile" "How other people see you." { Form("/blocks/settings") id="settings-profile" submit="Save" { text "name" "Name" value="Ada"; } }
            section "Email" "Where we send receipts." { Form("/blocks/settings") id="settings-email" submit="Save" { email "email" "Email" value="ada@example.com"; } }
        }
        // end code
    }
}

fn record(ui: &Ui) -> Markup {
    lui! {
        // code: /blocks/record
        RecordPage("Invoice 42") back="/blocks/dashboard" edit="/form" delete="/blocks/record/delete" {
            field "Customer" "Ada Lovelace"; field "Issued" "24 September 2026"; field "Total" "€1,280.00";
            field "Status" (ui.badge("Paid").ok()); field "Purchase order" "";
        }
        // end code
    }
}

fn dashboard(ui: &Ui) -> Markup {
    lui! {
        // code: /blocks/dashboard
        DashboardPage("Overview") description="The last 30 days." {
            stat (ui.stat("Revenue", "$48,210").delta("+12%").description("vs last month"));
            stat (ui.stat("Orders", "1,284").delta("+4%"));
            stat (ui.stat("Refunds", "18").delta("-3").down_is_good());
            body { p class="lui-note" { "A table or a chart goes here." } }
        }
        // end code
    }
}

fn error(ui: &Ui) -> Markup {
    lui! {
        // code: /blocks/error
        ErrorPage(ui.param("status").and_then(|s| s.parse().ok()).unwrap_or(404)) home="/";
        // end code
        p class="lui-note" { "Also: "
            @for status in ["401", "403", "422", "500", "503"] { a href={ "/blocks/error?status=" (status) } { (status) } " " }
        }
    }
}

/// The demo customers: name, plan, whether the account is open.
const CUSTOMERS: [(&str, &str, bool); 6] = [
    ("Ada Lovelace", "Team", true),
    ("Charles Babbage", "Hobby", false),
    ("Mary Somerville", "Company", true),
    ("Michael Faraday", "Team", true),
    ("Caroline Herschel", "Hobby", false),
    ("George Boole", "Team", true),
];

/// The customers, narrowed by `?status=` and `?q=`.
fn list(ui: &Ui) -> Markup {
    let query = ui.param("q").unwrap_or("").to_lowercase();
    let open = match ui.param("status") {
        Some("open") => Some(true),
        Some("closed") => Some(false),
        _ => None,
    };
    let shown: Vec<_> = (CUSTOMERS.iter())
        .filter(|(name, _, is_open)| {
            open.is_none_or(|o| o == *is_open) && name.to_lowercase().contains(&query)
        })
        .collect();
    let count = format!("{} of {} customers", shown.len(), CUSTOMERS.len());
    let rows = shown
        .iter()
        .map(|(name, plan, is_open)| (*name, *plan, if *is_open { "Open" } else { "Closed" }));
    lui! {
        // code: /blocks/list
        ListPage("Customers") description="Everyone with an account." search="Search customers" count=(&count)
            actions={ LinkButton("New customer", "/form") primary; } {
            filter "All" "/blocks/list" badge=(CUSTOMERS.len());
            filter "Open" "/blocks/list?status=open"; filter "Closed" "/blocks/list?status=closed";
            body {
                @if shown.is_empty() { EmptyState("No customer matches") { link "Show everyone" "/blocks/list"; } }
                @else { Table("customers", "") hide_search caption="Customers" {
                    column "name" "Name"; column "plan" "Plan"; column "status" "Status"; rows (rows);
                } }
            }
        }
        // end code
    }
}

/// The settings forms post here: back to the page with a note.
async fn saved(ui: Ui) -> Redirect {
    ui.redirect("/blocks/settings").ok("Saved.")
}

/// Deleting the demo invoice deletes nothing: back with a note.
async fn deleted(ui: Ui) -> Redirect {
    ui.redirect("/blocks/record")
        .ok("Deleted (not really: this is the demo).")
}
