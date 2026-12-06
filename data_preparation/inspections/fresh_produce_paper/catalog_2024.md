# 青果物卸売市場調査：2024年パイロット・データカタログ

調査日: 2026-12-06  
調査対象: 令和6年確報の産地別野菜6品目、市場別野菜・果実の代表表、果実産地別みかん表。調査名はいずれも農林水産省「青果物卸売市場調査」。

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
| `0004036991` / 1-3 | 2024 | 卸売市場別の野菜の月別卸売数量・価額・価格／札幌市中央卸売市場 | 品目61区分×項目27区分。項目は年間計の数量・価額・価格と、1～12月それぞれの数量・価格。月次価額はなく年間価額のみ。品目は「野菜計」および品目階層を含み、「うち輸入」の区分もある。 | 月次と年間計。数量 t、年間価額 千円、価格 円/kg。 | REST API取得。総数1,647件。全件を公式Excel 1シートと比較し1,647セル一致、不一致0。数値表示値`0`（表示単位未満）26件、`-` 150件。取得日時 2026-12-06 09:50 JST。ファイル公開日時 2025-09-26 15:00、DB表示公開日 2026-03-31、API更新日 2026-04-16。 | [DB表](https://www.e-stat.go.jp/dbview?sid=0004036991)、[公式Excel情報](https://www.e-stat.go.jp/stat-search/files?cycle=7&layout=datalist&month=0&stat_infid=000040317588&tclass1=000001020455&tclass2=000001232265&tclass3val=0&toukei=00500226&tstat=000001015623&year=20240)、[2024年市場別一覧](https://www.e-stat.go.jp/stat-search/database?cycle=7&cycle_facet=tclass1&layout=datalist&page=1&tclass1=000001020455&tclass2=000001232265&tclass3val=0&toukei=00500226&tstat=000001015623) |

2024年市場別一覧は、野菜・果実それぞれに集計表1-1/1-2または2-1/2-2と、市場別表1-3または2-3を掲載する。公式一覧では市場別のDBリンクが札幌から沖縄まで各系列56市場分並び、集計2表を加えると各系列58表となる。全市場のID・Excel対応台帳は未作成であり、以下の代表表以外は未確認。市場別表には市場計と個別市場が含まれるため、全行をそのまま合算しない。

## 果実：調査対象化の候補

| ID / 表番号 | 品目・対象市場 | 表名 | 状況 |
|---|---|---|---|
| [`0004044456`](https://www.e-stat.go.jp/dbview?sid=0004044456) / 2-1 | みかん | 果実の主要消費地域別・産地別の卸売数量及び卸売価格 | 年間計+12か月、数量・価格、消費地域・産地50区分。API metadata/count/先頭20件を取得（合計1,300件）。数量`t`、価格`円/kg`。全件の値走査、公式Excel照合、詳細分類コードと階層は未確認。公式Excel file ID `000040317796`（[公式ファイル一覧](https://www.e-stat.go.jp/stat-search/files?layout=datalist&lid=000001466247&page=1)）。 |
| [`0004044495`](https://www.e-stat.go.jp/dbview?sid=0004044495) / 2-22 | その他の国産果実 | 同上 | 2024年候補表とExcelファイル情報ID `000040317835` を確認。API応答と品質は未確認。 |
| [`0004037062`](https://www.e-stat.go.jp/dbview?sid=0004037062) / 2-3 | 東京都中央卸売市場 淀橋市場 | 卸売市場別の果実の月別卸売数量・価額・価格 | 品目52区分×項目27区分、API総数1,404件。数量`t`、価額`千円`、価格`円/kg`。API全1,404値と公式Excelが一致、不一致0。詳細分類コード・階層の台帳は未作成。公式Excel file ID `000040317699`。 |

果実のe-Stat 2024表概要は44品目・品種、現行MAFF調査概要は47品目・品種と記載する。候補表が存在することだけをもって調査対象への採用とはしない。年度ごとの品種・国産/輸入分類と調査範囲を確認する。果実取得の標本・metadata・count・淀橋市場の公式Excel照合結果は [`runs/fruit-2024-1796519102-65768/`](runs/fruit-2024-1796519102-65768/) に保存した。みかん産地別表の全件照合は未実施。取得条件は `capture_manifest.json` を参照。

## 取得・出典上の共通事項

- e-Statの統計表表示IDは `statsDataId`。DB画面でAPI/CSV等のダウンロード導線があることと、認証付きREST呼出しを実施したことは区別する。
- 産地別の2024年全50品目と公式Excel照合は既存の `vegetable_production_relay` 調査で実施済み。fresh_produce_paper配下に複製せず、原記録への参照を保持する。
- e-Stat DB表示で確認した `2026-03-31` と、一覧ページの更新日表示が異なる場合がある。後続調査ではExcelファイルの公開日、統計表表示の公開日時、取得日を別々に保存する。
- 統計表の存在や品目別価格の値があることだけでは、産地別と市場別を同じ観測単位で結合できるとは言えない。両系列は独立して扱う。
