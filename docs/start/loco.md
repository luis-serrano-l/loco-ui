# Loco

On [Loco](https://loco.rs), controllers are Axum handlers, so they take `ui: Ui` and return a
`Page` or a `Redirect` as on Axum. The installer does the setup in one command.

## A new app

You need Rust 1.94 or newer (loco-rs asks for it) and Loco's own CLI, which `cargo lui new`
calls. The scaffold templates need Loco 1.3 or newer, whose generator uses Tera 2.

```sh
cargo install loco
cargo install --git https://github.com/luis-serrano-l/loco-ui loco-ui --bin cargo-lui --features cli
cargo lui new my_app --loco
cd my_app
cargo loco generate scaffold article title:string! body:text
cargo loco start                   # http://localhost:5150
```

`cargo lui new --loco` runs `loco new` (SQLite, no assets), then sets the app up and adds
sign-in pages, an app shell, a settings page with the theme toggle and a demo account seeded
on the first start (`demo@example.com` / `demo-password`). The scaffold line writes a model,
a migration, an HTML controller and Maud views, served at `/articles`: a list that pages, searches and sorts in the database, a form that
shows its mistakes again, and a delete that asks first. Turn JavaScript off in the browser
and everything still works.

## Next steps

[The tutorial](tutorial-loco.md) goes on from here: a rule on a field, the list in the app
shell, and a test of the sorted, paged list and the form that comes back.

```sh
cargo loco generate migration AddPinnedToArticles pinned:bool   # a new column; add its field to src/views/articles.rs
cargo lui add badge                                          # copy a component into src/ui/ to edit
```

The app's colours, radius and fonts are in `src/views/look.rs`, one `Look` that every page
uses ([theming](../theming.md)).

## An existing app

```sh
cd my_app
cargo lui install      # the dependency, scaffold templates, layout view, Look, 404 page, CSP, initializer
cargo lui auth         # sign-in, sign-up, reset password, email verification, magic link
```

## An app that keeps its Tera views

A component works inside a Tera view: the controller renders it to a string and the template
prints it. Nothing has to move to Maud first, and `cargo lui install` is not needed, only the
dependency and the [initializer line](../loco.md#the-initializer-line).

```rust
// src/controllers/about.rs
use loco_rs::prelude::*;
use loco_ui::prelude::*;

async fn show(ui: Ui, ViewEngine(v): ViewEngine<TeraView>) -> Result<Response> {
    let pages = lui! {
        Table("pages", "/about") hide_search {
            column "page" "Page" sortable;
            column "how" "Built with";
            rows ([("Notes", "Maud"), ("About", "Tera")]);
        }
    };
    format::render().view(&v, "about.html", data!({
        "stylesheet": loco_ui::layout::stylesheet_url(),
        "pages": pages.into_string(),
        "beacons": loco_ui::caps::beacons(&ui.caps).into_string(),
        "script": loco_ui::enhance::script_tag().into_string(),
    }))
}
```

```html
<!-- assets/views/about.html -->
<head>
  <link rel="stylesheet" href="{{ stylesheet }}">
</head>
<body>
  <h1>About</h1>
  {{ pages | safe }}
  {{ beacons | safe }}
  {{ script | safe }}
</body>
```

- `ui: Ui` is an extractor like any other, so the component still reads the request: the sort
  and page in the query, the saved state, what the browser supports.
- `| safe` is right here and only here: Maud has already escaped the data inside the markup.
  Never pass user text that way.
- `stylesheet` is `/lui.css?v=<hash>`, which the initializer serves and browsers cache for a
  year. It is in CSS layers, so the app's own rules win without `!important`. It also sets
  base rules for bare elements (`body`, headings, links, `p`); a page with its own
  stylesheet keeps its look where it says so and takes loco-ui's where it does not.
- `beacons` tells the server what the browser supports. Leave it out and every component
  renders its fallback, which works but is the plainer variant. `script` is the optional
  in-place updates; leave it out and every link and form is a full page load.

What the template does not get: an app `Look` is added by `ui.page`, so a Tera page shows
the default colours unless it prints `LOOK.tokens.css()` in a `<style>`; and the flash, toasts and
page title that `ui.page` writes are the template's job. When most of a view is components,
moving it to Maud is less work than passing each part through: the view becomes one
function that takes `&Ui` and the rows ([Views: Maud, not Tera](../loco.md#views-maud-not-tera)),
and the controller's last line becomes `Ok(ui.page("About", views::about::show(&ui, &rows)))`.

[`examples/loco-app`](../../examples/loco-app) has this page at `/about`
(`src/controllers/about.rs`, `assets/views/about.html`), with a test that follows a sort link.

## By hand

Add the dependency:

```toml
[dependencies]
loco-ui = { git = "https://github.com/luis-serrano-l/loco-ui", features = ["loco"] }
maud = "0.27"
```

Mount the script and the beacon route with the initializer:

```rust,ignore
async fn initializers(_ctx: &AppContext) -> Result<Vec<Box<dyn Initializer>>> {
    Ok(vec![Box::new(loco_ui::loco::Initializer)])
}
```

A controller then reads like any Axum handler:

```rust,ignore
use loco_rs::prelude::*;
use loco_ui::prelude::*;

async fn index(ui: Ui, State(ctx): State<AppContext>) -> Result<Page> {
    let notes = notes::Entity::find().all(&ctx.db).await?;
    Ok(ui.page("Notes", lui! {
        h1 { "Notes" }
        ul { @for n in &notes { li { (n.title) } } }
    }))
}
```

## Next

[Use with Loco](../loco.md) covers the rest: `loco::Valid<T>` for forms that show their
mistakes again, paged tables from the database, the generator's templates, sign-in with
Loco's JWT in a cookie, and the Loco settings that affect pages.
[`examples/loco-app`](../../examples/loco-app) is a generated app with accounts, notebooks,
tagged notes and a task board.
