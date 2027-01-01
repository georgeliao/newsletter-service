# Build stage
FROM rust:1.101.0 AS builder

WORKDIR /app

COPY . .

ENV SQLX_OFFLINE=true

RUN cargo build --release --locked

# Runtime stage
FROM debian:trixie-slim

WORKDIR /app

COPY --from=builder /app/target/release/newsletter-service /app/newsletter-service

COPY --from=builder /app/configuration /app/configuration

ENV APP_ENVIRONMENT=docker

ENTRYPOINT ["./newsletter-service"]