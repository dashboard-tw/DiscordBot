# syntax=docker/dockerfile:1.29.0

# --- Build Stage ---
FROM rust:bookworm AS builder

WORKDIR /app

# 複製 workspace 設定與各 crate 原始碼（含 twdash-render 內嵌的字型與地圖）
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates

# 套件下載與編譯產物放在 BuildKit 快取裡，改了程式碼也不必把相依套件全部重編。
# 快取不會留在映像檔中，所以執行檔要在同一步複製出來。
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked -p twdash-bot && \
    cp target/release/twdash-bot /app/twdash-bot

# --- Runtime Stage ---
FROM debian:bookworm-slim AS runner

WORKDIR /app

# 安裝連線所需的 CA 憑證、OpenSSL 動態函式庫與時區資料
RUN apt-get update && \
    apt-get install -y --no-install-recommends \
      ca-certificates \
      libssl3 \
      tzdata && \
      rm -rf /var/lib/apt/lists/*

# 建立非 root 使用者提升安全性
RUN useradd -m -u 10001 -s /bin/sh botuser
USER botuser

# 複製編譯完成的執行檔
COPY --from=builder /app/twdash-bot /app/twdash-bot
COPY crates/twdash-render/assets/fonts/OFL.txt /app/font-OFL.txt

# 預設環境變數
ENV RUST_LOG=info \
    TZ=Asia/Taipei

ENTRYPOINT ["/app/twdash-bot"]
