# syntax=docker/dockerfile:1
# Multi-stage build for the xPay API and worker binaries.

FROM rust:1-bookworm AS builder
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY migrations ./migrations
RUN cargo build --release --locked --workspace

FROM debian:bookworm-slim AS runtime
# curl is required by the docker-compose API healthcheck.
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --uid 10001 --shell /usr/sbin/nologin xpay \
    && mkdir -p /app/data \
    && chown -R xpay:xpay /app

WORKDIR /app
COPY --from=builder /build/target/release/xpay-api /usr/local/bin/xpay-api
COPY --from=builder /build/target/release/xpay-worker /usr/local/bin/xpay-worker

USER xpay
EXPOSE 8080
CMD ["xpay-api"]
