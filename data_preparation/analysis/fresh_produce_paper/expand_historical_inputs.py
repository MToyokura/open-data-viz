#!/usr/bin/env python3
"""Build compact Phase 5 inputs from the already captured 2021–2023 API runs."""
import gzip
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
VEG = ROOT / "inspections/vegetable_production_relay"
DEST = ROOT / "inspections/fresh_produce_paper/phase5_inputs"

def sha(data):
    return hashlib.sha256(data).hexdigest()

def main():
    inventory = json.loads((VEG / "product_inventory_2021_2023.json").read_text(encoding="utf-8"))
    entries = []
    for product in inventory["products"]:
        key = product["key"]
        crosswalk_path = VEG / product["mapping_evidence"]
        crosswalk = json.loads(crosswalk_path.read_text(encoding="utf-8"))
        if crosswalk.get("status") not in ("VALUE_MATCH_VERIFIED", "VALUE_MATCH_VERIFIED_WITH_EQUIVALENT_BLOCKS"):
            raise ValueError(f"unverified period mapping: {key}")
        for year in (2021, 2022, 2023):
            ys = str(year)
            obs_ref = product["observation_runs"][ys]
            meta_ref = product["metadata_runs"][ys]
            source_path = VEG / "runs" / obs_ref["run_id"] / "source_observations.json"
            meta_path = VEG / "runs" / meta_ref["run_id"] / "response.bin"
            source_bytes = source_path.read_bytes()
            metadata_bytes = meta_path.read_bytes()
            source = json.loads(source_bytes)
            metadata = json.loads(metadata_bytes)
            if sha(source_bytes) != obs_ref["observation_sha256"] or sha(metadata_bytes) != meta_ref["metadata_sha256"]:
                raise ValueError(f"capture hash mismatch: {key}/{year}")
            mapping_year = crosswalk["years"][ys]
            if len(mapping_year["periods"]) != 13 or any(p["matching_cells"] != 1152 for p in mapping_year["periods"]):
                raise ValueError(f"incomplete temporal verification: {key}/{year}")
            bundle = {"source_observations": source, "metadata": metadata}
            raw = json.dumps(bundle, ensure_ascii=False, separators=(",", ":")).encode()
            compressed = gzip.compress(raw, mtime=0)
            rel = f"inspections/fresh_produce_paper/phase5_inputs/{key}-{year}.json.gz"
            out = ROOT / rel
            out.parent.mkdir(parents=True, exist_ok=True)
            out.write_bytes(compressed)
            entries.append({
                "item_code": key, "year": year, "table_id": product["table_ids"][ys],
                "compressed_path": rel, "compressed_sha256": sha(compressed), "compressed_bytes": len(compressed),
                "api_observations_sha256": obs_ref["observation_sha256"], "metadata_sha256": meta_ref["metadata_sha256"],
                "temporal_crosswalk_sha256": sha(crosswalk_path.read_bytes()), "period_match_count": 13,
                "exact_excel_cells_per_period": 1152,
            })
    manifest_path = DEST / "manifest.json"
    previous = json.loads(manifest_path.read_text(encoding="utf-8"))
    previous["description"] = "Compressed API observations and metadata for all 50 vegetables, bound to saved capture hashes and verified temporal crosswalks."
    previous["inputs"] = entries
    manifest_path.write_text(json.dumps(previous, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"Wrote {len(entries)} verified commodity-year bundles")

if __name__ == "__main__":
    main()
