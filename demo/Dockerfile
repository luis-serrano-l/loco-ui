# syntax=docker/dockerfile:1
# The component demo as one small image. Build from the repository root:
#   docker build -f demo/Dockerfile -t loco-ui-demo .
#   docker run --rm -p 3000:3000 loco-ui-demo
# docs/deploy.md has the variables and what the server keeps.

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
    cargo build --release --locked -p demo \
    && cp target/release/demo /usr/local/bin/demo

FROM debian:trixie-slim
# curl is for the health check only.
RUN apt-get update \
    && apt-get install -y --no-install-recommends curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --no-create-home app
COPY --from=build /usr/local/bin/demo /usr/local/bin/demo
USER app
ENV HOST=0.0.0.0 \
    PORT=3000
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD curl -fsS "http://127.0.0.1:${PORT}/healthz" || exit 1
CMD ["demo"]
