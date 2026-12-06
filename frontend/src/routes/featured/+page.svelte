<svelte:head>
  <title>青果物の産地リレー研究 | Open Data Viz</title>
  <meta
    name="description"
    content="青果物の産地リレーを統計データから調べる研究の概要と進捗です。"
  />
</svelte:head>

<main class="paper" lang="ja">
  <header class="hero">
    <p class="eyebrow">研究ノート</p>
    <h1>青果物の産地リレー研究</h1>
    <p class="lead">
      青果物が季節や地域の移り変わりとともに、どのように産地をつないで消費地へ届けられるのかを、公開統計から調べます。
    </p>
  </header>

  <section aria-labelledby="overview-title">
    <h2 id="overview-title">研究の概要</h2>
    <p>
      青果物の供給は、産地ごとの出荷時期や生産量の変化によって成り立っています。この研究では、産地と時期の関係を整理し、産地リレーの姿やその背景を理解するための方法を検討します。
    </p>
    <p>
      現在は、利用できる統計や分類・定義を調査し、分析の前提を整理している段階です。確認できた根拠と判断を記録しながら、分析内容を順次追加します。
    </p>
  </section>

  <section class="status" aria-labelledby="status-title">
    <h2 id="status-title">現在の進捗</h2>
    <p><span class="status-label">準備中</span> データと集計方法を調査しています。</p>
    <p class="note">
      このページは研究の placeholder です。分析結果や数値、図表はまだ掲載していません。
    </p>
  </section>

  <section aria-labelledby="chapters-title">
    <h2 id="chapters-title">今後追加する内容</h2>
    <ol class="chapter-list">
      <li>
        <h3>データと定義</h3>
        <p>利用する統計、対象品目、産地や出荷量の定義を説明します。</p>
      </li>
      <li>
        <h3>産地リレーの見方</h3>
        <p>時期と地域の変化をどのように比較するか、集計方法を示します。</p>
      </li>
      <li>
        <h3>品目別の分析</h3>
        <p>分析の準備が整った品目から、結果とその読み方を掲載します。</p>
      </li>
      <li>
        <h3>限界と出典</h3>
        <p>統計の制約、判断の根拠、参照した資料を記録します。</p>
      </li>
    </ol>
  </section>
</main>

<style>
  .paper {
    --ink: #24352d;
    --muted: #64736a;
    --line: #dce5dc;
    --accent: #36764d;
    width: min(100% - 2rem, 50rem);
    margin: 0 auto;
    padding: 2rem 0 5rem;
    color: var(--ink);
    line-height: 1.8;
  }

  .hero {
    padding: 1.5rem 0 2.5rem;
    border-bottom: 1px solid var(--line);
  }

  .eyebrow {
    margin: 2.5rem 0 0.25rem;
    color: var(--accent);
    font-size: 0.85rem;
    font-weight: 700;
    letter-spacing: 0.08em;
  }

  h1 {
    margin: 0;
    font-size: clamp(2rem, 6vw, 3.4rem);
    line-height: 1.3;
    letter-spacing: 0.02em;
  }

  .lead {
    max-width: 42rem;
    margin: 1.25rem 0 0;
    color: var(--muted);
    font-size: 1.1rem;
  }

  section {
    padding: 2rem 0;
    border-bottom: 1px solid var(--line);
  }

  h2 {
    margin: 0 0 1rem;
    font-size: 1.35rem;
  }

  section p {
    max-width: 48rem;
    margin: 0.75rem 0;
  }

  .status {
    background: #f5f8f3;
    padding-inline: 1.25rem;
    margin-top: 1rem;
    border: 1px solid var(--line);
    border-radius: 0.5rem;
  }

  .status-label {
    display: inline-block;
    margin-right: 0.5rem;
    padding: 0.1rem 0.6rem;
    border-radius: 99px;
    background: #e2eee2;
    color: #285d3b;
    font-size: 0.85rem;
    font-weight: 700;
  }

  .note {
    color: var(--muted);
    font-size: 0.9rem;
  }

  .chapter-list {
    display: grid;
    gap: 0.75rem;
    margin: 0;
    padding: 0;
    list-style: none;
    counter-reset: chapter;
  }

  .chapter-list li {
    position: relative;
    padding: 1rem 1rem 1rem 3.5rem;
    border: 1px solid var(--line);
    border-radius: 0.5rem;
    counter-increment: chapter;
  }

  .chapter-list li::before {
    position: absolute;
    top: 1rem;
    left: 1rem;
    color: var(--accent);
    content: "0" counter(chapter);
    font-variant-numeric: tabular-nums;
    font-weight: 700;
  }

  .chapter-list h3,
  .chapter-list p {
    margin: 0;
  }

  .chapter-list p {
    color: var(--muted);
    font-size: 0.95rem;
  }

  @media (min-width: 720px) {
    .paper {
      width: min(100% - 4rem, 50rem);
      padding-top: 3rem;
    }

    .chapter-list {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
</style>
