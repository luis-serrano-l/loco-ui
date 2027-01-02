# Status

What you can use today, what may change, and what has not been checked yet.

## Published

Not on crates.io yet. Install from the repository, as the
[README](../README.md#quickstart) shows. The first published version will be 0.3.0; the
[changelog](../CHANGELOG.md) lists what each version changed.

## Supported

| What | Versions |
|---|---|
| Rust | 1.88 or newer; 1.94 or newer with the `loco` feature |
| Axum | 0.8 |
| Maud | 0.27 |
| Loco | 1.3 or newer, below 2 |

CI tests the oldest and the newest of each; [stability.md](stability.md#supported-versions)
has the details and says what counts as a breaking change.

66 builders are stable. They change only in a breaking release, with a migration note in
the changelog. Start with these twenty; each was reviewed against the conventions and
measured in a browser at 320 and 1280px:

| For | Builders |
|---|---|
| Layout | `stack`, `cluster`, `grid`, `split`, `card` |
| Forms | `button`, `input`, `select`, `combobox`, `form` |
| Data | `table`, `pagination`, `stat`, `badge`, `empty_state` |
| Overlays and navigation | `dialog`, `menu`, `tabs` |
| Feedback | `flash`, `toasts` |

Every page of the demo works with script off. A renderer with no script engine loads every
route in CI, and a test allows exactly one optional script.

## May change

23 builders are beta and compiled only with `features = ["unstable"]`. A setter of one may
be renamed in any release. [stability.md](stability.md#stable-and-beta) names them.

## Not yet

- **Safari.** Chrome and Firefox run the browser check in CI. Safari's support is read from
  compatibility data, not measured.
- **Screen readers.** The keyboard is checked in a browser and axe finds no serious
  violation, but [the screen-reader script](screen-reader.md) for NVDA and VoiceOver has not
  been run.
- **The sign-in code.** `cargo lui auth` writes sign-in, sign-up and password reset pages
  into your app. Nobody outside the project has reviewed that code;
  [security.md](security.md) says what it does.
- **Maintainers.** One person. There are no outside users yet that the project knows of.

## For contributors

The work queue, the open questions and the platform findings are in
[`docs/dev/`](dev/ROADMAP.md): `ROADMAP.md`, `BLOCKED.md` and `FINDINGS.md`.
