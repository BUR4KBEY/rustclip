FROM rust:1.100.0-alpine3.24 AS builder
RUN apk add --no-cache musl-dev
WORKDIR /usr/src/rustclip
COPY . .
RUN cargo build --release

FROM alpine:3.24.4

RUN apk add --no-cache \
    python3 \
    yt-dlp \
    ffmpeg \
    ca-certificates

RUN addgroup -S rustclip && adduser -S rustclip -G rustclip

WORKDIR /app

COPY --from=builder /usr/src/rustclip/target/release/rustclip .
COPY --from=builder /usr/src/rustclip/static ./static
COPY --from=builder /usr/src/rustclip/templates ./templates

# Only the downloads directory is writable; the binary and assets stay root-owned.
RUN mkdir downloads && chown rustclip:rustclip downloads

USER rustclip

ENV HOST=0.0.0.0
ENV PORT=8899

EXPOSE 8899

CMD ["./rustclip"]
