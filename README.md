# 臺灣儀表板Discord機器人

![Rust](https://img.shields.io/badge/Rust-1.88%2B-000000.svg?logo=rust&logoColor=white)
![Discord](https://img.shields.io/badge/Discord-7289DA.svg?logo=discord&logoColor=white)

由Rust所編寫的Discord機器人，依照[SampleCode](https://github.com/dashboard-tw/SampleCode)進行使用者的互動開發。

設定與資料請至[dashboard.tw](https://dashboard.tw)進行取得。

建置需要 Rust 1.88 以上（`Cargo.toml` 的 `rust-version`；部分依賴套件要求 1.88，已用 1.88 實際編譯確認）。

## 基本設置

複製`config.example.yml`改為`config.yml`填入以下設定。程式會讀取目前工作目錄下的 `config.yml`：

```yaml
bot:
  token: "yourbottoken"                                             # 機器人TOKEN
  prefix: "!"                                                       # 省略時預設為 !
  client_config:
    id: "yourclientid"                                              # dashboard.tw的clientID
    secret: "yourclientsecret"                                      # dashboard.tw的clientSecret
  admins:
    - "123456789"                                                   # 開發者/管理者DiscordID
  webhook_url: "discordwebhook"                                     # 留空或省略則不啟用通知
  logging: 'info,tw_dashboard::http=info,tw_dashboard::cache=warn'  # 自訂logging層級，留空或省略則為info

# 選填(功能資料尚未完成)
features:
  alert:                          # 功能名稱
    enable: true                  # 是否啟用功能
    channels: []                  # 通知頻道的ID，例如 ["123456789012345678"]
```

## 使用 Docker Compose 運行

本專案支援使用 Docker Compose 進行容器化部署與管理：

```bash
# 1. 首次部署時複製設定範例（已有 config.yml 時請勿覆寫）
cp config.example.yml config.yml

# 2. 構建並於背景啟動服務
docker compose up -d --build

# 3. 查看執行日誌
docker compose logs -f

# 4. 停止服務
docker compose down
```

## Pterodactyl／無 root 部署

圖表使用 Plotters 的純 Rust `ab_glyph` 後端，並將 Noto Sans TC 字型內嵌於執行檔，
不需要安裝 Fontconfig、FreeType 或系統中文字型，也不需要執行 `apt` 來支援繪圖。
原始碼建置時必須保留 `crates/twdash-render/assets` 目錄；字型採 SIL Open Font License，見
`crates/twdash-render/assets/fonts/OFL.txt`。字型來源為 Google Fonts 的 Noto Sans TC。

在相容的 Linux Rust 環境執行 `cargo build --release --locked`，或於其他相容環境預先建置，
將 Linux 執行檔、`crates/twdash-render/assets/fonts/OFL.txt`（字型授權）與 `config.yml` 上傳至伺服器工作目錄，以 `./twdash-bot` 啟動。
請勿上傳 Windows `.exe`；Linux 架構、glibc 與其他執行階段依賴仍須符合容器環境。
這並不代表執行檔已完全靜態連結，且 Pterodactyl 容器尚未實測。

## 專案結構

Cargo workspace，分成三個 crate，相依方向是 bot → render → core：

```text
Cargo.toml                 workspace 設定與共用依賴版本
crates/
├─ twdash-core/            dashboard.tw 資料層，不含任何 Discord 程式
│  ├─ config.rs            讀取 config.yml
│  ├─ logger.rs            tracing 日誌
│  ├─ auth/                API token 取得、快取與更新
│  ├─ api/                 REST 請求：url、request、response
│  ├─ datasets/            資料集查詢快取：TTL、ETag、失敗退避
│  ├─ image.rs             圖片下載（限定網域與公開 IP）
│  ├─ schema/              欄位描述與縣市代碼
│  ├─ models/              產生的資料模型
│  └─ presentation/        產生的欄位標籤，每個主題一個檔案
├─ twdash-render/          圖表與文字格式化
│  ├─ assets/              內嵌字型與縣市地圖
│  ├─ chart/               plan、map、bars、lines、frame、output…
│  ├─ format/              數值、時間、文字、列標題
│  └─ levels.rs            色階
└─ twdash-bot/             Discord 機器人（執行檔）
   ├─ app/                 啟動、共用狀態、終端機橫幅
   ├─ events/              加入伺服器、上線通知
   ├─ commands/            general/、categories/（產生）、stations、locale 中文化
   ├─ cards/               Components V2 卡片：state、card、render、interaction
   ├─ notify/              Webhook 與 token 更新通知
   ├─ sample/              範例程式碼
   └─ tasks/               定時更新 token
generators/                由 catalog 與 OpenAPI 產生 models、presentation 與分類指令
```

在專案根目錄執行 `cargo run --release` 會啟動 `twdash-bot`；測試請用 `cargo test --workspace`。

## 意圖

- [x] 訊息意圖
- [ ] 成員意圖
- [ ] 狀態意圖

## 自動更新

查看自動[更新文檔](/generators/README.md)快速為指令與Discord Embed快速更新。

## TODO

- [x] 基本交互
  - [x] 機器人啟動
  - [x] YAML 設定檔
  - [x] 延遲測試
  - [x] 錯誤處理
  - [x] 日誌紀錄
  - [x] 自動抓取範例
  - [ ] 更多...

- [ ] API交互
  - [x] 檢查健康狀態
  - [x] 自動刷新token
  - [x] 強制刷新token
  - [x] 請求資料
  - [ ] MQTT訂閱(暫無)
  - [ ] 更多...

- [ ] 資料處理
  - [x] 快取管理
  - [x] 資料格式
  - [ ] 資料訂閱(暫無)

- [x] 自動生成
  - [x] 資料格式
  - [x] 指令

- [x] 開發者功能
  - [x] 強制刷新token
  - [x] Logger優化

- [ ] 使用者體驗優化
  - [x] 斜線指令
  - [x] 嵌入訊息
  - [x] 圖片顯示
  - [x] 資料繪圖
  - [ ] 自動通知
  - [ ] 更多...

## 授權

範例程式以 [MIT License](/LICENSE) 授權，可自由複製、修改並用在你的專案中。API 提供的資料依各來源機關的授權條款使用，請見 dashboard.tw 的資料來源說明。