#!/usr/bin/env python3
"""Build Phase 6 price and supply-stability tables from saved Phase 5 inputs."""

from __future__ import annotations

import hashlib
import json
import math
from collections import Counter, defaultdict
from pathlib import Path
from statistics import median
from typing import Any

import phase5_longitudinal as phase5


ROOT = phase5.ROOT
OUT = phase5.OUT
PHASE3_OUT = ROOT / "output/fresh_produce_paper/2024/indicators"
PHASE2_2024 = phase5.PHASE2_2024
MIN_COVERAGE = 95.0


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read(path: Path) -> Any:
    return json.loads(path.read_text(encoding="utf-8"))


def write(name: str, value: Any) -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    target = OUT / f"{name}.json"
    temp = target.with_suffix(".json.tmp")
    temp.write_text(json.dumps(value, ensure_ascii=False, indent=2, allow_nan=False) + "\n", encoding="utf-8")
    temp.replace(target)


def number(value: Any) -> float | None:
    try:
        result = float(value)
    except (TypeError, ValueError):
        return None
    return result if math.isfinite(result) else None


def source_observations() -> tuple[dict[tuple[int, str, str, int], dict[str, dict[str, Any]]], list[dict[str, Any]]]:
    """Read and validate saved Phase 5 captures plus Phase 2 2024 observations."""
    cells: dict[tuple[int, str, str, int], dict[str, dict[str, Any]]] = defaultdict(dict)
    source_manifest: list[dict[str, Any]] = []
    for item, _label in phase5.ITEMS:
        for year in phase5.YEARS[:-1]:
            rows, meta = phase5.historical_rows(item, year)
            source_manifest.append({"item_code": item, **meta})
            for row in rows:
                if row["region_code"] not in phase5.PRIMARY_REGIONS or row["origin_label"] in ("計", "産地計"):
                    continue
                cell = cells[(year, item, row["region_code"], row["month"])]
                origin = row["origin_code"]
                observation = cell.setdefault(origin, {"origin_code": origin, "origin_label": row["origin_label"]})
                if row["measure_label"] == "数量":
                    observation["quantity_t"] = row["quantity_t"]
                    observation["quantity_state"] = row["value_state"]
                elif row["measure_label"] == "価格":
                    observation["price_yen_per_kg"] = row["price_yen_per_kg"]
                    observation["price_state"] = row["value_state"]
        observations_path = PHASE2_2024 / f"{item}.observations.json"
        source = read(observations_path)
        rows = source["observations"]
        source_manifest.append({
            "item_code": item, "year": 2024, "table_id": source["source"]["table_id"],
            "capture_path": str(observations_path.relative_to(ROOT)), "capture_sha256": sha(observations_path),
            "observation_count": len([row for row in rows if not row["is_annual_total"]]),
        })
        for row in rows:
            if row["is_annual_total"] or row["is_origin_total"] or row["region_code"] not in phase5.PRIMARY_REGIONS:
                continue
            cell = cells[(2024, item, row["region_code"], row["month"])]
            origin = row["origin_code"]
            observation = cell.setdefault(origin, {"origin_code": origin, "origin_label": row["origin_label"]})
            value = number(row["numeric_value"]) if row["value_state"] == "reported" else None
            if row["measure_label"] == "数量":
                observation["quantity_t"] = value if value is not None and value > 0 else (0.0 if row["value_state"] in ("below_display_unit", "no_fact") else None)
                observation["quantity_state"] = row["value_state"]
            elif row["measure_label"] == "価格":
                observation["price_yen_per_kg"] = value if value is not None and value > 0 else None
                observation["price_state"] = row["value_state"]
    return cells, source_manifest


def quantile(values: list[float], fraction: float) -> float | None:
    if not values:
        return None
    ordered = sorted(values)
    position = (len(ordered) - 1) * fraction
    lower, upper = math.floor(position), math.ceil(position)
    if lower == upper:
        return ordered[lower]
    return ordered[lower] * (upper - position) + ordered[upper] * (position - lower)


def summarize(values: list[float]) -> dict[str, Any]:
    return {
        "n": len(values),
        "median": median(values) if values else None,
        "q1": quantile(values, 0.25),
        "q3": quantile(values, 0.75),
        "mean": sum(values) / len(values) if values else None,
    }


def ranks(values: list[float]) -> list[float]:
    indexed = sorted(enumerate(values), key=lambda pair: pair[1])
    result = [0.0] * len(values)
    start = 0
    while start < len(indexed):
        end = start + 1
        while end < len(indexed) and indexed[end][1] == indexed[start][1]:
            end += 1
        rank = ((start + 1) + end) / 2
        for offset in range(start, end):
            result[indexed[offset][0]] = rank
        start = end
    return result


def correlation(left: list[float], right: list[float]) -> float | None:
    if len(left) != len(right) or len(left) < 2:
        return None
    lm, rm = sum(left) / len(left), sum(right) / len(right)
    lvar = sum((value - lm) ** 2 for value in left)
    rvar = sum((value - rm) ** 2 for value in right)
    if lvar == 0 or rvar == 0:
        return None
    return sum((a - lm) * (b - rm) for a, b in zip(left, right)) / math.sqrt(lvar * rvar)


def inverse(matrix: list[list[float]]) -> list[list[float]]:
    size = len(matrix)
    work = [row[:] + [1.0 if i == j else 0.0 for j in range(size)] for i, row in enumerate(matrix)]
    for column in range(size):
        pivot = max(range(column, size), key=lambda row: abs(work[row][column]))
        if abs(work[pivot][column]) < 1e-11:
            raise ValueError("fixed-effect design matrix is singular")
        work[column], work[pivot] = work[pivot], work[column]
        scale = work[column][column]
        work[column] = [value / scale for value in work[column]]
        for row in range(size):
            if row == column:
                continue
            factor = work[row][column]
            if factor:
                work[row] = [a - factor * b for a, b in zip(work[row], work[column])]
    return [row[size:] for row in work]


def panel_fit(rows: list[dict[str, Any]], outcome: str, predictors: list[str]) -> dict[str, Any]:
    """OLS with item-region, transition-month, and year fixed effects; cluster SE by item-region."""
    eligible_field = "price_change_eligible" if outcome == "absolute_public_price_change_percent" else "quantity_change_eligible"
    sample = [row for row in rows if row[eligible_field] and row["transition_eligible_95_percent"] and row[outcome] is not None]
    entities = sorted({(row["item_code"], row["region_code"]) for row in sample})
    months = sorted({row["to_month"] for row in sample})
    years = sorted({row["year"] for row in sample})
    columns = ["intercept", *predictors]
    columns += [f"item_region:{item}:{region}" for item, region in entities[1:]]
    columns += [f"to_month:{month}" for month in months[1:]]
    columns += [f"year:{year}" for year in years[1:]]
    x_rows = []
    y_values = []
    clusters = []
    for row in sample:
        entity = (row["item_code"], row["region_code"])
        vector = [1.0]
        for predictor in predictors:
            vector.append(float(row["primary_origin_switched"]) if predictor == "switch" else float(row["composition_change_index"]))
        vector.extend(float((row["item_code"], row["region_code"]) == category) for category in entities[1:])
        vector.extend(float(row["to_month"] == category) for category in months[1:])
        vector.extend(float(row["year"] == category) for category in years[1:])
        x_rows.append(vector)
        y_values.append(float(row[outcome]))
        clusters.append(entity)
    width = len(columns)
    xtx = [[sum(x[i] * x[j] for x in x_rows) for j in range(width)] for i in range(width)]
    xty = [sum(x[i] * y for x, y in zip(x_rows, y_values)) for i in range(width)]
    bread = inverse(xtx)
    beta = [sum(bread[i][j] * xty[j] for j in range(width)) for i in range(width)]
    residuals = [y - sum(a * b for a, b in zip(x, beta)) for x, y in zip(x_rows, y_values)]
    cluster_scores: dict[tuple[str, str], list[float]] = defaultdict(lambda: [0.0] * width)
    for x, residual, cluster in zip(x_rows, residuals, clusters):
        for index, value in enumerate(x):
            cluster_scores[cluster][index] += value * residual
    meat = [[sum(score[i] * score[j] for score in cluster_scores.values()) for j in range(width)] for i in range(width)]
    bread_meat = [[sum(bread[i][a] * meat[a][j] for a in range(width)) for j in range(width)] for i in range(width)]
    correction = (len(cluster_scores) / (len(cluster_scores) - 1)) * ((len(sample) - 1) / (len(sample) - width))
    covariance = [[correction * sum(bread_meat[i][a] * bread[a][j] for a in range(width)) for j in range(width)] for i in range(width)]
    mean_y = sum(y_values) / len(y_values)
    total = sum((value - mean_y) ** 2 for value in y_values)
    residual_sum = sum(value * value for value in residuals)
    coefficients = []
    for index, term in enumerate(columns):
        se = math.sqrt(max(0.0, covariance[index][index]))
        z = beta[index] / se if se else None
        coefficients.append({
            "term": term, "coefficient": beta[index], "cluster_robust_se": se,
            "ci95_low": beta[index] - 1.96 * se, "ci95_high": beta[index] + 1.96 * se,
            "z_statistic": z, "p_value_normal_approximation": math.erfc(abs(z) / math.sqrt(2)) if z is not None else None,
        })
    return {
        "outcome": outcome, "predictors": predictors, "n": len(sample), "item_region_clusters": len(cluster_scores),
        "fixed_effects": ["item_code x region_code", "target_calendar_month", "year"],
        "r_squared": 1 - residual_sum / total if total else None,
        "residual_rmse": math.sqrt(residual_sum / len(sample)),
        "covariance": "CR1 cluster-robust by item x region; normal-approximation p-values and 95% intervals",
        "coefficients": coefficients[:1 + len(predictors)],
    }


def decompose(
    year: int, item: str, region: str, from_month: int, to_month: int,
    previous: dict[str, dict[str, Any]], current: dict[str, dict[str, Any]],
    monthly_index: dict[tuple[int, str, str, int], dict[str, Any]],
) -> dict[str, Any]:
    before_row = monthly_index[(year, item, region, from_month)]
    after_row = monthly_index[(year, item, region, to_month)]
    old_published, new_published = before_row["published_quantity_t"], after_row["published_quantity_t"]
    common = []
    counts = Counter()
    previous_only_quantity = current_only_quantity = 0.0
    previous_unknown_positive = current_unknown_positive = 0.0
    previous_missing_price_quantity = current_missing_price_quantity = 0.0
    for origin in previous.keys() | current.keys():
        old, new = previous.get(origin, {}), current.get(origin, {})
        old_q, new_q = old.get("quantity_t"), new.get("quantity_t")
        old_p, new_p = old.get("price_yen_per_kg"), new.get("price_yen_per_kg")
        old_positive = old_q is not None and old_q > 0
        new_positive = new_q is not None and new_q > 0
        if old_q is None or new_q is None:
            counts["unknown_quantity_on_either_month"] += 1
        if old_positive and not new_positive and new_q is not None:
            previous_only_quantity += old_q
            counts["positive_quantity_one_month_only"] += 1
        if new_positive and not old_positive and old_q is not None:
            current_only_quantity += new_q
            counts["positive_quantity_one_month_only"] += 1
        if old_positive and new_q is None:
            previous_unknown_positive += old_q
            counts["positive_quantity_with_other_month_unknown"] += 1
        if new_positive and old_q is None:
            current_unknown_positive += new_q
            counts["positive_quantity_with_other_month_unknown"] += 1
        if old_positive and old_p is None:
            previous_missing_price_quantity += old_q
        if new_positive and new_p is None:
            current_missing_price_quantity += new_q
        if old_positive and new_positive and old_p is not None and new_p is not None:
            common.append((origin, old_q, new_q, old_p, new_p))
    old_common_q = sum(row[1] for row in common)
    new_common_q = sum(row[2] for row in common)
    old_coverage = old_common_q / old_published * 100 if old_published and old_published > 0 else None
    new_coverage = new_common_q / new_published * 100 if new_published and new_published > 0 else None
    eligible = old_coverage is not None and new_coverage is not None and old_coverage >= MIN_COVERAGE and new_coverage >= MIN_COVERAGE
    out: dict[str, Any] = {
        "year": year, "item_code": item, "region_code": region, "from_month": from_month, "to_month": to_month,
        "public_price_previous_yen_per_kg": before_row["published_price_yen_per_kg"],
        "public_price_current_yen_per_kg": after_row["published_price_yen_per_kg"],
        "public_price_change_yen_per_kg": None, "public_price_change_percent": None,
        "public_quantity_previous_t": old_published, "public_quantity_current_t": new_published,
        "public_quantity_change_t": None, "public_quantity_change_percent": None,
        "common_origin_count": len(common), "previous_common_quantity_t": old_common_q,
        "current_common_quantity_t": new_common_q,
        "previous_common_coverage_percent": old_coverage, "current_common_coverage_percent": new_coverage,
        "previous_common_weighted_price_yen_per_kg": None, "current_common_weighted_price_yen_per_kg": None,
        "common_weighted_price_change_yen_per_kg": None, "within_origin_price_effect_yen_per_kg": None,
        "composition_effect_yen_per_kg": None, "additivity_error_yen_per_kg": None,
        "sensitivity_within_origin_price_effect_yen_per_kg": None,
        "sensitivity_composition_effect_yen_per_kg": None,
        "decomposition_eligible": bool(eligible), "coverage_threshold_percent": MIN_COVERAGE,
        "exclusion_counts": {
            "unknown_quantity_on_either_month": counts["unknown_quantity_on_either_month"],
            "positive_quantity_one_month_only": counts["positive_quantity_one_month_only"],
            "positive_quantity_with_other_month_unknown": counts["positive_quantity_with_other_month_unknown"],
            "price_missing_previous_month_positive_quantity": sum(1 for x in previous.values() if (x.get("quantity_t") or 0) > 0 and x.get("price_yen_per_kg") is None),
            "price_missing_current_month_positive_quantity": sum(1 for x in current.values() if (x.get("quantity_t") or 0) > 0 and x.get("price_yen_per_kg") is None),
        },
        "previous_price_missing_quantity_t": previous_missing_price_quantity,
        "current_price_missing_quantity_t": current_missing_price_quantity,
        "unavailable_reason": None,
    }
    for field, old_value, new_value in (
        ("public_price", out["public_price_previous_yen_per_kg"], out["public_price_current_yen_per_kg"]),
        ("public_quantity", old_published, new_published),
    ):
        change = new_value - old_value if old_value is not None and new_value is not None else None
        pct = change / old_value * 100 if change is not None and old_value > 0 and new_value > 0 else None
        out[f"{field}_change_yen_per_kg" if field == "public_price" else "public_quantity_change_t"] = change
        out[f"{field}_change_percent"] = pct
    if common and old_common_q > 0 and new_common_q > 0:
        old_weights = [row[1] / old_common_q for row in common]
        new_weights = [row[2] / new_common_q for row in common]
        old_prices, new_prices = [row[3] for row in common], [row[4] for row in common]
        old_mean = sum(w * p for w, p in zip(old_weights, old_prices))
        new_mean = sum(w * p for w, p in zip(new_weights, new_prices))
        within = sum((a + b) / 2 * (p1 - p0) for a, b, p0, p1 in zip(old_weights, new_weights, old_prices, new_prices))
        composition = sum((p0 + p1) / 2 * (b - a) for a, b, p0, p1 in zip(old_weights, new_weights, old_prices, new_prices))
        delta = new_mean - old_mean
        out.update({
            "previous_common_weighted_price_yen_per_kg": old_mean,
            "current_common_weighted_price_yen_per_kg": new_mean,
            "common_weighted_price_change_yen_per_kg": delta,
            "within_origin_price_effect_yen_per_kg": within,
            "composition_effect_yen_per_kg": composition,
            "additivity_error_yen_per_kg": within + composition - delta,
            "sensitivity_within_origin_price_effect_yen_per_kg": within,
            "sensitivity_composition_effect_yen_per_kg": composition,
        })
        if not math.isclose(within + composition, delta, rel_tol=1e-10, abs_tol=1e-9):
            raise ValueError(f"price decomposition is not additive: {year}/{item}/{region}/{to_month}")
    if not eligible:
        out["decomposition_eligible"] = False
        out["unavailable_reason"] = "common_origin_quantity_coverage_below_95_percent"
        for field in ("previous_common_weighted_price_yen_per_kg", "current_common_weighted_price_yen_per_kg", "common_weighted_price_change_yen_per_kg", "within_origin_price_effect_yen_per_kg", "composition_effect_yen_per_kg", "additivity_error_yen_per_kg"):
            out[field] = None
    return out


def main() -> None:
    monthly = read(OUT / "monthly_indicators.json")
    transitions = read(OUT / "transitions.json")
    shares = read(OUT / "origin_shares.json")
    same_month_input = read(OUT / "same_month_comparisons.json")
    phase5_manifest = read(OUT / "manifest.json")
    if phase5_manifest["years"] != phase5.YEARS:
        raise ValueError("Phase 5 year coverage changed")
    for name in ("monthly_indicators", "transitions", "same_month_comparisons", "origin_shares"):
        if sha(OUT / f"{name}.json") != phase5_manifest["output_sha256"].get(name):
            raise ValueError(f"Phase 5 {name}.json does not match its manifest")
    monthly_index = {(r["year"], r["item_code"], r["region_code"], r["month"]): r for r in monthly}
    transition_index = {(r["year"], r["item_code"], r["region_code"], r["to_month"]): r for r in transitions}
    same_month_index = {(r["year"], r["item_code"], r["region_code"], r["month"]): r for r in same_month_input}
    origin_cells, source_manifest = source_observations()
    share_index: dict[tuple[int, str, str, int], list[dict[str, Any]]] = defaultdict(list)
    for row in shares:
        share_index[(row["year"], row["item_code"], row["region_code"], row["month"])].append(row)

    monthly_rows = []
    for row in monthly:
        monthly_rows.append({
            "year": row["year"], "item_code": row["item_code"], "region_code": row["region_code"],
            "region_label": row["region_label"], "month": row["month"],
            "survey_frame": "separate_2021" if row["year"] == 2021 else "primary_2022_2024",
            "published_quantity_t": row["published_quantity_t"], "coverage_percent": row["coverage_percent"],
            "quantity_eligible": row["eligible"], "hhi": row["hhi"],
            "top_origin_label": row["top_origin_label"], "top_origin_share": row["top_origin_share"],
            "published_price_yen_per_kg": row["published_price_yen_per_kg"],
            "weighted_origin_price_yen_per_kg": row["weighted_origin_price_yen_per_kg"],
            "weighted_price_coverage_percent": row["weighted_price_coverage_percent"],
            "weighted_price_eligible": row["weighted_price_eligible"],
            "quantity_unavailable_reason": row["unavailable_reason"],
        })

    same_month_rows = []
    for item, _label in phase5.ITEMS:
        for region in sorted(phase5.PRIMARY_REGIONS):
            for month in range(1, 13):
                period_rows = {year: same_month_index[(year, item, region, month)] for year in phase5.YEARS}
                for year in phase5.YEARS:
                    row = period_rows[year]
                    result: dict[str, Any] = {
                        "year": year, "item_code": item, "region_code": region,
                        "region_label": monthly_index[(year, item, region, month)]["region_label"], "month": month,
                        "survey_frame": "separate_2021" if year == 2021 else "primary_2022_2024",
                        "published_price_yen_per_kg": row["published_price_yen_per_kg"],
                        "published_quantity_t": row["published_quantity_t"],
                        "top_origin_label": row["top_origin_label"], "top_origin_share": row["top_origin_share"],
                        "price_reference_mean_yen_per_kg": None, "price_reference_years": [],
                        "price_reference_observations": 0, "price_deviation_yen_per_kg": None,
                        "price_deviation_percent": None, "quantity_reference_mean_t": None,
                        "quantity_reference_years": [], "quantity_reference_observations": 0,
                        "quantity_deviation_t": None, "quantity_deviation_percent": None,
                        "unavailable_reason": "2021_separate_survey_frame" if year == 2021 else None,
                    }
                    if year != 2021:
                        price_refs = [(ref_year, ref["published_price_yen_per_kg"]) for ref_year, ref in period_rows.items() if ref_year in (2022, 2023, 2024) and ref_year != year and ref["published_price_yen_per_kg"] is not None and ref["published_price_yen_per_kg"] > 0]
                        quantity_refs = [(ref_year, ref["published_quantity_t"]) for ref_year, ref in period_rows.items() if ref_year in (2022, 2023, 2024) and ref_year != year and ref["published_quantity_t"] is not None and ref["published_quantity_t"] > 0]
                        result["price_reference_observations"] = len(price_refs)
                        result["price_reference_years"] = [ref_year for ref_year, _ in price_refs]
                        result["quantity_reference_observations"] = len(quantity_refs)
                        result["quantity_reference_years"] = [ref_year for ref_year, _ in quantity_refs]
                        if len(price_refs) >= 2:
                            price_mean = sum(value for _, value in price_refs) / len(price_refs)
                            result["price_reference_mean_yen_per_kg"] = price_mean
                            if row["published_price_yen_per_kg"] is not None and row["published_price_yen_per_kg"] > 0:
                                deviation = row["published_price_yen_per_kg"] - price_mean
                                result["price_deviation_yen_per_kg"] = deviation
                                result["price_deviation_percent"] = deviation / price_mean * 100 if price_mean > 0 else None
                        if len(quantity_refs) >= 2:
                            quantity_mean = sum(value for _, value in quantity_refs) / len(quantity_refs)
                            result["quantity_reference_mean_t"] = quantity_mean
                            if row["published_quantity_t"] is not None and row["published_quantity_t"] > 0:
                                deviation = row["published_quantity_t"] - quantity_mean
                                result["quantity_deviation_t"] = deviation
                                result["quantity_deviation_percent"] = deviation / quantity_mean * 100 if quantity_mean > 0 else None
                        if result["price_deviation_yen_per_kg"] is None and result["quantity_deviation_t"] is None:
                            result["unavailable_reason"] = "fewer_than_two_eligible_reference_years_or_target_missing"
                    same_month_rows.append(result)

    decompositions = []
    for year, item in [(y, i) for y in phase5.YEARS for i, _ in phase5.ITEMS]:
        for region in sorted(phase5.PRIMARY_REGIONS):
            for to_month in range(2, 13):
                previous_key = (year, item, region, to_month - 1)
                current_key = (year, item, region, to_month)
                dec = decompose(year, item, region, to_month - 1, to_month, origin_cells[previous_key], origin_cells[current_key], monthly_index)
                dec["item_label"] = dict(phase5.ITEMS)[item]
                dec["region_label"] = monthly_index[current_key]["region_label"]
                dec["survey_frame"] = "separate_2021" if year == 2021 else "primary_2022_2024"
                decompositions.append(dec)

    # The 2024 primary-region results must reproduce the already published Phase 3 calculation.
    phase3_rows = read(PHASE3_OUT / "price_decompositions.json")
    phase3_manifest = read(PHASE3_OUT / "manifest.json")
    if sha(PHASE3_OUT / "price_decompositions.json") != phase3_manifest["output_sha256"].get("price_decompositions.json"):
        raise ValueError("Phase 3 price_decompositions.json does not match its manifest")
    phase3_index = {(r["year"], r["item_code"], r["region_code"], r["to_month"]): r for r in phase3_rows if r["region_code"] in phase5.PRIMARY_REGIONS}
    verified_phase3 = 0
    for row in decompositions:
        if row["year"] != 2024:
            continue
        reference = phase3_index[(2024, row["item_code"], row["region_code"], row["to_month"])]
        for field, ref_field in (("within_origin_price_effect_yen_per_kg", "within_origin_price_effect_yen_per_kg"), ("composition_effect_yen_per_kg", "composition_effect_yen_per_kg"), ("common_weighted_price_change_yen_per_kg", "weighted_price_change_yen_per_kg")):
            left, right = row[field], reference[ref_field]
            if (left is None) != (right is None) or (left is not None and not math.isclose(left, right, rel_tol=1e-10, abs_tol=1e-8)):
                raise ValueError(f"Phase 3 price decomposition mismatch: {row['item_code']}/{row['region_code']}/{row['to_month']}/{field}: {left} != {right}")
        verified_phase3 += 1

    stability_rows = []
    for t in transitions:
        year, item, region, to_month = t["year"], t["item_code"], t["region_code"], t["to_month"]
        old = monthly_index[(year, item, region, to_month - 1)]
        new = monthly_index[(year, item, region, to_month)]
        price_valid = old["published_price_yen_per_kg"] is not None and new["published_price_yen_per_kg"] is not None and old["published_price_yen_per_kg"] > 0 and new["published_price_yen_per_kg"] > 0
        quantity_valid = old["published_quantity_t"] is not None and new["published_quantity_t"] is not None and old["published_quantity_t"] > 0 and new["published_quantity_t"] > 0
        price_change = new["published_price_yen_per_kg"] - old["published_price_yen_per_kg"] if price_valid else None
        quantity_change = new["published_quantity_t"] - old["published_quantity_t"] if quantity_valid else None
        dec = next(d for d in decompositions if (d["year"], d["item_code"], d["region_code"], d["to_month"]) == (year, item, region, to_month))
        stability_rows.append({
            "year": year, "item_code": item, "region_code": region, "region_label": new["region_label"],
            "from_month": to_month - 1, "to_month": to_month,
            "survey_frame": "separate_2021" if year == 2021 else "primary_2022_2024",
            "transition_eligible_95_percent": t["eligible"], "composition_change_index": t["composition_change_index"],
            "primary_origin_switched": t["primary_origin_switched"], "previous_hhi": old["hhi"], "current_hhi": new["hhi"],
            "hhi_change": new["hhi"] - old["hhi"] if old["hhi"] is not None and new["hhi"] is not None else None,
            "public_price_change_yen_per_kg": price_change,
            "public_price_change_percent": price_change / old["published_price_yen_per_kg"] * 100 if price_valid else None,
            "absolute_public_price_change_percent": abs(price_change / old["published_price_yen_per_kg"] * 100) if price_valid else None,
            "public_quantity_change_t": quantity_change,
            "public_quantity_change_percent": quantity_change / old["published_quantity_t"] * 100 if quantity_valid else None,
            "absolute_public_quantity_change_percent": abs(quantity_change / old["published_quantity_t"] * 100) if quantity_valid else None,
            "quantity_change_direction": "increase" if quantity_change is not None and quantity_change > 0 else "decrease" if quantity_change is not None and quantity_change < 0 else "unchanged" if quantity_change is not None else None,
            "price_change_eligible": price_valid, "quantity_change_eligible": quantity_valid,
            "price_unavailable_reason": None if price_valid else "one_or_both_public_prices_missing_or_previous_not_positive",
            "quantity_unavailable_reason": None if quantity_valid else "one_or_both_public_quantities_missing_or_previous_not_positive",
            "decomposition_eligible": dec["decomposition_eligible"],
        })

    # Compare switching and stable months within item/region/calendar-month strata.
    def group_summary(rows: list[dict[str, Any]], scope: dict[str, Any]) -> dict[str, Any]:
        result: dict[str, Any] = {**scope, "switch_status": rows[0]["primary_origin_switched"] if rows else None}
        for outcome, eligible_field, abs_field, signed_field in (
            ("price", "price_change_eligible", "absolute_public_price_change_percent", "public_price_change_percent"),
            ("quantity", "quantity_change_eligible", "absolute_public_quantity_change_percent", "public_quantity_change_percent"),
        ):
            usable = [r for r in rows if r[eligible_field] and r["transition_eligible_95_percent"]]
            result[f"{outcome}_absolute_percent_change"] = summarize([r[abs_field] for r in usable])
            result[f"{outcome}_signed_percent_change"] = summarize([r[signed_field] for r in usable])
        result["transition_count"] = len(rows)
        return result

    main_rows = [r for r in stability_rows if r["year"] in (2022, 2023, 2024) and r["transition_eligible_95_percent"] and r["primary_origin_switched"] is not None]
    comparison_groups = []
    group_dimensions = [
        ("overall", lambda r: ()),
        ("year", lambda r: (r["year"],)),
        ("item", lambda r: (r["item_code"],)),
        ("region", lambda r: (r["region_code"],)),
        ("calendar_month", lambda r: (r["to_month"],)),
        ("item_region_month", lambda r: (r["item_code"], r["region_code"], r["to_month"])),
    ]
    for scope, key_fn in group_dimensions:
        buckets: dict[tuple[Any, ...], list[dict[str, Any]]] = defaultdict(list)
        for row in main_rows:
            buckets[key_fn(row)].append(row)
        for key, bucket in sorted(buckets.items(), key=lambda pair: tuple(str(x) for x in pair[0])):
            dimensions = dict(zip({"overall": [], "year": ["year"], "item": ["item_code"], "region": ["region_code"], "calendar_month": ["to_month"], "item_region_month": ["item_code", "region_code", "to_month"]}[scope], key))
            for switch_status in (False, True):
                selected = [row for row in bucket if row["primary_origin_switched"] is switch_status]
                if selected:
                    comparison_groups.append({"scope": scope, **group_summary(selected, dimensions)})

    relationship_rows = [r for r in main_rows if r["composition_change_index"] is not None]
    relationships = []
    for name, field in (("absolute_public_price_change_percent", "absolute_public_price_change_percent"), ("absolute_public_quantity_change_percent", "absolute_public_quantity_change_percent")):
        pairs = [(r["composition_change_index"], r[field]) for r in relationship_rows if r[field] is not None and r["price_change_eligible" if "price" in field else "quantity_change_eligible"]]
        relationships.append({"x": "composition_change_index", "y": name, "n": len(pairs), "pearson": correlation([x for x, _ in pairs], [y for _, y in pairs]), "spearman": correlation(ranks([x for x, _ in pairs]), ranks([y for _, y in pairs]))})

    direction_comparisons = []
    for direction in ("decrease", "unchanged", "increase"):
        subset = [r for r in main_rows if r["quantity_change_direction"] == direction and r["price_change_eligible"]]
        direction_comparisons.append({"quantity_change_direction": direction, "price_absolute_percent_change": summarize([r["absolute_public_price_change_percent"] for r in subset]), "price_signed_percent_change": summarize([r["public_price_change_percent"] for r in subset])})

    panel_models = []
    for outcome in ("absolute_public_price_change_percent", "absolute_public_quantity_change_percent"):
        for predictors in (["switch"], ["composition_change_index"], ["switch", "composition_change_index"]):
            panel_models.append(panel_fit(main_rows, outcome, predictors))

    sensitivities = []
    for threshold in (90.0, 95.0, 99.0):
        subset = []
        for t in transitions:
            if t["year"] not in (2022, 2023, 2024):
                continue
            before = monthly_index[(t["year"], t["item_code"], t["region_code"], t["to_month"] - 1)]
            after = monthly_index[(t["year"], t["item_code"], t["region_code"], t["to_month"])]
            eligible = all(r["published_quantity_t"] is not None and r["published_quantity_t"] > 0 and r["coverage_percent"] is not None and r["coverage_percent"] >= threshold for r in (before, after))
            if eligible and t["primary_origin_switched"] is not None:
                row = next(x for x in stability_rows if (x["year"], x["item_code"], x["region_code"], x["to_month"]) == (t["year"], t["item_code"], t["region_code"], t["to_month"]))
                subset.append(row)
        sensitivities.append({"coverage_threshold_percent": threshold, "eligible_transition_count": len(subset), "switching_transition_count": sum(r["primary_origin_switched"] for r in subset), "non_switching_transition_count": sum(not r["primary_origin_switched"] for r in subset), "switching_price_absolute_change": summarize([r["absolute_public_price_change_percent"] for r in subset if r["primary_origin_switched"] and r["price_change_eligible"]]), "non_switching_price_absolute_change": summarize([r["absolute_public_price_change_percent"] for r in subset if not r["primary_origin_switched"] and r["price_change_eligible"]]), "switching_quantity_absolute_change": summarize([r["absolute_public_quantity_change_percent"] for r in subset if r["primary_origin_switched"] and r["quantity_change_eligible"]]), "non_switching_quantity_absolute_change": summarize([r["absolute_public_quantity_change_percent"] for r in subset if not r["primary_origin_switched"] and r["quantity_change_eligible"]])})

    decomposition_sensitivities = []
    for threshold in (90.0, 95.0, 99.0):
        eligible = [row for row in decompositions if row["previous_common_coverage_percent"] is not None and row["current_common_coverage_percent"] is not None and row["previous_common_coverage_percent"] >= threshold and row["current_common_coverage_percent"] >= threshold and row["sensitivity_within_origin_price_effect_yen_per_kg"] is not None]
        within_values = [row["sensitivity_within_origin_price_effect_yen_per_kg"] for row in eligible]
        composition_values = [row["sensitivity_composition_effect_yen_per_kg"] for row in eligible]
        decomposition_sensitivities.append({"coverage_threshold_percent": threshold, "eligible_decomposition_count": len(eligible), "mean_within_origin_price_effect_yen_per_kg": sum(within_values) / len(within_values) if within_values else None, "mean_composition_effect_yen_per_kg": sum(composition_values) / len(composition_values) if composition_values else None, "median_absolute_within_origin_price_effect_yen_per_kg": median(abs(value) for value in within_values) if within_values else None, "median_absolute_composition_effect_yen_per_kg": median(abs(value) for value in composition_values) if composition_values else None})

    phase3_input_hash = sha(PHASE3_OUT / "price_decompositions.json")
    phase5_input_hashes = {name: sha(OUT / f"{name}.json") for name in ("monthly_indicators", "transitions", "same_month_comparisons", "origin_shares", "manifest")}
    outputs = {
        "phase6_same_month_comparisons": same_month_rows,
        "phase6_monthly_stability": monthly_rows,
        "phase6_stability_transitions": stability_rows,
        "phase6_switch_comparisons": comparison_groups,
        "phase6_price_decompositions": decompositions,
    }
    for name, value in outputs.items():
        write(name, value)
    manifest = {
        "schema_version": 1, "phase": 6, "years": phase5.YEARS,
        "primary_years": [2022, 2023, 2024], "separate_descriptive_years": [2021],
        "coverage_threshold_percent": MIN_COVERAGE,
        "units": {"quantity": "t", "price": "円/kg", "change_percent": "%"},
        "methods": {
            "month_to_month": "within-year adjacent months only (February through December); no December-to-January bridge; published price and quantity change rates require positive observations in both months",
            "switch_comparison": "eligible consecutive monthly rows with both months at or above the quantity-coverage threshold; switching is a change in the largest origin by observed quantity",
            "price_decomposition": "common origins with positive quantity and numeric price in both months; weights renormalized within the common set; symmetric mean-share times price change plus mean-price times share change; both months common quantity >=95% of published quantity",
            "quartiles": "linear interpolation at (n-1)*p for p=0.25 and p=0.75",
            "correlation": "Pearson and tie-aware Spearman descriptive correlations; no causal interpretation",
            "survey_frame": "2021 displayed separately; primary summaries use 2022–2024 because the survey target changed in 2022",
        },
        "source_hashes": {
            "phase5_manifest_sha256": sha(OUT / "manifest.json"),
            "phase5_inputs_manifest_sha256": sha(phase5.PHASE5_INPUTS / "manifest.json"),
            "phase2_2024_observations": {item: sha(PHASE2_2024 / f"{item}.observations.json") for item, _ in phase5.ITEMS},
            "phase3_price_decompositions_sha256": phase3_input_hash,
            "phase3_manifest_sha256": sha(PHASE3_OUT / "manifest.json"),
            "phase5_json_sha256": phase5_input_hashes,
            "phase6_generator_sha256": sha(Path(__file__).resolve()),
        },
        "source_inputs": source_manifest,
        "row_counts": {"same_month_comparisons": len(same_month_rows), "monthly_stability": len(monthly_rows), "stability_transitions": len(stability_rows), "switch_comparisons": len(comparison_groups), "price_decompositions": len(decompositions)},
        "eligibility_counts": {
            "main_analysis_transitions_95_percent": sum(r["transition_eligible_95_percent"] for r in main_rows),
            "switch_transitions": sum(r["primary_origin_switched"] for r in main_rows),
            "non_switch_transitions": sum(not r["primary_origin_switched"] for r in main_rows),
            "public_price_changes": sum(r["price_change_eligible"] for r in main_rows),
            "public_quantity_changes": sum(r["quantity_change_eligible"] for r in main_rows),
            "price_decompositions_95_percent": sum(r["decomposition_eligible"] for r in decompositions),
            "phase3_2024_rows_verified": verified_phase3,
        },
        "switch_comparison_overall": [r for r in comparison_groups if r["scope"] == "overall"],
        "composition_change_relationships": relationships,
        "quantity_direction_price_comparisons": direction_comparisons,
        "panel_models": panel_models,
        "coverage_sensitivity": sensitivities,
        "decomposition_coverage_sensitivity": decomposition_sensitivities,
        "unavailable_reason_counts": {
            "price_change": dict(Counter(r["price_unavailable_reason"] for r in stability_rows if r["price_unavailable_reason"])),
            "quantity_change": dict(Counter(r["quantity_unavailable_reason"] for r in stability_rows if r["quantity_unavailable_reason"])),
            "decomposition": dict(Counter(r["unavailable_reason"] for r in decompositions if r["unavailable_reason"])),
        },
        "outputs": {
            "same_month_comparisons": "phase6_same_month_comparisons.json",
            "monthly_stability": "phase6_monthly_stability.json",
            "stability_transitions": "phase6_stability_transitions.json",
            "switch_comparisons": "phase6_switch_comparisons.json",
            "price_decompositions": "phase6_price_decompositions.json",
        },
    }
    manifest["output_sha256"] = {filename: sha(OUT / filename) for filename in manifest["outputs"].values()}
    write("phase6_manifest", manifest)
    print(json.dumps({"output_dir": str(OUT), "row_counts": manifest["row_counts"], "eligibility_counts": manifest["eligibility_counts"], "switch_comparison_overall": manifest["switch_comparison_overall"], "coverage_sensitivity": sensitivities}, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
