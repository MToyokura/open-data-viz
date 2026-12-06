#!/usr/bin/env python3
"""Build reproducible origin-decline, compensation, recovery, and overlap outputs."""

from __future__ import annotations

import hashlib
import json
import math
import statistics
from collections import Counter, defaultdict
from pathlib import Path
from typing import Any

from phase5_longitudinal import (
    ITEMS,
    PHASE2_2024,
    PRIMARY_REGIONS,
    REGION_LABELS,
    YEARS,
    historical_rows,
)

ROOT = Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "output/fresh_produce_paper/2024/longitudinal"
MONTHLY_PATH = OUTPUT / "monthly_indicators.json"
PHASE5_MANIFEST = OUTPUT / "manifest.json"
PHASE7_OVERLAP = OUTPUT / "phase7_origin_overlap.json"
ANALYSIS_YEARS = [2022, 2023, 2024]
REFERENCE_YEARS = [2022, 2023, 2024]
COVERAGE_THRESHOLD = 95.0
BASELINE_DECLINE_SHARE = 0.05
DECLINE_THRESHOLDS = [0.10, 0.20, 0.30]
MIN_BASELINE_SHARES = [0.0, 0.05, 0.10]
RECOVERY_THRESHOLDS = [0.90, 0.95, 1.00]


def read(path: Path) -> Any:
    return json.loads(path.read_text(encoding="utf-8"))


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write(name: str, value: Any) -> bytes:
    payload = (json.dumps(value, ensure_ascii=False, indent=2, allow_nan=False) + "\n").encode()
    (OUTPUT / f"{name}.json").write_bytes(payload)
    return payload


def number(value: Any) -> bool:
    return isinstance(value, (float, int)) and not isinstance(value, bool) and math.isfinite(value)


def q_key(year: int, item: str, region: str, month: int, origin: str) -> tuple[int, str, str, int, str]:
    return year, item, region, month, origin


def load_origin_quantities() -> tuple[dict[tuple[int, str, str, int, str], dict[str, Any]], dict[str, str]]:
    result: dict[tuple[int, str, str, int, str], dict[str, Any]] = {}
    input_hashes: dict[str, str] = {}
    for item, label in ITEMS:
        for year in YEARS[:-1]:
            rows, _ = historical_rows(item, year)
            for row in rows:
                if row["measure_label"] != "数量" or row["origin_label"] in ("計", "産地計") or row["region_code"] not in PRIMARY_REGIONS:
                    continue
                key = q_key(year, item, row["region_code"], row["month"], row["origin_code"])
                result[key] = {"quantity_t": row["quantity_t"], "raw_value": row["raw_value"], "state": row["value_state"], "origin_label": row["origin_label"]}
            input_hashes[f"phase5_capture_{item}_{year}"] = sha(ROOT / _capture_path_for(item, year))
        path = PHASE2_2024 / f"{item}.observations.json"
        input_hashes[f"phase2_observations_{item}_2024"] = sha(path)
        for row in read(path)["observations"]:
            if row["measure_label"] != "数量" or row["is_annual_total"] or row["is_origin_total"] or row["region_code"] not in PRIMARY_REGIONS:
                continue
            key = q_key(2024, item, row["region_code"], row["month"], row["origin_code"])
            quantity = row["numeric_value"]
            if row["value_state"] in ("below_display_unit", "no_fact"):
                quantity = 0.0
            result[key] = {"quantity_t": quantity, "raw_value": row["raw_value"], "state": row["value_state"], "origin_label": row["origin_label"]}
    return result, input_hashes


def _capture_path_for(item: str, year: int) -> str:
    manifest = read(ROOT / "inspections/fresh_produce_paper/phase5_inputs/manifest.json")
    entry = next(x for x in manifest["inputs"] if x["item_code"] == item and x["year"] == year)
    return entry["compressed_path"]


def load_monthly() -> dict[tuple[int, str, str, int], dict[str, Any]]:
    rows = read(MONTHLY_PATH)
    return {(r["year"], r["item_code"], r["region_code"], r["month"]): r for r in rows if r["year"] in ANALYSIS_YEARS and r["region_code"] in PRIMARY_REGIONS}


def get_quantity(
    origins: dict[tuple[int, str, str, int, str], dict[str, Any]], year: int, item: str, region: str, month: int, origin: str
) -> dict[str, Any] | None:
    return origins.get(q_key(year, item, region, month, origin))


def origin_baselines(
    origins: dict[tuple[int, str, str, int, str], dict[str, Any]],
    origin_codes_by_scope: dict[tuple[int, str, str, int], set[str]],
    monthly: dict[tuple[int, str, str, int], dict[str, Any]],
    year: int,
    item: str,
    region: str,
    month: int,
) -> dict[str, Any]:
    reference_years = [y for y in REFERENCE_YEARS if y != year]
    periods = [monthly.get((y, item, region, month)) for y in [year, *reference_years]]
    group_ok = all(
        p is not None
        and p.get("published_quantity_t") is not None
        and (p.get("coverage_percent") or 0) >= COVERAGE_THRESHOLD
        for p in periods
    )
    public_values = [p["published_quantity_t"] for p in periods[1:] if p and number(p.get("published_quantity_t")) and p["published_quantity_t"] > 0]
    public_baseline = statistics.median(public_values) if len(public_values) == 2 else None
    public_actual = periods[0].get("published_quantity_t") if periods[0] else None
    origin_keys = sorted(set().union(*(origin_codes_by_scope.get((y, item, region, month), set()) for y in [year, *reference_years])))
    by_origin = {}
    aligned_base_sum = 0.0
    aligned_actual_sum = 0.0
    excluded = []
    for origin in origin_keys:
        cells = [get_quantity(origins, y, item, region, month, origin) for y in [year, *reference_years]]
        labels = [cell["origin_label"] for cell in cells if cell]
        reason = None
        if not group_ok:
            reason = "target_or_reference_month_below_95_percent_phase5_coverage_or_missing_public_quantity"
        elif any(cell is None for cell in cells):
            reason = "missing_origin_observation_in_target_or_reference_year"
        elif any(cell["state"] == "unknown_or_uncollected" or cell["quantity_t"] is None for cell in cells):
            reason = "unknown_or_uncollected_quantity_in_target_or_reference_year"
        elif any(cell["state"] not in ("reported", "below_display_unit", "no_fact") for cell in cells):
            reason = "unsupported_quantity_state"
        if reason:
            excluded.append({"origin_code": origin, "origin_label": labels[0] if labels else origin, "reason": reason, "states": [cell["state"] if cell else "missing" for cell in cells], "raw_values": [cell["raw_value"] if cell else None for cell in cells]})
            continue
        # 0 and '-' both contribute zero to a display-value total, but their states remain recorded.
        actual = float(cells[0]["quantity_t"] or 0)
        ref_values = [float(cell["quantity_t"] or 0) for cell in cells[1:]]
        baseline = float(statistics.median(ref_values))
        by_origin[origin] = {
            "origin_code": origin,
            "origin_label": labels[0],
            "baseline_quantity_t": baseline,
            "actual_quantity_t": actual,
            "baseline_year_values_t": {str(y): ref_values[i] for i, y in enumerate(reference_years)},
            "reference_years": reference_years,
            "target_state": cells[0]["state"],
            "target_raw_value": cells[0]["raw_value"],
            "reference_states": {str(y): cells[i + 1]["state"] for i, y in enumerate(reference_years)},
            "reference_raw_values": {str(y): cells[i + 1]["raw_value"] for i, y in enumerate(reference_years)},
        }
        aligned_base_sum += baseline
        aligned_actual_sum += actual
    for origin, row in by_origin.items():
        row["baseline_share"] = row["baseline_quantity_t"] / aligned_base_sum if aligned_base_sum > 0 else None
        row["decline_quantity_t"] = row["baseline_quantity_t"] - row["actual_quantity_t"]
        row["decline_rate"] = row["decline_quantity_t"] / row["baseline_quantity_t"] if row["baseline_quantity_t"] > 0 else None
    event_exclusion_counts: Counter[str] = Counter()
    if eligible := (group_ok and public_baseline is not None and bool(by_origin)):
        for origin in by_origin.values():
            if origin["baseline_quantity_t"] <= 0:
                event_exclusion_counts["nonpositive_baseline_quantity"] += 1
            elif origin["baseline_share"] is None or origin["baseline_share"] < BASELINE_DECLINE_SHARE:
                event_exclusion_counts["baseline_share_below_5_percent"] += 1
            elif origin["decline_rate"] is None or origin["decline_rate"] < 0.20:
                event_exclusion_counts["decline_below_20_percent"] += 1
            else:
                event_exclusion_counts["qualifies_for_primary_event"] += 1
    if not group_ok:
        status_reason = "target_or_reference_month_below_95_percent_phase5_coverage_or_missing_public_quantity"
    elif public_baseline is None:
        status_reason = "two_positive_reference_year_public_quantities_required"
    elif not by_origin:
        status_reason = "no_origin_observations_aligned_across_target_and_both_reference_years"
    else:
        status_reason = None
    return {
        "year": year, "item_code": item, "region_code": region, "region_label": REGION_LABELS[region], "month": month,
        "reference_years": reference_years,
        "target_published_quantity_t": public_actual,
        "reference_published_quantities_t": {str(y): periods[i + 1]["published_quantity_t"] if periods[i + 1] else None for i, y in enumerate(reference_years)},
        "baseline_published_quantity_t": public_baseline,
        "public_quantity_ratio": public_actual / public_baseline if number(public_actual) and public_baseline else None,
        "target_coverage_percent": periods[0].get("coverage_percent") if periods[0] else None,
        "reference_coverage_percent": {str(y): periods[i + 1].get("coverage_percent") if periods[i + 1] else None for i, y in enumerate(reference_years)},
        "target_origin_quantity_sum_t": periods[0].get("origin_quantity_sum_t") if periods[0] else None,
        "coverage_eligible": group_ok,
        "eligible": eligible,
        "unavailable_reason": status_reason,
        "aligned_origin_count": len(by_origin),
        "excluded_origin_count": len(excluded),
        "aligned_baseline_origin_quantity_t": aligned_base_sum,
        "aligned_actual_origin_quantity_t": aligned_actual_sum,
        "origin_quantity_ratio": aligned_actual_sum / aligned_base_sum if aligned_base_sum > 0 else None,
        "special_state_counts": {state: sum(1 for row in by_origin.values() if row["target_state"] == state) for state in ["reported", "below_display_unit", "no_fact"]},
        "primary_event_exclusion_counts": dict(event_exclusion_counts),
        "excluded_origins": excluded,
        "_origins": by_origin,
    }


def event_metrics(row: dict[str, Any], decline_threshold: float, min_share: float) -> dict[str, Any] | None:
    if not row["eligible"]:
        return None
    origins = row["_origins"]
    targets = []
    exclusion_counts: Counter[str] = Counter()
    for origin in origins.values():
        reasons = []
        if origin["baseline_quantity_t"] <= 0:
            reasons.append("nonpositive_baseline_quantity")
        if origin["baseline_share"] is None or origin["baseline_share"] < min_share:
            reasons.append("baseline_share_below_minimum")
        if origin["decline_rate"] is None or origin["decline_rate"] < decline_threshold:
            reasons.append("decline_below_threshold")
        if reasons:
            exclusion_counts.update(reasons)
        else:
            targets.append(origin)
    if not targets:
        return None
    target_ids = {origin["origin_code"] for origin in targets}
    decline_t = sum(origin["decline_quantity_t"] for origin in targets)
    gross_increase_t = sum(max(origin["actual_quantity_t"] - origin["baseline_quantity_t"], 0) for code, origin in origins.items() if code not in target_ids)
    net_change_t = sum(origin["actual_quantity_t"] - origin["baseline_quantity_t"] for code, origin in origins.items() if code not in target_ids)
    return {
        "event_key": f"{row['year']}:{row['item_code']}:{row['region_code']}:{row['month']}:{int(decline_threshold * 100)}:{int(min_share * 100)}",
        "year": row["year"], "item_code": row["item_code"], "region_code": row["region_code"], "region_label": row["region_label"], "month": row["month"],
        "decline_threshold_percent": decline_threshold * 100,
        "minimum_baseline_share_percent": min_share * 100,
        "reference_years": row["reference_years"],
        "coverage_percent": row["target_coverage_percent"],
        "event_origin_count": len(targets),
        "event_origins": sorted(targets, key=lambda x: (-x["decline_quantity_t"], x["origin_label"])),
        "non_event_origin_exclusion_counts": dict(sorted(exclusion_counts.items())),
        "target_origin_decline_t": decline_t,
        "gross_complement_increase_t": gross_increase_t,
        "net_complement_change_t": net_change_t,
        "gross_complement_rate": gross_increase_t / decline_t if decline_t > 0 else None,
        "net_complement_rate": net_change_t / decline_t if decline_t > 0 else None,
        "origin_quantity_retention_rate": row["origin_quantity_ratio"],
        "region_quantity_retention_rate": row["public_quantity_ratio"],
        "region_below_90": row["public_quantity_ratio"] < 0.90 if row["public_quantity_ratio"] is not None else None,
        "region_below_95": row["public_quantity_ratio"] < 0.95 if row["public_quantity_ratio"] is not None else None,
        "region_below_100": row["public_quantity_ratio"] < 1.00 if row["public_quantity_ratio"] is not None else None,
        "aligned_origin_count": row["aligned_origin_count"],
        "excluded_origin_count": row["excluded_origin_count"],
        "excluded_origins": row["excluded_origins"],
        "regional_shortage_despite_origin_event": row["public_quantity_ratio"] < 0.95 if row["public_quantity_ratio"] is not None else None,
    }


def build_recovery(monthly_rows: list[dict[str, Any]]) -> list[dict[str, Any]]:
    by_series: dict[tuple[str, str, int], dict[int, dict[str, Any]]] = defaultdict(dict)
    for row in monthly_rows:
        by_series[(row["item_code"], row["region_code"], row["year"])][row["month"]] = row
    episodes = []
    for (item, region, year), months in sorted(by_series.items()):
        month = 1
        while month <= 12:
            current = months.get(month)
            if not current or not current["eligible"] or current["public_quantity_ratio"] is None or current["public_quantity_ratio"] >= 0.95:
                month += 1
                continue
            start = month
            follow_rows = []
            while month <= 12:
                row = months.get(month)
                if not row or not row["eligible"] or row["public_quantity_ratio"] is None:
                    break
                follow_rows.append(row)
                month += 1
            last_followup_month = follow_rows[-1]["month"] if follow_rows else start
            first_95_recovery = next((r for r in follow_rows[1:] if r["public_quantity_ratio"] >= 0.95), None)
            shortage_rows = [r for r in follow_rows if first_95_recovery is None or r["month"] <= first_95_recovery["month"]]
            recovery = {}
            for threshold in RECOVERY_THRESHOLDS:
                recovered = next((r for r in follow_rows[1:] if r["public_quantity_ratio"] is not None and r["public_quantity_ratio"] >= threshold), None)
                if recovered:
                    next_row = months.get(recovered["month"] + 1)
                    sustained = next_row["public_quantity_ratio"] >= threshold if next_row and next_row["eligible"] and next_row["public_quantity_ratio"] is not None else None
                    recovery[str(int(threshold * 100))] = {"status": "recovered", "month": recovered["month"], "months_to_recovery": recovered["month"] - start, "sustained_next_month": sustained}
                else:
                    missing_after = last_followup_month < 12 and (months.get(last_followup_month + 1) is None or not months[last_followup_month + 1]["eligible"])
                    recovery[str(int(threshold * 100))] = {"status": "censored", "month": None, "months_to_recovery": None, "sustained_next_month": None, "censor_reason": "year_end" if last_followup_month == 12 else "missing_or_ineligible_followup" if missing_after else "not_recovered_by_observation_end"}
            shortage_t = sum(max(r["baseline_published_quantity_t"] - r["target_published_quantity_t"], 0) for r in shortage_rows if number(r["baseline_published_quantity_t"]) and number(r["target_published_quantity_t"]))
            episodes.append({
                "episode_key": f"{year}:{item}:{region}:{start}", "year": year, "item_code": item, "region_code": region,
                "region_label": REGION_LABELS[region], "start_month": start, "trigger_threshold_percent": 95,
                "reference_years": current["reference_years"],
                "start_public_quantity_t": current["target_published_quantity_t"], "start_baseline_quantity_t": current["baseline_published_quantity_t"],
                "start_ratio": current["public_quantity_ratio"], "observed_through_month": last_followup_month,
                "shortage_through_month": shortage_rows[-1]["month"] if shortage_rows else start,
                "cumulative_shortage_t_until_95_recovery_or_censor": shortage_t,
                "recovery_thresholds": recovery,
                "censored_at_calendar_year_end": last_followup_month == 12 and recovery["95"]["status"] == "censored",
                "censor_reason": recovery["95"].get("censor_reason") if recovery["95"]["status"] == "censored" else None,
            })
            if first_95_recovery:
                month = first_95_recovery["month"] + 1
            elif month <= last_followup_month:
                month = last_followup_month + 1
    return episodes


def selected_region_pairs(overlap_rows: list[dict[str, Any]]) -> list[dict[str, Any]]:
    averages: dict[tuple[str, str], list[float]] = defaultdict(list)
    labels: dict[tuple[str, str], tuple[str, str]] = {}
    for row in overlap_rows:
        if row["eligible"] and number(row["overlap_coefficient"]):
            key = (row["region_a_code"], row["region_b_code"])
            averages[key].append(row["overlap_coefficient"])
            labels[key] = (row["region_a_label"], row["region_b_label"])
    ranked = sorted(((statistics.mean(vals), key, labels[key]) for key, vals in averages.items()), reverse=True)
    selected = [("high", avg, key, names) for avg, key, names in ranked[:2]] + [("low", avg, key, names) for avg, key, names in ranked[-1:]]
    return [{"pair_type": kind, "mean_phase7_overlap": avg, "region_a_code": key[0], "region_a_label": names[0], "region_b_code": key[1], "region_b_label": names[1]} for kind, avg, key, names in selected]


def pair_comparisons(
    rows: list[dict[str, Any]],
    monthly: dict[tuple[int, str, str, int], dict[str, Any]],
    pairs: list[dict[str, Any]],
) -> list[dict[str, Any]]:
    lookup = {(r["year"], r["item_code"], r["region_code"], r["month"]): r for r in rows}
    out = []
    for pair in pairs:
        a, b = pair["region_a_code"], pair["region_b_code"]
        for year in ANALYSIS_YEARS:
            for item, _ in ITEMS:
                for month in range(1, 13):
                    left = lookup[(year, item, a, month)]
                    right = lookup[(year, item, b, month)]
                    left_origins, right_origins = left["_origins"], right["_origins"]
                    eligible = left["eligible"] and right["eligible"]
                    origin_union = left_origins.keys() | right_origins.keys()
                    left_shares = {o: r["baseline_share"] for o, r in left_origins.items()}
                    right_shares = {o: r["baseline_share"] for o, r in right_origins.items()}
                    overlap = sum(min(left_shares.get(o) or 0, right_shares.get(o) or 0) for o in origin_union) if eligible else None
                    common = []
                    for code in left_origins.keys() & right_origins.keys():
                        la, rb = left_origins[code], right_origins[code]
                        common.append({
                            "origin_code": code, "origin_label": la["origin_label"],
                            "baseline_share_a": la["baseline_share"], "baseline_share_b": rb["baseline_share"],
                            "shared_baseline_share": min(la["baseline_share"], rb["baseline_share"]),
                            "declined_20_percent_a": bool(la["baseline_share"] >= BASELINE_DECLINE_SHARE and (la["decline_rate"] or 0) >= 0.20),
                            "declined_20_percent_b": bool(rb["baseline_share"] >= BASELINE_DECLINE_SHARE and (rb["decline_rate"] or 0) >= 0.20),
                            "quantity_a_t": la["actual_quantity_t"], "quantity_b_t": rb["actual_quantity_t"],
                            "baseline_quantity_a_t": la["baseline_quantity_t"], "baseline_quantity_b_t": rb["baseline_quantity_t"],
                        })
                    joint_decline_count = sum(o["declined_20_percent_a"] and o["declined_20_percent_b"] for o in common)
                    common.sort(key=lambda x: (-x["shared_baseline_share"], x["origin_label"]))
                    common_for_display = [{k: origin[k] for k in ["origin_code", "origin_label", "baseline_share_a", "baseline_share_b", "shared_baseline_share", "declined_20_percent_a", "declined_20_percent_b"]} for origin in common[:5]]
                    public_a = monthly.get((year, item, a, month))
                    public_b = monthly.get((year, item, b, month))
                    ratio_a, ratio_b = left["public_quantity_ratio"], right["public_quantity_ratio"]
                    out.append({
                        "year": year, "item_code": item, "month": month,
                        **{k: pair[k] for k in ["pair_type", "region_a_code", "region_a_label", "region_b_code", "region_b_label", "mean_phase7_overlap"]},
                        "eligible": eligible,
                        "baseline_overlap_coefficient": overlap,
                        "public_quantity_ratio_a": ratio_a, "public_quantity_ratio_b": ratio_b,
                        "public_both_below_95_percent": bool(ratio_a is not None and ratio_b is not None and ratio_a < 0.95 and ratio_b < 0.95) if eligible else None,
                        "public_quantity_a_t": public_a.get("published_quantity_t") if public_a else None,
                        "public_quantity_b_t": public_b.get("published_quantity_t") if public_b else None,
                        "common_origins": common_for_display,
                        "common_origin_count": len(common),
                        "common_origins_declined_20_percent_in_both_regions": joint_decline_count,
                    })
    return out


def scenario_rows(monthly_rows: list[dict[str, Any]]) -> list[dict[str, Any]]:
    selected = {(r["item_code"], r["region_code"], r["year"], r["month"]): r for r in monthly_rows}
    year, item, month = 2024, "veg-01", 2
    regions = [("1007", "東海"), ("1008", "近畿")]
    regional = [selected[(item, region, year, month)] for region, _ in regions]
    shared = regional[0]["_origins"].keys() & regional[1]["_origins"].keys()
    candidates = [
        (min(regional[0]["_origins"][code]["baseline_share"], regional[1]["_origins"][code]["baseline_share"]), code)
        for code in shared
        if regional[0]["_origins"][code]["baseline_quantity_t"] > 0 and regional[1]["_origins"][code]["baseline_quantity_t"] > 0
    ]
    if not candidates:
        return []
    _, scenario_origin_code = max(candidates)
    out = []
    for region_code, label in regions:
        row = selected[(item, region_code, year, month)]
        origin = row["_origins"].get(scenario_origin_code)
        if not row["eligible"] or not origin:
            continue
        for shock in [0.20, 0.50, 1.00]:
            out.append({
                "scenario": f"2024年2月だいこん・東海–近畿・{origin['origin_label']}の表示数量を仮想的に減少",
                "year": year, "month": month, "item_code": item,
                "region_code": region_code, "region_label": label,
                "origin_code": origin["origin_code"], "origin_label": origin["origin_label"],
                "origin_baseline_share": origin["baseline_share"],
                "assumed_origin_quantity_reduction_percent": shock * 100,
                "direct_region_quantity_reduction_percent": origin["baseline_share"] * shock * 100,
                "baseline_years": row["reference_years"],
                "assumptions": "対象産地以外の供給・需要・価格・流通経路を固定し、代替供給を置かない静的感応度。予測や実際の供給反応ではない。",
            })
    return out


def summarize_sensitivity(rows: list[dict[str, Any]], event_matrix: list[dict[str, Any]]) -> list[dict[str, Any]]:
    index = {(r["year"], r["item_code"], r["region_code"], r["month"]): r for r in rows}
    summaries = []
    for decline in DECLINE_THRESHOLDS:
        for min_share in MIN_BASELINE_SHARES:
            events = [e for e in event_matrix if e["decline_threshold_percent"] == decline * 100 and e["minimum_baseline_share_percent"] == min_share * 100]
            applicable = [index[(e["year"], e["item_code"], e["region_code"], e["month"])] for e in events]
            gross = [e["gross_complement_rate"] for e in events if e["gross_complement_rate"] is not None]
            net = [e["net_complement_rate"] for e in events if e["net_complement_rate"] is not None]
            keep = [e["origin_quantity_retention_rate"] for e in events if e["origin_quantity_retention_rate"] is not None]
            summaries.append({
                "decline_threshold_percent": decline * 100, "minimum_baseline_share_percent": min_share * 100,
                "eligible_months": sum(r["eligible"] for r in rows),
                "event_months": len(events), "event_origin_count": sum(e["event_origin_count"] for e in events),
                "region_quantity_maintained_95_event_months": sum((e["region_quantity_retention_rate"] or 0) >= 0.95 for e in events),
                "mean_gross_complement_rate": statistics.mean(gross) if gross else None,
                "median_gross_complement_rate": statistics.median(gross) if gross else None,
                "mean_net_complement_rate": statistics.mean(net) if net else None,
                "median_net_complement_rate": statistics.median(net) if net else None,
                "mean_origin_quantity_retention_rate": statistics.mean(keep) if keep else None,
                "median_origin_quantity_retention_rate": statistics.median(keep) if keep else None,
            })
    return summaries


def main() -> None:
    origins, origin_hashes = load_origin_quantities()
    origin_codes_by_scope: dict[tuple[int, str, str, int], set[str]] = defaultdict(set)
    for year, item, region, month, origin in origins:
        if year in ANALYSIS_YEARS:
            origin_codes_by_scope[(year, item, region, month)].add(origin)
    monthly = load_monthly()
    overlap_rows = read(PHASE7_OVERLAP)
    rows = [origin_baselines(origins, origin_codes_by_scope, monthly, year, item, region, month) for year in ANALYSIS_YEARS for item, _ in ITEMS for region in sorted(PRIMARY_REGIONS) for month in range(1, 13)]
    target_state_counts = Counter(value["state"] for key, value in origins.items() if key[0] in ANALYSIS_YEARS)
    primary_events = []
    event_matrix = []
    for row in rows:
        for decline in DECLINE_THRESHOLDS:
            for min_share in MIN_BASELINE_SHARES:
                event = event_metrics(row, decline, min_share)
                if event:
                    event_matrix.append(event)
                    if decline == 0.20 and min_share == BASELINE_DECLINE_SHARE:
                        primary_events.append(event)
    sensitivity = summarize_sensitivity(rows, event_matrix)
    recovery = build_recovery(rows)
    pairs = selected_region_pairs(overlap_rows)
    pair_rows = pair_comparisons(rows, monthly, pairs)
    scenarios = scenario_rows(rows)
    # Hand calculation required by Phase 8: one producer loses 100t; other suppliers change +80t and -20t.
    hand_example = {"target_origin_decline_t": 100, "other_origin_changes_t": [80, -20], "gross_complement_rate": 0.8, "net_complement_rate": 0.6, "comparison_supply_change_t": -40}
    assert abs(sum(max(x, 0) for x in hand_example["other_origin_changes_t"]) / 100 - 0.8) < 1e-12
    assert abs(sum(hand_example["other_origin_changes_t"]) / 100 - 0.6) < 1e-12
    assert -100 + sum(hand_example["other_origin_changes_t"]) == -40
    output_blobs = {
        "phase8_monthly_resilience": write("phase8_monthly_resilience", [{k: v for k, v in row.items() if k != "_origins"} for row in rows]),
        "phase8_decline_events": write("phase8_decline_events", primary_events),
        "phase8_event_sensitivity": write("phase8_event_sensitivity", sensitivity),
        "phase8_recovery_episodes": write("phase8_recovery_episodes", recovery),
        "phase8_region_pairs": write("phase8_region_pairs", pair_rows),
        "phase8_scenarios": write("phase8_scenarios", scenarios),
    }
    manifest = {
        "schema_version": 1, "phase": 8, "years": ANALYSIS_YEARS,
        "item_codes": [item for item, _ in ITEMS], "primary_regions": sorted(PRIMARY_REGIONS),
        "baseline": {"method": "leave-one-year-out same-calendar-month median of the other two years", "reference_year_count": 2, "reference_years_by_target_year": {str(year): [y for y in REFERENCE_YEARS if y != year] for year in ANALYSIS_YEARS}, "regional_public_quantity": "Phase 5 published quantity; both reference values must be positive", "origin_quantity": "Phase 5 displayed numeric prefecture quantity; '0' (below display unit) and '-' (no fact) contribute 0, while '…'/missing is excluded; origins must have known values in target and both reference years", "aligned_origin_set": "same eligible origin codes across target and both reference years", "coverage_threshold_percent": COVERAGE_THRESHOLD, "coverage_basis": "positive numeric prefecture quantity sum divided by published regional quantity; coverage >=95% required in target and both reference months"},
        "event_definition": {"primary_decline_threshold_percent": 20, "primary_minimum_baseline_share_percent": 5, "baseline_share_denominator": "sum of leave-one-year-out baseline quantities over the aligned origin set", "sensitivity_decline_threshold_percent": [10, 20, 30], "sensitivity_minimum_baseline_share_percent": [0, 5, 10], "event_grouping": "all qualifying origins in the same item/region/year/month are one event month"},
        "metrics": {"gross_complement_rate": "sum of positive baseline deviations among non-target aligned origins divided by target-origin decline quantity", "net_complement_rate": "sum of signed baseline deviations among non-target aligned origins divided by target-origin decline quantity", "origin_quantity_retention_rate": "aligned-origin actual quantity sum / aligned-origin leave-one-out baseline quantity sum", "region_quantity_retention_rate": "published regional quantity / leave-one-out same-month median published quantity", "recovery": "regional public quantity falls below 95% of same-month baseline; track first subsequent month at 90%, 95%, and 100%, plus next-month sustainability; calendar-year follow-up only", "cumulative_shortage": "sum max(same-month baseline public quantity - observed public quantity, 0) from shortage start through 95% recovery or censoring"},
        "raw_state_treatment": {"0": "below_display_unit; display-value quantity contribution is 0 and state is retained", "-": "no_fact; treated as 0 in displayed-value sums per source definition and state is retained", "…": "unknown_or_uncollected; excluded from aligned origin comparison", "missing": "excluded from aligned origin comparison", "alignment_rule": "target and both reference years must have known (reported, below_display_unit, or no_fact) states for an origin"},
        "analysis_period_origin_state_counts": dict(sorted(target_state_counts.items())),
        "origin_alignment_summary": {"aligned_origin_month_records": sum(r["aligned_origin_count"] for r in rows), "excluded_origin_month_records": sum(r["excluded_origin_count"] for r in rows), "exclusion_reason_counts": dict(Counter(o["reason"] for r in rows for o in r["excluded_origins"]))},
        "pair_comparison": {"selection": "two highest and one lowest Phase 7 mean origin-overlap pairs across eligible 6-item x 3-year x 12-month rows", "threshold_percent": 95, "simultaneous_shortage": "both regions' public quantity ratios are below 95% in same item/year/month", "common_origin_joint_decline": "origin baseline share >=5% in both regions and origin quantity is >=20% below baseline in both"},
        "scenario": {"example": "2024-02 daikon, shared origin with the largest positive two-region baseline overlap in Tokai and Kinki", "assumed_reductions_percent": [20, 50, 100], "direct_exposure": "assumed reduction x baseline origin share", "assumptions": "no substitution, demand response, price response, or routing change"},
        "hand_calculation": hand_example,
        "row_counts": {"monthly_resilience": len(rows), "eligible_monthly_resilience": sum(r["eligible"] for r in rows), "primary_decline_event_months": len(primary_events), "primary_decline_origins": sum(r["event_origin_count"] for r in primary_events), "event_sensitivity_rows": len(sensitivity), "recovery_episodes": len(recovery), "region_pair_months": len(pair_rows), "scenario_rows": len(scenarios)},
        "event_sensitivity": sensitivity,
        "recovery_summary": {str(int(t * 100)): {"recovered": sum(e["recovery_thresholds"][str(int(t * 100))]["status"] == "recovered" for e in recovery), "censored": sum(e["recovery_thresholds"][str(int(t * 100))]["status"] == "censored" for e in recovery), "median_months_to_recovery": statistics.median([e["recovery_thresholds"][str(int(t * 100))]["months_to_recovery"] for e in recovery if e["recovery_thresholds"][str(int(t * 100))]["months_to_recovery"] is not None]) if any(e["recovery_thresholds"][str(int(t * 100))]["months_to_recovery"] is not None for e in recovery) else None} for t in RECOVERY_THRESHOLDS},
        "selected_region_pairs": pairs,
        "region_pair_summary": [{**{k: pair[k] for k in ["pair_type", "region_a_label", "region_b_label", "mean_phase7_overlap"]}, "comparable_rows": sum(r["eligible"] for r in pair_rows if r["region_a_code"] == pair["region_a_code"] and r["region_b_code"] == pair["region_b_code"]), "simultaneous_below_95_rows": sum(r["public_both_below_95_percent"] is True for r in pair_rows if r["region_a_code"] == pair["region_a_code"] and r["region_b_code"] == pair["region_b_code"]), "common_origins_jointly_declined_20_percent": sum(r["common_origins_declined_20_percent_in_both_regions"] for r in pair_rows if r["region_a_code"] == pair["region_a_code"] and r["region_b_code"] == pair["region_b_code"])} for pair in pairs],
        "input_sha256": {"phase5_manifest": sha(PHASE5_MANIFEST), "phase5_monthly_indicators": sha(MONTHLY_PATH), "phase7_origin_overlap": sha(PHASE7_OVERLAP), **origin_hashes},
        "generator_sha256": sha(Path(__file__)),
        "output_sha256": {name: hashlib.sha256(blob).hexdigest() for name, blob in output_blobs.items()},
        "interpretation_limits": ["Three years provide only two reference years per target; baselines are short descriptive reference levels, not long-run normal supply.", "Observed increases in other origins are not proof of intentional substitution or causal compensation.", "The source is wholesale market quantities, not production, retail purchases, or available reserve capacity.", "'0' and '-' contribute zero to display-value sums; '…' and absent cells are excluded, with states and exclusions retained.", "Recovery follow-up is restricted to the same calendar year and is censored at year end or ineligible/missing months."],
    }
    (OUTPUT / "phase8_manifest.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2, allow_nan=False) + "\n", encoding="utf-8")
    print(json.dumps(manifest["row_counts"], ensure_ascii=False))


if __name__ == "__main__":
    main()
