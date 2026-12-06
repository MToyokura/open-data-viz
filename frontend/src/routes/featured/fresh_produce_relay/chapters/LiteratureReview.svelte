<script lang="ts">
</script>

{#snippet note(number: number)}
  <sup><a id={`note-ref-${number}`} href={`#note-${number}`} role="doc-noteref" aria-label={`脚注 ${number}`}>{number})</a></sup>
{/snippet}

{#snippet back(number: number)}
  <a href={`#note-ref-${number}`} role="doc-backlink" aria-label={`脚注 ${number} の引用箇所に戻る`}>↩</a>
{/snippet}

<section class="review-section" aria-labelledby="origin-relay">
  <h2 id="origin-relay">2.2 農業産地の形成と産地リレー</h2>
  <p>
    産地リレーは、出荷適期の異なる産地を調達側が組み合わせることでも形づくられる。池田が調べたモスフードサービスの事例では、本部が生鮮野菜の調達を担うようになった後、北海道から沖縄まで契約産地を広げ、トマトやレタスを年間を通じて調達できる体制を築いた。さらに、産地の切替期など流通量が少ない時期の調達を安定させるため、契約栽培先との共同出資で生産会社を設立した{@render note(1)}。
  </p>
  <p>
    加工・業務用野菜では、決められた時期に必要な数量を納めるため、産地ごとの出荷見通しが重要になる。佐藤によれば、仲介事業者は複数の産地から出荷情報を集め、過不足を調整する役割を担う。天候不良による出荷不足が直前に分かると、他産地からの調達を手配する時間が限られる。佐藤は、生育予測によって不足を早めに見通せれば、代替産地との交渉や納品先との調整に時間を確保できると論じている{@render note(2)}。
  </p>
  <p>
    これらの事例は、周年供給を維持するために、調達先の選定と出荷情報に基づく調整が行われることを示す。本研究の卸売市場統計から観察できるのは、消費地域に届いた産地別の数量と価格である。そこで、産地構成の変化と地域全体の数量の推移を比較する。個別の契約や代替調達の判断を検討するには、事業者の取引記録などが必要になる。
  </p>
</section>

<section class="footnotes" aria-labelledby="footnotes" role="doc-endnotes">
  <h2 id="footnotes">脚注</h2>
  <ol>
    <li id="note-1">
      池田真志．外食チェーンによる生鮮野菜の周年調達体制の構築と農業参入の意義―株式会社モスフードサービスの事例―．拓殖大学経営経理研究．2018，(112)，p. 207–225，参照箇所 p. 207．
      <a href="https://takushoku-u.repo.nii.ac.jp/records/88">拓殖大学機関リポジトリ</a>（参照 2026-12-06）．
      {@render back(1)}
    </li>
    <li id="note-2">
      佐藤文生．露地野菜のリレー出荷の課題と生育予測の意義．農業．2022，(1686)，p. 6–21，参照箇所 p. 8，14．
      <a href="https://www.dainihon-noukai.or.jp/library/61bc776bb57d7bf14fe411a4/63450ef44ed620a7226146b4.pdf#page=9">大日本農会（PDF）</a>（参照 2026-12-06）．
      {@render back(2)}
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

  .review-section,
  .footnotes {
    margin-block-start: 2rem;
  }

  h2 {
    font-size: 1.125rem;
  }

  li + li {
    margin-block-start: 0.5rem;
  }
</style>
