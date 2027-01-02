# Latency: what moved the numbers

A loco-ui page is one server round trip, so the round trip is the whole experience. This
page collects what was measured in M16, what moved and what did not, and the order to apply it
to your own server. The raw numbers and the reasoning are in `docs/dev/FINDINGS.md` (M16 sections).

How it was measured: `scripts/bench.sh` starts the release demo on port 3001 and reports curl
p50/p95 time to first byte and full response, cold (new connection) and warm (kept alive),
plus Firefox navigation timing (`scripts/bench-nav.mjs`, median of five).
`cargo bench -p loco-ui` times the render functions with criterion. All on loopback: real
networks make the byte savings count for more, not less.

## What moved

| Change | Before | After |
|---|---|---|
| Stylesheet built once (`OnceLock`), release profile `lto = "fat"` | `/` warm TTFB 0.33 ms | 0.17 ms |
| gzip for bodies of known size (`tower-http` `CompressionLayer`) | `/` 48.9 KB | 10.5 KB on the wire |
| Stylesheet minified once per process (`minify_css`) | `/` 48.9 KB plain | 41.8 KB (8.8 KB gzipped) |
| Firefox DOMContentLoaded on `/` (the two above together) | 66 ms | 33 ms |
| `enhance::slim`: enhanced requests get the page without its stylesheet | tab swap 39.9 KB | 3.2 KB (1.2 KB gzipped) |
| `<link rel="prefetch">` on the index | `/dialog` 24–46 ms, 8.9 KB | from cache, 0 bytes |
| `data-lui-prefetch`: fetch on hover/focus, reuse on click | request starts on click | starts on hover; the click reuses it (one request, checked in Firefox) |
| Streamed pages flush `<head>` as the first chunk | head and shell in one chunk with the body | first paint 50 ms while the last slot lands at 2 s |
| `layout` sizes its buffer once | 15.6 µs per page | 11.9 µs |
| `UiState` borrows until it must decode | 884 ns per request | 596 ns |
| HTTP/2 in the hyper example | HTTP/1.1 only: up to six connections | page, script and beacons on one connection |

## What did not

- **Brotli** at `tower-http`'s default quality came out slightly *larger* than gzip on these
  pages. Both are offered; the browser picks.
- **Streaming `/table`**: its body awaits nothing, and a streamed body loses `Content-Length`
  and compression (51 KB on the wire instead of 9 KB). Stream only what awaits I/O.
- **A size hint on the 1 000-row table** made it 12 % slower: the estimate overshot, and a
  large growing `String` reallocates in place without copying. Maud's own hint (the size of
  the template's literals) is already right for components.
- **Lazy or low-priority beacons**: they are CSS background images, already fetched late and
  never blocking paint, and gone once the browser is probed. Nothing to gain.
- **One merged caps cookie**: the beacons answer in parallel, so merging flags server-side
  would race and lose one. Per-flag cookies stay.
- **Prerender**: only speculation rules can do it, and those are a `<script>`. Out of bounds.
- **The handler itself** was never the problem: every route answers in well under a
  millisecond. The browser parsing and painting the page is where the time goes.

## Apply them in this order

1. **Measure** your own routes first (curl `-w "%{time_starttransfer}"` and the Navigation
   Timing entry in the browser). A change that does not move a number is not worth keeping.
2. **Compress** whole responses: gzip or br for any body of known size. Pages are mostly
   inline stylesheet and shrink to a fifth. Skip streamed bodies, or their chunks are held.
3. **Mount `enhance::slim`** so enhanced swaps skip the stylesheet, and keep the
   `Vary: Lui-Enhance, Cookie` it sends: every page depends on cookies.
4. **Serve over HTTP/2 or HTTP/3** from the same origin as the page, usually by letting the
   TLS proxy in front terminate them (`docs/caps.md`, section 5).
5. **Stream** routes whose body awaits a database or another service: `Streamed` flushes the
   head first, `slot`s fill as they land. Leave in-memory pages whole.
6. **Prefetch** where the next click is predictable: `<link rel="prefetch">` for a small set
   of likely pages, `data-lui-prefetch` around a tab strip or a list of links.
7. **Build with** `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`. The library already
   caches and minifies the stylesheet; nothing to do there.

## What a page weighs

Measured on the demo (M34; the stylesheet rows at M39), gzip at level 9. By default every page
inlines the whole stylesheet, so there is no second request for CSS, and no script is required;
`Page::linked_stylesheet()` links `/lui.css` instead (cached, ETag) and `Page::subset(..)`
inlines only the components a page lists.

| | raw | gzip |
|---|---|---|
| The whole stylesheet, every component and block (`stylesheet()`) | 111.4 KB | 19.5 KB |
| The base subset: layout, primitives and modes (`stylesheet_for(Component::BASE)`) | 32.3 KB | 7.0 KB |
| A demo page, stylesheet, sidebar and props tables included (`/nav` … `/calendar`) | 136–160 KB | 22.9–26.0 KB |
| `/stream` with declarative shadow DOM (the stylesheet twice: once for the shadow root) | 249 KB | 41.8 KB |
| The index, every component live on it | 292 KB | 47.1 KB |
| JavaScript required | 0 | 0 |
| The optional script, `/lui/enhance.js` (cached forever) | 17.6 KB | 5.7 KB |

For comparison, `maud-ui` 0.20.3 (the same stack, in shadcn's look) ships 313 KB of CSS (44 KB gzipped)
and needs an 89 KB script (24 KB gzipped) plus htmx. Two tests keep these numbers honest: the
stylesheet stays under 112 KB (128 KB until M39, 88 KB until M34), and every demo page's markup, the inlined stylesheet not
counted (nor the demo's own CSS, its `Look` since M39), under 80 KB (224 KB for the index with every component live on it; 48 and 184 until M42 added the header search, the docs sidebar and each component page's reference sections) in `cargo test`.
Until M34 the second test counted whole pages (128, 180 and 224 KB), so every stylesheet change
moved it too. M30's look
(the 12-step scales, depth and gradient tokens, motion and the opt-in effects) grew the
stylesheet by 2.3 KB gzipped, from 12.1 KB (68.7 KB raw) at `cba5165`, under the 15 KB it was
allowed. M34 (every component after its reference library, laid out by its own container)
grew it by 5.6 KB gzipped, from 14.4 to 20.0 KB (82.6 to 116.9 KB raw), under the 10 KB it
was allowed; `stylesheet()` is built once and then costs about 1 ns (`cargo bench -p loco-ui`). The sidebar
of every component adds about 6.5 KB to each page since M31. (Before M29 added the blocks, the chart and six more components, the
same limits were 64, 96 and 128 KB; M30's colour scales, depth tokens and motion raised them
from 72, 104 and 152 KB.)

### How fast an update lands

With the optional script, a click updates its part of the page in place. Measured from the
click to the frame that shows the new state, in headless Firefox against the release demo on
the same machine, beside htmx 2.0.11 swapping the same server answer into the same element
(`scripts/bench-swap.mjs`, 30 runs each, median / 90th percentile, ms):

| Update | loco-ui script | htmx 2 |
|---|---|---|
| Sort a table (26 KB answer) | 35 / 50 | 41 / 51 |
| Open a tab | 13 / 18 | 14 / 26 |
| Load more rows (4 KB answer) | 32 / 35 | 22 / 35 |

An answer that arrives within 150 ms lands at once; a slower one morphs in a view transition
(a root marked `data-lui-morph`, like the kanban board, always morphs). Without the script
each of these is an ordinary page load of the same URL.
