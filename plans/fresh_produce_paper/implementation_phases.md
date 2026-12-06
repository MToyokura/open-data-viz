# 青果物産地リレー研究の実装フェーズ

[研究計画書](overview.md)を実装作業に落とし込んだロードマップ兼、全体進捗の一覧です。ここでは各フェーズの概要・状態・次の作業を把握できます。実装範囲、成果、完了条件の判定、未解決事項の詳細はリンク先の Phase ファイルを参照してください。研究上の分析フェーズは `overview.md` 第32章を参照してください。

## 現在の進捗

- 完了フェーズ: 2 / 11（Phase 0–1）
- 作業対象: Phase 2（未着手）
- 次の作業: 代表表から取得・前処理を実装し、Phase 1のAPI/Excel照合条件を再現する
- 未解決事項: 長期分析の主区間は研究対象と変数を決めてPhase 2で選択する。全市場分析を選ぶ場合の市場台帳、その他品目の個別整合性確認は対象拡大時に実施。詳細は [Phase 1](phases/phase-01.md)。

状態の根拠は各 Phase ファイルに記録し、この表と進捗欄はその要約として同期します。更新の手順は[フェーズ間の進め方](phases/workflow.md)を参照してください。

| Phase | 内容 | 状態 | 詳細 |
| --- | --- | --- | --- |
| 0 | プロジェクトの土台と frontend placeholder | 完了 | [phase-00](phases/phase-00.md) |
| 1 | e-Stat データ調査とデータカタログ | 完了 | [phase-01](phases/phase-01.md) |
| 2 | Rust による取得・前処理 | 未着手 | [phase-02](phases/phase-02.md) |
| 3 | 指標と分析基盤 | 未着手 | [phase-03](phases/phase-03.md) |
| 4 | 基礎可視化と研究ページの拡張 | 未着手 | [phase-04](phases/phase-04.md) |
| 5 | 供給構造と長期変化の分析 | 未着手 | [phase-05](phases/phase-05.md) |
| 6 | 価格・供給安定性分析 | 未着手 | [phase-06](phases/phase-06.md) |
| 7 | 空間的市場構造分析 | 未着手 | [phase-07](phases/phase-07.md) |
| 8 | 供給レジリエンス分析 | 未着手 | [phase-08](phases/phase-08.md) |
| 9 | 論文の統合と公開版の仕上げ | 未着手 | [phase-09](phases/phase-09.md) |
| 10 | 継続更新 | 未着手 | [phase-10](phases/phase-10.md) |

[フェーズ間の進め方](phases/workflow.md)
