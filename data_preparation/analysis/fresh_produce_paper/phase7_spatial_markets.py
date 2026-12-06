#!/usr/bin/env python3
"""Create the reproducible Phase 7 market and consumer-region comparisons."""

from __future__ import annotations

import hashlib
import itertools
import json
import math
from collections import defaultdict
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "output/fresh_produce_paper/2024/longitudinal"
REPRESENTATIVE = ROOT / "output/fresh_produce_paper/2024/representative_tables/vegetable_market_sapporo.observations.json"
LONGITUDINAL = ROOT / "output/fresh_produce_paper/2024/longitudinal"
PHASE7_INPUTS = ROOT / "inspections/fresh_produce_paper/phase7_inputs"
CAPTURE_GENERATOR = Path(__file__).with_name("capture_phase7_market_inputs.py")
REGIME_YEARS = [2022, 2023, 2024]
ITEMS = ["veg-01", "veg-03", "veg-07", "veg-12", "veg-23", "veg-24"]
REGIONS = ["1001", "1002", "1004", "1006", "1007", "1008", "1009", "1010", "1011"]
REGION_LABELS = {"1001": "北海道", "1002": "東北", "1004": "関東", "1006": "北陸", "1007": "東海", "1008": "近畿", "1009": "中国", "1010": "四国", "1011": "九州"}
ITEM_LABELS = {"veg-01": "だいこん", "veg-03": "にんじん", "veg-07": "はくさい", "veg-12": "キャベツ", "veg-23": "ブロッコリー", "veg-24": "レタス"}
MONTHS = {"１月": 1, "２月": 2, "３月": 3, "４月": 4, "５月": 5, "６月": 6, "７月": 7, "８月": 8, "９月": 9, "１０月": 10, "１１月": 11, "１２月": 12, "10月": 10, "11月": 11, "12月": 12}
MARKET_TABLES = {
    2022: {"sapporo": "0002121892", "ota": "0002121901"},
    2023: {"sapporo": "0002112446", "ota": "0002112455"},
    2024: {"sapporo": "0004036991", "ota": "0004037000"},
}


def read(path: Path) -> Any:
    return json.loads(path.read_text(encoding="utf-8"))


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write(name: str, data: Any) -> bytes:
    payload = (json.dumps(data, ensure_ascii=False, indent=2, allow_nan=False) + "\n").encode()
    (OUTPUT / f"{name}.json").write_bytes(payload)
    return payload


def pearson(a: list[float], b: list[float]) -> float | None:
    if len(a) < 2 or len(a) != len(b):
        return None
    am, bm = sum(a) / len(a), sum(b) / len(b)
    numerator = sum((x - am) * (y - bm) for x, y in zip(a, b))
    da = sum((x - am) ** 2 for x in a)
    db = sum((y - bm) ** 2 for y in b)
    return numerator / math.sqrt(da * db) if da > 0 and db > 0 else None


def extract_market(year: int, market: str) -> dict[str, Any]:
    table_id = MARKET_TABLES[year][market]
    market_name = "札幌市中央卸売市場" if market == "sapporo" else "東京都中央卸売市場　大田市場"
    if year == 2024 and market == "sapporo":
        source = read(REPRESENTATIVE)
        if source["source"]["table_id"] != table_id:
            raise ValueError("Sapporo representative capture table id mismatch")
        metadata = source["categories"]
        products = metadata["cat01"]
        measures = metadata["cat02"]
        vals = source["observations"]
        code_key, label_key, value_key, unit_key, state_key, position_key = "source_codes", "source_labels", "raw_value", "unit", "value_state", "source_position"
        product_code = "1002"
        product = next((x for x in products if x["code"] == product_code), None)
        if not product or not product["label"].endswith("だいこん"):
            raise ValueError("Sapporo 2024 item code 1002 is not daikon")
        product_label = product["label"]
        product_parent = product.get("parent_code")
        total_count = source["observation_count"]
    else:
        meta_raw = read(PHASE7_INPUTS / f"{market}_{year}_metadata.json")["GET_META_INFO"]["METADATA_INF"]
        stats = read(PHASE7_INPUTS / f"{market}_{year}_observations.json")["GET_STATS_DATA"]["STATISTICAL_DATA"]
        if stats["TABLE_INF"]["@id"] != table_id or market_name not in stats["TABLE_INF"]["TITLE"]["$"]:
            raise ValueError(f"{market} {year} table id or market title mismatch")
        total_count = int(stats["RESULT_INF"]["TOTAL_NUMBER"])
        if total_count != 1647 or len(stats["DATA_INF"]["VALUE"]) != total_count:
            raise ValueError(f"{market} {year} table did not return all 1,647 observations")
        axes = {axis["@id"]: axis for axis in meta_raw["CLASS_INF"]["CLASS_OBJ"]}
        products = axes["cat01"]["CLASS"]
        measures = axes["cat02"]["CLASS"]
        vals = stats["DATA_INF"]["VALUE"]
        code_key, label_key, value_key, unit_key, state_key, position_key = None, None, "$", "@unit", None, None
        product = next((x for x in products if x["@code"] == "1002"), None)
        if not product or not product["@name"].endswith("だいこん"):
            raise ValueError(f"{market} {year} item code 1002 is not daikon")
        product_code = product["@code"]
        product_label = product["@name"]
        product_parent = product.get("@parentCode")
    measure_lookup = {x["code"] if "code" in x else x["@code"]: x for x in measures}
    monthly: dict[int, dict[str, dict[str, Any]]] = defaultdict(dict)
    for index, obs in enumerate(vals, start=1):
        codes = obs[code_key] if code_key else obs
        labels = obs[label_key] if label_key else None
        category = codes.get("cat01") if code_key else codes.get("@cat01")
        if category != product_code:
            continue
        measure_code = codes.get("cat02") if code_key else codes.get("@cat02")
        measure = measure_lookup[measure_code]
        label = labels["cat02"] if code_key else measure["@name"]
        if "_" not in label:
            continue
        period, measure_name = label.rsplit("_", 1)
        month = MONTHS.get(period)
        if month is None or measure_name not in {"数量", "価格"}:
            continue
        raw = obs[value_key]
        unit = obs[unit_key] if code_key is None else obs[unit_key]
        state = obs[state_key] if state_key else state_for_raw(raw)
        monthly[month][measure_name] = {"raw": raw, "unit": unit, "state": state, "position": obs.get(position_key) if position_key else index, "category_code": measure_code}
    if len(monthly) != 12 or any(set(monthly[month]) != {"数量", "価格"} for month in range(1, 13)):
        raise ValueError(f"{market} {year} is missing monthly daikon quantity or price categories")
    return {"year": year, "market": market, "market_label": market_name, "table_id": table_id, "product_code": product_code, "product_label": product_label, "parent_code": product_parent, "observation_count": total_count, "monthly": monthly}


def market_rows() -> list[dict[str, Any]]:
    series = {(year, market): extract_market(year, market) for year in MARKET_TABLES for market in ["sapporo", "ota"]}
    rows = []
    for year in MARKET_TABLES:
        sapporo, ota = series[(year, "sapporo")], series[(year, "ota")]
        for month in range(1, 13):
            a, b = sapporo["monthly"][month], ota["monthly"][month]
            aq, ap, bq, bp = a["数量"], a["価格"], b["数量"], b["価格"]
            rows.append({
                "year": year, "month": month, "item_code": "veg-01", "item_label": "だいこん",
                "market_id": "sapporo_central", "market_label": sapporo["market_label"], "table_id": sapporo["table_id"],
                "quantity_t": parse_numeric(aq["raw"]), "quantity_state": aq["state"], "quantity_raw": aq["raw"], "unit_quantity": aq["unit"],
                "price_yen_per_kg": parse_numeric(ap["raw"]), "price_state": ap["state"], "price_raw": ap["raw"], "unit_price": ap["unit"],
                "source_position_quantity": aq["position"], "source_position_price": ap["position"],
                "ota_market_id": "tokyo_ota_central", "ota_market_label": ota["market_label"], "ota_table_id": ota["table_id"],
                "ota_quantity_t": parse_numeric(bq["raw"]), "ota_quantity_state": bq["state"], "ota_quantity_raw": bq["raw"], "ota_unit_quantity": bq["unit"],
                "ota_price_yen_per_kg": parse_numeric(bp["raw"]), "ota_price_state": bp["state"], "ota_price_raw": bp["raw"], "ota_unit_price": bp["unit"],
                "ota_source_position_quantity": bq["position"], "ota_source_position_price": bp["position"],
                "sapporo_item_classification": sapporo["product_label"], "sapporo_item_parent_code": sapporo["parent_code"],
                "ota_item_classification": ota["product_label"], "ota_item_parent_code": ota["parent_code"],
                "price_difference_a_minus_b_yen_per_kg": parse_numeric(ap["raw"]) - parse_numeric(bp["raw"]) if parse_numeric(ap["raw"]) and parse_numeric(bp["raw"]) and parse_numeric(ap["raw"]) > 0 and parse_numeric(bp["raw"]) > 0 else None,
                "absolute_log_price_difference": abs(math.log(parse_numeric(ap["raw"])) - math.log(parse_numeric(bp["raw"]))) if parse_numeric(ap["raw"]) and parse_numeric(bp["raw"]) and parse_numeric(ap["raw"]) > 0 and parse_numeric(bp["raw"]) > 0 else None,
            })
    return rows


def parse_numeric(raw: Any) -> float | None:
    if raw is None:
        return None
    try:
        return float(raw)
    except (TypeError, ValueError):
        return None


def state_for_raw(raw: Any) -> str:
    if raw is None:
        return "not_in_source"
    return {"0": "below_display_unit", "-": "no_fact", "…": "unknown_or_uncollected"}.get(str(raw), "reported" if parse_numeric(raw) is not None else "special_value")


def market_comparisons(markets: list[dict[str, Any]]) -> tuple[list[dict[str, Any]], dict[str, Any]]:
    rows = []
    valid_prices = []
    sapporo_returns, ota_returns = [], []
    year_over_year_sapporo, year_over_year_ota = [], []
    previous = None
    for row in markets:
        a, b = row["price_yen_per_kg"], row["ota_price_yen_per_kg"]
        price_ok = isinstance(a, (int, float)) and isinstance(b, (int, float)) and a > 0 and b > 0
        q_ok = isinstance(row["quantity_t"], (int, float)) and isinstance(row["ota_quantity_t"], (int, float))
        if price_ok:
            valid_prices.append((float(a), float(b)))
        if previous and price_ok and previous["price_ok"]:
            sapporo_returns.append(math.log(float(a)) - math.log(float(previous["a"])))
            ota_returns.append(math.log(float(b)) - math.log(float(previous["b"])))
        rows.append({
            "year": row["year"], "month": row["month"], "item_code": row["item_code"], "item_label": row["item_label"],
            "market_a_id": "sapporo_central", "market_a_label": "札幌市中央卸売市場", "table_a_id": row["table_id"],
            "market_b_id": "tokyo_ota_central", "market_b_label": "東京都中央卸売市場 大田市場", "table_b_id": row["ota_table_id"],
            "quantity_a_t": row["quantity_t"], "quantity_b_t": row["ota_quantity_t"], "quantity_comparable": q_ok,
            "price_a_yen_per_kg": a, "price_b_yen_per_kg": b,
            "price_difference_a_minus_b_yen_per_kg": float(a) - float(b) if price_ok else None,
            "absolute_log_price_difference": abs(math.log(float(a)) - math.log(float(b))) if price_ok else None,
            "price_comparable": price_ok,
            "exclusion_reason": None if price_ok else f"nonpositive_or_special_price_{row['price_state']}_{row['ota_price_state']}",
        })
        previous = {"a": a, "b": b, "price_ok": price_ok}
    by_period = {(row["year"], row["month"]): row for row in markets}
    for year in [2023, 2024]:
        for month in range(1, 13):
            current, before = by_period[(year, month)], by_period[(year - 1, month)]
            if all(isinstance(v, (float, int)) and v > 0 for v in [current["price_yen_per_kg"], current["ota_price_yen_per_kg"], before["price_yen_per_kg"], before["ota_price_yen_per_kg"]]):
                year_over_year_sapporo.append(math.log(current["price_yen_per_kg"]) - math.log(before["price_yen_per_kg"]))
                year_over_year_ota.append(math.log(current["ota_price_yen_per_kg"]) - math.log(before["ota_price_yen_per_kg"]))
    mean_log_by_market_month = {}
    for key, field in [("sapporo", "price_yen_per_kg"), ("ota", "ota_price_yen_per_kg")]:
        for month in range(1, 13):
            values = [row[field] for row in markets if row["month"] == month and isinstance(row[field], (float, int)) and row[field] > 0]
            log_values = [math.log(value) for value in values]
            mean_log_by_market_month[(key, month)] = sum(log_values) / len(log_values) if log_values else None
    season_a, season_b = [], []
    for row in markets:
        a, b = row["price_yen_per_kg"], row["ota_price_yen_per_kg"]
        mean_log_a = mean_log_by_market_month[("sapporo", row["month"])]
        mean_log_b = mean_log_by_market_month[("ota", row["month"])]
        if all(isinstance(v, (float, int)) and v > 0 for v in [a, b]) and mean_log_a is not None and mean_log_b is not None:
            season_a.append(math.log(a) - mean_log_a)
            season_b.append(math.log(b) - mean_log_b)
    stats = {
        "price_level_correlation": pearson([a for a, _ in valid_prices], [b for _, b in valid_prices]),
        "price_level_n": len(valid_prices),
        "log_return_correlation": pearson(sapporo_returns, ota_returns),
        "log_return_n": len(sapporo_returns),
        "same_month_year_over_year_log_change_correlation": pearson(year_over_year_sapporo, year_over_year_ota),
        "same_month_year_over_year_n": len(year_over_year_sapporo),
        "month_demeaned_log_price_correlation": pearson(season_a, season_b),
        "month_demeaned_log_price_n": len(season_a),
        "sapporo_quantity_by_year_t": {str(year): sum(row["quantity_t"] for row in markets if row["year"] == year and isinstance(row["quantity_t"], (int, float))) for year in MARKET_TABLES},
        "ota_quantity_by_year_t": {str(year): sum(row["ota_quantity_t"] for row in markets if row["year"] == year and isinstance(row["ota_quantity_t"], (int, float))) for year in MARKET_TABLES},
        "sapporo_mean_absolute_monthly_log_return": sum(abs(x) for x in sapporo_returns) / len(sapporo_returns) if sapporo_returns else None,
        "ota_mean_absolute_monthly_log_return": sum(abs(x) for x in ota_returns) / len(ota_returns) if ota_returns else None,
        "market_size_price_stability_status": "descriptive_case_study_only; two markets and three years",
    }
    return rows, stats


def regional_overlap() -> list[dict[str, Any]]:
    origins = read(LONGITUDINAL / "origin_shares.json")
    monthly = read(LONGITUDINAL / "monthly_indicators.json")
    origin_map: dict[tuple[int, str, str, int], dict[str, dict[str, Any]]] = defaultdict(dict)
    for row in origins:
        if row["year"] in REGIME_YEARS and row["item_code"] in ITEMS and row["region_code"] in REGIONS:
            origin_map[(row["year"], row["item_code"], row["region_code"], row["month"])][row["origin_code"]] = row
    monthly_map = {(r["year"], r["item_code"], r["region_code"], r["month"]): r for r in monthly if r["year"] in REGIME_YEARS and r["item_code"] in ITEMS and r["region_code"] in REGIONS}
    result = []
    for year in REGIME_YEARS:
        for item in ITEMS:
            for month in range(1, 13):
                for region_a, region_b in itertools.combinations(REGIONS, 2):
                    key_a, key_b = (year, item, region_a, month), (year, item, region_b, month)
                    left, right = origin_map[key_a], origin_map[key_b]
                    a_meta, b_meta = monthly_map.get(key_a), monthly_map.get(key_b)
                    eligible = bool(a_meta and b_meta and a_meta["eligible"] and b_meta["eligible"] and left and right)
                    origin_codes = left.keys() | right.keys()
                    overlap = sum(min(left.get(code, {}).get("share") or 0, right.get(code, {}).get("share") or 0) for code in origin_codes) if eligible else None
                    common = sorted((
                        {"origin_code": code, "origin_label": left[code]["origin_label"], "share_a": left[code]["share"], "share_b": right[code]["share"], "shared_share": min(left[code]["share"], right[code]["share"])}
                        for code in left.keys() & right.keys()
                    ), key=lambda x: (-x["shared_share"], x["origin_label"]))[:5] if eligible else []
                    price_a = a_meta.get("published_price_yen_per_kg") if a_meta else None
                    price_b = b_meta.get("published_price_yen_per_kg") if b_meta else None
                    price_ok = isinstance(price_a, (float, int)) and isinstance(price_b, (float, int)) and price_a > 0 and price_b > 0
                    result.append({
                        "year": year, "month": month, "item_code": item, "item_label": ITEM_LABELS[item],
                        "region_a_code": region_a, "region_a_label": REGION_LABELS[region_a],
                        "region_b_code": region_b, "region_b_label": REGION_LABELS[region_b],
                        "overlap_coefficient": overlap,
                        "eligible": eligible,
                        "unavailable_reason": None if eligible else "one_or_both_regions_fail_phase5_95_percent_quantity_coverage",
                        "coverage_a_percent": a_meta.get("coverage_percent") if a_meta else None,
                        "coverage_b_percent": b_meta.get("coverage_percent") if b_meta else None,
                        "quantity_a_t": a_meta.get("published_quantity_t") if a_meta else None,
                        "quantity_b_t": b_meta.get("published_quantity_t") if b_meta else None,
                        "price_a_yen_per_kg": price_a,
                        "price_b_yen_per_kg": price_b,
                        "price_difference_a_minus_b_yen_per_kg": price_a - price_b if price_ok else None,
                        "absolute_log_price_difference": abs(math.log(price_a) - math.log(price_b)) if price_ok else None,
                        "price_comparable": price_ok,
                        "common_origins": common,
                        "source_table_a": a_meta.get("table_id") if a_meta else None,
                        "source_table_b": b_meta.get("table_id") if b_meta else None,
                    })
    return result


def main() -> None:
    OUTPUT.mkdir(parents=True, exist_ok=True)
    inputs = {
        "sapporo_2024_observations": REPRESENTATIVE,
        "phase7_api_capture_manifest": PHASE7_INPUTS / "capture_manifest.json",
        "phase5_origin_shares": LONGITUDINAL / "origin_shares.json",
        "phase5_monthly_indicators": LONGITUDINAL / "monthly_indicators.json",
        "phase5_manifest": LONGITUDINAL / "manifest.json",
    }
    for year in [2022, 2023, 2024]:
        for market in ["sapporo", "ota"]:
            if year == 2024 and market == "sapporo":
                continue
            for suffix in ["metadata", "observations"]:
                path = PHASE7_INPUTS / f"{market}_{year}_{suffix}.json"
                inputs[f"{market}_{year}_{suffix}"] = path
    markets = market_rows()
    series = {(year, market): extract_market(year, market) for year in MARKET_TABLES for market in ["sapporo", "ota"]}
    market_pairs, pair_stats = market_comparisons(markets)
    overlaps = regional_overlap()
    comparison_status = {
        "status": "captured_api_pair",
        "candidate_market": "東京都中央卸売市場 大田市場",
        "candidate_table_id": "0004037000",
        "source_url": "https://www.e-stat.go.jp/dbview?sid=0004037000",
        "api_capture": "phase7_inputs/{market}_{year}_metadata.json and observations.json for each table year",
        "api_capture_date": "2026-12-06",
        "official_excel_crosscheck": "札幌2024は既存の全セル照合済み。その他の市場年はAPI全件を保存したが公式Excelとの個別照合は未実施。",
        "comparison_years": [2022, 2023, 2024],
        "comparison_rows": len(market_pairs),
        "reason": "The second market was selected by identical table number, daikon item code/name, common months, and matching quantity/price units before looking at pairwise prices.",
    }
    comparison_status["api_fetch_attempt"] = "All missing market tables retrieved from the public API and saved."
    output_blobs = {
        "phase7_market_monthly": write("phase7_market_monthly", markets),
        "phase7_market_comparisons": write("phase7_market_comparisons", market_pairs),
        "phase7_origin_overlap": write("phase7_origin_overlap", overlaps),
    }
    manifest = {
        "schema_version": 1,
        "phase": 7,
        "years": REGIME_YEARS,
        "item_codes": ITEMS,
        "primary_regions": REGIONS,
        "market_comparison_status": comparison_status,
        "market_series": [{"market_id": market_id, "market_label": market_label, "table_id": MARKET_TABLES[year][market], "table_url": f"https://www.e-stat.go.jp/dbview?sid={MARKET_TABLES[year][market]}", "year": year, "item_code": "veg-01", "item_label": "だいこん", "classification_code": series[(year, market)]["product_code"], "parent_code": series[(year, market)]["parent_code"], "item_classification": series[(year, market)]["product_label"], "quantity_unit": "t", "price_unit": "円/kg", "scope": "個別の中央卸売市場。野菜表1-3。数量・価格は公表月値。", "transfer_treatment": "表1-3には転送量の独立項目がなく、転送量や実際の市場間流通を分離できない。2022年以降の個別市場表として接続し、転送フローを観測した系列とは解釈しない。", "quantity_price_basis": "各月の公表卸売数量・公表卸売価格", "adoption_reason": "札幌との共通表番号1-3、だいこんの品目コード1002・名称、月次数量t・価格円/kg、共通12か月で選定。価格相関を見て選んでいない。", "api_capture": "Phase 2既存capture" if year == 2024 and market == "sapporo" else f"phase7_inputs/{market}_{year}_metadata.json + observations.json", "official_excel_crosscheck": "全1,647セル一致・不一致0" if year == 2024 and market == "sapporo" else "未実施", "rows": 12, "available_price_months": sum(r["price_yen_per_kg"] is not None if market == "sapporo" else r["ota_price_yen_per_kg"] is not None for r in markets if r["year"] == year), "available_quantity_months": sum(r["quantity_t"] is not None if market == "sapporo" else r["ota_quantity_t"] is not None for r in markets if r["year"] == year)} for year in MARKET_TABLES for market, market_id, market_label in [("sapporo", "sapporo_central", "札幌市中央卸売市場"), ("ota", "tokyo_ota_central", "東京都中央卸売市場 大田市場")]],
        "market_pair_methods": {"price_difference": "P_sapporo - P_ota, yen/kg", "absolute_log_price_difference": "abs(log(P_sapporo)-log(P_ota)), only positive published prices", "price_level_correlation": "Pearson correlation on same-month paired prices, pooled 2022-2024", "log_return_correlation": "Pearson correlation on adjacent valid monthly log changes; missing months are never bridged", "same_month_year_over_year_log_change_correlation": "Pearson correlation for within-market log price change from same month in previous year, 2023/2024", "month_demeaned_log_price_correlation": "Pearson correlation after removing each market's 2022-2024 month-of-year mean log price", **pair_stats},
        "market_size_stability": {"size_definition": "sum of monthly published daikon quantity (t) by market and year; two-market case study", "price_stability_measure": "mean absolute adjacent-month log return within each market", "results": {"sapporo_quantity_by_year_t": pair_stats["sapporo_quantity_by_year_t"], "ota_quantity_by_year_t": pair_stats["ota_quantity_by_year_t"], "sapporo_mean_absolute_monthly_log_return": pair_stats["sapporo_mean_absolute_monthly_log_return"], "ota_mean_absolute_monthly_log_return": pair_stats["ota_mean_absolute_monthly_log_return"]}, "interpretation": "descriptive only; two markets and three years are insufficient to generalize a market-size relationship"},
        "integration_assessment": {"status": "held", "reason": "Three annual cycles and 36 paired monthly prices provide limited power to assess stationarity/integration order or structural breaks; 33 adjacent changes are too few for reliable lead-lag, cointegration, or ECM diagnostics. No integration tests are reported as decisive.", "needed": "Extend both market definitions to a longer stable monthly panel (preferably at least 5-10 years within a consistent regime), then pretest seasonality, structural breaks and integration orders before lag/cointegration/ECM models."},
        "regional_overlap_method": "For same item/year/month, sum min(origin share in region A, origin share in region B) over the union of origin codes. Reused Phase 5 origin shares are normalized by the sum of positive numeric prefecture quantities (origin_quantity_sum_t). Published market quantity is used only to calculate coverage_percent and determine >=95% eligibility. Main analysis requires both regions' Phase 5 coverage eligibility. Regional public-price comparison is region_a minus region_b; absolute log difference requires both prices >0.",
        "row_counts": {"market_monthly": len(markets), "market_comparisons": len(market_pairs), "market_pair_price_comparable": sum(r["price_comparable"] for r in market_pairs), "market_pair_quantity_comparable": sum(r["quantity_comparable"] for r in market_pairs), "origin_overlap": len(overlaps), "origin_overlap_eligible": sum(r["eligible"] for r in overlaps), "origin_overlap_with_comparable_prices": sum(r["price_comparable"] for r in overlaps), "origin_overlap_with_both_eligible_and_prices": sum(r["eligible"] and r["price_comparable"] for r in overlaps)},
        "input_sha256": {key: digest(path) for key, path in inputs.items()},
        "generator_sha256": digest(Path(__file__)),
        "capture_generator_sha256": digest(CAPTURE_GENERATOR),
        "output_sha256": {name: hashlib.sha256(blob).hexdigest() for name, blob in output_blobs.items()},
        "limitations": ["Except for the already verified Sapporo 2024 table, the retrieved market API tables have not been individually matched against annual official Excel workbooks.", "Market-specific series are not mapped to consumer regions; regional prices and shares are compared only within their consumer-region aggregation.", "Quality/grade, transportation costs, shared shocks, and direct flows between markets are not observed.", "The market pair covers three years and 36 months; integration and lead-lag analyses remain exploratory/held for insufficient observations."],
    }
    (OUTPUT / "phase7_manifest.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2, allow_nan=False) + "\n", encoding="utf-8")
    print(json.dumps(manifest["row_counts"], ensure_ascii=False))


if __name__ == "__main__":
    main()
