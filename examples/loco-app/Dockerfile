# syntax=docker/dockerfile:1
# The notes app as an image, with its SQLite file on a volume. Build from the repository root:
#   docker build -f examples/loco-app/Dockerfile -t loco-ui-notes .
#   docker run --rm -p 5150:5150 -e JWT_SECRET="$(openssl rand -hex 32)" \
#     -e DEMO_RESET_MINUTES=60 -v notes-data:/data loco-ui-notes
# docs/deploy.md has the variables and what the reset does.

FROM rust:1-slim-trixie AS build
WORKDIR /src
COPY . .
# The workspace's release profile aborts on a panic, which suits a benchmark; a server
# should lose one request, not the process. Thin LTO keeps the build to a few minutes.
ENV CARGO_PROFILE_RELEASE_PANIC=unwind \
    CARGO_PROFILE_RELEASE_LTO=thin \
    CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p loco-app --bin loco_app-cli \
    && cp target/release/loco_app-cli /usr/local/bin/loco-app

FROM debian:trixie-slim
# curl is for the health check only. /data holds the database; mount a volume there.
RUN apt-get update \
    && apt-get install -y --no-install-recommends curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --no-create-home app \
    && mkdir /data \
    && chown app /data
WORKDIR /app
COPY --from=build /usr/local/bin/loco-app /usr/local/bin/loco-app
# What the app reads from the directory it starts in: its configuration, the one Tera view
# and the fixture the seed starts from.
COPY examples/loco-app/config config
COPY examples/loco-app/assets assets
COPY examples/loco-app/src/fixtures src/fixtures
USER app
ENV LOCO_ENV=production \
    BINDING=0.0.0.0 \
    PORT=5150 \
    DATABASE_URL=sqlite:///data/loco_app.sqlite?mode=rwc
VOLUME /data
EXPOSE 5150
HEALTHCHECK --interval=30s --timeout=3s --start-period=10s --retries=3 \
    CMD curl -fsS "http://127.0.0.1:${PORT}/healthz" || exit 1
CMD ["loco-app", "start"]
