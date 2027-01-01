//! `cargo lui` on a fresh Loco app. `tests/fresh-loco-app` is
//! `loco new -n fresh_app --db sqlite --bg blocking --assets none` (loco 1.2.0; its lock now at loco 1.4) trimmed to
//! what `cargo check`, the installer and `generate scaffold` read: `Cargo.toml`, `Cargo.lock`,
//! `.cargo/config.toml` (the `loco-tool` alias the generator runs), `config/`, `src/`,
//! `migration/` and `tests/models/mod.rs` (where the generator adds each model's test).
//!
//! The tests marked `#[ignore]` build what the commands write (Loco and SeaORM, a few minutes
//! the first time), so CI runs them with `--include-ignored`; they share one target directory.

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fresh-loco-app");
const SOURCE: &str = env!("CARGO_MANIFEST_DIR");

/// A copy of the fixture in `target/`, so every run starts from `loco new`'s files.
fn fresh_copy(name: &str) -> PathBuf {
    let dir = scratch(name);
    copy_dir(Path::new(FIXTURE), &dir);
    dir
}

/// An empty `target/lui-install/<name>`.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(SOURCE).join("../target/lui-install").join(name);
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// Run the installer on `app` against this checkout; its stdout.
fn install(app: &Path) -> String {
    lui(&["install"], app, &["--dep-path", SOURCE])
}

/// `cargo lui <command> <app> <rest..>`; its stdout, after checking it succeeded.
fn lui(command: &[&str], app: &Path, rest: &[&str]) -> String {
    let out = run(command, Some(app), rest);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn run(command: &[&str], app: Option<&Path>, rest: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cargo-lui"))
        .arg("lui")
        .args(command)
        .args(app)
        .args(rest)
        .env("CARGO_TARGET_DIR", target())
        .output()
        .unwrap()
}

/// `cargo lui add <names..> --app <app> <rest..>`; its stdout.
fn add(app: &Path, names: &[&str], rest: &[&str]) -> String {
    let app = app.to_str().unwrap();
    let out = run(
        &[&["add"], names, &["--app", app], rest].concat(),
        None,
        &[],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn read(app: &Path, file: &str) -> String {
    fs::read_to_string(app.join(file)).unwrap()
}

/// The target directory the built apps share. `LUI_INSTALL_TARGET` names another, an empty
/// one to time a build from nothing (the tutorials' "under fifteen minutes").
fn target() -> PathBuf {
    if let Some(dir) = std::env::var_os("LUI_INSTALL_TARGET") {
        return PathBuf::from(dir);
    }
    Path::new(SOURCE).join("../target/lui-install-target")
}

/// `cargo <args>` in `app`, checked.
fn cargo(app: &Path, args: &[&str]) -> String {
    let out = Command::new(env!("CARGO"))
        .args(args)
        .current_dir(app)
        .env("CARGO_TARGET_DIR", target())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "cargo {}: {}{}",
        args.join(" "),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn install_writes_every_piece_once() {
    let app = fresh_copy("once");
    let first = install(&app);
    assert_eq!(first.matches("wrote").count(), 4, "{first}");
    assert_eq!(first.matches("edited").count(), 3, "{first}");
    assert_eq!(
        read(&app, ".loco-templates/scaffold/api/controller.t"),
        include_str!("../loco-templates/scaffold/api/controller.t")
    );
    let routes = read(&app, "src/app.rs");
    assert!(routes.contains("Ok(vec![Box::new(loco_ui::loco::Initializer)])"));
    assert!(
        routes.contains(".fallback(loco_ui::blocks::not_found)"),
        "{routes}"
    );
    assert!(
        routes.contains(".layer(axum::middleware::from_fn(loco_ui::enhance::csp))"),
        "{routes}"
    );
    assert!(
        read(&app, "src/views/mod.rs").contains("pub mod auth;\npub mod layout;\npub mod look;\n")
    );
    assert!(read(&app, "src/views/layout.rs").contains("pub fn page(ui: &Ui"));
    assert!(read(&app, "src/views/look.rs").contains("pub static LOOK: Look"));
    let toml = read(&app, "Cargo.toml");
    assert!(toml.contains("\nloco-ui = { path = "), "{toml}");
    assert!(toml.contains("maud = \"0.27\""), "{toml}");

    let second = install(&app);
    assert!(
        !second.contains("wrote") && !second.contains("edited"),
        "{second}"
    );
    assert_eq!(second.matches("unchanged").count(), 7, "{second}");
}

#[test]
fn a_dry_run_writes_nothing() {
    let app = fresh_copy("dry");
    let before = read(&app, "src/app.rs");
    let out = lui(&["install"], &app, &["--dep-path", SOURCE, "--dry-run"]);
    assert_eq!(out.matches("would write").count(), 4, "{out}");
    assert_eq!(out.matches("would edit").count(), 3, "{out}");
    assert_eq!(read(&app, "src/app.rs"), before);
    assert!(!app.join("src/views/look.rs").exists());
}

#[test]
fn a_manifest_with_crlf_and_dotted_tables_keeps_them() {
    let app = fresh_copy("crlf");
    let toml =
        "[package]\r\nname = \"fresh_app\"\r\n\r\n[dependencies.loco-rs]\r\nversion = \"1.2\"\r\n";
    fs::write(app.join("Cargo.toml"), toml).unwrap();
    install(&app);
    let after = read(&app, "Cargo.toml");
    assert!(!after.replace("\r\n", "").contains('\n'), "{after:?}");
    assert!(
        after.contains("[dependencies]\r\nloco-ui = { path = "),
        "{after:?}"
    );
    assert!(
        after.contains("[dependencies.loco-rs]\r\nversion = \"1.2\"\r\n"),
        "{after:?}"
    );
}

#[test]
fn help_and_version() {
    let help = run(&["--help"], None, &[]);
    assert!(help.status.success());
    let help = String::from_utf8(help.stdout).unwrap();
    assert!(
        help.contains("cargo lui add NAME..") && help.contains("--dry-run"),
        "{help}"
    );
    let version = String::from_utf8(run(&["--version"], None, &[]).stdout).unwrap();
    assert!(
        version.starts_with(concat!("cargo-lui ", env!("CARGO_PKG_VERSION"))),
        "{version}"
    );
    let unknown = run(&["install", "--nope"], None, &[]);
    assert_eq!(unknown.status.code(), Some(2));
}

#[test]
fn the_git_dependency_is_pinned_to_a_commit() {
    let app = fresh_copy("rev");
    lui(&["install"], &app, &["--rev", "0123abc"]);
    let toml = read(&app, "Cargo.toml");
    assert!(
        toml.contains(r#"loco-ui = { git = "https://github.com/luis-serrano-l/loco-ui", rev = "0123abc", features = ["loco"] }"#),
        "{toml}"
    );
}

#[test]
fn auth_writes_the_account_pages_once() {
    let app = fresh_copy("auth");
    install(&app);
    let first = lui(&["auth"], &app, &[]);
    assert_eq!(first.matches("wrote").count(), 2, "{first}");
    assert_eq!(
        read(&app, "src/controllers/account.rs"),
        include_str!("../loco-templates/auth/controller.rs")
    );
    assert!(read(&app, "src/controllers/mod.rs").contains("pub mod account;"));
    assert!(read(&app, "src/views/mod.rs").contains("pub mod account;"));
    let routes = read(&app, "src/app.rs");
    assert!(
        routes.contains("below\n            .add_route(controllers::account::routes())\n"),
        "{routes}"
    );
    assert!(
        routes.contains(r#"vec![Box::new(loco_ui::loco::Initializer), Box::new(loco_ui::loco::SignIn("/signin"))]"#),
        "{routes}"
    );
    let welcome = read(&app, "src/mailers/auth/welcome/text.t");
    assert!(
        welcome.contains("{{host}}/verify/{{verifyToken}}"),
        "{welcome}"
    );
    assert!(read(&app, "src/mailers/auth/forgot/html.t").contains("{{host}}/reset/{{resetToken}}"));
    for config in ["development", "production", "test"] {
        let yaml = read(&app, &format!("config/{config}.yaml"));
        assert!(yaml.contains("  jwt:\n    # loco-ui's account pages keep the token in this cookie.\n    location:\n      from: Cookie\n      name: auth\n"), "{config}");
    }

    let second = lui(&["auth"], &app, &[]);
    assert!(
        !second.contains("wrote") && !second.contains("edited"),
        "{second}"
    );
}

#[test]
fn auth_needs_the_dependency_first() {
    let app = fresh_copy("auth-first");
    let out = run(&["auth"], Some(&app), &[]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("run `cargo lui install` first"));
}

/// The installer's hash of a file (FNV-1a, 64 bits), as its record `.cargo-lui` writes it.
fn hash(text: &str) -> String {
    let fnv = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, byte| {
        (h ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{fnv:016x}")
}

/// An app that ran `install` and `auth` on an older version: three files as that version
/// wrote them (recorded with their hashes), one of them edited since.
#[test]
fn an_older_install_is_upgraded_and_an_edit_is_kept() {
    let app = fresh_copy("upgrade");
    lui(&["install"], &app, &["--rev", "0123abc"]);
    lui(&["auth"], &app, &[]);
    let record = read(&app, ".cargo-lui");
    for file in [
        ".loco-templates/scaffold/api/controller.t",
        ".loco-templates/scaffold/api/dto.t",
        "src/views/layout.rs",
        "src/views/look.rs",
        "src/controllers/account.rs",
        "src/views/account.rs",
    ] {
        let line = format!("{} {file}\n", hash(&read(&app, file)));
        assert!(record.contains(&line), "{line}{record}");
    }

    let old = "// what an older cargo-lui wrote\n";
    let dto = ".loco-templates/scaffold/api/dto.t";
    let (look, views) = ("src/views/look.rs", "src/views/account.rs");
    let mut older = record.clone();
    for file in [dto, look, views] {
        older = older.replace(&hash(&read(&app, file)), &hash(old));
        fs::write(app.join(file), old).unwrap();
    }
    fs::write(app.join(".cargo-lui"), &older).unwrap();
    fs::write(
        app.join(look),
        "// what an older cargo-lui wrote\n// mine\n",
    )
    .unwrap();

    let dry = lui(&["install"], &app, &["--rev", "4567def", "--dry-run"]);
    assert_eq!(dry.matches("would upgrade").count(), 1, "{dry}");
    assert!(dry.contains("would edit"), "{dry}");
    assert_eq!(read(&app, dto), old);
    assert_eq!(read(&app, ".cargo-lui"), older);

    let out = lui(&["install"], &app, &["--rev", "4567def"]);
    assert_eq!(out.matches("upgraded").count(), 1, "{out}");
    assert_eq!(out.matches("kept").count(), 1, "{out}");
    assert_eq!(out.matches("edited ").count(), 1, "{out}");
    assert!(!out.contains("wrote"), "{out}");
    assert_eq!(
        read(&app, dto),
        include_str!("../loco-templates/scaffold/api/dto.t")
    );
    assert!(read(&app, look).ends_with("// mine\n"));
    let toml = read(&app, "Cargo.toml");
    assert!(
        toml.contains(r#"rev = "4567def""#) && !toml.contains("0123abc"),
        "{toml}"
    );

    let auth = lui(&["auth"], &app, &[]);
    assert_eq!(auth.matches("upgraded").count(), 1, "{auth}");
    assert_eq!(
        read(&app, views),
        include_str!("../loco-templates/auth/views.rs")
    );
    // The record is back to what a fresh install wrote, but for the edited file, which
    // keeps the hash it was written with: reverting the edit makes it upgradable again.
    assert_eq!(
        read(&app, ".cargo-lui"),
        record.replace(
            &hash(include_str!("../loco-templates/install/look.rs")),
            &hash(old)
        )
    );

    let again = lui(&["install"], &app, &["--rev", "4567def"]);
    assert!(
        !again.contains("upgraded") && !again.contains("edited "),
        "{again}"
    );
    fs::write(app.join(look), old).unwrap();
    assert!(lui(&["install"], &app, &["--rev", "4567def"]).contains("upgraded"));

    // The same files checked out with CRLF line ends are the same files.
    let crlf = read(&app, look).replace('\n', "\r\n");
    fs::write(app.join(look), &crlf).unwrap();
    let windows = lui(&["install"], &app, &["--rev", "4567def"]);
    assert!(!windows.contains("upgraded"), "{windows}");
    assert_eq!(read(&app, look), crlf);
}

/// A dependency the owner pointed somewhere else is theirs: a path stays a path.
#[test]
fn an_upgrade_leaves_a_path_dependency() {
    let app = fresh_copy("upgrade-path");
    install(&app);
    let toml = read(&app, "Cargo.toml");
    lui(&["install"], &app, &["--rev", "4567def"]);
    assert_eq!(read(&app, "Cargo.toml"), toml);
}

#[test]
fn an_edited_file_is_kept() {
    let app = fresh_copy("edited");
    install(&app);
    fs::write(app.join("src/views/layout.rs"), "// mine\n").unwrap();
    assert!(install(&app).contains("kept"));
    assert_eq!(read(&app, "src/views/layout.rs"), "// mine\n");
}

#[test]
fn a_directory_that_is_not_a_loco_app_is_refused() {
    let out = run(&["install", SOURCE], None, &[]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("not a Loco app"));
}

/// `add` copies the file whole under the prefix, registers it once, and `--diff` shows an
/// edit against loco-ui's copy.
#[test]
fn add_copies_a_component_into_the_app() {
    let app = fresh_copy("add");
    install(&app);
    let dry = add(&app, &["badge"], &["--dry-run"]);
    assert!(
        dry.contains("would write") && !app.join("src/ui").exists(),
        "{dry}"
    );
    let out = add(&app, &["badge", "record_page"], &[]);
    assert!(out.contains("ui.app_badge(..)"), "{out}");
    let copy = read(&app, "src/ui/app_badge.rs");
    assert!(
        copy.starts_with("//! # AppBadge\n//!\n//! Copied from loco-ui"),
        "{copy}"
    );
    assert!(copy.contains("//! # use fresh_app::ui::*;"));
    assert!(copy.contains("pub trait AppBadgeExt {") && copy.contains("impl AppBadgeExt for Ui {"));
    assert!(copy.contains("pub const PROPS") && copy.contains(".app-badge {"));
    let blocks = read(&app, "src/ui/app_record_page.rs");
    assert!(blocks.contains("pub trait AppRecordPageExt"));
    let modules = read(&app, "src/ui/mod.rs");
    assert!(
        modules.contains("pub mod app_badge;\npub use app_badge::{AppBadge, AppBadgeExt};\n"),
        "{modules}"
    );
    assert!(read(&app, "src/lib.rs").contains("pub mod ui;"));
    let look = read(&app, "src/views/look.rs");
    assert!(
        look.contains("css: &[crate::ui::app_badge::CSS, crate::ui::app_record_page::CSS],"),
        "{look}"
    );

    let again = add(&app, &["badge"], &[]);
    assert!(
        !again.contains("wrote") && !again.contains("edited"),
        "{again}"
    );
    assert!(add(&app, &["badge"], &["--diff"]).contains("same"));
    fs::write(
        app.join("src/ui/app_badge.rs"),
        copy.replace("A short label", "A label"),
    )
    .unwrap();
    let diff = add(&app, &["badge"], &["--diff"]);
    assert!(
        diff.contains("-//! A short label") && diff.contains("+//! A label"),
        "{diff}"
    );
    assert!(add(&app, &["badge"], &[]).contains("kept"));
    assert!(add(&app, &["badge"], &["--view"]).starts_with("//! # AppBadge"));

    let refused = run(&["add", "table", "--app", app.to_str().unwrap()], None, &[]);
    assert!(String::from_utf8_lossy(&refused.stderr).contains("cannot be copied yet"));
}

#[test]
fn list_and_info() {
    let list = String::from_utf8(run(&["list"], None, &[]).stdout).unwrap();
    assert!(
        list.contains("badge") && !list.contains("enhance"),
        "{list}"
    );
    let info = String::from_utf8(run(&["info", "badge"], None, &[]).stdout).unwrap();
    assert!(
        info.contains("Badge (stable, `Badge` in lui!)") && info.contains("shimmer"),
        "{info}"
    );
}

#[test]
fn eject_copies_the_library_into_vendor() {
    let app = fresh_copy("eject-files");
    install(&app);
    lui(&["eject"], &app, &[]);
    let toml = read(&app, "Cargo.toml");
    assert!(
        toml.contains(r#"loco-ui = { path = "vendor/loco-ui", features = ["loco"] }"#),
        "{toml}"
    );
    assert!(toml.contains("exclude = [\"vendor\"]"), "{toml}");
    let lib = read(&app, "vendor/loco-ui/Cargo.toml");
    assert!(
        lib.contains("maud = { version = \"0.27\", features = [\"axum\"] }"),
        "{lib}"
    );
    assert!(app.join("vendor/loco-ui/src/badge.rs").is_file());
    assert!(app.join("vendor/loco-ui-macros/src/lib.rs").is_file());
    assert!(!app.join("vendor/loco-ui/tests/fresh-loco-app").exists());
}

#[test]
fn new_writes_an_axum_starter() {
    let app = scratch("new-axum");
    let out = lui(&["new"], &app, &["--dep-path", SOURCE]);
    assert!(out.contains("cargo run"), "{out}");
    assert!(read(&app, "Cargo.toml").contains("name = \"new_axum\""));
    assert!(read(&app, "src/main.rs").contains("new_axum::router()"));
    assert!(read(&app, "src/lib.rs").contains(".layer(axum::middleware::from_fn(enhance::csp))"));
    let refused = run(&["new"], Some(&app), &[]);
    assert!(String::from_utf8_lossy(&refused.stderr).contains("not empty"));
}

/// With the account pages, every component `add` can copy, and three scaffolds from the
/// installed templates: one field of every kind they tell apart (text, dates and times,
/// numbers, a bool, enums required and optional, the owner's `user_id`, which the form leaves
/// out), then a required reference nested under its parent (`--parent gadget`) and an
/// optional one. `cargo test --lib` runs each controller's generated test (the search and
/// sort SQL), `--doc` the copied components' doctests.
/// The generator runs `sea-orm-cli` for the entities, so that must be installed.
#[test]
#[ignore]
fn the_installed_app_compiles() {
    let app = fresh_copy("check");
    install(&app);
    lui(&["auth"], &app, &[]);
    let copyable: Vec<&str> = include_str!("../src/bin/cargo-lui/add.rs")
        .split("pub const COPYABLE")
        .nth(1)
        .and_then(|s| s.split("];").next())
        .unwrap()
        .lines()
        .filter_map(|l| l.trim().strip_prefix('"')?.strip_suffix("\","))
        .map(|m| m.trim_start_matches("blocks/"))
        .collect();
    assert!(copyable.len() > 20, "{copyable:?}");
    add(&app, &copyable, &[]);
    let scaffold = |fields: &[&str], rest: &[&str]| {
        let mut args = vec!["scaffold"];
        args.extend(fields);
        args.extend(["--app", app.to_str().unwrap()]);
        args.extend(rest);
        let out = run(&args, None, &[]);
        assert!(
            out.status.success(),
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    };
    scaffold(
        &[
            "gadget",
            "name:string!",
            "body:text",
            "due:date!",
            "at:tstz",
            "starts:tstz!",
            "opens:time",
            "price:float",
            "qty:int!",
            "size:small_int",
            "done:bool!",
            "status:enum:draft,published!",
            "kind:enum:small,large",
            "user:references",
        ],
        &[],
    );
    scaffold(
        &["widget", "title:string!", "gadget:references"],
        &["--parent", "gadget"],
    );
    scaffold(&["doodad", "title:string!", "gadget:references?"], &[]);
    let widgets = read(&app, "src/controllers/widgets.rs");
    assert!(
        widgets.contains(".prefix(\"/gadgets/{parent}/widgets\")"),
        "{widgets}"
    );
    assert!(read(&app, "src/app.rs").contains("controllers::widgets::nested_routes()"));
    // `build`, not `check`: the generator's runs built everything already.
    cargo(&app, &["build"]);
    let tests = cargo(&app, &["test", "--lib"]);
    assert!(
        tests.contains("the_list_searches_and_sorts ... ok"),
        "{tests}"
    );
    cargo(&app, &["test", "--doc"]);
}

/// `new --loco` from the fixture (in place of `loco new`): install, auth, the starter's pages
/// and the demo account, built.
#[test]
#[ignore]
fn the_loco_starter_compiles() {
    let app = scratch("new_loco");
    lui(
        &["new"],
        &app,
        &["--loco", "--from", FIXTURE, "--dep-path", SOURCE],
    );
    let routes = read(&app, "src/app.rs");
    assert!(
        routes.contains(".add_route(controllers::home::routes())"),
        "{routes}"
    );
    assert!(
        routes.contains("async fn before_run") && routes.contains("SignIn"),
        "{routes}"
    );
    cargo(&app, &["build"]);
}

/// `new` (Axum): its own tests pass, and its check script's clippy is clean.
#[test]
#[ignore]
fn the_axum_starter_passes_its_tests() {
    let app = scratch("new_axum_built");
    lui(&["new"], &app, &["--dep-path", SOURCE]);
    cargo(&app, &["fmt", "--check"]);
    cargo(&app, &["clippy", "--all-targets", "--", "-D", "warnings"]);
    cargo(&app, &["test"]);
}

/// After `eject`, the app builds on its own copy of the library.
#[test]
#[ignore]
fn an_ejected_app_compiles() {
    let app = fresh_copy("eject");
    install(&app);
    lui(&["eject"], &app, &[]);
    cargo(&app, &["check"]);
}

/// One instruction of a tutorial page (`docs/start/tutorial-*.md`), in the order written.
#[derive(Debug, PartialEq)]
enum Step {
    /// A line of an `sh` block.
    Run(String),
    /// "Create `file`:" and the block under it.
    Create(String, String),
    /// "In `file`, add at the end:" and the block under it.
    Append(String, String),
    /// "In `file`, replace", a block, "with", a block.
    Replace(String, String, String),
}

/// The steps of a tutorial page. Every fenced block has to be one: a block the test would
/// not run is a block nobody checks, so it fails here.
fn steps(markdown: &str) -> Vec<Step> {
    let mut steps = Vec::new();
    let mut said = "";
    let mut replacing: Option<(String, String)> = None;
    let mut lines = markdown.lines();
    while let Some(line) = lines.next() {
        let Some(language) = line.strip_prefix("```") else {
            if !line.trim().is_empty() {
                said = line.trim();
            }
            continue;
        };
        let mut block = String::new();
        for inner in lines.by_ref().take_while(|l| *l != "```") {
            block.push_str(inner);
            block.push('\n');
        }
        // "… In `src/lib.rs`, replace": the file between the last pair of backticks.
        let file = || {
            let name = said.rsplit('`').nth(1);
            name.unwrap_or_else(|| panic!("no file named in: {said}"))
                .to_string()
        };
        if language == "sh" {
            let commands = block.lines().map(|l| l.split(" #").next().unwrap().trim());
            steps.extend(
                commands
                    .filter(|l| !l.is_empty())
                    .map(|l| Step::Run(l.into())),
            );
        } else if said == "with" {
            let (file, old) = replacing
                .take()
                .expect("a \"with\" block after a \"replace\"");
            steps.push(Step::Replace(file, old, block));
        } else if said.ends_with(", replace") {
            replacing = Some((file(), block));
        } else if said.ends_with(", add at the end:") {
            steps.push(Step::Append(file(), block));
        } else if said.starts_with("Create `") {
            steps.push(Step::Create(file(), block));
        } else {
            panic!("a block the test does not run, under: {said}");
        }
    }
    assert!(replacing.is_none(), "a \"replace\" block with no \"with\"");
    steps
}

/// Do what a tutorial page says, in a new directory: its commands (the installer is the
/// binary built here, `new --loco` starts from the fixture in place of `loco new`, and the
/// lines that install a tool or start a server are left out) and its file edits. The page
/// ends with `cargo test`, so this fails when its own test does. Returns the seconds taken.
fn follow(name: &str, markdown: &str) -> u64 {
    let started = std::time::Instant::now();
    let mut dir = scratch(name);
    fs::create_dir_all(&dir).unwrap();
    let mut tested = false;
    for step in steps(markdown) {
        match step {
            Step::Run(line) => {
                let words: Vec<&str> = line.split_whitespace().collect();
                match words.as_slice() {
                    ["cargo", "install", ..] | ["cargo", "loco", "start"] => {}
                    ["cd", to] => dir = dir.join(to),
                    ["cargo", "lui", "new", app, rest @ ..] => {
                        let from: &[&str] = if rest.contains(&"--loco") {
                            &["--from", FIXTURE]
                        } else {
                            &[]
                        };
                        let rest = [rest, from, &["--dep-path", SOURCE]].concat();
                        lui(&["new"], &dir.join(app), &rest);
                    }
                    ["cargo", rest @ ..] => {
                        tested |= rest.first() == Some(&"test");
                        cargo(&dir, rest);
                    }
                    _ => panic!("a command the test does not know: {line}"),
                }
            }
            Step::Create(file, text) => {
                let path = dir.join(&file);
                assert!(!path.exists(), "{file} is there already");
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, text).unwrap();
            }
            Step::Append(file, text) => {
                let was = read(&dir, &file);
                fs::write(dir.join(&file), format!("{was}\n{text}")).unwrap();
            }
            Step::Replace(file, old, new) => {
                let was = read(&dir, &file);
                assert_eq!(was.matches(&old).count(), 1, "{file} has not once:\n{old}");
                fs::write(dir.join(&file), was.replacen(&old, &new, 1)).unwrap();
            }
        }
    }
    assert!(tested, "{name}: the page never runs `cargo test`");
    // What the page has the reader paste is formatted and warning-free, as the starter's
    // `scripts/check.sh` asks.
    cargo(&dir, &["fmt", "--check"]);
    cargo(&dir, &["clippy", "--all-targets", "--", "-D", "warnings"]);
    started.elapsed().as_secs()
}

#[test]
fn a_tutorial_page_is_read_as_steps() {
    let page = "Intro.\n\n```sh\ncargo lui new shelf   # a comment\ncd shelf\n```\n\nCreate `src/a.rs`:\n\n```rust\nfn a() {}\n```\n\nThen. In `src/lib.rs`, replace\n\n```rust\nmod b;\n```\n\nwith\n\n```rust\nmod a;\nmod b;\n```\n\nIn `src/a.rs`, add at the end:\n\n```rust\nfn c() {}\n```\n";
    let run = |line: &str| Step::Run(line.into());
    assert_eq!(
        steps(page),
        [
            run("cargo lui new shelf"),
            run("cd shelf"),
            Step::Create("src/a.rs".into(), "fn a() {}\n".into()),
            Step::Replace(
                "src/lib.rs".into(),
                "mod b;\n".into(),
                "mod a;\nmod b;\n".into()
            ),
            Step::Append("src/a.rs".into(), "fn c() {}\n".into()),
        ]
    );
}

/// Both tutorials have steps and end with a test; the ignored tests below run them.
#[test]
fn the_tutorials_are_all_steps() {
    for page in [TUTORIAL_AXUM, TUTORIAL_LOCO] {
        let steps = steps(&tutorial(page));
        assert!(steps.len() > 8, "{steps:?}");
        assert_eq!(steps.last(), Some(&Step::Run("cargo test".into())));
    }
}

const TUTORIAL_AXUM: &str = "tutorial-axum.md";
const TUTORIAL_LOCO: &str = "tutorial-loco.md";

/// A page of `docs/start/`, read from the repository (it is outside the packaged crate).
fn tutorial(file: &str) -> String {
    read(Path::new(SOURCE), &format!("../docs/start/{file}"))
}

/// `docs/start/tutorial-axum.md` from an empty directory: the starter, the books screen as
/// the page writes it, then the page's own test of the sorted, searched and paged list and
/// the form that comes back.
#[test]
#[ignore]
fn the_axum_tutorial_runs_from_nothing() {
    let seconds = follow("tutorial_axum", &tutorial(TUTORIAL_AXUM));
    eprintln!("the Axum tutorial's commands and builds took {seconds} s");
}

/// `docs/start/tutorial-loco.md` the same way, from `loco new`'s files.
#[test]
#[ignore]
fn the_loco_tutorial_runs_from_nothing() {
    let seconds = follow("tutorial_loco", &tutorial(TUTORIAL_LOCO));
    eprintln!("the Loco tutorial's commands and builds took {seconds} s");
}

/// `examples/loco-app` generates its scaffolds from its own copy of the templates; that copy
/// is the library's, byte for byte, so what the example shows is what `cargo lui install` writes.
#[test]
fn the_example_app_scaffolds_from_the_library_templates() {
    let copy = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../examples/loco-app/.loco-templates/scaffold/api"
    );
    for (file, template) in [
        (
            "controller.t",
            include_str!("../loco-templates/scaffold/api/controller.t"),
        ),
        (
            "dto.t",
            include_str!("../loco-templates/scaffold/api/dto.t"),
        ),
    ] {
        let written = fs::read_to_string(Path::new(copy).join(file)).unwrap();
        assert!(
            written == template,
            "examples/loco-app/.loco-templates/scaffold/api/{file} differs from the library's"
        );
    }
}

/// `examples/loco-app`'s account pages are the templates as written, so its tests (every page
/// through Loco's router and Blitz) test what `cargo lui auth` writes.
#[test]
fn the_example_app_runs_the_generated_account_pages() {
    let example = concat!(env!("CARGO_MANIFEST_DIR"), "/../examples/loco-app/src");
    for (file, template) in [
        (
            "controllers/account.rs",
            include_str!("../loco-templates/auth/controller.rs"),
        ),
        (
            "views/account.rs",
            include_str!("../loco-templates/auth/views.rs"),
        ),
    ] {
        let written = fs::read_to_string(Path::new(example).join(file)).unwrap();
        assert!(
            written == template,
            "{file} differs from its template: rerun `cargo lui auth`"
        );
    }
}
