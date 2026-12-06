<section aria-labelledby="survey">
  <h2 id="survey">3.1 青果物卸売市場調査</h2>
  <p>
    農林水産省「青果物卸売市場調査」の年次確報を用いる。産地別表からは主要消費地域における産地別の月次卸売数量（トン）と卸売価格（円/kg）を、市場別表からは個別市場の月次数量と価格を得る。主要消費地域は市場所在地による集計区分である。公表表の産地都道府県は市場入荷時点の荷主の居住都道府県であり、収穫・出荷した都道府県とは異なる場合がある<sup
      ><a
        id="methods-ref-1"
        href="#methods-note-1"
        role="doc-noteref"
        aria-label="脚注 1">1)</a
      ></sup
    >。
  </p>
</section>

<section aria-labelledby="acquisition">
  <h2 id="acquisition">3.2 データ取得方法</h2>
  <p>
    e-StatのAPIから統計表のメタデータと観測値を取得し、表ID、分類コード、取得記録を保存した。2024年の野菜6品目では、各表の14,976セルを公式Excelの表示値と照合した。2021〜2023年の産地別表では、各年・品目の月区分について、月ごとの数量・価格の組合せを公式Excelと照合し、暦月との対応を確定した。指標は保存した観測値から再計算できる<sup
      ><a
        id="methods-ref-2"
        href="#methods-note-2"
        role="doc-noteref"
        aria-label="脚注 2">2)</a
      ></sup
    >。
  </p>
</section>

<section aria-labelledby="coverage-break">
  <h2 id="coverage-break">3.3 調査制度と統計分類</h2>
  <p>
    2022年から、年間取扱量等調査の対象は中央卸売市場に所在する青果物卸売会社に限られた。2021年の産地別系列は単年の記述に用い、年次比較、季節基準、パネル推定には2022〜2024年を用いる。市場別系列の比較可能性は個別表の定義に基づいて確認する。令和4年の市場別報告によると、同年から転送量の把握が廃止された<sup
      ><a
        id="methods-ref-3"
        href="#methods-note-3"
        role="doc-noteref"
        aria-label="脚注 3">3)</a
      ></sup
    >。この変更を踏まえ、淀橋市場の果実系列では2021年と2022年の間を比較の境界とする。
  </p>
</section>

<section aria-labelledby="preprocessing">
  <h2 id="preprocessing">3.4 データ前処理</h2>
  <p>
    数量の「0」は表示単位未満、「-」は事実なし、「…」は不詳・調査なし等を表す。令和6年の産地別表では、卸売数量が4トン以下の場合、価格も「…」と表示される。元の区分を保持し、数量の「0」と「-」は表示値ベースの集計にゼロとして反映する。「…」や欠測をゼロで補完せず、価格に特殊値がある産地は加重平均価格の計算から除く。適用する注記は統計表ごとに確認する。
  </p>
  <p>
    内訳数量カバー率は、採用した都道府県の数量合計を同じ品目・地域・月の公表数量で割った値である。公表数量と内訳合計が正で、カバー率が95%以上の月を産地構成の比較に採用する。加重平均価格の算出対象についても、価格を利用できた数量の公表計比を別に求める。主要な比較ではカバー率の基準を変えた場合の適格件数も確認する。
  </p>
</section>

<section aria-labelledby="sample">
  <h2 id="sample">3.5 分析対象品目・地域・市場</h2>
  <p>
    主分析はだいこん、にんじん、はくさい、キャベツ、ブロッコリー、レタスの6品目と9つの主要消費地域を対象とする。基本単位は品目×消費地域×年月で、産地構成の計算には47都道府県の内訳を用いる。産地計と年間計は月次内訳に加えず、3つの内訳地域は親地域に加算しない。
  </p>
  <p>
    市場間の価格・数量比較は札幌市中央卸売市場と東京都中央卸売市場大田市場のだいこんを対象とし、市場×年月で扱う。産地別表の地域集計を個別市場の産地構成に割り当てることはできない。2024年のみかんの公表表には、各都市で卸売数量の80%をカバーする上位産地のうち、最大5産地が掲載される。本稿では掲載産地の構成と公表数量に対するカバー率を記述する。全産地の集中度を計算するには全内訳が必要になる。
  </p>
</section>

<section aria-labelledby="relay-metrics">
  <h2 id="relay-metrics">3.6 産地リレー評価指標</h2>
  <p>
    松田・黒河（1996）は、1992年の中央卸売市場におけるたまねぎの月別入荷量から、都道府県または外国を供給元とする数量シェアを求め、その二乗和で供給の集中度を測った<sup
      ><a
        id="methods-ref-4"
        href="#methods-note-4"
        role="doc-noteref"
        aria-label="脚注 4">4)</a
      ></sup
    >。 Sano ら（2022）は、2014年の47都道府県の生産量から百分率シェアの二乗和で
    HHI を求め、松田・黒河（1996）から引用・換算した1992年の値と比較した<sup
      ><a
        id="methods-ref-5"
        href="#methods-note-5"
        role="doc-noteref"
        aria-label="脚注 5">5)</a
      ></sup
    >。
    長谷川（2023）は、1973〜2000年の生産農業所得統計を用い、各年・各品目の粗生産額に占める県別シェアから
    HHI
    を算出した。図2では県別集中度の推移を5年移動平均で示し、年次データでは産地リレーに伴う時期別の集中を捉えにくいと指摘している<sup
      ><a
        id="methods-ref-6"
        href="#methods-note-6"
        role="doc-noteref"
        aria-label="脚注 6">6)</a
      ></sup
    >。
    本研究は、松田・黒河の月次の測定方法を主要消費地域別の卸売数量に適用し、品目ごとに供給の集中度を求める。
  </p>
  <p>
    品目と消費地域を固定し、月を <var>t</var>、産地を
    <var>i</var>、採用した産地の集合を
    <var>I</var><sub>t</sub> とする。産地別の卸売数量を <var>q</var><sub>it</sub
    >
    とし、 供給シェア <var>s</var><sub>it</sub>
    とハーフィンダール・ハーシュマン指数 <var>HHI</var><sub>t</sub> を次式で定義する。
  </p>
  <div class="equation">
    <math
      display="block"
      aria-label="供給シェアは産地の数量を採用産地の数量合計で割った値。HHIは産地シェアの二乗和。"
    >
      <msub><mi>s</mi><mi>it</mi></msub><mo>=</mo>
      <mfrac
        ><msub><mi>q</mi><mi>it</mi></msub><mrow
          ><munder
            ><mo>∑</mo><mrow
              ><mi>j</mi><mo>∈</mo><msub><mi>I</mi><mi>t</mi></msub></mrow
            ></munder
          ><msub><mi>q</mi><mi>jt</mi></msub></mrow
        ></mfrac
      >
      <mo>,</mo><mspace width="1em" />
      <msub><mi>HHI</mi><mi>t</mi></msub><mo>=</mo>
      <munder
        ><mo>∑</mo><mrow
          ><mi>i</mi><mo>∈</mo><msub><mi>I</mi><mi>t</mi></msub></mrow
        ></munder
      >
      <msubsup><mi>s</mi><mi>it</mi><mn>2</mn></msubsup>
    </math>
    <span>（1）</span>
  </div>
  <p>
    多様性には HHI の逆数（有効産地数）と Shannon 指数（−Σ<var>s</var> log
    <var>s</var>）を用いる。 Shannon 指数ではシェアがゼロの項をゼロとする。年間
    HHI は12か月すべてが適格な年について、
    産地別の年間数量を分子として式（1）を適用する。月次 HHI
    の年平均と併記することで、
    同時期の供給集中と年間を通じた供給産地の広がりを捉える。
  </p>
  <p>
    数量シェアが最大の産地を主要産地とし、比較可能な隣接月で首位が入れ替わった場合を切替とする。構成変化は各産地のシェアの差の絶対値を合計し、2で割って測る。1からこの値を引くと構成の重複度になり、同じ月の地域ペアにも適用できる。切替時には新旧主要産地のシェアを確認し、供給の重なりを捉える。欠月をまたぐ比較は行わない。
  </p>
  <p>
    季節的なリレーは2022〜2024年の同月平均シェアで作った月別構成の隣接月変化から把握する。ある年の構成が通常の同月からどれだけ離れているかを測る場合は、その年を除いた2年分の同月構成が揃う場合に限り、平均構成との距離を求める。
  </p>
</section>

<section aria-labelledby="stability-metrics">
  <h2 id="stability-metrics">3.7 価格・供給安定性指標</h2>
  <p>
    価格・数量の月次変動は公表値の前月比で測り、切替の有無別に変化率の絶対値の中央値、四分位範囲、件数を比較する。季節性を考慮する比較では、対象年を除いた同月の平均からの乖離を用いる。
  </p>
  <p>
    数量加重平均価格の変化は、連続する2か月とも正の数量と数値価格を持つ共通産地で分解する。共通産地の数量が両月とも公表数量の95%以上のとき、各月の共通産地内でシェアを求める。各産地の平均シェアに価格差を掛けた総和を産地内価格効果、平均価格にシェア差を掛けた総和を構成効果とする。両効果の和は共通産地で再計算した価格差に一致する。片月だけ取引がある産地や価格欠測の産地については、除外理由と数量を記録する。
  </p>
  <p>
    供給減少の分析では、対象年を除く2年の同月中央値を数量の基準とする。主仕様では基準シェア5%以上の産地で数量が基準から20%以上減った月を抽出し、他産地の増加が減少分をどの程度埋めたかを測る。地域全体の公表数量が同月基準の95%を下回った場合は、その後の月で基準の90%、95%、100%に初めて達するまでの期間を追う。95%への回復または打切りまでの不足量を積み上げ、年末や欠測で追跡できなくなった場合は打切りとして記録する。
  </p>
</section>

<section aria-labelledby="estimation">
  <h2 id="estimation">3.8 計量経済学的分析方法</h2>
  <p>
    品目と消費地域の組を <var>g</var>、暦月を <var>m</var>、年を <var>y</var>
    とする。 価格または数量の前月変化率の絶対値を <var>Y</var><sub>gmy</sub> とし、2022〜2024年の比較可能な隣接月について次式を推定する。
  </p>
  <div class="equation">
    <math
      display="block"
      aria-label="前月変化率の絶対値を、説明変数、品目と地域の固定効果、月固定効果、年固定効果、誤差の和で表す。"
    >
      <msub><mi>Y</mi><mi>gmy</mi></msub><mo>=</mo>
      <msub><mi>X</mi><mi>gmy</mi></msub><mi>β</mi><mo>+</mo>
      <msub><mi>α</mi><mi>g</mi></msub><mo>+</mo>
      <msub><mi>δ</mi><mi>m</mi></msub><mo>+</mo>
      <msub><mi>λ</mi><mi>y</mi></msub><mo>+</mo>
      <msub><mi>ε</mi><mi>gmy</mi></msub>
    </math>
    <span>（2）</span>
  </div>
  <p>
    説明変数 <var>X</var> には主要産地の切替を表す指示変数と産地構成の変化指数を用い、
    それぞれ単独で投入する仕様と、両方を投入する仕様を推定する。品目・地域の組、暦月、年の固定効果を含め、
    標準誤差は品目・地域の組でクラスタ化する。
  </p>
  <p>
    地域間の比較では、同一品目・同月の供給構成の重複度と卸売価格差を対応づける。市場間では、
    共通月の価格水準と価格変化の相関を求める。市場別系列は36か月に限られるため、
    単位根、共和分、誤差修正、先行遅行の推定は保留する。
  </p>
</section>

<section aria-labelledby="hypotheses">
  <h2 id="hypotheses">3.9 研究仮説</h2>
  <h3>産地構成と価格・数量の安定性</h3>
  <p>
    複数の産地が同じ時期に供給する場合、一部の産地で生じた出荷変動が地域全体の取引に及ぼす影響は小さくなると考えられる。一方、主要産地の切替時には供給構成が変わり、新旧産地が同時に供給する程度によって価格・数量の変動も異なると考えられる。以上から、次の仮説を設定する。
  </p>
  <ul>
    <li>
      <strong>H1</strong
      >　供給の集中度が低い地域ほど、季節性を考慮した卸売価格の変動が小さい。
    </li>
    <li>
      <strong>H2</strong
      >　同じ月に供給する産地が多様な地域ほど、卸売数量の変動が小さい。
    </li>
    <li>
      <strong>H3</strong
      >　主要産地が切り替わった月は、切り替わらなかった月より卸売価格の前月比の絶対値が大きい。
    </li>
    <li>
      <strong>H4</strong
      >　主要産地が切り替わった月では、新旧産地の供給が重なるほど、卸売価格と卸売数量の前月比の絶対値が小さい。
    </li>
    <li>
      <strong>H11</strong
      >　産地構成および主要産地の切替と、価格・数量の変動との関係は品目によって異なる。
    </li>
    <li>
      <strong>H13</strong
      >　通常の同月の産地構成からの乖離が大きいほど、卸売価格と卸売数量の同月基準からの乖離も大きい。
    </li>
  </ul>

  <h3>産地構成と地域間の価格関係</h3>
  <p>
    複数の消費地域が同じ産地から供給を受ける場合、その産地の出荷変動が各地域の価格に波及する可能性がある。この考え方に基づき、地域間の価格の連動と価格水準の差について次の仮説を設定する。
  </p>
  <ul>
    <li>
      <strong>H6</strong
      >　共通の産地への依存度が高い地域の組ほど、同一品目の卸売価格が連動しやすい。
    </li>
    <li>
      <strong>H7</strong
      >　同一品目・同月の産地構成の重複度が高い地域の組ほど、卸売価格差が小さい。
    </li>
  </ul>

  <h3>供給減少と回復</h3>
  <p>
    ある産地の出荷が減少したとき、地域全体の数量の落ち込みは、その産地への事前の依存度と、他産地が減少分を補う程度によって異なると考えられる。そこで、次の仮説を設定する。
  </p>
  <ul>
    <li>
      <strong>H9</strong
      >　供給が減少した産地への事前の依存度が高い地域ほど、地域全体の卸売数量の落ち込みが大きい。
    </li>
    <li>
      <strong>H10</strong
      >　供給産地が多様な地域ほど、供給減少からの回復に要する期間が短い。
    </li>
    <li>
      <strong>H12</strong
      >　供給減少分が他産地からの供給増加によって補われる割合は、地域によって異なる。
    </li>
    <li>
      <strong>H14</strong
      >　共通の産地への依存度が高い地域の組ほど、供給減少が同時に生じやすい。
    </li>
  </ul>

  <h3>今後の検証課題</h3>
  <p>
    市場規模と価格安定性の関係（H5）および市場間価格の長期均衡関係（H8）の検証には、比較可能な市場別系列の拡充が必要である。産地リレーの長期変化が品目や地域によって異なるという予想（H15）について、本稿では2022〜2024年の年次差を記述する。長期変化の検証は今後の課題とする。
  </p>
</section>

<section aria-labelledby="limitations">
  <h2 id="limitations">3.10 データの制約</h2>
  <p>
    観測範囲は調査対象市場での取引に限られ、市場外の契約取引や最終消費地への流れは観測できない。月次集計では、月内の切替日や取引ごとの品質差も把握できない。同月基準は少数年の観測に依存し、カバー率による除外は比較できる月の構成を変える。推定結果は観測された関連として解釈し、産地の切替や多様化の因果効果の識別には追加の資料と設計が必要になる。
  </p>
</section>

<section class="footnotes" aria-labelledby="methods-notes">
  <h2 id="methods-notes">注</h2>
  <ol>
    <li id="methods-note-1">
      農林水産省．青果物卸売市場調査の概要． <a
        href="https://www.maff.go.jp/j/tokei/kouhyou/seika_orosi/gaiyou/index.html"
        >掲載ページ</a
      >．令和6年青果物卸売市場調査（産地別）「利用者のために」第9節・第12節．
      <a
        href="https://www.e-stat.go.jp/stat-search/file-download?fileKind=2&statInfId=000040317745"
        >利用者向け資料（PDF）</a
      >．
      <a
        href="#methods-ref-1"
        role="doc-backlink"
        aria-label="脚注 1 の引用箇所に戻る">↩</a
      >
    </li>
    <li id="methods-note-2">
      農林水産省．令和6年青果物卸売市場調査（産地別）確報．表1-1
      野菜の主要消費地域別・産地別の卸売数量及び卸売価格（だいこん）．政府統計の総合窓口（e-Stat），統計表ID
      0004044496． <a href="https://www.e-stat.go.jp/dbview?sid=0004044496"
        >統計表</a
      >．
      <a
        href="https://www.e-stat.go.jp/stat-search/files?cycle=7&layout=dataset&month=0&stat_infid=000040317746&tclass1=000001020455&tclass2=000001232266&toukei=00500226&tstat=000001015623&year=20240"
        >公式Excelの掲載ページ</a
      >．
      <a
        href="https://github.com/MToyokura/open-data-viz/blob/dec643acf1a6a8acf76de6327cf5dfa3f7803fc5/data_preparation/inspections/fresh_produce_paper/phase5_results.md#L7"
        >2021〜2024年の照合記録</a
      >．
      <a
        href="#methods-ref-2"
        role="doc-backlink"
        aria-label="脚注 2 の引用箇所に戻る">↩</a
      >
    </li>
    <li id="methods-note-3">
      農林水産省．令和4年青果物卸売市場調査報告「利用者のために」第11節（5）・（6）．
      <a
        href="https://www.e-stat.go.jp/stat-search/file-download?fileKind=2&statInfId=000040102920#page=4"
        >利用者向け資料（PDF）</a
      >．
      <a
        href="#methods-ref-3"
        role="doc-backlink"
        aria-label="脚注 3 の引用箇所に戻る">↩</a
      >
    </li>
    <li id="methods-note-4">
      Matsuda, T. and Kurokawa, I. Measurement of Oligopoly Behavior in the
      Japanese Onion Markets. Journal of Rural Economics. 1996, 68(3), p.
      129–142, 参照箇所 p. 130, Figure 1.
      <a href="https://doi.org/10.11472/nokei.68.129">J-STAGE</a>．
      <a
        href="#methods-ref-4"
        role="doc-backlink"
        aria-label="脚注 4 の引用箇所に戻る">↩</a
      >
    </li>
    <li id="methods-note-5">
      Sano, Y., Sato, T., Kawasaki, K., Suzuki, N. and Kaiser, H. M. Estimating
      the degree of market power in the vegetable market in Japan. Agricultural
      and Resource Economics Review. 2022, 51(1), p. 20–44, 参照箇所 Table
      1（2021年オンライン先行公開）．
      <a href="https://doi.org/10.1017/age.2021.12">Cambridge Core</a>．
      <a
        href="#methods-ref-5"
        role="doc-backlink"
        aria-label="脚注 5 の引用箇所に戻る">↩</a
      >
    </li>
    <li id="methods-note-6">
      長谷川光一．農産地盛衰のダイナミクス．研究・イノベーション学会年次学術大会講演要旨集．2023，38，p.
      678–681，参照箇所 p. 679（分析手法），p. 680（図2），p.
      681（分析の限界）．
      <a
        href="https://dspace.jaist.ac.jp/dspace/bitstream/10119/19101/1/kouen38_149.pdf#page=3"
        >JAIST Repository（本文PDF）</a
      >．
      <a
        href="#methods-ref-6"
        role="doc-backlink"
        aria-label="脚注 6 の引用箇所に戻る">↩</a
      >
    </li>
  </ol>
</section>

<style>
  section {
    margin-block-start: 2rem;
  }

  h2 {
    font-size: 1.125rem;
  }

  .equation {
    display: grid;
    grid-template-columns: 1fr auto;
    align-items: center;
    gap: 0.5rem;
    margin-block: 1.5rem;
    overflow-x: auto;
  }

  .footnotes {
    border-top: 1px solid #cbd5e1;
    padding-top: 1rem;
    font-size: 0.9375rem;
  }

  .footnotes li::marker {
    content: counter(list-item) ") ";
  }

  li + li {
    margin-block-start: 0.5rem;
  }
</style>
