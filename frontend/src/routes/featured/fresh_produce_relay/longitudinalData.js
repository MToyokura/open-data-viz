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
/** @typedef {{schema_version: number, phase: number, years: number[], row_counts: {market_monthly: number, market_comparisons: number, market_pair_price_comparable: number, market_pair_quantity_comparable: number, origin_overlap: number, origin_overlap_eligible: number, origin_overlap_with_comparable_prices: number, origin_overlap_with_both_eligible_and_prices: number}, market_comparison_status: {status: string, candidate_market: string, candidate_table_id: string, source_url: string, api_fetch_attempt: string, comparison_rows: number, comparison_years: number[], reason: string}, market_pair_methods: {price_level_correlation: number|null, price_level_n: number, log_return_correlation: number|null, log_return_n: number, same_month_year_over_year_log_change_correlation: number|null, same_month_year_over_year_n: number, month_demeaned_log_price_correlation: number|null, month_demeaned_log_price_n: number}, market_size_stability: {results: {sapporo_quantity_by_year_t: Record<string, number>, ota_quantity_by_year_t: Record<string, number>, sapporo_mean_absolute_monthly_log_return: number|null, ota_mean_absolute_monthly_log_return: number|null}, interpretation: string}, integration_assessment: {status: string, reason: string, needed: string}, limitations: string[]}} Phase7Manifest */
/** @typedef {{year: number, month: number, item_code: string, item_label: string, market_id: string, market_label: string, table_id: string, quantity_t: number|null, quantity_state: string, quantity_raw: string|null, price_yen_per_kg: number|null, price_state: string, price_raw: string|null, price_difference_a_minus_b_yen_per_kg: number|null, absolute_log_price_difference: number|null, ota_quantity_t: number|null, ota_price_yen_per_kg: number|null, ota_table_id: string}} Phase7MarketRow */
/** @typedef {{year: number, month: number, item_code: string, item_label: string, region_a_code: string, region_a_label: string, region_b_code: string, region_b_label: string, overlap_coefficient: number|null, eligible: boolean, unavailable_reason: string|null, coverage_a_percent: number|null, coverage_b_percent: number|null, quantity_a_t: number|null, quantity_b_t: number|null, price_a_yen_per_kg: number|null, price_b_yen_per_kg: number|null, price_difference_a_minus_b_yen_per_kg: number|null, absolute_log_price_difference: number|null, price_comparable: boolean, common_origins: Array<{origin_code: string, origin_label: string, share_a: number, share_b: number, shared_share: number}>}} Phase7OverlapRow */
/** @typedef {{schema_version: number, phase: number, years: number[], row_counts: {monthly_resilience: number, eligible_monthly_resilience: number, primary_decline_event_months: number, primary_decline_origins: number, event_sensitivity_rows: number, recovery_episodes: number, region_pair_months: number, scenario_rows: number}, baseline: Record<string, any>, event_definition: Record<string, any>, metrics: Record<string, any>, event_sensitivity: Array<Record<string, any>>, recovery_summary: Record<string, any>, region_pair_summary: Array<Record<string, any>>, selected_region_pairs: Array<Record<string, any>>, interpretation_limits: string[]}} Phase8Manifest */
/** @typedef {{year: number, item_code: string, region_code: string, region_label: string, month: number, reference_years: number[], target_published_quantity_t: number|null, baseline_published_quantity_t: number|null, public_quantity_ratio: number|null, target_coverage_percent: number|null, coverage_eligible: boolean, eligible: boolean, unavailable_reason: string|null, aligned_origin_count: number, excluded_origin_count: number, aligned_baseline_origin_quantity_t: number|null, aligned_actual_origin_quantity_t: number|null, origin_quantity_ratio: number|null, excluded_origins: Array<Record<string, any>>}} Phase8MonthRow */
/** @typedef {{year: number, item_code: string, month: number, pair_type: string, region_a_code: string, region_a_label: string, region_b_code: string, region_b_label: string, mean_phase7_overlap: number, eligible: boolean, baseline_overlap_coefficient: number|null, public_quantity_ratio_a: number|null, public_quantity_ratio_b: number|null, public_both_below_95_percent: boolean|null, common_origins_declined_20_percent_in_both_regions: number, common_origins: Array<{origin_code: string, origin_label: string, shared_baseline_share: number}>}} Phase8PairRow */
/** @typedef {{manifest: Phase8Manifest|null, monthlyResilience: Phase8MonthRow[], declineEvents: Array<Record<string, any>>, sensitivity: Array<Record<string, any>>, recoveryEpisodes: Array<Record<string, any>>, regionPairs: Phase8PairRow[], scenarios: Array<Record<string, any>>, error: string}} Phase8Data */
/** @typedef {{year: number, item_code: string, region_code: string, month: number, published_price_yen_per_kg: number|null, published_quantity_t: number|null, price_reference_mean_yen_per_kg: number|null, price_reference_years: number[], price_reference_observations: number, price_deviation_yen_per_kg: number|null, price_deviation_percent: number|null, quantity_reference_mean_t: number|null, quantity_reference_years: number[], quantity_reference_observations: number, quantity_deviation_t: number|null, quantity_deviation_percent: number|null}} Phase6SameMonthRow */
/** @typedef {{year: number, item_code: string, region_code: string, month: number, published_quantity_t: number|null, coverage_percent: number|null, hhi: number|null, top_origin_label: string|null, top_origin_share: number|null, published_price_yen_per_kg: number|null, weighted_origin_price_yen_per_kg: number|null, weighted_price_coverage_percent: number|null}} Phase6MonthlyRow */
/** @typedef {{year: number, item_code: string, region_code: string, region_label: string, from_month: number, to_month: number, transition_eligible_95_percent: boolean, composition_change_index: number|null, primary_origin_switched: boolean|null, previous_hhi: number|null, current_hhi: number|null, hhi_change: number|null, public_price_change_yen_per_kg: number|null, public_price_change_percent: number|null, absolute_public_price_change_percent: number|null, public_quantity_change_t: number|null, public_quantity_change_percent: number|null, absolute_public_quantity_change_percent: number|null, quantity_change_direction: string|null, price_change_eligible: boolean, quantity_change_eligible: boolean, decomposition_eligible: boolean}} Phase6TransitionRow */
/** @typedef {{year: number, item_code: string, region_code: string, from_month: number, to_month: number, public_price_previous_yen_per_kg: number|null, public_price_current_yen_per_kg: number|null, public_price_change_yen_per_kg: number|null, public_price_change_percent: number|null, public_quantity_previous_t: number|null, public_quantity_current_t: number|null, public_quantity_change_t: number|null, public_quantity_change_percent: number|null, common_origin_count: number, previous_common_quantity_t: number, current_common_quantity_t: number, previous_common_coverage_percent: number|null, current_common_coverage_percent: number|null, previous_common_weighted_price_yen_per_kg: number|null, current_common_weighted_price_yen_per_kg: number|null, common_weighted_price_change_yen_per_kg: number|null, within_origin_price_effect_yen_per_kg: number|null, composition_effect_yen_per_kg: number|null, additivity_error_yen_per_kg: number|null, decomposition_eligible: boolean, unavailable_reason: string|null}} Phase6DecompositionRow */
/** @typedef {{manifest: LongitudinalManifest, monthly: MonthlyRow[], annual: AnnualRow[], comparisons: ComparisonRow[], seasonal: SeasonalRow[], transitions: TransitionRow[], network: NetworkRow[], phase6Manifest: Phase6Manifest, phase6SameMonth: Phase6SameMonthRow[], phase6Monthly: Phase6MonthlyRow[], phase6Transitions: Phase6TransitionRow[], phase6SwitchComparisons: Array<Record<string, any>>, phase6Decompositions: Phase6DecompositionRow[], phase7Manifest: Phase7Manifest|null, phase7Error: string, phase7MarketMonthly: Phase7MarketRow[], phase7MarketComparisons: Array<Record<string, any>>, phase7OriginOverlap: Phase7OverlapRow[]}} LongitudinalData */
/** @typedef {{year:number, item_code:string, item_label:string, region_code:string, region_label:string, month:number, published_quantity_t:number|null, origin_quantity_sum_t:number, coverage_percent:number|null, eligible:boolean, origin_quantity_value_state_counts:Record<string,number>, hhi:number|null, top_origin_label:string|null, top_origin_share:number|null, table_id:string}} Chapter4HistoricalMonth */
/** @typedef {{year:number, item_code:string, item_label:string, region_code:string, region_label:string, month:number, origin_code:string, origin_label:string, quantity_t:number, share:number, eligible:boolean, coverage_percent:number|null, table_id:string}} Chapter4HistoricalOrigin */
/** @typedef {{manifest:LongitudinalManifest,monthly:Chapter4HistoricalMonth[],originShares:Chapter4HistoricalOrigin[]}} Chapter4History */

/** @template T @param {string} name @param {AbortSignal | undefined} signal @returns {Promise<T>} */
async function fetchJson(name, signal) {
  const response = await fetch(`${FRESH_PRODUCE_LONGITUDINAL_PATH}/${name}.json`, { signal, cache: "no-store" });
  if (!response.ok) throw new Error(`${name}.json HTTP ${response.status}`);
  return response.json();
}

/** @param {AbortSignal} [signal] @returns {Promise<Chapter4History>} */
export async function fetchFreshProduceChapter4History(signal) {
  const [manifest, monthly, originShares] = await Promise.all([
    /** @type {Promise<LongitudinalManifest>} */ (fetchJson("manifest", signal)),
    /** @type {Promise<Chapter4HistoricalMonth[]>} */ (fetchJson("monthly_indicators", signal)),
    /** @type {Promise<Chapter4HistoricalOrigin[]>} */ (fetchJson("origin_shares", signal)),
  ]);
  if (
    manifest.schema_version !== 1 ||
    JSON.stringify(manifest.years) !== JSON.stringify([2021, 2022, 2023, 2024]) ||
    monthly.length !== manifest.row_counts.monthly_indicators ||
    originShares.length !== manifest.row_counts.origin_shares ||
    monthly.some((row) => !manifest.years.includes(row.year)) ||
    originShares.some((row) => !manifest.years.includes(row.year))
  ) {
    throw new Error("第4章の年度別データがmanifestと一致しません");
  }
  return { manifest, monthly, originShares };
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
  /** @type {Phase7Manifest|null} */ let phase7Manifest = null;
  /** @type {Phase7MarketRow[]} */ let phase7MarketMonthly = [];
  /** @type {Array<Record<string, any>>} */ let phase7MarketComparisons = [];
  /** @type {Phase7OverlapRow[]} */ let phase7OriginOverlap = [];
  let phase7Error = "";
  try {
    [phase7Manifest, phase7MarketMonthly, phase7MarketComparisons, phase7OriginOverlap] = await Promise.all([
      /** @type {Promise<Phase7Manifest>} */ (fetchJson("phase7_manifest", signal)),
      /** @type {Promise<Phase7MarketRow[]>} */ (fetchJson("phase7_market_monthly", signal)),
      /** @type {Promise<Array<Record<string, any>>>} */ (fetchJson("phase7_market_comparisons", signal)),
      /** @type {Promise<Phase7OverlapRow[]>} */ (fetchJson("phase7_origin_overlap", signal)),
    ]);
    const phase7Mismatches = [];
    if (phase7Manifest.schema_version !== 1 || phase7Manifest.phase !== 7) phase7Mismatches.push(`manifest schema/phase=${phase7Manifest.schema_version}/${phase7Manifest.phase}`);
    if (JSON.stringify(phase7Manifest.years) !== JSON.stringify([2022, 2023, 2024])) phase7Mismatches.push(`years=${JSON.stringify(phase7Manifest.years)}`);
    if (typeof phase7Manifest.integration_assessment?.needed !== "string") {
      phase7Mismatches.push("integration_assessment.needed がmanifestにありません");
    }
    const phase7Counts = [
      ["phase7_market_monthly", phase7MarketMonthly.length, phase7Manifest.row_counts.market_monthly],
      ["phase7_market_comparisons", phase7MarketComparisons.length, phase7Manifest.row_counts.market_comparisons],
      ["phase7_origin_overlap", phase7OriginOverlap.length, phase7Manifest.row_counts.origin_overlap],
      ["phase7_origin_overlap_eligible", phase7OriginOverlap.filter((row) => row.eligible).length, phase7Manifest.row_counts.origin_overlap_eligible],
      ["phase7_origin_overlap_with_comparable_prices", phase7OriginOverlap.filter((row) => row.price_comparable).length, phase7Manifest.row_counts.origin_overlap_with_comparable_prices],
      ["phase7_origin_overlap_with_both_eligible_and_prices", phase7OriginOverlap.filter((row) => row.eligible && row.price_comparable).length, phase7Manifest.row_counts.origin_overlap_with_both_eligible_and_prices],
    ];
    for (const [name, actual, expected] of phase7Counts) {
      if (typeof expected !== "number" || actual !== expected) phase7Mismatches.push(`${name}: ${actual}/${expected ?? "manifest未記録"}`);
    }
    if (phase7Mismatches.length) throw new Error(phase7Mismatches.join("、"));
  } catch (cause) {
    if (cause instanceof DOMException && cause.name === "AbortError") throw cause;
    phase7Manifest = null;
    phase7MarketMonthly = [];
    phase7MarketComparisons = [];
    phase7OriginOverlap = [];
    phase7Error = cause instanceof Error ? cause.message : String(cause);
  }
  return { manifest, monthly, annual, comparisons, seasonal, transitions, network, phase6Manifest, phase6SameMonth, phase6Monthly, phase6Transitions, phase6SwitchComparisons, phase6Decompositions, phase7Manifest, phase7Error, phase7MarketMonthly, phase7MarketComparisons, phase7OriginOverlap };
}

/** @param {AbortSignal} [signal] @returns {Promise<Phase8Data>} */
export async function fetchFreshProducePhase8(signal) {
  /** @type {Phase8Manifest|null} */ let manifest = null;
  /** @type {Phase8MonthRow[]} */ let monthlyResilience = [];
  /** @type {Array<Record<string, any>>} */ let declineEvents = [];
  /** @type {Array<Record<string, any>>} */ let sensitivity = [];
  /** @type {Array<Record<string, any>>} */ let recoveryEpisodes = [];
  /** @type {Phase8PairRow[]} */ let regionPairs = [];
  /** @type {Array<Record<string, any>>} */ let scenarios = [];
  let error = "";
  try {
    [manifest, monthlyResilience, declineEvents, sensitivity, recoveryEpisodes, regionPairs, scenarios] = await Promise.all([
      /** @type {Promise<Phase8Manifest>} */ (fetchJson("phase8_manifest", signal)),
      /** @type {Promise<Phase8MonthRow[]>} */ (fetchJson("phase8_monthly_resilience", signal)),
      /** @type {Promise<Array<Record<string, any>>>} */ (fetchJson("phase8_decline_events", signal)),
      /** @type {Promise<Array<Record<string, any>>>} */ (fetchJson("phase8_event_sensitivity", signal)),
      /** @type {Promise<Array<Record<string, any>>>} */ (fetchJson("phase8_recovery_episodes", signal)),
      /** @type {Promise<Phase8PairRow[]>} */ (fetchJson("phase8_region_pairs", signal)),
      /** @type {Promise<Array<Record<string, any>>>} */ (fetchJson("phase8_scenarios", signal)),
    ]);
    const mismatches = [];
    if (manifest.schema_version !== 1 || manifest.phase !== 8) mismatches.push(`manifest schema/phase=${manifest.schema_version}/${manifest.phase}`);
    if (JSON.stringify(manifest.years) !== JSON.stringify([2022, 2023, 2024])) mismatches.push(`years=${JSON.stringify(manifest.years)}`);
    const counts = [
      ["phase8_monthly_resilience", monthlyResilience.length, manifest.row_counts.monthly_resilience],
      ["phase8_decline_events", declineEvents.length, manifest.row_counts.primary_decline_event_months],
      ["phase8_event_sensitivity", sensitivity.length, manifest.row_counts.event_sensitivity_rows],
      ["phase8_recovery_episodes", recoveryEpisodes.length, manifest.row_counts.recovery_episodes],
      ["phase8_region_pairs", regionPairs.length, manifest.row_counts.region_pair_months],
      ["phase8_scenarios", scenarios.length, manifest.row_counts.scenario_rows],
    ];
    for (const [name, actual, expected] of counts) {
      if (typeof expected !== "number" || actual !== expected) mismatches.push(`${name}: ${actual}/${expected ?? "manifest未記録"}`);
    }
    if (mismatches.length) throw new Error(mismatches.join("、"));
  } catch (cause) {
    if (cause instanceof DOMException && cause.name === "AbortError") throw cause;
    manifest = null;
    monthlyResilience = [];
    declineEvents = [];
    sensitivity = [];
    recoveryEpisodes = [];
    regionPairs = [];
    scenarios = [];
    error = cause instanceof Error ? cause.message : String(cause);
  }
  return { manifest, monthlyResilience, declineEvents, sensitivity, recoveryEpisodes, regionPairs, scenarios, error };
}
