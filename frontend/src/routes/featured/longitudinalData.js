import { VITE_STORAGE_BASE_URL } from "#lib/paths.js";

export const FRESH_PRODUCE_LONGITUDINAL_PATH = `${VITE_STORAGE_BASE_URL}/fresh_produce_paper/2024/longitudinal`;

/** @typedef {{schema_version: number, years: number[], row_counts: Record<string, number>, threshold_sensitivity: Array<{year: number, coverage_threshold_percent: number, eligible_monthly_rows: number, total_monthly_rows: number}>}} LongitudinalManifest */
/** @typedef {{year: number, item_code: string, region_code: string, region_label: string, month: number, published_quantity_t: number|null, origin_quantity_sum_t: number, coverage_percent: number|null, eligible: boolean, hhi: number|null, top_origin_code: string|null, top_origin_label: string|null, top_origin_share: number|null, same_consumer_area_origin_share: number|null, weighted_origin_price_yen_per_kg: number|null, published_price_yen_per_kg: number|null, weighted_price_coverage_percent: number|null, weighted_price_eligible: boolean}} MonthlyRow */
/** @typedef {{year: number, item_code: string, region_code: string, months_eligible: number, annual_quantity_t: number, annual_hhi: number|null, mean_monthly_hhi: number|null, difference_annual_minus_monthly_mean: number|null}} AnnualRow */
/** @typedef {{year: number, item_code: string, region_code: string, month: number, hhi: number|null, top_origin_label: string|null, top_origin_share: number|null, top_origin_quantity_t: number|null, published_quantity_t: number|null, coverage_percent: number|null, same_consumer_area_origin_share: number|null, published_price_yen_per_kg: number|null, weighted_origin_price_yen_per_kg: number|null, weighted_price_coverage_percent: number|null, weighted_price_eligible: boolean, distance_from_leave_one_out_reference: number|null}} ComparisonRow */
/** @typedef {{year: number, item_code: string, region_code: string, to_month: number, composition_change_index: number|null, primary_origin_switched: boolean|null}} TransitionRow */
/** @typedef {{target_year: number, item_code: string, region_code: string, to_month: number, leave_one_out_reference_years: number[], leave_one_out_baseline_change_index: number|null, target_year_change_index: number|null, year_specific_deviation: number|null}} SeasonalRow */
/** @typedef {{year: number, item_code: string, origin_code: string, origin_label: string, quantity_t_all_primary_regions: number, share_of_primary_region_quantity: number, consumer_region_count: number, top_origin_region_count: number}} NetworkRow */
/** @typedef {{schema_version: number, phase: number, years: number[], primary_years: number[], row_counts: {same_month_comparisons: number, monthly_stability: number, stability_transitions: number, switch_comparisons: number, price_decompositions: number}, switch_comparison_overall: Array<{switch_status: boolean, transition_count: number, price_absolute_percent_change: {n: number, median: number|null, q1: number|null, q3: number|null}, quantity_absolute_percent_change: {n: number, median: number|null, q1: number|null, q3: number|null}}>, composition_change_relationships: Array<{y: string, n: number, pearson: number|null, spearman: number|null}>, decomposition_coverage_sensitivity: Array<{coverage_threshold_percent: number, eligible_decomposition_count: number, mean_within_origin_price_effect_yen_per_kg: number|null, mean_composition_effect_yen_per_kg: number|null, median_absolute_within_origin_price_effect_yen_per_kg: number|null, median_absolute_composition_effect_yen_per_kg: number|null}>, panel_models: Array<{outcome: string, predictors: string[], n: number, item_region_clusters: number, coefficients: Array<{term: string, coefficient: number, ci95_low: number, ci95_high: number}>}>}} Phase6Manifest */
/** @typedef {{year: number, item_code: string, region_code: string, month: number, published_price_yen_per_kg: number|null, published_quantity_t: number|null, price_reference_mean_yen_per_kg: number|null, price_reference_years: number[], price_reference_observations: number, price_deviation_yen_per_kg: number|null, price_deviation_percent: number|null, quantity_reference_mean_t: number|null, quantity_reference_years: number[], quantity_reference_observations: number, quantity_deviation_t: number|null, quantity_deviation_percent: number|null}} Phase6SameMonthRow */
/** @typedef {{year: number, item_code: string, region_code: string, month: number, published_quantity_t: number|null, coverage_percent: number|null, hhi: number|null, top_origin_label: string|null, top_origin_share: number|null, published_price_yen_per_kg: number|null, weighted_origin_price_yen_per_kg: number|null, weighted_price_coverage_percent: number|null}} Phase6MonthlyRow */
/** @typedef {{year: number, item_code: string, region_code: string, region_label: string, from_month: number, to_month: number, transition_eligible_95_percent: boolean, composition_change_index: number|null, primary_origin_switched: boolean|null, previous_hhi: number|null, current_hhi: number|null, hhi_change: number|null, public_price_change_yen_per_kg: number|null, public_price_change_percent: number|null, absolute_public_price_change_percent: number|null, public_quantity_change_t: number|null, public_quantity_change_percent: number|null, absolute_public_quantity_change_percent: number|null, quantity_change_direction: string|null, price_change_eligible: boolean, quantity_change_eligible: boolean, decomposition_eligible: boolean}} Phase6TransitionRow */
/** @typedef {{year: number, item_code: string, region_code: string, from_month: number, to_month: number, public_price_previous_yen_per_kg: number|null, public_price_current_yen_per_kg: number|null, public_price_change_yen_per_kg: number|null, public_price_change_percent: number|null, public_quantity_previous_t: number|null, public_quantity_current_t: number|null, public_quantity_change_t: number|null, public_quantity_change_percent: number|null, common_origin_count: number, previous_common_quantity_t: number, current_common_quantity_t: number, previous_common_coverage_percent: number|null, current_common_coverage_percent: number|null, previous_common_weighted_price_yen_per_kg: number|null, current_common_weighted_price_yen_per_kg: number|null, common_weighted_price_change_yen_per_kg: number|null, within_origin_price_effect_yen_per_kg: number|null, composition_effect_yen_per_kg: number|null, additivity_error_yen_per_kg: number|null, decomposition_eligible: boolean, unavailable_reason: string|null}} Phase6DecompositionRow */
/** @typedef {{manifest: LongitudinalManifest, monthly: MonthlyRow[], annual: AnnualRow[], comparisons: ComparisonRow[], seasonal: SeasonalRow[], transitions: TransitionRow[], network: NetworkRow[], phase6Manifest: Phase6Manifest, phase6SameMonth: Phase6SameMonthRow[], phase6Monthly: Phase6MonthlyRow[], phase6Transitions: Phase6TransitionRow[], phase6SwitchComparisons: Array<Record<string, any>>, phase6Decompositions: Phase6DecompositionRow[]}} LongitudinalData */

/** @template T @param {string} name @param {AbortSignal | undefined} signal @returns {Promise<T>} */
async function fetchJson(name, signal) {
  const response = await fetch(`${FRESH_PRODUCE_LONGITUDINAL_PATH}/${name}.json`, { signal, cache: "no-store" });
  if (!response.ok) throw new Error(`${name}.json HTTP ${response.status}`);
  return response.json();
}

/** @param {AbortSignal} [signal] @returns {Promise<LongitudinalData>} */
export async function fetchFreshProduceLongitudinal(signal) {
  const [manifest, monthly, annual, comparisons, seasonal, transitions, network, phase6Manifest, phase6SameMonth, phase6Monthly, phase6Transitions, phase6SwitchComparisons, phase6Decompositions] = await Promise.all([
    /** @type {Promise<LongitudinalManifest>} */ (fetchJson("manifest", signal)),
    /** @type {Promise<MonthlyRow[]>} */ (fetchJson("monthly_indicators", signal)),
    /** @type {Promise<AnnualRow[]>} */ (fetchJson("annual_diversity", signal)),
    /** @type {Promise<ComparisonRow[]>} */ (fetchJson("same_month_comparisons", signal)),
    /** @type {Promise<SeasonalRow[]>} */ (fetchJson("seasonal_summaries", signal)),
    /** @type {Promise<TransitionRow[]>} */ (fetchJson("transitions", signal)),
    /** @type {Promise<NetworkRow[]>} */ (fetchJson("supply_network", signal)),
    /** @type {Promise<Phase6Manifest>} */ (fetchJson("phase6_manifest", signal)),
    /** @type {Promise<Phase6SameMonthRow[]>} */ (fetchJson("phase6_same_month_comparisons", signal)),
    /** @type {Promise<Phase6MonthlyRow[]>} */ (fetchJson("phase6_monthly_stability", signal)),
    /** @type {Promise<Phase6TransitionRow[]>} */ (fetchJson("phase6_stability_transitions", signal)),
    /** @type {Promise<Array<Record<string, any>>>} */ (fetchJson("phase6_switch_comparisons", signal)),
    /** @type {Promise<Phase6DecompositionRow[]>} */ (fetchJson("phase6_price_decompositions", signal)),
  ]);
  const mismatches = [];
  const expectedYears = [2021, 2022, 2023, 2024];
  if (manifest.schema_version !== 1) mismatches.push(`Phase 5 manifest schema=${manifest.schema_version}`);
  if (JSON.stringify(manifest.years) !== JSON.stringify(expectedYears)) mismatches.push(`Phase 5 years=${JSON.stringify(manifest.years)}`);
  if (phase6Manifest.schema_version !== 1 || phase6Manifest.phase !== 6) mismatches.push(`Phase 6 manifest schema/phase=${phase6Manifest.schema_version}/${phase6Manifest.phase}`);
  if (JSON.stringify(phase6Manifest.years) !== JSON.stringify(expectedYears)) mismatches.push(`Phase 6 years=${JSON.stringify(phase6Manifest.years)}`);
  if (JSON.stringify(phase6Manifest.primary_years) !== JSON.stringify([2022, 2023, 2024])) mismatches.push(`Phase 6 primary years=${JSON.stringify(phase6Manifest.primary_years)}`);
  const rowCounts = [
    ["monthly_indicators", monthly.length, manifest.row_counts.monthly_indicators],
    ["annual_diversity", annual.length, manifest.row_counts.annual_diversity],
    ["same_month_comparisons", comparisons.length, manifest.row_counts.same_month_comparisons],
    ["seasonal_summaries", seasonal.length, manifest.row_counts.seasonal_summaries],
    ["transitions", transitions.length, manifest.row_counts.transitions],
    ["supply_network", network.length, manifest.row_counts.supply_network],
    ["phase6_same_month_comparisons", phase6SameMonth.length, phase6Manifest.row_counts.same_month_comparisons],
    ["phase6_monthly_stability", phase6Monthly.length, phase6Manifest.row_counts.monthly_stability],
    ["phase6_stability_transitions", phase6Transitions.length, phase6Manifest.row_counts.stability_transitions],
    ["phase6_switch_comparisons", phase6SwitchComparisons.length, phase6Manifest.row_counts.switch_comparisons],
    ["phase6_price_decompositions", phase6Decompositions.length, phase6Manifest.row_counts.price_decompositions],
  ];
  for (const [name, actual, expected] of rowCounts) {
    if (typeof expected !== "number" || actual !== expected) mismatches.push(`${name}: ${actual}/${expected ?? "manifest未記録"}`);
  }
  if (mismatches.length) {
    throw new Error(`比較データがmanifestと一致しません（${mismatches.join("、")}）。Phase 5と6を順に再生成し、longitudinalのJSON一式を再公開してください。`);
  }
  return { manifest, monthly, annual, comparisons, seasonal, transitions, network, phase6Manifest, phase6SameMonth, phase6Monthly, phase6Transitions, phase6SwitchComparisons, phase6Decompositions };
}
