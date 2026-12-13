# syntax=docker/dockerfile:1

# Client assets (public/build) and the SSR bundle (bootstrap/ssr).
FROM node:24-trixie-slim AS assets
WORKDIR /app
RUN npm install --global pnpm@12.29.0
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./
# Cache ids are this project's own: BuildKit shares a cache id across every build on the host, and the VPS's
# shared `pnpm` store, written by another project's older pnpm, made pnpm 12 die with a bus error.
RUN --mount=type=cache,id=gpadaka-pnpm,target=/root/.local/share/pnpm/store pnpm install --frozen-lockfile
COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
RUN pnpm run build:ssr

# The release binary, with the migrations built in.
FROM rust:1.100-trixie AS server
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
COPY .cargo ./.cargo
COPY src ./src
COPY database ./database
COPY resources/views ./resources/views
# COPY keeps the files' old timestamps, so Cargo would reuse a stale binary from the cached target/: touch the
# app's own sources so it always recompiles them, while dependencies still come from the cache.
RUN --mount=type=cache,id=gpadaka-cargo-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=gpadaka-target,target=/app/target \
    find src database resources build.rs -type f -exec touch {} + \
    && cargo build --release --locked \
    && cp target/release/gpadaka /usr/local/bin/gpadaka

# Runtime: the binary serves HTTP, Node runs the SSR server beside it.
FROM node:24-trixie-slim
RUN apt-get update \
    && apt-get install --yes --no-install-recommends ca-certificates tini \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
ENV APP_ENV=production \
    APP_DEBUG=false \
    NODE_ENV=production \
    INERTIA_SSR=true \
    LOG_CHANNEL=stderr \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000
COPY public ./public
COPY resources/views ./resources/views
COPY --chown=node:node storage ./storage
COPY --from=assets /app/public/build ./public/build
COPY --from=assets /app/bootstrap/ssr ./bootstrap/ssr
COPY --from=server /usr/local/bin/gpadaka ./gpadaka
COPY docker/entrypoint.sh /usr/local/bin/entrypoint
USER node
EXPOSE 8000
HEALTHCHECK --interval=30s --timeout=5s --start-period=20s --retries=3 \
    CMD node -e "fetch('http://127.0.0.1:8000/up').then((r) => process.exit(r.ok ? 0 : 1), () => process.exit(1))"
ENTRYPOINT ["tini", "--", "entrypoint"]
