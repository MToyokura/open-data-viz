# 青果物産地リレー研究の実装フェーズ

[研究計画書](overview.md)を実装作業に落とし込んだロードマップ兼、全体進捗の一覧です。ここでは各フェーズの概要・状態・次の作業を把握できます。実装範囲、成果、完了条件の判定、未解決事項の詳細はリンク先の Phase ファイルを参照してください。研究上の分析フェーズは `overview.md` 第32章を参照してください。

## 現在の進捗

- 完了フェーズ: 4 / 11（Phase 0–3）
- 作業対象: Phase 4（未着手）
- 次の作業: [Phase 3の出力仕様](../../data_preparation/analysis/fresh_produce_paper/README.md)に沿い、代表品目・地域で可視化の読み込みと選択条件を実装する
- 未解決事項: 複数年分析の主区間は制度境界・分類比較後に決める。全市場分析を選ぶ場合の市場台帳、その他品目の個別整合性確認、2016年以前を含める場合の2015/2016比較は対象拡大時に実施。季節標準を計算する場合も同月複数年データの整合性確認が必要。詳細は [Phase 2](phases/phase-02.md)、[Phase 3](phases/phase-03.md)、[分析記録](../../data_preparation/inspections/fresh_produce_paper/phase3_results.md)。

状態の根拠は各 Phase ファイルに記録し、この表と進捗欄はその要約として同期します。更新の手順は[フェーズ間の進め方](phases/workflow.md)を参照してください。

| Phase | 内容 | 状態 | 詳細 |
| --- | --- | --- | --- |
| 0 | プロジェクトの土台と frontend placeholder | 完了 | [phase-00](phases/phase-00.md) |
| 1 | e-Stat データ調査とデータカタログ | 完了 | [phase-01](phases/phase-01.md) |
| 2 | Rust による取得・前処理 | 完了 | [phase-02](phases/phase-02.md) |
| 3 | 指標と分析基盤 | 完了 | [phase-03](phases/phase-03.md) |
| 4 | 基礎可視化と研究ページの拡張 | 未着手 | [phase-04](phases/phase-04.md) |
| 5 | 供給構造と長期変化の分析 | 未着手 | [phase-05](phases/phase-05.md) |
| 6 | 価格・供給安定性分析 | 未着手 | [phase-06](phases/phase-06.md) |
| 7 | 空間的市場構造分析 | 未着手 | [phase-07](phases/phase-07.md) |
| 8 | 供給レジリエンス分析 | 未着手 | [phase-08](phases/phase-08.md) |
| 9 | 論文の統合と公開版の仕上げ | 未着手 | [phase-09](phases/phase-09.md) |
| 10 | 継続更新 | 未着手 | [phase-10](phases/phase-10.md) |

[フェーズ間の進め方](phases/workflow.md)
