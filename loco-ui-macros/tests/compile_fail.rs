//! The errors a misspelled attribute, a missing required argument, a wrong value type, markup
//! among items, a component written as an item's argument and a misspelt choice (`tone="dangr"`) give, pinned so each keeps
//! pointing at what the caller wrote.
//!
//! The pinned text is the compiler's, and rustc rewords its notes from one release to the
//! next (1.100 and 1.101 both did). So the files in `tests/ui/` are those of one release,
//! named in `tests/ui/RUSTC`, and the test runs only on that one: CI installs it for this
//! test and sets `LUI_PINNED_RUSTC=1`, which turns "another compiler" from a skip into a
//! failure. To move the pin: write the new version in `RUSTC`, run with
//! `TRYBUILD=overwrite`, and change the toolchain in `.github/workflows/rust.yml` to match.

use std::process::Command;

/// The `major.minor` of the compiler cargo is running the tests with.
fn rustc_minor() -> Option<String> {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_owned());
    let out = Command::new(rustc).arg("--version").output().ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    let version = text.split_whitespace().nth(1)?;
    let mut parts = version.split('.');
    Some(format!("{}.{}", parts.next()?, parts.next()?))
}

#[test]
fn errors_point_at_what_was_written() {
    let pinned = include_str!("ui/RUSTC").trim();
    let running = rustc_minor();
    if running.as_deref() != Some(pinned) {
        let running = running.unwrap_or_else(|| "an unknown rustc".to_owned());
        assert!(
            std::env::var_os("LUI_PINNED_RUSTC").is_none(),
            "the messages in tests/ui are pinned to rustc {pinned}, this is {running}"
        );
        eprintln!(
            "skipped: the messages in tests/ui are pinned to rustc {pinned}, this is {running}"
        );
        return;
    }
    trybuild::TestCases::new().compile_fail("tests/ui/*.rs");
}
