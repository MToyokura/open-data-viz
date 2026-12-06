//! Offline Phase 2 replay for the verified 2024 vegetable origin tables.

use crate::modules::estat_api::{
    get_meta_info::{GetMetaInfoParamsBuilder, MandatoryParams as MetaParams},
    get_stats_data::{GetStatsDataParams, StatsDataId, StatsDataOptions},
    EstatClient,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const INVENTORY: &str =
    "inspections/vegetable_production_relay/product_inventory_2024_candidates.json";
const RUNS: &str = "inspections/vegetable_production_relay/runs";
const INSPECTIONS: &str = "inspections/fresh_produce_paper/runs";
const OUTPUT: &str = "output/fresh_produce_paper/2024/vegetable_origin";
const REPRESENTATIVE_OUTPUT: &str = "output/fresh_produce_paper/2024/representative_tables";
const REPRESENTATIVE_RUNS: &str = "inspections/fresh_produce_paper/runs";
const EXPECTED_CELLS: usize = 14_976;
const EXPECTED_PRODUCTS: [(&str, &str); 6] = [
    ("veg-01", "だいこん"),
    ("veg-03", "にんじん"),
    ("veg-07", "はくさい"),
    ("veg-12", "キャベツ"),
    ("veg-23", "ブロッコリー"),
    ("veg-24", "レタス"),
];

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn read_json(path: &Path) -> Result<(Vec<u8>, Value)> {
    let bytes = fs::read(path)?;
    let value = serde_json::from_slice(&bytes)?;
    Ok((bytes, value))
}

fn objects(value: &Value) -> Vec<&Value> {
    match value {
        Value::Array(items) => items.iter().collect(),
        Value::Object(_) => vec![value],
        _ => Vec::new(),
    }
}

fn text<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing string field {key}").into())
}

fn classes(metadata: &Value, axis_code: &str) -> Result<BTreeMap<String, String>> {
    let axes = objects(&metadata["GET_META_INFO"]["METADATA_INF"]["CLASS_INF"]["CLASS_OBJ"]);
    let axis = axes
        .into_iter()
        .find(|axis| axis["@id"].as_str() == Some(axis_code))
        .ok_or_else(|| format!("metadata axis {axis_code} is missing"))?;
    let mut result = BTreeMap::new();
    for class in objects(&axis["CLASS"]) {
        let code = text(class, "@code")?.to_owned();
        let label = text(class, "@name")?.to_owned();
        if result.insert(code, label).is_some() {
            return Err(format!("duplicate metadata code in axis {axis_code}").into());
        }
    }
    Ok(result)
}

fn state(raw: &str, measure_label: &str) -> Result<&'static str> {
    match raw {
        "0" => Ok("below_display_unit"),
        "-" => Ok("no_fact"),
        "…" => Ok("unknown_or_uncollected"),
        value if value.parse::<u64>().is_ok() => Ok("reported"),
        _ => Err(format!("unrecognized {measure_label} value {raw:?}").into()),
    }
}

fn month_label(code: &str, label: &str) -> Result<(Option<u8>, bool)> {
    if label == "計" {
        if code != "10" {
            return Err(format!("unexpected annual period code {code}").into());
        }
        return Ok((None, true));
    }
    let month = label
        .strip_prefix("2024年")
        .and_then(|rest| rest.strip_suffix("月"))
        .ok_or_else(|| format!("unrecognized period label {label:?}"))?
        .parse::<u8>()?;
    if !(1..=12).contains(&month) {
        return Err(format!("month out of range: {month}").into());
    }
    Ok((Some(month), false))
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    fs::write(&tmp, bytes)?;
    fs::rename(tmp, path)?;
    Ok(())
}

fn exact_source(
    candidate: &Value,
) -> Result<(PathBuf, Value, Value, Value, String, String, String)> {
    if text(candidate, "source_status")? != "verified_api_excel_exact_match"
        || text(candidate, "api_capture_status")? != "captured_excel_exact_match"
    {
        return Err("candidate is not verified against the official Excel".into());
    }
    let table_id = text(candidate, "table_id")?.to_owned();
    let run_id = text(&candidate["verification"], "run_id")?;
    let run = Path::new(RUNS).join(run_id);
    let (manifest_bytes, manifest) = read_json(&run.join("manifest.json"))?;
    let (metadata_bytes, metadata) = read_json(&run.join("metadata.json"))?;
    let page_entry = manifest["pages"]
        .as_array()
        .and_then(|pages| pages.first())
        .ok_or("capture manifest has no pages")?;
    let page_name = text(page_entry, "path")?;
    if Path::new(page_name)
        .file_name()
        .and_then(|name| name.to_str())
        != Some(page_name)
    {
        return Err("capture page path is not a simple filename".into());
    }
    let (page_bytes, page) = read_json(&run.join(page_name))?;
    let (comparison_bytes, comparison) = read_json(&run.join("excel_cell_comparison.json"))?;
    if text(&manifest, "table_id")? != table_id
        || text(
            &metadata["GET_META_INFO"]["METADATA_INF"]["TABLE_INF"],
            "@id",
        )? != table_id
        || text(&candidate["verification"], "metadata_sha256")? != sha256(&metadata_bytes)
        || text(&candidate["verification"], "data_sha256")? != sha256(&page_bytes)
        || text(&manifest, "metadata_sha256")? != sha256(&metadata_bytes)
        || text(page_entry, "sha256")? != sha256(&page_bytes)
        || text(&candidate["verification"], "excel_sha256")?
            != text(&comparison, "excel_file_sha256")?
        || text(&comparison, "status")? != "exact_match"
        || comparison["mismatch_count"].as_u64() != Some(0)
        || comparison["compared_cells"].as_u64() != Some(EXPECTED_CELLS as u64)
        || text(&comparison, "table_id")? != table_id
    {
        return Err(
            "source capture hashes or exact Excel comparison do not match inventory".into(),
        );
    }
    if text(&manifest, "product_key")? != text(candidate, "key")?
        || manifest["reported_total_records"].as_u64() != Some(EXPECTED_CELLS as u64)
        || manifest["captured_records"].as_u64() != Some(EXPECTED_CELLS as u64)
        || text(&comparison, "stat_inf_id")? != text(candidate, "stat_inf_id")?
    {
        return Err("source capture identity or cell counts differ from inventory".into());
    }
    let response = &page["GET_STATS_DATA"];
    if response["RESULT"]["STATUS"].as_u64() != Some(0)
        || response["STATISTICAL_DATA"]["RESULT_INF"]["TOTAL_NUMBER"].as_u64()
            != Some(EXPECTED_CELLS as u64)
    {
        return Err("saved e-Stat response status or total count is invalid".into());
    }
    let manifest_sha = sha256(&manifest_bytes);
    let comparison_sha = sha256(&comparison_bytes);
    let _ = text(candidate, "stat_inf_id")?;
    Ok((
        run,
        manifest,
        metadata,
        page,
        manifest_sha,
        comparison_sha,
        sha256(&page_bytes),
    ))
}

#[derive(Clone)]
struct Cell {
    raw: String,
    unit: String,
    source_position: usize,
}

fn build_product(candidate: &Value) -> Result<(Value, Value, Value)> {
    let key = text(candidate, "key")?;
    let label = text(candidate, "label")?;
    let table_id = text(candidate, "table_id")?;
    let (run, _manifest, metadata, page, manifest_sha, comparison_sha, source_sha) =
        exact_source(candidate)?;
    let origins = classes(&metadata, "cat01")?;
    let measures = classes(&metadata, "cat02")?;
    let regions = classes(&metadata, "cat03")?;
    let periods = classes(&metadata, "time")?;
    if origins.len() != 48 || measures.len() != 2 || regions.len() != 12 || periods.len() != 13 {
        return Err(format!("{key}: source category dimensions changed").into());
    }
    let quantity = measures
        .iter()
        .find_map(|(code, label)| (label == "数量").then_some(code.clone()))
        .ok_or("quantity classification missing")?;
    let price = measures
        .iter()
        .find_map(|(code, label)| (label == "価格").then_some(code.clone()))
        .ok_or("price classification missing")?;
    let mut cells = BTreeMap::<(String, String, String, String), Cell>::new();
    let source_rows = objects(&page["GET_STATS_DATA"]["STATISTICAL_DATA"]["DATA_INF"]["VALUE"]);
    for (index, row) in source_rows.iter().enumerate() {
        let coordinate = (
            text(row, "@cat01")?.to_owned(),
            text(row, "@cat02")?.to_owned(),
            text(row, "@cat03")?.to_owned(),
            text(row, "@time")?.to_owned(),
        );
        let measure_label = measures
            .get(&coordinate.1)
            .ok_or("observation has unknown measure code")?;
        let raw = text(row, "$")?.to_owned();
        state(&raw, measure_label)?;
        let unit = text(row, "@unit")?.to_owned();
        let expected_unit = if coordinate.1 == quantity {
            "t"
        } else {
            "円/kg"
        };
        if unit != expected_unit {
            return Err(format!("{key}: unexpected unit {unit:?} for {measure_label}").into());
        }
        if !origins.contains_key(&coordinate.0)
            || !regions.contains_key(&coordinate.2)
            || !periods.contains_key(&coordinate.3)
        {
            return Err(format!("{key}: observation has an unknown classification code").into());
        }
        if cells
            .insert(
                coordinate,
                Cell {
                    raw,
                    unit,
                    source_position: index + 1,
                },
            )
            .is_some()
        {
            return Err(format!("{key}: duplicate observation key").into());
        }
    }
    let expected = origins.len() * measures.len() * regions.len() * periods.len();
    if source_rows.len() != EXPECTED_CELLS || cells.len() != expected || expected != EXPECTED_CELLS
    {
        return Err(
            format!("{key}: source grid is incomplete or has unexpected dimensions").into(),
        );
    }
    for origin in origins.keys() {
        for measure in measures.keys() {
            for region in regions.keys() {
                for time in periods.keys() {
                    if !cells.contains_key(&(
                        origin.clone(),
                        measure.clone(),
                        region.clone(),
                        time.clone(),
                    )) {
                        return Err(format!("{key}: source grid has a missing coordinate").into());
                    }
                }
            }
        }
    }

    let mut normalized = Vec::with_capacity(EXPECTED_CELLS);
    let mut state_counts = BTreeMap::<String, usize>::new();
    for ((origin, measure, region, time), cell) in &cells {
        let measure_label = &measures[measure];
        let category_state = state(&cell.raw, measure_label)?;
        *state_counts
            .entry(format!("{measure_label}:{category_state}"))
            .or_default() += 1;
        let (month, annual_total) = month_label(time, &periods[time])?;
        let numeric_value = if category_state == "reported" {
            Some(cell.raw.parse::<u64>()?)
        } else {
            None
        };
        normalized.push(json!({
            "year": 2024,
            "product_key": key,
            "product_label": label,
            "table_id": table_id,
            "origin_code": origin,
            "origin_label": origins[origin],
            "is_origin_total": origin == "1001",
            "region_code": region,
            "region_label": regions[region],
            "measure_code": measure,
            "measure_label": measure_label,
            "period_code": time,
            "period_label": periods[time],
            "month": month,
            "is_annual_total": annual_total,
            "raw_value": cell.raw,
            "numeric_value": numeric_value,
            "value_state": category_state,
            "unit": cell.unit,
            "source_position": cell.source_position,
        }));
    }

    let monthly_periods = periods
        .iter()
        .filter_map(|(code, label)| match month_label(code, label) {
            Ok((Some(month), false)) => Some((code.clone(), month)),
            _ => None,
        })
        .collect::<Vec<_>>();
    if monthly_periods.len() != 12 {
        return Err(format!("{key}: expected 12 monthly periods").into());
    }
    let prefecture_codes = origins
        .keys()
        .filter(|code| code.as_str() != "1001")
        .cloned()
        .collect::<Vec<_>>();
    if prefecture_codes.len() != 47 {
        return Err(format!("{key}: expected 47 prefectural origins").into());
    }
    let mut validations = Vec::with_capacity(regions.len() * monthly_periods.len());
    for (region_code, region_label) in &regions {
        for (period_code, month) in &monthly_periods {
            let get = |origin: &str, measure: &str| -> Result<&Cell> {
                cells
                    .get(&(
                        origin.to_owned(),
                        measure.to_owned(),
                        region_code.clone(),
                        period_code.clone(),
                    ))
                    .ok_or_else(|| "validation coordinate is missing".into())
            };
            let published_quantity = get("1001", &quantity)?;
            let published_price = get("1001", &price)?;
            let published_quantity_state = state(&published_quantity.raw, "数量")?;
            let published_price_state = state(&published_price.raw, "価格")?;
            let published_quantity_number = if published_quantity_state == "reported" {
                Some(published_quantity.raw.parse::<u64>()?)
            } else {
                None
            };
            let published_price_number = if published_price_state == "reported" {
                Some(published_price.raw.parse::<u64>()?)
            } else {
                None
            };
            let mut origin_quantity_sum = 0u128;
            let mut origin_quantity_states = BTreeMap::<String, usize>::new();
            let mut origin_price_states = BTreeMap::<String, usize>::new();
            let mut weighted_quantity = 0u128;
            let mut weighted_numerator = 0u128;
            let mut weighted_pair_count = 0usize;
            let mut quantity_reported_count = 0usize;
            for origin_code in &prefecture_codes {
                let quantity_cell = get(origin_code, &quantity)?;
                let price_cell = get(origin_code, &price)?;
                let quantity_state = state(&quantity_cell.raw, "数量")?;
                let price_state = state(&price_cell.raw, "価格")?;
                *origin_quantity_states
                    .entry(quantity_state.to_owned())
                    .or_default() += 1;
                *origin_price_states
                    .entry(price_state.to_owned())
                    .or_default() += 1;
                if quantity_state == "reported" {
                    quantity_reported_count += 1;
                    let q = u128::from(quantity_cell.raw.parse::<u64>()?);
                    origin_quantity_sum = origin_quantity_sum
                        .checked_add(q)
                        .ok_or("origin quantity sum overflow")?;
                    if q > 0 && price_state == "reported" {
                        let p = u128::from(price_cell.raw.parse::<u64>()?);
                        weighted_numerator = weighted_numerator
                            .checked_add(q.checked_mul(p).ok_or("weighted price product overflow")?)
                            .ok_or("weighted price numerator overflow")?;
                        weighted_quantity = weighted_quantity
                            .checked_add(q)
                            .ok_or("weighted quantity overflow")?;
                        weighted_pair_count += 1;
                    }
                }
            }
            let difference = published_quantity_number.map(|total| {
                i128::try_from(origin_quantity_sum).unwrap_or(i128::MAX) - i128::from(total)
            });
            let coverage = published_quantity_number
                .filter(|total| *total > 0)
                .map(|total| origin_quantity_sum as f64 / total as f64 * 100.0);
            let price_quantity_share = published_quantity_number
                .filter(|total| *total > 0)
                .map(|total| weighted_quantity as f64 / total as f64 * 100.0);
            let weighted_price = (weighted_quantity > 0)
                .then(|| weighted_numerator as f64 / weighted_quantity as f64);
            let price_difference = weighted_price
                .zip(published_price_number)
                .map(|(weighted, published)| weighted - published as f64);
            validations.push(json!({
                "year": 2024,
                "product_key": key,
                "product_label": label,
                "table_id": table_id,
                "region_code": region_code,
                "region_label": region_label,
                "month": month,
                "period_code": period_code,
                "published_quantity_raw": published_quantity.raw,
                "published_quantity_t": published_quantity_number,
                "published_quantity_state": published_quantity_state,
                "origin_quantity_sum_reported_t": origin_quantity_sum.to_string(),
                "origin_quantity_difference_vs_published_t": difference,
                "origin_quantity_coverage_percent": coverage,
                "quantity_included_origin_count": quantity_reported_count,
                "quantity_origin_state_counts": origin_quantity_states,
                "quantity_comparison_note": "sum of positive numeric prefectural displays; below-unit 0, no-fact -, and unknown/uncollected … are excluded and reported in quantity_origin_state_counts",
                "published_price_raw_yen_per_kg": published_price.raw,
                "published_price_yen_per_kg": published_price_number,
                "published_price_state": published_price_state,
                "weighted_price_numerator": weighted_numerator.to_string(),
                "weighted_price_denominator_t": weighted_quantity.to_string(),
                "origin_weighted_price_yen_per_kg": weighted_price,
                "weighted_price_difference_vs_published_yen_per_kg": price_difference,
                "weighted_price_quantity_share_of_published_percent": price_quantity_share,
                "weighted_price_included_origin_count": weighted_pair_count,
                "price_origin_state_counts": origin_price_states,
                "weighted_price_method": "sum(origin quantity * origin price) / sum(origin quantity), using only positive displayed numeric quantities paired with numeric prices; 0, -, and … are excluded per their source state",
            }));
        }
    }
    if validations.len() != 12 * 12 {
        return Err(format!("{key}: expected 144 region-month validation rows").into());
    }
    let observations = json!({
        "schema_version": 1,
        "source": {"year": 2024, "table_id": table_id, "stat_inf_id": candidate["stat_inf_id"], "product_key": key, "product_label": label},
        "dimensions": {
            "origin": origins.iter().map(|(code, label)| json!({"code": code, "label": label, "is_total": code == "1001"})).collect::<Vec<_>>(),
            "region": regions.iter().map(|(code, label)| json!({"code": code, "label": label, "is_subset": matches!(code.as_str(), "1003" | "1005" | "1012")})).collect::<Vec<_>>(),
            "measure": measures.iter().map(|(code, label)| json!({"code": code, "label": label, "unit": if code == &quantity {"t"} else {"円/kg"} })).collect::<Vec<_>>(),
            "period": periods.iter().map(|(code, label)| { let (month, annual) = month_label(code, label).expect("validated period"); json!({"code": code, "label": label, "month": month, "is_annual_total": annual}) }).collect::<Vec<_>>(),
        },
        "value_state_counts": state_counts,
        "key_fields": ["year", "product_key", "origin_code", "region_code", "measure_code", "period_code"],
        "observations": normalized,
    });
    let validation = json!({
        "schema_version": 1,
        "source": {"year": 2024, "table_id": table_id, "stat_inf_id": candidate["stat_inf_id"], "product_key": key, "product_label": label},
        "comparison_grain": "consumer region x month; annual total is retained separately in observations and excluded here",
        "quantity_sum_rule": "sum displayed numeric prefectural quantities; retain 0 as below-display-unit state and exclude nonnumeric -/…; published total and subtotal may differ due to rounding, excluded states, and coverage",
        "price_rule": "positive numeric prefectural quantity paired with numeric prefectural price; do not impute source special values",
        "row_count": validations.len(),
        "rows": validations,
    });
    let product_manifest = json!({
        "product_key": key,
        "product_label": label,
        "table_id": table_id,
        "stat_inf_id": candidate["stat_inf_id"],
        "source_capture": run.strip_prefix("inspections/").unwrap_or(&run).to_string_lossy(),
        "capture_manifest_sha256": manifest_sha,
        "metadata_sha256": sha256(&fs::read(run.join("metadata.json"))?),
        "api_response_sha256": source_sha,
        "excel_comparison_sha256": comparison_sha,
        "excel_compared_cells": EXPECTED_CELLS,
        "excel_mismatch_count": 0,
        "category_counts": {"origin": origins.len(), "measure": measures.len(), "region": regions.len(), "period": periods.len()},
        "observation_key_count": cells.len(),
        "validation_row_count": validations.len(),
    });
    Ok((observations, validation, product_manifest))
}

pub fn run() -> Result<()> {
    let inventory_path = Path::new(INVENTORY);
    let (inventory_bytes, inventory) = read_json(inventory_path)?;
    let products = inventory["products"]
        .as_array()
        .ok_or("candidate inventory products missing")?;
    let mut selected = Vec::new();
    for (key, label) in EXPECTED_PRODUCTS {
        let candidate = products
            .iter()
            .find(|item| item["key"].as_str() == Some(key) && item["label"].as_str() == Some(label))
            .ok_or_else(|| format!("candidate inventory is missing {key} ({label})"))?;
        selected.push(candidate);
    }
    let mut built = Vec::new();
    for candidate in &selected {
        built.push(build_product(candidate)?);
    }
    fs::create_dir_all(OUTPUT)?;
    let mut products_manifest = Vec::new();
    for ((observations, validation, product_manifest), (key, _)) in
        built.into_iter().zip(EXPECTED_PRODUCTS)
    {
        let data_path = Path::new(OUTPUT).join(format!("{key}.observations.json"));
        let validation_path = Path::new(OUTPUT).join(format!("{key}.validation.json"));
        let data_bytes = serde_json::to_vec_pretty(&observations)?;
        let validation_bytes = serde_json::to_vec_pretty(&validation)?;
        atomic_write(&data_path, &data_bytes)?;
        atomic_write(&validation_path, &validation_bytes)?;
        let mut manifest = product_manifest;
        manifest["observations_sha256"] = json!(sha256(&data_bytes));
        manifest["validation_sha256"] = json!(sha256(&validation_bytes));
        products_manifest.push(manifest);
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let run = Path::new(INSPECTIONS).join(format!("phase2-2024-origin-{now}"));
    fs::create_dir_all(&run)?;
    let run_manifest = json!({
        "status": "replayed_verified_inputs",
        "generated_at_unix": now,
        "input_inventory": INVENTORY,
        "input_inventory_sha256": sha256(&inventory_bytes),
        "input_mode": "offline replay; no e-Stat request or app ID used",
        "products": products_manifest,
        "output_directory": OUTPUT,
        "key_uniqueness_and_cartesian_coverage_verified": true,
    });
    atomic_write(
        &run.join("phase2_manifest.json"),
        &serde_json::to_vec_pretty(&run_manifest)?,
    )?;
    println!("Generated six 2024 vegetable analysis tables and validation tables in {OUTPUT}");
    println!(
        "Replay manifest: {}",
        run.join("phase2_manifest.json").display()
    );
    Ok(())
}

pub fn run_command(args: &[String]) -> bool {
    match args.first().map(String::as_str) {
        Some("fresh-produce-phase2-vegetable-origin-2024") => {
            if args.len() != 1 {
                eprintln!("Usage: fresh-produce-phase2-vegetable-origin-2024");
                std::process::exit(2);
            }
            if let Err(error) = run() {
                eprintln!("Fresh produce Phase 2 replay failed: {error}");
                std::process::exit(1);
            }
            true
        }
        Some("fresh-produce-phase2-representative-tables-2024") => {
            let result = match args.get(1).map(String::as_str) {
                None => {
                    let app_id = match crate::modules::estat_api::app_id::retrieve_estat_app_id() {
                        Ok(app_id) => app_id,
                        Err(_) => {
                            eprintln!("ESTAT_APP_ID not found");
                            std::process::exit(1);
                        }
                    };
                    capture_representative_tables(&app_id, false)
                        .map_err(|error| error.to_string().replace(&app_id, "[REDACTED]"))
                }
                Some("--compare-excel") if args.len() == 2 => {
                    let app_id = match crate::modules::estat_api::app_id::retrieve_estat_app_id() {
                        Ok(app_id) => app_id,
                        Err(_) => {
                            eprintln!("ESTAT_APP_ID not found");
                            std::process::exit(1);
                        }
                    };
                    capture_representative_tables(&app_id, true)
                        .map_err(|error| error.to_string().replace(&app_id, "[REDACTED]"))
                }
                Some("--from-run") if args.len() == 3 || args.len() == 4 => {
                    let compare_excel = args.get(3).map(String::as_str) == Some("--compare-excel");
                    if args.len() == 4 && !compare_excel {
                        eprintln!("Usage: fresh-produce-phase2-representative-tables-2024 --from-run <capture-dir> [--compare-excel]");
                        std::process::exit(2);
                    }
                    replay_representative_tables(Path::new(&args[2]), compare_excel)
                        .map_err(|error| error.to_string())
                }
                _ => {
                    eprintln!("Usage: fresh-produce-phase2-representative-tables-2024 [--compare-excel | --from-run <capture-dir> [--compare-excel]]");
                    std::process::exit(2);
                }
            };
            if let Err(message) = result {
                eprintln!("Fresh produce representative-table processing failed: {message}");
                std::process::exit(1);
            }
            true
        }
        _ => false,
    }
}

const REPRESENTATIVE_TABLES: [(&str, &str, &str, &str, usize); 3] = [
    (
        "vegetable_market_sapporo",
        "0004036991",
        "000040317588",
        "札幌市中央卸売市場の野菜表",
        1_647,
    ),
    (
        "fruit_origin_mikan",
        "0004044456",
        "000040317796",
        "果実みかん産地別表",
        1_300,
    ),
    (
        "fruit_market_yodobashi",
        "0004037062",
        "000040317699",
        "東京都中央卸売市場 淀橋市場の果実表",
        1_404,
    ),
];

fn capture_representative_tables(app_id: &str, compare_excel: bool) -> Result<()> {
    if app_id.is_empty() {
        return Err("ESTAT_APP_ID is required".into());
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let run_dir = Path::new(REPRESENTATIVE_RUNS).join(format!("phase2-2024-representatives-{now}"));
    fs::create_dir_all(&run_dir)?;
    let client = EstatClient::new()?;
    let mut table_records = Vec::new();
    for (key, table_id, stat_inf_id, label, expected_count) in REPRESENTATIVE_TABLES {
        let table_dir = run_dir.join(key);
        fs::create_dir_all(&table_dir)?;
        let metadata_raw = client.get_meta_info(
            GetMetaInfoParamsBuilder::new(MetaParams {
                app_id,
                stats_data_id: table_id,
            })
            .lang("J")
            .build(),
        )?;
        let metadata: Value = serde_json::from_str(&metadata_raw)?;
        let metadata_bytes = serde_json::to_vec_pretty(&metadata)?;
        let metadata_sha = sha256(&metadata_bytes);
        atomic_write(&table_dir.join("metadata.json"), &metadata_bytes)?;
        let response_raw = client.get_stats_data(GetStatsDataParams::new(
            app_id,
            StatsDataId::Table(table_id),
            StatsDataOptions {
                start_position: Some(1),
                limit: Some(50_000),
                meta_get_flg: Some("N"),
                ..Default::default()
            },
        ))?;
        let response: Value = serde_json::from_str(&response_raw)?;
        let response_bytes = serde_json::to_vec_pretty(&response)?;
        let response_sha = sha256(&response_bytes);
        let result_info = &response["GET_STATS_DATA"]["STATISTICAL_DATA"]["RESULT_INF"];
        let observations =
            objects(&response["GET_STATS_DATA"]["STATISTICAL_DATA"]["DATA_INF"]["VALUE"]);
        if response["GET_STATS_DATA"]["RESULT"]["STATUS"].as_u64() != Some(0)
            || result_info["FROM_NUMBER"].as_u64() != Some(1)
            || result_info["TOTAL_NUMBER"].as_u64() != Some(expected_count as u64)
            || result_info["TO_NUMBER"].as_u64() != Some(expected_count as u64)
            || observations.len() != expected_count
            || text(
                &metadata["GET_META_INFO"]["METADATA_INF"]["TABLE_INF"],
                "@id",
            )? != table_id
        {
            return Err(format!("{key}: e-Stat identity, page, or count validation failed").into());
        }
        atomic_write(&table_dir.join("stats_data_full.json"), &response_bytes)?;
        let comparison = if compare_excel {
            let phase1_run = phase1_workbook_dir(key)?;
            let workbook_bytes = fs::read(phase1_run.join("official.xlsx"))?;
            Some(super::inspection::compare_phase2_workbook(
                key,
                &table_dir,
                &metadata,
                &response,
                &workbook_bytes,
            )?)
        } else {
            None
        };
        let record = json!({
            "key": key,
            "label": label,
            "table_id": table_id,
            "stat_inf_id": stat_inf_id,
            "api_endpoint": "getMetaInfo + getStatsData",
            "api_parameters": {"getMetaInfo": {"statsDataId": table_id, "lang": "J"}, "getStatsData": {"statsDataId": table_id, "startPosition": 1, "limit": 50000, "metaGetFlg": "N"}},
            "captured_at_unix": now,
            "api_response_date": response["GET_STATS_DATA"]["RESULT"]["DATE"],
            "metadata_sha256": metadata_sha,
            "api_response_sha256": response_sha,
            "api_record_count": observations.len(),
            "excel_comparison_performed": compare_excel,
            "excel_comparison": comparison,
            "inspection_capture_dir": table_dir.strip_prefix("inspections/").unwrap_or(&table_dir).to_string_lossy(),
        });
        atomic_write(
            &table_dir.join("phase2_manifest.json"),
            &serde_json::to_vec_pretty(&record)?,
        )?;
        table_records.push(record);
    }
    let run_manifest = json!({
        "status": if compare_excel { "api_captured_excel_compared" } else { "api_captured" },
        "captured_at_unix": now,
        "credential_handling": "appId used from environment and omitted from saved request manifests",
        "excel_policy": if compare_excel { "explicitly requested; Phase 1 official workbooks reused locally" } else { "not used; saved API captures can be replayed offline" },
        "tables": table_records,
    });
    atomic_write(
        &run_dir.join("phase2_manifest.json"),
        &serde_json::to_vec_pretty(&run_manifest)?,
    )?;
    println!(
        "Captured three 2024 representative tables: {}",
        run_dir.display()
    );
    replay_representative_tables(&run_dir, false)?;
    Ok(())
}

fn replay_representative_tables(capture_dir: &Path, compare_excel: bool) -> Result<()> {
    let (_, capture_manifest) = read_json(&capture_dir.join("phase2_manifest.json"))?;
    let manifest_tables = objects(&capture_manifest["tables"]);
    if manifest_tables.len() != REPRESENTATIVE_TABLES.len() {
        return Err("capture manifest does not contain all three representative tables".into());
    }

    fs::create_dir_all(REPRESENTATIVE_OUTPUT)?;
    let mut processed = Vec::new();
    for (key, table_id, stat_inf_id, label, expected_count) in REPRESENTATIVE_TABLES {
        let table_dir = capture_dir.join(key);
        let (metadata_bytes, metadata) = read_json(&table_dir.join("metadata.json"))?;
        let (response_bytes, response) = read_json(&table_dir.join("stats_data_full.json"))?;
        let (_, table_manifest) = read_json(&table_dir.join("phase2_manifest.json"))?;
        let rows = objects(&response["GET_STATS_DATA"]["STATISTICAL_DATA"]["DATA_INF"]["VALUE"]);
        if text(&table_manifest, "key")? != key
            || text(&table_manifest, "table_id")? != table_id
            || text(&table_manifest, "stat_inf_id")? != stat_inf_id
            || text(&table_manifest, "metadata_sha256")? != sha256(&metadata_bytes)
            || text(&table_manifest, "api_response_sha256")? != sha256(&response_bytes)
            || text(
                &metadata["GET_META_INFO"]["METADATA_INF"]["TABLE_INF"],
                "@id",
            )? != table_id
            || response["GET_STATS_DATA"]["RESULT"]["STATUS"].as_u64() != Some(0)
            || response["GET_STATS_DATA"]["STATISTICAL_DATA"]["RESULT_INF"]["TOTAL_NUMBER"].as_u64()
                != Some(expected_count as u64)
            || rows.len() != expected_count
            || table_manifest["api_record_count"].as_u64() != Some(expected_count as u64)
        {
            return Err(format!(
                "{key}: saved capture identity, hash, status, or count is invalid"
            )
            .into());
        }

        let comparison = if compare_excel {
            let phase1_run = phase1_workbook_dir(key)?;
            let workbook_bytes = fs::read(phase1_run.join("official.xlsx"))?;
            Some(super::inspection::compare_phase2_workbook(
                key,
                &table_dir,
                &metadata,
                &response,
                &workbook_bytes,
            )?)
        } else {
            None
        };
        let normalized =
            normalize_generic(key, label, table_id, stat_inf_id, &metadata, &response)?;
        let file_path = Path::new(REPRESENTATIVE_OUTPUT).join(format!("{key}.observations.json"));
        let normalized_bytes = serde_json::to_vec_pretty(&normalized)?;
        atomic_write(&file_path, &normalized_bytes)?;
        let validation_record = if key == "fruit_origin_mikan" {
            let validation = validate_mikan_coverage(&metadata, &response)?;
            let validation_path =
                Path::new(REPRESENTATIVE_OUTPUT).join("fruit_origin_mikan.validation.json");
            let validation_bytes = serde_json::to_vec_pretty(&validation)?;
            atomic_write(&validation_path, &validation_bytes)?;
            Some(json!({
                "path": validation_path.to_string_lossy(),
                "sha256": sha256(&validation_bytes),
                "row_count": validation["rows"].as_array().map(Vec::len).unwrap_or_default(),
            }))
        } else {
            None
        };
        processed.push(json!({
            "key": key,
            "table_id": table_id,
            "source_capture_dir": table_dir,
            "metadata_sha256": sha256(&metadata_bytes),
            "api_response_sha256": sha256(&response_bytes),
            "observation_count": rows.len(),
            "normalized_output": file_path,
            "normalized_sha256": sha256(&normalized_bytes),
            "excel_comparison_performed": compare_excel,
            "excel_comparison": comparison,
            "additional_validation": validation_record,
        }));
    }

    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let replay_dir = Path::new(REPRESENTATIVE_RUNS).join(format!("phase2-2024-replay-{now}"));
    fs::create_dir_all(&replay_dir)?;
    let manifest = json!({
        "status": "offline_replayed",
        "generated_at_unix": now,
        "input_capture_dir": capture_dir,
        "input_mode": "saved e-Stat metadata and full API responses; no API request or app ID used",
        "excel_comparison_performed": compare_excel,
        "tables": processed,
        "output_directory": REPRESENTATIVE_OUTPUT,
    });
    atomic_write(
        &replay_dir.join("phase2_manifest.json"),
        &serde_json::to_vec_pretty(&manifest)?,
    )?;
    println!(
        "Replayed three representative tables from {} into {}; manifest: {}",
        capture_dir.display(),
        REPRESENTATIVE_OUTPUT,
        replay_dir.join("phase2_manifest.json").display()
    );
    Ok(())
}

fn phase1_workbook_dir(key: &str) -> Result<PathBuf> {
    let root = Path::new("inspections/fresh_produce_paper/runs");
    let prefix = if key == "vegetable_market_sapporo" {
        "market-2024-sapporo-"
    } else {
        "fruit-2024-"
    };
    let mut matches = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() || !entry.file_name().to_string_lossy().starts_with(prefix)
        {
            continue;
        }
        let path = match key {
            "vegetable_market_sapporo" => entry.path(),
            "fruit_origin_mikan" => entry.path().join("origin_mikan"),
            "fruit_market_yodobashi" => entry.path().join("market_yodobashi"),
            _ => return Err(format!("no Phase 1 workbook mapping for {key}").into()),
        };
        if path.join("official.xlsx").is_file() && path.join("excel_comparison.json").is_file() {
            matches.push((path.metadata()?.modified().unwrap_or(UNIX_EPOCH), path));
        }
    }
    matches.sort_by(|left, right| right.0.cmp(&left.0));
    matches
        .into_iter()
        .next()
        .map(|(_, path)| path)
        .ok_or_else(|| format!("no retained Phase 1 official workbook for {key}").into())
}

fn normalize_generic(
    key: &str,
    label: &str,
    table_id: &str,
    stat_inf_id: &str,
    metadata: &Value,
    response: &Value,
) -> Result<Value> {
    let axis_objects =
        objects(&metadata["GET_META_INFO"]["METADATA_INF"]["CLASS_INF"]["CLASS_OBJ"]);
    let mut labels = BTreeMap::<String, BTreeMap<String, String>>::new();
    let mut categories = BTreeMap::<String, Vec<Value>>::new();
    for axis in axis_objects {
        let axis_id = text(axis, "@id")?.to_owned();
        let classes_map = objects(&axis["CLASS"]);
        let mut map = BTreeMap::new();
        let mut list = Vec::new();
        for class in classes_map {
            let code = text(class, "@code")?.to_owned();
            let name = text(class, "@name")?.to_owned();
            map.insert(code.clone(), name.clone());
            list.push(json!({"code": code, "label": name, "parent_code": class["@parentCode"], "level": class["@level"]}));
        }
        labels.insert(axis_id.clone(), map);
        categories.insert(axis_id, list);
    }
    let rows = objects(&response["GET_STATS_DATA"]["STATISTICAL_DATA"]["DATA_INF"]["VALUE"]);
    let mut seen = BTreeSet::new();
    let mut normalized = Vec::with_capacity(rows.len());
    let mut value_states = BTreeMap::<String, usize>::new();
    for (index, row) in rows.iter().enumerate() {
        let mut codes = BTreeMap::new();
        let mut names = BTreeMap::new();
        for (field, value) in row.as_object().ok_or("observation row is not an object")? {
            if !field.starts_with('@') || matches!(field.as_str(), "@unit" | "@annotation") {
                continue;
            }
            let code = value
                .as_str()
                .ok_or("classification code is not a string")?;
            let axis = field.trim_start_matches('@');
            let name = labels
                .get(axis)
                .and_then(|axis_labels| axis_labels.get(code))
                .ok_or_else(|| format!("{key}: code {code} missing from metadata axis {axis}"))?;
            codes.insert(axis.to_owned(), code.to_owned());
            names.insert(axis.to_owned(), name.clone());
        }
        let key_string = serde_json::to_string(&codes)?;
        if !seen.insert(key_string) {
            return Err(format!("{key}: duplicate normalized observation key").into());
        }
        let raw = text(row, "$")?;
        let value_state = match raw {
            "0" => "below_display_unit",
            "-" => "no_fact",
            "…" if key == "fruit_origin_mikan"
                && names.get("cat02").map(String::as_str) == Some("価格") =>
            {
                "price_omitted_quantity_le_4t"
            }
            "…" => "unknown_or_uncollected",
            value if value.parse::<f64>().is_ok() => "reported",
            _ => return Err(format!("{key}: unknown value state {raw:?}").into()),
        };
        *value_states.entry(value_state.to_owned()).or_default() += 1;
        normalized.push(json!({
            "year": 2024,
            "product_key": key,
            "product_label": label,
            "table_id": table_id,
            "source_codes": codes,
            "source_labels": names,
            "raw_value": raw,
            "numeric_value": if value_state == "reported" { raw.parse::<f64>().ok() } else { None },
            "value_state": value_state,
            "unit": row["@unit"],
            "source_annotation": row["@annotation"],
            "source_position": index + 1,
        }));
    }
    Ok(json!({
        "schema_version": 1,
        "source": {"year": 2024, "table_id": table_id, "stat_inf_id": stat_inf_id, "product_key": key, "product_label": label},
        "key_fields": categories.keys().cloned().collect::<Vec<_>>(),
        "categories": categories,
        "value_state_counts": value_states,
        "observation_count": normalized.len(),
        "observations": normalized,
    }))
}

fn validate_mikan_coverage(metadata: &Value, response: &Value) -> Result<Value> {
    let axis_objects =
        objects(&metadata["GET_META_INFO"]["METADATA_INF"]["CLASS_INF"]["CLASS_OBJ"]);
    let find_axis = |id: &str| -> Result<&Value> {
        axis_objects
            .iter()
            .copied()
            .find(|axis| axis["@id"].as_str() == Some(id))
            .ok_or_else(|| format!("mikan metadata axis {id} is missing").into())
    };
    let periods_axis = find_axis("cat01")?;
    let measures_axis = find_axis("cat02")?;
    let categories_axis = find_axis("cat03")?;
    let periods = objects(&periods_axis["CLASS"]);
    let measures = objects(&measures_axis["CLASS"]);
    let categories = objects(&categories_axis["CLASS"]);
    if periods.len() != 13 || measures.len() != 2 || categories.len() != 50 {
        return Err("mikan coverage dimensions differ from the inspected table".into());
    }
    let quantity_code = measures
        .iter()
        .find(|measure| measure["@name"].as_str() == Some("数量"))
        .and_then(|measure| measure["@code"].as_str())
        .ok_or("mikan quantity measure missing")?;
    let mut parents = Vec::new();
    let mut children = BTreeMap::<String, Vec<(String, String)>>::new();
    for category in &categories {
        let code = text(category, "@code")?.to_owned();
        let name = text(category, "@name")?.to_owned();
        if let Some(parent_code) = category["@parentCode"].as_str() {
            children
                .entry(parent_code.to_owned())
                .or_default()
                .push((code, name));
        } else {
            parents.push((code, name));
        }
    }
    if parents.len() != 12 || children.values().map(Vec::len).sum::<usize>() != 38 {
        return Err("mikan parent/child origin classification changed".into());
    }
    let period_names: BTreeMap<String, String> = periods
        .iter()
        .map(|period| {
            Ok((
                text(period, "@code")?.to_owned(),
                text(period, "@name")?.to_owned(),
            ))
        })
        .collect::<Result<_>>()?;
    let mut month_codes = Vec::new();
    for (code, name) in &period_names {
        if name == "計" {
            continue;
        }
        let numeric = name
            .strip_suffix("月")
            .unwrap_or(name)
            .strip_prefix("2024年")
            .unwrap_or(name.strip_suffix("月").unwrap_or(name));
        let month = numeric.parse::<u8>()?;
        if !(1..=12).contains(&month) {
            return Err(format!("invalid mikan month label {name}").into());
        }
        month_codes.push((code.clone(), month));
    }
    if month_codes.len() != 12 {
        return Err("mikan table has an unexpected number of monthly periods".into());
    }
    let rows = objects(&response["GET_STATS_DATA"]["STATISTICAL_DATA"]["DATA_INF"]["VALUE"]);
    let mut cells = BTreeMap::<(String, String, String), String>::new();
    for row in rows {
        let key = (
            text(row, "@cat01")?.to_owned(),
            text(row, "@cat02")?.to_owned(),
            text(row, "@cat03")?.to_owned(),
        );
        if cells.insert(key, text(row, "$")?.to_owned()).is_some() {
            return Err("duplicate mikan source coordinate".into());
        }
    }
    if cells.len() != 1_300 {
        return Err("mikan observations do not cover the expected 1,300-cell grid".into());
    }
    let mut validations = Vec::with_capacity(12 * 12);
    for (region_code, region_label) in &parents {
        let listed = children
            .get(region_code)
            .ok_or_else(|| format!("mikan origin children missing for {region_label}"))?;
        for (period_code, month) in &month_codes {
            let total_raw = cells
                .get(&(
                    period_code.clone(),
                    quantity_code.to_owned(),
                    region_code.clone(),
                ))
                .ok_or("mikan public total coordinate missing")?;
            let total_state = state(total_raw, "数量")?;
            let total_numeric = (total_state == "reported")
                .then(|| total_raw.parse::<u64>())
                .transpose()?;
            let mut sum = 0u128;
            let mut states = BTreeMap::<String, usize>::new();
            let mut listed_reported = 0usize;
            for (origin_code, _) in listed {
                let raw = cells
                    .get(&(
                        period_code.clone(),
                        quantity_code.to_owned(),
                        origin_code.clone(),
                    ))
                    .ok_or("mikan listed-origin coordinate missing")?;
                let value_state = state(raw, "数量")?;
                *states.entry(value_state.to_owned()).or_default() += 1;
                if value_state == "reported" {
                    sum = sum
                        .checked_add(u128::from(raw.parse::<u64>()?))
                        .ok_or("mikan listed-origin quantity sum overflow")?;
                    listed_reported += 1;
                }
            }
            let difference = total_numeric
                .map(|total| i128::try_from(sum).unwrap_or(i128::MAX) - i128::from(total));
            let coverage = total_numeric
                .filter(|total| *total > 0)
                .map(|total| sum as f64 / total as f64 * 100.0);
            validations.push(json!({
                "year": 2024,
                "region_code": region_code,
                "region_label": region_label,
                "month": month,
                "period_code": period_code,
                "published_quantity_raw": total_raw,
                "published_quantity_t": total_numeric,
                "published_quantity_state": total_state,
                "listed_origin_quantity_sum_reported_t": sum.to_string(),
                "listed_origin_quantity_difference_vs_published_t": difference,
                "listed_origin_quantity_coverage_percent": coverage,
                "listed_origin_class_count": listed.len(),
                "listed_origin_reported_count": listed_reported,
                "listed_origin_value_state_counts": states,
                "coverage_interpretation": "The detailed rows are the published listed-origin categories for this region, not a fixed all-prefecture panel. A residual to the region total is unlisted origin flow, rounding, or displayed special values; this is not evidence of a missing record.",
            }));
        }
    }
    Ok(json!({
        "schema_version": 1,
        "source": {"year": 2024, "table_id": "0004044456", "product_key": "fruit-origin-mikan", "product_label": "みかん"},
        "row_count": validations.len(),
        "scope_note": "Coverage of the published leading-origin categories against the public region total; these are not fixed prefecture categories and should not be treated as a complete concentration panel.",
        "rows": validations,
    }))
}
