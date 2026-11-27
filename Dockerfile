FROM rust:1 AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/rust-domain-analyzer /usr/local/bin/rust-domain-analyzer
ENTRYPOINT ["rust-domain-analyzer"]
