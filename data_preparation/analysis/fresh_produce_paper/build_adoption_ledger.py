#!/usr/bin/env python3
"""Join verified commodity inventories into a research adoption ledger."""

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
INSPECTIONS = ROOT / "inspections"
VEG = INSPECTIONS / "vegetable_production_relay"
OUT = INSPECTIONS / "fresh_produce_paper" / "product_year_adoption.json"


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


def main():
    hist = {p["key"]: p for p in read_json(VEG / "product_inventory_2021_2023.json")["products"]}
    current = {p["key"]: p for p in read_json(VEG / "product_inventory_2024_candidates.json")["products"]}
    rows = []
    for key, old in hist.items():
        new = current[key]
        mapping = read_json(VEG / old["mapping_evidence"])
        for year in (2021, 2022, 2023, 2024):
            y = str(year)
            if year == 2024:
                verification = new["verification"]
                source = {
                    "table_id": new["table_id"], "stat_inf_id": new["stat_inf_id"],
                    "capture_status": new["source_status"], "record_count": verification["compared_cells"],
                    "data_sha256": verification["data_sha256"], "excel_sha256": verification["excel_sha256"],
                    "mismatch_count": verification["mismatch_count"], "run_id": verification["run_id"],
                }
                mapping_status = "not_applicable_single_year_table"
                ambiguity_count = 0
            else:
                source_run = old["observation_runs"][y]
                year_mapping = mapping["years"][y]
                source = {
                    "table_id": old["table_ids"][y], "record_count": source_run["count"],
                    "data_sha256": source_run["observation_sha256"], "run_id": source_run["run_id"],
                }
                mapping_status = mapping["status"]
                ambiguity_count = sum(bool(p.get("mapping_ambiguities")) for p in year_mapping["periods"])
            continuity = ("exclude_from_main_annual_comparison" if year == 2021 else
                          "candidate_annual_comparison_scope_change_requires_review")
            rows.append({
                "commodity_key": key, "commodity": old["label"], "commodity_group": "vegetable",
                "year": year, "source": source, "mapping_status": mapping_status,
                "ambiguous_period_count": ambiguity_count,
                "scope_decision": continuity,
                "annual_description": "candidate_after_source_validation",
                "monthly_origin_shares": "eligible_with_reported_origin_coverage",
                "concentration": "eligible_only_if_origin_detail_coverage_gte_95pct",
                "year_comparison": "2022_2024_candidate_pending_scope_and_definition_continuity",
                "price_decomposition": "eligible_only_if_common_origin_quantity_coverage_gte_95pct",
                "evidence": [
                    "../vegetable_production_relay/product_inventory_2021_2023.json",
                    "../vegetable_production_relay/product_inventory_2024_candidates.json",
                    f"../vegetable_production_relay/{old['mapping_evidence']}",
                ],
            })

    fruit_evidence = "catalog_2024.md"
    rows.extend([
        {"commodity_key":"fruit-mikan", "commodity":"みかん", "commodity_group":"fruit", "year":2024,
         "source":{"table_id":"0004044456", "stat_inf_id":"000040317796", "record_count":1300,
                   "capture_status":"api_excel_exact_match", "mismatch_count":0},
         "mapping_status":"single_year_verified", "scope_decision":"conditional_single_year_only_top_origins",
         "annual_description":"eligible_with_top_origin_coverage_reported", "monthly_origin_shares":"eligible_with_coverage_caveat",
         "concentration":"exclude_full_population_concentration_top_origins_only", "year_comparison":"hold_scope_and_classification_not_continuous",
         "price_decomposition":"conditional_on_common_origin_quantity_coverage_gte_95pct_and_price_availability",
         "evidence":[fruit_evidence, "continuity.md"]},
        {"commodity_key":"fruit-other-domestic", "commodity":"その他の国産果実", "commodity_group":"fruit", "year":2024,
         "source":{"table_id":"0004044495", "stat_inf_id":"000040317835", "capture_status":"candidate_not_api_verified"},
         "mapping_status":"unverified", "scope_decision":"hold_pending_api_and_excel_validation",
         "annual_description":"hold", "monthly_origin_shares":"hold", "concentration":"hold",
         "year_comparison":"hold", "price_decomposition":"hold", "evidence":[fruit_evidence]},
    ])
    OUT.write_text(json.dumps({
        "schema_version": 1,
        "description": "Commodity-year research eligibility ledger; eligibility is indicator-specific and conservative.",
        "vegetable_product_count": len(hist),
        "records": rows,
    }, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"Wrote {OUT} ({len(rows)} records; {len(hist)} vegetables)")


if __name__ == "__main__":
    main()
