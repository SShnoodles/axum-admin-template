# 构建阶段
FROM rust:1.75 AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./

RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    cargo build --release && \
    rm -rf src

COPY src ./src

RUN cargo build --release

# =======================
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

EXPOSE 8080

CMD ["/app/axum-admin-template"]