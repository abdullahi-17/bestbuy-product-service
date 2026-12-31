FROM rust:1.99-bookworm AS builder

WORKDIR /product-service

COPY . ./

RUN cargo build --locked --release

FROM debian:bookworm-slim AS runner
WORKDIR /app

ARG APP_VERSION=0.1.0

# Not ideal but needed to execute health checks in docker-compose
RUN apt-get update && apt-get install -y --no-install-recommends wget libssl3 && rm -rf /var/lib/apt/lists/*

COPY --from=builder /product-service/target/release/product-service /app

ENV APP_VERSION=$APP_VERSION

RUN mkdir -p /app/.retailops && chown 10001:10001 /app/.retailops
USER 10001:10001

CMD ["./product-service"]
