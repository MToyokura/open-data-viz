//! Rust implementations of the fresh-produce research analysis pipeline.

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{error::Error, fs, io::Write, path::Path, process::{Command, Stdio}};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub fn run(args: &[String]) -> bool {
    let Some(command) = args.first().map(String::as_str) else {
        return false;
    };
    let result = match command {
        "fresh-produce-paper-build-adoption-ledger" => build_adoption_ledger(),
        "fresh-produce-paper-expand-historical-inputs" => expand_historical_inputs(),
        "fresh-produce-paper-capture-phase7-market-inputs" => capture_phase7_market_inputs(),
        "fresh-produce-paper-phase3-indicators" => super::indicators_2024::run(),
        "fresh-produce-paper-phase5-longitudinal" => super::longitudinal_supply::run(),
        "fresh-produce-paper-phase6-stability" => super::stability_analysis::run(),
        "fresh-produce-paper-phase7-spatial-markets" => super::market_comparison_resilience::run(7),
        "fresh-produce-paper-phase8-resilience" => super::market_comparison_resilience::run(8),
        _ => return false,
    };
    if let Err(error) = result {
        eprintln!("{command} failed: {error}");
        std::process::exit(1);
    }
    true
}

fn read_json(path: &Path) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn sha256(bytes: &[u8]) -> String { format!("{:x}", Sha256::digest(bytes)) }

fn write_pretty(path: &Path, value: &Value) -> Result<()> {
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(path, format!("{}\n", serde_json::to_string_pretty(value)?))?;
    Ok(())
}

fn expand_historical_inputs() -> Result<()> {
    let vegetable = Path::new("inspections/vegetable_production_relay");
    let destination = Path::new("inspections/fresh_produce_paper/phase5_inputs");
    let inventory_path = vegetable.join("product_inventory_2021_2023.json");
    let inventory_bytes = fs::read(&inventory_path)?;
    let inventory: Value = serde_json::from_slice(&inventory_bytes)?;
    let mut entries = Vec::new();
    for product in inventory["products"].as_array().ok_or("inventory products is not an array")? {
        let key = product["key"].as_str().ok_or("product key missing")?;
        let crosswalk_path = vegetable.join(product["mapping_evidence"].as_str().ok_or("mapping evidence missing")?);
        let crosswalk_bytes = fs::read(&crosswalk_path)?;
        let crosswalk: Value = serde_json::from_slice(&crosswalk_bytes)?;
        let status = crosswalk["status"].as_str().unwrap_or_default();
        if !["VALUE_MATCH_VERIFIED", "VALUE_MATCH_VERIFIED_WITH_EQUIVALENT_BLOCKS"].contains(&status) {
            return Err(format!("unverified period mapping: {key}").into());
        }
        for year in [2021, 2022, 2023] {
            let ys = year.to_string();
            let obs_ref = &product["observation_runs"][&ys];
            let meta_ref = &product["metadata_runs"][&ys];
            let source_path = vegetable.join("runs").join(obs_ref["run_id"].as_str().ok_or("observation run id missing")?).join("source_observations.json");
            let metadata_path = vegetable.join("runs").join(meta_ref["run_id"].as_str().ok_or("metadata run id missing")?).join("response.bin");
            let source_bytes = fs::read(&source_path)?;
            let metadata_bytes = fs::read(&metadata_path)?;
            if sha256(&source_bytes) != obs_ref["observation_sha256"].as_str().unwrap_or_default()
                || sha256(&metadata_bytes) != meta_ref["metadata_sha256"].as_str().unwrap_or_default() {
                return Err(format!("capture hash mismatch: {key}/{year}").into());
            }
            let source: Value = serde_json::from_slice(&source_bytes)?;
            let metadata: Value = serde_json::from_slice(&metadata_bytes)?;
            let mapping_year = &crosswalk["years"][&ys];
            let periods = mapping_year["periods"].as_array().ok_or("mapping periods is not an array")?;
            if periods.len() != 13 || periods.iter().any(|p| p["matching_cells"].as_u64() != Some(1152)) {
                return Err(format!("incomplete temporal verification: {key}/{year}").into());
            }
            let mut bundle = serde_json::Map::new();
            bundle.insert("source_observations".into(), source);
            bundle.insert("metadata".into(), metadata);
            let raw = serde_json::to_vec(&Value::Object(bundle))?;
            let mut gzip = Command::new("gzip").args(["-n", "-9", "-c"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
            gzip.stdin.take().ok_or("gzip stdin unavailable")?.write_all(&raw)?;
            let compressed = gzip.wait_with_output()?;
            if !compressed.status.success() { return Err("gzip compression failed".into()); }
            let rel = format!("inspections/fresh_produce_paper/phase5_inputs/{key}-{year}.json.gz");
            let out_path = Path::new(&rel);
            if let Some(parent) = out_path.parent() { fs::create_dir_all(parent)?; }
            fs::write(out_path, &compressed.stdout)?;
            entries.push(json!({
                "item_code": key, "year": year, "table_id": product["table_ids"][&ys],
                "compressed_path": rel, "compressed_sha256": sha256(&compressed.stdout), "compressed_bytes": compressed.stdout.len(),
                "api_observations_sha256": obs_ref["observation_sha256"], "metadata_sha256": meta_ref["metadata_sha256"],
                "temporal_crosswalk_sha256": sha256(&crosswalk_bytes), "period_match_count": 13, "exact_excel_cells_per_period": 1152
            }));
        }
    }
    let manifest_path = destination.join("manifest.json");
    let mut manifest = if manifest_path.exists() { read_json(&manifest_path)? } else { json!({"schema_version":1,"inputs":[]}) };
    manifest["description"] = json!("Compressed API observations and metadata for all 50 vegetables, bound to saved capture hashes and verified temporal crosswalks.");
    manifest["inputs"] = Value::Array(entries.clone());
    write_pretty(&manifest_path, &manifest)?;
    println!("Wrote {} verified commodity-year bundles", entries.len());
    Ok(())
}

fn capture_phase7_market_inputs() -> Result<()> {
    let app_id = std::env::var("ESTAT_APP_ID").map_err(|_| "ESTAT_APP_ID is required; the value is never written to disk.")?;
    let output = Path::new("inspections/fresh_produce_paper/phase7_inputs");
    fs::create_dir_all(output)?;
    let client = reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(60)).user_agent("open-data-viz-phase7-research/1.0").build()?;
    let tables = [("sapporo_2022", "0002121892"), ("ota_2022", "0002121901"), ("sapporo_2023", "0002112446"), ("ota_2023", "0002112455"), ("ota_2024", "0004037000")];
    let mut captured = Vec::new();
    for (key, table_id) in tables {
        let requests = [
            ("metadata", "getMetaInfo", vec![("statsDataId", table_id), ("lang", "J"), ("explanationGetFlg", "Y")]),
            ("observations", "getStatsData", vec![("statsDataId", table_id), ("startPosition", "1"), ("limit", "50000"), ("metaGetFlg", "N"), ("cntGetFlg", "N"), ("annotationGetFlg", "Y")]),
        ];
        for (suffix, endpoint, mut params) in requests {
            params.push(("appId", app_id.as_str()));
            let response = client.get(format!("https://api.e-stat.go.jp/rest/3.0/app/json/{endpoint}"))
                .query(&params).send()?.error_for_status()?.bytes()?;
            let _: Value = serde_json::from_slice(&response)?;
            let path = output.join(format!("{key}_{suffix}.json"));
            fs::write(&path, &response)?;
            println!("saved {} ({} bytes)", path.file_name().unwrap_or_default().to_string_lossy(), response.len());
        }
        let metadata = fs::read(output.join(format!("{key}_metadata.json")))?;
        let observations = fs::read(output.join(format!("{key}_observations.json")))?;
        let data: Value = serde_json::from_slice(&observations)?;
        let total_value = &data["GET_STATS_DATA"]["STATISTICAL_DATA"]["RESULT_INF"]["TOTAL_NUMBER"];
        let total = total_value.as_u64().or_else(|| total_value.as_str().and_then(|v| v.parse::<u64>().ok())).ok_or("invalid e-Stat observation count")?;
        captured.push(json!({"market_year_key":key,"table_id":table_id,"observation_count":total,"metadata_sha256":sha256(&metadata),"observations_sha256":sha256(&observations)}));
    }
    let date = Command::new("date").arg("+%F").output()?;
    let captured_on = String::from_utf8(date.stdout)?.trim().to_owned();
    let manifest = json!({"schema_version":1,"captured_on":captured_on,"source":"e-Stat REST API v3 JSON","endpoint_base":"https://api.e-stat.go.jp/rest/3.0/app/json/","request_parameters":"getMetaInfo: statsDataId, lang=J, explanationGetFlg=Y; getStatsData: statsDataId, startPosition=1, limit=50000, metaGetFlg=N, cntGetFlg=N, annotationGetFlg=Y","application_id_saved":false,"tables":captured});
    write_pretty(&output.join("capture_manifest.json"), &manifest)?;
    Ok(())
}

fn build_adoption_ledger() -> Result<()> {
    let inspections = Path::new("inspections");
    let vegetable = inspections.join("vegetable_production_relay");
    let historical = read_json(&vegetable.join("product_inventory_2021_2023.json"))?;
    let current = read_json(&vegetable.join("product_inventory_2024_candidates.json"))?;
    let current_by_key: std::collections::BTreeMap<String, Value> = current["products"]
        .as_array().ok_or("candidate inventory products is not an array")?
        .iter().map(|p| (p["key"].as_str().unwrap_or_default().to_owned(), p.clone())).collect();
    let mut records = Vec::new();

    for old in historical["products"].as_array().ok_or("historical inventory products is not an array")? {
        let key = old["key"].as_str().ok_or("product key is missing")?;
        let label = old["label"].as_str().ok_or("product label is missing")?;
        let new = current_by_key.get(key).ok_or_else(|| format!("missing current inventory entry: {key}"))?;
        let mapping_path = vegetable.join(old["mapping_evidence"].as_str().ok_or("mapping evidence is missing")?);
        let mapping = read_json(&mapping_path)?;
        for year in [2021, 2022, 2023, 2024] {
            let ys = year.to_string();
            let (source, mapping_status, ambiguity_count) = if year == 2024 {
                let verification = &new["verification"];
                (json!({
                    "table_id": new["table_id"], "stat_inf_id": new["stat_inf_id"],
                    "capture_status": new["source_status"], "record_count": verification["compared_cells"],
                    "data_sha256": verification["data_sha256"], "excel_sha256": verification["excel_sha256"],
                    "mismatch_count": verification["mismatch_count"], "run_id": verification["run_id"]
                }), "not_applicable_single_year_table".to_owned(), 0usize)
            } else {
                let run = &old["observation_runs"][&ys];
                let mapping_year = &mapping["years"][&ys];
                let ambiguities = mapping_year["periods"].as_array().ok_or("mapping periods is not an array")?
                    .iter().filter(|p| p.get("mapping_ambiguities").and_then(Value::as_array).is_some_and(|v| !v.is_empty())).count();
                (json!({
                    "table_id": old["table_ids"][&ys], "record_count": run["count"],
                    "data_sha256": run["observation_sha256"], "run_id": run["run_id"]
                }), mapping["status"].clone().as_str().unwrap_or("unknown").to_owned(), ambiguities)
            };
            records.push(json!({
                "commodity_key": key, "commodity": label, "commodity_group": "vegetable", "year": year,
                "source": source, "mapping_status": mapping_status, "ambiguous_period_count": ambiguity_count,
                "scope_decision": if year == 2021 { "exclude_from_main_annual_comparison" } else { "candidate_annual_comparison_scope_change_requires_review" },
                "annual_description": "candidate_after_source_validation",
                "monthly_origin_shares": "eligible_with_reported_origin_coverage",
                "concentration": "eligible_only_if_origin_detail_coverage_gte_95pct",
                "year_comparison": "2022_2024_candidate_pending_scope_and_definition_continuity",
                "price_decomposition": "eligible_only_if_common_origin_quantity_coverage_gte_95pct",
                "evidence": ["../vegetable_production_relay/product_inventory_2021_2023.json", "../vegetable_production_relay/product_inventory_2024_candidates.json", format!("../vegetable_production_relay/{}", old["mapping_evidence"].as_str().unwrap_or_default())]
            }));
        }
    }
    records.push(json!({
        "commodity_key":"fruit-mikan", "commodity":"みかん", "commodity_group":"fruit", "year":2024,
        "source":{"table_id":"0004044456", "stat_inf_id":"000040317796", "record_count":1300, "capture_status":"api_excel_exact_match", "mismatch_count":0},
        "mapping_status":"single_year_verified", "scope_decision":"conditional_single_year_only_top_origins",
        "annual_description":"eligible_with_top_origin_coverage_reported", "monthly_origin_shares":"eligible_with_coverage_caveat",
        "concentration":"exclude_full_population_concentration_top_origins_only", "year_comparison":"hold_scope_and_classification_not_continuous",
        "price_decomposition":"conditional_on_common_origin_quantity_coverage_gte_95pct_and_price_availability", "evidence":["catalog_2024.md", "continuity.md"]
    }));
    records.push(json!({
        "commodity_key":"fruit-other-domestic", "commodity":"その他の国産果実", "commodity_group":"fruit", "year":2024,
        "source":{"table_id":"0004044495", "stat_inf_id":"000040317835", "capture_status":"candidate_not_api_verified"},
        "mapping_status":"unverified", "scope_decision":"hold_pending_api_and_excel_validation", "annual_description":"hold",
        "monthly_origin_shares":"hold", "concentration":"hold", "year_comparison":"hold", "price_decomposition":"hold", "evidence":["catalog_2024.md"]
    }));
    let output = json!({
        "schema_version": 1,
        "description": "Commodity-year research eligibility ledger; eligibility is indicator-specific and conservative.",
        "vegetable_product_count": historical["products"].as_array().map_or(0, Vec::len),
        "records": records
    });
    let path = inspections.join("fresh_produce_paper/product_year_adoption.json");
    fs::write(&path, format!("{}\n", serde_json::to_string_pretty(&output)?))?;
    println!("Wrote {} ({} records; {} vegetables)", path.display(), records.len(), historical["products"].as_array().map_or(0, Vec::len));
    Ok(())
}
