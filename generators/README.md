# 程式碼生成器

Python 3.12

預設讀取專案內的 `target/dashboard-catalog.json` 與 `target/dashboard-openapi.json`；這些檔案不在版本控制內，請自行準備 catalog 與 OpenAPI JSON。

## 執行
```sh
python generators/generate_models.py
python generators/generate_sites.py
python generators/generate_embed_commands.py
```

`generate_models.py` 也會依 catalog 更新分類查詢支援的資料集與縣市／測站能力清單；不需另外生成完整 API 路由表。
