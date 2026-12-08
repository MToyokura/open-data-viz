# 配信データの公開

`data_preparation/output/` で生成したブラウザー用データを Google Cloud Storage に公開します。API 原本、取得時メタデータ、監査用ファイルは対象に含めません。

## 公開対象

| データ | 公開ファイル |
| --- | --- |
| 純資産分布 | `asset_distribution/manifest.json`、`asset_distribution/items/*.json` |
| 小売物価（v2） | `commodity_prices/v2/meta_data/{cat02_lookup,area_lookup}.json`、`commodity_prices/v2/transformed_data/` 内の JSON |
| 雇用者数 | `workers_by_age_employment_type_education_sex/meta_data/options.json`、`transformed_data/` 内の JSON |
| 消費者物価指数 | `consumer_price_index/transformed_data/` 内の JSON |
| 野菜の産地リレー | `vegetable_production_relay/products.json`、`*.summary.json`、`veg-*/details/` 内の JSON |
| 海面漁業魚種別漁獲量 | `marine_fishery_catch/transformed_data/catches.json` |
| 都道府県地図 | `prefectures/N03-20260101_prefecture_simplified.geojson` |
| 青果物研究 Phase 3・5〜8 | `fresh_produce_paper/2024/indicators/` と `fresh_produce_paper/2024/longitudinal/` 内のJSON一式 |

公開対象は `scripts/publish.sh` に列挙しています。生成形式やフロントエンドの読み込み先を変更した場合は、この一覧とスクリプトも更新してください。

## 認証と公開

GCS への書き込み権限を持つアカウントで `gcloud` 認証を済ませてください。リポジトリルートの `.env` または環境変数に公開先を設定します。`.env` は Git 管理対象外です。公開先はバケットまたは公開データ専用の prefix にしてください。

```sh
GCS_BUCKET=gs://YOUR_BUCKET
```

生成済みデータを確認してから、リポジトリルートで一つのコマンドを実行します。

```sh
./data_preparation/scripts/publish.sh
```

特定のデータだけを公開する場合は `--only` にプロジェクト名をカンマ区切りで指定します。たとえば、CPI のみ公開する場合は次のように実行します。

```sh
./data_preparation/scripts/publish.sh --only consumer_price_index
```

小売物価 v2 は既存の `commodity_prices/` prefix 内の `v2/` に公開され、旧レイアウトと共存できます。アップロードせず allowlist と gzip サイズを確認するには、生成済み bundle に対して次を実行します。raw 入力と `meta_data/acquisition.json` は収集対象に含まれません。

```sh
./data_preparation/scripts/publish.sh --only commodity_prices --dry-run
```

複数のデータを指定する場合はプロジェクト名をカンマ区切りで指定します。

```sh
./data_preparation/scripts/publish.sh --only asset_distribution,workers_by_age_employment_type_education_sex
```

海面漁業漁獲量だけを公開する場合は、生成済みの `catches.json` を確認してから次を実行します。

```sh
./data_preparation/scripts/publish.sh --only marine_fishery_catch
```

### 青果物研究 Phase 3・5〜8 データ

保存済み入力から野菜産地別50品目と検証済み果実表（現行入力はみかん）のPhase 3指標・第4章EDAを作成します。生成器はRustコマンド `fresh-produce-paper-phase3-indicators` です。`catalog.json`、`chapter4_analysis.json`、`items/<item_code>.json` を生成し、品目・地域・月別適格性、90/95/99%感度、全品目比較、探索的な事例選定をmanifestに記録します。ブラウザーはカタログと第4章分析JSONを読み、品目選択後に該当する詳細JSONを取得します。生成した `output/fresh_produce_paper/2024/indicators/` 内のJSON一式は、GCSの `fresh_produce_paper/2024/indicators/` に公開されます。フロントエンドの相対URLは `${VITE_STORAGE_BASE_URL}/fresh_produce_paper/2024/indicators/<filename>.json` です。

Phase 5の年度比較データは、同じPython環境から `phase5_longitudinal.py` を実行して生成します。2021〜2023年は保存済みcaptureと公式Excel対応付けを入力にし、2024年はPhase 2観測表を使います。GCSには `fresh_produce_paper/2024/longitudinal/` 以下へ公開され、フロントエンドの相対URLは `${VITE_STORAGE_BASE_URL}/fresh_produce_paper/2024/longitudinal/<filename>.json` です。公開する前に、dry-runで両ディレクトリのファイル名と圧縮サイズを確認します。

リポジトリルートで次を実行します。

```sh
cd data_preparation
./scripts/prepare.sh run -- fresh-produce-phase2-vegetable-origin-2024
cd analysis/fresh_produce_paper
mise install
mise exec -- uv sync --locked
cargo run --manifest-path ../../Cargo.toml --locked -- fresh-produce-paper-phase3-indicators
mise exec -- uv run --locked python phase5_longitudinal.py
mise exec -- uv run --locked python phase6_stability.py
mise exec -- uv run --locked python phase7_spatial_markets.py
mise exec -- uv run --locked python phase8_resilience.py
cd ../../..
./data_preparation/scripts/publish.sh --only fresh_produce_paper --dry-run
```

API入力を更新する場合は、`ESTAT_APP_ID` を環境変数に設定した上で `mise exec -- uv run --locked python capture_phase7_market_inputs.py` を分析ディレクトリから先に実行します。保存済み入力からの再生成だけならAPIアクセスは不要です。

dry-runの一覧に既存のPhase 3 JSON、軽量 `catalog.json`、`items/` 以下の品目別JSON、Phase 6の `phase6_*.json`、Phase 7の `phase7_*.json`、Phase 8の `phase8_*.json` があり、圧縮サイズが表示されることを確認します。実際に公開するときだけ、リポジトリルートで次を実行します。

```sh
./data_preparation/scripts/publish.sh --only fresh_produce_paper
```

公開前に `VITE_STORAGE_BASE_URL` が公開先prefixを指すことを確認します。公開後のURLの相対パスは `fresh_produce_paper/2024/indicators/` 以下で、JSONは `.json` のURLのままgzip転送されます。

指定しなかったプロジェクトの出力はアップロード対象に含まれません。プロジェクト名はスクリプトの `--help` で確認できます。

スクリプトは公開対象だけを一時ディレクトリへ集め、JSON / GeoJSON を gzip 圧縮して元と同じ URL・ファイル名でアップロードします。`--dry-run` は同じ allowlist と gzip 設定を使ってファイル一覧と圧縮サイズを表示し、アップロードを行いません。各オブジェクトには適切な Content-Type、`Content-Encoding: gzip`、共通の短い Cache-Control を設定します。アップロードは対象ファイルごとに行われ、途中で失敗した場合はエラー終了します。一部のファイルだけ更新されることがあるため、原因を修正して同じコマンドを再実行してください。

## 公開後の確認

代表ページを開き、純資産分布の初期表示と条件変更、小売物価・雇用者数の系列表示、野菜リレーの一覧と詳細、地図表示を確認します。ブラウザーの開発者ツールで JSON が読み込めることと、応答の Content-Type / Content-Encoding を確認してください。データ公開後に画面を再読み込みして最新データを取得します。GitHub Pages のフロントエンド公開は GCS データ公開とは別です。
