# syntax=docker/dockerfile:1.7

# ---------------------------------------------------------------------------
# Builder: Rust + wasm32 target + cargo-leptos
# ---------------------------------------------------------------------------
FROM rust:1.100.1-slim-bookworm AS builder

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        build-essential \
        ca-certificates \
        curl \
        pkg-config \
    && rm -rf /var/lib/apt/lists/*

RUN rustup target add wasm32-unknown-unknown

# Keep this in a separate layer: it only changes when the tool version changes.
RUN cargo install cargo-leptos --version 0.3.13 --locked

WORKDIR /app

# Compile dependencies first using a dummy crate. When the real sources are
# copied in the next layer, Cargo reuses these dependency artifacts.
COPY Cargo.toml Cargo.lock ./
RUN mkdir -p src public migrations \
    && printf 'pub fn placeholder() {}\n' > src/lib.rs \
    && printf 'fn main() {}\n' > src/main.rs \
    && touch public/.keep \
    && cargo leptos build --release

# Build the real server binary and WASM client bundle. Touching the entry
# points guarantees Cargo rebuilds the crate after the dummy-source cache layer.
COPY . .
RUN touch src/lib.rs src/main.rs \
    && cargo leptos build --release

# ---------------------------------------------------------------------------
# Runtime: Debian slim with only the binary, site assets and a health checker
# ---------------------------------------------------------------------------
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates \
        curl \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system --gid 10001 linkbox \
    && useradd --system --uid 10001 --gid linkbox \
        --home-dir /app --shell /usr/sbin/nologin linkbox \
    && mkdir -p /app /data \
    && chown -R linkbox:linkbox /app /data

WORKDIR /app

COPY --from=builder --chown=linkbox:linkbox /app/target/site ./site
COPY --from=builder --chown=linkbox:linkbox /app/target/release/linkbox ./linkbox

ENV LEPTOS_SITE_ROOT=site \
    LEPTOS_SITE_ADDR=0.0.0.0:3000 \
    LEPTOS_OUTPUT_NAME=linkbox \
    LEPTOS_ENV=PROD \
    DATABASE_URL=sqlite:///data/linkbox.db

USER linkbox

EXPOSE 3000

HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD curl -fsS http://127.0.0.1:3000/health || exit 1

CMD ["./linkbox"]
