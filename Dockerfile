FROM rust:1.100-alpine AS builder

WORKDIR /product-service

COPY . ./

RUN apk add --no-cache build-base openssl-dev pkgconf
ENV RUSTFLAGS="-C target-feature=-crt-static"
RUN cargo build --locked --release

FROM alpine:latest AS runner
WORKDIR /app

ARG APP_VERSION=0.1.0

RUN apk upgrade --no-cache && apk add --no-cache ca-certificates libgcc libssl3

COPY --from=builder /product-service/target/release/product-service /app

ENV APP_VERSION=$APP_VERSION

RUN mkdir -p /app/.retailops && chown 10001:10001 /app/.retailops
USER 10001:10001

CMD ["./product-service"]
