# Tutorial: a CRUD screen on Loco

One screen from `loco new`: a list of books that searches, sorts and pages in the database,
and a form that shows its mistakes beside the fields. The generator writes it; you add a
rule, put it in the app shell and test it. A test in this repository runs every command and
pastes every block of this page into a new app, then runs the test at the end
(`the_loco_tutorial_runs_from_nothing` in `loco-ui/tests/install.rs`), so what is written
here compiles and passes.

Time: under fifteen minutes. The commands and builds of this page took 2 minutes 40 seconds
from an empty build directory on the machine it was written on; the three `cargo install`
lines are not in that figure and take a few minutes each the first time. The rest is
reading and pasting. You need Rust 1.94 or newer.

## 1. A new app

```sh
cargo install loco
cargo install sea-orm-cli
cargo install --git https://github.com/luis-serrano-l/loco-ui loco-ui --bin cargo-lui --features cli
cargo lui new library --loco
cd library
```

`cargo lui new --loco` runs `loco new` (SQLite, no assets), then adds loco-ui, the scaffold
templates, sign-in pages, an app shell and a demo account for development.

## 2. The screen

```sh
cargo loco generate scaffold book title:string! author:string! year:int!
```

That writes the migration and the model, `src/controllers/books.rs` and
`src/views/books.rs`, and adds the routes to `src/app.rs`. The controller reads the
table's sort, search and page from the URL (`ui.table_query`), turns them into `ORDER BY`,
`LIKE` and one page of rows, and the view draws them:
`Table("books", base) rows=(rows) paged_from=(meta)`.

## 3. A rule

`Valid<Params>` already refuses an empty required field ("This field is required.") and a
year that is not a number ("Check this field."). Other rules are `#[validate(..)]`
attributes on the posted fields.

In `src/controllers/books.rs`, replace

```rust
    year: i64,
}
```

with

```rust
    #[validate(range(min = 1450, max = 2100, message = "A year from 1450 to 2100."))]
    year: i64,
}
```

A post that breaks a rule answers with the form again: what was typed still in the fields,
the message beside the field.

## 4. In the app shell

The generated pages are bare, so that they fit any layout. This app has a shell with a
sidebar (`src/views/home.rs`); put the list in it and add its link.

In `src/controllers/books.rs`, replace

```rust
        views::books::list(ui, &found.page, &found.meta, base),
```

with

```rust
        views::home::shell(ui, views::books::list(ui, &found.page, &found.meta, base)),
```

In `src/views/home.rs`, replace

```rust
            link "Home" "/" icon=(Icon::House);
```

with

```rust
            link "Home" "/" icon=(Icon::House);
            link "Books" "/books" icon=(Icon::File);
```

```sh
cargo loco start
```

Open `http://localhost:5150/signin`, sign in as `demo@example.com` with `demo-password`,
then open `/books`. Add a few books, click a header twice, search, save one with the year
1200. Then turn JavaScript off in the browser and do it again: nothing changes, because
none of it used any.

## 5. A test

Loco boots the app on a test database and hands the test a client. The pages ask for a
signed-in user, so the test makes one and sends its token in the `auth` cookie, as the
sign-in page does.

In `src/controllers/books.rs`, add at the end:

```rust
#[cfg(test)]
mod pages {
    use loco_rs::testing::request::request;
    use serial_test::serial;

    use super::*;
    use crate::{app::App, models::users};

    /// The cookie of a signed-in visitor.
    async fn signed_in(ctx: &AppContext) -> String {
        let ada = users::RegisterParams {
            email: "ada@example.com".into(),
            password: "a-long-password".into(),
            name: "Ada".into(),
        };
        let user = users::Model::create_with_password(&ctx.db, &ada).await;
        let user = user.unwrap();
        let jwt = ctx.config.get_jwt_config().unwrap();
        let token = user.generate_jwt(&jwt.secret, jwt.expiration).unwrap();
        format!("auth={token}")
    }

    #[tokio::test]
    #[serial]
    async fn the_list_sorts_searches_and_pages() {
        request::<App, _, _>(|request, ctx| async move {
            let cookie = signed_in(&ctx).await;
            for n in 1..=12 {
                let book = ActiveModel {
                    title: Set(format!("Book {n:02}")),
                    author: Set(format!("Author {}", n % 3)),
                    year: Set(1800 + n),
                    ..Default::default()
                };
                book.insert(&ctx.db).await.unwrap();
            }
            let get = async |path: &str| {
                let page = request.get(path).add_header("cookie", cookie.as_str());
                page.await.text()
            };

            // Ten rows a page, in the order they were added.
            let html = get("/books").await;
            assert!(html.contains("Book 01") && !html.contains("Book 12"));
            assert!(get("/books?page.books=2").await.contains("Book 12"));
            // Newest first: the header link's URL.
            let html = get("/books?sort.books=-year").await;
            assert!(html.find("Book 12").unwrap() < html.find("Book 05").unwrap());
            assert!(html.contains(r#"aria-sort="descending""#));
            // The search box's URL.
            let html = get("/books?q.books=author+0").await;
            assert!(html.contains("Book 03") && !html.contains("Book 04"));
        })
        .await;
    }

    #[tokio::test]
    #[serial]
    async fn a_mistake_comes_back_and_a_good_post_redirects() {
        request::<App, _, _>(|request, ctx| async move {
            let cookie = signed_in(&ctx).await;
            let post = async |title: &str, year: &str| {
                let form = [
                    ("title", title),
                    ("author", "Ann Radcliffe"),
                    ("year", year),
                ];
                let post = request.post("/books").form(&form);
                post.add_header("cookie", cookie.as_str()).await
            };

            let html = post("", "1200").await.text();
            assert!(html.contains("This field is required."));
            assert!(html.contains("A year from 1450 to 2100."));
            // What was typed is kept, and nothing was saved.
            assert!(html.contains(r#"value="Ann Radcliffe""#));
            assert_eq!(Entity::find().all(&ctx.db).await.unwrap().len(), 0);

            let saved = post("Udolpho", "1794").await;
            assert_eq!(saved.status_code(), 303);
            assert_eq!(saved.header("location"), "/books/1");
        })
        .await;
    }
}
```

```sh
cargo test
```

## Next

- Each row its owner's: generate with a `user:references` field and the controller scopes
  every query to the signed-in user.
- A list inside another (`/authors/3/books`): `cargo lui scaffold book … --parent author`.
- [Use with Loco](../loco.md) has the rest: the generator's field types, sign-in, the Loco
  settings that affect pages. [`examples/loco-app`](../../examples/loco-app) is a larger
  app made the same way.
- [The same screen on plain Axum](tutorial-axum.md), written by hand.
