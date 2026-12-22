# Frontend build stage
FROM node:24-slim AS web-builder

WORKDIR /web

RUN npm install -g pnpm@11

COPY web/package.json web/pnpm-lock.yaml web/pnpm-workspace.yaml ./
RUN pnpm install --frozen-lockfile

COPY web/ ./
RUN pnpm build

# Build stage
FROM rust:1.100-slim-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./

RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    cargo build --release && \
    rm -rf src

COPY web/dist ./web/dist
COPY src ./src

RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

WORKDIR /app

RUN apt-get update && \
    apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    libpq5 && \
    rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/axum-admin-template /app/axum-admin-template

COPY config.toml /app/config.toml
COPY config.production.toml /app/config.production.toml

ENV APP_ENV=production

EXPOSE 3000

CMD ["/app/axum-admin-template"]
