import { VITE_STORAGE_BASE_URL } from "#lib/paths.js";

export const FRESH_PRODUCE_LONGITUDINAL_PATH = `${VITE_STORAGE_BASE_URL}/fresh_produce_paper/2024/longitudinal`;

/** @typedef {{schema_version: number, years: number[], row_counts: Record<string, number>, threshold_sensitivity: Array<{year: number, coverage_threshold_percent: number, eligible_monthly_rows: number, total_monthly_rows: number}>}} LongitudinalManifest */
/** @typedef {{year: number, item_code: string, region_code: string, region_label: string, month: number, published_quantity_t: number|null, origin_quantity_sum_t: number, coverage_percent: number|null, eligible: boolean, hhi: number|null, top_origin_code: string|null, top_origin_label: string|null, top_origin_share: number|null, same_consumer_area_origin_share: number|null, weighted_origin_price_yen_per_kg: number|null, published_price_yen_per_kg: number|null, weighted_price_coverage_percent: number|null, weighted_price_eligible: boolean}} MonthlyRow */
/** @typedef {{year: number, item_code: string, region_code: string, months_eligible: number, annual_quantity_t: number, annual_hhi: number|null, mean_monthly_hhi: number|null, difference_annual_minus_monthly_mean: number|null}} AnnualRow */
/** @typedef {{year: number, item_code: string, region_code: string, month: number, hhi: number|null, top_origin_label: string|null, top_origin_share: number|null, top_origin_quantity_t: number|null, published_quantity_t: number|null, coverage_percent: number|null, same_consumer_area_origin_share: number|null, published_price_yen_per_kg: number|null, weighted_origin_price_yen_per_kg: number|null, weighted_price_coverage_percent: number|null, weighted_price_eligible: boolean, distance_from_leave_one_out_reference: number|null}} ComparisonRow */
/** @typedef {{year: number, item_code: string, region_code: string, to_month: number, composition_change_index: number|null, primary_origin_switched: boolean|null}} TransitionRow */
/** @typedef {{target_year: number, item_code: string, region_code: string, to_month: number, leave_one_out_reference_years: number[], leave_one_out_baseline_change_index: number|null, target_year_change_index: number|null, year_specific_deviation: number|null}} SeasonalRow */
/** @typedef {{year: number, item_code: string, origin_code: string, origin_label: string, quantity_t_all_primary_regions: number, share_of_primary_region_quantity: number, consumer_region_count: number, top_origin_region_count: number}} NetworkRow */
/** @typedef {{manifest: LongitudinalManifest, monthly: MonthlyRow[], annual: AnnualRow[], comparisons: ComparisonRow[], seasonal: SeasonalRow[], transitions: TransitionRow[], network: NetworkRow[]}} LongitudinalData */

/** @template T @param {string} name @param {AbortSignal | undefined} signal @returns {Promise<T>} */
async function fetchJson(name, signal) {
  const response = await fetch(`${FRESH_PRODUCE_LONGITUDINAL_PATH}/${name}.json`, { signal });
  if (!response.ok) throw new Error(`${name}.json HTTP ${response.status}`);
  return response.json();
}

/** @param {AbortSignal} [signal] @returns {Promise<LongitudinalData>} */
export async function fetchFreshProduceLongitudinal(signal) {
  const [manifest, monthly, annual, comparisons, seasonal, transitions, network] = await Promise.all([
    /** @type {Promise<LongitudinalManifest>} */ (fetchJson("manifest", signal)),
    /** @type {Promise<MonthlyRow[]>} */ (fetchJson("monthly_indicators", signal)),
    /** @type {Promise<AnnualRow[]>} */ (fetchJson("annual_diversity", signal)),
    /** @type {Promise<ComparisonRow[]>} */ (fetchJson("same_month_comparisons", signal)),
    /** @type {Promise<SeasonalRow[]>} */ (fetchJson("seasonal_summaries", signal)),
    /** @type {Promise<TransitionRow[]>} */ (fetchJson("transitions", signal)),
    /** @type {Promise<NetworkRow[]>} */ (fetchJson("supply_network", signal)),
  ]);
  if (
    manifest.schema_version !== 1 ||
    JSON.stringify(manifest.years) !== JSON.stringify([2021, 2022, 2023, 2024]) ||
    monthly.length !== manifest.row_counts.monthly_indicators ||
    annual.length !== manifest.row_counts.annual_diversity ||
    comparisons.length !== manifest.row_counts.same_month_comparisons ||
    seasonal.length !== manifest.row_counts.seasonal_summaries ||
    transitions.length !== manifest.row_counts.transitions ||
    network.length !== manifest.row_counts.supply_network
  ) {
    throw new Error("長期比較データの年・行数がmanifestと一致しません");
  }
  return { manifest, monthly, annual, comparisons, seasonal, transitions, network };
}
