# 青果物産地リレー研究 — Phase 0

# Phase 0 — プロジェクトの土台と frontend placeholder

### 実装範囲

- `frontend/src/routes/featured/fresh_produce_relay/` に研究論文用の独立したルートを追加する。
- まずはタイトル、研究の概要、現在の進捗、今後追加する章・分析領域への案内を表示する placeholder とする。
- データ取得や分析結果に依存する図表、API 呼び出し、仮の数値は実装しない。
- 既存の共通レイアウトとルートパス設定に沿ってページを表示できるようにし、トップページの「特集」から研究ページへ移動できるようにする。
- `data_preparation/inspections/fresh_produce_paper/` を作り、調査記録の目的・配置方針を説明する README を置く。
- inspections にはデータカタログ調査、API応答標本、分類・定義の確認、集計方法の試行、根拠と判断を記録する。分析コードの恒久配置先とはしない。

### 実装状況

完了。研究ページを `/featured/fresh_produce_relay` に追加し、タイトル、研究概要、準備中の進捗、今後追加する章を掲載した。トップページには「テーマ一覧」「物価の関連記事」と同じ階層の「特集」を設け、研究ページへのリンクを配置した。共通レイアウトがヘッダーを表示するため、ページ内に重複していたホームリンクは削除した。

調査記録の配置方針は [`data_preparation/inspections/fresh_produce_paper/README.md`](../../../data_preparation/inspections/fresh_produce_paper/README.md) に記載した。データ調査や分析結果はこのフェーズでは扱っていない。

### 完了条件

- [x] 研究用ルートを追加し、トップページの「特集」から移動できる。
- [x] placeholder であることと研究テーマが利用者に伝わる。
- [x] inspections の README から、調査記録と通常の生成処理の区別が分かる。
