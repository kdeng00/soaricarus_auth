FROM rust:1.101.0 as builder

# Set the working directory inside the container
WORKDIR /usr/src/app

# Install build dependencies if needed (e.g., git for cloning)
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config libssl3 \
    ca-certificates \
    openssh-client git \
    && rm -rf /var/lib/apt/lists/*

RUN mkdir -p -m 0700 ~/.ssh && \
    ssh-keyscan git.kundeng.us >> ~/.ssh/known_hosts

# Copy Cargo manifests
COPY Cargo.toml Cargo.lock ./

RUN --mount=type=ssh mkdir src && \
    echo "fn main() {println!(\"if you see this, the build broke\")}" > src/main.rs && \
    cargo build --release --quiet && \
    rm -rf src target/release/deps/soaricarus_auth*

COPY src ./src
COPY .env ./.env
COPY migrations ./migrations

RUN --mount=type=ssh \
    cargo build --release --quiet

FROM debian:trixie-slim

RUN apt-get update && apt-get install -y ca-certificates libssl-dev libssl3 && rm -rf /var/lib/apt/lists/*

WORKDIR /usr/local/bin

# Copy the compiled binary from the builder stage
COPY --from=builder /usr/src/app/target/release/soaricarus_auth .

COPY --from=builder /usr/src/app/.env .
COPY --from=builder /usr/src/app/migrations ./migrations

EXPOSE 8001

CMD ["./soaricarus_auth"]
