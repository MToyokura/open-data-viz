<script>
  import { resolve } from "$app/paths";
  import { chapters } from "./chapters.js";
  import { onMount } from "svelte";
  import LoadState from "#lib/LoadState.svelte";
  import OriginMap from "./OriginMap.svelte";
  import { VITE_ROOT_PATH } from "#lib/paths.js";
  import {
    fetchFreshProduceBase,
    fetchFreshProduceOriginShares,
    fetchFreshProducePriceDecompositions,
  } from "./freshProduceData.js";

  /** @typedef {Awaited<ReturnType<typeof fetchFreshProduceBase>>} BaseData */
  /** @typedef {Awaited<ReturnType<typeof fetchFreshProduceOriginShares>>[number]} OriginRow */

  let base = $state.raw(/** @type {BaseData | null} */ (null));
  let baseLoading = $state(true);
  let baseError = $state("");
  let originRows = $state.raw(/** @type {OriginRow[] | null} */ (null));
  let originError = $state("");
  let decompositionRows = $state.raw(
    /** @type {Awaited<ReturnType<typeof fetchFreshProducePriceDecompositions>> | null} */ (
      null
    ),
  );
  let decompositionLoading = $state(false);
  let decompositionError = $state("");
  let selectedItem = $state("veg-01");
  let selectedRegion = $state("1001");
  let selectedMonth = $state(1);

  let item = $derived(base?.items.find((row) => row.code === selectedItem));
  let region = $derived(
    base?.regions.find((row) => row.code === selectedRegion),
  );
  let monthRows = $derived(
    base?.monthlyIndicators
      .filter(
        (row) =>
          row.item_code === selectedItem && row.region_code === selectedRegion,
      )
      .sort((a, b) => a.month - b.month) ?? [],
  );
  let selectedRow = $derived(
    monthRows.find((row) => row.month === selectedMonth),
  );
  let selectedTransition = $derived(
    base?.transitions.find(
      (row) =>
        row.item_code === selectedItem &&
        row.region_code === selectedRegion &&
        row.to_month === selectedMonth,
    ),
  );
  let selectedOrigins = $derived(
    originRows
      ?.filter(
        (row) =>
          row.item_code === selectedItem &&
          row.region_code === selectedRegion &&
          row.month === selectedMonth,
      )
      .sort((a, b) => b.quantity_t - a.quantity_t) ?? [],
  );
  let selectedDecomposition = $derived(
    decompositionRows?.find(
      (row) =>
        row.item_code === selectedItem &&
        row.region_code === selectedRegion &&
        row.to_month === selectedMonth,
    ),
  );
  /** @param {number|string|null|undefined} value @param {number} [digits] */
  const fmtNumber = (value, digits = 1) =>
    value === null ||
    value === undefined ||
    value === "" ||
    !Number.isFinite(Number(value))
      ? "—"
      : Number(value).toLocaleString("ja-JP", {
          maximumFractionDigits: digits,
        });
  /** @param {number|string|null|undefined} value @param {number} [digits] */
  const fmtPercent = (value, digits = 1) =>
    value === null || value === undefined || !Number.isFinite(Number(value))
      ? "—"
      : `${Number(value).toLocaleString("ja-JP", { minimumFractionDigits: digits, maximumFractionDigits: digits })}%`;
  /** @param {string|null|undefined} reason */
  const reasonLabel = (reason) => {
    /** @type {Record<string, string>} */
    const labels = {
      no_previous_month_in_2024: "2024年内に比較できる前月がありません。",
      insufficient_quantity_coverage:
        "公表数量に対する産地内訳のカバー率が基準未満です。",
      no_positive_published_quantity: "公表数量が正ではありません。",
      no_positive_origin_quantity: "正の産地表示数量がありません。",
      insufficient_weighted_price_coverage:
        "数量加重平均に使える価格の数量比が基準未満です。",
      weighted_price_quantity_coverage_below_95_percent:
        "数量加重平均に使える価格の数量比が95%未満です。",
      insufficient_common_origin_coverage:
        "共通産地の数量が公表数量の基準を満たしません。",
      common_origin_quantity_coverage_below_95_percent:
        "共通産地の数量が、前月または選択月の公表数量の95%未満です。",
      no_common_priced_origins: "両月に数量・価格がある共通産地がありません。",
      missing_or_ineligible_month: "比較する月の指標が適格ではありません。",
    };
    return (
      (reason ? labels[reason] : undefined) ??
      (reason ? `理由コード: ${reason}` : "理由は記録されていません。")
    );
  };

  /** @param {AbortSignal} [signal] */
  async function loadBase(signal) {
    baseLoading = true;
    baseError = "";
    originError = "";
    originRows = null;
    try {
      const loadedBase = await fetchFreshProduceBase(signal);
      base = loadedBase;
      baseLoading = false;
      try {
        originRows = await fetchFreshProduceOriginShares(
          loadedBase.manifest,
          signal,
        );
      } catch (cause) {
        if (signal?.aborted) return;
        originError =
          cause instanceof Error
            ? cause.message
            : "産地別データを読み込めませんでした";
      }
    } catch (cause) {
      if (signal?.aborted) return;
      baseError =
        cause instanceof Error
          ? cause.message
          : "指標データを読み込めませんでした";
      baseLoading = false;
    }
  }

  async function loadDecompositions() {
    if (!base || decompositionRows || decompositionLoading) return;
    decompositionLoading = true;
    decompositionError = "";
    try {
      decompositionRows = await fetchFreshProducePriceDecompositions(
        base.manifest,
      );
    } catch (cause) {
      decompositionError =
        cause instanceof Error
          ? cause.message
          : "価格分解データを読み込めませんでした";
    } finally {
      decompositionLoading = false;
    }
  }

  onMount(() => {
    const controller = new AbortController();
    void loadBase(controller.signal);
    return () => controller.abort();
  });
</script>

<svelte:head>
  <title>青果物の産地リレー研究 | Open Data Viz</title>
  <meta
    name="description"
    content="2024年の野菜卸売データから、消費地域ごとの産地構成、月次変化、価格を確認します。"
  />
</svelte:head>

<main class="paper" lang="ja">
  <header class="hero">
    <p class="eyebrow">研究ノート · 2024年 野菜</p>
    <h1>青果物の産地リレー研究</h1>
    <p class="lead">
      品目・消費地域・月を選び、卸売市場に届いた産地の構成と月ごとの移り変わりを確認します。
    </p>
    <p class="scope-note">
      対象は青果物卸売市場調査の産地別データから整えた野菜6品目、2024年、12の消費地域です。ここで示すのは卸売流通の記述で、生産量や小売購入量を表すものではありません。
    </p>
    <p class="scope-note"><a href={`${VITE_ROOT_PATH}/featured/fresh-produce-relay/longitudinal`}>2021〜2024年の年度比較を見る →</a></p>
  </header>

  <nav id="paper-toc" class="panel paper-toc" aria-labelledby="paper-toc-title">
    <h2 id="paper-toc-title">論文の目次</h2>
    <ol>
      {#each chapters as chapter (chapter.id)}
        <li>
          <a href={resolve("/featured/fresh-produce-relay/chapters/[chapter]", { chapter: chapter.id })}>
            {chapter.title}
          </a>
        </li>
      {/each}
    </ol>
  </nav>

  {#if baseLoading}
    <LoadState
      state="loading"
      message="2024年の品目・地域別指標を読み込んでいます。"
    />
  {:else if baseError}
    <LoadState
      state="error"
      message={`指標データを読み込めませんでした: ${baseError}`}
      onretry={() => loadBase()}
    />
  {:else if base}
    <section class="explorer" aria-labelledby="explorer-title">
      <div class="section-heading">
        <p class="eyebrow">データを探索</p>
        <h2 id="explorer-title">月別の産地構成</h2>
      </div>
      <div class="selectors ui-panel">
        <label
          >品目
          <select bind:value={selectedItem}>
            {#each base.items as option (option.code)}<option
                value={option.code}>{option.label}</option
              >{/each}
          </select>
        </label>
        <label
          >消費地域
          <select bind:value={selectedRegion}>
            {#each base.regions as option (option.code)}
              <option value={option.code}
                >{option.label}{option.is_subset
                  ? "（内訳地域）"
                  : "（親地域）"}</option
              >
            {/each}
          </select>
        </label>
        <p class="selection-note">
          親地域と内訳地域は別系列です。親地域の値と内訳地域を合算しません。
        </p>
      </div>

      <section class="panel calendar-panel" aria-labelledby="calendar-title">
        <div class="panel-heading">
          <div>
            <h3 id="calendar-title">2024年 産地リレー・カレンダー</h3>
            <p>月を選ぶと、その月の産地別数量と指標を表示します。</p>
          </div>
          <span class="unit-tag">主要産地 · 月別</span>
        </div>
        <div class="calendar" aria-label="月別の主要産地と卸売数量">
          {#each monthRows as row (row.month)}
            {@const transition = base.transitions.find(
              (candidate) =>
                candidate.item_code === selectedItem &&
                candidate.region_code === selectedRegion &&
                candidate.to_month === row.month,
            )}
            <button
              type="button"
              class={{ current: selectedMonth === row.month }}
              aria-pressed={selectedMonth === row.month}
              aria-label={`${row.month}月、主要産地${row.top_origin_label ?? "なし"}、公表数量${fmtNumber(row.published_quantity_t, 0)}トン`}
              onclick={() => (selectedMonth = row.month)}
            >
              <span class="calendar-month">{row.month}月</span>
              <strong>{row.top_origin_label ?? "産地なし"}</strong>
              <span class="calendar-share"
                >{fmtPercent((row.top_origin_share ?? 0) * 100, 0)}</span
              >
              <span class="calendar-quantity"
                >{fmtNumber(row.published_quantity_t, 0)} t</span
              >
              {#if transition?.primary_origin_switched === true}<span class="switch-mark"
                  >切替</span
                >{:else if transition?.primary_origin_switched === false}<span class="switch-placeholder">切替なし</span>
                {:else}<span class="switch-placeholder">比較対象なし</span>{/if}
            </button>
          {/each}
        </div>
        <p class="legend-note">
          「切替」は、連続して比較できる前月と主要産地が異なる月です。1月は2024年内に比較月がありません。
        </p>
      </section>

      {#if selectedRow}
        <div
          class="summary-grid"
          aria-label={`${item?.label}・${region?.label}・${selectedMonth}月の概要`}
        >
          <article class="metric-card">
            <span>公表卸売数量</span><strong
              >{fmtNumber(selectedRow.published_quantity_t, 0)}
              <small>t</small></strong
            >
            <p>Phase 2の公表計</p>
          </article>
          <article class="metric-card">
            <span>都道府県内訳の合計</span><strong
              >{fmtNumber(selectedRow.origin_quantity_sum_t, 0)}
              <small>t</small></strong
            >
            <p>正の表示数量の合計</p>
          </article>
          <article class="metric-card">
            <span>内訳のカバー率</span><strong
              >{fmtPercent(
                selectedRow.origin_quantity_coverage_percent,
                2,
              )}</strong
            >
            <p>公表卸売数量に対する比</p>
          </article>
          <article class="metric-card">
            <span>最大産地</span><strong
              >{selectedRow.top_origin_label ?? "—"}</strong
            >
            <p>
              {fmtPercent((selectedRow.top_origin_share ?? 0) * 100, 2)} · 表示数量合計比
            </p>
          </article>
        </div>

        <section class="panel origins-panel" aria-labelledby="origins-title">
          <div class="panel-heading">
            <div>
              <h3 id="origins-title">{selectedMonth}月の産地別シェア</h3>
              <p>
                分母は都道府県の正の表示数量合計 {fmtNumber(
                  selectedRow.supply_share_denominator_t,
                  0,
                )} t。公表数量比は上のカバー率で確認できます。
              </p>
            </div>
            <span class="unit-tag">数量 t · シェア %</span>
          </div>
          {#if originRows}
            {#if selectedOrigins.length}
              <div class="origin-layout">
                <div
                  class="origin-bars"
                  role="list"
                  aria-label="産地別シェアの棒グラフ"
                >
                  {#each selectedOrigins as origin (origin.origin_code)}
                    <div class="origin-bar-row" role="listitem">
                      <span class="origin-name">{origin.origin_label}</span>
                      <span class="bar-track"
                        ><span
                          class="bar-fill"
                          style={`width:${Math.max(0, Math.min(100, origin.share * 100))}%`}
                        ></span></span
                      >
                      <span class="origin-value"
                        >{fmtPercent(origin.share * 100, 1)} · {fmtNumber(
                          origin.quantity_t,
                          0,
                        )} t</span
                      >
                    </div>
                  {/each}
                </div>
                <div class="map-card">
                  <h4>産地の分布</h4>
                  <OriginMap shares={selectedOrigins} />
                </div>
              </div>
              <details class="origin-table-details">
                <summary>産地別の数値を表で確認</summary>
                <div class="table-scroll">
                  <table class="ui-table">
                    <caption
                      >{item?.label}・{region?.label}・2024年{selectedMonth}月の産地別数量とシェア</caption
                    ><thead
                      ><tr
                        ><th scope="col">産地都道府県</th><th scope="col"
                          >数量（t）</th
                        ><th scope="col">内訳合計比</th></tr
                      ></thead
                    ><tbody>
                      {#each selectedOrigins as origin (origin.origin_code)}<tr
                          ><th scope="row">{origin.origin_label}</th><td
                            >{fmtNumber(origin.quantity_t, 0)}</td
                          ><td>{fmtPercent(origin.share * 100, 2)}</td></tr
                        >{/each}
                    </tbody>
                  </table>
                </div>
              </details>
            {:else}<p class="empty-state">
                この条件で正の産地表示数量はありません。
              </p>{/if}
          {:else if originError}<p class="error-note" role="alert">
              産地別シェアを読み込めませんでした: {originError}
            </p>
          {:else}<p class="loading-note" role="status">
              産地別シェアを読み込んでいます。
            </p>{/if}
          {#if selectedRow.supply_share_eligible !== true}<p
              class="reason-note"
            >
              シェア指標は適格外です。{reasonLabel(
                selectedRow.supply_share_unavailable_reason,
              )}
            </p>{/if}
        </section>

        <div class="analysis-grid">
          <section class="panel" aria-labelledby="concentration-title">
            <div class="panel-heading">
              <div>
                <h3 id="concentration-title">集中度と月次の構成変化</h3>
                <p>
                  HHIは都道府県内訳シェアの二乗和です。構成変化は前月との全変動距離で、0は同じ構成、1は完全な入替を表します。
                </p>
              </div>
            </div>
            <div class="current-stat-row">
              <div>
                <span>選択月 HHI</span><strong
                  >{fmtNumber(selectedRow.hhi, 3)}</strong
                >
              </div>
              <div>
                <span>有効産地数</span><strong
                  >{fmtNumber(selectedRow.effective_origin_count, 2)}</strong
                >
              </div>
              <div>
                <span>Shannon指数</span><strong
                  >{fmtNumber(selectedRow.shannon_index, 3)}</strong
                >
              </div>
              <div>
                <span>前月からの構成変化</span><strong
                  >{fmtNumber(
                    selectedTransition?.composition_change_index,
                    3,
                  )}</strong
                >
              </div>
            </div>
            <div
              class="monthly-chart"
              role="list"
              aria-label="月ごとのHHIと前月からの構成変化"
            >
              {#each monthRows as row (row.month)}
                {@const transition = base.transitions.find(
                  (candidate) =>
                    candidate.item_code === selectedItem &&
                    candidate.region_code === selectedRegion &&
                    candidate.to_month === row.month,
                )}
                <div
                  class="month-column"
                  role="listitem"
                  aria-label={`${row.month}月: HHI ${fmtNumber(row.hhi, 3)}、構成変化 ${fmtNumber(transition?.composition_change_index, 3)}`}
                >
                  <div class="chart-bars">
                    <span
                      class="hhi-bar"
                      style={`height:${Math.min(100, Math.max(0, (row.hhi ?? 0) * 100))}%`}
                    ></span><span
                      class="turnover-bar"
                      style={`height:${Math.min(100, Math.max(0, (transition?.composition_change_index ?? 0) * 100))}%`}
                    ></span>
                  </div>
                  <span>{row.month}月</span>
                </div>
              {/each}
            </div>
            <div class="legend">
              <span><i class="legend-hhi"></i>HHI</span><span
                ><i class="legend-turnover"></i>構成変化</span
              >
            </div>
            {#if selectedTransition?.transition_eligible !== true}<p
                class="reason-note"
              >
                選択月の前月比較は表示できません。{reasonLabel(
                  selectedTransition?.unavailable_reason,
                )}
              </p>{/if}
          </section>

          <section class="panel price-panel" aria-labelledby="price-title">
            <div class="panel-heading">
              <div>
                <h3 id="price-title">公表価格と産地加重平均</h3>
                <p>
                  公表価格と、産地内訳の卸売数量で加重した平均を分けて表示します。
                </p>
              </div>
              <span class="unit-tag">円/kg</span>
            </div>
            <div class="price-current">
              <div>
                <span>公表価格</span><strong
                  >{fmtNumber(
                    selectedRow.published_price_yen_per_kg,
                    1,
                  )}</strong
                >
              </div>
              <div>
                <span>産地加重平均</span><strong
                  >{fmtNumber(
                    selectedRow.origin_weighted_price_yen_per_kg,
                    1,
                  )}</strong
                >
              </div>
              <div>
                <span>加重平均に使った数量比</span><strong
                  >{fmtPercent(
                    selectedRow.weighted_price_quantity_share_of_published_percent,
                    2,
                  )}</strong
                >
              </div>
            </div>
            {#if selectedRow.weighted_price_eligible !== true}<p
                class="reason-note"
              >
                産地加重平均は適格外です。{reasonLabel(
                  selectedRow.weighted_price_unavailable_reason,
                )}
              </p>{/if}
            <div class="table-scroll compact-table">
              <table class="ui-table">
                <caption
                  >{item?.label}・{region?.label}の月別価格（2024年）</caption
                ><thead
                  ><tr
                    ><th scope="col">月</th><th scope="col">公表価格</th><th
                      scope="col">産地加重平均</th
                    ></tr
                  ></thead
                ><tbody>
                  {#each monthRows as row (row.month)}<tr
                      class={{ "active-row": row.month === selectedMonth }}
                      ><th scope="row">{row.month}月</th><td
                        >{fmtNumber(row.published_price_yen_per_kg, 1)} 円/kg</td
                      ><td
                        >{fmtNumber(row.origin_weighted_price_yen_per_kg, 1)} 円/kg
                        {#if row.weighted_price_eligible !== true}
                          <span class="table-value-note">
                            参考値（適格外）: {reasonLabel(
                              row.weighted_price_unavailable_reason,
                            )}
                          </span>
                        {/if}</td
                      ></tr
                    >{/each}
                </tbody>
              </table>
            </div>
          </section>
        </div>

        <section
          class="panel decomposition-panel"
          aria-labelledby="decomposition-title"
        >
          <div class="panel-heading">
            <div>
              <h3 id="decomposition-title">隣接月の価格変化の分解</h3>
              <p>
                両月に数量・価格がある共通産地を対象とした対称分解です。全体価格の変化に対する説明ではなく、共通産地の範囲に条件づけた寄与です。
              </p>
            </div>
            <span class="unit-tag">円/kg</span>
          </div>
          {#if selectedMonth === 1}
            <p class="reason-note">
              2024年1月には2024年内の比較対象月がありません。{reasonLabel(
                "no_previous_month_in_2024",
              )}
            </p>
          {:else if !decompositionRows}
            {#if decompositionLoading}<p class="loading-note" role="status">
                価格分解を読み込んでいます。
              </p>
            {:else if decompositionError}<p class="error-note" role="alert">
                価格分解を読み込めませんでした: {decompositionError}
              </p>
              <button
                type="button"
                class="action-button"
                onclick={loadDecompositions}>再試行</button
              >
            {:else}<button
                type="button"
                class="action-button"
                onclick={loadDecompositions}
                >前月との差の価格分解を読み込む</button
              >
              <p class="small-note">
                比較: 2024年{selectedMonth - 1}月から{selectedMonth}月
              </p>{/if}
          {:else if selectedDecomposition?.decomposition_eligible === true}
            <div class="decomposition-values">
              <div>
                <span>共通産地の加重平均価格変化</span><strong
                  >{fmtNumber(
                    selectedDecomposition.weighted_price_change_yen_per_kg,
                    2,
                  )} 円/kg</strong
                >
              </div>
              <div>
                <span>産地内の価格効果</span><strong
                  >{fmtNumber(
                    selectedDecomposition.within_origin_price_effect_yen_per_kg,
                    2,
                  )} 円/kg</strong
                >
              </div>
              <div>
                <span>産地構成の効果</span><strong
                  >{fmtNumber(
                    selectedDecomposition.composition_effect_yen_per_kg,
                    2,
                  )} 円/kg</strong
                >
              </div>
            </div>
            <p class="small-note">
              共通産地 {fmtNumber(selectedDecomposition.common_origin_count, 0)} 都道府県
              · 公表数量比（前月 {fmtPercent(
                selectedDecomposition.previous_common_quantity_share_of_published_percent,
                1,
              )} / 選択月 {fmtPercent(
                selectedDecomposition.current_common_quantity_share_of_published_percent,
                1,
              )}） · 加法性誤差 {fmtNumber(
                selectedDecomposition.additivity_error_yen_per_kg,
                6,
              )} 円/kg
            </p>
          {:else}
            <p class="reason-note">
              この月の価格分解は適格外です。{reasonLabel(
                selectedDecomposition?.unavailable_reason,
              )}
            </p>
            {#if selectedDecomposition}<p class="small-note">
                共通産地: {fmtNumber(
                  selectedDecomposition.common_origin_count,
                  0,
                )} · 公表数量比（前月 {fmtPercent(
                  selectedDecomposition.previous_common_quantity_share_of_published_percent,
                  1,
                )} / 選択月 {fmtPercent(
                  selectedDecomposition.current_common_quantity_share_of_published_percent,
                  1,
                )}）
              </p>{/if}
          {/if}
        </section>
      {:else}<p class="empty-state">
          選択条件に該当する月別データはありません。
        </p>{/if}
    </section>
  {/if}

  <section class="method" aria-labelledby="method-title">
    <h2 id="method-title">データ・定義・限界</h2>
    <div class="method-grid">
      <div>
        <h3>対象と出典</h3>
        <p>
          農林水産省「青果物卸売市場調査」の産地別データをe-Statから取得し、Phase
          2で保存・検証した2024年の野菜6品目を集計しています。画面の表IDは、選択中の品目の統計表を開きます。
        </p>
        {#if selectedRow}<p>
            <a
              href={`https://www.e-stat.go.jp/dbview?sid=${selectedRow.table_id}`}
              target="_blank"
              rel="noreferrer"
              >e-Statで{item?.label}（表ID {selectedRow.table_id}）を確認</a
            >
          </p>{/if}
        <p>
          画面用ファイル: <code
            >data_preparation/output/fresh_produce_paper/2024/indicators/</code
          >。生成元・ハッシュ・集計条件は <code>manifest.json</code> に記録しています。
        </p>
      </div>
      <div>
        <h3>指標の読み方</h3>
        <ul>
          <li>
            産地別シェアの分母は、正の数値として表示された都道府県別数量の合計です。数量内訳の公表数量に対するカバー率も併記します。
          </li>
          <li>
            シェア・集中度は内訳数量カバー率95%以上などの条件を満たした場合に限り適格です。適格外の値は判定理由を表示します。
          </li>
          <li>
            価格分解は、2か月とも数量・価格がある共通産地だけを対象にします。両月の共通数量が各月の公表数量の95%以上の場合に限り適格です。
          </li>
        </ul>
      </div>
      <div>
        <h3>解釈上の制約</h3>
        <ul>
          <li>
            対象は卸売市場を経由した取引です。産地の生産量、消費者の購入先、すべての流通経路を表すものではありません。
          </li>
          <li>
            2024年の1年分のみのため、複数年に基づく季節標準や長期傾向を示しません。1月の構成変化・価格分解に前年12月をつなげていません。
          </li>
          <li>
            親消費地域と内訳地域は別々の集計です。両方を足すと重複します。表示数量の特殊値は補完せず、元データの状態と除外記録を保持します。
          </li>
        </ul>
      </div>
    </div>
    <p class="source-links">
      <a
        href="https://www.e-stat.go.jp/stat-search/files?layout=datalist&amp;lid=000001466247&amp;page=1"
        target="_blank"
        rel="noreferrer">e-Stat: 令和6年青果物卸売市場調査（産地別）</a
      >
      ·
      <a
        href="https://github.com/MToyokura/open-data-viz/blob/main/data_preparation/analysis/fresh_produce_paper/README.md"
        target="_blank"
        rel="noreferrer">指標の再生成手順と定義</a
      >
    </p>
  </section>
</main>

<style>
  .paper-toc {
    margin-bottom: 1.5rem;
  }

  .paper-toc h2 {
    margin: 0;
  }

  .paper-toc li + li {
    margin-top: 0.375rem;
  }

  .paper {
    --ink: #24352d;
    --muted: #5b6b61;
    --line: #dce5dc;
    --accent: #267149;
    width: min(100% - 2rem, 76rem);
    margin: 0 auto;
    padding: 1.5rem 0 5rem;
    color: var(--ink);
    line-height: 1.65;
  }
  .hero {
    padding: 1rem 0 1.75rem;
    border-bottom: 1px solid var(--line);
  }
  .eyebrow {
    margin: 0 0 0.4rem;
    color: var(--accent);
    font-size: 0.82rem;
    font-weight: 700;
    letter-spacing: 0.06em;
  }
  h1 {
    margin: 0;
    font-size: clamp(2rem, 5vw, 3.1rem);
    line-height: 1.25;
  }
  .lead {
    max-width: 52rem;
    margin: 0.9rem 0 0;
    color: var(--muted);
    font-size: 1.1rem;
  }
  .scope-note {
    max-width: 58rem;
    margin: 0.75rem 0 0;
    font-size: 0.92rem;
  }
  .explorer,
  .method {
    padding: 1.5rem 0;
    border-bottom: 1px solid var(--line);
  }
  .section-heading {
    margin-bottom: 1rem;
  }
  h2 {
    margin: 0;
    font-size: 1.55rem;
  }
  h3 {
    margin: 0;
    font-size: 1.15rem;
  }
  h4 {
    margin: 0 0 0.5rem;
  }
  .selectors {
    display: grid;
    grid-template-columns: repeat(2, minmax(12rem, 1fr));
    gap: 0.8rem 1rem;
    margin-bottom: 1rem;
  }
  .selectors label {
    display: grid;
    gap: 0.35rem;
    font-weight: 700;
  }
  .selectors select {
    width: 100%;
  }
  .selection-note {
    grid-column: 1 / -1;
    margin: 0;
    color: var(--muted);
    font-size: 0.88rem;
  }
  .panel {
    margin-top: 1rem;
    padding: clamp(1rem, 2.5vw, 1.5rem);
    border: 1px solid var(--line);
    border-radius: 0.85rem;
    background: #fff;
  }
  .panel-heading {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 1rem;
    margin-bottom: 1rem;
  }
  .panel-heading p {
    margin: 0.25rem 0 0;
    color: var(--muted);
    font-size: 0.9rem;
  }
  .unit-tag {
    flex: none;
    padding: 0.2rem 0.55rem;
    border-radius: 999px;
    background: #edf5ef;
    color: #315b40;
    font-size: 0.78rem;
  }
  .calendar {
    display: grid;
    grid-template-columns: repeat(6, minmax(5.5rem, 1fr));
    gap: 0.45rem;
  }
  .calendar button {
    display: grid;
    justify-items: start;
    gap: 0.12rem;
    min-width: 0;
    min-height: 7rem;
    padding: 0.55rem;
    border: 1px solid var(--line);
    border-radius: 0.55rem;
    color: var(--ink);
    text-align: left;
    background: #fbfcfa;
  }
  .calendar button.current {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
    background: #eff7f0;
  }
  .calendar button:focus-visible,
  .action-button:focus-visible,
  select:focus-visible,
  summary:focus-visible {
    outline: 3px solid #1a6c49;
    outline-offset: 2px;
  }
  .calendar-month {
    color: var(--muted);
    font-size: 0.8rem;
  }
  .calendar strong {
    overflow-wrap: anywhere;
    font-size: 0.95rem;
  }
  .calendar-share {
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }
  .calendar-quantity {
    color: var(--muted);
    font-size: 0.78rem;
    font-variant-numeric: tabular-nums;
  }
  .switch-mark {
    padding: 0 0.32rem;
    border-radius: 999px;
    background: #f6e9ce;
    color: #684500;
    font-size: 0.68rem;
    font-weight: 700;
  }
  .switch-placeholder {
    font-size: 0.68rem;
  }
  .legend-note,
  .small-note {
    margin: 0.75rem 0 0;
    color: var(--muted);
    font-size: 0.86rem;
  }
  .summary-grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 0.65rem;
    margin-top: 1rem;
  }
  .metric-card {
    min-width: 0;
    padding: 0.9rem;
    border: 1px solid var(--line);
    border-radius: 0.7rem;
    background: #f8faf7;
  }
  .metric-card span,
  .metric-card p {
    display: block;
    color: var(--muted);
    font-size: 0.82rem;
  }
  .metric-card strong {
    display: block;
    margin: 0.15rem 0;
    font-size: clamp(1.1rem, 2.2vw, 1.6rem);
    overflow-wrap: anywhere;
    font-variant-numeric: tabular-nums;
  }
  .metric-card small {
    font-size: 0.8rem;
  }
  .metric-card p {
    margin: 0;
  }
  .origin-layout {
    display: grid;
    grid-template-columns: minmax(0, 1.2fr) minmax(18rem, 0.8fr);
    gap: 1.5rem;
    align-items: start;
  }
  .origin-bars {
    display: grid;
    gap: 0.45rem;
  }
  .origin-bar-row {
    display: grid;
    grid-template-columns: minmax(4.3rem, 6rem) minmax(4rem, 1fr) minmax(
        9.5rem,
        auto
      );
    align-items: center;
    gap: 0.55rem;
    font-size: 0.83rem;
  }
  .origin-name {
    overflow-wrap: anywhere;
  }
  .bar-track {
    height: 0.7rem;
    overflow: hidden;
    border-radius: 99px;
    background: #edf1ed;
  }
  .bar-fill {
    display: block;
    height: 100%;
    min-width: 0.08rem;
    border-radius: inherit;
    background: #267149;
  }
  .origin-value {
    text-align: right;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .map-card {
    padding: 0.75rem;
    border: 1px solid var(--line);
    border-radius: 0.65rem;
    background: #f8faf7;
  }
  .origin-table-details {
    margin-top: 1rem;
  }
  .origin-table-details summary {
    width: fit-content;
    cursor: pointer;
    color: #1c5e3e;
    font-weight: 700;
  }
  .table-scroll {
    max-width: 100%;
    margin-top: 0.65rem;
    overflow-x: auto;
  }
  table {
    min-width: 28rem;
    font-size: 0.88rem;
    font-variant-numeric: tabular-nums;
  }
  caption {
    padding: 0.45rem;
    text-align: left;
    color: var(--muted);
  }
  .analysis-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 0.25rem 1rem;
    align-items: start;
  }
  .current-stat-row,
  .price-current,
  .decomposition-values {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 0.5rem;
  }
  .current-stat-row > div,
  .price-current > div,
  .decomposition-values > div {
    display: grid;
    gap: 0.1rem;
    padding: 0.55rem;
    border-radius: 0.45rem;
    background: #f5f8f4;
  }
  .current-stat-row span,
  .price-current span,
  .decomposition-values span {
    color: var(--muted);
    font-size: 0.78rem;
  }
  .current-stat-row strong,
  .price-current strong,
  .decomposition-values strong {
    font-variant-numeric: tabular-nums;
  }
  .monthly-chart {
    display: grid;
    grid-template-columns: repeat(12, minmax(1.3rem, 1fr));
    gap: 0.25rem;
    margin-top: 1rem;
  }
  .month-column {
    display: grid;
    grid-template-rows: 6rem auto;
    justify-items: center;
    gap: 0.25rem;
    color: var(--muted);
    font-size: 0.72rem;
  }
  .chart-bars {
    display: flex;
    align-items: end;
    justify-content: center;
    gap: 0.15rem;
    width: 100%;
    border-bottom: 1px solid #9aa99b;
  }
  .chart-bars > span {
    width: min(34%, 0.7rem);
    min-height: 1px;
    border-radius: 0.18rem 0.18rem 0 0;
  }
  .hhi-bar {
    background: #35795a;
  }
  .turnover-bar {
    background: #d69a36;
  }
  .legend {
    display: flex;
    gap: 1rem;
    margin-top: 0.5rem;
    font-size: 0.8rem;
  }
  .legend span {
    display: flex;
    align-items: center;
    gap: 0.35rem;
  }
  .legend i {
    display: inline-block;
    width: 0.75rem;
    height: 0.75rem;
    border-radius: 0.15rem;
  }
  .legend-hhi {
    background: #35795a;
  }
  .legend-turnover {
    background: #d69a36;
  }
  .price-current {
    grid-template-columns: repeat(3, minmax(0, 1fr));
    margin-bottom: 0.6rem;
  }
  .price-current strong {
    font-size: 1.15rem;
  }
  .compact-table table {
    min-width: 20rem;
  }
  .table-value-note {
    display: block;
    margin-top: 0.2rem;
    color: var(--muted);
    font-size: 0.75rem;
    line-height: 1.35;
  }
  .active-row th,
  .active-row td {
    background: #f1f7f2;
  }
  .decomposition-values {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
  .reason-note,
  .error-note {
    padding: 0.65rem 0.8rem;
    border-left: 3px solid #a26b17;
    background: #fff8e9;
  }
  .error-note {
    border-color: #b42318;
    background: #fff2f0;
  }
  .loading-note,
  .empty-state {
    color: var(--muted);
  }
  .action-button {
    padding: 0.5rem 0.8rem;
    border: 1px solid #34734f;
    border-radius: 0.45rem;
    color: #1f5938;
    background: #f5faf5;
    font-weight: 700;
  }
  .method-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 1rem;
    margin-top: 1rem;
  }
  .method-grid > div {
    padding: 1rem;
    border: 1px solid var(--line);
    border-radius: 0.65rem;
  }
  .method-grid h3 {
    font-size: 1rem;
  }
  .method-grid p,
  .method-grid ul {
    margin-bottom: 0;
    font-size: 0.88rem;
  }
  .method-grid ul {
    padding-left: 1.2rem;
  }
  .method-grid li + li {
    margin-top: 0.4rem;
  }
  code {
    overflow-wrap: anywhere;
  }
  .source-links {
    margin-top: 1rem;
    font-size: 0.88rem;
  }
  @media (max-width: 760px) {
    .calendar {
      grid-template-columns: repeat(4, minmax(4.5rem, 1fr));
    }
    .summary-grid {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .origin-layout,
    .analysis-grid,
    .method-grid {
      grid-template-columns: 1fr;
    }
    .map-card {
      min-width: 0;
    }
  }
  @media (max-width: 460px) {
    .paper {
      width: min(100% - 1.25rem, 76rem);
    }
    .selectors {
      grid-template-columns: 1fr;
    }
    .selection-note {
      grid-column: auto;
    }
    .calendar {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
    .origin-bar-row {
      grid-template-columns: 4rem minmax(2.5rem, 1fr);
      gap: 0.35rem;
    }
    .origin-value {
      grid-column: 2;
      text-align: left;
      font-size: 0.75rem;
    }
    .current-stat-row {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .price-current {
      grid-template-columns: 1fr;
    }
    .decomposition-values {
      grid-template-columns: 1fr;
    }
    .panel-heading {
      flex-direction: column;
    }
  }
</style>
