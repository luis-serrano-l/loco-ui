# Draft: HTML scaffolds for Loco 1.x that work with JavaScript off

*A draft for the owner to edit and post (Loco's Discussions, r/rust, This Week in Rust, a
blog). Nothing here has been published.*

---

Since Loco 1.0, `cargo loco generate scaffold` no longer writes HTML views: it writes a JSON
API, and React pages when the app has a `frontend/`. **loco-ui** makes the same command write
HTML controllers and Maud views instead:

```sh
cargo lui new my_app --loco
cd my_app
cargo loco generate scaffold note title:string! body:text
cargo loco start
```

That is an app with sign-in, a list that pages, searches and sorts in the database, forms
that show their mistakes again and a delete that asks first. The pages are built from a
library of components in a Linear / Magic UI look: buttons, forms, dialogs, menus, tabs, data
tables, a calendar and date picker, uploads and a kanban board. It also works on plain Axum.

Every page works with JavaScript turned off, and that is tested, not claimed. CI renders
every demo route through [Blitz](https://github.com/DioxusLabs/blitz), a browser engine with
no script engine at all, and asserts layout on the result. A test allows exactly one optional
script per page and fails on anything inline. Every page is served under a strict
Content-Security-Policy (`script-src 'self'`, or `'none'` for a page without the script).

## How it works without script

The HTML platform does more than it used to: `<dialog>` and invoker commands, `popover`,
`<details name>` for tabs and accordions, anchor positioning, `:has()`, view transitions.
What the platform cannot do is a form post answered by a redirect (Post/Redirect/Get). State
lives in URLs and cookies, so every screen can be bookmarked and `curl`ed.

The server knows which browser it is talking to without script. Tiny `@supports` beacons set
one cookie per feature, and each component then sends only the variant that browser can use,
with no polyfills.

One optional 18 KB script (5.7 KB gzipped) makes the same markup update in place instead of
reloading. Block it and every page still works.

## What a page weighs

A demo page is 23–26 KB gzipped with the whole stylesheet inlined (19.5 KB of it). No script is required.

## Writing your own

Components are layered: primitives (button, input, card, badge, icon, layout), components
built only from them, widgets built from those, and yours. A component of your own is an
extension trait on `Ui`, a builder and a CSS const, about 30 lines. The guide's code runs as
a doctest.

## When not to use it

For an app that reacts on every keystroke, such as an editor, a live canvas or real-time
collaboration, use Leptos or Dioxus. This kit is for admin panels, dashboards, settings,
forms, content sites and public services: things that refresh per action and must work
everywhere.

Repository: https://github.com/luis-serrano-l/loco-ui · Demo: https://luis-serrano-l.github.io/loco-ui/
