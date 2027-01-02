# Blocked

Questions only the owner can answer. The name, hosting and Loco questions were answered on
2026-09-24, copy-paste mode and the first version on 2026-10-14, the `lui!` builder mode on
2026-11-17, the deletions and 0.3.0 as the first publish on 2027-01-01 (below). What is
still with the owner, as of 2027-01-02:

1. The crates.io publish, as 0.3.0: prepared, waiting on you to run the four commands
   under "The publish itself" below.
2. Posting the announcement (M26) and asking Loco for a link (M29), both after the publish.
3. Filing the Blitz and browser gaps that FINDINGS marks "the owner files it".
4. Which beta builders are deleted (M58, box 3): answered on 2027-01-01, below.
5. Running `docs/screen-reader.md` by hand with NVDA and VoiceOver (M58, box 7) and filling
   in its last table; a failed step goes to FINDINGS with its number.

## Which beta builders are deleted? (M58, box 3), answered

Answered on 2027-01-01: delete all eleven, the six blocks too (not copy-only). Done in
0.3.0; the question as it was asked follows.

All 54 beta builders were reviewed. Twenty are now stable and the other 34 are behind the
`unstable` feature, so nothing here blocks a release; the question is only what leaves the
crate. Nothing is deleted until you answer. My recommendation, eleven of the 34:

- `center`, `spacer`: one CSS declaration each, which `ui.stack` and `ui.cluster` already
  set. Delete.
- `hover_card`: hover only, so nothing on a touch screen or from the keyboard beyond what
  `popover` does. Delete.
- `marquee`: decoration; the only builder whose point is motion. Delete.
- `context_menu`: without script it is a `<details>` beside the target, which is `menu`.
  Delete, or later a setter on `Menu` for the right-click part.
- The six showcase blocks, `pricing_page`, `inbox_page`, `invoice_page`, `onboarding_page`,
  `billing_page`, `schedule_page`: each is one page of one app, with its words written in.
  Either delete them, or take them out of the crate's API and keep them as pages that
  `cargo lui add` copies into an app, which is what I recommend.

The other 23 stay behind the feature until each is used in an example and passes the
review. Answer per line (delete, keep behind the feature, or copy-only for the blocks) and
I close the box.

## Name, license and repository (M13, box 1), answered

Answered 2026-09-24: **license is MIT**. `license = "MIT"` is set in both manifests, and
`LICENSE` sits at the root with `luis-serrano-l` (the git user name) as the copyright holder.
Edit that line if you want your full name there.

Answered 2026-09-24: the name was `axum-nojs`. **Renamed 2026-09-25 to `loco-ui`**: "nojs"
promised no JavaScript while an optional script ships. The crates are `loco-ui`,
`loco-ui-caps`, `loco-ui-macros` and `loco-ui-test` (not published); classes, tokens, cookies,
attributes and routes use the `lui-` prefix (`.lui-dialog`, `--lui-accent`, `lui-ui`,
`data-lui`, `/lui/enhance.js`), and the macro is `lui!`. `loco-ui` was free on crates.io on
2026-09-25. Yours: rename the GitHub repository to `loco-ui` (GitHub redirects the old URL)
before the next push, since the manifests and README already point there.

Answered 2026-09-24: **the repository is https://github.com/luis-serrano-l/loco-ui**
(public), set as `repository` in both manifests.

## The publish itself (M13, box 4), on hold

On hold at the owner's request (2026-09-24). The first publish is **0.3.0** (answered
2027-01-01; 0.2.0, answered 2026-10-14, was prepared and never published); nothing is on
crates.io yet. The `release` skill bumped the manifests to 0.3.0 and cut the CHANGELOG on
2027-01-02. What follows up to the commands is the 0.2.0 history. The rename is done, `repository` is set, and
M37 made the three crates ready (`publish-dry-run` and `docsrs` jobs in CI). The `release`
skill bumped the manifests to 0.2.0 and dated the CHANGELOG on 2026-10-15, then stopped
before `cargo publish`. Publish
only on your yes; it is never run on your behalf.

State on 2026-10-16: the release commit and a test fix (`f0c3c5c`) are on main and every CI
job passed (`semver` runs only on pull requests, so it was skipped). To publish, in order:

```sh
cargo publish -p loco-ui-caps
cargo publish -p loco-ui-macros
cargo publish -p loco-ui
git tag v0.3.0 && git push --tags
```

After the publish: README "Install" and `docs/loco.md` switch from the git dependency to
`cargo add loco-ui` (and the installer's `rev=` pin to the crates.io version); tick ROADMAP
M13 box 4 and the "After the publish" section. The `semver` job needs nothing: since M58 it
blocks on every push, and `scripts/semver.sh --release` compares with the newest `v*` tag
once there is one.

Since M58 the tool also says which version this is. `scripts/semver.sh --release` compares
main with the "Release 0.2.0" commit of 2026-10-15 and fails: the changelog's "Since 0.2.0"
section holds breaking changes, and `Component`, `Icon` and `Cap` became
`#[non_exhaustive]`. Nothing was published, so either answer is honest: publish main as
0.2.0 (fold "Since 0.2.0" into the 0.2.0 section and tag the publish commit), or publish
it as 0.3.0 (the `release` skill bumps the three manifests). Answered 2027-01-01: 0.3.0.
The manifests say 0.3.0 and the changelog's `[0.2.0]` section is marked "not published".

## Rename to `nojs-ui`? (M26, box 1), answered

Answered 2026-09-24: keep `axum-nojs`. Reversed 2026-09-25: renamed to `loco-ui` (above).

## Launch: host the demo, post the announcement (M26, last box), partly answered

Hosting answered 2026-09-24: **a static snapshot on GitHub Pages.** Pages serves only static
files, so the snapshot shows every page as it renders, and `<dialog>`, `popover`, `<details>`
and tooltips still work. Forms, cookies and paging need the server, and a banner on every page
says so. The export (`scripts/snapshot.sh`) and the deploy (the `pages` job in `.github/workflows/rust.yml`,
run only after every other check passes) are done.
Yours: Settings → Pages → Source "GitHub Actions", then push `main`; the site lands at
https://luis-serrano-l.github.io/loco-ui/ (put that link in `docs/launch-post.md`).

Since M58 a real server can be hosted too: `demo/Dockerfile` and
`examples/loco-app/Dockerfile` build, run and pass their health checks (`docs/deploy.md`,
`scripts/images.sh`). Yours: pick a container host and an address, set `JWT_SECRET` and
`DEMO_RESET_MINUTES` for the notes app, and tell me the two addresses for the README and
the Pages banner. I push no image and deploy nothing.

Posting stays with you and waits for the publish: the draft is `docs/launch-post.md`, and the
suggested order is crate first, then r/rust and This Week in Rust, with the Pages link filled in.

Done locally: the crates.io keywords are `loco`, `maud`, `ssr`, `components` and `axum`.
`progressive-enhancement` is longer than crates.io's 20-character limit, so the phrase is in
the description instead.

## Make Loco the primary target? (M27, box 1), answered

Answered 2026-09-24: **yes, as a `loco` feature on `loco-ui`**, not a separate crate. The rest
of M27 is unblocked. The Loco API names in ROADMAP M27 are from memory and get checked against
loco-rs's source before anything is built on them.

## Reply to Blitz issue #923

Posted on 2026-09-23 after the owner's approval:
https://github.com/DioxusLabs/blitz/issues/923#issuecomment-5800768284

## Ask Loco to link loco-ui (M29, last box), open

An outward action, and it waits for the publish (M13/M29): a crate that is only a git
dependency is a hard thing to link to. Suggested, once `loco-ui` is on crates.io: a post in
Loco's GitHub Discussions ("Show and tell"), not an issue, along these lines:

> loco-ui: server-rendered scaffolds for Loco 1.x. `cargo lui install` adds an initializer
> and scaffold templates, so `cargo loco generate scaffold` writes HTML controllers and Maud
> views (Post/Redirect/Get, validation that re-renders, paging from `PagerMeta`), and
> `cargo lui auth` writes sign-in, sign-up, reset and magic-link pages. Every page works with
> JavaScript off (tested in CI with a script-less renderer); an optional 18 KB script (5.7 KB gzipped) updates
> pages in place. Example app: examples/loco-app. Would a link from the generators docs,
> next to the note on the removed `--html` scaffolds, be welcome?

Yours: whether, when and where to post it.

## File the Blitz and browser gaps upstream (M30 and later), open

Filing an issue is an outward action, so these wait on you. Each FINDINGS.md entry below says
"no upstream issue yet; the owner files it" (or close to it). Blitz is 0.3.0-beta.2.

M30 · The Linear / Magic UI look:

1. `@starting-style` is parsed but never applied: Stylo resolves starting styles only in its
   Gecko build (`maybe_resolve_starting_style` is `cfg(feature = "gecko")`).
2. `get_client_bounding_rect` ignores `translate` and `scale`.
3. `@property` is unsupported: a registered property's `initial-value` is ignored and
   `@keyframes` cannot animate it.
4. `@supports (animation-timeline: view())` is true, but no scroll timeline runs.
5. `@media (prefers-reduced-motion: no-preference)` never matches.
6. The card `.glow()`, a `z-index: -1` `::after` inside an `isolation: isolate` element with
   a sized `radial-gradient`, is not painted; the cause is not isolated yet.

Later milestones:

7. M34: Stylo does not know `interpolate-size`.
8. M36: Blitz paints a `position: relative` element with a `z-index` at the page origin.
9. M39: Blitz always takes the light side of `light-dark()` (Stylo's servo device answers
   `is_dark_color_scheme` with `false`).
10. M41: a whole-row link needs `position: relative` on a `<tr>`; Safari is not checked.
11. M41: Blitz paints the sticky first column, the group rows and the tinted rows at the
    page origin (the M36 gap again).
12. M40d: Blitz has no `popover`, `::scroll-button()` or `::scroll-marker`.
13. M40b: Blitz places an absolutely positioned `<summary>` at its static position.

Suggested: one issue per item on github.com/DioxusLabs/blitz (items 1, 3, 4 and 5 can share
one "motion features" issue if the maintainers prefer; item 9 may belong on servo/stylo; item
10 is a Safari check, not a Blitz bug), each with a minimal HTML file, then replace the
phrase in FINDINGS.md with the links. Nothing in the library waits on it: every effect has
its at-rest fallback proved in Blitz today.

## The Timeline copies Flowbite (M40b), answered

CLAUDE.md convention 9 says each component copies one of Radix Themes, Origin UI, shadcn/ui,
Tremor or Dice UI. `loco-ui/src/timeline.rs` (M40b) copies the Flowbite Timeline, which is
not on that list, as the M40b box asked. Answered 2026-10-15: restyle it. It now copies the
Origin UI Timeline.

## One snippet style: `/wizard` and `/palette` (M34, "One snippet style" box), answered and built

The wizard's and the palette's handlers call methods on the builder after building it
(`wizard.at(step)`, `.is_last(..)`, `.link(..)`; `palette.exact()`), and `lui!` only returned
`Markup`. Answered 2026-11-17: **a builder mode in `lui!`**. M48 built it:
`lui!(build: Wizard("signup", "/wizard") { step "Account" (..); .. })` expands to the same
chain and returns the builder. Both snippets use it, and a demo test keeps snippets from
going back to chains.

## Copy-paste mode (M29 / M43), answered and built

Answered 2026-10-14: **yes, build `cargo lui add <component>`**, option 1: the vendored
file is the component's own `loco-ui/src/<name>.rs` kept whole (header, `PROPS`, CSS,
doctests), registered in the app through an extension trait on `Ui`. M43 built it (`cargo lui add`);
22 modules can be copied, the others use crate-private helpers.

## First published version, answered

Answered again on 2027-01-01: the first publish is **0.3.0**, since main broke the API
that the 0.2.0 release commit had. The earlier answer follows.

Answered 2026-10-14: the API under `[0.1.0]` in CHANGELOG no longer exists, so the first
publish is **0.2.0**. CHANGELOG has `[0.1.0]` as an unpublished prototype and every change
since under `[0.2.0] - unreleased`, with a list of the breaking changes. The publish itself
stays with the owner.

## Text setters: `Cow` or `&'a str` (M38), decided, yours to reverse

M38 asked for `impl Into<Cow<'a, str>>` text setters only if a spike showed `lui!` and
`PROPS` survive them. The spike on `Dialog::title` compiled and `lui!` was unaffected, but
`PROPS` then lists two spellings of one argument and every builder would have to change at
once, so the change was rejected: text setters stay `&'a str`. The reasoning is in
`docs/api.md`, "Text arguments borrow (`&'a str`, not `Cow`)". `Tokens` values are
`Cow<'static, str>` (M39); that is a separate case. Nothing to do unless you want `Cow`
after all.
