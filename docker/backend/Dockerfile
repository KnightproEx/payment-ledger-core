ARG BUILD_PLATFORM
FROM --platform=${BUILD_PLATFORM} clux/muslrust:1.95.0-stable AS chef
WORKDIR /app

ENV CARGO_INCREMENTAL=0

# Install cargo-chef
RUN cargo install cargo-chef

# Copy workspace manifests only (for dependency analysis)
COPY backend/Cargo.toml backend/Cargo.lock ./
COPY backend/lib ./lib
COPY backend/services ./services

# Generate dependency recipe (detects all crates automatically)
RUN cargo chef prepare --recipe-path recipe.json

# -----------------------
FROM chef AS builder
WORKDIR /app

ARG TARGET_ARCH
ARG SERVICE_NAME

# Build all dependencies (cached layer)
RUN cargo chef cook --target ${TARGET_ARCH} --recipe-path recipe.json

COPY backend .
COPY api /api

RUN cargo build \
  --release \
  --target ${TARGET_ARCH} \
  --bin ${SERVICE_NAME} && \
  cp /app/target/${TARGET_ARCH}/release/${SERVICE_NAME} /tmp/service.bin && \
  strip /tmp/service.bin || true

# -----------------------
FROM gcr.io/distroless/static:nonroot AS release
WORKDIR /app

ARG SERVICE_NAME

COPY --from=builder /tmp/service.bin /app/service.bin

ENTRYPOINT ["/app/service.bin"]
CMD ["serve", "--config-file", "/app/config/config.yaml"]
