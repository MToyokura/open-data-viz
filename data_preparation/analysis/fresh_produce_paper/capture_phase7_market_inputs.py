#!/usr/bin/env python3
"""Capture missing public e-Stat market tables used by the Phase 7 replay."""

from __future__ import annotations

import json
import hashlib
import os
import urllib.parse
import urllib.request
from datetime import date
from pathlib import Path

OUTPUT = Path(__file__).resolve().parents[2] / "inspections/fresh_produce_paper/phase7_inputs"
API = "https://api.e-stat.go.jp/rest/3.0/app/json/"
TABLES = {
    "sapporo_2022": "0002121892",
    "ota_2022": "0002121901",
    "sapporo_2023": "0002112446",
    "ota_2023": "0002112455",
    "ota_2024": "0004037000",
}


def main() -> None:
    app_id = os.environ.get("ESTAT_APP_ID")
    if not app_id:
        raise SystemExit("ESTAT_APP_ID is required; the value is never written to disk.")
    OUTPUT.mkdir(parents=True, exist_ok=True)
    captured_tables = []
    for key, table_id in TABLES.items():
        requests = {
            "metadata": ("getMetaInfo", {"statsDataId": table_id, "lang": "J", "explanationGetFlg": "Y"}),
            "observations": ("getStatsData", {"statsDataId": table_id, "startPosition": 1, "limit": 50000, "metaGetFlg": "N", "cntGetFlg": "N", "annotationGetFlg": "Y"}),
        }
        for suffix, (endpoint, params) in requests.items():
            query = urllib.parse.urlencode({"appId": app_id, **params})
            request = urllib.request.Request(API + endpoint + "?" + query, headers={"User-Agent": "open-data-viz-phase7-research/1.0"})
            with urllib.request.urlopen(request, timeout=60) as response:
                payload = response.read()
            json.loads(payload)
            (OUTPUT / f"{key}_{suffix}.json").write_bytes(payload)
            print(f"saved {key}_{suffix}.json ({len(payload)} bytes)")
        metadata_path = OUTPUT / f"{key}_metadata.json"
        observations_path = OUTPUT / f"{key}_observations.json"
        data = json.loads(observations_path.read_text(encoding="utf-8"))["GET_STATS_DATA"]["STATISTICAL_DATA"]
        captured_tables.append({
            "market_year_key": key,
            "table_id": table_id,
            "observation_count": int(data["RESULT_INF"]["TOTAL_NUMBER"]),
            "metadata_sha256": hashlib.sha256(metadata_path.read_bytes()).hexdigest(),
            "observations_sha256": hashlib.sha256(observations_path.read_bytes()).hexdigest(),
        })
    manifest = {
        "schema_version": 1,
        "captured_on": date.today().isoformat(),
        "source": "e-Stat REST API v3 JSON",
        "endpoint_base": API,
        "request_parameters": "getMetaInfo: statsDataId, lang=J, explanationGetFlg=Y; getStatsData: statsDataId, startPosition=1, limit=50000, metaGetFlg=N, cntGetFlg=N, annotationGetFlg=Y",
        "application_id_saved": False,
        "tables": captured_tables,
    }
    (OUTPUT / "capture_manifest.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
