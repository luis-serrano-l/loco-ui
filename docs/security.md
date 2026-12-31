# Security

What a loco-ui page sends and accepts: the Content-Security-Policy it runs under, the cookies
it writes, and the cross-site posts it refuses; then what the generated account pages
protect against and what they leave to you.

## Strict Content-Security-Policy

Nothing is inline but styles, so pages run under a strict policy. `enhance::csp` is an Axum
middleware that sends it on every HTML answer (the demo layers it):

```text
default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:;
object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'
```

`script-src 'self'` allows exactly one file, `/lui/enhance.js`; there are no inline scripts,
`on*` handlers or `javascript:` URLs (a test checks every route). A page built with
`Page::without_script()` has no script tag at all and gets `script-src 'none'`
(`enhance::CSP_NO_SCRIPT`); in the demo, add `?script=off` to any page. Styles need
`'unsafe-inline'`: the stylesheet is inlined once per page, and a few per-element values (a
grid's minimum width, a view-transition name) travel in `style` attributes. The Firefox check
(`scripts/browser-check.mjs`) runs every enhanced interaction under this policy.

The inline stylesheet is a choice, not an oversight (FINDINGS, M26): no second request
blocks the first paint, at about 20 KB gzipped on every full navigation. Swapped updates skip
it. Pages vary by the caps cookies (`Vary: lui-enhance, cookie`), so a CDN caches HTML per
cookie set or not at all; `docs/caps.md` has the details.

## Cookies and cross-site requests

Every cookie loco-ui writes goes through `cookie::SetCookie`: `Path=/`, `SameSite=Lax`, and
`Secure` when the request came over HTTPS. The Axum extractors read that from the URI
scheme, `X-Forwarded-Proto` or `Forwarded`, so a TLS proxy must send one of the two headers.
Other servers pass `caps::is_https(..)` to `Ui::secure`.

| Cookie | Holds | Lifetime | `HttpOnly` |
|---|---|---|---|
| `lui-ui` | tabs, open sections, wizard steps, page sizes (capped at 3 KB) | 30 days | no |
| `lui-flash` | the message after a redirect | 60 s | no |
| `theme`, `lui-lang` | the visitor's theme and language | a year | no |
| `lui-cap-<name>` | one detected browser feature each | 30 days | no |
| `lui-<type>` | a `Saved<T>` value | a year | yes |
| `auth` (the Loco templates) | the JWT | the JWT's expiry | yes |

None is signed, on purpose: they hold view preferences and values a handler checks like any
other input. What must not be forged, like who is signed in, lives in a signed token (the
Loco app's JWT) or on the server.

The `Ui` extractor refuses a cross-site form post before the handler runs: any method but
GET, HEAD and OPTIONS answers `403` when `Origin` names another host, or when there is no
`Origin` and `Sec-Fetch-Site` says `same-site` or `cross-site`. That backs up `SameSite=Lax`
and also covers sibling subdomains, which `SameSite` counts as the same site. A request with
neither header, such as curl or a test, passes. `cookie::same_origin(..)` is the same check
for other servers. Generated Loco controllers scope rows to the signed-in user when the model
has a `user_id` (`docs/loco.md`).

## The account pages `cargo lui auth` writes

This is a threat model for the generated sign-in, not an audit: nobody outside the project
has reviewed it. The pages are `src/controllers/account.rs` and `src/views/account.rs` on
top of the Loco starter's `users` model, which owns the hashing and the tokens. Each claim
in the first table is a test in `examples/loco-app/tests/pages.rs`
(`the_account_pages_hold_what_the_security_page_says` and the account flow test); that app
runs the templates byte for byte, and a test in `loco-ui/tests/install.rs` fails if they
drift.

### What holds

| Threat | What the generated code does |
|---|---|
| A stolen database | Passwords are Argon2id (19 MiB, 2 passes, 1 lane, a salt each), Loco's `hash::hash_password`. Never stored or logged as typed. |
| Weak passwords | Sign-up and reset refuse fewer than 8 characters, on the server (`MIN_PASSWORD`). No other rule and no breach-list check. |
| Script reading the session | The `auth` cookie is `HttpOnly`; the strict CSP above allows no inline script. |
| The session sent in the clear | `Secure` when the request was HTTPS (the scheme, `X-Forwarded-Proto` or `Forwarded`). |
| A form on another site (CSRF) | `SameSite=Lax` keeps the cookie off a cross-site post, and the `Ui` extractor answers 403 to one whatever cookies it carries, so nobody can be signed in to an attacker's account either. Every state change is a POST. |
| Session fixation | There is no session before sign-in to fix: each sign-in mints a new token. |
| Guessing a link | Reset and verification tokens are random UUIDs (122 bits), the magic link 32 random characters. Reset links last 30 minutes, magic links 5, and each works once. |
| A mail scanner opening the link | A magic link opened with GET shows a button and spends nothing; only the button's POST signs in. |
| Finding out who has an account, by the answer | Sign-in says "Wrong email or password" for both. Forgot-password and magic-link redirect with the same message either way. |
| The same, by timing sign-in | An unknown email runs Argon2 once, like a wrong password. |
| Being sent elsewhere after sign-in | `?next=` is followed only when it is a path on this site (`loco::landing`). |
| The link leaking through `Referer` | The reset and magic pages load nothing from another origin and link only to this site. |

### What does not hold, and is yours

- **No rate limiting.** Nothing slows password guessing against one account, or stops the
  forgot and magic-link forms mailing one address again and again. Put a limiter in front
  of `/signin`, `/forgot`, `/magic-link` and `/signup` (per address and per email; for
  example `tower_governor`, or your proxy's). Each guess costs the server one Argon2 run,
  which also makes these routes a cheap way to load it.
- **Sign-out does not revoke the token.** The session is a JWT valid for 7 days
  (`auth.jwt.expiration`). Signing out deletes the cookie from that browser; a copy taken
  earlier works until it expires, and changing the password does not end other sessions.
  If that matters, shorten the expiry, or add a per-user counter to the claims and check it
  where the app loads the signed-in user.
- **Sign-up says "That email is taken."** Anyone can ask whether an address has an account.
  Hiding it means answering "check your mail" in both cases.
- **Forgot-password and magic-link send the mail before answering**, so a known address
  answers more slowly than an unknown one. Send the mail from a background worker to close it.
- **Verification is not enforced.** An account can sign in before its email is verified, and
  the verification link acts on GET. Check `email_verified_at` where it matters.
- **The secret.** `auth.jwt.secret` signs every session (HS512). The starter's production
  config reads `JWT_SECRET` from the environment and refuses to boot without it; keep it out
  of the repository, long and random, and know that changing it signs everyone out.
- **Tokens are stored as sent.** A reset or magic-link token in the database is usable by
  whoever can read the table, for its 30 or 5 minutes.
- **HTTPS, and a proxy you trust.** `Secure` follows `X-Forwarded-Proto`; serve over HTTPS
  only and let nothing but your proxy set that header.
- **No second factor, no lockout, no sign-in notice by mail.**
