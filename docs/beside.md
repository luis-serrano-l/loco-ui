# Beside Tailwind, htmx and Alpine

loco-ui does not need any of them, and an app that already has one does not have to drop
it. This page says what happens when each is loaded on a loco-ui page, and the one setting
each needs. Everything here was measured in Chrome and Firefox with Tailwind 4.3.5, htmx
2.0.11 and Alpine 3.17.6, under the strict policy of [Security](security.md);
`scripts/browser-check.mjs` loads each into a demo page beside the enhancement script and
fails on an uncaught error or a policy violation.

Two facts explain most of it:

- The stylesheet sits in cascade layers (`@layer lui.reset, lui.tokens, lui.components,
  lui.blocks, lui.modes`). Any layer declared after it wins over it, and unlayered CSS
  wins over every layer.
- The script listens on `document` and acts only on what the markup marks (`data-lui`,
  a `lui-*` class). It adds no listener to an element, so it does not care who put the
  element there.

An app adds its files with `Page::stylesheet("/app.css")` and
`Page::head(html! { script src="/htmx.min.js" defer {} })`. Serve them from your own
origin: the policy allows `'self'` only.

## Tailwind

Import Tailwind without Preflight, its reset:

```css
@layer theme, base, components, utilities;
@import "tailwindcss/theme.css" layer(theme);
@import "tailwindcss/utilities.css" layer(utilities);
```

Then a component looks as it did, and a utility class on one wins, because `utilities` is
declared after the library's layers: `class="lui-button p-8 rounded-none"` gets Tailwind's
padding and corners. Utilities that lean on Preflight still work (`border` draws a solid
1px line), since the library's own reset does the same job.

With the usual `@import "tailwindcss";` Preflight lands in `base`, which also comes after
the library's layers, so it beats the components. Measured on the button page:

| Element | With Preflight |
|---|---|
| `.lui-button` | padding 0, border width 0 |
| `h1`, `h2` | 16px, weight 400 |
| `body` | Tailwind's font stack |

Two more things to know. CSS in `Look::css` or `Page::css` is unlayered, so it wins over a
utility; put a rule in a layer of your own if a utility should be able to override it.
And Tailwind's colours and spacing are its own: the components read `--lui-*` tokens
([Theming](theming.md)) and do not change when the Tailwind theme does.

## htmx

Loaded with nothing marked, htmx leaves the page alone: a sort link in a swap root is
fetched once, by the enhancement script, and swapped in place as before. An element with
`hx-get` on the same page works.

- **`hx-boost`.** htmx cancels the click and the script stands back (it leaves any click
  or submit another script has cancelled), so a boosted link is fetched once, by htmx,
  which replaces the body. Use one of the two for a given link; boosting the whole body
  turns the in-place swaps into htmx body swaps.
- **Markup htmx swaps in.** Forms, links, menus and keys work at once, since the script
  listens on `document`. Two things are set up per swap and need telling: a code block's
  copy button stays hidden, and a resizable handle is not focusable, until the root hears
  `lui:swap`. One line forwards htmx's event:

  ```js
  document.addEventListener("htmx:afterSwap", (e) =>
    e.target.dispatchEvent(new CustomEvent("lui:swap", { bubbles: true })));
  ```

- **`hx-*` inside a swap root.** The script replaces the root with new elements htmx has
  not seen. Process them on the event the script sends after every swap:
  `document.addEventListener("lui:swap", (e) => htmx.process(e.target))`.
- **The policy.** `hx-on:*` attributes evaluate a string, which `script-src 'self'`
  refuses (the handler does not run and the console shows an `EvalError`). Write the
  handler in your script file instead. The `<style>` htmx adds for its indicator is
  allowed.

## Alpine

Use the CSP build (`@alpinejs/csp`). The standard build evaluates every expression as a
string, and under `script-src 'self'` each one throws and nothing happens. With the CSP
build, `x-data="{ n: 1 }"`, `x-on:click="n++"`, `x-text` and `x-show` work with no error.

- State outside a swap root survives a swap.
- State inside one does not: the root is replaced by the server's new markup, and Alpine
  starts that markup again from its `x-data`. Keep what must survive in the URL or a cookie
  ([State](state.md)), or put the `x-data` on an element around the root.
- Markup that arrives in a swap is started by Alpine on its own; no call is needed.

## Turning the script off

`Page::without_script()` leaves the script out of one page; every component on it then
works by full page loads, which is what the no-script tests check on every route. There is
no switch for a single component: a root is in-place because it carries `data-lui="swap"`,
and the script leaves a link that has a `target` attribute, and any click or submit your
own listener has cancelled.
