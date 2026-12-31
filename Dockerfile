FROM rust:1.101.0

WORKDIR /app

COPY . .

ENV SQLX_OFFLINE=true

RUN cargo build --release --locked

ENTRYPOINT ["./target/release/newsletter-service"]