# 🦀 RustClip

A **blazing-fast, memory-efficient Rust rewrite** of [ReClip](https://github.com/averygan/reclip) — a self-hosted video and audio downloader with a clean web UI.

- ⚡ Built for speed.
- 🧠 Uses dramatically less memory than the original Python version.
- 🚀 Same but Dark UI, improved UX, fully re-engineered in Rust.

<table>
  <tr>
    <td><img src="https://github.com/user-attachments/assets/3c53e06a-d696-491b-b3fb-c4f4144e1926" width="100%"/></td>
    <td><img src="https://github.com/user-attachments/assets/34cdab35-9cf8-404b-867a-6867f1c56318" width="100%"/></td>
  </tr>
</table>

## ✨ Features

- ⚡ **Performance-first Rust backend:** Extremely fast execution with significantly lower memory usage (~7–10x reduction in idle memory compared to the original Python version)
- 💾 **Intelligent caching system:** Configurable TTL-based caching to reduce repeated work and speed up frequent requests
- 🌐 **Web UI:** Same but **dark** web interface, now improved with better responsiveness and smoother interactions
- 🔗 **Query parameter support:** Pre-fill and trigger downloads directly via URL query strings (`q`) for automation and sharing
- 🐳 **Production-ready Docker support:** Prebuilt images for both AMD64 and ARM64 architectures for easy deployment
- 📥 **Universal downloader:** Supports 1000+ sites via `yt-dlp`, including YouTube, TikTok, Instagram, Twitter/X, and more
- 🎵 **MP4 / MP3 support:** Download videos or extract audio with a single toggle
- 🎚️ **Quality selection:** Choose available resolutions and formats when supported
- 📦 **Bulk downloads:** Paste multiple URLs and process them in a single batch
- 🔁 **Smart deduplication:** Automatically prevents duplicate download tasks

## 🚀 Quick Start

### 🐳 Docker Compose (Recommended)

You can quickly get started with RustClip in two ways: either clone the repository and run it locally, or simply copy the provided `docker-compose.yaml` file into your own project and start the service directly.

```bash
git clone https://github.com/bur4kbey/rustclip.git
cd rustclip
docker compose up -d
```

Open:

```
http://localhost:8899
```

### 🐳 Prebuilt image

```bash
docker pull ghcr.io/bur4kbey/rustclip:latest
docker run -p 8899:8899 ghcr.io/bur4kbey/rustclip:latest
```

## 🛠️ Build from Source

### Requirements

- Rust 1.89 or newer
- `yt-dlp`
- `ffmpeg`

### Build & run

```bash
git clone https://github.com/bur4kbey/rustclip.git
cd rustclip
cargo build --release
./target/release/rustclip
```

## ⚙️ Configuration

RustClip can be configured using environment variables:

| Variable           | Description                                  | Default            |
| ------------------ | -------------------------------------------- | ------------------ |
| `HOST`             | Bind address (IPv4, IPv6 or hostname)        | `0.0.0.0`          |
| `PORT`             | Web server port                              | `8899`             |
| `PRUNE_INTERVAL`   | Interval (seconds) for cleaning expired jobs | `60`               |
| `JOB_TTL`          | Time-to-live for download jobs (seconds)     | `600` (10 minutes) |
| `CACHE_TTL`        | Cache time-to-live (seconds)                 | `600` (10 minutes) |
| `CACHE_SIZE_LIMIT` | Maximum cache size in bytes                  | `10485760` (10 MB) |

Invalid values are ignored with a warning in the log and the default is used.

## 🔒 Security

RustClip has no built-in authentication: anyone who can reach the port can fetch metadata and start downloads, and `yt-dlp` will request any `http(s)` URL it is given, including hosts on your internal network. Keep it on a trusted network or put it behind a reverse proxy with authentication before exposing it to the internet.

## 🌍 Supported Sites

Anything supported by [yt-dlp](https://github.com/yt-dlp/yt-dlp/blob/master/supportedsites.md), including:

YouTube, TikTok, Instagram, Twitter/X, Reddit, Facebook, Vimeo, Twitch, SoundCloud, Dailymotion, Pinterest, Threads, LinkedIn, and many more.

## 📦 Why RustClip?

The original ReClip is great, but Python runtime introduces high memory overhead. RustClip improves this by:

- Rewriting core logic in Rust (zero-cost abstractions)
- Reducing idle memory usage significantly
- Improving concurrency handling
- Making deployment production-grade via Docker

## 🙌 Credits

Inspired by:
👉 [https://github.com/averygan/reclip](https://github.com/averygan/reclip)
