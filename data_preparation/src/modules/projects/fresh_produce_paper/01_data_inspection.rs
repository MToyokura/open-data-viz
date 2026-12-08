//! Representative fresh-produce API inspections and official workbook comparisons.

use crate::modules::projects::vegetable_production_relay::xlsx;
use reqwest::blocking::Client;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    error::Error,
    fs,
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const TABLE: &str = "0004036991";
const STAT_INF_ID: &str = "000040317588";
const BASE: &str = "https://api.e-stat.go.jp/rest/3.0/app/json";
const ROOT: &str = "inspections/fresh_produce_paper";

fn fetch(
    client: &Client,
    endpoint: &str,
    params: &[(&str, &str)],
    app_id: &str,
) -> Result<Value, Box<dyn Error>> {
    let mut query = params.to_vec();
    query.push(("appId", app_id));
    Ok(client
        .get(format!("{BASE}/{endpoint}"))
        .query(&query)
        .send()?
        .error_for_status()?
        .json()?)
}

fn redact(value: &mut Value) {
    match value {
        Value::Object(object) => {
            for (key, child) in object.iter_mut() {
                if key.eq_ignore_ascii_case("appid") || key.eq_ignore_ascii_case("app_id") {
                    *child = Value::String("[REDACTED]".into());
                } else {
                    redact(child);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(redact),
        _ => {}
    }
}

fn save_json(path: &Path, mut value: Value) -> Result<String, Box<dyn Error>> {
    redact(&mut value);
    let bytes = serde_json::to_vec_pretty(&value)?;
    fs::write(path, &bytes)?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

fn array(value: &Value) -> Vec<&Value> {
    match value {
        Value::Array(values) => values.iter().collect(),
        Value::Object(_) => vec![value],
        _ => Vec::new(),
    }
}

fn compare_official_workbook(
    run_dir: &Path,
    metadata: &Value,
    observations: &Value,
    workbook_bytes: &[u8],
    table_id: &str,
    stat_inf_id: &str,
    expected_item_count: usize,
    expected_measure_count: usize,
    expected_record_count: usize,
    ordinal_column: &str,
    first_measure_column: usize,
) -> Result<Value, Box<dyn Error>> {
    let observation_bytes = serde_json::to_vec(observations)?;
    let observation_sha256 = format!("{:x}", Sha256::digest(&observation_bytes));
    let workbook_path = run_dir.join("official.xlsx");
    fs::write(&workbook_path, workbook_bytes)?;
    let sheet_count = xlsx::spreadsheet_sheet_count(&workbook_path)?;
    if sheet_count != 1 {
        return Err(
            format!("official market workbook has {sheet_count} worksheets; expected 1").into(),
        );
    }
    let cells = xlsx::spreadsheet_cells(&workbook_path)?;
    let metadata_inf = &metadata["GET_META_INFO"]["METADATA_INF"];
    let class_objs = array(&metadata_inf["CLASS_INF"]["CLASS_OBJ"]);
    let class_obj = |id: &str| -> Result<Vec<&Value>, Box<dyn Error>> {
        let object = class_objs
            .iter()
            .find(|object| object["@id"] == id)
            .ok_or_else(|| format!("metadata axis {id} missing"))?;
        Ok(array(&object["CLASS"]))
    };
    let item_classes = class_obj("cat01")?;
    let measure_classes = class_obj("cat02")?;
    let ordinal_rows: BTreeMap<usize, usize> = cells
        .iter()
        .filter_map(|(address, value)| {
            let row = address
                .strip_prefix(ordinal_column)?
                .parse::<usize>()
                .ok()?;
            let ordinal = value.parse::<usize>().ok()?;
            Some((ordinal, row))
        })
        .collect();
    let item_rows: BTreeMap<String, usize> = item_classes
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let row = ordinal_rows.get(&(index + 1)).copied().unwrap_or_default();
            (item["@code"].as_str().unwrap_or_default().to_owned(), row)
        })
        .collect();
    let measure_columns: BTreeMap<String, usize> = measure_classes
        .iter()
        .enumerate()
        .map(|(index, item)| {
            (
                item["@code"].as_str().unwrap_or_default().to_owned(),
                index + first_measure_column,
            )
        })
        .collect();
    let item_labels: BTreeMap<String, String> = item_classes
        .iter()
        .map(|item| {
            (
                item["@code"].as_str().unwrap_or_default().to_owned(),
                item["@name"].as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect();
    let measure_labels: BTreeMap<String, String> = measure_classes
        .iter()
        .map(|item| {
            (
                item["@code"].as_str().unwrap_or_default().to_owned(),
                item["@name"].as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect();

    let mut mismatches = Vec::new();
    let mut mismatch_count = 0usize;
    let mut compared_cells = 0usize;
    let mut numeric_count = 0usize;
    let mut zero_count = 0usize;
    let mut special_values = BTreeMap::<String, usize>::new();
    for observation in
        array(&observations["GET_STATS_DATA"]["STATISTICAL_DATA"]["DATA_INF"]["VALUE"])
    {
        let item_code = observation["@cat01"].as_str().unwrap_or_default();
        let measure_code = observation["@cat02"].as_str().unwrap_or_default();
        let row = *item_rows
            .get(item_code)
            .ok_or_else(|| format!("unknown item code {item_code}"))?;
        let column_number = *measure_columns
            .get(measure_code)
            .ok_or_else(|| format!("unknown measure code {measure_code}"))?;
        let column = xlsx::column_name(column_number);
        if row == 0 {
            return Err(format!("official workbook row missing for item code {item_code}").into());
        }
        let address = format!("{column}{row}");
        let api_value = observation["$"].as_str().unwrap_or_default();
        if let Ok(number) = api_value.parse::<f64>() {
            numeric_count += 1;
            if number == 0.0 {
                zero_count += 1;
            }
        } else {
            *special_values.entry(api_value.to_owned()).or_default() += 1;
        }
        let excel_value = cells
            .get(&address)
            .ok_or_else(|| format!("official workbook cell {address} is empty"))?;
        compared_cells += 1;
        if excel_value != api_value {
            mismatch_count += 1;
            if mismatches.len() < 30 {
                mismatches.push(json!({
                    "cell": address,
                    "itemCode": item_code,
                    "itemName": item_labels.get(item_code),
                    "measureCode": measure_code,
                    "measureName": measure_labels.get(measure_code),
                    "apiValue": api_value,
                    "excelValue": excel_value,
                }));
            }
        }
    }
    if item_classes.len() != expected_item_count
        || measure_classes.len() != expected_measure_count
        || compared_cells != expected_record_count
    {
        return Err(format!(
            "unexpected API/workbook dimensions: items {} (expected {}), measures {} (expected {}), compared {} (expected {})",
            item_classes.len(),
            expected_item_count,
            measure_classes.len(),
            expected_measure_count,
            compared_cells,
            expected_record_count,
        )
        .into());
    }
    Ok(json!({
        "status": if mismatch_count == 0 { "exact_match" } else { "mismatch" },
        "statsDataId": table_id,
        "statInfId": stat_inf_id,
        "worksheetCount": sheet_count,
        "itemCategoryCount": item_classes.len(),
        "measureCategoryCount": measure_classes.len(),
        "apiRecordCount": compared_cells,
        "comparedCells": compared_cells,
        "mismatchCount": mismatch_count,
        "mismatchExamples": mismatches,
        "apiResponseSha256": observation_sha256,
        "numericValueCount": numeric_count,
        "numericZeroCount": zero_count,
        "specialValueCounts": special_values,
        "officialWorkbookBytes": workbook_bytes.len(),
        "officialWorkbookSha256": format!("{:x}", Sha256::digest(workbook_bytes)),
    }))
}

fn compare_mikan_origin_workbook(
    run_dir: &Path,
    metadata: &Value,
    observations: &Value,
    workbook_bytes: &[u8],
) -> Result<Value, Box<dyn Error>> {
    const TABLE_ID: &str = "0004044456";
    const STAT_INF_ID: &str = "000040317796";
    const BLOCK_START_ROWS: [usize; 12] = [7, 29, 50, 71, 92, 113, 134, 155, 176, 197, 218, 239];
    let workbook_path = run_dir.join("official.xlsx");
    fs::write(&workbook_path, workbook_bytes)?;
    let sheet_count = xlsx::spreadsheet_sheet_count(&workbook_path)?;
    if sheet_count != 1 {
        return Err(
            format!("official mikan workbook has {sheet_count} worksheets; expected 1").into(),
        );
    }
    let cells = xlsx::spreadsheet_cells(&workbook_path)?;
    let metadata_inf = &metadata["GET_META_INFO"]["METADATA_INF"];
    let class_objs = array(&metadata_inf["CLASS_INF"]["CLASS_OBJ"]);
    let classes = |axis: &str| -> Result<Vec<&Value>, Box<dyn Error>> {
        let object = class_objs
            .iter()
            .find(|object| object["@id"] == axis)
            .ok_or_else(|| format!("metadata axis {axis} missing"))?;
        Ok(array(&object["CLASS"]))
    };
    let period_classes = classes("cat01")?;
    let measure_classes = classes("cat02")?;
    let region_origin_classes = classes("cat03")?;
    if period_classes.len() != 13 || measure_classes.len() != 2 || region_origin_classes.len() != 50
    {
        return Err(format!(
            "unexpected mikan metadata dimensions: periods {}, measures {}, region/origins {}",
            period_classes.len(),
            measure_classes.len(),
            region_origin_classes.len()
        )
        .into());
    }
    let period_codes: BTreeMap<String, usize> = period_classes
        .iter()
        .enumerate()
        .map(|(index, item)| (item["@code"].as_str().unwrap_or_default().to_owned(), index))
        .collect();
    let measure_codes: BTreeMap<String, usize> = measure_classes
        .iter()
        .enumerate()
        .map(|(index, item)| (item["@code"].as_str().unwrap_or_default().to_owned(), index))
        .collect();
    let quantity_code = measure_classes
        .iter()
        .find(|item| item["@name"] == "数量")
        .and_then(|item| item["@code"].as_str())
        .ok_or("mikan quantity measure missing")?;
    let price_code = measure_classes
        .iter()
        .find(|item| item["@name"] == "価格")
        .and_then(|item| item["@code"].as_str())
        .ok_or("mikan price measure missing")?;

    let mut parents = Vec::new();
    let mut children_by_parent = BTreeMap::<String, Vec<&Value>>::new();
    for item in &region_origin_classes {
        let code = item["@code"].as_str().unwrap_or_default().to_owned();
        if let Some(parent) = item["@parentCode"].as_str() {
            children_by_parent
                .entry(parent.to_owned())
                .or_default()
                .push(item);
        } else {
            parents.push((code, item["@name"].as_str().unwrap_or_default().to_owned()));
        }
    }
    if parents.len() != 12 || children_by_parent.values().map(Vec::len).sum::<usize>() != 38 {
        return Err("mikan region/origin parent-child structure is unexpected".into());
    }

    let mut region_layout = BTreeMap::<String, BTreeMap<String, usize>>::new();
    for (block_index, (parent_code, parent_label)) in parents.iter().enumerate() {
        let block_start = BLOCK_START_ROWS[block_index];
        let visible_region = cells
            .get(&format!("B{block_start}"))
            .ok_or_else(|| format!("region label missing at B{block_start}"))?;
        if !visible_region.contains(parent_label.split("_産地計").next().unwrap_or(parent_label))
        {
            return Err(
                format!("region label mismatch at B{block_start}: {visible_region}").into(),
            );
        }
        let mut columns = BTreeMap::new();
        columns.insert(parent_code.clone(), 2usize);
        for child in children_by_parent.get(parent_code).into_iter().flatten() {
            let child_code = child["@code"].as_str().unwrap_or_default().to_owned();
            let child_name = child["@name"].as_str().unwrap_or_default();
            let origin_name = child_name
                .strip_prefix(&format!("{parent_label}_"))
                .ok_or_else(|| format!("cannot parse origin name from {child_name}"))?;
            let header_row = block_start + 2;
            let mut quantity_column = None;
            for column_number in (4..=100).step_by(2) {
                let column = xlsx::column_name(column_number);
                if cells
                    .get(&format!("{column}{header_row}"))
                    .map(String::as_str)
                    == Some(origin_name)
                {
                    quantity_column = Some(column_number);
                    break;
                }
            }
            let column = quantity_column.ok_or_else(|| {
                format!("origin header {origin_name:?} missing in region {parent_label}")
            })?;
            if columns.insert(child_code, column).is_some() {
                return Err(format!("duplicate origin code in {parent_label}").into());
            }
        }
        region_layout.insert(parent_code.clone(), columns);
    }

    let values = array(&observations["GET_STATS_DATA"]["STATISTICAL_DATA"]["DATA_INF"]["VALUE"]);
    if values.len() != 1_300 {
        return Err(format!("API returned {} mikan records; expected 1300", values.len()).into());
    }
    let mut mismatches = Vec::new();
    let mut mismatch_count = 0usize;
    let mut numeric_count = 0usize;
    let mut zero_count = 0usize;
    let mut special_values = BTreeMap::<String, usize>::new();
    for observation in &values {
        let period_code = observation["@cat01"].as_str().ok_or("@cat01 missing")?;
        let measure_code = observation["@cat02"].as_str().ok_or("@cat02 missing")?;
        let region_origin_code = observation["@cat03"].as_str().ok_or("@cat03 missing")?;
        let period_index = *period_codes.get(period_code).ok_or("unknown period code")?;
        let measure_index = *measure_codes
            .get(measure_code)
            .ok_or("unknown measure code")?;
        let (parent_code, columns) = region_layout
            .iter()
            .find(|(_, columns)| columns.contains_key(region_origin_code))
            .ok_or_else(|| format!("unknown region/origin code {region_origin_code}"))?;
        let base_column = columns[region_origin_code];
        let column = xlsx::column_name(base_column + measure_index);
        let parent_index = parents
            .iter()
            .position(|(code, _)| code == parent_code)
            .ok_or_else(|| format!("unknown parent region code {parent_code}"))?;
        let row = BLOCK_START_ROWS[parent_index] + 5 + period_index;
        let address = format!("{column}{row}");
        let api_value = observation["$"].as_str().unwrap_or_default();
        if let Ok(number) = api_value.parse::<f64>() {
            numeric_count += 1;
            if number == 0.0 {
                zero_count += 1;
            }
        } else {
            *special_values.entry(api_value.to_owned()).or_default() += 1;
        }
        let excel_value = cells
            .get(&address)
            .ok_or_else(|| format!("official mikan Excel cell {address} is empty"))?;
        if excel_value != api_value {
            mismatch_count += 1;
            if mismatches.len() < 30 {
                mismatches.push(json!({
                    "cell": address,
                    "periodCode": period_code,
                    "periodName": period_classes[period_index]["@name"],
                    "measureCode": measure_code,
                    "measureName": measure_classes[measure_index]["@name"],
                    "regionOriginCode": region_origin_code,
                    "regionOriginName": region_origin_classes.iter().find(|item| item["@code"] == region_origin_code).map(|item| &item["@name"]),
                    "apiValue": api_value,
                    "excelValue": excel_value,
                }));
            }
        }
    }
    Ok(json!({
        "status": if mismatch_count == 0 { "exact_match" } else { "mismatch" },
        "statsDataId": TABLE_ID,
        "statInfId": STAT_INF_ID,
        "worksheetCount": sheet_count,
        "periodCategoryCount": period_classes.len(),
        "measureCategoryCount": measure_classes.len(),
        "regionOriginCategoryCount": region_origin_classes.len(),
        "apiRecordCount": values.len(),
        "comparedCells": values.len(),
        "mismatchCount": mismatch_count,
        "mismatchExamples": mismatches,
        "numericValueCount": numeric_count,
        "numericZeroCount": zero_count,
        "specialValueCounts": special_values,
        "officialWorkbookBytes": workbook_bytes.len(),
        "officialWorkbookSha256": format!("{:x}", Sha256::digest(workbook_bytes)),
        "quantityMeasureCode": quantity_code,
        "priceMeasureCode": price_code,
    }))
}

/// Recompare a newly captured Phase 2 table with the retained Phase 1 workbook.
pub fn compare_phase2_workbook(
    key: &str,
    run_dir: &Path,
    metadata: &Value,
    observations: &Value,
    workbook_bytes: &[u8],
) -> Result<Value, Box<dyn Error>> {
    match key {
        "vegetable_market_sapporo" => compare_official_workbook(
            run_dir,
            metadata,
            observations,
            workbook_bytes,
            "0004036991",
            "000040317588",
            61,
            27,
            1_647,
            "D",
            5,
        ),
        "fruit_origin_mikan" => {
            compare_mikan_origin_workbook(run_dir, metadata, observations, workbook_bytes)
        }
        "fruit_market_yodobashi" => compare_official_workbook(
            run_dir,
            metadata,
            observations,
            workbook_bytes,
            "0004037062",
            "000040317699",
            52,
            27,
            1_404,
            "F",
            7,
        ),
        _ => Err(format!("no Phase 2 workbook comparison configured for {key}").into()),
    }
}

pub fn run(app_id: &str) -> Result<(), Box<dyn Error>> {
    if app_id.is_empty() {
        return Err("application ID is required".into());
    }
    let captured_at = SystemTime::now().duration_since(UNIX_EPOCH)?;
    let run_dir = Path::new(ROOT).join(format!(
        "runs/market-2024-sapporo-{}-{}",
        captured_at.as_secs(),
        std::process::id()
    ));
    fs::create_dir_all(&run_dir)?;
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(60))
        .build()?;

    let metadata_params = [
        ("statsDataId", TABLE),
        ("lang", "J"),
        ("explanationGetFlg", "Y"),
    ];
    let metadata = fetch(&client, "getMetaInfo", &metadata_params, app_id)?;
    let metadata_sha256 = save_json(&run_dir.join("meta_info.json"), metadata.clone())?;

    let count_params = [
        ("statsDataId", TABLE),
        ("cntGetFlg", "Y"),
        ("metaGetFlg", "N"),
    ];
    let count = fetch(&client, "getStatsData", &count_params, app_id)?;
    let count_sha256 = save_json(&run_dir.join("stats_data_count.json"), count)?;

    let sample_params = [
        ("statsDataId", TABLE),
        ("startPosition", "1"),
        ("limit", "20"),
        ("metaGetFlg", "N"),
    ];
    let sample = fetch(&client, "getStatsData", &sample_params, app_id)?;
    let sample_sha256 = save_json(&run_dir.join("stats_data_start_1_limit_20.json"), sample)?;

    let full_data_params = [
        ("statsDataId", TABLE),
        ("startPosition", "1"),
        ("limit", "2000"),
        ("metaGetFlg", "N"),
    ];
    let full_data = fetch(&client, "getStatsData", &full_data_params, app_id)?;
    let full_record_count =
        array(&full_data["GET_STATS_DATA"]["STATISTICAL_DATA"]["DATA_INF"]["VALUE"]).len();
    let workbook_response = client
        .get("https://www.e-stat.go.jp/stat-search/file-download")
        .query(&[("fileKind", "0"), ("statInfId", STAT_INF_ID)])
        .send()?
        .error_for_status()?;
    let workbook_bytes = workbook_response.bytes()?;
    let comparison = compare_official_workbook(
        &run_dir,
        &metadata,
        &full_data,
        &workbook_bytes,
        TABLE,
        STAT_INF_ID,
        61,
        27,
        1_647,
        "D",
        5,
    )?;
    fs::write(
        run_dir.join("excel_comparison.json"),
        serde_json::to_vec_pretty(&comparison)?,
    )?;
    if comparison["mismatchCount"].as_u64() != Some(0) {
        return Err(
            "API values do not exactly match the official Excel; see excel_comparison.json".into(),
        );
    }
    if full_record_count != 1_647 {
        return Err(format!("API returned {full_record_count} records; expected 1647").into());
    }

    let manifest = json!({
        "tableId": TABLE,
        "sourceUrl": format!("https://www.e-stat.go.jp/dbview?sid={TABLE}"),
        "capturedAtUtc": std::process::Command::new("date").args(["-u", "+%Y-%m-%dT%H:%M:%SZ"]).output().ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned()),
        "getMetaInfo": {"endpoint": format!("{BASE}/getMetaInfo"), "params": {"statsDataId": TABLE, "lang": "J", "explanationGetFlg": "Y"}, "saved": "meta_info.json", "sha256": metadata_sha256},
        "getStatsData": {
            "endpoint": format!("{BASE}/getStatsData"),
            "countRequest": {"params": {"statsDataId": TABLE, "cntGetFlg": "Y", "metaGetFlg": "N"}, "saved": "stats_data_count.json", "sha256": count_sha256},
            "sampleRequest": {"params": {"statsDataId": TABLE, "startPosition": 1, "limit": 20, "metaGetFlg": "N"}, "saved": "stats_data_start_1_limit_20.json", "sha256": sample_sha256},
            "fullComparisonRequest": {"params": {"statsDataId": TABLE, "startPosition": 1, "limit": 2000, "metaGetFlg": "N"}, "recordCount": full_record_count, "retained": "not saved; compared in memory to official Excel"}
        },
        "officialFile": {"statInfId": STAT_INF_ID, "url": format!("https://www.e-stat.go.jp/stat-search/file-download?fileKind=0&statInfId={STAT_INF_ID}"), "saved": "official.xlsx", "comparison": "excel_comparison.json"},
        "credentialHandling": "ESTAT_APP_ID read from environment; appId keys in saved response bodies are redacted."
    });
    fs::write(
        run_dir.join("capture_manifest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    println!(
        "Saved scrubbed market table metadata and a 20-record API sample to {}",
        run_dir.display()
    );
    Ok(())
}

pub fn run_inspection(args: &[String]) -> bool {
    let command = args.first().map(String::as_str);
    if command != Some("fresh-produce-market-inspect-2024-sapporo")
        && command != Some("fresh-produce-fruit-inspect-2024")
    {
        return false;
    }
    let app_id = match crate::modules::estat_api::app_id::retrieve_estat_app_id() {
        Ok(app_id) => app_id,
        Err(_) => {
            eprintln!("ESTAT_APP_ID not found");
            std::process::exit(1);
        }
    };
    let result = match command {
        Some("fresh-produce-market-inspect-2024-sapporo") => run(&app_id),
        Some("fresh-produce-fruit-inspect-2024") => run_fruit(&app_id),
        _ => unreachable!(),
    };
    if let Err(error) = result {
        let detail = error.to_string().replace(&app_id, "[REDACTED]");
        eprintln!("Fresh produce API inspection failed: {detail}");
        std::process::exit(1);
    }
    true
}

fn capture_fruit_table(
    client: &Client,
    app_id: &str,
    run_dir: &Path,
    key: &str,
    table_id: &str,
    stat_inf_id: Option<&str>,
) -> Result<Value, Box<dyn Error>> {
    let table_dir = run_dir.join(key);
    fs::create_dir_all(&table_dir)?;
    let metadata = fetch(
        client,
        "getMetaInfo",
        &[
            ("statsDataId", table_id),
            ("lang", "J"),
            ("explanationGetFlg", "Y"),
        ],
        app_id,
    )?;
    let metadata_sha256 = save_json(&table_dir.join("meta_info.json"), metadata.clone())?;
    let count = fetch(
        client,
        "getStatsData",
        &[
            ("statsDataId", table_id),
            ("cntGetFlg", "Y"),
            ("metaGetFlg", "N"),
        ],
        app_id,
    )?;
    let count_sha256 = save_json(&table_dir.join("stats_data_count.json"), count.clone())?;
    let sample = fetch(
        client,
        "getStatsData",
        &[
            ("statsDataId", table_id),
            ("startPosition", "1"),
            ("limit", "20"),
            ("metaGetFlg", "N"),
        ],
        app_id,
    )?;
    let sample_sha256 = save_json(&table_dir.join("stats_data_start_1_limit_20.json"), sample)?;
    let total = count["GET_STATS_DATA"]["STATISTICAL_DATA"]["RESULT_INF"]["TOTAL_NUMBER"]
        .as_u64()
        .unwrap_or_default();
    let comparison = if let Some(stat_inf_id) = stat_inf_id {
        let full_data = fetch(
            client,
            "getStatsData",
            &[
                ("statsDataId", table_id),
                ("startPosition", "1"),
                ("limit", "2000"),
                ("metaGetFlg", "N"),
            ],
            app_id,
        )?;
        let workbook_response = client
            .get("https://www.e-stat.go.jp/stat-search/file-download")
            .query(&[("fileKind", "0"), ("statInfId", stat_inf_id)])
            .send()?
            .error_for_status()?;
        let workbook_bytes = workbook_response.bytes()?;
        let comparison = match key {
            "market_yodobashi" => compare_official_workbook(
                &table_dir,
                &metadata,
                &full_data,
                &workbook_bytes,
                table_id,
                stat_inf_id,
                52,
                27,
                1_404,
                "F",
                7,
            )?,
            "origin_mikan" => {
                compare_mikan_origin_workbook(&table_dir, &metadata, &full_data, &workbook_bytes)?
            }
            _ => return Err(format!("no workbook comparison configured for {key}").into()),
        };
        fs::write(
            table_dir.join("excel_comparison.json"),
            serde_json::to_vec_pretty(&comparison)?,
        )?;
        if comparison["mismatchCount"].as_u64() != Some(0) {
            return Err(format!("{key} API values do not exactly match the official Excel").into());
        }
        Some(comparison)
    } else {
        None
    };
    Ok(json!({
        "statsDataId": table_id,
        "getMetaInfo": {"saved": format!("{key}/meta_info.json"), "sha256": metadata_sha256},
        "getStatsDataCount": {"saved": format!("{key}/stats_data_count.json"), "sha256": count_sha256, "totalNumber": total},
        "getStatsDataSample": {"params": {"startPosition": 1, "limit": 20, "metaGetFlg": "N"}, "saved": format!("{key}/stats_data_start_1_limit_20.json"), "sha256": sample_sha256},
        "officialWorkbookComparison": comparison.map(|value| json!({"saved": format!("{key}/excel_comparison.json"), "status": value["status"], "comparedCells": value["comparedCells"], "mismatchCount": value["mismatchCount"], "officialFileId": stat_inf_id}))
    }))
}

fn run_fruit(app_id: &str) -> Result<(), Box<dyn Error>> {
    if app_id.is_empty() {
        return Err("application ID is required".into());
    }
    let captured_at = SystemTime::now().duration_since(UNIX_EPOCH)?;
    let run_dir = Path::new(ROOT).join(format!(
        "runs/fruit-2024-{}-{}",
        captured_at.as_secs(),
        std::process::id()
    ));
    fs::create_dir_all(&run_dir)?;
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(60))
        .build()?;
    let tables = [
        ("origin_mikan", "0004044456", Some("000040317796")),
        ("market_yodobashi", "0004037062", Some("000040317699")),
    ];
    let mut results = Vec::new();
    for (key, table_id, stat_inf_id) in tables {
        results.push(capture_fruit_table(
            &client,
            app_id,
            &run_dir,
            key,
            table_id,
            stat_inf_id,
        )?);
    }
    let manifest = json!({
        "capturedAtUtc": std::process::Command::new("date").args(["-u", "+%Y-%m-%dT%H:%M:%SZ"]).output().ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned()),
        "survey": "青果物卸売市場調査",
        "surveyYear": 2024,
        "tables": results,
        "credentialHandling": "ESTAT_APP_ID read from environment; appId keys in saved response bodies are redacted.",
        "officialWorkbookComparison": "performed for both representative fruit tables"
    });
    fs::write(
        run_dir.join("capture_manifest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    println!(
        "Saved fruit metadata and API samples to {}",
        run_dir.display()
    );
    Ok(())
}
