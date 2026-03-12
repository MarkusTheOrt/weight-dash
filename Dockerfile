FROM rust:alpine AS builder

WORKDIR /app

COPY . ./
RUN apk add --no-cache musl-dev pkgconfig openssl-dev openssl-libs-static gcc
RUN cargo build --all --release

FROM alpine:latest

WORKDIR /app

COPY --from=builder /app/target/release/weight-dash /app/weight-dash
COPY --from=builder /app/target/release/migrate /app/migrate

RUN mkdir /app/data

RUN chmod +x /app/weight-dash
RUN chmod +x /app/migrate

RUN mkdir /app/migrations

COPY --from=builder /app/migrations/* /app/migrations
COPY --from=builder /app/assets/* /app/assets

STOPSIGNAL SIGINT

HEALTHCHECK --interval=30s --timeout=3s\
    --start-period=5s --retries=3 CMD wget --no-verbose --tries=1 --spider http://127.0.0.1:8123/health || exit 1

CMD ["/app/weight-dash"]




