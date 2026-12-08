import { VITE_STORAGE_BASE_URL } from "#lib/paths.js";

export const FRESH_PRODUCE_INDICATORS_PATH = `${VITE_STORAGE_BASE_URL}/fresh_produce_paper/2024/indicators`;
export const FRESH_PRODUCE_GEOJSON_PATH = `${VITE_STORAGE_BASE_URL}/prefectures/N03-20260101_prefecture_simplified.geojson`;

const EXPECTED_DICTIONARY_COUNTS = {
  regions: 12,
  months: 12,
};

/** @typedef {{code: string, label: string}} ItemOption */
/** @typedef {{code: string, label: string, is_subset: boolean}} RegionOption */
/** @typedef {{month: number}} MonthOption */
/** @typedef {{year: number, item_code: string, item_label: string, table_id: string, region_code: string, region_label: string, region_is_subset: boolean, month: number, published_quantity_t: number | null, origin_quantity_sum_t: number | null, origin_quantity_coverage_percent: number | null, origin_quantity_state_counts: Record<string, number>, supply_share_denominator_t: number | null, supply_share_eligible: boolean, supply_share_unavailable_reason: string | null, hhi: number | null, effective_origin_count: number | null, shannon_index: number | null, top_origin_label: string | null, top_origin_share: number | null, second_origin_code: string | null, second_origin_share: number | null, published_price_yen_per_kg: number | null, origin_weighted_price_yen_per_kg: number | null, weighted_price_eligible: boolean, weighted_price_unavailable_reason: string | null, weighted_price_quantity_share_of_published_percent: number | null}} MonthlyIndicator */
/** @typedef {{year: number, item_code: string, region_code: string, to_month: number, composition_change_index: number | null, primary_origin_switched: boolean | null, transition_eligible: boolean, unavailable_reason: string | null}} Transition */
/** @typedef {{year: number, item_code: string, item_label: string, table_id: string, region_code: string, region_label: string, month: number, origin_code: string, origin_label: string, quantity_t: number, share: number}} OriginShare */
/** @typedef {{year: number, item_code: string, region_code: string, to_month: number, common_origin_count: number | null, previous_common_quantity_share_of_published_percent: number | null, current_common_quantity_share_of_published_percent: number | null, weighted_price_change_yen_per_kg: number | null, within_origin_price_effect_yen_per_kg: number | null, composition_effect_yen_per_kg: number | null, additivity_error_yen_per_kg: number | null, decomposition_eligible: boolean, unavailable_reason: string | null}} PriceDecomposition */
/** @typedef {{schema_version: number, year: number, row_counts: {monthly_indicators: number, origin_shares: number, monthly_transitions: number, price_decompositions: number}, [key: string]: unknown}} IndicatorManifest */
/** @typedef {{manifest: IndicatorManifest, items: ItemOption[], regions: RegionOption[], months: MonthOption[], monthlyIndicators: MonthlyIndicator[], transitions: Transition[]}} FreshProduceBase */

/** @template T @param {string} name @param {AbortSignal} [signal] @returns {Promise<T>} */
async function fetchJson(name, signal) {
  const response = await fetch(
    `${FRESH_PRODUCE_INDICATORS_PATH}/${name}.json`,
    {
      signal,
    },
  );
  if (!response.ok) throw new Error(`${name}.json HTTP ${response.status}`);
  return response.json();
}

/** @param {AbortSignal} [signal] */
export async function fetchFreshProduceBase(signal) {
  const manifest = /** @type {IndicatorManifest} */ (
    await fetchJson("manifest", signal)
  );
  if (manifest.year !== 2024 || manifest.schema_version !== 1) {
    throw new Error("指標manifestの年または形式が想定と異なります");
  }
  /** @type {[ItemOption[], RegionOption[], MonthOption[], MonthlyIndicator[], Transition[]]} */
  const [items, regions, months, monthlyIndicators, transitions] =
    await Promise.all([
      /** @type {Promise<ItemOption[]>} */ (fetchJson("items", signal)),
      /** @type {Promise<RegionOption[]>} */ (fetchJson("regions", signal)),
      /** @type {Promise<MonthOption[]>} */ (fetchJson("months", signal)),
      /** @type {Promise<MonthlyIndicator[]>} */ (
        fetchJson("monthly_indicators", signal)
      ),
      /** @type {Promise<Transition[]>} */ (fetchJson("transitions", signal)),
    ]);

  if (
    regions.length !== EXPECTED_DICTIONARY_COUNTS.regions ||
    months.length !== EXPECTED_DICTIONARY_COUNTS.months ||
    monthlyIndicators.length !== manifest.row_counts.monthly_indicators ||
    transitions.length !== manifest.row_counts.monthly_transitions ||
    monthlyIndicators.some((row) => row.year !== 2024) ||
    transitions.some((row) => row.year !== 2024)
  ) {
    throw new Error("Phase 3 JSONの件数または対象年が想定と異なります");
  }

  return /** @type {FreshProduceBase} */ ({
    manifest,
    items,
    regions,
    months,
    monthlyIndicators,
    transitions,
  });
}

/** @typedef {{code: string, label: string, group: "vegetable"|"fruit", detail_available: boolean, analysis_kind: string, scope_note?: string}} ChapterItemOption */
/** @typedef {{n:number, mean:number|null, median:number|null, q1:number|null, q3:number|null}} ChapterStats */
/** @typedef {{eligible_month_count:number, total_month_count?:number, eligible_transition_count?:number, primary_origin_switch_count?:number, hhi:ChapterStats, top_origin_share?:ChapterStats, coverage_percent:ChapterStats, composition_change?:ChapterStats, mean_composition_change?:number|null, switch_rate?:number|null}} ChapterDistribution */
/** @typedef {{item_code:string, item_label:string, region_code:string, region_label:string, threshold:number, eligible_month_count:number, eligible_transition_count:number, hhi:ChapterStats, top_origin_share:ChapterStats, coverage_percent:ChapterStats, mean_composition_change:number|null, primary_origin_switch_count:number}} ItemRegionSummary */
/** @typedef {{item_code:string, item_label:string, region_code:string, region_label:string, median_coverage_percent:number|null, coverage_q1_percent:number|null, coverage_q3_percent:number|null, observed_month_count:number, coverage_observed_month_count:number, special_value_counts:Record<string,number>, thresholds:Record<string,{eligible_month_count:number,ineligible_month_count:number,ineligible_reasons:Record<string,number>}>}} EligibilityCell */
/** @typedef {{item_code:string, item_label:string, thresholds:Record<string,ChapterDistribution>}} ItemThresholdSummary */
/** @typedef {{threshold_percent:number, eligible_month_rows:number, total_month_rows:number, eligible_transition_rows:number, switch_count:number, equal_item_median_hhi:ChapterStats, equal_item_mean_composition_change:ChapterStats}} ThresholdSensitivity */
/** @typedef {{schema_version:number, year:number, items:ChapterItemOption[], regions:RegionOption[], months:MonthOption[], item_month_summaries:{item_code:string, item_label:string, months:{month:number, eligible_region_count:number, median_hhi:number|null, mean_hhi:number|null, eligible_transition_count:number, median_composition_change:number|null, mean_composition_change:number|null, primary_origin_switch_count:number}[]}[], detail_files:Record<string,string>, pending_items:{code:string,label:string,group:string,detail_available:boolean,reason:string}[], eligibility:EligibilityCell[], item_region_summaries:ItemRegionSummary[], item_threshold_summaries:ItemThresholdSummary[], threshold_sensitivity:ThresholdSensitivity[], selected_cases:{item_code:string,item_label:string,region_code?:string|null,region_label?:string|null,selection_reason:string}[]}} ChapterCatalog */
/** @typedef {{schema_version: number, year: number, item: ChapterItemOption & {analysis_kind: string}, regions: RegionOption[], monthly_indicators: MonthlyIndicator[], transitions: Transition[], origin_shares: OriginShare[]}} ChapterItemDetails */
/** @typedef {{schema_version:number,year:number,monthly_cells:{item_code:string,item_label:string,region_code:string,region_label:string,month:number,coverage_percent:number|null,thresholds:Record<string,{eligible:boolean,hhi:number|null,top_origin_share:number|null}>}[],transition_points:{item_code:string,item_label:string,region_code:string,region_label:string,to_month:number,change:number,switched:boolean,threshold:number}[],selected_cases:{item_code:string,item_label:string,selection_reason:string}[]}} ChapterAnalysis */

/** @param {AbortSignal} [signal] */
export async function fetchFreshProduceChapterCatalog(signal) {
  const catalog = /** @type {ChapterCatalog} */ (
    await fetchJson("catalog", signal)
  );
  if (
    catalog.schema_version !== 1 ||
    catalog.year !== 2024 ||
    !Array.isArray(catalog.items) ||
    !Array.isArray(catalog.item_month_summaries) ||
    !catalog.detail_files
  ) {
    throw new Error("第4章カタログの形式が想定と異なります");
  }
  return catalog;
}

/** @param {AbortSignal} [signal] @returns {Promise<ChapterAnalysis>} */
export async function fetchFreshProduceChapterAnalysis(signal) {
  const analysis = /** @type {ChapterAnalysis} */ (await fetchJson("chapter4_analysis", signal));
  if (
    analysis.schema_version !== 1 ||
    analysis.year !== 2024 ||
    !Array.isArray(analysis.transition_points) ||
    !Array.isArray(analysis.selected_cases)
  ) {
    throw new Error("第4章分析データの形式が想定と異なります");
  }
  return analysis;
}

/** @param {ChapterCatalog} catalog @param {string} itemCode @param {AbortSignal} [signal] */
export async function fetchFreshProduceChapterItem(catalog, itemCode, signal) {
  const path = catalog.detail_files[itemCode];
  if (!path || path.includes("..") || path.startsWith("/")) {
    throw new Error("選択品目の詳細データがカタログにありません");
  }
  const response = await fetch(`${FRESH_PRODUCE_INDICATORS_PATH}/${path}`, {
    signal,
  });
  if (!response.ok) throw new Error(`品目詳細データ HTTP ${response.status}`);
  const detail = /** @type {ChapterItemDetails} */ (await response.json());
  if (
    detail.schema_version !== 1 ||
    detail.year !== catalog.year ||
    detail.item?.code !== itemCode ||
    !Array.isArray(detail.regions) ||
    !Array.isArray(detail.monthly_indicators) ||
    !Array.isArray(detail.transitions) ||
    !Array.isArray(detail.origin_shares)
  ) {
    throw new Error("選択品目の詳細データ形式が想定と異なります");
  }
  return detail;
}

/** @param {IndicatorManifest} manifest @param {AbortSignal} [signal] */
export async function fetchFreshProduceOriginShares(manifest, signal) {
  const rows = /** @type {OriginShare[]} */ (
    await fetchJson("origin_shares", signal)
  );
  if (
    !Array.isArray(rows) ||
    rows.length !== manifest.row_counts.origin_shares ||
    rows.some((row) => row.year !== 2024 || typeof row.share !== "number")
  ) {
    throw new Error("産地別シェアJSONの件数または形式が想定と異なります");
  }
  return rows;
}

/** @param {IndicatorManifest} manifest @param {AbortSignal} [signal] */
export async function fetchFreshProducePriceDecompositions(manifest, signal) {
  const rows = /** @type {PriceDecomposition[]} */ (
    await fetchJson("price_decompositions", signal)
  );
  if (
    !Array.isArray(rows) ||
    rows.length !== manifest.row_counts.price_decompositions ||
    rows.some((row) => row.year !== 2024)
  ) {
    throw new Error("価格分解JSONの件数または形式が想定と異なります");
  }
  return rows;
}
