# 青果物産地リレー研究の調査記録

このディレクトリには、青果物産地リレー研究で行った予備調査と、その根拠・判断を記録します。分析に使うデータや方法を決める過程を後から確認できるようにするための作業記録です。

## 記録する内容

- 利用候補となる統計のデータカタログ調査
- API の応答標本や取得条件の確認
- 品目・産地・時期などの分類と定義の確認
- 集計方法の試行と、その結果の検討
- 出典、採用・不採用の根拠、判断の記録

## Phase 1 の現時点の成果物

- [`catalog_2024.md`](catalog_2024.md): 産地別パイロット6品目、市場別代表表、果実の表候補を記録。
- [`data_dictionary.md`](data_dictionary.md): 産地別の単位・分類・集計階層・特殊値と調査制度の初期メモ。
- [`continuity.md`](continuity.md): 公開範囲・制度変更・分析期間候補と未完の年度照合。
- [`phase2_handoff.md`](phase2_handoff.md): 採用・保留・除外判断およびPhase 2の取得・検証案。

市場別API確認コマンド: `./scripts/prepare.sh run -- fresh-produce-market-inspect-2024-sapporo`（`data_preparation/` から実行。`ESTAT_APP_ID` 必須）。20件のAPI標本、metadata、公式Excel、全1,647セルの比較レポートを `runs/market-2024-sapporo-*/` に保存する。果実代表表2件のmetadata、count、先頭20件のAPI標本は `./scripts/prepare.sh run -- fresh-produce-fruit-inspect-2024` で取得し、`runs/fruit-2024-*/` に保存する。淀橋市場果実表は全1,404セルを公式Excelと照合し不一致0。みかん産地別表の全件照合は未実施。API全応答は保存せず、全件はメモリ内で照合する。

2024年産地別の全50品目API/公式Excel照合は [`../vegetable_production_relay/README.md`](../vegetable_production_relay/README.md) と同ディレクトリの `product_inventory_2024_candidates.json` に既存の検証記録があるため、重複captureはせずそれらを参照する。

調査メモ、確認用の小さな標本、試行コードなどは、調査の内容と目的が分かる名前でこのディレクトリに配置します。必要に応じて、記録には調査日、参照先、再確認に必要な条件を記載してください。

## 生成処理との区別

ここに置くものは、データの性質や分析方法を調べるための調査記録です。サイトや分析結果を再生成するための恒久的な処理コードの配置先ではありません。採用した取得・加工・集計処理は、調査が終わった後に役割に応じた通常のデータ準備コードへ整理し、調査記録から判断の根拠をたどれるようにします。
