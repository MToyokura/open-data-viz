<script>
  import { onMount } from "svelte";
  import {
    fetchFreshProduceChapterAnalysis,
    fetchFreshProduceChapterCatalog,
    fetchFreshProduceChapterItem,
  } from "../freshProduceData.js";
  import { fetchFreshProduceChapter4History } from "../longitudinalData.js";
  import MonthlyOriginQuantityChart from "./MonthlyOriginQuantityChart.svelte";
  import OriginRegionSankey from "./OriginRegionSankey.svelte";

  /** @typedef {Awaited<ReturnType<typeof fetchFreshProduceChapterCatalog>>} ChapterCatalog */
  /** @typedef {Awaited<ReturnType<typeof fetchFreshProduceChapterItem>>} ChapterItemDetails */
  /** @typedef {Awaited<ReturnType<typeof fetchFreshProduceChapterAnalysis>>} ChapterAnalysis */
  /** @typedef {Awaited<ReturnType<typeof fetchFreshProduceChapter4History>>} Chapter4History */

  let catalog = $state.raw(/** @type {ChapterCatalog | null} */ (null));
  let analysis = $state.raw(/** @type {ChapterAnalysis | null} */ (null));
  let detail = $state.raw(/** @type {ChapterItemDetails | null} */ (null));
  let history = $state.raw(/** @type {Chapter4History | null} */ (null));
  let selectedItem = $state("");
  let selectedRegion = $state("");
  let overviewRegion = $state("");
  let selectedMonth = $state(1);
  let selectedYear = $state(2024);
  let threshold = $state(95);
  let loadingCatalog = $state(true);
  let loadingDetail = $state(false);
  let errorMessage = $state("");
  let historyError = $state("");
  /** @type {AbortController | undefined} */
  let requestController;

  const vegetables = $derived(
    catalog?.items
      .filter((item) => item.group === "vegetable")
      .sort((a, b) => a.code.localeCompare(b.code, "en", { numeric: true })) ?? [],
  );
  const parentRegions = $derived(catalog?.regions.filter((region) => !region.is_subset) ?? []);
  const availableYears = $derived(history?.manifest.years ?? [2024]);
  const availableDetailRegions = $derived(
    detail?.item.group === "vegetable" && selectedYear !== 2024
      ? detail.regions.filter((region) => !region.is_subset)
      : detail?.regions ?? [],
  );
  const overviewRows = $derived.by(() => {
    const rows = catalog?.item_region_summaries?.filter(
      (row) => row.region_code === overviewRegion && row.threshold === threshold,
    ) ?? [];
    const summary = catalog?.item_threshold_summaries ?? [];
    return [...vegetables].map((item) => ({
      ...item,
      region: rows.find((row) => row.item_code === item.code),
      threshold: summary.find((row) => row.item_code === item.code)?.thresholds?.[String(threshold)],
      eligibility: catalog?.eligibility?.find(
        (row) => row.item_code === item.code && row.region_code === overviewRegion,
      ),
    }));
  });
  const monthlyOverview = $derived(
    analysis?.monthly_cells?.filter((row) => row.region_code === overviewRegion) ?? [],
  );
  const transitionPoints = $derived(
    analysis?.transition_points?.filter(
      (row) => row.region_code === overviewRegion && row.threshold === threshold,
    ) ?? [],
  );
  const yearlyMonthly = $derived.by(() => {
    if (detail?.item.group !== "vegetable") return [];
    if (selectedYear === 2024) return detail.monthly_indicators;
    return history?.monthly.filter(
      (row) => row.year === selectedYear && row.item_code === selectedItem,
    ).map((row) => ({
      ...row,
      origin_quantity_coverage_percent: row.coverage_percent,
      origin_quantity_state_counts: row.origin_quantity_value_state_counts,
    })) ?? [];
  });
  const selectedMonthly = $derived(
    yearlyMonthly.filter((row) => row.region_code === selectedRegion).sort((a, b) => a.month - b.month),
  );
  const yearlyOriginShares = $derived.by(() => {
    if (detail?.item.group !== "vegetable") return [];
    if (selectedYear === 2024) return detail.origin_shares;
    return history?.originShares.filter(
      (row) => row.year === selectedYear && row.item_code === selectedItem,
    ) ?? [];
  });
  const parentRegionCodes = $derived(
    new Set(detail?.regions.filter((region) => !region.is_subset).map((region) => region.code) ?? []),
  );
  const monthlySankeyRows = $derived(
    detail?.item.group === "vegetable"
      ? yearlyOriginShares.filter(
          (row) => row.month === selectedMonth && parentRegionCodes.has(row.region_code),
        )
      : [],
  );
  const monthlySankeySummary = $derived.by(() => {
    const rows = yearlyMonthly.filter(
      (row) => row.month === selectedMonth && parentRegionCodes.has(row.region_code),
    ) ?? [];
    const published = rows.reduce(
      (sum, row) => sum + (row.published_quantity_t != null && row.published_quantity_t > 0 ? row.published_quantity_t : 0),
      0,
    );
    const origins = rows.reduce(
      (sum, row) => sum + (row.origin_quantity_sum_t != null && row.origin_quantity_sum_t > 0 ? row.origin_quantity_sum_t : 0),
      0,
    );
    return { published, origins, coverage: published > 0 ? (origins / published) * 100 : null };
  });
  const current = $derived(selectedMonthly.find((row) => row.month === selectedMonth));
  const previous = $derived(selectedMonthly.find((row) => row.month === selectedMonth - 1));
  const previousEligible = $derived(Boolean(previous &&
    previous.published_quantity_t != null && previous.published_quantity_t > 0 &&
    previous.origin_quantity_sum_t != null && previous.origin_quantity_sum_t > 0 &&
    previous.origin_quantity_coverage_percent != null && previous.origin_quantity_coverage_percent >= threshold));
  const currentOrigins = $derived(
    yearlyOriginShares
      .filter((row) => row.region_code === selectedRegion && row.month === selectedMonth)
      .sort((a, b) => b.quantity_t - a.quantity_t) ?? [],
  );
  const previousOrigins = $derived(
    previousEligible ? yearlyOriginShares.filter(
      (row) => row.region_code === selectedRegion && row.month === selectedMonth - 1,
    ) ?? [] : [],
  );
  const originComparison = $derived.by(() => {
    const oldMap = Object.fromEntries(previousOrigins.map((row) => [row.origin_code, row]));
    const currentMap = Object.fromEntries(currentOrigins.map((row) => [row.origin_code, row]));
    const all = [...previousOrigins, ...currentOrigins].reduce(
      (result, row) => {
        result[row.origin_code] = row;
        return result;
      },
      /** @type {Record<string, {origin_label: string}>} */ ({}),
    );
    return Object.entries(all).map(([code, origin]) => ({
      code,
      label: origin.origin_label,
      previous: oldMap[code]?.share ?? 0,
      current: currentMap[code]?.share ?? 0,
      quantity: currentMap[code]?.quantity_t ?? 0,
    })).sort((a, b) => Math.max(b.previous, b.current) - Math.max(a.previous, a.current));
  });
  const originTimeline = $derived.by(() => {
    if (!detail || detail.item.group === "fruit") return { origins: [], months: [] };
    /** @type {Record<string, number>} */
    const annualTotals = {};
    for (const row of yearlyOriginShares.filter((entry) => entry.region_code === selectedRegion)) {
      annualTotals[row.origin_code] = (annualTotals[row.origin_code] ?? 0) + row.quantity_t;
    }
    const topCodes = Object.entries(annualTotals).sort((a, b) => b[1] - a[1]).slice(0, 5).map(([code]) => code);
    const labels = /** @type {Record<string, string>} */ (Object.fromEntries(yearlyOriginShares.map((row) => [row.origin_code, row.origin_label])));
    const origins = [...topCodes.map((code) => ({ code, label: labels[code] ?? code })), { code: "__other__", label: "その他" }];
    const months = selectedMonthly.map((row) => {
      const eligible = row.published_quantity_t != null && row.published_quantity_t > 0 &&
        row.origin_quantity_sum_t != null && row.origin_quantity_sum_t > 0 &&
        row.origin_quantity_coverage_percent != null && row.origin_quantity_coverage_percent >= threshold;
      const rows = yearlyOriginShares.filter((entry) => entry.region_code === selectedRegion && entry.month === row.month);
      const segments = origins.map((origin) => ({
        ...origin,
        quantity: origin.code === "__other__"
          ? rows.filter((entry) => !topCodes.includes(entry.origin_code)).reduce((sum, entry) => sum + entry.quantity_t, 0)
          : (rows.find((entry) => entry.origin_code === origin.code)?.quantity_t ?? 0),
      }));
      return {
        month: row.month,
        eligible,
        total: segments.reduce((sum, segment) => sum + segment.quantity, 0),
        coverage: row.origin_quantity_coverage_percent,
        segments,
      };
    });
    return {
      origins,
      months,
    };
  });
  const currentHhi = $derived.by(() => {
    if (!current || !currentEligible) return null;
    const total = currentOrigins.reduce((sum, row) => sum + row.share * row.share, 0);
    return total;
  });
  const currentEligible = $derived(
    Boolean(current && current.published_quantity_t != null && current.published_quantity_t > 0 &&
      current.origin_quantity_sum_t != null && current.origin_quantity_sum_t > 0 &&
      current.origin_quantity_coverage_percent != null && current.origin_quantity_coverage_percent >= threshold),
  );
  const currentUnavailableReason = $derived.by(() => {
    if (!current || current.published_quantity_t == null || current.published_quantity_t <= 0) return "公表数量が正の数値ではない";
    if (current.origin_quantity_sum_t == null || current.origin_quantity_sum_t <= 0) return "正の産地表示数量がない";
    if (current.origin_quantity_coverage_percent == null) return "産地内訳カバー率がない";
    if (current.origin_quantity_coverage_percent < threshold) return "産地内訳カバー率が選択基準を下回る";
    return "適格である";
  });
  const currentTransition = $derived.by(() => {
    if (!currentEligible || !previousEligible) return null;
    const oldMap = /** @type {Record<string, number>} */ (Object.fromEntries(previousOrigins.map((row) => [row.origin_code, row.share])));
    const newMap = /** @type {Record<string, number>} */ (Object.fromEntries(currentOrigins.map((row) => [row.origin_code, row.share])));
    const origins = new Set([...Object.keys(oldMap), ...Object.keys(newMap)]);
    const change = 0.5 * [...origins].reduce(
      (sum, code) => sum + Math.abs((oldMap[code] ?? 0) - (newMap[code] ?? 0)), 0,
    );
    const oldTop = previousOrigins.reduce((best, row) => !best || row.quantity_t > best.quantity_t ? row : best,
      /** @type {ChapterItemDetails["origin_shares"][number] | null} */ (null));
    const newTop = currentOrigins.reduce((best, row) => !best || row.quantity_t > best.quantity_t ? row : best,
      /** @type {ChapterItemDetails["origin_shares"][number] | null} */ (null));
    return { change, switched: oldTop?.origin_code !== newTop?.origin_code };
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
    try {
      const [loadedCatalog, loadedAnalysis] = await Promise.all([
        fetchFreshProduceChapterCatalog(signal),
        fetchFreshProduceChapterAnalysis(signal),
      ]);
      catalog = loadedCatalog;
      analysis = loadedAnalysis;
      overviewRegion = loadedCatalog.regions.find((region) => !region.is_subset)?.code ?? "";
      try {
        history = await fetchFreshProduceChapter4History(signal);
      } catch (error) {
        if (signal.aborted) return;
        historyError = error instanceof Error ? error.message : "年度別データを読み込めなかった。";
      }
      const first = loadedCatalog.items
        .filter((item) => item.group === "vegetable")
        .sort((a, b) => a.code.localeCompare(b.code, "en", { numeric: true }))[0];
      if (first) await selectItem(first.code);
    } catch (error) {
      if (!signal.aborted) errorMessage = error instanceof Error ? error.message : "分析データを読み込めなかった。";
    } finally {
      if (!signal.aborted) loadingCatalog = false;
    }
  }

  /** @param {string} code @param {string | null} [regionCode] */
  async function selectItem(code, regionCode = null) {
    if (!catalog || !code) return;
    if (code === selectedItem && detail) {
      if (regionCode && detail.regions.some((region) => region.code === regionCode)) selectedRegion = regionCode;
      return;
    }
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
      if (loaded.item.group === "fruit") selectedYear = 2024;
      selectedRegion = regionCode && loaded.regions.some((region) => region.code === regionCode)
        ? regionCode
        : loaded.regions[0]?.code ?? "";
    } catch (error) {
      if (!controller.signal.aborted && selectedItem === code) {
        errorMessage = error instanceof Error ? error.message : "品目の詳細を読み込めなかった。";
      }
    } finally {
      if (selectedItem === code && !controller.signal.aborted) loadingDetail = false;
    }
  }

  /** @param {number} year */
  function selectYear(year) {
    selectedYear = availableYears.includes(year) ? year : 2024;
    const regions = selectedYear === 2024
      ? detail?.regions ?? []
      : detail?.regions.filter((region) => !region.is_subset) ?? [];
    if (!regions.some((region) => region.code === selectedRegion)) {
      selectedRegion = regions[0]?.code ?? "";
    }
  }

  /** @param {number | null | undefined} value @param {number} [digits] */
  function format(value, digits = 3) {
    return value == null || !Number.isFinite(Number(value)) ? "—" :
      Number(value).toLocaleString("ja-JP", { maximumFractionDigits: digits });
  }
  /** @param {number | null | undefined} value */
  function percent(value) {
    return value == null || !Number.isFinite(Number(value)) ? "—" :
      (Number(value) * 100).toLocaleString("ja-JP", { maximumFractionDigits: 1 }) + "%";
  }
  /** @param {number | null | undefined} value */
  function coveragePercent(value) {
    return value == null || !Number.isFinite(Number(value)) ? "—" :
      Number(value).toLocaleString("ja-JP", { maximumFractionDigits: 1 }) + "%";
  }
  /** @param {string} value */
  function stateLabel(value) {
    return ({
      reported: "数値報告",
      below_display_unit: "表示単位未満（0）",
      no_fact: "事実なし（-）",
      unknown_or_uncollected: "不詳・調査なし（…）",
    })[value] ?? value;
  }
  /** @param {ChapterItemDetails["monthly_indicators"][number] | undefined} row */
  function coverage(row) {
    return row?.origin_quantity_coverage_percent == null ? null : row.origin_quantity_coverage_percent;
  }
  /** @param {string} itemCode @param {string} regionCode */
  function eligibilityCell(itemCode, regionCode) {
    return catalog?.eligibility.find((row) => row.item_code === itemCode && row.region_code === regionCode);
  }
  /** @param {string} itemCode @param {number} month */
  function monthlyCell(itemCode, month) {
    return monthlyOverview.find((row) => row.item_code === itemCode && row.month === month);
  }
  /** @param {number} value */
  function scatterX(value) { return 44 + Math.max(0, Math.min(1, value)) * 470; }
  /** @param {boolean} switched */
  function scatterY(switched) { return switched ? 72 : 145; }
</script>

<section class="eda" aria-labelledby="eda-title">
  <div class="section-heading">
    <p class="eyebrow">全品目の探索</p>
    <h2 id="eda-title">全体分布から品目別の産地構成へ</h2>
    <p>2024年の野菜50品目を等しい尺度で比較し、地域・カバー率基準を選んで詳細を確認する。果実は掲載産地の範囲が異なるため別枠とする。</p>
  </div>

  {#if loadingCatalog}
    <p role="status">50品目の分析データを読み込み中。</p>
  {:else if errorMessage && !catalog}
    <p role="alert">{errorMessage}</p>
  {:else if catalog}
    <section class="detail" aria-labelledby="detail-title">
      <div class="controls">
        <label>品目
          <select value={selectedItem} onchange={(event) => selectItem(event.currentTarget.value)}>
            <optgroup label="野菜">{#each vegetables as item (item.code)}<option value={item.code}>{item.label}</option>{/each}</optgroup>
            {#if catalog.items.some((item) => item.group === "fruit")}
              <optgroup label="果実・個別掲載範囲">
                {#each catalog.items.filter((item) => item.group === "fruit") as item (item.code)}
                  <option value={item.code}>{item.label}（上位産地掲載）</option>
                {/each}
              </optgroup>
            {/if}
            {#each catalog.pending_items as item (item.code)}
              <optgroup label="果実・確認中"><option value={item.code} disabled>{item.label}（{item.reason}）</option></optgroup>
            {/each}
          </select>
        </label>
        {#if detail}
          <label>消費地域<select bind:value={selectedRegion}>
            {#each availableDetailRegions as region (region.code)}<option value={region.code}>{region.label}</option>{/each}
          </select></label>
        {/if}
        {#if detail?.item.group === "vegetable"}
          <label>表示年<select value={selectedYear} onchange={(event) => selectYear(Number(event.currentTarget.value))}>
            {#each availableYears as year (year)}<option value={year}>{year}年{year === 2021 ? "（調査対象変更前）" : ""}</option>{/each}
          </select></label>
        {/if}
      </div>
      {#if historyError}<p class="note" role="status">年度別データの読み込みに失敗したため、2024年のみ表示可能。{historyError}</p>{/if}
      {#if loadingDetail}<p role="status">品目詳細を読み込み中。</p>
      {:else if errorMessage}<p role="alert">{errorMessage}</p>
      {:else if detail && current}
        <div class="detail-heading">
          <div><p class="eyebrow">{detail.item.group === "fruit" ? "果実・上位産地の記述" : "野菜・都道府県別産地構成"}</p>
            <h3 id="detail-title">{detail.item.label}・{current.region_label}</h3></div>
          <span class="year-tag">{selectedYear}年{selectedYear === 2021 ? " · 調査対象変更前" : ""}</span>
        </div>
        {#if detail.item.group === "vegetable" && selectedYear === 2021}
          <p class="caveat">2021年は調査対象範囲が異なるため、2022〜2024年の比較区間とは分けて表示する。</p>
        {/if}
        {#if detail.item.group === "fruit"}<p class="caveat">{detail.item.scope_note}</p>{/if}
        <p class="note">適格基準は数量カバー率{threshold}%以上。シェア分母は表示された正の産地数量合計である。</p>
        {#if detail.item.group === "vegetable"}
          <div class="origin-timeline">
            <h4>月別産地別数量</h4>
            <p class="note">単位は t。上位5産地は{selectedYear}年の選択地域における年間数量で選び、残りは「その他」に集約する。棒は選択基準を満たした月の数量を示す。適格外の月は数量を表示しない。</p>
            <MonthlyOriginQuantityChart
              months={originTimeline.months}
              onmonthselect={(month) => selectedMonth = month}
            />
          </div>
          <fieldset class="month-picker">
            <legend>表示する月</legend>
            <div class="month-options">
              {#each catalog.months as month (month.month)}
                <button type="button" aria-pressed={selectedMonth === month.month} class={{ active: selectedMonth === month.month }} onclick={() => selectedMonth = month.month}>{month.month}月</button>
              {/each}
            </div>
          </fieldset>
          <div class="origin-region-flow">
            <h4>産地から消費地域への数量（{selectedMonth}月）</h4>
            <p class="note">選択月の9親消費地域をまとめた数量フローである。北海道に正の数量がある場合は北海道と数量上位7産地、ない場合は数量上位8産地を個別表示し、残りは集約する。線幅はシェアではなく報告数量を表す。</p>
            <OriginRegionSankey rows={monthlySankeyRows} itemLabel={detail.item.label} month={selectedMonth} summary={monthlySankeySummary} />
          </div>
        {/if}
        <dl class="metrics">
          <div><dt>公表卸売数量</dt><dd>{format(current.published_quantity_t, 0)} t</dd></div>
          <div><dt>産地表示数量合計</dt><dd>{format(current.origin_quantity_sum_t, 0)} t</dd></div>
          <div><dt>数量カバー率</dt><dd>{coveragePercent(coverage(current))}</dd></div>
          <div><dt>HHI</dt><dd>{detail.item.group === "fruit" ? "対象外" : currentEligible ? format(currentHhi) : "適格外"}</dd></div>
          <div><dt>首位産地・シェア</dt><dd>{current.top_origin_label ?? "—"}（{percent(current.top_origin_share)}）</dd></div>
        </dl>
        {#if detail.item.group === "vegetable" && !currentEligible}
          <p class="caveat">この月は選択した基準を満たさない。理由：{currentUnavailableReason}。シェア・HHIは比較対象に含めない。</p>
        {/if}
        {#if detail.item.group === "vegetable"}
          <details class="state-details"><summary>選択月の数量状態と件数</summary>
            <ul>{#each Object.entries(current.origin_quantity_state_counts ?? {}) as entry (entry[0])}<li>{stateLabel(entry[0])}：{entry[1]}件</li>{/each}</ul>
          </details>
        {/if}
        {#if detail.item.group === "vegetable" && selectedMonth > 1}
          {#if currentTransition}<p class="transition-note">前月との差：構成変化 {format(currentTransition.change)} · 首位交代 {currentTransition.switched ? "あり" : "なし"}</p>
          {:else}<p class="note">前月または当月が適格基準を満たさないため、構成変化と首位交代は表示しない。</p>{/if}
        {:else if selectedMonth === 1}<p class="note">1月は前年12月と接続せず、年内比較の対象外である。</p>{/if}
        <div class="table-wrap"><table>
          <caption>{#if previousEligible}{selectedMonth - 1}月と{/if}{selectedMonth}月の産地別数量・シェア</caption>
          <thead><tr><th scope="col">産地</th>{#if previousEligible}<th scope="col">{selectedMonth - 1}月シェア</th>{/if}<th scope="col">{selectedMonth}月数量</th><th scope="col">{selectedMonth}月シェア</th></tr></thead>
          <tbody>{#each originComparison as row (row.code)}<tr><th scope="row">{row.label}</th>{#if previousEligible}<td>{percent(row.previous)}</td>{/if}<td>{format(row.quantity, 0)} t</td><td>{percent(row.current)}</td></tr>
          {:else}<tr><td colspan="4">正の数量として掲載された産地はない。</td></tr>{/each}</tbody>
        </table></div>
        <p class="note">この一覧には選択月・前月に正の報告数量がある産地を掲載する。特殊値を数量ゼロとは推測しない。</p>
      {:else if detail}<p role="status">選択地域・月のデータは利用できない。</p>{/if}
    </section>

    <section class="overview" aria-labelledby="overview-title">
      <h3 id="overview-title">適格性と全品目分布</h3>
      <p>単位は品目×親消費地域×月である。HHIとシェアは正の報告数量の構成から計算し、適格外・未観測をゼロとして扱わない。</p>
      <div class="controls">
        <label>消費地域
          <select bind:value={overviewRegion}>
            {#each parentRegions as region (region.code)}<option value={region.code}>{region.label}</option>{/each}
          </select>
        </label>
        <label>産地内訳カバー率基準
          <select bind:value={threshold}>
            <option value={90}>90%</option><option value={95}>95%（主基準）</option><option value={99}>99%</option>
          </select>
        </label>
      </div>
      <p class="note">対象年：2024年 · 親消費地域：9区分 · カバー率＝正の産地表示数量÷公表卸売数量。2024年単年の月差を反復する季節性とは解釈しない。</p>

      <div class="table-wrap">
        <table class="heatmap">
          <caption>品目×親消費地域の適格月数（選択した基準、0〜12）</caption>
          <thead><tr><th scope="col">品目</th>
            {#each parentRegions as region (region.code)}<th scope="col">{region.label}</th>{/each}
          </tr></thead>
          <tbody>
            {#each vegetables as item (item.code)}
              <tr><th scope="row"><button type="button" onclick={() => selectItem(item.code)}>{item.label}</button></th>
                {#each parentRegions as region (region.code)}
                  {@const cell = eligibilityCell(item.code, region.code)}
                  {@const count = cell?.thresholds?.[String(threshold)]?.eligible_month_count ?? 0}
                  <td class={{ missing: count === 0 }} style:--value={count / 12}
                    aria-label={item.label + "・" + region.label + "：適格月" + count + "/12、カバー率中央値" + format(cell?.median_coverage_percent, 1) + "%"}
                    title={item.label + "・" + region.label + "：適格月" + count + "/12、カバー率中央値" + format(cell?.median_coverage_percent, 1) + "%"}>
                    {count}
                  </td>
                {/each}
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      <p class="note">色が濃いほど適格月数が多く、0件は指標が適格な月がないことを表す。セルの説明にはカバー率中央値を含む。</p>

      <div class="table-wrap">
        <table class="heatmap">
          <caption>{overviewRegion}・品目×月のHHI（{threshold}%基準）</caption>
          <thead><tr><th scope="col">品目</th>
            {#each catalog.months as month (month.month)}<th scope="col">{month.month}月</th>{/each}
          </tr></thead>
          <tbody>
            {#each overviewRows as item (item.code)}
              <tr><th scope="row"><button type="button" onclick={() => selectItem(item.code)}>{item.label}</button></th>
                {#each catalog.months as month (month.month)}
                  {@const cell = monthlyCell(item.code, month.month)}
                  {@const value = cell?.thresholds?.[String(threshold)]?.hhi}
                  <td class={{ missing: value == null }} style:--value={value ?? 0}
                    aria-label={item.label + " " + month.month + "月、HHI " + format(value) + "、カバー率" + format(cell?.coverage_percent, 1) + "%"}>
                    {format(value, 2)}
                  </td>
                {/each}
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      <p class="note">空欄は未観測または選択基準未達である。産地表示数量合計・公表数量・適格理由は下の詳細表示で確認できる。</p>

      <div class="table-wrap">
        <table class="summary-table">
          <caption>全品目一覧：親消費地域9区分・品目等重み・{threshold}%基準</caption>
          <thead><tr><th scope="col">品目</th><th scope="col">適格地域数</th><th scope="col">適格月行数</th><th scope="col">HHI中央値［四分位範囲］</th>
            <th scope="col">年内首位交代数</th><th scope="col">平均構成変化</th><th scope="col">カバー率中央値</th>
          </tr></thead>
          <tbody>{#each overviewRows as item (item.code)}
            {@const all = item.threshold}
            {@const eligibleRegionCount = catalog.item_region_summaries.filter((row) => row.item_code === item.code && row.threshold === threshold && row.eligible_month_count > 0).length}
            <tr><th scope="row"><button type="button" onclick={() => selectItem(item.code)}>{item.label}</button></th>
              <td>{eligibleRegionCount}/9</td>
              <td>{all?.eligible_month_count ?? 0}/108</td>
              <td>{format(all?.hhi?.median)} [{format(all?.hhi?.q1)}, {format(all?.hhi?.q3)}]</td>
              <td>{all?.primary_origin_switch_count ?? 0}</td>
              <td>{format(all?.composition_change?.mean)}</td>
              <td>{coveragePercent(all?.coverage_percent?.median)}</td>
            </tr>
          {/each}</tbody>
        </table>
      </div>

      <div class="scatter-section">
        <h4>構成変化と首位交代</h4>
        <p>各点は{overviewRegion}の品目・年内隣接月である。横軸は全変動距離、色と高さは首位交代の有無を表す。</p>
        <div class="scatter-wrap">
          <svg viewBox="0 0 540 230" role="img" aria-labelledby="scatter-title scatter-desc">
            <title id="scatter-title">構成変化と首位交代の散布図</title>
            <desc id="scatter-desc">{threshold}%基準で適格な{transitionPoints.length}遷移。青緑色は首位交代あり、灰色は交代なし。</desc>
            <line x1="44" y1="188" x2="514" y2="188" class="axis"/>
            <line x1="44" y1="28" x2="44" y2="188" class="axis"/>
            <text x="250" y="220" class="axis-label">構成変化（0〜1）</text>
            <text x="48" y="68" class="axis-label">交代あり</text>
            <text x="48" y="141" class="axis-label">交代なし</text>
            {#each transitionPoints as point (point.item_code + "-" + point.to_month)}
              <circle cx={scatterX(point.change)} cy={scatterY(point.switched)} r="2.5"
                class={{ switched: point.switched, selected: point.item_code === selectedItem }}>
                <title>{point.item_label}・{point.to_month - 1}→{point.to_month}月：構成変化{format(point.change)}、首位交代{point.switched ? "あり" : "なし"}</title>
              </circle>
            {/each}
          </svg>
        </div>
        <p class="note">散布図は探索用である。適格件数・四分位範囲は一覧表で確認できる。数量・価格との因果関係は示さない。</p>
      </div>

      <div class="threshold-summary">
        <h4>90%・95%・99%の感度</h4>
        <div class="table-wrap"><table>
          <thead><tr><th scope="col">基準</th><th scope="col">適格月</th><th scope="col">適格遷移</th><th scope="col">首位交代</th><th scope="col">品目別中央値HHIの中央値</th></tr></thead>
          <tbody>{#each catalog.threshold_sensitivity as row (row.threshold_percent)}
            <tr><th scope="row">{row.threshold_percent}%</th><td>{row.eligible_month_rows}/{row.total_month_rows}</td>
              <td>{row.eligible_transition_rows}</td><td>{row.switch_count}</td>
              <td>{format(row.equal_item_median_hhi.median)}</td></tr>
          {/each}</tbody>
        </table></div>
      </div>

      <div class="selected-cases">
        <h4>全体分布から選んだ個別事例</h4>
        <p>閾値感度と適格観測数を確認して選んだ探索的な候補である。</p>
        <ul>{#each catalog.selected_cases as item (item.item_code)}
          <li><button type="button" onclick={() => selectItem(item.item_code, item.region_code ?? null)}>{item.item_label}{item.region_label ? "・" + item.region_label : ""}</button> — {item.selection_reason}</li>
        {/each}</ul>
      </div>
    </section>

  {/if}
</section>

<style>
  .eda { display: grid; gap: 1.5rem; margin-block: 2rem; }
  .section-heading { margin-bottom: 1rem; }
  .section-heading h2 { margin: .25rem 0; }
  .section-heading p, .overview > p, .scatter-section > p { max-width: 78ch; }
  .overview, .detail { border: 1px solid #cbd5e1; border-radius: .75rem; padding: clamp(.75rem, 3vw, 1.25rem); }
  .overview h3, .overview h4, .detail h3 { margin-block: .25rem .6rem; }
  .controls { display: flex; flex-wrap: wrap; gap: 1rem; margin-block: 1rem; }
  .month-picker { min-width: 0; margin: 1rem 0; padding: .75rem; border: 1px solid #cbd5e1; border-radius: .5rem; }
  .month-picker legend { padding-inline: .25rem; font-weight: 650; }
  .month-options { display: grid; grid-template-columns: repeat(6, minmax(3rem, 1fr)); gap: .4rem; }
  .month-options button { padding: .45rem .35rem; border: 1px solid #94a3b8; border-radius: .35rem; background: white; color: inherit; font: inherit; cursor: pointer; }
  .month-options button.active { border-color: #176b5b; background: #176b5b; color: white; }
  .month-options button:focus-visible { outline: 3px solid #f59e0b; outline-offset: 2px; }
  label { display: grid; gap: .25rem; font-weight: 600; }
  select { min-width: 14rem; max-width: 100%; padding: .45rem; font: inherit; color: inherit; }
  @media (max-width: 32rem) { .month-options { grid-template-columns: repeat(4, minmax(3rem, 1fr)); } }
  .table-wrap { overflow: auto; max-width: 100%; margin-block: 1rem; }
  table { width: 100%; border-collapse: collapse; font-variant-numeric: tabular-nums; }
  caption { padding: .5rem 0; font-weight: 650; text-align: left; }
  th, td { border-bottom: 1px solid #cbd5e1; padding: .35rem .5rem; white-space: nowrap; text-align: right; }
  th:first-child, td:first-child { text-align: left; }
  .heatmap td { background: color-mix(in srgb, #167d72 calc(var(--value) * 60%), white); }
  .heatmap td.missing { background: repeating-linear-gradient(135deg, #f1f5f9, #f1f5f9 4px, #cbd5e1 4px, #cbd5e1 5px); color: #334155; }
  th button, .selected-cases button { border: 0; background: transparent; color: inherit; font: inherit; text-decoration: underline; cursor: pointer; }
  .note, .caveat { color: #475569; font-size: .9rem; }
  .caveat { padding: .75rem; border-left: .25rem solid #b45309; background: #fff7ed; color: #7c2d12; }
  .scatter-section, .threshold-summary, .selected-cases { margin-block: 1.5rem; }
  .scatter-wrap { overflow-x: auto; }
  .scatter-wrap svg { display: block; width: min(100%, 34rem); min-width: 24rem; height: auto; }
  .axis { stroke: #64748b; stroke-width: 1; }
  .axis-label { fill: #334155; font-size: 12px; }
  circle { fill: #94a3b8; opacity: .5; }
  circle.switched { fill: #0f766e; }
  circle.selected { stroke: #111827; stroke-width: 1.5; opacity: 1; }
  .detail-heading { display: flex; justify-content: space-between; align-items: start; gap: 1rem; }
  .detail-heading h3 { margin: 0; }
  .eyebrow { margin: 0; color: #475569; font-size: .8rem; }
  .year-tag { padding: .2rem .5rem; border: 1px solid #cbd5e1; border-radius: 999px; white-space: nowrap; }
  .metrics { display: grid; grid-template-columns: repeat(auto-fit, minmax(10rem, 1fr)); gap: .75rem; margin-block: 1rem; }
  .metrics div { padding: .75rem; background: #f8fafc; border-radius: .5rem; }
  .metrics dt { color: #475569; font-size: .85rem; }
  .metrics dd { margin: .2rem 0 0; font-weight: 700; }
  .transition-note { padding: .5rem .75rem; background: #f0fdfa; }
  .origin-timeline { margin-block: 1.5rem; }
  .origin-timeline h4 { margin-block: .5rem; }
  .state-details { margin-block: 1rem; }
  @media (max-width: 38rem) { th, td { padding-inline: .3rem; } }
</style>
