# Build stage
FROM rust:slim AS builder

WORKDIR /app

# Install protobuf compiler for etcd-client, and curl/unzip for swagger-ui
RUN apt-get update && apt-get install -y protobuf-compiler curl unzip && rm -rf /var/lib/apt/lists/*

# Copy source code
COPY . .

# Build the application
RUN cargo build --release

# Run stage
FROM debian:bookworm-slim

WORKDIR /app

# Install necessary runtime dependencies (e.g., for HTTPS if needed)
RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Copy the compiled binary from the builder stage
COPY --from=builder /app/target/release/kiwi /usr/local/bin/kiwi

# Set the port environment variable
ENV PORT=8000
EXPOSE 8000

# Run the binary
CMD ["kiwi"]
