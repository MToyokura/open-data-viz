import { VITE_STORAGE_BASE_URL } from "#lib/paths.js";

export const FRESH_PRODUCE_INDICATORS_PATH = `${VITE_STORAGE_BASE_URL}/fresh_produce_paper/2024/indicators`;
export const FRESH_PRODUCE_GEOJSON_PATH = `${VITE_STORAGE_BASE_URL}/prefectures/N03-20260101_prefecture_simplified.geojson`;

const EXPECTED_DICTIONARY_COUNTS = {
  items: 6,
  regions: 12,
  months: 12,
};

/** @typedef {{code: string, label: string}} ItemOption */
/** @typedef {{code: string, label: string, is_subset: boolean}} RegionOption */
/** @typedef {{month: number}} MonthOption */
/** @typedef {{year: number, item_code: string, item_label: string, table_id: string, region_code: string, region_label: string, region_is_subset: boolean, month: number, published_quantity_t: number | null, origin_quantity_sum_t: number | null, origin_quantity_coverage_percent: number | null, supply_share_denominator_t: number | null, supply_share_eligible: boolean, supply_share_unavailable_reason: string | null, hhi: number | null, effective_origin_count: number | null, shannon_index: number | null, top_origin_label: string | null, top_origin_share: number | null, second_origin_code: string | null, second_origin_share: number | null, published_price_yen_per_kg: number | null, origin_weighted_price_yen_per_kg: number | null, weighted_price_eligible: boolean, weighted_price_unavailable_reason: string | null, weighted_price_quantity_share_of_published_percent: number | null}} MonthlyIndicator */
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
    items.length !== EXPECTED_DICTIONARY_COUNTS.items ||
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
