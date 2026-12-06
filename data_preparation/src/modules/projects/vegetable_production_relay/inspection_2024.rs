//! Capture and compare candidate 2024 vegetable tables using the shared e-Stat client.

use crate::modules::estat_api::{
    EstatClient,
    get_meta_info::{GetMetaInfoParamsBuilder, MandatoryParams as MetaParams},
    get_stats_data::{GetStatsDataParams, StatsDataId, StatsDataOptions},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use unicode_normalization::UnicodeNormalization;

const TABLE: &str = "0004044496";
const EXPECTED_TOTAL: u64 = 14_976;
const ROOT: &str = "inspections/vegetable_production_relay/runs";
const CANDIDATES: &str =
    "inspections/vegetable_production_relay/product_inventory_2024_candidates.json";

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn number(value: &Value) -> Option<u64> {
    value.as_u64().or_else(|| value.as_str()?.parse().ok())
}

fn rows(value: &Value) -> Vec<&Value> {
    match value {
        Value::Array(items) => items.iter().collect(),
        Value::Object(_) => vec![value],
        _ => Vec::new(),
    }
}

fn scrub_app_id(value: &mut Value) {
    match value {
        Value::Object(object) => {
            for (key, child) in object.iter_mut() {
                if key.eq_ignore_ascii_case("appid") || key.eq_ignore_ascii_case("app_id") {
                    *child = Value::String("[REDACTED]".to_owned());
                } else {
                    scrub_app_id(child);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(scrub_app_id),
        _ => {}
    }
}

fn save_json(path: &Path, value: &Value) -> Result<String, Box<dyn Error>> {
    let bytes = serde_json::to_vec_pretty(value)?;
    fs::write(path, &bytes)?;
    Ok(hash(&bytes))
}

fn create_run_dir(product_key: &str) -> Result<PathBuf, Box<dyn Error>> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?;
    let path = Path::new(ROOT).join(format!(
        "2024-{product_key}-{}-{}-{}",
        now.as_secs(),
        now.subsec_nanos(),
        std::process::id()
    ));
    fs::create_dir_all(&path)?;
    Ok(path)
}

/// Capture metadata and every observation page for the 2024 daikon candidate.
pub fn capture(app_id: &str) -> Result<PathBuf, Box<dyn Error>> {
    capture_candidate(app_id, "veg-01", "だいこん", TABLE)
}

pub fn capture_candidate(
    app_id: &str,
    product_key: &str,
    product_label: &str,
    table_id: &str,
) -> Result<PathBuf, Box<dyn Error>> {
    if app_id.is_empty() {
        return Err("ESTAT_APP_ID is required".into());
    }
    let client = EstatClient::new()?;
    if !product_key.starts_with("veg-") || table_id.len() != 10 {
        return Err("invalid 2024 candidate identity".into());
    }
    let run = create_run_dir(product_key)?;

    let metadata = client.get_meta_info(
        GetMetaInfoParamsBuilder::new(MetaParams {
            app_id,
            stats_data_id: table_id,
        })
        .lang("J")
        .build(),
    )?;
    let mut metadata_json: Value = serde_json::from_str(&metadata)?;
    scrub_app_id(&mut metadata_json);
    let metadata_sha256 = save_json(&run.join("metadata.json"), &metadata_json)?;

    let mut pages = Vec::new();
    let mut all_rows: Vec<Value> = Vec::new();
    let mut start = 1u32;
    let mut total_seen = None;
    loop {
        let response = client.get_stats_data(GetStatsDataParams::new(
            app_id,
            StatsDataId::Table(table_id),
            StatsDataOptions {
                start_position: Some(start),
                limit: Some(50_000),
                meta_get_flg: Some("N"),
                ..Default::default()
            },
        ))?;
        let mut page: Value = serde_json::from_str(&response)?;
        scrub_app_id(&mut page);
        let filename = format!("stats_data_{start:010}.json");
        // Keep the source response even when the inspection's structural checks reject it.
        let sha256 = save_json(&run.join(&filename), &page)?;
        let statistical = &page["GET_STATS_DATA"]["STATISTICAL_DATA"];
        let info = &statistical["RESULT_INF"];
        let total = number(&info["TOTAL_NUMBER"]).ok_or("e-Stat response missing TOTAL_NUMBER")?;
        let values = rows(&statistical["DATA_INF"]["VALUE"]);
        let from = number(&info["FROM_NUMBER"])
            .ok_or_else(|| format!("e-Stat response missing FROM_NUMBER; result info: {info}"))?;
        let to = number(&info["TO_NUMBER"])
            .ok_or_else(|| format!("e-Stat response missing TO_NUMBER; result info: {info}"))?;
        if total_seen.is_some_and(|previous| previous != total)
            || from != u64::from(start)
            || values.is_empty()
            || to != from + values.len() as u64 - 1
            || to > total
        {
            return Err("e-Stat page count or boundary validation failed".into());
        }
        total_seen = Some(total);
        pages.push(json!({
            "path": filename,
            "from": from,
            "to": to,
            "row_count": values.len(),
            "sha256": sha256
        }));
        all_rows.extend(values.into_iter().cloned());
        if to == total {
            break;
        }
        let next = number(&info["NEXT_KEY"]).ok_or("e-Stat response missing NEXT_KEY")?;
        if next != to + 1 {
            return Err("e-Stat NEXT_KEY is not contiguous".into());
        }
        start = u32::try_from(next)?;
    }

    let total = total_seen.ok_or("e-Stat returned no data pages")?;
    if total != EXPECTED_TOTAL || all_rows.len() as u64 != EXPECTED_TOTAL {
        return Err(format!(
            "unexpected observation count: reported {total}, captured {}",
            all_rows.len()
        )
        .into());
    }

    let mut distinct: BTreeMap<&str, BTreeSet<String>> = [
        ("@cat01", BTreeSet::new()),
        ("@cat02", BTreeSet::new()),
        ("@cat03", BTreeSet::new()),
        ("@time", BTreeSet::new()),
        ("@unit", BTreeSet::new()),
    ]
    .into_iter()
    .collect();
    let mut combinations = BTreeSet::new();
    let mut value_states: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
    for row in &all_rows {
        let mut key_parts = Vec::new();
        for axis in ["@cat01", "@cat02", "@cat03", "@time"] {
            let code = row[axis]
                .as_str()
                .ok_or("observation omitted a required axis code")?;
            distinct.get_mut(axis).unwrap().insert(code.to_owned());
            key_parts.push(code);
        }
        if let Some(unit) = row["@unit"].as_str() {
            distinct.get_mut("@unit").unwrap().insert(unit.to_owned());
        }
        if !combinations.insert(key_parts.join("/")) {
            return Err("duplicate observation axis combination".into());
        }
        let lexical = row["$"].as_str().ok_or("observation omitted its value")?;
        let state = match lexical {
            "0" => "below_display_unit",
            "-" => "no_fact",
            "…" => "unknown_or_uncollected",
            value if value.parse::<f64>().is_ok() => "numeric",
            _ => return Err(format!("unrecognized source value marker: {lexical}").into()),
        };
        *value_states
            .entry(row["@cat02"].as_str().unwrap().to_owned())
            .or_default()
            .entry(state.to_owned())
            .or_default() += 1;
    }
    let axis_counts: BTreeMap<String, usize> = distinct
        .iter()
        .map(|(axis, values)| ((*axis).to_owned(), values.len()))
        .collect();
    if axis_counts["@cat01"] != 48
        || axis_counts["@cat02"] != 2
        || axis_counts["@cat03"] != 12
        || axis_counts["@time"] != 13
        || combinations.len() != EXPECTED_TOTAL as usize
    {
        return Err(format!("unexpected axis cardinality: {axis_counts:?}").into());
    }

    let manifest = json!({
        "table_id": table_id,
        "product_key": product_key,
        "product_label": product_label,
        "captured_at_unix": SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        "metadata_path": "metadata.json",
        "metadata_sha256": metadata_sha256,
        "reported_total_records": total,
        "captured_records": all_rows.len(),
        "distinct_axis_counts": axis_counts,
        "distinct_units": distinct["@unit"],
        "value_state_counts": value_states,
        "pages": pages,
    });
    fs::write(
        run.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    println!(
        "Captured and validated all {EXPECTED_TOTAL} e-Stat observations: {}",
        run.display()
    );
    Ok(run)
}

/// Capture and cell-compare all 50 catalogue-listed 2024 vegetable candidates.
/// Each product gets an independent run, so a bad source cannot certify another.
pub fn inspect_all_candidates(app_id: &str) -> Result<(), Box<dyn Error>> {
    let inventory: Value = serde_json::from_slice(&fs::read(CANDIDATES)?)?;
    let products = inventory["products"]
        .as_array()
        .ok_or("candidate products missing")?;
    let reusable: BTreeMap<String, PathBuf> = verified_captures()?
        .into_iter()
        .filter_map(|path| {
            let manifest = fs::read(path.join("manifest.json")).ok()?;
            let manifest: Value = serde_json::from_slice(&manifest).ok()?;
            let key = manifest["product_key"]
                .as_str()
                .map(str::to_owned)
                .or_else(|| {
                    let table_id = manifest["table_id"].as_str()?;
                    let candidates: Value =
                        serde_json::from_slice(&fs::read(CANDIDATES).ok()?).ok()?;
                    candidates["products"]
                        .as_array()?
                        .iter()
                        .find_map(|product| {
                            (product["table_id"].as_str() == Some(table_id))
                                .then(|| product["key"].as_str().map(str::to_owned))
                                .flatten()
                        })
                })?;
            Some((key, path))
        })
        .collect();
    let mut failures = Vec::new();
    for product in products {
        let key = product["key"].as_str().ok_or("candidate key missing")?;
        let label = product["label"].as_str().ok_or("candidate label missing")?;
        let table_id = product["table_id"]
            .as_str()
            .ok_or("candidate table ID missing")?;
        let result = if let Some(run) = reusable.get(key) {
            compare_excel(run).map(|_| run.clone())
        } else {
            capture_candidate(app_id, key, label, table_id)
                .and_then(|run| compare_excel(&run).map(|_| run))
        };
        match result {
            Ok(run) => {
                mark_candidate_verified(&run, key)?;
                println!(
                    "2024 source verified for {key} ({label}): {}",
                    run.display()
                );
            }
            Err(error) => {
                eprintln!("2024 source verification failed for {key} ({label}): {error}");
                failures.push(key.to_owned());
            }
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!("2024 verification failed for: {}", failures.join(", ")).into())
    }
}

fn mark_candidate_verified(run: &Path, key: &str) -> Result<(), Box<dyn Error>> {
    let mut manifest: Value = serde_json::from_slice(&fs::read(run.join("manifest.json"))?)?;
    let comparison: Value =
        serde_json::from_slice(&fs::read(run.join("excel_cell_comparison.json"))?)?;
    let mut inventory: Value = serde_json::from_slice(&fs::read(CANDIDATES)?)?;
    let product = inventory["products"]
        .as_array_mut()
        .and_then(|products| {
            products
                .iter_mut()
                .find(|product| product["key"].as_str() == Some(key))
        })
        .ok_or("verified product is missing from candidate inventory")?;
    if manifest["product_key"].as_str().is_none() {
        manifest["product_key"] = json!(key);
        manifest["product_label"] = product["label"].clone();
        let manifest_path = run.join("manifest.json");
        write_json_atomic(&manifest_path, &manifest)?;
    }
    product["source_status"] = json!("verified_api_excel_exact_match");
    product["api_capture_status"] = json!("captured_excel_exact_match");
    product["output_status"] = json!("eligible_after_manifest_validation");
    product["verification"] = json!({
        "run_id": run.file_name().and_then(|name| name.to_str()).unwrap_or_default(),
        "metadata_sha256": manifest["metadata_sha256"],
        "data_sha256": manifest["pages"][0]["sha256"],
        "excel_sha256": comparison["excel_file_sha256"],
        "compared_cells": comparison["compared_cells"],
        "mismatch_count": comparison["mismatch_count"],
    });
    let bytes = serde_json::to_vec_pretty(&inventory)?;
    let path = Path::new(CANDIDATES);
    let temp = path.with_extension(format!("json.tmp-{}", std::process::id()));
    fs::write(&temp, bytes)?;
    fs::rename(temp, path)?;
    Ok(())
}

fn objects(value: &Value) -> Vec<&Value> {
    match value {
        Value::Array(items) => items.iter().collect(),
        Value::Object(_) => vec![value],
        _ => Vec::new(),
    }
}

fn classes(metadata: &Value, axis_id: &str) -> Result<BTreeMap<String, String>, Box<dyn Error>> {
    let class_objects = &metadata["GET_META_INFO"]["METADATA_INF"]["CLASS_INF"]["CLASS_OBJ"];
    let axis = objects(class_objects)
        .into_iter()
        .find(|axis| axis["@id"].as_str() == Some(axis_id))
        .ok_or_else(|| format!("metadata axis {axis_id} missing"))?;
    let mut result = BTreeMap::new();
    for class in objects(&axis["CLASS"]) {
        let code = class["@code"]
            .as_str()
            .ok_or("classification code missing")?;
        let name = class["@name"]
            .as_str()
            .ok_or("classification name missing")?;
        if result.insert(code.to_owned(), name.to_owned()).is_some() {
            return Err(format!("duplicate code in metadata axis {axis_id}").into());
        }
    }
    Ok(result)
}

fn normalized_label(value: &str) -> String {
    value
        .nfkc()
        .filter(|character| {
            !character.is_whitespace() && !('\u{30a0}'..='\u{30ff}').contains(character)
        })
        .collect()
}

fn normalized_title(value: &str) -> String {
    value
        .nfkc()
        .filter(|character| !character.is_whitespace())
        .collect()
}

/// Compare every API observation to its corresponding cell in e-Stat's official 13-sheet XLSX.
pub fn compare_excel(api_run: &Path) -> Result<PathBuf, Box<dyn Error>> {
    if !api_run.is_dir() {
        return Err("API capture directory does not exist".into());
    }
    let manifest: Value = serde_json::from_slice(&fs::read(api_run.join("manifest.json"))?)?;
    let table_id = manifest["table_id"]
        .as_str()
        .ok_or("capture table ID missing")?;
    let candidates: Value = serde_json::from_slice(&fs::read(CANDIDATES)?)?;
    let candidate = candidates["products"]
        .as_array()
        .and_then(|products| {
            products.iter().find(|p| {
                p["table_id"].as_str() == Some(table_id)
                    && manifest["product_key"]
                        .as_str()
                        .is_none_or(|key| p["key"].as_str() == Some(key))
            })
        })
        .ok_or("capture does not match the 2024 candidate inventory")?;
    let product_key = candidate["key"].as_str().ok_or("candidate key missing")?;
    let product_label = candidate["label"]
        .as_str()
        .ok_or("candidate product label missing")?;
    let stat_inf_id = candidate["stat_inf_id"]
        .as_str()
        .ok_or("candidate Excel statistics ID missing")?;
    if table_id.len() != 10 {
        return Err("API capture is for a different table".into());
    }
    let metadata_bytes = fs::read(api_run.join("metadata.json"))?;
    if hash(&metadata_bytes) != manifest["metadata_sha256"].as_str().unwrap_or_default() {
        return Err("API metadata checksum does not match its manifest".into());
    }
    let metadata: Value = serde_json::from_slice(&metadata_bytes)?;
    if metadata["GET_META_INFO"]["METADATA_INF"]["TABLE_INF"]["@id"].as_str() != Some(table_id) {
        return Err("API metadata is for a different table".into());
    }

    let origins = classes(&metadata, "cat01")?;
    let measures = classes(&metadata, "cat02")?;
    let markets = classes(&metadata, "cat03")?;
    let periods = classes(&metadata, "time")?;
    let origin_codes: BTreeMap<String, String> = origins
        .iter()
        .map(|(code, name)| (name.clone(), code.clone()))
        .collect();
    if origin_codes.len() != 48 || measures.len() != 2 || markets.len() != 12 || periods.len() != 13
    {
        return Err("metadata classification counts differ from the inspected table".into());
    }
    let metric_codes = measures
        .iter()
        .map(|(code, name)| (name.as_str(), code.as_str()))
        .collect::<BTreeMap<_, _>>();
    let quantity_code = *metric_codes
        .get("数量")
        .ok_or("quantity category missing")?;
    let price_code = *metric_codes.get("価格").ok_or("price category missing")?;

    let pages = manifest["pages"]
        .as_array()
        .ok_or("capture pages missing")?;
    if pages.is_empty() {
        return Err("API capture has no data pages".into());
    }
    let mut observations = BTreeMap::new();
    let mut expected_from = 1u64;
    for page in pages {
        let page_name = page["path"].as_str().ok_or("capture page path missing")?;
        if Path::new(page_name)
            .file_name()
            .and_then(|name| name.to_str())
            != Some(page_name)
        {
            return Err("capture page path must be a file name".into());
        }
        let page_bytes = fs::read(api_run.join(page_name))?;
        if hash(&page_bytes) != page["sha256"].as_str().unwrap_or_default() {
            return Err(format!("API data page checksum mismatch: {page_name}").into());
        }
        let page_value: Value = serde_json::from_slice(&page_bytes)?;
        let statistical = &page_value["GET_STATS_DATA"]["STATISTICAL_DATA"];
        let result_info = &statistical["RESULT_INF"];
        let values = &statistical["DATA_INF"]["VALUE"];
        let page_rows = objects(values);
        let from = number(&result_info["FROM_NUMBER"]).ok_or("page FROM_NUMBER missing")?;
        let to = number(&result_info["TO_NUMBER"]).ok_or("page TO_NUMBER missing")?;
        let total = number(&result_info["TOTAL_NUMBER"]).ok_or("page TOTAL_NUMBER missing")?;
        if from != expected_from
            || number(&page["from"]) != Some(from)
            || number(&page["to"]) != Some(to)
            || number(&page["row_count"]) != Some(page_rows.len() as u64)
            || total != EXPECTED_TOTAL
            || to != from + page_rows.len() as u64 - 1
        {
            return Err(format!("API data page boundary mismatch: {page_name}").into());
        }
        expected_from = to + 1;
        for row in page_rows {
            let coordinate = (
                row["@cat01"].as_str().ok_or("@cat01 missing")?.to_owned(),
                row["@cat02"].as_str().ok_or("@cat02 missing")?.to_owned(),
                row["@cat03"].as_str().ok_or("@cat03 missing")?.to_owned(),
                row["@time"].as_str().ok_or("@time missing")?.to_owned(),
            );
            let value = row["$"].as_str().ok_or("source value missing")?.to_owned();
            if observations.insert(coordinate, value).is_some() {
                return Err("duplicate API coordinate in captured pages".into());
            }
        }
    }
    if expected_from != EXPECTED_TOTAL + 1 || observations.len() != EXPECTED_TOTAL as usize {
        return Err("API capture row count does not match expected total".into());
    }

    let client = EstatClient::new()?;
    let workbook_path = api_run.join(format!("official_excel_{stat_inf_id}.xlsx"));
    let workbook_bytes = if workbook_path.is_file() {
        fs::read(&workbook_path)?
    } else {
        let bytes = client.get_excel_file(stat_inf_id)?;
        fs::write(&workbook_path, &bytes)?;
        bytes
    };
    if !super::xlsx::is_zip_archive(&workbook_bytes) {
        return Err("e-Stat Excel download is not an XLSX archive".into());
    }
    let workbook_sha = hash(&workbook_bytes);
    let sheet_count = super::xlsx::spreadsheet_sheet_count(&workbook_path)?;
    if sheet_count != 13 {
        return Err(
            format!("official Excel workbook has {sheet_count} sheets, expected 13").into(),
        );
    }

    // The official workbook stores each destination region as a two-column quantity/price pair.
    let market_layout = [
        ("北海道", "北海道", "C", 8),
        ("東北", "東北", "E", 8),
        ("東北_仙台・盛岡", "仙台・盛岡", "G", 9),
        ("関東", "関東", "I", 8),
        ("関東_京浜", "京浜", "K", 9),
        ("北陸", "北陸", "M", 8),
        ("東海", "東海", "O", 8),
        ("近畿", "近畿", "Q", 8),
        ("中国", "中国", "S", 8),
        ("四国", "四国", "U", 8),
        ("九州", "九州", "W", 8),
        ("九州_北九州", "北九州", "Y", 9),
    ];
    let market_codes: BTreeMap<String, String> = markets
        .iter()
        .map(|(code, name)| (name.clone(), code.clone()))
        .collect();
    let month_codes: BTreeMap<u8, String> = periods
        .iter()
        .filter_map(|(code, name)| {
            let month = name
                .strip_prefix("2024年")
                .and_then(|value| value.strip_suffix("月"))?
                .parse::<u8>()
                .ok()?;
            Some((month, code.clone()))
        })
        .collect();
    let total_code = periods
        .iter()
        .find_map(|(code, name)| (name == "計").then(|| code.clone()))
        .ok_or("annual total time code missing")?;

    let mut mismatches = Vec::new();
    let mut mismatch_count = 0usize;
    let mut compared_cells = 0usize;
    let mut observed_periods = BTreeSet::new();
    for sheet_number in 1..=sheet_count {
        let cells = super::xlsx::spreadsheet_cells_for_sheet(&workbook_path, sheet_number)?;
        let title = cells.get("A4").ok_or_else(|| {
            format!(
                "sheet {sheet_number} title missing ({} cells; first: {:?})",
                cells.len(),
                cells.keys().take(8).collect::<Vec<_>>()
            )
        })?;
        let title = normalized_title(title);
        if !title.contains(&normalized_title(product_label)) {
            return Err(format!("sheet {sheet_number} is not the {product_label} table").into());
        }
        let time_code = if title.ends_with("計") {
            total_code.clone()
        } else {
            let month = (1..=12)
                .rev()
                .find(|month| title.ends_with(&format!("{month}月")))
                .ok_or_else(|| format!("sheet {sheet_number} has an unrecognized period title"))?;
            month_codes
                .get(&month)
                .cloned()
                .ok_or_else(|| format!("API metadata has no code for month {month}"))?
        };
        if !observed_periods.insert(time_code.clone()) {
            return Err("duplicate period worksheet in official Excel workbook".into());
        }

        let mut origin_rows = BTreeMap::new();
        for row_number in 12..=59 {
            let name = cells
                .get(&format!("A{row_number}"))
                .ok_or_else(|| format!("sheet {sheet_number} origin row {row_number} missing"))?;
            let code = origin_codes
                .get(name)
                .ok_or_else(|| format!("unknown Excel origin label {name:?}"))?;
            let expected_ordinal = (row_number - 11).to_string();
            if cells.get(&format!("B{row_number}")) != Some(&expected_ordinal)
                || cells.get(&format!("AA{row_number}")) != Some(&expected_ordinal)
            {
                return Err(format!("sheet {sheet_number} origin row numbering mismatch").into());
            }
            if origin_rows.insert(code.clone(), row_number).is_some() {
                return Err("duplicate origin label in official Excel sheet".into());
            }
        }
        if origin_rows.len() != 48 {
            return Err(format!("sheet {sheet_number} has incomplete origin rows").into());
        }

        for (region_name, header_name, quantity_column, header_row) in market_layout {
            let region_code = market_codes
                .get(region_name)
                .ok_or_else(|| format!("API metadata market {region_name} missing"))?;
            if normalized_label(
                cells
                    .get(&format!("{quantity_column}{header_row}"))
                    .map(String::as_str)
                    .unwrap_or_default(),
            ) != normalized_label(header_name)
            {
                return Err(format!(
                    "sheet {sheet_number} region header mismatch for {region_name}"
                )
                .into());
            }
            let column_number = column_index(quantity_column)?;
            for (origin_code, row_number) in &origin_rows {
                for (measure_code, column_offset, unit) in
                    [(quantity_code, 0usize, "t"), (price_code, 1usize, "円／kg")]
                {
                    let column = super::xlsx::column_name(column_number + column_offset);
                    let metric_name = measures
                        .get(measure_code)
                        .ok_or("metric metadata missing")?;
                    if !normalized_label(
                        cells
                            .get(&format!("{column}10"))
                            .map(String::as_str)
                            .unwrap_or_default(),
                    )
                    .starts_with(&normalized_label(metric_name))
                        || !normalized_label(
                            cells
                                .get(&format!("{column}11"))
                                .map(String::as_str)
                                .unwrap_or_default(),
                        )
                        .starts_with(&normalized_label(unit))
                    {
                        return Err(format!(
                            "sheet {sheet_number} metric/unit header mismatch at {column}"
                        )
                        .into());
                    }
                    let address = format!("{column}{row_number}");
                    let excel_value = cells.get(&address).ok_or_else(|| {
                        format!("official Excel cell {address} is empty on sheet {sheet_number}")
                    })?;
                    let api_value = observations
                        .get(&(
                            origin_code.clone(),
                            measure_code.to_owned(),
                            region_code.clone(),
                            time_code.clone(),
                        ))
                        .ok_or_else(|| format!("matching API coordinate missing for {address}"))?;
                    compared_cells += 1;
                    if excel_value != api_value {
                        mismatch_count += 1;
                        if mismatches.len() < 50 {
                            mismatches.push(json!({
                                "sheet": sheet_number,
                                "period_code": time_code,
                                "cell": address,
                                "origin_code": origin_code,
                                "origin_name": origins.get(origin_code),
                                "market_code": region_code,
                                "market_name": region_name,
                                "measure_code": measure_code,
                                "excel_value": excel_value,
                                "api_value": api_value,
                            }));
                        }
                    }
                }
            }
        }
    }
    if observed_periods.len() != periods.len() || compared_cells != EXPECTED_TOTAL as usize {
        return Err(format!(
            "Excel/API coverage mismatch: periods {}, cells {}",
            observed_periods.len(),
            compared_cells
        )
        .into());
    }
    let report = json!({
        "status": if mismatch_count == 0 { "exact_match" } else { "mismatch" },
        "table_id": table_id,
        "product_key": product_key,
        "product_label": product_label,
        "stat_inf_id": stat_inf_id,
        "excel_file_sha256": workbook_sha,
        "api_capture": api_run.to_string_lossy(),
        "api_metadata_sha256": manifest["metadata_sha256"],
        "api_data_sha256": manifest["pages"][0]["sha256"],
        "excel_file": workbook_path.file_name().and_then(|name| name.to_str()),
        "excel_file_bytes": workbook_bytes.len(),
        "worksheet_count": sheet_count,
        "compared_cells": compared_cells,
        "mismatch_count": mismatch_count,
        "mismatch_examples": mismatches,
    });
    let report_path = api_run.join("excel_cell_comparison.json");
    fs::write(&report_path, serde_json::to_vec_pretty(&report)?)?;
    if mismatch_count != 0 {
        return Err(format!(
            "Excel/API cell comparison found {mismatch_count} mismatches; see {}",
            report_path.display()
        )
        .into());
    }
    println!(
        "Exact cell match: {compared_cells} values across {sheet_count} worksheets; report: {}",
        report_path.display()
    );
    Ok(report_path)
}

fn write_json_atomic(path: &Path, value: &Value) -> Result<(), Box<dyn Error>> {
    let temp = path.with_extension(format!("tmp-{}", std::process::id()));
    let result = (|| -> Result<(), Box<dyn Error>> {
        fs::write(&temp, serde_json::to_vec_pretty(value)?)?;
        fs::rename(&temp, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

fn verified_captures() -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let root = Path::new(ROOT);
    if !root.is_dir() {
        return Ok(Vec::new());
    }
    let mut candidates = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir()
            || !(entry.file_name().to_string_lossy().starts_with("2024-veg-")
                || entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("2024-daikon-"))
        {
            continue;
        }
        let run = entry.path();
        let Ok(manifest_bytes) = fs::read(run.join("manifest.json")) else {
            continue;
        };
        let Ok(manifest) = serde_json::from_slice::<Value>(&manifest_bytes) else {
            continue;
        };
        let Ok(comparison_bytes) = fs::read(run.join("excel_cell_comparison.json")) else {
            continue;
        };
        let Ok(comparison) = serde_json::from_slice::<Value>(&comparison_bytes) else {
            continue;
        };
        let Some(page) = manifest["pages"].as_array().and_then(|pages| pages.first()) else {
            continue;
        };
        let Some(table_id) = manifest["table_id"].as_str() else {
            continue;
        };
        if manifest["table_id"].as_str().is_none()
            || number(&manifest["reported_total_records"]) != Some(EXPECTED_TOTAL)
            || number(&manifest["captured_records"]) != Some(EXPECTED_TOTAL)
            || comparison["status"].as_str() != Some("exact_match")
            || comparison["table_id"].as_str() != Some(table_id)
            || number(&comparison["compared_cells"]) != Some(EXPECTED_TOTAL)
            || number(&comparison["mismatch_count"]) != Some(0)
            || manifest["metadata_sha256"].as_str() != comparison["api_metadata_sha256"].as_str()
            || page["sha256"].as_str() != comparison["api_data_sha256"].as_str()
            || comparison["stat_inf_id"].as_str().is_none()
        {
            continue;
        }
        let modified = entry.metadata()?.modified().unwrap_or(UNIX_EPOCH);
        candidates.push((modified, run));
    }
    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    Ok(candidates.into_iter().map(|(_, path)| path).collect())
}

/// Add every product with a complete API capture and exact official-Excel comparison.
pub fn append_verified_output(output_dir: &Path) -> Result<bool, Box<dyn Error>> {
    let captures = verified_captures()?;
    if captures.is_empty() {
        println!("2024 output skipped: no API capture with exact Excel comparison");
        return Ok(false);
    }
    for api_run in &captures {
        append_verified_capture(output_dir, api_run)?;
    }
    Ok(true)
}

fn append_verified_capture(output_dir: &Path, api_run: &Path) -> Result<(), Box<dyn Error>> {
    // Reuse the saved comparison and verify the API bytes it certified below.
    let comparison_file = "excel_cell_comparison.json";
    let comparison: Value = serde_json::from_slice(&fs::read(api_run.join(comparison_file))?)?;
    let manifest: Value = serde_json::from_slice(&fs::read(api_run.join("manifest.json"))?)?;
    let product_key = manifest["product_key"]
        .as_str()
        .ok_or("candidate key missing")?;
    let product_label = manifest["product_label"]
        .as_str()
        .ok_or("candidate label missing")?;
    let table_id = manifest["table_id"]
        .as_str()
        .ok_or("candidate table ID missing")?;
    let candidates: Value = serde_json::from_slice(&fs::read(CANDIDATES)?)?;
    let candidate = candidates["products"]
        .as_array()
        .and_then(|products| {
            products.iter().find(|p| {
                p["key"].as_str() == Some(product_key) && p["table_id"].as_str() == Some(table_id)
            })
        })
        .ok_or("capture does not match the 2024 candidate inventory")?;
    let stat_inf_id = candidate["stat_inf_id"]
        .as_str()
        .ok_or("candidate Excel statistics ID missing")?;
    if comparison["status"].as_str() != Some("exact_match")
        || comparison["table_id"].as_str() != Some(table_id)
        || comparison["product_key"].as_str() != Some(product_key)
        || comparison["stat_inf_id"].as_str() != Some(stat_inf_id)
        || number(&comparison["compared_cells"]) != Some(EXPECTED_TOTAL)
        || number(&comparison["mismatch_count"]) != Some(0)
        || comparison["excel_file_sha256"].as_str().is_none()
    {
        return Err("2024 candidate has no matching exact Excel comparison".into());
    }
    let metadata_bytes = fs::read(api_run.join("metadata.json"))?;
    let metadata: Value = serde_json::from_slice(&metadata_bytes)?;
    let metadata_sha = hash(&metadata_bytes);
    if manifest["metadata_sha256"].as_str() != Some(metadata_sha.as_str())
        || comparison["api_metadata_sha256"].as_str() != Some(metadata_sha.as_str())
    {
        return Err("2024 candidate metadata checksum mismatch".into());
    }

    let class_map = |axis_id: &str| -> Result<BTreeMap<String, String>, Box<dyn Error>> {
        classes(&metadata, axis_id)
    };
    let origins = class_map("cat01")?;
    let measures = class_map("cat02")?;
    let markets = class_map("cat03")?;
    let periods = class_map("time")?;
    let quantity_code = measures
        .iter()
        .find_map(|(code, name)| (name == "数量").then(|| code.clone()))
        .ok_or("quantity category missing")?;
    let major_market_codes: BTreeSet<String> = [
        "1001", "1002", "1004", "1006", "1007", "1008", "1009", "1010", "1011",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    if origins.len() != 48 || measures.len() != 2 || markets.len() != 12 || periods.len() != 13 {
        return Err("2024 candidate classification counts changed".into());
    }
    let origin_names: BTreeMap<String, String> = origins
        .iter()
        .filter(|(code, _)| (1002..=1048).contains(&code.parse::<u16>().unwrap_or_default()))
        .map(|(code, name)| (code.clone(), name.clone()))
        .collect();
    if origin_names.len() != 47 {
        return Err("2024 candidate does not map to 47 consignor prefectures".into());
    }
    let market_names: BTreeMap<String, String> = major_market_codes
        .iter()
        .map(|code| {
            markets
                .get(code)
                .map(|name| (code.clone(), name.clone()))
                .ok_or_else(|| format!("major consumer region {code} missing"))
        })
        .collect::<Result<_, _>>()?;
    let month_codes: BTreeMap<String, String> = periods
        .iter()
        .filter_map(|(code, name)| {
            let month = name
                .strip_prefix("2024年")
                .and_then(|value| value.strip_suffix("月"))?
                .parse::<u8>()
                .ok()?;
            (1..=12)
                .contains(&month)
                .then(|| (format!("2024-{month:02}"), code.clone()))
        })
        .collect();
    if month_codes.len() != 12 {
        return Err("2024 candidate month classifications are incomplete".into());
    }

    let page_name = manifest["pages"][0]["path"]
        .as_str()
        .ok_or("2024 data page path missing")?;
    let page_bytes = fs::read(api_run.join(page_name))?;
    let page_sha = hash(&page_bytes);
    if manifest["pages"][0]["sha256"].as_str() != Some(page_sha.as_str())
        || comparison["api_data_sha256"].as_str() != Some(page_sha.as_str())
    {
        return Err("2024 candidate data page checksum mismatch".into());
    }
    let page: Value = serde_json::from_slice(&page_bytes)?;
    let source_rows = rows(&page["GET_STATS_DATA"]["STATISTICAL_DATA"]["DATA_INF"]["VALUE"]);
    if source_rows.len() != EXPECTED_TOTAL as usize {
        return Err("2024 candidate data page row count changed".into());
    }

    let mut coordinates = BTreeMap::new();
    for row in source_rows {
        let origin = row["@cat01"].as_str().ok_or("@cat01 missing")?;
        let measure = row["@cat02"].as_str().ok_or("@cat02 missing")?;
        let market = row["@cat03"].as_str().ok_or("@cat03 missing")?;
        let time = row["@time"].as_str().ok_or("@time missing")?;
        let value = row["$"].as_str().ok_or("source value missing")?;
        if coordinates
            .insert(
                (
                    origin.to_owned(),
                    measure.to_owned(),
                    market.to_owned(),
                    time.to_owned(),
                ),
                value.to_owned(),
            )
            .is_some()
        {
            return Err("duplicate coordinate in 2024 candidate source rows".into());
        }
    }

    let summary_path = output_dir.join(format!("{product_key}.summary.json"));
    let mut summary: Value = serde_json::from_slice(&fs::read(&summary_path)?)?;
    if summary["years"].as_array().is_some_and(|years| {
        years.len() == 4
            && years[3]["year"].as_u64() == Some(2024)
            && years[3]["table_id"].as_str() == Some(table_id)
    }) {
        let summary_2024 = &summary["years"][3];
        let mut complete = summary_2024["excel_stats_infid"].as_str() == Some(stat_inf_id)
            && summary_2024["source_workbook_url"].as_str().is_some()
            && summary_2024["comparison_caveat"].as_str().is_some();
        for origin_code in origin_names.keys() {
            let detail: Value = serde_json::from_slice(&fs::read(
                output_dir
                    .join(product_key)
                    .join("details")
                    .join(format!("{origin_code}.json")),
            )?)?;
            if detail["months"]
                .as_array()
                .map_or(true, |months| months.len() != 48)
            {
                complete = false;
            }
        }
        let audit_path = output_dir.join(product_key).join("audit.json");
        let audit: Value = serde_json::from_slice(&fs::read(&audit_path)?)?;
        complete &= audit["years"].as_array().is_some_and(|years| {
            years.len() == 4
                && years[3]["year"].as_u64() == Some(2024)
                && years[3]["table_id"].as_str() == Some(table_id)
                && years[3]["excel_stats_infid"].as_str() == Some(stat_inf_id)
                && years[3]["excel_file_sha256"].as_str().is_some()
                && years[3]["source_scope_note"].as_str().is_some()
        });
        if complete {
            println!("Verified 2024 {product_label} data is already present in the output");
            return Ok(());
        }
        // Recover a partially committed prior run by restoring the 2021–2023
        // boundary before rebuilding all 2024 files from the verified capture.
        summary["years"].as_array_mut().unwrap().truncate(3);
    }
    if summary["commodity"].as_str() != Some(product_key)
        || summary["years"]
            .as_array()
            .map_or(true, |years| years.len() != 3)
    {
        return Err("generated candidate summary has unexpected years".into());
    }
    let detail_root = output_dir.join(product_key).join("details");
    let mut new_year_rows = Vec::with_capacity(12 * 47);
    let mut audit_rows = Vec::with_capacity(12 * 47);
    let mut details: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    let mut updated_details: BTreeMap<String, Value> = BTreeMap::new();
    for (origin_code, origin_name) in &origin_names {
        let detail_path = detail_root.join(format!("{origin_code}.json"));
        let mut detail: Value = serde_json::from_slice(&fs::read(&detail_path)?)?;
        let detail_months = detail["months"]
            .as_array_mut()
            .ok_or("detail months missing")?;
        if detail_months.len() == 48 {
            detail_months.truncate(36);
        }
        if detail_months.len() != 36 {
            return Err(format!("{origin_code}: expected 36 existing detail months").into());
        }
        for (month, time_code) in &month_codes {
            let mut contributions = Vec::with_capacity(9);
            let mut source_values = Vec::with_capacity(9);
            let mut sum = 0u128;
            let mut counts = [0usize; 4];
            for (market_code, market_name) in &market_names {
                let raw = coordinates
                    .get(&(
                        origin_code.clone(),
                        quantity_code.clone(),
                        market_code.clone(),
                        time_code.clone(),
                    ))
                    .ok_or_else(|| {
                        format!("missing 2024 quantity cell: {origin_code}/{market_code}/{month}")
                    })?;
                let kind = match raw.as_str() {
                    "0" => {
                        counts[1] += 1;
                        "below_display_unit"
                    }
                    "-" => {
                        counts[2] += 1;
                        "no_fact"
                    }
                    "…" => {
                        counts[3] += 1;
                        "unknown_or_uncollected"
                    }
                    numeric
                        if !numeric.is_empty()
                            && numeric.bytes().all(|byte| byte.is_ascii_digit()) =>
                    {
                        counts[0] += 1;
                        sum = sum
                            .checked_add(numeric.parse::<u128>()?)
                            .ok_or("quantity sum overflow")?;
                        "reported"
                    }
                    _ => return Err(format!("unrecognized quantity source value {raw:?}").into()),
                };
                contributions.push(json!({
                    "consumer_region_code": market_code,
                    "consumer_region_name": market_name,
                    "value_kind": kind,
                    "raw_value": raw,
                }));
                source_values.push(json!({"market_code": market_code, "raw_value": raw}));
            }
            let status = if counts == [9, 0, 0, 0] {
                "valid"
            } else {
                "incomplete"
            };
            new_year_rows.push(json!({
                "month": month,
                "consignor_prefecture_code": origin_code,
                "consignor_prefecture_name": origin_name,
                "reported_value_sum": sum.to_string(),
                "source_unit": "t",
                "status": status,
                "reported_cells": counts[0],
                "below_display_unit_cells": counts[1],
                "no_fact_cells": counts[2],
                "unknown_or_uncollected_cells": counts[3],
            }));
            audit_rows.push(json!({
                "month": month,
                "origin_code": origin_code,
                "time_code": time_code,
                "major_region_values": source_values,
            }));
            details.entry(origin_code.clone()).or_default().push(json!({
                "month": month,
                "contributions": contributions,
            }));
        }
        detail_months.extend(
            details
                .remove(origin_code)
                .ok_or("detail months were not built")?,
        );
        updated_details.insert(origin_code.clone(), detail);
    }
    if new_year_rows.len() != 12 * 47 || audit_rows.len() != 12 * 47 {
        return Err("2024 candidate summary coverage mismatch".into());
    }
    let overall_status = if new_year_rows.iter().all(|row| row["status"] == "valid") {
        "valid"
    } else {
        "incomplete"
    };
    summary["status"] = json!(
        if summary["status"] == "valid" && overall_status == "valid" {
            "valid"
        } else {
            "incomplete"
        }
    );
    summary["years"].as_array_mut().unwrap().push(json!({
        "year": 2024,
        "table_id": table_id,
        "excel_stats_infid": stat_inf_id,
        "source_workbook_url": format!("https://www.e-stat.go.jp/stat-search/files?stat_infid={stat_inf_id}"),
        "comparison_caveat": "2024年は青果物卸売市場で扱われた数量です。2021〜2023年の産地別卸売数量とは調査範囲・出典が異なるため、単純な年次比較には注意してください。",
        "source_unit": "t",
        "months": new_year_rows,
    }));
    let audit_path = output_dir.join(product_key).join("audit.json");
    let mut audit: Value = serde_json::from_slice(&fs::read(&audit_path)?)?;
    let audit_years = audit["years"].as_array_mut().ok_or("audit years missing")?;
    if audit_years.len() == 4 {
        audit_years.truncate(3);
    }
    if audit_years.len() != 3 {
        return Err("generated candidate audit has unexpected years".into());
    }
    audit_years.push(json!({
        "year": 2024,
        "table_id": table_id,
        "excel_stats_infid": stat_inf_id,
        "source_workbook_url": format!("https://www.e-stat.go.jp/stat-search/files?stat_infid={stat_inf_id}"),
        "excel_file_sha256": comparison["excel_file_sha256"],
        "excel_cell_comparison": comparison_file,
        "compared_cells": comparison["compared_cells"],
        "source_scope_note": "2024年は青果物卸売市場で扱われた数量であり、都道府県の農業生産量ではありません。過年度とは調査範囲・出典が異なります。",
        "metadata_sha256": metadata_sha,
        "temporal_mapping_sha256": hash(&serde_json::to_vec(&json!({
            "months": month_codes,
            "major_markets": market_names,
            "origins": origin_names,
        }))?),
        "normalized_input_sha256": manifest["pages"][0]["sha256"],
        "months": audit_rows,
    }));
    for origin_code in origin_names.keys() {
        let detail = updated_details
            .remove(origin_code)
            .ok_or("updated detail missing")?;
        write_json_atomic(&detail_root.join(format!("{origin_code}.json")), &detail)?;
    }
    write_json_atomic(&audit_path, &audit)?;
    write_json_atomic(&summary_path, &summary)?;
    println!(
        "Appended verified 2024 {product_label} data from {}",
        api_run.display()
    );
    Ok(())
}

fn column_index(name: &str) -> Result<usize, Box<dyn Error>> {
    let mut number = 0usize;
    for byte in name.bytes() {
        if !byte.is_ascii_uppercase() {
            return Err(format!("invalid Excel column {name}").into());
        }
        number = number * 26 + usize::from(byte - b'A' + 1);
    }
    Ok(number)
}
