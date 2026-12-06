# 青果物研究 Phase 3 指標生成

Python標準ライブラリだけでPhase 2の2024年野菜産地別6品目JSONを読み、供給構成・月次変化・価格分解の指標とPhase 4向けのJSONを生成します。Rustの取得・原観測値には変更を加えません。

## 実行

Phase 2の入力がある状態で、このPython分析プロジェクトのディレクトリから実行します。`mise.toml` はPython 3.15とuv 0.13.13を指定し、`pyproject.toml` はコードが対応するPython 3.10以上を宣言します。パッケージ依存は現在ありません。

```sh
mise install
mise exec -- uv sync --locked
mise exec -- uv run --locked python phase3_indicators.py
```

依存・環境の同期は次で行います。

```sh
mise exec -- uv sync --locked
```

新しいPythonパッケージを追加する場合は `mise exec -- uv add <package>` で `pyproject.toml` と `uv.lock` を更新し、変更したlockfileをコミットします。

入力がない場合は先にPhase 2のオフライン再生成を実行します。

```sh
./scripts/prepare.sh run -- fresh-produce-phase2-vegetable-origin-2024
```

既定の入力先は `data_preparation/output/fresh_produce_paper/2024/vegetable_origin/`、出力先は `data_preparation/output/fresh_produce_paper/2024/indicators/` です。別の入出力先は `--input-dir` と `--output-dir` で指定できます。実行時に数式の手計算例と加法性をassertで確認し、Phase 2の入力ハッシュ・表ID・生成コードと出力ファイルのSHA-256をmanifestに記録します。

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
| `manifest.json` | 入力・出力ハッシュ、数式例、利用条件、件数、適格行数 |

ファイルはすべてJSON配列またはJSONオブジェクトです。Phase 4では品目・地域・月で絞り込み、各指標の適格フラグ・理由・分母・カバー率と一緒に表示してください。Phase 2の原出典、単位、特殊値の説明は[Phase 3引き継ぎ](../../inspections/fresh_produce_paper/phase3_handoff.md)を参照。

## Phase 5 複数年度指標

保存済みの2021〜2023年野菜6品目API captureと、2024年Phase 2観測表から年度比較用JSONを再生成します。API再取得は行いません。

```sh
mise exec -- uv run --locked python phase5_longitudinal.py
```

入力には2021〜2023年の時間対応付け記録を使い、各年・各品目の月を公式Excelの全1,152セルとの完全一致で一意に対応できること、表ID・metadata・capture件数・SHA-256を検証します。2024年はPhase 2の観測値を入力にします。出力先は `output/fresh_produce_paper/2024/longitudinal/` で、入力ハッシュ、表ID、件数、適格数、感度確認をmanifestに記録します。

- 2021年は調査対象変更前の別区間として単年記述に使い、2022〜2024年の年度比較・季節基準には含めません。2022年以降、産地別調査対象は中央卸売市場の卸売会社に変更されています。
- 指標の表示対象は、親子重複を避けるため9つの主要消費地域です。3つの内訳地域は親地域に加算しません。
- 月次HHI・シェアは公表数量が正で、産地表示数量カバー率95%以上の場合に適格です。年間HHIは12か月すべて適格な年に限ります。特殊値は補完しません。
- 季節基準は2022〜2024年の比較可能な同月シェア平均から隣接月の変化を計算します。対象年の乖離は対象年を除く基準とし、2年以上の参照年が揃わない場合はnullにします。1月の年跨ぎ実測比較は生成しません。
- `monthly_indicators.json` と `same_month_comparisons.json` には価格の公表値、数量加重平均価格、価格対象数量とカバー率も含め、Phase 6への引き継ぎに使います。
- 47都道府県を9つの消費地域と同じ地方区分へ対応付け、月次に同一区分産地の数量シェアを計算します。これは物理距離や地理的隣接を測る指標ではなく、manifestに対応表と解釈上の制約を記録します。

機械可読出力は `monthly_indicators.json`、`origin_shares.json`、`transitions.json`、`annual_diversity.json`、`same_month_comparisons.json`、`seasonal_summaries.json`、`supply_network.json`、`manifest.json` です。研究ページは `/featured/longitudinal` にあります。制度上の比較条件と代表ケースは[Phase 5結果記録](../../inspections/fresh_produce_paper/phase5_results.md)を参照してください。
