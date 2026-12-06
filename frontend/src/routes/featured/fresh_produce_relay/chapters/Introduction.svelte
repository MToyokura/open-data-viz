<script lang="ts">
</script>

{#snippet note(number: number)}
  <sup><a id={`note-ref-${number}`} href={`#note-${number}`} role="doc-noteref" aria-label={`脚注 ${number}`}>{number})</a></sup>
{/snippet}

{#snippet back(number: number)}
  <a href={`#note-ref-${number}`} role="doc-backlink" aria-label={`脚注 ${number} の引用箇所に戻る`}>↩</a>
{/snippet}

<section aria-labelledby="background">
  <h2 id="background">1.1 研究背景と問題意識</h2>
  <p>
    青果物の周年供給を支える仕組みの一つに、出荷適期の異なる産地からの供給を季節に応じて組み合わせるリレー出荷がある。キャベツでは、春の千葉県・神奈川県、夏秋の群馬県・長野県、冬の愛知県などが各時期の供給を担う{@render note(1)}。このような交代の背景には、気候や標高の地域差に伴う栽培適期の違いがある{@render note(2)}。本稿では、ある品目について、同一の消費地域への供給を担う主要産地が季節に沿って交代する過程を「産地リレー」と定義する。
  </p>
  <p>
    産地の切替に際しては、前後の産地の出荷時期と数量が地域全体の供給を左右しうる。小林は、加工・業務用野菜を周年供給するための課題として、切替時の出荷数量の調整や産地間での規格の統一を挙げている{@render note(3)}。一方、年間に複数の産地から入荷していても、各月の供給は一部の産地に集中しうる。ある産地の入荷が減少した際に地域全体の卸売数量がどの程度維持されるかは、その時期に他産地からの入荷がどの程度あるかにも関わる。
  </p>
  <p id="motivation">
    産地交代と卸売数量・価格の関係を検討するには、毎年ほぼ同じ時期に生じる産地構成の変化と、ある年に同じ暦月の通常の構成から外れる変化を区別する必要がある。価格については、平均卸売価格の変動が、各産地の価格の変化と取扱比率の変化のいずれにどの程度対応するかも問題となる。複数の消費地域が同じ産地に依存する場合には、当該産地からの供給減少に伴って、卸売数量の減少が地域間で重なる可能性がある。これらを踏まえ、本稿では品目と消費地域ごとの月別産地構成を比較し、卸売数量・価格の変動との関係を検討する。
  </p>
</section>

<section aria-labelledby="objective">
  <h2 id="objective">1.2 研究目的</h2>
  <p>
    本稿では、野菜の首位産地の交代、産地構成全体の変化、特定産地への集中を、品目・消費地域ごとの月別卸売数量シェアから測る。資料は農林水産省「青果物卸売市場調査」の産地別統計である{@render note(4)}。同じ品目・消費地域・月の卸売数量と平均単価を用い、それぞれの局面で数量と単価がどう動くかを比較する。
  </p>
  <p>
    産地別分析の対象は、だいこん、にんじん、はくさい、キャベツ、ブロッコリー、レタスの6品目と、集計範囲が重複しない9消費地域である。2022年の調査対象の変更を踏まえ{@render note(5)}、年度間の主比較は2022〜2024年とし、2021年は別区間として扱う。
  </p>
</section>

<section aria-labelledby="questions">
  <h2 id="questions">1.3 リサーチクエスチョン</h2>
  <ol>
    <li>首位産地の交代、産地構成全体の変化、特定産地への集中は、品目・消費地域・季節によってどう組み合わさり、比較可能な年度の間でどの程度繰り返されるか。</li>
    <li>首位産地の交代や産地構成全体の変化がみられる局面で、卸売数量と平均単価はどう動くか。</li>
  </ol>
</section>

<section aria-labelledby="significance">
  <h2 id="significance">1.4 研究の意義</h2>
  <p>
    首位が入れ替わる月でも、複数産地が供給を続けたまま順位が変わる場合がある。一方、首位が同じでも、特定産地に集中する度合いは変わる。これらの動きを同じ観測単位で測り分け、卸売数量と平均単価の変動を比較する。
  </p>
</section>

<section aria-labelledby="structure">
  <h2 id="structure">1.5 論文の構成</h2>
  <p>
    第2章では先行研究を整理し、第3章では使用資料と方法を示す。第4章では月別構成を品目・地域別に比較し、第5章では同じ暦月の構成や切替時期が2022〜2024年にどの程度繰り返されたかを調べる。第6章では数量・単価の変動との関連を検討し、第7章では共通産地に限った平均単価の変化を分解する。第11・12章では考察と結論を示す。第8〜10章は、地域間の産地構成と価格、市場間の価格連動、入荷減少後の推移を扱う関連分析である。
  </p>
</section>

<section class="footnotes" aria-labelledby="footnotes" role="doc-endnotes">
  <h2 id="footnotes">脚注</h2>
  <ol>
    <li id="note-1">
      農畜産業振興機構 野菜業務部．“野菜価格安定制度と産地の取り組み（第1回）”．野菜情報．2020-05，図3．
      <a href="https://vegetable.alic.go.jp/yasaijoho/senmon/2005_chosa03.html">農畜産業振興機構</a>（参照 2026-12-06）．
      {@render back(1)}
    </li>
    <li id="note-2">
      佐藤文生．露地野菜のリレー出荷の課題と生育予測の意義．農業．2022，(1686)，p. 6–21，参照箇所 p. 6–7．
      <a href="https://www.dainihon-noukai.or.jp/library/61bc776bb57d7bf14fe411a4/63450ef44ed620a7226146b4.pdf#page=1">大日本農会（PDF）</a>（参照 2026-12-06）．
      {@render back(2)}
    </li>
    <li id="note-3">
      小林茂典．野菜の用途別需要の動向と国内産地の対応課題．農林水産政策研究．2006，(11)，p. 1–27，参照箇所 p. 11，16，18．
      <a href="https://primaff.repo.nii.ac.jp/records/88">農林水産政策研究所リポジトリ</a>（参照 2026-12-06）．
      {@render back(3)}
    </li>
    <li id="note-4">
      農林水産省．“青果物卸売市場調査”．政府統計の総合窓口（e-Stat）．
      <a href="https://www.e-stat.go.jp/statistics/00500226">統計コード 00500226</a>（参照 2026-12-06）．
      {@render back(4)}
    </li>
    <li id="note-5">
      農林水産省．“青果物卸売市場調査の概要”．農林水産省．
      <a href="https://www.maff.go.jp/j/tokei/kouhyou/seika_orosi/gaiyou/index.html">調査の沿革</a>（参照 2026-12-06）．
      {@render back(5)}
    </li>
  </ol>
</section>

<style>
  .footnotes {
    border-top: 1px solid #cbd5e1;
    padding-top: 1rem;
    font-size: 0.9375rem;
  }

  .footnotes li::marker {
    content: counter(list-item) ") ";
  }

  section + section {
    margin-block-start: 2rem;
  }

  h2 {
    font-size: 1.125rem;
  }

  li + li {
    margin-block-start: 0.5rem;
  }
</style>
