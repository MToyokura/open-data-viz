# 青果物研究 分析パイプライン

## 品目×年の採用台帳

野菜50品目の2021〜2024年出典・月対応検証と、果実の候補表をまとめた台帳は次で再生成します。

```sh
cd data_preparation
cargo run --locked -- fresh-produce-paper-build-adoption-ledger
```

出力先は `data_preparation/inspections/fresh_produce_paper/product_year_adoption.json` です。野菜の2022〜2024年比較は候補として記録し、調査範囲・定義の連続性を個別確認するまで確定採用とはしません。2021年は別区間です。果実のみかんは上位産地表のためカバー率付きの記述に限定し、全産地を母集団とする集中度は対象外です。「その他の国産果実」はAPI/公式Excelの照合が済むまで保留します。

野菜50品目の年度比較可能性の一次判定と未解決点は [`vegetable_continuity_audit.md`](../../inspections/fresh_produce_paper/vegetable_continuity_audit.md) に記録しています。

Rustで2024年野菜産地別50品目の検証済みJSONを読み、供給構成・月次変化・価格分解の指標を生成します。取得済み原観測値は変更しません。

## 実行

Phase 2の入力がある状態で、リポジトリのルートから実行します。現行のPhase 3生成器はRustコマンド `fresh-produce-paper-phase3-indicators` です。旧Pythonファイル `phase3_indicators.py` は現行の `catalog.json` と品目別JSONを作らないため、現行データの生成には使用しません。

```sh
cargo run --manifest-path data_preparation/Cargo.toml --locked -- fresh-produce-paper-phase3-indicators
```

野菜のPhase 2入力がない場合は、リポジトリルートから先にPhase 2をオフライン再生成します。

```sh
./data_preparation/scripts/prepare.sh run -- fresh-produce-phase2-vegetable-origin-2024
```

既定の入力先は `data_preparation/output/fresh_produce_paper/2024/vegetable_origin/` と `representative_tables/`、出力先は `data_preparation/output/fresh_produce_paper/2024/indicators/` です。Phase 3コマンドに入出力先の引数はありません。入力ハッシュ・表ID・生成コードと出力ファイルのSHA-256をmanifestに記録します。Phase 3の後にRustで第4章EDAも再生成し、`chapter4_analysis.json` と `inspections/fresh_produce_paper/chapter4_eda.md` に適格性、90/95/99%感度、全品目の比較、探索的な品目選定を出力します。

## 定義と利用条件

- 分析単位は品目×消費地域×年月。産地計・年間計を除外し、47都道府県内訳を用います。親消費地域とその内訳地域は別系列として保持し、相互に加算しません。
- 産地数量には正の数値として報告された数量だけを使い、分母はその表示数量の合計です。`0`（表示単位未満）、`-`（事実なし）は表示数量合計への寄与を0として扱い、`…`（不詳・調査なし）は補完せずに除外します。元の状態件数とPhase 2公表計に対するカバー率を併記します。
- シェア・HHI・有効産地数・Shannon指数を採用する条件は、公表数量が正で、産地内訳合計が正、かつ内訳数量カバー率が95%以上であることです。それ以外は集中度指標をnullにし、理由を出します。95%はPhase 3で採用する初期運用基準です。
- 産地構成変化は連続する月だけで全変動距離 `1/2 Σ|s_t−s_(t−1)|` を計算し、重複度は `1−変化` とします。2024年1月には前年12月データがないため前月比較を出しません。主要産地切替も同じ比較可能月でのみ判定します。
- 公表価格、Phase 2の全利用可能産地による数量加重平均、価格差、加重平均に使った数量比を別々に保持します。加重平均数量比が95%未満の場合は `weighted_price_eligible=false` とし、論文値の代替とはみなしません。
- 価格分解は連続する2か月の双方で数量が正かつ数値価格のある共通産地のみを対象にし、各月の重みを共通産地内で正規化します。対称分解 `Σ平均シェア×価格差` と `Σ平均価格×シェア差` を用い、各月で共通数量が公表数量の95%以上ある組だけを採用します。片月だけ数量がある産地、価格欠測産地、他月の数量状態が不明な産地は別々に件数・数量を記録します。
- 2024年1年分のみでは複数年同月の季節標準を定義できません。月次変化と2024年内の隣接月平均は記述値として出しますが、季節的リレー強度はnullにし、理由を記録します。複数年比較は調査範囲・分類・単位の比較後に行います。

## Phase 4向け出力

| ファイル | 内容 |
|---|---|
| `items.json`, `regions.json`, `months.json` | UIフィルター用の品目・消費地域・月辞書 |
| `monthly_indicators.json` | 品目×地域×月の分母、カバー率、シェア適格性、集中度、主要産地、価格照合 |
| `origin_shares.json` | 正の表示数量を持つ産地ごとの数量・シェア。利用可否とカバー率を行ごとに保持 |
| `transitions.json` | 隣接月の構成変化、重複度、主要産地切替と判定理由 |
| `price_decompositions.json` | 共通産地による価格分解、対象数量比、片月のみ数量・価格欠測・不明数量の除外記録 |
| `seasonal_summaries.json` | 品目×地域の2024年隣接月平均変化。複数年季節標準が未定義である理由 |
| `chapter4_analysis.json` | 品目・地域・月別適格性、閾値感度、全品目分布、散布図用遷移データ、個別品目選定 |
| `manifest.json` | 入力・出力ハッシュ、数式例、利用条件、件数、適格行数 |

第4章の可視化向けに、Phase 3は `catalog.json`、`chapter4_analysis.json`、`items/{item_code}.json` も生成します。カタログには品目一覧・親消費地域・品目×地域×月の適格性と要約を収録し、分析JSONには閾値感度、全品目分布、遷移点、選定記録を収録します。個別JSONには選択品目の月次指標・遷移・産地シェアを収録します。果実は野菜と同じ全産地パネルがあるとは限らないため、確認済みの品目は `analysis_kind` と注意書きを付けて別枠で出力します。ブラウザーはカタログと第4章分析JSONを取得し、読者が品目を選んだ後に当該詳細JSONを取得します。

ファイルはすべてJSON配列またはJSONオブジェクトです。Phase 4では品目・地域・月で絞り込み、各指標の適格フラグ・理由・分母・カバー率と一緒に表示してください。Phase 2の原出典、単位、特殊値の説明は[Phase 3引き継ぎ](../../inspections/fresh_produce_paper/phase3_handoff.md)を参照。

## Phase 5 複数年度指標

保存済みの2021〜2023年野菜50品目API captureと、2024年観測表から年度比較用JSONを再生成します。API再取得は行いません。

初回はcaptureから圧縮入力bundleを作ります。

```sh
python3 expand_historical_inputs.py
```

```sh
mise exec -- uv run --locked python phase5_longitudinal.py
```

入力には2021〜2023年の時間対応付け記録を使い、各年・各品目の月を公式Excelの全1,152セル一致、表ID、metadata、capture件数、SHA-256で検証します。同値ブロックの曖昧さが記録されたそらまめは、その記録を保ったまま値同値のmappingとして扱います。2024年は観測値を入力にします。出力先は `output/fresh_produce_paper/2024/longitudinal/` で、入力ハッシュ、表ID、件数、適格数、感度確認をmanifestに記録します。

- 2021年は調査対象変更前の別区間として単年記述に使い、2022〜2024年の年度比較・季節基準には含めません。2022年以降、産地別調査対象は中央卸売市場の卸売会社に変更されています。
- 指標の表示対象は、親子重複を避けるため9つの主要消費地域です。3つの内訳地域は親地域に加算しません。
- 月次HHI・シェアは公表数量が正で、産地表示数量カバー率95%以上の場合に適格です。年間HHIは12か月すべて適格な年に限ります。特殊値は補完しません。
- 季節基準は2022〜2024年の比較可能な同月シェア平均から隣接月の変化を計算します。対象年の乖離は対象年を除く基準とし、2年以上の参照年が揃わない場合はnullにします。1月の年跨ぎ実測比較は生成しません。
- `monthly_indicators.json` と `same_month_comparisons.json` には価格の公表値、数量加重平均価格、価格対象数量とカバー率も含め、Phase 6への引き継ぎに使います。
- 47都道府県を9つの消費地域と同じ地方区分へ対応付け、月次に同一区分産地の数量シェアを計算します。これは物理距離や地理的隣接を測る指標ではなく、manifestに対応表と解釈上の制約を記録します。

機械可読出力は `monthly_indicators.json`、`origin_shares.json`、`transitions.json`、`annual_diversity.json`、`same_month_comparisons.json`、`seasonal_summaries.json`、`supply_network.json`、`manifest.json` です。研究ページは `/featured/fresh_produce_relay#annual-comparison` にあります。制度上の比較条件と代表ケースは[Phase 5結果記録](../../inspections/fresh_produce_paper/phase5_results.md)を参照してください。

## Phase 6 価格・供給安定性

Phase 5を再生成した後、保存済みの2021〜2023年API captureと2024年Phase 2観測値、Phase 5指標から価格・数量変化、切替比較、共通産地価格分解、固定効果パネルの探索結果を生成します。APIへの再接続は行いません。

```sh
mise exec -- uv run --locked python phase6_stability.py
```

出力はPhase 5と同じ `output/fresh_produce_paper/2024/longitudinal/` に追加します。`phase6_manifest.json` が入力・生成コード・出力のSHA-256、適格数、除外理由、カバー率感度、推定仕様を記録します。2024年の価格分解は既存Phase 3の全594主要地域遷移と照合し、値が一致しない場合は生成を失敗させます。

- 主分析は2022〜2024年。2021年は調査枠変更前の別区間として行単位データと価格分解に残し、主比較・パネル推定に含めません。
- Phase 5の同月比較行を使い、価格・数量の対象年値と対象年を除いた同月平均との差を出します。基準年と観測数を記録し、2021年に2022年以後の基準を適用しません。
- 主要産地切替比較は価格・数量の変化率絶対値、中央値、四分位範囲、件数を切替有無別に示し、品目・地域・対象月の層別も出力します。
- パネルモデルは価格・数量の前月変化率絶対値を対象に、品目×地域、対象月、年の固定効果を含めます。標準誤差は品目×地域でクラスタ化し、推定は探索的な記述とします。
- 市場規模と価格安定性は複数市場の同一定義・複数年データがまだ揃っていないため未推定です。必要な市場ID対応・同一品目の市場別系列はPhase 7へ引き継ぎます。

Phase 6の結果と解釈上の制約は[Phase 6結果記録](../../inspections/fresh_produce_paper/phase6_results.md)を参照してください。

## Phase 7 市場間比較・地域ペア産地重複

Phase 5の地域別産地シェア・公表価格と、札幌・大田市場のだいこん月次価格・数量から市場比較出力を作ります。市場の保存済みAPI入力は `data_preparation/inspections/fresh_produce_paper/phase7_inputs/` にあり、分析コードはe-Statへ再接続せずに実行できます。

```sh
mise exec -- uv run --locked python phase5_longitudinal.py
mise exec -- uv run --locked python phase6_stability.py
mise exec -- uv run --locked python phase7_spatial_markets.py
```

API入力を更新する場合だけ、`ESTAT_APP_ID` を環境に設定し、`capture_phase7_market_inputs.py` を実行します。アプリケーションIDは保存しません。2022〜2024年の札幌・大田市場について、表ID、品目定義、月項目、単位、取得件数を検証してからJSONを保存します。

出力は同じ `output/fresh_produce_paper/2024/longitudinal/` に追加します。`phase7_manifest.json` は入力と出力のSHA-256、表ID、分類、適格・除外件数、計算式、相関の標本数、保留理由を記録します。主なファイルは `phase7_market_monthly.json`（36 market-month行）、`phase7_market_comparisons.json`（36共通月）、`phase7_origin_overlap.json`（7,776品目・年月・地域ペア）です。研究ページ `/featured/fresh_produce_relay#annual-comparison` は選択年・月と連動してこれらを表示します。

3年・36価格は市場統合推定には短いため、単位根・共和分・誤差修正・先行遅行は推定しません。市場価格の相関や市場規模との比較は探索的な記述値として扱います。結果・台帳・Phase 8引継ぎは[Phase 7結果記録](../../inspections/fresh_produce_paper/phase7_results.md)を参照してください。

## Phase 8 供給レジリエンス

Phase 5の保存済み原観測と月次地域合計を使い、対象年を除く2年の同月中央値、産地減少イベント、補完率、地域数量維持率、回復期間・累積不足量、高・低重複地域ペアを作ります。Phase 5と6、7の出力を先に再生成してから実行します。外部APIへの接続はありません。

```sh
mise exec -- uv run --locked python phase5_longitudinal.py
mise exec -- uv run --locked python phase6_stability.py
mise exec -- uv run --locked python phase7_spatial_markets.py
mise exec -- uv run --locked python phase8_resilience.py
```

出力は同じ `output/fresh_produce_paper/2024/longitudinal/` に保存します。`phase8_manifest.json` は入力・生成器・出力のSHA-256、同月基準年、特殊値、閾値、採用件数、感度分析、回復の打切り、地域ペア選定、シナリオ仮定を記録します。主なファイルは `phase8_monthly_resilience.json`（1,944 item-region-year-month行）、`phase8_decline_events.json`（主閾値イベントの対象産地と補完指標）、`phase8_event_sensitivity.json`（減少率・最低基準シェアの9仕様）、`phase8_recovery_episodes.json`、`phase8_region_pairs.json`、`phase8_scenarios.json` です。研究ページ `/featured/fresh_produce_relay#annual-comparison` は選択した品目・地域・年・月と連動します。

産地基準数量は正値として報告された都道府県数量を使い、`0`（表示単位未満）と `-`（事実なし）は表示値集計で0として状態を保持します。`…`・欠測は対象産地の比較から除き、対象年と参照2年で同一産地集合を使います。公表数量は地域合計の同月基準、カバー率、回復の評価に別途使います。指標定義、イベント結果、解釈上の制約、Phase 9への引継ぎは[Phase 8結果記録](../../inspections/fresh_produce_paper/phase8_results.md)を参照してください。
