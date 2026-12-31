# Tutorial: a CRUD screen on Axum

One screen from an empty directory: a list of books that searches, sorts and pages, and a
form for new and edit that shows its mistakes beside the fields. About 130 lines, no
JavaScript. A test in this repository runs every command and pastes every block of this
page into a new app, then runs the test at the end (`the_axum_tutorial_runs_from_nothing`
in `loco-ui/tests/install.rs`), so what is written here compiles and passes.

Time: under fifteen minutes. The commands and builds of this page took 20 seconds from an
empty build directory on the machine it was written on; the `cargo install` line is not in
that figure and takes a few minutes the first time. The rest is reading and pasting.

## 1. A new app

```sh
cargo install --git https://github.com/luis-serrano-l/loco-ui loco-ui --bin cargo-lui --features cli
cargo lui new shelf
cd shelf
```

`cargo lui new` writes an Axum app with an app shell, a home page, a settings page and
their tests. `cargo run` serves it at `http://127.0.0.1:3000`.

## 2. The list

Create `src/books.rs`:

```rust
//! Books: a list that searches, sorts and pages, and one form for new and edit.

use std::sync::{LazyLock, Mutex, MutexGuard};

use axum::{Form, extract::Path, http::StatusCode};
use loco_ui::prelude::*;
use serde::Deserialize;

use crate::pages::shell;

#[derive(Clone)]
struct Book {
    id: u32,
    title: String,
    author: String,
    year: i32,
}

/// The store: a list in memory, twelve books to start with. A real app asks its database.
static BOOKS: LazyLock<Mutex<Vec<Book>>> = LazyLock::new(|| {
    let books = [
        ("Emma", "Jane Austen", 1815),
        ("Persuasion", "Jane Austen", 1817),
        ("Frankenstein", "Mary Shelley", 1818),
        ("Jane Eyre", "Charlotte Brontë", 1847),
        ("Wuthering Heights", "Emily Brontë", 1847),
        ("Moby-Dick", "Herman Melville", 1851),
        ("Middlemarch", "George Eliot", 1871),
        ("Dracula", "Bram Stoker", 1897),
        ("Ulysses", "James Joyce", 1922),
        ("Mrs Dalloway", "Virginia Woolf", 1925),
        ("The Trial", "Franz Kafka", 1925),
        ("Beloved", "Toni Morrison", 1987),
    ];
    let books = books
        .iter()
        .zip(1..)
        .map(|(&(title, author, year), id)| Book {
            id,
            title: title.into(),
            author: author.into(),
            year,
        });
    Mutex::new(books.collect())
});

fn books() -> MutexGuard<'static, Vec<Book>> {
    BOOKS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub async fn list(ui: Ui) -> Page {
    // What the URL asks of the table "books": search text, sort keys, page.
    let q = ui.table_query("books", &["title", "author", "year"]);
    let mut found: Vec<Book> = books()
        .iter()
        .filter(|b| q.matches(&b.title) || q.matches(&b.author))
        .cloned()
        .collect();
    q.sort_by(&mut found, |a, b, key| match key {
        "author" => a.author.cmp(&b.author),
        "year" => a.year.cmp(&b.year),
        _ => a.title.cmp(&b.title),
    });
    let (page, total) = q.page_of(&found);
    let rows = page.iter().map(|b| {
        let href = format!("/books/{}", b.id);
        (
            html! { a href=(href) { (b.title) } },
            html! { (b.author) },
            html! { (b.year) },
        )
    });
    let body = lui! {
        Flash;
        h1 { "Books" }
        Table("books", "/books") rows=(rows) paged=(total) {
            column "title" "Title" sortable;
            column "author" "Author" sortable;
            column "year" "Year" sortable numeric;
        }
        LinkButton("New book", "/books/new") primary;
    };
    ui.page("Books", shell(&ui, body))
}
```

The table draws links, not data: a header is a link to `?sort.books=title`, the search box
a `GET` form for `?q.books=`, the pager links to `?page.books=2`. `ui.table_query` reads
those back, and the handler filters, sorts and slices. With a database the same three
answers go into `WHERE`, `ORDER BY` and `LIMIT`.

## 3. The form

A mistake answers with the same page, what was typed still in the fields, a message beside
each one and a 422. A good post answers with a redirect and a flash, which the list shows.

In `src/books.rs`, add at the end:

```rust
#[derive(Default, Deserialize)]
pub struct BookForm {
    title: String,
    author: String,
    year: String,
}

impl BookForm {
    /// What is wrong with it, as `(field, message)`.
    fn errors(&self) -> Vec<(&'static str, &'static str)> {
        let mut errors = Vec::new();
        if self.title.trim().is_empty() {
            errors.push(("title", "Give the book a title."));
        }
        if self.author.trim().is_empty() {
            errors.push(("author", "Say who wrote it."));
        }
        let year = self.year.trim().parse::<i32>();
        if !year.is_ok_and(|y| (1450..=2100).contains(&y)) {
            errors.push(("year", "A year from 1450 to 2100."));
        }
        errors
    }

    fn book(&self, id: u32) -> Book {
        Book {
            id,
            title: self.title.trim().into(),
            author: self.author.trim().into(),
            year: self.year.trim().parse().unwrap_or_default(),
        }
    }
}

/// The form for new (`action` is the list) and edit (`action` is the book).
fn form(ui: &Ui, title: &str, action: &str, book: &BookForm, errors: &[(&str, &str)]) -> Page {
    let delete = format!("{action}/delete");
    let body = lui! {
        h1 { (title) }
        Form(action) submit="Save" errors=(errors) {
            text "title" "Title" required value=(book.title.as_str());
            text "author" "Author" required value=(book.author.as_str());
            text "year" "Year" required value=(book.year.as_str());
        }
        @if action != "/books" {
            Form(&delete) submit="Delete this book";
        }
    };
    ui.page(title, shell(ui, body))
}

pub async fn new(ui: Ui) -> Page {
    form(&ui, "New book", "/books", &BookForm::default(), &[])
}

pub async fn create(ui: Ui, Form(posted): Form<BookForm>) -> Result<Redirect, Page> {
    let errors = posted.errors();
    if !errors.is_empty() {
        return Err(form(&ui, "New book", "/books", &posted, &errors).invalid());
    }
    let mut books = books();
    let id = books.iter().map(|b| b.id).max().unwrap_or(0) + 1;
    books.push(posted.book(id));
    Ok(ui.redirect("/books").ok("Book added."))
}

pub async fn edit(ui: Ui, Path(id): Path<u32>) -> Result<Page, StatusCode> {
    let book = books().iter().find(|b| b.id == id).cloned();
    let book = book.ok_or(StatusCode::NOT_FOUND)?;
    let filled = BookForm {
        title: book.title,
        author: book.author,
        year: book.year.to_string(),
    };
    Ok(form(
        &ui,
        "Edit book",
        &format!("/books/{id}"),
        &filled,
        &[],
    ))
}

pub async fn update(
    ui: Ui,
    Path(id): Path<u32>,
    Form(posted): Form<BookForm>,
) -> Result<Redirect, Page> {
    let errors = posted.errors();
    if !errors.is_empty() {
        return Err(form(&ui, "Edit book", &format!("/books/{id}"), &posted, &errors).invalid());
    }
    if let Some(book) = books().iter_mut().find(|b| b.id == id) {
        *book = posted.book(id);
    }
    Ok(ui.redirect("/books").ok("Book saved."))
}

pub async fn delete(ui: Ui, Path(id): Path<u32>) -> Redirect {
    books().retain(|b| b.id != id);
    ui.redirect("/books").ok("Book deleted.")
}
```

The year is a text box read as a `String` on purpose: a number field refuses letters in the
browser, but the server has to answer a post that never went through a browser, and
`Form<T>` with `year: i32` would answer that one with Axum's bare 422 and no page.

## 4. The routes

In `src/lib.rs`, replace

```rust
pub mod look;
```

with

```rust
pub mod books;
pub mod look;
```

In `src/lib.rs`, replace

```rust
        .route("/theme", post(pages::theme))
```

with

```rust
        .route("/theme", post(pages::theme))
        .route("/books", get(books::list).post(books::create))
        .route("/books/new", get(books::new))
        .route("/books/{id}", get(books::edit).post(books::update))
        .route("/books/{id}/delete", post(books::delete))
```

The shell is private to `pages.rs`; open it and add the link. In `src/pages.rs`, replace

```rust
fn shell(ui: &Ui, body: Markup) -> Markup {
```

with

```rust
pub fn shell(ui: &Ui, body: Markup) -> Markup {
```

In `src/pages.rs`, replace

```rust
            link "Home" "/" icon=(Icon::House);
```

with

```rust
            link "Home" "/" icon=(Icon::House);
            link "Books" "/books" icon=(Icon::File);
```

`cargo run`, then open `http://127.0.0.1:3000/books`. Click a header twice, search for
"austen", go to page 2, save a book with no title. Then turn JavaScript off in the browser
and do it again: nothing changes, because none of it used any.

## 5. A test

The pages are functions of the request, so a test asks the router and reads the HTML.

Create `tests/books.rs`:

```rust
//! The books screen: sorted, searched, paged, and a form that shows its mistakes.

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use tower::ServiceExt;

async fn send(request: Request<Body>) -> (StatusCode, String, String) {
    let response = shelf::router().oneshot(request).await.unwrap();
    let status = response.status();
    let location = response.headers().get(header::LOCATION);
    let location = location
        .map(|v| v.to_str().unwrap().to_string())
        .unwrap_or_default();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, String::from_utf8(body.to_vec()).unwrap(), location)
}

async fn get(path: &str) -> String {
    let (status, html, _) = send(Request::get(path).body(Body::empty()).unwrap()).await;
    assert_eq!(status, StatusCode::OK, "{path}");
    html
}

async fn post(path: &str, form: &'static str) -> (StatusCode, String, String) {
    let request = Request::post(path)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(form));
    send(request.unwrap()).await
}

#[tokio::test]
async fn the_list_sorts_searches_and_pages() {
    // Ten rows a page, in the order they were added.
    let html = get("/books").await;
    assert!(html.contains("Emma") && !html.contains("Beloved"));
    assert!(get("/books?page.books=2").await.contains("Beloved"));
    // Newest first: the header link's URL.
    let html = get("/books?sort.books=-year").await;
    assert!(html.find("Beloved").unwrap() < html.find("Ulysses").unwrap());
    assert!(html.contains(r#"aria-sort="descending""#));
    // The search box's URL.
    let html = get("/books?q.books=austen").await;
    assert!(html.contains("Persuasion") && !html.contains("Dracula"));
}

#[tokio::test]
async fn a_mistake_comes_back_and_a_good_post_redirects() {
    let (status, html, _) = post("/books", "title=&author=Ann+Radcliffe&year=17x4").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(html.contains("Give the book a title."));
    assert!(html.contains("A year from 1450 to 2100."));
    // What was typed is kept.
    assert!(html.contains(r#"value="Ann Radcliffe""#));

    let (status, _, to) = post("/books", "title=Udolpho&author=Ann+Radcliffe&year=1794").await;
    assert_eq!((status, to.as_str()), (StatusCode::SEE_OTHER, "/books"));
    assert!(get("/books?q.books=radcliffe").await.contains("Udolpho"));
}
```

```sh
cargo test
```

## Next

- A database: [`examples/admin`](../../examples/admin) is this shape on SQLite through
  `sqlx`, with sign-in, roles and an audit log.
- The delete button asks nothing first. `ConfirmDialog` asks, with a `<dialog>` the browser
  opens and closes.
- The table's other parts (column filters, row selection and bulk actions, CSV, a column
  chooser) are setters on the same call: see the table's page on the demo site.
- [The same screen on Loco](tutorial-loco.md), where a generator writes it.
