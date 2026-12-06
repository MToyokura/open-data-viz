<script>
  import { onMount } from "svelte";
  import LoadState from "#lib/LoadState.svelte";
  import { VITE_ROOT_PATH } from "#lib/paths.js";
  import { fetchFreshProduceLongitudinal } from "../longitudinalData.js";
  /** @typedef {Awaited<ReturnType<typeof fetchFreshProduceLongitudinal>>} LongitudinalData */

  const items = [
    { code: "veg-01", label: "だいこん" }, { code: "veg-03", label: "にんじん" },
    { code: "veg-07", label: "はくさい" }, { code: "veg-12", label: "キャベツ" },
    { code: "veg-23", label: "ブロッコリー" }, { code: "veg-24", label: "レタス" },
  ];
  const regions = [
    { code: "1001", label: "北海道" }, { code: "1002", label: "東北" },
    { code: "1004", label: "関東" }, { code: "1006", label: "北陸" },
    { code: "1007", label: "東海" }, { code: "1008", label: "近畿" },
    { code: "1009", label: "中国" }, { code: "1010", label: "四国" },
    { code: "1011", label: "九州" },
  ];
  const years = [2021, 2022, 2023, 2024];
  let data = $state.raw(/** @type {LongitudinalData | null} */ (null));
  let loading = $state(true);
  let error = $state("");
  let itemCode = $state("veg-01");
  let regionCode = $state("1001");
  let year = $state(2024);
  let month = $state(2);

  const selectedItem = $derived(items.find((row) => row.code === itemCode));
  const selectedRegion = $derived(regions.find((row) => row.code === regionCode));
  const chartSeries = $derived(years.map((targetYear) => {
    const rows = (data?.monthly ?? []).filter((row) => row.year === targetYear && row.item_code === itemCode && row.region_code === regionCode).sort((a, b) => a.month - b.month);
    const points = rows.flatMap((row) => row.hhi === null ? [] : [`${42 + (row.month - 1) * (640 / 11)},${208 - row.hhi * 160}`]);
    return { year: targetYear, rows, path: points.length ? `M ${points.join(" L ")}` : "" };
  }));
  const current = $derived(data?.monthly.find((row) => row.year === year && row.item_code === itemCode && row.region_code === regionCode && row.month === month));
  const yearMonth = $derived(data?.comparisons.filter((row) => row.item_code === itemCode && row.region_code === regionCode && row.month === month) ?? []);
  const months = $derived(data?.monthly.filter((row) => row.year === year && row.item_code === itemCode && row.region_code === regionCode).sort((a, b) => a.month - b.month) ?? []);
  const annualRows = $derived(data?.annual.filter((row) => row.item_code === itemCode && row.region_code === regionCode) ?? []);
  const transitions = $derived(data?.transitions.filter((row) => row.year === year && row.item_code === itemCode && row.region_code === regionCode).sort((a, b) => a.to_month - b.to_month) ?? []);
  const seasonalRows = $derived(data?.seasonal.filter((row) => row.item_code === itemCode && row.region_code === regionCode && row.target_year === year && row.to_month === month) ?? []);
  const networkRows = $derived((data?.network ?? []).filter((row) => row.year === year && row.item_code === itemCode).sort((a, b) => b.quantity_t_all_primary_regions - a.quantity_t_all_primary_regions).slice(0, 8));
  const phase6Transitions = $derived((data?.phase6Transitions ?? []).filter((row) => row.year === year && row.item_code === itemCode && row.region_code === regionCode).sort((a, b) => a.to_month - b.to_month));
  const phase6Decomposition = $derived(data?.phase6Decompositions.find((row) => row.year === year && row.item_code === itemCode && row.region_code === regionCode && row.to_month === month));
  const phase6SwitchRows = $derived(data?.phase6Manifest.switch_comparison_overall ?? []);
  const phase6PanelModels = $derived(data?.phase6Manifest.panel_models.filter((model) => model.predictors.length === 2) ?? []);
  const phase6PriceRelation = $derived(data?.phase6Manifest.composition_change_relationships.find((row) => row.y === "absolute_public_price_change_percent"));
  const phase6QuantityRelation = $derived(data?.phase6Manifest.composition_change_relationships.find((row) => row.y === "absolute_public_quantity_change_percent"));
  const phase6PlotRows = $derived((data?.phase6Monthly ?? []).filter((row) => row.year === year && row.item_code === itemCode && row.region_code === regionCode).sort((a, b) => a.month - b.month));
  const pricePlot = $derived.by(() => {
    const valid = phase6PlotRows.filter((row) => row.published_price_yen_per_kg != null);
    const values = valid.flatMap((row) => row.published_price_yen_per_kg == null ? [] : [row.published_price_yen_per_kg]);
    const min = values.length ? Math.min(...values) : 0;
    const max = values.length ? Math.max(...values) : 0;
    const path = valid.map((row, index) => `${index ? "L" : "M"} ${42 + (row.month - 1) * (640 / 11)},${max === min ? 128 : 208 - (((row.published_price_yen_per_kg ?? min) - min) / (max - min)) * 160}`).join(" ");
    return { path, min, max };
  });
  const quantityPlot = $derived.by(() => {
    const valid = phase6PlotRows.filter((row) => row.published_quantity_t != null);
    const values = valid.flatMap((row) => row.published_quantity_t == null ? [] : [row.published_quantity_t]);
    const min = values.length ? Math.min(...values) : 0;
    const max = values.length ? Math.max(...values) : 0;
    const path = valid.map((row, index) => `${index ? "L" : "M"} ${42 + (row.month - 1) * (640 / 11)},${max === min ? 128 : 208 - (((row.published_quantity_t ?? min) - min) / (max - min)) * 160}`).join(" ");
    return { path, min, max };
  });

  /** @param {number|null|undefined} value @param {number} [digits] */
  const number = (value, digits = 1) => value == null || !Number.isFinite(Number(value)) ? "—" : Number(value).toLocaleString("ja-JP", { maximumFractionDigits: digits });
  /** @param {number|null|undefined} value */
  const percent = (value) => value == null || !Number.isFinite(Number(value)) ? "—" : `${number(Number(value) * 100, 1)}%`;

  /** @param {AbortSignal} [signal] */
  async function load(signal) {
    loading = true;
    error = "";
    try {
      data = await fetchFreshProduceLongitudinal(signal);
    } catch (cause) {
      if (!(cause instanceof DOMException && cause.name === "AbortError")) error = cause instanceof Error ? cause.message : String(cause);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    const controller = new AbortController();
    void load(controller.signal);
    return () => controller.abort();
  });
</script>

<svelte:head>
  <title>青果物の産地リレー・年度比較 | Open Data Viz</title>
  <meta name="description" content="野菜6品目について2021年と2022〜2024年を分け、産地構成の年度比較と月次変化を表示します。" />
</svelte:head>

<main class="page" lang="ja">
  <a class="back" href={`${VITE_ROOT_PATH}/featured`}>← 2024年の産地リレーへ</a>
  <header>
    <p class="eyebrow">青果物産地リレー研究 · Phase 5–6</p>
    <h1>供給構造と年度変化</h1>
    <p class="intro">品目・消費地域・月を選び、月次の産地構成と年度間の違いを確認します。2021年は調査対象が異なるため独立した区間として表示し、季節基準と年度比較には2022〜2024年を使います。</p>
  </header>

  {#if loading}
    <LoadState state="loading" message="年度比較データを読み込んでいます。" />
  {:else if error}
    <LoadState state="error" message={`年度比較データを読み込めませんでした: ${error}`} onretry={() => load()} />
  {:else if data}
    <section class="panel controls" aria-label="表示条件">
      <label>品目<select bind:value={itemCode}>{#each items as option (option.code)}<option value={option.code}>{option.label}</option>{/each}</select></label>
      <label>消費地域<select bind:value={regionCode}>{#each regions as option (option.code)}<option value={option.code}>{option.label}</option>{/each}</select></label>
      <label>表示年<select bind:value={year}>{#each years as value (value)}<option value={value}>{value}年{value === 2021 ? "（別区間）" : ""}</option>{/each}</select></label>
      <label>月<select bind:value={month}>{#each Array.from({ length: 12 }, (_, i) => i + 1) as value (value)}<option value={value}>{value}月</option>{/each}</select></label>
    </section>

    <section class="panel" aria-labelledby="summary-title">
      <div class="section-title"><div><p class="eyebrow">{selectedItem?.label} · {selectedRegion?.label} · {year}年{month}月</p><h2 id="summary-title">月次の供給構造</h2></div><span class={['regime', { separate: year === 2021 }]}>{year === 2021 ? "2021年・別区間" : "2022〜2024年・比較区間"}</span></div>
      <div class="metrics">
        <div><span>公表数量</span><strong>{number(current?.published_quantity_t)} t</strong></div>
        <div><span>産地表示数量合計</span><strong>{number(current?.origin_quantity_sum_t)} t</strong></div>
        <div><span>カバー率</span><strong>{number(current?.coverage_percent, 2)}%</strong></div>
        <div><span>HHI</span><strong>{number(current?.hhi, 4)}</strong></div>
        <div><span>最大産地</span><strong>{current?.top_origin_label ?? "—"}</strong></div>
        <div><span>最大産地シェア</span><strong>{percent(current?.top_origin_share)}</strong></div>
        <div><span>同じ地方区分の産地シェア</span><strong>{current?.eligible ? percent(current.same_consumer_area_origin_share) : "適格外"}</strong></div>
        <div><span>公表価格</span><strong>{number(current?.published_price_yen_per_kg)} 円/kg</strong></div>
        <div><span>産地別数量加重平均</span><strong>{current?.weighted_price_eligible ? `${number(current.weighted_origin_price_yen_per_kg)} 円/kg` : "適格外"}</strong></div>
        <div><span>価格対象数量カバー率</span><strong>{number(current?.weighted_price_coverage_percent, 2)}%</strong></div>
      </div>
      {#if !current?.eligible}<p class="notice">集中度指標は適格条件を満たさないため表示していません。公表数量が正で、産地数量カバー率95%以上の行のみを使います。</p>{/if}
      <p class="caption">数量カバー率の分母は公表数量です。価格加重平均は数量と価格が両方ある産地のみを使い、別の価格対象数量カバー率が95%以上のときに表示します。同じ地方区分の産地シェアは近さを見る粗い代理値で、物理距離や地理的隣接を直接測っていません。HHIは産地別シェアの二乗和です。</p>
    </section>

    <section class="panel" aria-labelledby="compare-title">
      <p class="eyebrow">同じ品目・地域・暦月</p><h2 id="compare-title">年度を並べる</h2>
      <div class="table-wrap"><table><caption>{selectedItem?.label}・{selectedRegion?.label}・{month}月の年度比較</caption><thead><tr><th scope="col">年・区間</th><th scope="col">公表数量 (t)</th><th scope="col">数量カバー率</th><th scope="col">同月基準からの数量差</th><th scope="col">HHI</th><th scope="col">最大産地</th><th scope="col">シェア</th><th scope="col">産地数量 (t)</th><th scope="col">同地方区分シェア</th><th scope="col">公表価格 (円/kg)</th><th scope="col">同月基準からの価格差</th><th scope="col">産地加重平均 (円/kg)</th><th scope="col">価格対象数量比</th></tr></thead><tbody>
        {#each yearMonth as row (row.year)}{@const seasonalCompare = data.phase6SameMonth.find((value) => value.year === row.year && value.item_code === itemCode && value.region_code === regionCode && value.month === month)}<tr class={{ 'separate-row': row.year === 2021 }}><th scope="row">{row.year}{row.year === 2021 ? " · 別区間" : ""}</th><td>{number(row.published_quantity_t)}</td><td>{number(row.coverage_percent, 2)}%</td><td>{row.year === 2021 ? "別区間" : `${number(seasonalCompare?.quantity_deviation_t)} t (${number(seasonalCompare?.quantity_deviation_percent)}%; n=${number(seasonalCompare?.quantity_reference_observations, 0)})`}</td><td>{number(row.hhi, 4)}</td><td>{row.top_origin_label ?? "—"}</td><td>{percent(row.top_origin_share)}</td><td>{number(row.top_origin_quantity_t)}</td><td>{percent(row.same_consumer_area_origin_share)}</td><td>{number(row.published_price_yen_per_kg)}</td><td>{row.year === 2021 ? "別区間" : `${number(seasonalCompare?.price_deviation_yen_per_kg)} 円/kg (${number(seasonalCompare?.price_deviation_percent)}%; n=${number(seasonalCompare?.price_reference_observations, 0)})`}</td><td>{row.weighted_price_eligible ? number(row.weighted_origin_price_yen_per_kg) : "適格外"}</td><td>{number(row.weighted_price_coverage_percent, 2)}%</td></tr>{/each}
      </tbody></table></div>
      <p class="caption">2022〜2024年の価格・数量差は対象年を除いた同月平均との差です。基準年と観測数を併記し、2年分以上の基準がない場合は算出しません。産地シェアの季節乖離は下の表に示します。</p>
    </section>

    <section class="panel" aria-labelledby="annual-title">
      <p class="eyebrow">産地構成の多様性</p><h2 id="annual-title">年間HHIと月間HHIの平均</h2>
      <div class="table-wrap"><table><caption>{selectedItem?.label}・{selectedRegion?.label}の年間集中度</caption><thead><tr><th scope="col">年・区間</th><th scope="col">有効月</th><th scope="col">年間産地数量 (t)</th><th scope="col">年間HHI</th><th scope="col">月間HHI平均</th><th scope="col">差</th></tr></thead><tbody>
        {#each annualRows as row (row.year)}<tr class={{ 'separate-row': row.year === 2021 }}><th scope="row">{row.year}{row.year === 2021 ? " · 別区間" : ""}</th><td>{row.months_eligible}/12</td><td>{number(row.annual_quantity_t)}</td><td>{number(row.annual_hhi, 4)}</td><td>{number(row.mean_monthly_hhi, 4)}</td><td>{number(row.difference_annual_minus_monthly_mean, 4)}</td></tr>{/each}
      </tbody></table></div>
      <p class="caption">年間HHIは12か月の数量を産地別に合算したシェアから計算します。12か月すべてが適格な年だけ比較します。</p>
    </section>

    <section class="panel" aria-labelledby="months-title">
      <p class="eyebrow">{year}年 · {selectedItem?.label} · {selectedRegion?.label}</p><h2 id="months-title">月ごとの産地交替</h2>
      <figure class="chart">
        <svg viewBox="0 0 720 250" role="img" aria-labelledby="hhi-chart-title hhi-chart-desc">
          <title id="hhi-chart-title">{selectedItem?.label}・{selectedRegion?.label}の月別HHI年度比較</title>
          <desc id="hhi-chart-desc">2021年は別区間として破線で示し、2022年から2024年は実線で表示します。</desc>
          {#each [0, 0.25, 0.5, 0.75, 1] as tick (tick)}<line x1="42" x2="682" y1={208 - tick * 160} y2={208 - tick * 160} class="grid-line" /><text x="34" y={212 - tick * 160} text-anchor="end" class="axis-label">{tick.toFixed(2)}</text>{/each}
          {#each Array.from({ length: 12 }, (_, i) => i + 1) as tick (tick)}<text x={42 + (tick - 1) * (640 / 11)} y="232" text-anchor="middle" class="axis-label">{tick}</text>{/each}
          {#each chartSeries as series (series.year)}
            <path d={series.path} class={['series-line', `year-${series.year}`, { 'separate-line': series.year === 2021 }]} />
            {#each series.rows as row (row.month)}{#if row.hhi !== null}<circle cx={42 + (row.month - 1) * (640 / 11)} cy={208 - row.hhi * 160} r="3.5" class={['series-point', `year-${series.year}`]}><title>{series.year}年{row.month}月: HHI {number(row.hhi, 4)}</title></circle>{/if}{/each}
          {/each}
        </svg>
        <div class="legend">{#each chartSeries as series (series.year)}<span class={`year-${series.year}`}><i></i>{series.year}年{series.year === 2021 ? "（別区間）" : ""}</span>{/each}</div>
        <figcaption>月間HHI（0〜1）。2021年は制度上の別区間を破線で示します。</figcaption>
      </figure>
      <div class="table-wrap"><table><caption>{year}年の月次集中度と主要産地</caption><thead><tr><th scope="col">月</th><th scope="col">HHI</th><th scope="col">主要産地</th><th scope="col">シェア</th><th scope="col">前月からの変化</th><th scope="col">主要産地の交替</th></tr></thead><tbody>
        {#each months as row (row.month)}{@const transition = transitions.find((value) => value.to_month === row.month)}<tr><th scope="row">{row.month}月</th><td>{number(row.hhi, 4)}</td><td>{row.top_origin_label ?? "—"}</td><td>{percent(row.top_origin_share)}</td><td>{row.month === 1 ? "年内比較なし" : number(transition?.composition_change_index, 3)}</td><td>{row.month === 1 ? "—" : transition?.primary_origin_switched === true ? "あり" : transition?.primary_origin_switched === false ? "なし" : "適格外"}</td></tr>{/each}
      </tbody></table></div>
    </section>

    <section class="panel" aria-labelledby="stability-title">
      <p class="eyebrow">Phase 6 · {year}年 · {selectedItem?.label} · {selectedRegion?.label}</p>
      <h2 id="stability-title">月次の価格・数量変化</h2>
      <div class="trend-grid">
        <figure class="trend"><h3>公表価格 · 円/kg</h3><svg viewBox="0 0 720 250" role="img" aria-label={`${year}年${selectedItem?.label}・${selectedRegion?.label}の月別公表価格`}>
          {#each Array.from({ length: 12 }, (_, i) => i + 1) as tick (tick)}<text x={42 + (tick - 1) * (640 / 11)} y="232" text-anchor="middle" class="axis-label">{tick}</text>{/each}<path d={pricePlot.path} class="trend-line price-line" />
          {#each phase6PlotRows as row (row.month)}{#if row.published_price_yen_per_kg != null}<circle cx={42 + (row.month - 1) * (640 / 11)} cy={pricePlot.max === pricePlot.min ? 128 : 208 - (((row.published_price_yen_per_kg ?? pricePlot.min) - pricePlot.min) / (pricePlot.max - pricePlot.min)) * 160} r="3.5" class="price-point"><title>{row.month}月: {number(row.published_price_yen_per_kg)}円/kg</title></circle>{/if}{/each}
        </svg><figcaption>表示範囲 {number(pricePlot.min)}〜{number(pricePlot.max)} 円/kg</figcaption></figure>
        <figure class="trend"><h3>公表数量 · t</h3><svg viewBox="0 0 720 250" role="img" aria-label={`${year}年${selectedItem?.label}・${selectedRegion?.label}の月別公表数量`}>
          {#each Array.from({ length: 12 }, (_, i) => i + 1) as tick (tick)}<text x={42 + (tick - 1) * (640 / 11)} y="232" text-anchor="middle" class="axis-label">{tick}</text>{/each}<path d={quantityPlot.path} class="trend-line quantity-line" />
          {#each phase6PlotRows as row (row.month)}{#if row.published_quantity_t != null}<circle cx={42 + (row.month - 1) * (640 / 11)} cy={quantityPlot.max === quantityPlot.min ? 128 : 208 - (((row.published_quantity_t ?? quantityPlot.min) - quantityPlot.min) / (quantityPlot.max - quantityPlot.min)) * 160} r="3.5" class="quantity-point"><title>{row.month}月: {number(row.published_quantity_t)}t</title></circle>{/if}{/each}
        </svg><figcaption>表示範囲 {number(quantityPlot.min)}〜{number(quantityPlot.max)} t</figcaption></figure>
      </div>
      <div class="table-wrap"><table><caption>{year}年の前月比・主要産地切替</caption><thead><tr><th scope="col">対象月</th><th scope="col">主要産地切替</th><th scope="col">構成変化</th><th scope="col">価格変化</th><th scope="col">価格変化率</th><th scope="col">数量変化</th><th scope="col">数量変化率</th><th scope="col">HHI差</th></tr></thead><tbody>
        {#each phase6Transitions as row (row.to_month)}<tr><th scope="row">{row.from_month}→{row.to_month}月</th><td>{row.primary_origin_switched === true ? "あり" : row.primary_origin_switched === false ? "なし" : "適格外"}</td><td>{number(row.composition_change_index, 3)}</td><td>{number(row.public_price_change_yen_per_kg)} 円/kg</td><td>{number(row.public_price_change_percent)}%</td><td>{number(row.public_quantity_change_t)} t</td><td>{number(row.public_quantity_change_percent)}%</td><td>{number(row.hhi_change, 4)}</td></tr>{/each}
      </tbody></table></div>
      <p class="caption">価格・数量の変化率は両月の公表値が正で、同じ年内の連続月である場合にだけ算出します。2021年は別調査区間の記述値です。図の縦軸は品目・地域・年ごとに範囲を合わせていません。</p>
    </section>

    <section class="panel" aria-labelledby="switch-title">
      <p class="eyebrow">主分析 · 2022〜2024年 · 数量カバー率95%以上</p><h2 id="switch-title">主要産地の切替月と非切替月</h2>
      <div class="table-wrap"><table><caption>切替有無別の価格・数量変化率絶対値（中央値・四分位範囲）</caption><thead><tr><th scope="col">切替</th><th scope="col">遷移数</th><th scope="col">価格変化率中央値</th><th scope="col">価格Q1–Q3</th><th scope="col">価格 n</th><th scope="col">数量変化率中央値</th><th scope="col">数量Q1–Q3</th><th scope="col">数量 n</th></tr></thead><tbody>
        {#each phase6SwitchRows as row (String(row.switch_status))}<tr><th scope="row">{row.switch_status ? "あり" : "なし"}</th><td>{number(row.transition_count, 0)}</td><td>{number(row.price_absolute_percent_change.median)}%</td><td>{number(row.price_absolute_percent_change.q1)}–{number(row.price_absolute_percent_change.q3)}%</td><td>{number(row.price_absolute_percent_change.n, 0)}</td><td>{number(row.quantity_absolute_percent_change.median)}%</td><td>{number(row.quantity_absolute_percent_change.q1)}–{number(row.quantity_absolute_percent_change.q3)}%</td><td>{number(row.quantity_absolute_percent_change.n, 0)}</td></tr>{/each}
      </tbody></table></div>
      <p class="caption">切替月は当該年の産地構成指標が適格で、前月から最大産地が変わった月です。品目・地域・暦月の構成差を調整していない記述比較なので、切替の因果効果とは解釈しません。価格変化率絶対値と構成変化指数の相関は Pearson {number(phase6PriceRelation?.pearson, 3)}（n={number(phase6PriceRelation?.n, 0)}）、Spearman {number(phase6PriceRelation?.spearman, 3)}。数量との相関は Pearson {number(phase6QuantityRelation?.pearson, 3)}、Spearman {number(phase6QuantityRelation?.spearman, 3)}です。</p>
      <h3>固定効果を含む探索的パネル推定</h3>
      <div class="table-wrap"><table><caption>2022〜2024年・54品目地域系列・品目地域／対象月／年固定効果</caption><thead><tr><th scope="col">目的変数</th><th scope="col">説明変数</th><th scope="col">係数</th><th scope="col">95%区間</th><th scope="col">n</th><th scope="col">系列数</th></tr></thead><tbody>
        {#each phase6PanelModels as model, modelIndex (`${model.outcome}-${modelIndex}`)}{#each model.coefficients.filter((coefficient) => coefficient.term !== "intercept") as coefficient (coefficient.term)}<tr><th scope="row">{model.outcome === "absolute_public_price_change_percent" ? "価格変化率絶対値" : "数量変化率絶対値"}</th><td>{coefficient.term === "switch" ? "主要産地切替" : "構成変化指数（1単位）"}</td><td>{number(coefficient.coefficient, 2)} pt</td><td>{number(coefficient.ci95_low, 2)}〜{number(coefficient.ci95_high, 2)}</td><td>{number(model.n, 0)}</td><td>{number(model.item_region_clusters, 0)}</td></tr>{/each}{/each}
      </tbody></table></div>
      <p class="caption">標準誤差は品目×地域の系列単位でクラスタ化したCR1推定、区間とp値は正規近似です。3年間の短期データによる探索結果で、未観測の天候・品質・需要等を調整しておらず因果効果を示しません。</p>
    </section>

    {#if month > 1}
      <section class="panel" aria-labelledby="decomposition-title">
        <p class="eyebrow">共通産地 · 数量カバー率95%以上</p><h2 id="decomposition-title">{month - 1}月から{month}月の価格変化分解</h2>
        {#if phase6Decomposition?.decomposition_eligible}
          <div class="metrics">
            <div><span>公表価格の変化</span><strong>{number(phase6Decomposition.public_price_change_yen_per_kg)} 円/kg</strong></div>
            <div><span>共通産地加重価格の変化</span><strong>{number(phase6Decomposition.common_weighted_price_change_yen_per_kg)} 円/kg</strong></div>
            <div><span>産地内価格効果</span><strong>{number(phase6Decomposition.within_origin_price_effect_yen_per_kg)} 円/kg</strong></div>
            <div><span>産地構成変化効果</span><strong>{number(phase6Decomposition.composition_effect_yen_per_kg)} 円/kg</strong></div>
            <div><span>共通産地の数</span><strong>{number(phase6Decomposition.common_origin_count, 0)}</strong></div>
            <div><span>前月・当月カバー率</span><strong>{number(phase6Decomposition.previous_common_coverage_percent, 2)}% · {number(phase6Decomposition.current_common_coverage_percent, 2)}%</strong></div>
          </div>
          <p class="caption">共通産地の加重平均価格差は産地内価格効果と産地構成変化効果の和になります（加法性誤差 {number(phase6Decomposition.additivity_error_yen_per_kg, 8)} 円/kg）。公表価格差は全体の公表値であり、共通産地に限定した価格差とは別に示しています。</p>
        {:else}
          <p class="notice">価格分解は95%条件を満たしません。{phase6Decomposition?.unavailable_reason ?? "比較対象の月がありません"}</p>
        {/if}
        <h3>共通産地数量カバー率の感度</h3>
        <div class="table-wrap"><table><caption>全対象の価格分解適格数と平均効果（円/kg）</caption><thead><tr><th scope="col">基準</th><th scope="col">適格数</th><th scope="col">産地内価格効果・平均</th><th scope="col">構成変化効果・平均</th><th scope="col">産地内・絶対値中央値</th><th scope="col">構成・絶対値中央値</th></tr></thead><tbody>
          {#each data.phase6Manifest.decomposition_coverage_sensitivity as row (row.coverage_threshold_percent)}<tr><th scope="row">{number(row.coverage_threshold_percent, 0)}%</th><td>{number(row.eligible_decomposition_count, 0)}</td><td>{number(row.mean_within_origin_price_effect_yen_per_kg, 2)}</td><td>{number(row.mean_composition_effect_yen_per_kg, 2)}</td><td>{number(row.median_absolute_within_origin_price_effect_yen_per_kg, 2)}</td><td>{number(row.median_absolute_composition_effect_yen_per_kg, 2)}</td></tr>{/each}
        </tbody></table></div>
      </section>
    {/if}

    {#if month > 1}
      <section class="panel" aria-labelledby="seasonal-title"><p class="eyebrow">同月複数年の季節基準</p><h2 id="seasonal-title">{month - 1}月から{month}月への変化</h2>
        <div class="table-wrap"><table><caption>季節基準と{year}年の構成変化</caption><thead><tr><th scope="col">比較年</th><th scope="col">基準年</th><th scope="col">基準の構成変化</th><th scope="col">当年の構成変化</th><th scope="col">基準との差</th></tr></thead><tbody>{#each seasonalRows as row (row.target_year)}<tr class={{ 'separate-row': row.target_year === 2021 }}><th scope="row">{row.target_year}</th><td>{row.leave_one_out_reference_years.join("・") || "—"}</td><td>{number(row.leave_one_out_baseline_change_index, 3)}</td><td>{number(row.target_year_change_index, 3)}</td><td>{number(row.year_specific_deviation, 3)}</td></tr>{/each}</tbody></table></div>
        <p class="caption">変化指数は隣接月の産地シェア差の絶対値合計を2で割った値です。0は同じ構成、1は完全交替を表します。</p>
      </section>
    {/if}

    <section class="panel" aria-labelledby="network-title"><p class="eyebrow">供給ネットワーク · {year}年</p><h2 id="network-title">複数地域に共通する主要産地</h2>
      <div class="table-wrap"><table><caption>{selectedItem?.label}の主要供給元上位8</caption><thead><tr><th scope="col">産地</th><th scope="col">9地域の数量 (t)</th><th scope="col">数量シェア</th><th scope="col">数量を持つ地域</th><th scope="col">主要産地となった地域</th></tr></thead><tbody>{#each networkRows as row (row.origin_code)}<tr><th scope="row">{row.origin_label}</th><td>{number(row.quantity_t_all_primary_regions)}</td><td>{percent(row.share_of_primary_region_quantity)}</td><td>{row.consumer_region_count}/9</td><td>{row.top_origin_region_count}/9</td></tr>{/each}</tbody></table></div>
      <p class="caption">数量は9つの重複しない主要消費地域について、月次数量を合算しています。地域内訳の重複集計を避けるため、親地域の値を使います。</p>
    </section>

    <section class="panel notes"><h2>データと比較条件</h2><ul><li>対象は野菜6品目。表示する消費地域は重複しない9つの主要地域です。</li><li>2021年の産地別調査対象は2022年に変更されました。2021年は単年記述にとどめ、2022〜2024年の主分析から除外します。</li><li>産地・数量・価格は卸売流通の表示値です。生産量や小売購入量を表しません。特殊値は補完せず、正の数値数量だけを分母に使います。</li><li>表示条件: 数量カバー率95%以上。{#each data.manifest.threshold_sensitivity.filter((row) => row.year === year) as row (row.coverage_threshold_percent)}{row.coverage_threshold_percent}%で{row.eligible_monthly_rows}/{row.total_monthly_rows}行適格。 {/each}</li><li>Phase 6の件数・計算定義・入力／出力ハッシュはPhase 6 manifestに記録しています。結果は短期の記述比較で、因果効果を推定するものではありません。</li></ul><p><a href={`${VITE_ROOT_PATH}/featured`}>2024年単年の産地構成・価格分解に戻る</a></p></section>
  {/if}
</main>

<style>
  .page{max-width:1120px;margin:0 auto;padding:2rem 1.25rem 5rem;color:#17241f}.back{display:inline-block;color:#17684a;font-weight:700;margin-bottom:2rem}header{max-width:800px;margin-bottom:2rem}.eyebrow{margin:0 0 .45rem;color:#28785a;font-size:.78rem;font-weight:800;letter-spacing:.08em;text-transform:uppercase}h1{font-size:clamp(2rem,5vw,3.3rem);line-height:1.1;margin:.3rem 0 1rem}.intro{font-size:1.08rem;line-height:1.7;color:#40534a}.panel{background:#fff;border:1px solid #dce5de;border-radius:18px;padding:1.25rem;margin:1rem 0;box-shadow:0 8px 28px #173b2610}.controls{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:1rem}.controls label{display:grid;gap:.45rem;font-weight:700}.controls select{width:100%;border:1px solid #b8c8bd;border-radius:9px;padding:.7rem;background:#fff;color:#17241f;font:inherit}.section-title{display:flex;justify-content:space-between;gap:1rem;align-items:center}.panel h2{margin:.2rem 0 1rem;font-size:1.4rem}.regime{white-space:nowrap;border-radius:999px;background:#e8f4ec;color:#226344;padding:.45rem .75rem;font-size:.8rem;font-weight:700}.regime.separate{background:#fff1dc;color:#875315}.metrics{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:.7rem}.metrics div{display:grid;gap:.35rem;background:#f4f8f4;border-radius:12px;padding:1rem}.metrics span{font-size:.83rem;color:#55685e}.metrics strong{font-size:1.2rem}.caption{font-size:.86rem;line-height:1.6;color:#586a60;margin:.9rem 0 0}.notice{padding:.75rem;background:#fff1dc;border-radius:8px}.table-wrap{overflow-x:auto}table{width:100%;border-collapse:collapse;font-size:.9rem}caption{text-align:left;color:#607169;padding:0 0 .55rem}th,td{padding:.65rem .55rem;border-bottom:1px solid #e2e9e3;text-align:right;white-space:nowrap}th:first-child,td:first-child{text-align:left}thead th{font-size:.78rem;color:#52665a;background:#f5f8f5}tbody th{font-weight:700}.separate-row{background:#fffaf1}.chart{margin:1rem 0 1.5rem}.chart svg{width:100%;height:auto;max-height:270px;overflow:visible}.grid-line{stroke:#dce5de;stroke-width:1}.axis-label{fill:#52665a;font-size:12px}.series-line{fill:none;stroke-width:2.5}.series-point{stroke:#fff;stroke-width:1}.year-2021{stroke:#bd782e;color:#bd782e}.year-2022{stroke:#2c7a5a;color:#2c7a5a}.year-2023{stroke:#3b77a3;color:#3b77a3}.year-2024{stroke:#8758a8;color:#8758a8}.series-point.year-2021{fill:#bd782e}.series-point.year-2022{fill:#2c7a5a}.series-point.year-2023{fill:#3b77a3}.series-point.year-2024{fill:#8758a8}.separate-line{stroke-dasharray:7 5}.chart figcaption{font-size:.85rem;color:#586a60}.legend{display:flex;flex-wrap:wrap;gap:1rem;margin-top:.6rem}.legend span{display:flex;align-items:center;gap:.4rem;font-size:.82rem}.legend i{width:18px;border-top:3px solid currentColor}.trend-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:1rem}.trend{margin:0 0 1rem;background:#f8faf8;padding:.8rem;border-radius:12px}.trend h3{margin:.2rem 0;font-size:1rem}.trend svg{width:100%;height:auto}.trend-line{fill:none;stroke-width:3}.price-line{stroke:#ad6234}.quantity-line{stroke:#2c7a5a}.price-point{fill:#ad6234}.quantity-point{fill:#2c7a5a}.trend figcaption{font-size:.8rem;color:#586a60}.notes li{line-height:1.7;margin:.45rem 0}.notes a{color:#17684a;font-weight:700}@media(max-width:700px){.page{padding:1.25rem .85rem 3rem}.controls{grid-template-columns:repeat(2,minmax(0,1fr))}.metrics{grid-template-columns:repeat(2,minmax(0,1fr))}.trend-grid{grid-template-columns:1fr}.section-title{align-items:flex-start;flex-direction:column}.panel{padding:1rem;border-radius:14px}table{font-size:.82rem}}
</style>
