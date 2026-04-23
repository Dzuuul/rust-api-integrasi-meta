# ──────────────────────────────────────────────────────────────────────────────
# Dockerfile — multi-stage build for api-integrasi-meta
# ──────────────────────────────────────────────────────────────────────────────

# ─── Stage 1: Build ───────────────────────────────────────────────────────────
FROM rust:1.78-slim-bookworm AS builder

# Install system dependencies needed for sqlx & openssl
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Layer-cache: copy manifests first for dependency caching
COPY Cargo.toml Cargo.lock ./

# Create a dummy main so cargo can fetch/build deps before copying real source
RUN mkdir src && echo 'fn main() {}' > src/main.rs
RUN cargo build --release 2>/dev/null || true
RUN rm -f target/release/deps/api_integrasi_meta*

# Copy real source and migrations
COPY src ./src
COPY migrations ./migrations

# Build the actual binary
# DATABASE_URL is required by sqlx at compile time for query validation
ARG DATABASE_URL
ENV DATABASE_URL=${DATABASE_URL}
# Use SQLX_OFFLINE=true to skip live DB check (requires .sqlx query cache)
ENV SQLX_OFFLINE=true
RUN cargo build --release

# ─── Stage 2: Runtime ─────────────────────────────────────────────────────────
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

# Non-root user for security
RUN useradd -m -u 1001 appuser
USER appuser

WORKDIR /app

COPY --from=builder /app/target/release/api-integrasi-meta ./api-integrasi-meta
COPY --from=builder /app/migrations ./migrations

EXPOSE 8080

ENTRYPOINT ["./api-integrasi-meta"]
