# 青果物卸売市場調査：2024年パイロット・データカタログ

調査日: 2026-12-06  
調査対象: 令和6年確報の産地別野菜6品目と市場別野菜の代表表。調査名はいずれも農林水産省「青果物卸売市場調査」。

このファイルは、overview.md 第33章の管理項目を統計表単位に整理したPhase 1の作業カタログである。未確認値を推測で埋めず、表に依存しない項目は「該当なし」、調べていない項目は「未確認」とした。e-StatのDB表示とREST API取得を区別する。

## 産地別：パイロット6品目

6表はすべて2024年1～12月と年間計を持つ。APIの全14,976セルと公式Excelのセル照合は、既存調査で各表について不一致0件と確認済み。詳細な表ID・Excel統計情報ID・照合ハッシュは [`vegetable_production_relay/product_inventory_2024_candidates.json`](../vegetable_production_relay/product_inventory_2024_candidates.json) を参照。全50品目の2024年産地別候補表も同台帳にある。

| ID / 表番号 | 品目 | 表名 | 分類・軸、項目と単位 | 公開情報 | API・品質状況 | 出典 |
|---|---|---|---|---|---|---|
| `0004044496` / 1-1 | だいこん | 野菜の主要消費地域別・産地別の卸売数量及び卸売価格 | 産地48区分（計・47都道府県）、主要消費地域12区分（9地域と3内訳）、対象月13区分（年間計・12か月）。数量 t、価格 円/kg。 | 2024年。e-Stat DB表示の公開・更新日時 2026-03-31。ファイル一覧上の日時との相違は要確認。 | REST API取得済み。14,976セルを公式Excelと照合、不一致0。 | [DB表](https://www.e-stat.go.jp/dbview?sid=0004044496)、[Excel統計情報](https://www.e-stat.go.jp/stat-search/files?cycle=7&layout=dataset&month=0&stat_infid=000040317746&tclass1=000001020455&tclass2=000001232266&toukei=00500226&tstat=000001015623&year=20240) |
| `0004044411` / 1-3 | にんじん | 同上 | 同上 | 2024年。DB表示日時は各表メタデータで要再取得。 | REST API取得済み。14,976セルを公式Excelと照合、不一致0。 | [DB表](https://www.e-stat.go.jp/dbview?sid=0004044411)、[2024年産地別一覧](https://www.e-stat.go.jp/stat-search/database?cycle=7&cycle_facet=tclass1&layout=datalist&page=1&tclass1=000001020455&tclass2=000001232266&tclass3val=0&toukei=00500226&tstat=000001015623) |
| `0004044415` / 1-7 | はくさい | 同上 | 同上 | 2024年。公開日時の表別確認は未実施。 | REST API取得済み。14,976セルを公式Excelと照合、不一致0。 | [DB表](https://www.e-stat.go.jp/dbview?sid=0004044415)、[2024年産地別一覧](https://www.e-stat.go.jp/stat-search/database?cycle=7&cycle_facet=tclass1&layout=datalist&page=1&tclass1=000001020455&tclass2=000001232266&tclass3val=0&toukei=00500226&tstat=000001015623) |
| `0004044497` / 1-12 | キャベツ | 同上 | 同上 | 2024年。公開日時の表別確認は未実施。 | REST API取得済み。14,976セルを公式Excelと照合、不一致0。 | [DB表](https://www.e-stat.go.jp/dbview?sid=0004044497)、[2024年産地別一覧](https://www.e-stat.go.jp/stat-search/database?cycle=7&cycle_facet=tclass1&layout=datalist&page=1&tclass1=000001020455&tclass2=000001232266&tclass3val=0&toukei=00500226&tstat=000001015623) |
| `0004044430` / 1-23 | ブロッコリー | 同上 | 同上 | 2024年。公開日時の表別確認は未実施。 | REST API取得済み。14,976セルを公式Excelと照合、不一致0。 | [DB表](https://www.e-stat.go.jp/dbview?sid=0004044430)、[2024年産地別一覧](https://www.e-stat.go.jp/stat-search/database?cycle=7&cycle_facet=tclass1&layout=datalist&page=1&tclass1=000001020455&tclass2=000001232266&tclass3val=0&toukei=00500226&tstat=000001015623) |
| `0004044431` / 1-24 | レタス | 同上 | 同上 | 2024年。公開日時の表別確認は未実施。 | REST API取得済み。14,976セルを公式Excelと照合、不一致0。 | [DB表](https://www.e-stat.go.jp/dbview?sid=0004044431)、[2024年産地別一覧](https://www.e-stat.go.jp/stat-search/database?cycle=7&cycle_facet=tclass1&layout=datalist&page=1&tclass1=000001020455&tclass2=000001232266&tclass3val=0&toukei=00500226&tstat=000001015623) |

上表の共通管理項目: `survey_year=2024`, `frequency=月次（年間計を併載）`, `category_type=産地別`, `origin_code/name=産地（コードと名称はメタデータ参照）`, `region_code/name=主要消費地域（親子分類）`, `market_code/name=該当なし`, `measure=数量・価格`, `aggregation_level=年間計・月次、地域親区分・内訳`, `parent_code=消費地域内訳に親コードあり`, `domestic_import_scope=この野菜表では国産/輸入軸なし`, `survey_scope=青果物卸売市場の取扱量`, `api_available=取得実績あり`, `retrieved_at=各capture manifest参照`, `record_count=14,976`, `coverage_status=全組合せをAPI/Excelで照合`, `quality_status=一致確認済み`。対象外の品目・分類コードの各詳細値は原表メタデータを正とし、この要約表では列挙しない。

## 市場別：代表表

| ID / 表番号 | 調査年 | 表名・表題区分 | 対象範囲・項目 | 単位・時間 | API・品質状況 | 出典 |
|---|---:|---|---|---|---|---|
| `0004036991` / 1-3 | 2024 | 卸売市場別の野菜の月別卸売数量・価額・価格／札幌市中央卸売市場 | 品目61区分×項目27区分。項目は年間計の数量・価額・価格と、1～12月それぞれの数量・価格。したがって表示上、月次価額はなく年間価額のみ。品目は「野菜計」および部類・品目階層を含み、「うち輸入」の内訳もある。 | 月次と年間計。原単位は表示画面で未確認。調査概要では卸売数量をkg換算、卸売価額は消費税込み、卸売価格は価額÷数量の1kg当たり平均と定義。 | e-Statに「DB API」とAPIダウンロード機能を確認。REST APIリクエスト・応答・レコード数は未取得。 | [DB表](https://www.e-stat.go.jp/dbview?sid=0004036991)、[データセット表示](https://www.e-stat.go.jp/stat-search/database?layout=dataset&statdisp_id=0004036991&toukei=00500226)、[2024年市場別一覧](https://www.e-stat.go.jp/stat-search/database?cycle=7&cycle_facet=tclass1&layout=datalist&page=1&tclass1=000001020455&tclass2=000001232265&tclass3val=0&toukei=00500226&tstat=000001015623) |

2024年確報の市場別一覧には市場ごとの表が掲載される。市場表の一覧全件、対象市場数、6品目の有無、表IDと公式Excelの対応を本カタログではまだ展開していない。`0004036991` は全市場の代表ではなく、札幌市中央卸売市場の表である。

## 取得・出典上の共通事項

- e-Statの統計表表示IDは `statsDataId`。DB画面でAPI/CSV等のダウンロード導線があることと、認証付きREST呼出しを実施したことは区別する。
- 産地別の2024年全50品目と公式Excel照合は既存の `vegetable_production_relay` 調査で実施済み。fresh_produce_paper配下に複製せず、原記録への参照を保持する。
- e-Stat DB表示で確認した `2026-03-31` と、一覧ページの更新日表示が異なる場合がある。後続調査ではExcelファイルの公開日、統計表表示の公開日時、取得日を別々に保存する。
- 統計表の存在や品目別価格の値があることだけでは、産地別と市場別を同じ観測単位で結合できるとは言えない。両系列は独立して扱う。
