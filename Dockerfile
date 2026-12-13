FROM rust:1.80.0 AS builder

WORKDIR /product-service

COPY . ./

RUN cargo build --release

FROM debian:bookworm-slim AS runner
WORKDIR /app

ARG APP_VERSION=0.1.0

# Not ideal but needed to execute health checks in docker-compose
RUN apt-get update && apt-get install -y wget libssl-dev && rm -rf /var/lib/apt/lists/*

COPY --from=builder /product-service/target/release/product-service /app

ENV APP_VERSION=$APP_VERSION

CMD ["./product-service"]
