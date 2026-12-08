# 青果物産地リレー研究の調査記録

調査メモとGitに登録済みの取得記録は、論文の根拠や再生成の入力として保持する。再実行で `runs/` に追加される記録は既定でGitの追跡対象外とする。論文で参照する取得記録や再生成に必要な入力を追加する場合は、必要なファイルを選んで `git add -f` で登録する。

このディレクトリには、青果物産地リレー研究で行った予備調査と、その根拠・判断を記録します。分析に使うデータや方法を決める過程を後から確認できるようにするための作業記録です。

## 記録する内容

- 利用候補となる統計のデータカタログ調査
- API の応答標本や取得条件の確認
- 品目・産地・時期などの分類と定義の確認
- 集計方法の試行と、その結果の検討
- 出典、採用・不採用の根拠、判断の記録

初期検討では野菜・果実の代表品目でデータ形式と品質を確かめ、他品目は同系列内で同等形式と仮定する。対象品目を広げる時点で、品目ごとのデータ有無と分類・値の整合性を確認する。

## Phase 1 の現時点の成果物

- [`catalog_2024.md`](catalog_2024.md): 産地別パイロット6品目、野菜・果実の代表市場表、果実産地別みかん表を記録。
- [`data_dictionary.md`](data_dictionary.md): 産地別の単位・分類・集計階層・特殊値と調査制度の初期メモ。
- [`continuity.md`](continuity.md): 公開範囲・制度変更・分析期間候補と未完の年度照合。
- [`phase2_handoff.md`](phase2_handoff.md): 採用・保留・除外判断およびPhase 2の取得・検証案。

## Phase 2–3 の実装・分析記録

- [`phase2_results.md`](phase2_results.md): 2024年野菜6品目と代表市場・果実表の再生成、照合、比較可能性の結果。
- [`phase3_results.md`](phase3_results.md): 6品目の指標適格行数、計算例、価格分解の検証結果。
- [`chapter4_eda.md`](chapter4_eda.md): 2024年野菜50品目のデータ適格性、90/95/99%感度、探索的な事例選定記録。
- [`phase5_results.md`](phase5_results.md): 2021〜2024年6品目の期間判定、年度比較・季節基準、代表例と感度分析。
- [`phase6_results.md`](phase6_results.md): 価格・数量変化、切替比較、価格分解、探索的パネル推定とPhase 7へのデータ引継ぎ。
- [`phase7_results.md`](phase7_results.md): 札幌・大田市場の2022〜2024年比較、地域別産地重複度、Phase 8への引継ぎ。
- [`phase8_results.md`](phase8_results.md): 同月基準の供給減少イベント、産地補完、地域供給の維持・回復、地域ペア比較とPhase 9への引継ぎ。
- [`phase3_handoff.md`](phase3_handoff.md): Phase 2の観測仕様とPhase 3の指標利用条件。
- 分析コードは `data_preparation/analysis/fresh_produce_paper/` に置く。生成手順とPhase 4用JSON仕様は同ディレクトリのREADMEを参照する。

市場別API確認コマンド: `./scripts/prepare.sh run -- fresh-produce-market-inspect-2024-sapporo`（`data_preparation/` から実行。`ESTAT_APP_ID` 必須）。20件のAPI標本、metadata、公式Excel、全1,647セルの比較レポートを `runs/market-2024-sapporo-*/` に保存する。果実代表表2件のmetadata、count、先頭20件の標本、公式Excel比較レポートは `./scripts/prepare.sh run -- fresh-produce-fruit-inspect-2024` で取得し、`runs/fruit-2024-*/` に保存する。産地別みかん表は全1,300セル、淀橋市場果実表は全1,404セルを照合し、どちらも不一致0。API全応答は保存せず、全件はメモリ内で照合する。

2024年産地別の全50品目API/公式Excel照合は [`../vegetable_production_relay/README.md`](../vegetable_production_relay/README.md) と同ディレクトリの `product_inventory_2024_candidates.json` に既存の検証記録があるため、重複captureはせずそれらを参照する。

調査メモ、確認用の小さな標本、試行コードなどは、調査の内容と目的が分かる名前でこのディレクトリに配置します。必要に応じて、記録には調査日、参照先、再確認に必要な条件を記載してください。

## 生成処理との区別

ここに置くものは、データの性質や分析方法を調べるための調査記録です。サイトや分析結果を再生成するための恒久的な処理コードの配置先ではありません。採用した取得・加工・集計処理は、調査が終わった後に役割に応じた通常のデータ準備コードへ整理し、調査記録から判断の根拠をたどれるようにします。
