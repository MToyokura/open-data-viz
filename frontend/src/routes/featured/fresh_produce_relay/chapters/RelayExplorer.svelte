<script>
  import { onMount } from "svelte";
  import {
    fetchFreshProduceBase,
    fetchFreshProduceOriginShares,
  } from "../freshProduceData.js";

  /** @typedef {Awaited<ReturnType<typeof fetchFreshProduceBase>>} BaseData */
  /** @typedef {Awaited<ReturnType<typeof fetchFreshProduceOriginShares>>} OriginShares */

  /** @type {{ itemRegionResults: { item: string, cells: [string, string, string, number, string][] }[] }} */
  let { itemRegionResults } = $props();

  let data = $state.raw(/** @type {BaseData | null} */ (null));
  let origins = $state.raw(/** @type {OriginShares} */ ([]));
  let failed = $state(false);
  let item = $state("veg-01");
  let region = $state("1001");
  let month = $state(12);

  const months = $derived(
    data?.monthlyIndicators
      .filter((row) => row.item_code === item && row.region_code === region)
      .sort((a, b) => a.month - b.month) ?? [],
  );
  const current = $derived(months.find((row) => row.month === month));
  const annualSummary = $derived(
    itemRegionResults
      .find(({ item: label }) => label === current?.item_label)
      ?.cells.find(([label]) => label === current?.region_label),
  );
  const previous = $derived(months.find((row) => row.month === month - 1));
  const transition = $derived(
    data?.transitions.find(
      (row) =>
        row.item_code === item &&
        row.region_code === region &&
        row.to_month === month,
    ),
  );
  const shares = $derived.by(() => {
    const selected = origins.filter(
      (row) => row.item_code === item && row.region_code === region,
    );
    const currentShares = new Map(
      selected
        .filter((row) => row.month === month)
        .map((row) => [row.origin_code, row]),
    );
    const previousShares = new Map(
      selected
        .filter((row) => row.month === month - 1)
        .map((row) => [row.origin_code, row]),
    );
    const combined = new Map([...previousShares, ...currentShares]);
    return [...combined]
      .map(([code, row]) => ({
        code,
        label: row.origin_label,
        current: currentShares.get(code)?.share ?? 0,
        previous: previousShares.get(code)?.share ?? 0,
      }))
      .sort(
        (a, b) =>
          Math.max(b.current, b.previous) - Math.max(a.current, a.previous),
      );
  });

  onMount(() => {
    const controller = new AbortController();
    void load(controller.signal);
    return () => controller.abort();
  });

  /** @param {AbortSignal} signal */
  async function load(signal) {
    try {
      const base = await fetchFreshProduceBase(signal);
      origins = await fetchFreshProduceOriginShares(base.manifest, signal);
      data = base;
    } catch {
      if (!signal.aborted) failed = true;
    }
  }

  /** @param {number | null | undefined} value */
  function percent(value) {
    return value == null ? "—" : `${(100 * value).toFixed(1)}%`;
  }
</script>

<figure aria-labelledby="relay-explorer-caption">
  <figcaption id="relay-explorer-caption">
    図4-1 品目・消費地域別の産地リレー（2024年）
  </figcaption>
  {#if failed}
    <p role="status">
      図のデータを取得できませんでした。品目・消費地域別の年間結果は表4-4で確認できます。
    </p>
  {:else if data}
    <div class="controls">
      <label>
        品目
        <select bind:value={item}>
          {#each data.items as option (option.code)}
            <option value={option.code}>{option.label}</option>
          {/each}
        </select>
      </label>
      <label>
        消費地域
        <select bind:value={region}>
          {#each data.regions.filter((option) => !option.is_subset) as option (option.code)}
            <option value={option.code}>{option.label}</option>
          {/each}
        </select>
      </label>
    </div>

    {#if annualSummary}
      <div class="details" aria-live="polite">
        <h3>
          {current?.item_label}・{current?.region_label}の年間集計（2024年）
        </h3>
        <dl>
          <div>
            <dt>月間HHIの平均</dt>
            <dd>{annualSummary[1]}</dd>
          </div>
          <div>
            <dt>年間HHI</dt>
            <dd>{annualSummary[2]}</dd>
          </div>
          <div>
            <dt>主要産地の切替</dt>
            <dd>{annualSummary[3]}回</dd>
          </div>
          <div>
            <dt>切替時の構成重複度（中央値）</dt>
            <dd>{annualSummary[4]}</dd>
          </div>
        </dl>
      </div>
    {/if}

    <p class="chart-label" id="relay-month-chart">
      月別HHI（0〜1）。月を選ぶと産地別シェアが更新されます。
    </p>
    <div class="months" role="group" aria-labelledby="relay-month-chart">
      {#each months as row (row.month)}
        <button
          type="button"
          aria-pressed={month === row.month}
          aria-label={`${row.month}月、HHI ${row.hhi?.toFixed(3) ?? "欠測"}`}
          onclick={() => (month = row.month)}
        >
          <span class="bar-track" aria-hidden="true">
            <span class="bar" style:--height={percent(row.hhi ?? 0)}></span>
          </span>
          {row.month}月
        </button>
      {/each}
    </div>

    <div class="details" aria-live="polite">
      <h3>{current?.item_label}・{current?.region_label}の{month}月</h3>
      <dl>
        <div>
          <dt>当月のHHI</dt>
          <dd>{current?.hhi?.toFixed(3) ?? "—"}</dd>
        </div>
        <div>
          <dt>公表卸売数量</dt>
          <dd>
            {current?.published_quantity_t?.toLocaleString("ja-JP") ?? "—"} トン
          </dd>
        </div>
        <div>
          <dt>首位産地</dt>
          <dd>
            {current?.top_origin_label ?? "—"}（{percent(
              current?.top_origin_share,
            )}）
          </dd>
        </div>
        {#if transition?.transition_eligible && transition.composition_change_index != null}
          <div>
            <dt>前月との構成重複度</dt>
            <dd>{(1 - transition.composition_change_index).toFixed(3)}</dd>
          </div>
          <div>
            <dt>首位の切替</dt>
            <dd>
              {transition.primary_origin_switched
                ? `${previous?.top_origin_label} → ${current?.top_origin_label}`
                : "なし"}
            </dd>
          </div>
        {:else if month === 1}
          <div>
            <dt>前月比較</dt>
            <dd>年内の比較対象月なし</dd>
          </div>
        {/if}
      </dl>
    </div>

    <div class="table-scroll">
      <table>
        <caption>産地別の数量シェア（正の表示数量がない月は0%）</caption>
        <thead>
          <tr>
            <th scope="col">産地</th>
            {#if previous}<th scope="col">{previous.month}月</th>{/if}
            <th scope="col">{month}月</th>
          </tr>
        </thead>
        <tbody>
          {#each shares as row (row.code)}
            <tr>
              <th scope="row">{row.label}</th>
              {#if previous}
                <td
                  ><meter
                    aria-label={`${row.label}の${previous.month}月の数量シェア`}
                    min="0"
                    max="1"
                    value={row.previous}
                  ></meter>
                  {percent(row.previous)}</td
                >
              {/if}
              <td
                ><meter
                  aria-label={`${row.label}の${month}月の数量シェア`}
                  min="0"
                  max="1"
                  value={row.current}
                ></meter>
                {percent(row.current)}</td
              >
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {:else}
    <p role="status">図のデータを読み込んでいます。</p>
  {/if}
</figure>

<style>
  figure {
    margin: 1.5rem 0;
    padding: clamp(0.75rem, 3vw, 1.25rem);
    border: 1px solid #94a3b8;
    border-radius: 0.5rem;
  }

  figcaption,
  caption {
    font-weight: 600;
    text-align: left;
  }

  .controls,
  dl {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem 1.5rem;
    margin-block: 1rem;
  }

  label {
    display: grid;
    gap: 0.25rem;
  }

  select,
  button {
    font: inherit;
    color: inherit;
  }

  select {
    padding: 0.25rem;
  }

  .months {
    display: grid;
    grid-template-columns: repeat(12, minmax(2.5rem, 1fr));
    gap: 0.2rem;
    overflow-x: auto;
    padding: 0.25rem;
  }

  button {
    display: grid;
    gap: 0.3rem;
    justify-items: center;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 0.25rem;
    padding: 0.25rem 0;
    font-size: 0.875rem;
    cursor: pointer;
  }

  button[aria-pressed="true"] {
    border-color: currentColor;
    font-weight: 700;
  }

  .bar-track {
    position: relative;
    width: 60%;
    height: 5rem;
    border-bottom: 1px solid #94a3b8;
  }

  .bar {
    position: absolute;
    inset: auto 0 0;
    height: var(--height);
    background: #168074;
  }

  button[aria-pressed="true"] .bar {
    background: #2563eb;
  }

  .details {
    margin-block: 1rem;
  }

  h3 {
    margin-block: 0.75rem 0;
    font-size: 1rem;
  }

  dt {
    font-size: 0.875rem;
  }

  dd {
    margin: 0;
    font-weight: 600;
  }

  .table-scroll {
    max-height: 19rem;
    overflow: auto;
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-variant-numeric: tabular-nums;
  }

  th,
  td {
    padding: 0.25rem 0.5rem;
    border-bottom: 1px solid #cbd5e1;
    text-align: right;
    white-space: nowrap;
  }

  th:first-child {
    text-align: left;
  }

  meter {
    width: clamp(2rem, 10vw, 5rem);
  }
</style>
