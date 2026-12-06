# 野菜リレーの実験・調査記録

このフォルダでは、野菜の産地リレーの可視化に向けて、どの出典データを使い、年月や数量をどう解釈し、どのように加工・集計するかを実験・調査しています。候補データの照合結果や加工方法の検討記録と、そこから採用した品目台帳・年月の対応表を保存しています。

現在の生成処理は、このフォルダの品目台帳と年月の対応表を参照しています。以下では、実験・調査で得られた結果と、生成処理に使われているファイルの関係を説明します。

## 現在の状態

対象は [`product_inventory_2021_2023.json`](product_inventory_2021_2023.json) に記録した50品目の2021～2023年データです。150件の品目・年別テーブルについて e-Stat metadata と観測値を再生検証し、公式の期間別ワークブック1,950件を各テーブルの `cat03` ブロックと照合しました。各品目の対応付けは [`product_temporal_mappings/`](product_temporal_mappings/) に、検査結果の一覧は [`product_temporal_mapping_report_2021_2023.json`](product_temporal_mapping_report_2021_2023.json) にあります。

2026-12-05にmetadata captureと観測値captureを再取得し、公式Excel 1,950件で全50品目の2021～2023年対応付けを再検証しました。各品目の3年分の対応表は再取得値と一致しています。さらに令和6年の候補表・公式Excelを全品目で取得し、e-Stat APIの全14,976件と13シートの公式Excelをセル単位で照合しました。50品目すべてで不一致は0件です。`./scripts/prepare.sh run -- vegetable-relay` の再生成により、全品目のsummary・auditが4年分、47都道府県分のdetailが48か月分になっています。`output/` と `runs/` はGit管理対象外です。

ワークブックのURLとチェックサムは [`product_workbook_manifest_2021_2023.json`](product_workbook_manifest_2021_2023.json) に記録しています。出典から再検証する手順は、以下の[mapping の再検査](#mapping-の再検査)を参照してください。

## 2024年データの候補調査

候補台帳 [`product_inventory_2024_candidates.json`](product_inventory_2024_candidates.json) の50品目すべてについて、e-Stat API表と公式Excelを照合しました。各表は産地48区分、数量・価格、消費地域12区分、年間計・12か月の14,976セルです。各品目のAPI全件、metadata、公式Excel、Excel照合レポート、SHA-256は `runs/2024-*` に保存しています。台帳には取得・照合状態と出典IDを記録しています。各品目の公式Excel統計情報IDは、生成summary・auditにも保存されます。[e-Statの調査結果一覧](https://www.maff.go.jp/j/tokei/kouhyou/seika_orosi/index.html) から令和6年の産地別データを選べます。

e-Statの[令和6年産地別データ一覧](https://www.e-stat.go.jp/stat-search/files?cycle=7&kikan=00500&layout=datalist&page=1&result_page=1&tclass1=000001020455&tclass2=000001232266&tclass3val=0&toukei=00500226&tstat=000001015623)には野菜50品目の表とExcelが掲載されています。品目ごとの統計表ID・Excel統計情報IDは候補台帳に記録しています。配信用データの生成時には、保存済みの全セル一致の記録にAPI取得データのSHA-256が一致することを確認し、2024年データを追加します。

この表の「消費地域・産地」軸は9つの主要消費地域と、その内訳にあたる3地域を含みます。親地域と内訳を同時に足すと二重計上になるため、現在の表示と同様に親地域だけを集計する必要があります。また、この数量は卸売市場で扱われた流通量であって、都道府県の農業生産量ではありません。調査対象・単位未満や欠測記号の意味は[農林水産省の調査概要](https://www.maff.go.jp/j/tokei/kouhyou/seika_orosi/gaiyou/)を参照してください。

共有の `estat_api` クライアントでmetadataと全件を取得し、分類組み合わせに重複がないこと、全件を連続ページで回収したこと、14,976件の件数が一致することを確認しました。これを全50品目で実施し、各品目の公式Excelの13シートをセル単位で比較した結果、50品目すべてで14,976セル一致・不一致0件でした。取得時のmanifest、原本、Excel、照合レポートとSHA-256は品目ごとの `runs/2024-{品目キー}-*/` にあります（`runs/` はGit管理対象外です）。

取得値は全品目で `産地48 × 数量・価格2 × 消費地域12 × 対象月13 = 14,976` の直積でした。対象月13は年間計と12か月、産地48は計と47都道府県、消費地域12は主要消費地域9とその内訳3です。数量は `t`、価格は `円/kg` です。月別の可視化では数量の主要消費地域9区分のみを使い、年間計と内訳3地域を除外します。原表の `0`（表示単位未満）、`-`（事実なし）、`…`（不詳・調査なし）は互いに区別して保持しています。

2024年の出典は品目ごとに異なり、2021～2023年の出典とは調査対象・範囲の連続性を確認できていません。2024年は青果物卸売市場で扱われた数量で、都道府県の農業生産量を示しません。年をまたいだ数量の単純比較には注意が必要です。

e-Statの公式Excel（統計情報ID `000040317746`、13シート）とAPI全件をセル単位で照合し、計・12か月それぞれについて産地48 × 地域12 × 数量・価格2の全14,976セルが完全一致しました。不一致は0件です。照合manifestは `runs/2024-daikon-1796470325-778520628-23915/excel_cell_comparison.json`、ExcelファイルのSHA-256は `1d1a7b687d264e06bce7d50352bac24e761156dd6976711b3bc31a12bea175f6` です。再照合は `./scripts/prepare.sh run -- vegetable-relay-compare-2024-daikon-excel inspections/vegetable_production_relay/runs/2024-daikon-1796470325-778520628-23915` で実行できます。API captureの再取得は `./scripts/prepare.sh run -- vegetable-relay-inspect-2024-daikon` です。出典は[e-StatのExcelファイル情報](https://www.e-stat.go.jp/stat-search/files?cycle=7&layout=dataset&month=0&stat_infid=000040317746&tclass1=000001020455&tclass2=000001232266&toukei=00500226&tstat=000001015623&year=20240)と[e-StatのDB表](https://www.e-stat.go.jp/dbview?sid=0004044496)です。

## 調査結果の読み方

- 月対応は品目ごとの公式ワークブックと出典値から導出しており、だいこんの対応を他品目に流用していません。
- そらまめの一部期間では、比較値が完全一致する複数の候補ブロックがあります。候補間で表示値は同じですが、対応付けの曖昧さはmappingに記録し、画面にも示します。

数量の単位・記号・集計範囲と年次比較上の注意は [`SOURCE_INTERPRETATION.md`](SOURCE_INTERPRETATION.md)、正規化・集計仕様は [`M5A_NORMALIZATION.md`](M5A_NORMALIZATION.md) を参照してください。だいこんの時間対応付けの具体的な根拠は [`2021_2023_temporal_evidence.md`](2021_2023_temporal_evidence.md) にあります。

## ファイルと生成処理

### inventory と temporal mapping

[`product_inventory_2021_2023.json`](product_inventory_2021_2023.json) は品目台帳です。品目キー・表示名・対象年ごとの e-Stat テーブルIDなどを記録しています。ファイル名にある `inventory` は「棚卸し・一覧」の意味で、観測値の本体ではありません。

各品目の [`product_temporal_mappings/`](product_temporal_mappings/) にあるJSONは、e-Statの `cat03` コードブロックと「計」または各月との対応表です。e-Statの表に月の軸がないため、公式ワークブックの見出しとセル値を照合して対応を確認しています。inventory と mapping はGit管理されており、clone後も利用できます。

### capture と生成データ

capture は e-Stat API から取得したmetadataまたは観測値と、その出典・チェックサムなどの検証情報を保存したものです。生成コマンドは既存の有効なcaptureを再利用し、見つからない場合はAPIから取得します。captureと公式ワークブックの取得ファイルは `runs/` 以下に保存されます。この実行時データと、生成後の `data_preparation/output/` はGit管理対象外です。そのため、clone直後は生成済みデータを配信できません。実行コマンドと必要条件は[データ準備のREADME](../../README.md#野菜の産地別卸売データ)を参照してください。

この処理は50品目の2021～2023年観測値と、公式Excelとの14,976セル照合を通過した2024年captureを再利用し、検証・正規化・集計して `output/vegetable_production_relay/` に書き出します。各品目のsummary・detail・auditは4年分を含み、2024年の出典IDと比較上の注意も記録します。配信用データは原本とmappingから作り直すため、生成が中断した後に同じコマンドを再実行すると整合したbundleを再構築できます。主なファイルは次のとおりです。

- `products.json`: フロントエンドが読む品目一覧
- `{品目キー}.summary.json`: 地図用の月別・都道府県別集計（schema version 2）。全品目で48か月
- `{品目キー}/details/{都道府県コード}.json`: 都道府県選択後に読む主要消費地域9区分の内訳（schema version 2）。全品目で48か月
- `{品目キー}/audit.json`: 検証ハッシュと出典セル位置
- `{品目キー}.json`: 旧schema version 1形式の互換ファイル

`products.json` の更新時にsummary、47都道府県分のdetail、auditの整合性を検査します。不完全な品目は一覧に含めません。

### mapping の再検査

通常の生成では、Git管理されているmappingを使うためワークブックの再取得は不要です。出典からmappingを再検証する場合は、リポジトリルートの `.env` に `ESTAT_APP_ID` を設定し、`data_preparation/` から次の手順を実行します（設定方法は [`data_preparation/README.md`](../../README.md) を参照）。

```sh
./scripts/prepare.sh run -- vegetable-relay-inspect-workbooks
./scripts/prepare.sh run -- vegetable-relay-acquire-product-observations
./scripts/prepare.sh run -- vegetable-relay-verify-product-mappings
```

最初のコマンドは公式ワークブックを取得するためネット接続が必要です。2つ目はmetadataと観測値を取得または再利用し、inventoryのcapture参照を更新します。このコマンドには `ESTAT_APP_ID` が必要で、未取得のデータがある場合はネット接続も必要です。最後のコマンドはローカルのワークブックと観測値を照合してmappingを検証します。
