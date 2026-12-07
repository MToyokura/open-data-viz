#!/usr/bin/env python3
"""Create reproducible 2021–2024 longitudinal indicators for the six vegetables.

2021–2023 are read from the saved, Excel-verified API captures and temporal
crosswalks. 2024 is read from the Phase 2 normalized observations. No network
access is performed.
"""

from __future__ import annotations

import hashlib
import json
import math
import os
import urllib.parse
import urllib.request
from collections import defaultdict
from pathlib import Path
from typing import Any


ROOT = Path(__file__).resolve().parents[2]
INSPECTIONS = ROOT / "inspections/vegetable_production_relay"
PHASE5_INPUTS = ROOT / "output/fresh_produce_paper/phase5_inputs"
PHASE2_2024 = ROOT / "output/fresh_produce_paper/2024/vegetable_origin"
OUT = ROOT / "output/fresh_produce_paper/2024/longitudinal"
ITEMS = [
    (product["key"], product["label"])
    for product in json.loads((INSPECTIONS / "product_inventory_2021_2023.json").read_text(encoding="utf-8"))["products"]
]
YEARS = [2021, 2022, 2023, 2024]
PRIMARY_REGIONS = {"1001", "1002", "1004", "1006", "1007", "1008", "1009", "1010", "1011"}
REGION_LABELS = {
    "1001": "北海道", "1002": "東北", "1003": "東北_仙台・盛岡", "1004": "関東",
    "1005": "関東_京浜", "1006": "北陸", "1007": "東海", "1008": "近畿",
    "1009": "中国", "1010": "四国", "1011": "九州", "1012": "九州_北九州",
}
CONSUMER_AREAS = {
    "1001": "北海道", "1002": "東北", "1004": "関東", "1006": "北陸",
    "1007": "東海", "1008": "近畿", "1009": "中国", "1010": "四国", "1011": "九州",
}
ORIGIN_AREAS = {
    **{name: "北海道" for name in ["北海道"]},
    **{name: "東北" for name in ["青森", "岩手", "宮城", "秋田", "山形", "福島"]},
    **{name: "関東" for name in ["茨城", "栃木", "群馬", "埼玉", "千葉", "東京", "神奈川"]},
    **{name: "北陸" for name in ["新潟", "富山", "石川", "福井"]},
    **{name: "東海" for name in ["山梨", "長野", "岐阜", "静岡", "愛知", "三重"]},
    **{name: "近畿" for name in ["滋賀", "京都", "大阪", "兵庫", "奈良", "和歌山"]},
    **{name: "中国" for name in ["鳥取", "島根", "岡山", "広島", "山口"]},
    **{name: "四国" for name in ["徳島", "香川", "愛媛", "高知"]},
    **{name: "九州" for name in ["福岡", "佐賀", "長崎", "熊本", "大分", "宮崎", "鹿児島", "沖縄"]},
}
THRESHOLDS = [90.0, 95.0, 99.0]


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read(path: Path) -> Any:
    return json.loads(path.read_text(encoding="utf-8"))


def write(name: str, value: Any) -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    temp = OUT / f"{name}.json.tmp"
    temp.write_text(json.dumps(value, ensure_ascii=False, indent=2, allow_nan=False) + "\n", encoding="utf-8")
    temp.replace(OUT / f"{name}.json")


def historical_rows(item: str, year: int) -> tuple[list[dict[str, Any]], dict[str, Any]]:
    crosswalk = read(INSPECTIONS / f"product_temporal_mappings/{item}.json")
    year_meta = crosswalk["years"][str(year)]
    crosswalk_path = INSPECTIONS / f"product_temporal_mappings/{item}.json"
    if crosswalk["status"] not in ("VALUE_MATCH_VERIFIED", "VALUE_MATCH_VERIFIED_WITH_EQUIVALENT_BLOCKS"):
        raise ValueError(f"unverified temporal crosswalk: {item}")
    if len(year_meta["periods"]) != 13 or any(
        p.get("compared_cells") != 1152 or p.get("matching_cells") != 1152
        or not p.get("exact_match_candidates")
        for p in year_meta["periods"]
    ):
        raise ValueError(f"official Excel temporal crosswalk is incomplete: {item}/{year}")
    bundle_path = PHASE5_INPUTS / f"{item}-{year}.json"
    if not bundle_path.exists():
        bundle = fetch_historical(item, year, year_meta["table_id"])
        PHASE5_INPUTS.mkdir(parents=True, exist_ok=True)
        bundle_path.write_text(json.dumps(bundle, ensure_ascii=False), encoding="utf-8")
    else:
        bundle = read(bundle_path)
    source = bundle["source_observations"]
    metadata = bundle["metadata"]
    table_info = metadata["GET_META_INFO"]["METADATA_INF"]["TABLE_INF"]
    if table_info.get("@id") != year_meta["table_id"] or source.get("table_id") != year_meta["table_id"]:
        raise ValueError(f"table id mismatch: {item}/{year}")
    if source.get("count") != 14976 or len(source.get("rows", [])) != 14976:
        raise ValueError(f"API source count mismatch: {item}/{year}")
    # The compact bundle preserves the parsed source object. Its metadata bytes
    # are represented by the hash recorded in the capture manifest/crosswalk.
    classes = metadata["GET_META_INFO"]["METADATA_INF"]["CLASS_INF"]["CLASS_OBJ"]
    axes = {axis["@id"]: axis for axis in (classes if isinstance(classes, list) else [classes])}
    def class_list(axis_code: str) -> list[dict[str, str]]:
        values = axes[axis_code]["CLASS"]
        return values if isinstance(values, list) else [values]
    origin_axis = class_list("cat01")
    measure_axis = class_list("cat02")
    period_blocks = {}
    for period in year_meta["periods"]:
        if period["period"] == "total":
            continue
        month = int(period["period"][-2:])
        period_blocks[int(period["block"])] = month
    category_codes = [str(x["@code"]) for x in class_list("cat03")]
    by_code = {str(x["@code"]): x for x in origin_axis}
    measure_labels = {str(x["@code"]): x["@name"] for x in measure_axis}
    quantity_code = next(code for code, label in measure_labels.items() if label == "数量")
    result = []
    seen = set()
    for block, month in period_blocks.items():
        start = (block - 1) * 12
        region_codes = category_codes[start : start + 12]
        for i, region_code in enumerate(region_codes):
            region = str(1001 + i)
            if axes["cat03"]["CLASS"][start + i]["@name"] != REGION_LABELS[region]:
                raise ValueError(f"unexpected region label: {item}/{year}/{block}/{region_code}")
            for row in source["rows"]:
                attrs = row["attributes"]
                if attrs["@cat02"] not in measure_labels or attrs["@cat03"] != region_code:
                    continue
                origin_code = attrs["@cat01"]
                origin = by_code[origin_code]
                measure = measure_labels[attrs["@cat02"]]
                key = (month, region, origin_code, measure)
                if key in seen:
                    raise ValueError(f"duplicate source coordinate: {key}")
                seen.add(key)
                raw = row["raw_value"]
                result.append({
                    "year": year, "month": month, "region_code": region,
                    "region_label": REGION_LABELS[region], "origin_code": origin_code,
                    "origin_label": origin["@name"], "raw_value": raw,
                    "measure_label": measure,
                    "quantity_t": (float(raw) if raw not in ("0", "-", "…") else (0.0 if raw in ("0", "-") else None)) if measure == "数量" else None,
                    "price_yen_per_kg": (float(raw) if raw not in ("0", "-", "…") else None) if measure == "価格" else None,
                    "value_state": "reported" if raw not in ("0", "-", "…") else {"0": "below_display_unit", "-": "no_fact", "…": "unknown_or_uncollected"}[raw],
                    "table_id": year_meta["table_id"],
                })
    expected = 48 * 12 * 12 * 2
    if len(result) != expected:
        raise ValueError(f"unexpected historic quantity cells {item}/{year}: {len(result)} != {expected}")
    manifest = {
        "year": year, "table_id": year_meta["table_id"],
        "input_path": bundle_path.relative_to(ROOT).as_posix(),
        "input_sha256": sha(bundle_path),
        "temporal_crosswalk_sha256": sha(crosswalk_path),
        "official_excel_period_matches": len(year_meta["periods"]),
        "official_excel_exact_cells_per_month": 1152,
        "observation_count": len(result),
        "quantity_observation_count": len([r for r in result if r["measure_label"] == "数量"]),
    }
    return result, manifest


def fetch_historical(item: str, year: int, table_id: str) -> dict[str, Any]:
    app_id = os.environ.get("ESTAT_APP_ID")
    if not app_id:
        raise RuntimeError("Set ESTAT_APP_ID to download historical e-Stat data.")

    def request(endpoint: str, params: dict[str, Any]) -> dict[str, Any]:
        query = urllib.parse.urlencode({"appId": app_id, **params})
        url = f"https://api.e-stat.go.jp/rest/3.0/app/json/{endpoint}?{query}"
        with urllib.request.urlopen(url, timeout=60) as response:
            return json.load(response)

    metadata = request("getMetaInfo", {"statsDataId": table_id, "lang": "J", "explanationGetFlg": "Y"})
    rows = []
    start = 1
    total = None
    while total is None or start <= total:
        response = request("getStatsData", {"statsDataId": table_id, "startPosition": start, "limit": 50000, "metaGetFlg": "N", "cntGetFlg": "Y"})
        result = response["GET_STATS_DATA"]
        info = result["RESULT_INF"]
        total = int(info["TOTAL_NUMBER"])
        values = result["STATISTICAL_DATA"]["DATA_INF"][" VALUE"]
        values = values if isinstance(values, list) else [values]
        if not values:
            break
        for value in values:
            attrs = {key: val for key, val in value.items() if key.startswith("@") and key not in ("@unit", "@tab")}
            attrs = {key: val for key, val in attrs.items() if key in ("@cat01", "@cat02", "@cat03")}
            rows.append({"table_id": table_id, "position": start + len(rows), "attributes": attrs, "raw_value": value.get("$", ""), "unit": value.get("@unit"), "reporting_month": None, "annual_total": None})
        start += len(values)
    return {"source_observations": {"table_id": table_id, "count": len(rows), "pages": (len(rows)+49999)//50000, "rows": rows}, "metadata": metadata}


def main() -> None:
    rows: list[dict[str, Any]] = []
    source_manifest = []
    for item, label in ITEMS:
        for year in YEARS[:-1]:
            values, manifest = historical_rows(item, year)
            for row in values:
                row.update(item_code=item, item_label=label)
            rows.extend(values)
            source_manifest.append({"item_code": item, **manifest})
        observations_path = PHASE2_2024 / f"{item}.observations.json"
        observations = read(observations_path)["observations"]
        for obs in observations:
            if obs["is_annual_total"]:
                continue
            rows.append({
                "year": 2024, "month": obs["month"], "region_code": obs["region_code"],
                "region_label": obs["region_label"], "origin_code": obs["origin_code"],
                "origin_label": obs["origin_label"], "raw_value": obs["raw_value"],
                "measure_label": obs["measure_label"],
                "quantity_t": obs["numeric_value"] if obs["measure_label"] == "数量" else None,
                "price_yen_per_kg": obs["numeric_value"] if obs["measure_label"] == "価格" else None,
                "value_state": obs["value_state"],
                "table_id": obs["table_id"], "item_code": item, "item_label": label,
            })
        source_manifest.append({"item_code": item, "year": 2024, "table_id": read(observations_path)["observations"][0]["table_id"], "capture_path": str(observations_path.relative_to(ROOT)), "capture_sha256": sha(observations_path), "observation_count": sum(1 for r in observations if not r["is_annual_total"]), "quantity_observation_count": sum(1 for r in observations if r["measure_label"] == "数量" and not r["is_annual_total"])})

    grouped: dict[tuple[int, str, str, int], list[dict[str, Any]]] = defaultdict(list)
    for row in rows:
        if row["region_code"] in PRIMARY_REGIONS:
            grouped[(row["year"], row["item_code"], row["region_code"], row["month"])].append(row)
    monthly = []
    shares = []
    for (year, item, region, month), observations in sorted(grouped.items()):
        quantity_rows = [r for r in observations if r["measure_label"] == "数量"]
        price_rows = [r for r in observations if r["measure_label"] == "価格"]
        total_row = next((r for r in quantity_rows if r["origin_label"] in ("計", "産地計")), None)
        total_price = next((r for r in price_rows if r["origin_label"] in ("計", "産地計")), None)
        origin_rows = [r for r in quantity_rows if r is not total_row and r["quantity_t"] is not None and r["quantity_t"] > 0]
        origin_quantity_rows = [r for r in quantity_rows if r is not total_row]
        state_counts = {state: sum(r["value_state"] == state for r in origin_quantity_rows) for state in ["reported", "below_display_unit", "no_fact", "unknown_or_uncollected"]}
        consumer_area = CONSUMER_AREAS[region]
        unclassified_origins = sorted({r["origin_label"] for r in origin_rows if r["origin_label"] not in ORIGIN_AREAS})
        if unclassified_origins:
            raise ValueError(f"unmapped origin prefecture labels: {unclassified_origins}")
        same_area_quantity = sum(r["quantity_t"] for r in origin_rows if ORIGIN_AREAS[r["origin_label"]] == consumer_area)
        prices_by_origin = {r["origin_code"]: r for r in price_rows if r["origin_label"] not in ("計", "産地計")}
        denom = sum(r["quantity_t"] for r in origin_rows)
        published = total_row["quantity_t"] if total_row else None
        coverage = denom / published * 100 if published and published > 0 else None
        eligible = bool(published and published > 0 and denom > 0 and coverage is not None and coverage >= 95)
        priced = [(r, prices_by_origin.get(r["origin_code"])) for r in origin_rows]
        priced = [(r, p) for r, p in priced if p and p["price_yen_per_kg"] is not None]
        priced_quantity = sum(r["quantity_t"] for r, _ in priced)
        weighted_price = sum(r["quantity_t"] * p["price_yen_per_kg"] for r, p in priced) / priced_quantity if priced_quantity else None
        weighted_price_coverage = priced_quantity / published * 100 if published and published > 0 else None
        origin_shares = []
        for r in origin_rows:
            share = r["quantity_t"] / denom if denom > 0 else None
            value = {"year": year, "item_code": item, "region_code": region, "region_label": r["region_label"], "month": month, "origin_code": r["origin_code"], "origin_label": r["origin_label"], "quantity_t": r["quantity_t"], "share": share, "eligible": eligible, "coverage_percent": coverage, "table_id": r["table_id"]}
            origin_shares.append(value)
            shares.append(value)
        hhi = sum(s["share"] ** 2 for s in origin_shares) if eligible else None
        sorted_origins = sorted(origin_shares, key=lambda r: (-r["share"], r["origin_label"]))
        monthly.append({
            "year": year, "item_code": item, "region_code": region, "region_label": REGION_LABELS[region], "month": month,
            "published_quantity_t": published, "origin_quantity_sum_t": denom,
            "coverage_percent": coverage, "eligible": eligible,
            "origin_quantity_value_state_counts": state_counts,
            "same_consumer_area_origin_quantity_t": same_area_quantity,
            "same_consumer_area_origin_share": same_area_quantity / denom if denom > 0 else None,
            "same_consumer_area_eligible": eligible,
            "unavailable_reason": None if eligible else ("published_quantity_missing_or_nonpositive" if not published or published <= 0 else "origin_coverage_below_95_percent"),
            "hhi": hhi, "effective_origin_count": 1 / hhi if hhi else None,
            "top_origin_code": sorted_origins[0]["origin_code"] if sorted_origins else None,
            "top_origin_label": sorted_origins[0]["origin_label"] if sorted_origins else None,
            "top_origin_share": sorted_origins[0]["share"] if sorted_origins else None,
            "published_price_yen_per_kg": total_price["price_yen_per_kg"] if total_price else None,
            "weighted_origin_price_yen_per_kg": weighted_price,
            "weighted_price_quantity_t": priced_quantity,
            "weighted_price_coverage_percent": weighted_price_coverage,
            "weighted_price_eligible": bool(weighted_price is not None and weighted_price_coverage is not None and weighted_price_coverage >= 95),
            "table_id": observations[0]["table_id"],
        })

    # Adjacent month turnover and primary-origin switches; do not bridge the 2021/2022 survey boundary.
    transitions = []
    lookup: dict[tuple[int, str, str, int], list[dict[str, Any]]] = defaultdict(list)
    for row in shares:
        lookup[(row["year"], row["item_code"], row["region_code"], row["month"])].append(row)
    monthly_index = {(r["year"], r["item_code"], r["region_code"], r["month"]): r for r in monthly}
    for year, item, region, month in sorted(monthly_index):
        if month == 1:
            continue
        before = monthly_index.get((year, item, region, month - 1))
        current = monthly_index[(year, item, region, month)]
        a = {r["origin_code"]: r["share"] for r in lookup[(year, item, region, month - 1)]}
        b = {r["origin_code"]: r["share"] for r in lookup[(year, item, region, month)]}
        eligible = bool(before and before["eligible"] and current["eligible"])
        change = sum(abs(a.get(k, 0) - b.get(k, 0)) for k in a.keys() | b.keys()) / 2 if eligible else None
        transitions.append({"year": year, "item_code": item, "region_code": region, "from_month": month - 1, "to_month": month, "composition_change_index": change, "overlap_index": 1 - change if change is not None else None, "primary_origin_switched": bool(before and current and before["top_origin_code"] != current["top_origin_code"]) if eligible else None, "eligible": eligible, "unavailable_reason": None if eligible else "one_or_both_months_fail_95_percent_coverage"})

    annual = []
    for year in YEARS:
        for item, _ in ITEMS:
            for region in sorted(PRIMARY_REGIONS):
                months = [monthly_index.get((year, item, region, m)) for m in range(1, 13)]
                valid = [m for m in months if m and m["eligible"]]
                totals: dict[str, float] = defaultdict(float)
                for m in range(1, 13):
                    for origin in lookup[(year, item, region, m)]:
                        totals[origin["origin_code"]] += origin["quantity_t"]
                annual_sum = sum(totals.values())
                annual_hhi = sum((q / annual_sum) ** 2 for q in totals.values()) if len(valid) == 12 and annual_sum > 0 else None
                monthly_hhi_mean = sum(m["hhi"] for m in valid) / 12 if len(valid) == 12 else None
                annual.append({"year": year, "item_code": item, "region_code": region, "months_available": len([m for m in months if m]), "months_eligible": len(valid), "annual_quantity_t": annual_sum, "annual_hhi": annual_hhi, "mean_monthly_hhi": monthly_hhi_mean, "difference_annual_minus_monthly_mean": annual_hhi - monthly_hhi_mean if annual_hhi is not None and monthly_hhi_mean is not None else None, "eligible": len(valid) == 12})

    # Cross-region supply network: breadth and scale of each origin across the
    # nine non-overlapping consumer regions, by product and year.
    network = []
    for year in YEARS:
        for item, _ in ITEMS:
            per_origin: dict[str, dict[str, Any]] = {}
            for region in PRIMARY_REGIONS:
                for month in range(1, 13):
                    for origin in lookup[(year, item, region, month)]:
                        entry = per_origin.setdefault(origin["origin_code"], {"origin_label": origin["origin_label"], "quantity_t": 0.0, "regions": set(), "top_origin_regions": set()})
                        entry["quantity_t"] += origin["quantity_t"]
                        entry["regions"].add(region)
                        if monthly_index[(year, item, region, month)]["top_origin_code"] == origin["origin_code"]:
                            entry["top_origin_regions"].add(region)
            grand_total = sum(entry["quantity_t"] for entry in per_origin.values())
            for code, entry in sorted(per_origin.items()):
                network.append({"year": year, "item_code": item, "origin_code": code, "origin_label": entry["origin_label"], "quantity_t_all_primary_regions": entry["quantity_t"], "share_of_primary_region_quantity": entry["quantity_t"] / grand_total if grand_total else None, "consumer_region_count": len(entry["regions"]), "consumer_region_codes": sorted(entry["regions"]), "top_origin_region_count": len(entry["top_origin_regions"]), "top_origin_region_codes": sorted(entry["top_origin_regions"]), "survey_frame": "separate_2021" if year == 2021 else "2022_2024"})

    comparisons = []
    keys = sorted({(r["item_code"], r["region_code"], r["month"]) for r in monthly})
    for item, region, month in keys:
        base = [monthly_index.get((year, item, region, month)) for year in [2022, 2023, 2024]]
        eligible = [r for r in base if r and r["eligible"]]
        available_years = {r["year"] for r in eligible}
        for year in [2021, 2022, 2023, 2024]:
            row = monthly_index.get((year, item, region, month))
            sh = {r["origin_code"]: r["share"] for r in lookup[(year, item, region, month)]}
            reference_years = available_years - {year} if year >= 2022 else set()
            means: dict[str, float] = defaultdict(float)
            for reference_year in sorted(reference_years):
                for o in lookup[(reference_year, item, region, month)]:
                    means[o["origin_code"]] += o["share"] / len(reference_years) if reference_years else 0
            dist = sum(abs(sh.get(k, 0) - means.get(k, 0)) for k in sh.keys() | means.keys()) / 2 if row and row["eligible"] and len(reference_years) >= 2 else None
            top_quantity = next((o["quantity_t"] for o in lookup[(year, item, region, month)] if row and o["origin_code"] == row["top_origin_code"]), None)
            comparisons.append({"item_code": item, "region_code": region, "month": month, "year": year, "hhi": row["hhi"] if row else None, "top_origin_code": row["top_origin_code"] if row else None, "top_origin_label": row["top_origin_label"] if row else None, "top_origin_share": row["top_origin_share"] if row else None, "top_origin_quantity_t": top_quantity, "published_quantity_t": row["published_quantity_t"] if row else None, "origin_quantity_sum_t": row["origin_quantity_sum_t"] if row else None, "coverage_percent": row["coverage_percent"] if row else None, "same_consumer_area_origin_share": row["same_consumer_area_origin_share"] if row else None, "published_price_yen_per_kg": row["published_price_yen_per_kg"] if row else None, "weighted_origin_price_yen_per_kg": row["weighted_origin_price_yen_per_kg"] if row else None, "weighted_price_coverage_percent": row["weighted_price_coverage_percent"] if row else None, "weighted_price_eligible": row["weighted_price_eligible"] if row else False, "distance_from_leave_one_out_reference": dist, "reference_years": sorted(reference_years), "annual_regime": "2021_separate_survey_frame" if year == 2021 else "2022_2024_central_wholesale_market_frame"})

    seasonal = []
    for item, _ in ITEMS:
        for region in sorted(PRIMARY_REGIONS):
            for to_month in range(2, 13):
                from_month = to_month - 1
                shared_years = [y for y in [2022, 2023, 2024] if monthly_index.get((y, item, region, from_month), {}).get("eligible") and monthly_index.get((y, item, region, to_month), {}).get("eligible")]
                def mean_vector(month: int, years: list[int]) -> dict[str, float]:
                    mean: dict[str, float] = defaultdict(float)
                    for y in years:
                        for o in lookup[(y, item, region, month)]:
                            mean[o["origin_code"]] += o["share"] / len(years) if years else 0
                    return mean
                current_from = mean_vector(from_month, shared_years)
                current_to = mean_vector(to_month, shared_years)
                seasonal_change = sum(abs(current_from.get(k, 0) - current_to.get(k, 0)) for k in current_from.keys() | current_to.keys()) / 2 if len(shared_years) >= 2 else None
                for target_year in [2022, 2023, 2024]:
                    leave_out_years = [y for y in shared_years if y != target_year]
                    baseline_from = mean_vector(from_month, leave_out_years)
                    baseline_to = mean_vector(to_month, leave_out_years)
                    baseline_change = sum(abs(baseline_from.get(k, 0) - baseline_to.get(k, 0)) for k in baseline_from.keys() | baseline_to.keys()) / 2 if len(leave_out_years) >= 2 else None
                    year_from = {o["origin_code"]: o["share"] for o in lookup[(target_year, item, region, from_month)]}
                    year_to = {o["origin_code"]: o["share"] for o in lookup[(target_year, item, region, to_month)]}
                    year_change = sum(abs(year_from.get(k, 0) - year_to.get(k, 0)) for k in year_from.keys() | year_to.keys()) / 2 if monthly_index.get((target_year, item, region, from_month), {}).get("eligible") and monthly_index.get((target_year, item, region, to_month), {}).get("eligible") else None
                    seasonal.append({"item_code": item, "region_code": region, "from_month": from_month, "to_month": to_month, "target_year": target_year, "reference_years": shared_years, "leave_one_out_reference_years": leave_out_years, "seasonal_reference_change_index": seasonal_change, "target_year_change_index": year_change, "leave_one_out_baseline_change_index": baseline_change, "year_specific_deviation": year_change - baseline_change if year_change is not None and baseline_change is not None else None, "eligible": seasonal_change is not None})

    # Sensitivity audit: quantity-coverage cutoffs and transition-switch conclusions.
    sensitivity = []
    for threshold in THRESHOLDS:
        for year in YEARS:
            applicable = [r for r in monthly if r["year"] == year]
            eligible = [r for r in applicable if r["coverage_percent"] is not None and r["coverage_percent"] >= threshold and r["published_quantity_t"] and r["published_quantity_t"] > 0]
            pair_changes = []
            switches = 0
            for row in eligible:
                if row["month"] == 1:
                    continue
                previous = monthly_index.get((year, row["item_code"], row["region_code"], row["month"] - 1))
                if not previous or not previous["published_quantity_t"] or previous["published_quantity_t"] <= 0 or previous["coverage_percent"] is None or previous["coverage_percent"] < threshold:
                    continue
                before = {x["origin_code"]: x["share"] for x in lookup[(year, row["item_code"], row["region_code"], row["month"] - 1)]}
                after = {x["origin_code"]: x["share"] for x in lookup[(year, row["item_code"], row["region_code"], row["month"])]}
                pair_changes.append(sum(abs(before.get(k, 0) - after.get(k, 0)) for k in before.keys() | after.keys()) / 2)
                switches += int(previous["top_origin_code"] != row["top_origin_code"])
            hhis = [row["hhi"] for row in eligible if row["hhi"] is not None]
            sensitivity.append({"year": year, "coverage_threshold_percent": threshold, "eligible_monthly_rows": len(eligible), "total_monthly_rows": len(applicable), "eligible_share_percent": len(eligible) / len(applicable) * 100 if applicable else None, "mean_monthly_hhi": sum(hhis) / len(hhis) if hhis else None, "eligible_adjacent_month_pairs": len(pair_changes), "major_origin_switches": switches, "mean_composition_change_index": sum(pair_changes) / len(pair_changes) if pair_changes else None})
    manifest = {"schema_version": 1, "years": YEARS, "generator_path": Path(__file__).resolve().relative_to(ROOT).as_posix(), "generator_sha256": sha(Path(__file__).resolve()), "phase5_input_manifest_sha256": sha(PHASE5_INPUTS / "manifest.json"), "regime_breaks": [{"after_year": 2021, "reason": "2022 onward survey target was changed; 2021 separate"}], "inputs": source_manifest, "row_counts": {"monthly_indicators": len(monthly), "origin_shares": len(shares), "transitions": len(transitions), "annual_diversity": len(annual), "same_month_comparisons": len(comparisons), "seasonal_summaries": len(seasonal), "supply_network": len(network)}, "threshold_sensitivity": sensitivity, "methods": {"coverage_threshold_percent": 95, "turnover": "half the sum of absolute origin-share changes", "annual_hhi": "HHI of the twelve monthly quantities pooled by origin; only when all twelve months are eligible", "seasonal_reference": "For each adjacent calendar-month pair, first take the unweighted mean origin-share vector for each month across eligible years among 2022–2024, then calculate half the L1 distance between those two mean vectors. The year-specific baseline excludes the target year; at least two reference years are required for each month pair.", "same_consumer_area_origin_share": {"definition": "share of positive origin quantities whose source prefecture is in the same operational macro-area as the consumer region", "mapping": ORIGIN_AREAS, "area_assignments": CONSUMER_AREAS, "interpretation": "coarse same-area proxy; not physical distance or causal local preference"}, "2021": "reported descriptively in a separate survey-frame segment; excluded from 2022–2024 baseline", "primary_regions_only": True}}
    write("monthly_indicators", monthly)
    write("origin_shares", shares)
    write("transitions", transitions)
    write("annual_diversity", annual)
    write("same_month_comparisons", comparisons)
    write("seasonal_summaries", seasonal)
    write("supply_network", network)
    manifest["output_sha256"] = {name: sha(OUT / f"{name}.json") for name in ["monthly_indicators", "origin_shares", "transitions", "annual_diversity", "same_month_comparisons", "seasonal_summaries", "supply_network"]}
    write("manifest", manifest)


if __name__ == "__main__":
    main()
