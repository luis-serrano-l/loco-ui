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
