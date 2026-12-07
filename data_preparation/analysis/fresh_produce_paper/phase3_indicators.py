#!/usr/bin/env python3
"""Build Phase 3 descriptive indicators from the Phase 2 JSON captures.

Uses only the Python standard library. Input values and value states remain
unaltered; this script creates derived outputs under output/ only.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
from collections import Counter
from pathlib import Path
from typing import Any


ROOT = Path(__file__).resolve().parents[2]
INPUT_DIR = ROOT / "output/fresh_produce_paper/2024/vegetable_origin"
OUTPUT_DIR = ROOT / "output/fresh_produce_paper/2024/indicators"
ITEMS = [
    (product["key"], product["label"])
    for product in json.loads((ROOT / "inspections/vegetable_production_relay/product_inventory_2024_candidates.json").read_text(encoding="utf-8"))["products"]
]
MIN_COVERAGE_PERCENT = 95.0


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def path_reference(path: Path) -> str:
    try:
        return path.relative_to(ROOT).as_posix()
    except ValueError:
        return str(path)


def read_json(path: Path) -> Any:
    return json.loads(path.read_text(encoding="utf-8"))


def write_json(path: Path, value: Any) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_suffix(path.suffix + ".tmp")
    tmp.write_text(
        json.dumps(value, ensure_ascii=False, indent=2, allow_nan=False) + "\n",
        encoding="utf-8",
    )
    tmp.replace(path)


def formula_examples() -> dict[str, Any]:
    shares = [0.6, 0.4]
    hhi = sum(value * value for value in shares)
    shannon = -sum(value * math.log(value) for value in shares)
    identical_turnover = sum(abs(a - b) for a, b in zip(shares, shares)) / 2
    complete_turnover = sum(abs(a - b) for a, b in zip([1.0, 0.0], [0.0, 1.0])) / 2
    previous_weights, current_weights = [0.6, 0.4], [0.4, 0.6]
    previous_prices, current_prices = [100.0, 200.0], [110.0, 190.0]
    delta_price = sum(w * p for w, p in zip(current_weights, current_prices)) - sum(
        w * p for w, p in zip(previous_weights, previous_prices)
    )
    price_effect = sum(
        ((w0 + w1) / 2) * (p1 - p0)
        for w0, w1, p0, p1 in zip(
            previous_weights, current_weights, previous_prices, current_prices
        )
    )
    composition_effect = sum(
        ((p0 + p1) / 2) * (w1 - w0)
        for w0, w1, p0, p1 in zip(
            previous_weights, current_weights, previous_prices, current_prices
        )
    )
    zero_denominator_ineligible = not (0 > 0 and 0 > 0 and 100.0 >= MIN_COVERAGE_PERCENT)
    low_coverage_ineligible = not (100 > 0 and 100 > 0 and 94.99 >= MIN_COVERAGE_PERCENT)
    assert math.isclose(sum(shares), 1.0)
    assert math.isclose(hhi, 0.52)
    assert math.isclose(1 / hhi, 1.923076923076923)
    assert math.isclose(shannon, 0.6730116670092565)
    assert math.isclose(identical_turnover, 0.0)
    assert math.isclose(complete_turnover, 1.0)
    assert math.isclose(delta_price, 18.0)
    assert math.isclose(price_effect + composition_effect, delta_price)
    assert zero_denominator_ineligible
    assert low_coverage_ineligible
    return {
        "passed": True,
        "two_origin_shares": shares,
        "hhi": hhi,
        "effective_origin_count": 1 / hhi,
        "shannon": shannon,
        "identical_composition_turnover": identical_turnover,
        "complete_replacement_turnover": complete_turnover,
        "price_change": delta_price,
        "within_origin_price_effect": price_effect,
        "composition_effect": composition_effect,
        "price_decomposition_additivity_error": price_effect + composition_effect - delta_price,
        "unavailable_case_zero_denominator_rejected": zero_denominator_ineligible,
        "unavailable_case_94_99_percent_coverage_rejected": low_coverage_ineligible,
    }


def quantity_value(row: dict[str, Any]) -> float | None:
    if row["value_state"] == "reported" and row["numeric_value"] is not None:
        value = float(row["numeric_value"])
        if value < 0:
            raise ValueError(f"negative source quantity: {row}")
        return value
    return None


def make_monthly_row(
    item_code: str,
    item_label: str,
    region: dict[str, Any],
    month: int,
    origins: dict[str, dict[str, Any]],
    validation: dict[str, Any],
) -> tuple[dict[str, Any], list[dict[str, Any]], dict[str, Any]]:
    quantities = {
        code: item["quantity"]
        for code, item in origins.items()
        if item["quantity"] is not None and item["quantity"] > 0
    }
    denominator = sum(quantities.values())
    published_quantity = validation["published_quantity_t"]
    coverage = validation["origin_quantity_coverage_percent"]
    eligible_reason = None
    if published_quantity is None or published_quantity <= 0:
        eligible_reason = "published_quantity_not_positive_numeric"
    elif denominator <= 0:
        eligible_reason = "observed_origin_sum_not_positive"
    elif coverage is None or coverage < MIN_COVERAGE_PERCENT:
        eligible_reason = "origin_quantity_coverage_below_95_percent"
    eligible = eligible_reason is None

    shares = []
    for code, quantity in quantities.items():
        source = origins[code]
        shares.append(
            {
                "origin_code": code,
                "origin_label": source["origin_label"],
                "quantity_t": quantity,
                "share": quantity / denominator,
            }
        )
    shares.sort(key=lambda row: (-row["share"], row["origin_code"]))
    hhi = sum(row["share"] ** 2 for row in shares) if eligible else None
    shannon = (
        -sum(row["share"] * math.log(row["share"]) for row in shares if row["share"] > 0)
        if eligible
        else None
    )
    top = shares[0] if shares and eligible else None
    if eligible and not math.isclose(sum(row["share"] for row in shares), 1.0, rel_tol=1e-12, abs_tol=1e-12):
        raise ValueError(f"origin shares do not sum to one: {item_code}/{region}/{month}")
    state_counts = Counter(item["quantity_state"] for item in origins.values())
    price_pair_counts = Counter(
        "positive_quantity_and_reported_price"
        if item["quantity"] is not None
        and item["quantity"] > 0
        and item["price"] is not None
        else "other"
        for item in origins.values()
    )
    weighted_price_quantity_share = validation[
        "weighted_price_quantity_share_of_published_percent"
    ]
    weighted_price_reason = None
    if validation["origin_weighted_price_yen_per_kg"] is None:
        weighted_price_reason = "no_positive_quantity_with_numeric_price"
    elif weighted_price_quantity_share is None or weighted_price_quantity_share < MIN_COVERAGE_PERCENT:
        weighted_price_reason = "weighted_price_quantity_coverage_below_95_percent"
    row = {
        "year": 2024,
        "item_code": item_code,
        "item_label": item_label,
        "table_id": validation["table_id"],
        "region_code": region["code"],
        "region_label": region["label"],
        "region_is_subset": region["is_subset"],
        "month": month,
        "period_code": validation["period_code"],
        "quantity_unit": "t",
        "price_unit": "円/kg",
        "published_quantity_t": published_quantity,
        "origin_quantity_sum_t": denominator if denominator > 0 else None,
        "origin_quantity_difference_vs_published_t": validation[
            "origin_quantity_difference_vs_published_t"
        ],
        "origin_quantity_coverage_percent": coverage,
        "origin_quantity_state_counts": dict(sorted(state_counts.items())),
        "observed_origin_count": len(shares),
        "supply_share_denominator_t": denominator if denominator > 0 else None,
        "supply_share_eligible": eligible,
        "supply_share_unavailable_reason": eligible_reason,
        "hhi": hhi,
        "effective_origin_count": 1 / hhi if hhi is not None else None,
        "shannon_index": shannon,
        "top_origin_code": top["origin_code"] if top else None,
        "top_origin_label": top["origin_label"] if top else None,
        "top_origin_share": top["share"] if top else None,
        "second_origin_code": shares[1]["origin_code"] if eligible and len(shares) > 1 else None,
        "second_origin_share": shares[1]["share"] if eligible and len(shares) > 1 else None,
        "top_origin_share_margin": (
            shares[0]["share"] - shares[1]["share"]
            if eligible and len(shares) > 1
            else None
        ),
        "published_price_yen_per_kg": validation["published_price_yen_per_kg"],
        "origin_weighted_price_yen_per_kg": validation[
            "origin_weighted_price_yen_per_kg"
        ],
        "weighted_price_eligible": weighted_price_reason is None,
        "weighted_price_unavailable_reason": weighted_price_reason,
        "weighted_price_difference_vs_published_yen_per_kg": validation[
            "weighted_price_difference_vs_published_yen_per_kg"
        ],
        "weighted_price_quantity_share_of_published_percent": validation[
            "weighted_price_quantity_share_of_published_percent"
        ],
        "weighted_price_denominator_t": validation["weighted_price_denominator_t"],
        "price_origin_pair_counts": dict(sorted(price_pair_counts.items())),
        "source_price_state_counts": validation["price_origin_state_counts"],
        "price_use_note": "Published price and origin weighted price are retained separately; the latter is not a replacement for the published total.",
    }
    return row, shares, {
        "eligible": eligible,
        "unavailable_reason": eligible_reason,
        "shares": {s["origin_code"]: s["share"] for s in shares},
        "top_origin_code": top["origin_code"] if top else None,
        "top_origin_share": top["share"] if top else None,
        "top_origin_share_margin": (
            shares[0]["share"] - shares[1]["share"]
            if eligible and len(shares) > 1
            else None
        ),
    }


def transition_row(
    item_code: str,
    item_label: str,
    table_id: str,
    region: dict[str, Any],
    month: int,
    previous: dict[str, Any] | None,
    current: dict[str, Any],
    current_origins: dict[str, dict[str, Any]],
    previous_origins: dict[str, dict[str, Any]] | None,
) -> tuple[dict[str, Any], dict[str, Any]]:
    base = {
        "year": 2024,
        "item_code": item_code,
        "item_label": item_label,
        "table_id": table_id,
        "region_code": region["code"],
        "region_label": region["label"],
        "region_is_subset": region["is_subset"],
        "from_month": month - 1 if month > 1 else None,
        "to_month": month,
        "previous_origin_quantity_coverage_percent": (
            previous["coverage_percent"] if previous else None
        ),
        "current_origin_quantity_coverage_percent": current["coverage_percent"],
        "previous_published_quantity_t": previous["published_quantity_t"] if previous else None,
        "current_published_quantity_t": current["published_quantity_t"],
    }
    transition: dict[str, Any] = {
        **base,
        "composition_change_index": None,
        "composition_overlap": None,
        "previous_primary_origin_code": previous["top_origin_code"] if previous else None,
        "current_primary_origin_code": current["top_origin_code"],
        "primary_origin_switched": None,
        "previous_primary_origin_share_margin": previous["top_origin_share_margin"] if previous else None,
        "primary_origin_share_margin": None,
        "transition_eligible": False,
        "unavailable_reason": None,
    }
    decomposition: dict[str, Any] = {
        **base,
        "common_origin_count": 0,
        "previous_common_quantity_t": None,
        "current_common_quantity_t": None,
        "previous_common_quantity_share_of_published_percent": None,
        "current_common_quantity_share_of_published_percent": None,
        "previous_common_weighted_price_yen_per_kg": None,
        "current_common_weighted_price_yen_per_kg": None,
        "weighted_price_change_yen_per_kg": None,
        "within_origin_price_effect_yen_per_kg": None,
        "composition_effect_yen_per_kg": None,
        "additivity_error_yen_per_kg": None,
        "decomposition_eligible": False,
        "unavailable_reason": None,
        "unknown_quantity_origin_count": None,
        "price_missing_on_positive_quantity_origin_count": None,
        "previous_price_missing_quantity_origin_count": None,
        "current_price_missing_quantity_origin_count": None,
        "previous_price_missing_quantity_t": None,
        "current_price_missing_quantity_t": None,
        "one_sided_positive_quantity_origin_count": None,
        "previous_only_positive_quantity_t": None,
        "current_only_positive_quantity_t": None,
        "known_positive_quantity_with_other_month_unknown_count": None,
        "previous_positive_quantity_with_other_month_unknown_t": None,
        "current_positive_quantity_with_other_month_unknown_t": None,
    }
    if month == 1:
        transition["unavailable_reason"] = "no_previous_month_in_2024"
        decomposition["unavailable_reason"] = "no_previous_month_in_2024"
        return transition, decomposition

    assert previous is not None and previous_origins is not None
    if not previous["eligible"] or not current["eligible"]:
        reasons = []
        if not previous["eligible"]:
            reasons.append(f"previous_month:{previous['unavailable_reason']}")
        if not current["eligible"]:
            reasons.append(f"current_month:{current['unavailable_reason']}")
        transition["unavailable_reason"] = ";".join(reasons)
    else:
        prior_shares, current_shares = previous["shares"], current["shares"]
        codes = set(prior_shares) | set(current_shares)
        change = sum(abs(current_shares.get(code, 0) - prior_shares.get(code, 0)) for code in codes) / 2
        transition.update(
            {
                "composition_change_index": change,
                "composition_overlap": 1 - change,
                "primary_origin_switched": previous["top_origin_code"]
                != current["top_origin_code"],
                "primary_origin_share_margin": current.get("top_origin_share_margin"),
                "transition_eligible": True,
            }
        )

    if not previous["eligible"] or not current["eligible"]:
        decomposition["unavailable_reason"] = transition["unavailable_reason"]
        return transition, decomposition

    all_codes = (set(previous_origins) | set(current_origins)) - {"__published_quantity__"}
    common = []
    one_sided_positive = 0
    previous_only_quantity = 0.0
    current_only_quantity = 0.0
    unknown_quantity = 0
    positive_with_unknown_other_month = 0
    previous_positive_with_unknown = 0.0
    current_positive_with_unknown = 0.0
    previous_missing_price_count = 0
    current_missing_price_count = 0
    missing_price_codes = set()
    previous_missing_price_quantity = 0.0
    current_missing_price_quantity = 0.0
    for code in all_codes:
        old = previous_origins.get(code, {})
        new = current_origins.get(code, {})
        old_q, new_q = old.get("quantity"), new.get("quantity")
        old_p, new_p = old.get("price"), new.get("price")
        old_state, new_state = old.get("quantity_state"), new.get("quantity_state")
        old_unknown = old_state == "unknown_or_uncollected"
        new_unknown = new_state == "unknown_or_uncollected"
        if old_unknown or new_unknown:
            unknown_quantity += 1
        old_positive = old_q is not None and old_q > 0
        new_positive = new_q is not None and new_q > 0
        old_known_absent = old_state in ("below_display_unit", "no_fact")
        new_known_absent = new_state in ("below_display_unit", "no_fact")
        if old_unknown or new_unknown:
            if old_positive or new_positive:
                positive_with_unknown_other_month += 1
                previous_positive_with_unknown += old_q or 0.0
                current_positive_with_unknown += new_q or 0.0
            continue
        if old_positive and new_known_absent:
            one_sided_positive += 1
            previous_only_quantity += old_q
            continue
        if new_positive and old_known_absent:
            one_sided_positive += 1
            current_only_quantity += new_q
            continue
        if old_positive and new_positive:
            if old_p is None:
                previous_missing_price_count += 1
                previous_missing_price_quantity += old_q
                missing_price_codes.add(code)
            if new_p is None:
                current_missing_price_count += 1
                current_missing_price_quantity += new_q
                missing_price_codes.add(code)
        if old_positive and new_positive and old_p is not None and new_p is not None:
            common.append((code, old_q, new_q, old_p, new_p))

    decomposition.update(
        {
            "common_origin_count": len(common),
            "one_sided_positive_quantity_origin_count": one_sided_positive,
            "previous_only_positive_quantity_t": previous_only_quantity,
            "current_only_positive_quantity_t": current_only_quantity,
            "unknown_quantity_origin_count": unknown_quantity,
            "known_positive_quantity_with_other_month_unknown_count": positive_with_unknown_other_month,
            "previous_positive_quantity_with_other_month_unknown_t": previous_positive_with_unknown,
            "current_positive_quantity_with_other_month_unknown_t": current_positive_with_unknown,
            "price_missing_on_positive_quantity_origin_count": len(missing_price_codes),
            "previous_price_missing_quantity_origin_count": previous_missing_price_count,
            "current_price_missing_quantity_origin_count": current_missing_price_count,
            "previous_price_missing_quantity_t": previous_missing_price_quantity,
            "current_price_missing_quantity_t": current_missing_price_quantity,
        }
    )
    sum_old_q = sum(row[1] for row in common)
    sum_new_q = sum(row[2] for row in common)
    if not common or sum_old_q <= 0 or sum_new_q <= 0:
        decomposition["unavailable_reason"] = "no_common_origins_with_positive_quantity_and_numeric_price"
        return transition, decomposition

    old_w = [row[1] / sum_old_q for row in common]
    new_w = [row[2] / sum_new_q for row in common]
    old_p = [row[3] for row in common]
    new_p = [row[4] for row in common]
    old_mean = sum(w * p for w, p in zip(old_w, old_p))
    new_mean = sum(w * p for w, p in zip(new_w, new_p))
    price_effect = sum(((w0 + w1) / 2) * (p1 - p0) for w0, w1, p0, p1 in zip(old_w, new_w, old_p, new_p))
    composition_effect = sum(((p0 + p1) / 2) * (w1 - w0) for w0, w1, p0, p1 in zip(old_w, new_w, old_p, new_p))
    delta = new_mean - old_mean
    old_published = previous_origins["__published_quantity__"]
    new_published = current_origins["__published_quantity__"]
    old_common_coverage = 100 * sum_old_q / old_published if old_published and old_published > 0 else None
    new_common_coverage = 100 * sum_new_q / new_published if new_published and new_published > 0 else None
    decomposition.update(
        {
            "previous_common_quantity_t": sum_old_q,
            "current_common_quantity_t": sum_new_q,
            "previous_common_quantity_share_of_published_percent": old_common_coverage,
            "current_common_quantity_share_of_published_percent": new_common_coverage,
            "previous_common_weighted_price_yen_per_kg": old_mean,
            "current_common_weighted_price_yen_per_kg": new_mean,
            "weighted_price_change_yen_per_kg": delta,
            "within_origin_price_effect_yen_per_kg": price_effect,
            "composition_effect_yen_per_kg": composition_effect,
            "additivity_error_yen_per_kg": price_effect + composition_effect - delta,
        }
    )
    if (
        old_common_coverage is None
        or new_common_coverage is None
        or old_common_coverage < MIN_COVERAGE_PERCENT
        or new_common_coverage < MIN_COVERAGE_PERCENT
    ):
        for field in (
            "previous_common_weighted_price_yen_per_kg",
            "current_common_weighted_price_yen_per_kg",
            "weighted_price_change_yen_per_kg",
            "within_origin_price_effect_yen_per_kg",
            "composition_effect_yen_per_kg",
            "additivity_error_yen_per_kg",
        ):
            decomposition[field] = None
        decomposition["unavailable_reason"] = "common_origin_quantity_coverage_below_95_percent"
        return transition, decomposition
    decomposition["decomposition_eligible"] = True
    if not math.isclose(price_effect + composition_effect, delta, rel_tol=1e-10, abs_tol=1e-9):
        raise ValueError(f"price decomposition is not additive: {decomposition}")
    return transition, decomposition


def analyze_item(item_code: str, item_label: str, input_dir: Path) -> dict[str, Any]:
    observations_path = input_dir / f"{item_code}.observations.json"
    validation_path = input_dir / f"{item_code}.validation.json"
    source = read_json(observations_path)
    validation = read_json(validation_path)
    if source["source"]["product_key"] != item_code or source["source"]["table_id"] == "":
        raise ValueError(f"unexpected source identity for {item_code}")
    if len(source["observations"]) != 14_976 or validation["row_count"] != 144:
        raise ValueError(f"unexpected source grid size for {item_code}")

    regions = [dict(entry) for entry in source["dimensions"]["region"]]
    origins = [entry for entry in source["dimensions"]["origin"] if not entry["is_total"]]
    if len(regions) != 12 or len(origins) != 47:
        raise ValueError(f"unexpected monthly axes for {item_code}")
    validation_by_key = {
        (row["region_code"], row["month"]): row for row in validation["rows"]
    }
    by_key: dict[tuple[str, int, str], dict[str, Any]] = {}
    for row in source["observations"]:
        if row["is_annual_total"] or row["is_origin_total"]:
            continue
        if row["measure_label"] not in ("数量", "価格"):
            raise ValueError(f"unexpected measure in {item_code}: {row['measure_label']}")
        key = (row["region_code"], row["month"], row["origin_code"])
        current = by_key.setdefault(
            key,
            {
                "origin_code": row["origin_code"],
                "origin_label": row["origin_label"],
                "quantity": None,
                "quantity_state": None,
                "price": None,
                "price_state": None,
            },
        )
        field = "quantity" if row["measure_label"] == "数量" else "price"
        state_field = "quantity_state" if field == "quantity" else "price_state"
        if current[state_field] is not None:
            raise ValueError(f"duplicate observation key in {item_code}: {key} {field}")
        current[field] = quantity_value(row) if field == "quantity" else (
            float(row["numeric_value"])
            if row["value_state"] == "reported" and row["numeric_value"] is not None
            else None
        )
        current[state_field] = row["value_state"]

    expected_pairs = 12 * 12 * 47
    if len(by_key) != expected_pairs:
        raise ValueError(f"incomplete prefecture-month grid for {item_code}: {len(by_key)}")

    monthly_rows = []
    share_rows = []
    transition_rows = []
    decomposition_rows = []
    monthly_details: dict[tuple[str, int], dict[str, Any]] = {}
    origin_details: dict[tuple[str, int], dict[str, dict[str, Any]]] = {}
    for region in regions:
        for month in range(1, 13):
            origin_map = {
                code: value
                for (region_code, row_month, code), value in by_key.items()
                if region_code == region["code"] and row_month == month
            }
            if len(origin_map) != 47:
                raise ValueError(f"incomplete prefecture axis in {item_code}/{region}/{month}")
            check = validation_by_key.get((region["code"], month))
            if check is None:
                raise ValueError(f"missing validation row in {item_code}/{region}/{month}")
            monthly, shares, detail = make_monthly_row(
                item_code, item_label, region, month, origin_map, check
            )
            monthly_rows.append(monthly)
            for share in shares:
                share_rows.append(
                    {
                        "year": 2024,
                        "item_code": item_code,
                        "item_label": item_label,
                        "table_id": check["table_id"],
                        "region_code": region["code"],
                        "region_label": region["label"],
                        "region_is_subset": region["is_subset"],
                        "month": month,
                        "supply_share_eligible": detail["eligible"],
                        "origin_quantity_coverage_percent": check["origin_quantity_coverage_percent"],
                        "share_denominator_t": monthly["supply_share_denominator_t"],
                        **share,
                    }
                )
            origin_map["__published_quantity__"] = check["published_quantity_t"]
            detail["coverage_percent"] = check["origin_quantity_coverage_percent"]
            detail["published_quantity_t"] = check["published_quantity_t"]
            origin_details[(region["code"], month)] = origin_map
            monthly_details[(region["code"], month)] = detail
    for region in regions:
        for month in range(1, 13):
            transition, decomposition = transition_row(
                item_code,
                item_label,
                source["source"]["table_id"],
                region,
                month,
                monthly_details.get((region["code"], month - 1)),
                monthly_details[(region["code"], month)],
                origin_details[(region["code"], month)],
                origin_details.get((region["code"], month - 1)),
            )
            transition_rows.append(transition)
            decomposition_rows.append(decomposition)
    return {
        "source": {
            "item_code": item_code,
            "table_id": source["source"]["table_id"],
            "observations_path": path_reference(observations_path),
            "observations_sha256": sha256(observations_path),
            "validation_path": path_reference(validation_path),
            "validation_sha256": sha256(validation_path),
        },
        "regions": regions,
        "monthly": monthly_rows,
        "shares": share_rows,
        "transitions": transition_rows,
        "decompositions": decomposition_rows,
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--input-dir", type=Path, default=INPUT_DIR, help="Phase 2 vegetable_origin directory"
    )
    parser.add_argument(
        "--output-dir", type=Path, default=OUTPUT_DIR, help="output directory for Phase 4 JSON"
    )
    args = parser.parse_args()

    input_dir = args.input_dir.resolve()
    output_dir = args.output_dir.resolve()
    formula_check = formula_examples()
    analyzed = [analyze_item(code, label, input_dir) for code, label in ITEMS]
    regions_by_code = {region["code"]: region for item in analyzed for region in item["regions"]}
    monthly = [row for item in analyzed for row in item["monthly"]]
    shares = [row for item in analyzed for row in item["shares"]]
    transitions = [row for item in analyzed for row in item["transitions"]]
    decompositions = [row for item in analyzed for row in item["decompositions"]]

    summaries = []
    for item in analyzed:
        for region in item["regions"]:
            eligible_transition_values = [
                row["composition_change_index"]
                for row in item["transitions"]
                if row["region_code"] == region["code"] and row["transition_eligible"]
            ]
            summaries.append(
                {
                    "item_code": item["source"]["item_code"],
                    "table_id": item["source"]["table_id"],
                    "region_code": region["code"],
                    "region_label": region["label"],
                    "region_is_subset": region["is_subset"],
                    "mean_2024_adjacent_month_composition_change": (
                        sum(eligible_transition_values) / len(eligible_transition_values)
                        if eligible_transition_values
                        else None
                    ),
                    "eligible_adjacent_month_pairs": len(eligible_transition_values),
                    "seasonal_relay_intensity": None,
                    "seasonal_relay_intensity_unavailable_reason": "2024 single-year data cannot define a multi-year same-month seasonal baseline",
                }
            )

    manifest = {
        "schema_version": 1,
        "generated_by": "analysis/fresh_produce_paper/phase3_indicators.py",
        "generator_sha256": sha256(Path(__file__).resolve()),
        "year": 2024,
        "coverage_threshold_percent": MIN_COVERAGE_PERCENT,
        "input_mode": "Phase 2 saved observations and validation JSON; no source re-fetch",
        "units": {"quantity": "t", "price": "円/kg"},
        "rules": {
            "monthly_rows": "one row per item x consumer-region x month; parent regions and subregions remain separate",
            "origin_total": "excluded; only prefecture origins are used",
            "annual_total": "excluded from monthly indicators",
            "quantity_states": "only positive reported numeric prefecture quantities enter shares; below-display 0 and no_fact are excluded as zero displayed contribution; unknown_or_uncollected remains excluded and coverage is reported",
            "share_denominator": "sum of observed positive displayed prefecture quantities",
            "eligibility": "positive published quantity, positive observed prefecture denominator, and Phase 2 quantity coverage >=95%; otherwise concentration/transition metrics are null with a reason",
            "price_weighted_average": "Phase 2 weighted-price validation retained; published total price remains separate; weighted-price quantity coverage must be >=95% for eligible use",
            "monthly_transition": "only adjacent calendar months, never bridging missing/ineligible months; turnover is total variation distance and overlap is 1 minus turnover",
            "price_decomposition": "common prefectures with positive numeric quantity and numeric price in both months; symmetric mean-share and mean-price decomposition, conditional weights normalized within the common set; each month common quantity must cover >=95% of published quantity",
            "seasonal_baseline": "not estimated from one year; only chronological adjacent-month change is summarized",
            "annual_comparison": "not performed; Phase 2 2021/22 survey-frame boundary is documented separately",
        },
        "formula_examples": formula_check,
        "sources": [item["source"] for item in analyzed],
        "row_counts": {
            "monthly_indicators": len(monthly),
            "origin_shares": len(shares),
            "monthly_transitions": len(transitions),
            "price_decompositions": len(decompositions),
            "seasonal_summaries": len(summaries),
        },
        "eligibility_counts": {
            "monthly_supply_rows_eligible": sum(row["supply_share_eligible"] for row in monthly),
            "monthly_weighted_price_rows_eligible": sum(row["weighted_price_eligible"] for row in monthly),
            "monthly_transitions_eligible": sum(row["transition_eligible"] for row in transitions),
            "price_decompositions_eligible": sum(row["decomposition_eligible"] for row in decompositions),
        },
        "item_summaries": summaries,
        "outputs": {
            "items": "items.json",
            "regions": "regions.json",
            "months": "months.json",
            "monthly_indicators": "monthly_indicators.json",
            "origin_shares": "origin_shares.json",
            "transitions": "transitions.json",
            "price_decompositions": "price_decompositions.json",
            "seasonal_summaries": "seasonal_summaries.json",
            "manifest": "manifest.json",
        },
    }
    write_json(output_dir / "items.json", [{"code": code, "label": label} for code, label in ITEMS])
    write_json(
        output_dir / "regions.json",
        sorted(regions_by_code.values(), key=lambda row: row["code"]),
    )
    write_json(output_dir / "months.json", [{"month": month} for month in range(1, 13)])
    write_json(output_dir / "monthly_indicators.json", monthly)
    write_json(output_dir / "origin_shares.json", shares)
    write_json(output_dir / "transitions.json", transitions)
    write_json(output_dir / "price_decompositions.json", decompositions)
    write_json(output_dir / "seasonal_summaries.json", summaries)
    manifest["output_sha256"] = {
        filename: sha256(output_dir / filename)
        for filename in manifest["outputs"].values()
        if filename != "manifest.json"
    }
    write_json(output_dir / "manifest.json", manifest)
    print(json.dumps({"output_dir": str(output_dir), **manifest["row_counts"], **manifest["eligibility_counts"]}, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
