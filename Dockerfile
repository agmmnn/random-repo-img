# Builder stage
FROM rust:1-slim-bookworm as builder

WORKDIR /app
COPY . .
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/random-repo-img /app/random-repo-img

# Install ca-certificates (needed for HTTPS) and openssl
RUN apt-get update && apt-get install -y ca-certificates openssl && rm -rf /var/lib/apt/lists/*

CMD ["./random-repo-img"]
