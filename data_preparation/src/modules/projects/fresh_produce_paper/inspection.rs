//! Bounded API inspection for a representative wholesale-market table.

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
        let (item_count, measure_count, expected_count) = match key {
            "market_yodobashi" => (52, 27, 1_404),
            _ => {
                return Err(
                    format!("no workbook comparison dimensions configured for {key}").into(),
                );
            }
        };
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
        let comparison = compare_official_workbook(
            &table_dir,
            &metadata,
            &full_data,
            &workbook_bytes,
            table_id,
            stat_inf_id,
            item_count,
            measure_count,
            expected_count,
            "F",
            7,
        )?;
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
        ("origin_mikan", "0004044456", None),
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
        "officialWorkbookComparison": "performed for market_yodobashi; not performed for origin_mikan"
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
