# Deploying the demo and the notes app

The site on GitHub Pages is a static export: its forms are disabled, so a visitor never sees
a round trip. Two images put a real server behind the same pages. Both build from the
repository root, run as a user without privileges, listen on every interface inside the
container and answer `GET /healthz` with `ok`, which is also what the image's own
`HEALTHCHECK` asks every 30 seconds.

| | Component demo | Notes app |
|---|---|---|
| Dockerfile | `demo/Dockerfile` | `examples/loco-app/Dockerfile` |
| Port | 3000 (`PORT`) | 5150 (`PORT`) |
| Keeps | nothing on disk | a SQLite file under `/data` |
| Must be set | nothing | `JWT_SECRET` |
| Image | about 115 MB | about 125 MB |

Neither speaks TLS. Put them behind the host's proxy, which every container host has.

## The component demo

```sh
docker build -f demo/Dockerfile -t loco-ui-demo .
docker run --rm -p 3000:3000 loco-ui-demo
```

| Variable | Default in the image | What it does |
|---|---|---|
| `PORT` | `3000` | The port it listens on. |
| `HOST` | `0.0.0.0` | The address it binds. Outside the image the default is `127.0.0.1`. |

There is nothing to reset. A visitor's state is in their own cookies (the theme, the
counter, a dismissed banner). The one thing the server holds is the upload page's files:
in memory, 200 KB a file, for the last 100 visitors, gone on a restart.

## The notes app

```sh
docker build -f examples/loco-app/Dockerfile -t loco-ui-notes .
docker run --rm -p 5150:5150 \
  -e JWT_SECRET="$(openssl rand -hex 32)" \
  -e DEMO_RESET_MINUTES=60 \
  -v notes-data:/data \
  loco-ui-notes
```

It runs Loco's `production` environment (`examples/loco-app/config/production.yaml`) and
migrates the database when it starts.

| Variable | Default in the image | What it does |
|---|---|---|
| `JWT_SECRET` | none; the app does not start without it | Signs the session cookie. Letters and digits only: Loco reads it as base64, and a `-` or `_` fails every sign-in with a 500. `openssl rand -hex 32` gives one. Changing it signs everyone out. |
| `DEMO_RESET_MINUTES` | unset: never | Makes this a public copy; see below. |
| `PORT` | `5150` | The port it listens on. |
| `BINDING` | `0.0.0.0` | The address it binds. |
| `DATABASE_URL` | `sqlite:///data/loco_app.sqlite?mode=rwc` | Where the database is. Mount a volume at `/data` to keep it across restarts. |
| `APP_URL` | `http://localhost:5150` | What the links in a mail start with. |
| `MAILER_STUB` | `true` | No mail is sent: sign-up works, and the verify, reset and magic links are dropped. With `false`, set `SMTP_HOST`, `SMTP_PORT` and `SMTP_SECURE`. |
| `LOG_LEVEL` | `info` | |

### What the reset does

With `DEMO_RESET_MINUTES=60` the app:

- seeds the demo account when it starts with no users, as development does: sign in as
  `ada@example.com` / `analytical-engine`;
- names that account on the landing page, with the interval;
- every 60 minutes deletes every row and writes the demo account, its notebooks, notes,
  tags and tasks again, with dates counted back from that moment.

The demo account keeps its public id, so someone signed in as it stays signed in across a
reset. Any other account is deleted with its rows; its cookie then gets the landing page
and the sign-in form, not an error. A request that arrives in the instant between the
delete and the rewrite can see an empty app.

Anyone can sign in as the demo account, so anyone can change its password or delete it
until the next reset. That is the reason for the reset; choose an interval short enough
that you do not mind.

Without the variable nothing is seeded and nothing is deleted: the image is then the app,
and the first account is one you sign up.

## What was checked

`cargo test -p loco-app` signs a visitor up, resets, and asserts that the visitor and their
notebook are gone, the demo account can sign in and its session outlives a second reset.
CI's `images` job builds both images, starts each and waits for its health check. No image
is pushed to a registry and nothing is deployed: choosing the host and the address is the
owner's.
