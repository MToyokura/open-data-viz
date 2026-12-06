# 青果物産地リレー研究の実装フェーズ

[研究計画書](overview.md)を実装作業に落とし込んだロードマップ兼、全体進捗の一覧です。ここでは各フェーズの概要・状態・次の作業を把握できます。実装範囲、成果、完了条件の判定、未解決事項の詳細はリンク先の Phase ファイルを参照してください。研究上の分析フェーズは `overview.md` 第32章を参照してください。

## 現在の進捗

- 完了フェーズ: 9 / 10（Phase 0–8。Phase 8は実装・再生成・静的チェック済み）
- 作業対象: Phase 9（論文の統合と公開版の仕上げ）
- 次の作業: [Phase 9.1](phases/phase-09.md#91-論文の構成と採用結果を確定する)で、作成済みの章の骨子に沿って、採用する主張・図表と分析結果の対応表を作る
- 未解決事項: 2021年は2022年の調査対象変更前の別区間。2022〜2024年は3年の短期比較で、長期傾向を結論しない。2025年市場APIデータの取得可能性は未確認。ブラウザ操作とGCS本番接続は未確認。全市場分析を選ぶ場合の市場台帳、2016年以前を含める場合の2015/2016比較は対象拡大時に実施。詳細は [Phase 7結果](../../data_preparation/inspections/fresh_produce_paper/phase7_results.md)、[Phase 5結果](../../data_preparation/inspections/fresh_produce_paper/phase5_results.md)。

状態の根拠は各 Phase ファイルに記録し、この表と進捗欄はその要約として同期します。更新の手順は[フェーズ間の進め方](phases/workflow.md)を参照してください。

| Phase | 内容 | 状態 | 詳細 |
| --- | --- | --- | --- |
| 0 | プロジェクトの土台と frontend placeholder | 完了 | [phase-00](phases/phase-00.md) |
| 1 | e-Stat データ調査とデータカタログ | 完了 | [phase-01](phases/phase-01.md) |
| 2 | Rust による取得・前処理 | 完了 | [phase-02](phases/phase-02.md) |
| 3 | 指標と分析基盤 | 完了 | [phase-03](phases/phase-03.md) |
| 4 | 基礎可視化と研究ページの拡張 | 完了（実装・ローカル検証） | [phase-04](phases/phase-04.md) |
| 5 | 供給構造と長期変化の分析 | 完了（実装・再生成・静的検証） | [phase-05](phases/phase-05.md) |
| 6 | 価格・供給安定性分析 | 完了（再生成・静的検証） | [phase-06](phases/phase-06.md) |
| 7 | 空間的市場構造分析 | 完了（再生成・静的検証） | [phase-07](phases/phase-07.md) |
| 8 | 供給レジリエンス分析 | 完了（再生成・静的検証） | [phase-08](phases/phase-08.md) |
| 9 | 論文の統合と公開版の仕上げ | 進行中（全12章の骨子と章ページを作成） | [phase-09](phases/phase-09.md) |

[フェーズ間の進め方](phases/workflow.md)
