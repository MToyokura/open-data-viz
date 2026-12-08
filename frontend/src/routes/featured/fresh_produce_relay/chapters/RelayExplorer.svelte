<script>
  import { onMount } from "svelte";
  import {
    fetchFreshProduceChapterCatalog,
    fetchFreshProduceChapterItem,
  } from "../freshProduceData.js";

  /** @typedef {Awaited<ReturnType<typeof fetchFreshProduceChapterCatalog>>} ChapterCatalog */
  /** @typedef {Awaited<ReturnType<typeof fetchFreshProduceChapterItem>>} ChapterItemDetails */

  let catalog = $state.raw(/** @type {ChapterCatalog | null} */ (null));
  let detail = $state.raw(/** @type {ChapterItemDetails | null} */ (null));
  let selectedItem = $state("");
  let selectedRegion = $state("");
  let selectedMonth = $state(1);
  let loadingCatalog = $state(true);
  let loadingDetail = $state(false);
  let errorMessage = $state("");
  let requestController;

  const vegetableSummaries = $derived.by(() => {
    if (!catalog) return [];
    return catalog.item_month_summaries
      .map((item) => {
        const values = item.months
          .map((month) => month.median_hhi)
          .filter((value) => value != null)
          .sort((a, b) => a - b);
        const middle = Math.floor(values.length / 2);
        const median = values.length
          ? values.length % 2
            ? values[middle]
            : (values[middle - 1] + values[middle]) / 2
          : null;
        return { ...item, median_hhi_across_months: median };
      })
      .sort(
        (a, b) =>
          (b.median_hhi_across_months ?? -1) -
          (a.median_hhi_across_months ?? -1),
      );
  });
  const monthlyRows = $derived(
    detail?.monthly_indicators
      .filter((row) => row.region_code === selectedRegion)
      .sort((a, b) => a.month - b.month) ?? [],
  );
  const current = $derived(
    monthlyRows.find((row) => row.month === selectedMonth),
  );
  const previous = $derived(
    detail?.item.group === "fruit"
      ? undefined
      : monthlyRows.find((row) => row.month === selectedMonth - 1),
  );
  const transition = $derived(
    detail?.transitions.find(
      (row) =>
        row.region_code === selectedRegion && row.to_month === selectedMonth,
    ),
  );
  const currentOrigins = $derived(
    detail?.origin_shares
      .filter(
        (row) =>
          row.region_code === selectedRegion && row.month === selectedMonth,
      )
      .sort((a, b) => b.quantity_t - a.quantity_t) ?? [],
  );
  const previousOrigins = $derived(
    detail?.item.group === "fruit"
      ? []
      : detail?.origin_shares
      .filter(
        (row) =>
          row.region_code === selectedRegion &&
          row.month === selectedMonth - 1,
      ) ?? [],
  );
  const originComparison = $derived.by(() => {
    const oldByCode = new Map(
      previousOrigins.map((row) => [row.origin_code, row]),
    );
    const currentByCode = new Map(
      currentOrigins.map((row) => [row.origin_code, row]),
    );
    const rows = new Map([...previousOrigins, ...currentOrigins].map((row) => [row.origin_code, row]));
    return [...rows].map(([code, row]) => ({
      code,
      label: row.origin_label,
      oldShare: oldByCode.get(code)?.share ?? 0,
      currentShare: currentByCode.get(code)?.share ?? 0,
      currentQuantity: currentByCode.get(code)?.quantity_t ?? 0,
    })).sort((a, b) => Math.max(b.oldShare, b.currentShare) - Math.max(a.oldShare, a.currentShare));
  });

  onMount(() => {
    const controller = new AbortController();
    void loadCatalog(controller.signal);
    return () => {
      controller.abort();
      requestController?.abort();
    };
  });

  /** @param {AbortSignal} signal */
  async function loadCatalog(signal) {
    loadingCatalog = true;
    errorMessage = "";
    try {
      catalog = await fetchFreshProduceChapterCatalog(signal);
      const first = catalog.items.find((item) => item.group === "vegetable") ?? catalog.items[0];
      if (first) await selectItem(first.code);
    } catch (error) {
      if (!signal.aborted) {
        errorMessage = error instanceof Error ? error.message : "品目一覧を読み込めませんでした。";
      }
    } finally {
      if (!signal.aborted) loadingCatalog = false;
    }
  }

  /** @param {string} code */
  async function selectItem(code) {
    if (!catalog || !code || code === selectedItem && detail) return;
    selectedItem = code;
    selectedRegion = "";
    selectedMonth = 1;
    detail = null;
    errorMessage = "";
    loadingDetail = true;
    requestController?.abort();
    const controller = new AbortController();
    requestController = controller;
    try {
      const loaded = await fetchFreshProduceChapterItem(catalog, code, controller.signal);
      if (selectedItem !== code || controller.signal.aborted) return;
      detail = loaded;
      selectedRegion = loaded.regions[0]?.code ?? "";
    } catch (error) {
      if (!controller.signal.aborted && selectedItem === code) {
        errorMessage = error instanceof Error ? error.message : "品目の詳細を読み込めませんでした。";
      }
    } finally {
      if (selectedItem === code && !controller.signal.aborted) loadingDetail = false;
    }
  }

  /** @param {number | null | undefined} value @param {number} [digits] */
  function format(value, digits = 3) {
    return value == null || !Number.isFinite(Number(value))
      ? "—"
      : Number(value).toLocaleString("ja-JP", { maximumFractionDigits: digits });
  }

  /** @param {number | null | undefined} value */
  function percent(value) {
    return value == null || !Number.isFinite(Number(value))
      ? "—"
      : `${(Number(value) * 100).toLocaleString("ja-JP", { maximumFractionDigits: 1 })}%`;
  }
</script>

<section class="eda" aria-labelledby="eda-title">
  <div class="section-heading">
    <p class="eyebrow">全品目の探索</p>
    <h2 id="eda-title">まず全体を見て、関心のある品目を選ぶ</h2>
    <p>
      2024年の野菜50品目を同じ尺度で比較します。品目を選ぶと、その品目の詳細データを読み込みます。果実は産地の掲載条件が異なるため、野菜の集中度比較とは分けて表示します。
    </p>
  </div>

  {#if loadingCatalog}
    <p role="status">全品目の軽量カタログを読み込んでいます。</p>
  {:else if errorMessage && !catalog}
    <p role="alert">{errorMessage}</p>
  {:else if catalog}
    <section class="overview" aria-labelledby="overview-title">
      <div class="section-heading compact">
        <h3 id="overview-title">野菜50品目の月間HHI分布</h3>
        <p>各品目について、9親地域の適格月別HHIの中央値を月ごとに計算し、12か月の中央値で並べています。品目ごとの適格月数も併記します。</p>
      </div>
      <div class="overview-list">
        {#each vegetableSummaries as item (item.item_code)}
          <button
            type="button"
            class="overview-row"
            aria-label={`${item.item_label}を選択。12か月中央値HHI ${format(item.median_hhi_across_months)}`}
            aria-pressed={selectedItem === item.item_code}
            onclick={() => selectItem(item.item_code)}
          >
            <span class="overview-name">{item.item_label}</span>
            <span class="overview-track" aria-hidden="true">
              <span class="overview-bar" style:--value={`${100 * (item.median_hhi_across_months ?? 0)}%`}></span>
            </span>
            <span class="overview-value">{format(item.median_hhi_across_months)} · 適格月 {item.months.reduce((sum, month) => sum + month.eligible_region_count, 0)}</span>
          </button>
        {/each}
      </div>

      <div class="heatmap-wrap">
        <table class="heatmap">
          <caption>品目・月別のHHI中央値（9親地域）</caption>
          <thead>
            <tr><th scope="col">品目</th>{#each catalog.months as month (month.month)}<th scope="col">{month.month}月</th>{/each}</tr>
          </thead>
          <tbody>
            {#each vegetableSummaries as item (item.item_code)}
              <tr>
                <th scope="row"><button type="button" onclick={() => selectItem(item.item_code)}>{item.item_label}</button></th>
                {#each item.months as month (month.month)}
                  <td class:missing={month.median_hhi == null} style:--value={month.median_hhi ?? 0} aria-label={`${item.item_label} ${month.month}月、HHI中央値 ${format(month.median_hhi)}、適格地域${month.eligible_region_count}件`}>
                    {format(month.median_hhi, 2)}
                  </td>
                {/each}
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      <p class="note">色はHHI中央値（0〜1）を示します。空欄は適格地域がない月で、HHI 0を意味しません。</p>
    </section>

    <section class="detail" aria-labelledby="detail-title">
      <div class="controls">
        <label>
          品目
          <select value={selectedItem} onchange={(event) => selectItem(event.currentTarget.value)}>
            <optgroup label="野菜">
              {#each catalog.items.filter((item) => item.group === "vegetable") as item (item.code)}
                <option value={item.code}>{item.label}</option>
              {/each}
            </optgroup>
            {#if catalog.items.some((item) => item.group === "fruit")}
              <optgroup label="果実・個別掲載範囲">
                {#each catalog.items.filter((item) => item.group === "fruit") as item (item.code)}
                  <option value={item.code}>{item.label}（上位産地掲載）</option>
                {/each}
              </optgroup>
            {/if}
            {#each catalog.pending_items as item (item.code)}
              <optgroup label="果実・データ確認中">
                <option value={item.code} disabled>{item.label}（{item.reason}）</option>
              </optgroup>
            {/each}
          </select>
        </label>
        {#if detail}
          <label>
            消費地域
            <select bind:value={selectedRegion}>
              {#each detail.regions as region (region.code)}
                <option value={region.code}>{region.label}</option>
              {/each}
            </select>
          </label>
        {/if}
      </div>

      {#if loadingDetail}
        <p role="status">選択した品目の詳細データを読み込んでいます。</p>
      {:else if errorMessage}
        <p role="alert">{errorMessage}</p>
      {:else if detail && current}
        <div class="detail-heading">
          <div>
            <p class="eyebrow">{detail.item.group === "fruit" ? "果実 · 上位産地の記述" : "野菜 · 都道府県別産地構成"}</p>
            <h3 id="detail-title">{detail.item.label}・{current.region_label}</h3>
          </div>
          <span class="year-tag">{detail.year}年</span>
        </div>
        {#if detail.item.group === "fruit"}
          <p class="caveat">{detail.item.scope_note}</p>
        {/if}

        <div class="month-select" role="group" aria-label="月を選択">
          {#each monthlyRows as row (row.month)}
            <button type="button" aria-pressed={selectedMonth === row.month} onclick={() => (selectedMonth = row.month)}>
              <span>{row.month}月</span>
              <strong>{detail.item.group === "fruit" ? percent(row.top_origin_share) : format(row.hhi, 2)}</strong>
            </button>
          {/each}
        </div>

        <dl class="metrics">
          <div><dt>公表卸売数量</dt><dd>{format(current.published_quantity_t, 0)} t</dd></div>
          <div><dt>{detail.item.group === "fruit" ? "掲載産地のカバー率" : "産地内訳カバー率"}</dt><dd>{format(current.origin_quantity_coverage_percent, 1)}%</dd></div>
          <div><dt>{detail.item.group === "fruit" ? "掲載内の首位産地" : "首位産地"}</dt><dd>{current.top_origin_label ?? "—"}（{percent(current.top_origin_share)}）</dd></div>
          <div><dt>HHI</dt><dd>{current.concentration_eligible === false ? "対象外" : format(current.hhi, 3)}</dd></div>
        </dl>

        {#if transition?.transition_eligible}
          <p class="transition-note">前月との構成変化 {format(transition.composition_change_index)} · 首位交代 {transition.primary_origin_switched ? "あり" : "なし"}</p>
        {:else if detail.item.group === "fruit" && selectedMonth > 1}
          <p class="note">月ごとに掲載産地が変わるため、産地構成の前月比較は行いません。</p>
        {:else if selectedMonth === 1}
          <p class="note">年内に比較できる前月はありません。</p>
        {/if}

        <div class="table-wrap">
          <table>
            <caption>{#if previous}{previous.month}月と{/if}{selectedMonth}月の産地別数量シェア</caption>
            <thead><tr><th scope="col">産地</th>{#if previous}<th scope="col">{previous.month}月</th>{/if}<th scope="col">{selectedMonth}月</th></tr></thead>
            <tbody>
              {#each originComparison as row (row.code)}
                <tr>
                  <th scope="row">{row.label}</th>
                  {#if previous}<td><meter min="0" max="1" value={row.oldShare}></meter> {percent(row.oldShare)}</td>{/if}
                  <td><meter min="0" max="1" value={row.currentShare}></meter> {percent(row.currentShare)} · {format(row.currentQuantity, 0)} t</td>
                </tr>
              {:else}
                <tr><td colspan="3">この月に正の数量として掲載された産地はありません。</td></tr>
              {/each}
            </tbody>
          </table>
        </div>
      {:else if detail}
        <p role="status">選択地域・月の数量または産地内訳が利用できません。</p>
      {/if}
    </section>
  {/if}
</section>

<style>
  .eda { display: grid; gap: 2rem; margin-block: 2rem; }
  .section-heading { margin-bottom: 1rem; }
  .section-heading h2, .section-heading h3 { margin: 0.25rem 0; }
  .section-heading p { max-width: 72ch; }
  .compact { margin-bottom: 0.75rem; }
  .overview, .detail { border: 1px solid #cbd5e1; border-radius: 0.75rem; padding: clamp(0.75rem, 3vw, 1.25rem); }
  .overview-list { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 1fr)); gap: 0.25rem 1rem; }
  .overview-row { display: grid; grid-template-columns: 7rem minmax(4rem, 1fr) 10rem; align-items: center; gap: 0.5rem; border: 1px solid transparent; border-radius: 0.35rem; background: transparent; color: inherit; padding: 0.3rem; text-align: left; font: inherit; cursor: pointer; }
  .overview-row:hover, .overview-row[aria-pressed="true"] { border-color: #64748b; background: #f1f5f9; }
  .overview-name, .overview-value { font-size: 0.82rem; }
  .overview-track { height: 0.7rem; background: #e2e8f0; border-radius: 999px; overflow: hidden; }
  .overview-bar { display: block; width: var(--value); height: 100%; background: #167d72; }
  .overview-value { font-variant-numeric: tabular-nums; text-align: right; }
  .heatmap-wrap, .table-wrap { overflow: auto; max-width: 100%; }
  .heatmap, .table-wrap table { width: 100%; border-collapse: collapse; font-variant-numeric: tabular-nums; }
  caption { padding: 0.5rem 0; font-weight: 650; text-align: left; }
  th, td { border-bottom: 1px solid #cbd5e1; padding: 0.35rem 0.5rem; white-space: nowrap; text-align: right; }
  th:first-child, td:first-child { text-align: left; }
  .heatmap td { background: color-mix(in srgb, #167d72 calc(var(--value) * 60%), white); }
  .heatmap td.missing { background: repeating-linear-gradient(135deg, #f1f5f9, #f1f5f9 4px, #cbd5e1 4px, #cbd5e1 5px); color: #334155; }
  .heatmap th button { border: 0; background: transparent; color: inherit; font: inherit; text-decoration: underline; cursor: pointer; }
  .note, .caveat { color: #475569; font-size: 0.9rem; }
  .caveat { padding: 0.75rem; border-left: 0.25rem solid #b45309; background: #fff7ed; color: #7c2d12; }
  .controls { display: flex; flex-wrap: wrap; gap: 1rem; margin-block: 1rem; }
  label { display: grid; gap: 0.25rem; font-weight: 600; }
  select { min-width: 15rem; max-width: 100%; padding: 0.45rem; font: inherit; color: inherit; }
  .detail-heading { display: flex; justify-content: space-between; align-items: start; gap: 1rem; }
  .detail-heading h3 { margin: 0; }
  .eyebrow { margin: 0; color: #475569; font-size: 0.8rem; }
  .year-tag { padding: 0.2rem 0.5rem; border: 1px solid #cbd5e1; border-radius: 999px; white-space: nowrap; }
  .month-select { display: grid; grid-template-columns: repeat(12, minmax(2.75rem, 1fr)); gap: 0.2rem; margin-block: 1rem; overflow-x: auto; }
  .month-select button { display: grid; gap: 0.3rem; border: 1px solid #cbd5e1; border-radius: 0.35rem; background: white; color: inherit; padding: 0.4rem 0.2rem; font: inherit; cursor: pointer; }
  .month-select button[aria-pressed="true"] { border-color: #0f766e; outline: 2px solid #0f766e; outline-offset: 1px; }
  .metrics { display: grid; grid-template-columns: repeat(auto-fit, minmax(10rem, 1fr)); gap: 0.75rem; margin-block: 1rem; }
  .metrics div { padding: 0.75rem; background: #f8fafc; border-radius: 0.5rem; }
  .metrics dt { color: #475569; font-size: 0.85rem; }
  .metrics dd { margin: 0.2rem 0 0; font-weight: 700; }
  .transition-note { padding: 0.5rem 0.75rem; background: #f0fdfa; }
  .table-wrap meter { width: clamp(2rem, 8vw, 5rem); vertical-align: middle; }
  @media (max-width: 38rem) {
    .overview-row { grid-template-columns: 5rem minmax(3rem, 1fr); }
    .overview-value { grid-column: 2; text-align: left; }
    .month-select { grid-template-columns: repeat(12, minmax(2.75rem, 1fr)); }
    th, td { padding-inline: 0.3rem; }
  }
</style>
