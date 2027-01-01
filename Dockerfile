# Stage 1: Common build environment
FROM rust:1.101.0 AS chef

WORKDIR /app

RUN cargo install cargo-chef --locked


# Stage 2: Generate the dependency recipe
FROM chef AS planner

COPY . .

RUN cargo chef prepare --recipe-path recipe.json


# Stage 3: Build dependencies and application
FROM chef AS builder

COPY --from=planner /app/recipe.json recipe.json

# Build and cache dependencies
RUN cargo chef cook --release --locked --recipe-path recipe.json

# Copy actual application source code
COPY . .

ENV SQLX_OFFLINE=true

# Build the application
RUN cargo build --release --locked --bin newsletter-service


# Stage 4: Runtime environment
FROM debian:trixie-slim AS runtime

WORKDIR /app

COPY --from=builder /app/target/release/newsletter-service /app/newsletter-service
COPY --from=builder /app/configuration /app/configuration

ENV APP_ENVIRONMENT=docker

ENTRYPOINT ["./newsletter-service"]