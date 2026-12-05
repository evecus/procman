FROM --platform=$BUILDPLATFORM rust:1.83-alpine AS builder

WORKDIR /src
RUN apk add --no-cache musl-dev

COPY Cargo.toml Cargo.lock ./
COPY src ./src

ARG TARGETARCH
# Docker Buildx 的 TARGETARCH: amd64 -> x86_64, arm64 -> aarch64
RUN case "${TARGETARCH}" in \
      amd64) RUST_TARGET=x86_64-unknown-linux-musl ;; \
      arm64) RUST_TARGET=aarch64-unknown-linux-musl ;; \
      *) echo "unsupported arch: ${TARGETARCH}" && exit 1 ;; \
    esac && \
    rustup target add "${RUST_TARGET}" && \
    cargo build --release --locked --target "${RUST_TARGET}" && \
    cp "target/${RUST_TARGET}/release/procman" /out/procman

# ── Runtime ──────────────────────────────────────────────────────────────────
FROM alpine:3.18

# ca-certificates: HTTPS; tzdata: 时区; bash/coreutils: Terminal 功能更完整
RUN apk add --no-cache ca-certificates tzdata bash coreutils

WORKDIR /app
COPY --from=builder /out/procman /app/procman
RUN chmod +x /app/procman && mkdir -p /data

ENV PROCMAN_DATA=/data
ENV PROCMAN_ADDR=:8080
ENV WEB_PASSWORD=

EXPOSE 8080
ENTRYPOINT ["/app/procman"]
