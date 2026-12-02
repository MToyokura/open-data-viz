//! e-Stat inspection of 2024 National Survey of Family Income, Consumption
//! and Wealth tables proposed for household wealth concentration estimates.

use std::{
    error::Error,
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::modules::estat_api::{
    EstatClient,
    get_meta_info::{GetMetaInfoParamsBuilder, MandatoryParams as MetaParams},
    get_stats_data::{GetStatsDataParams, StatsDataId, StatsDataOptions},
    get_stats_list::{GetStatsListParamsBuilder, MandatoryParams as ListParams},
};

const OUTPUT: &str = "inspections/household_wealth_distribution";
const CANDIDATE_TABLES: [&str; 5] = [
    "0004056298",
    "0004056264",
    "0004056060",
    "0004056061",
    "0004056025",
];

pub fn run(args: &[String]) -> bool {
    match args.first().map(String::as_str) {
        Some("household-wealth-inspect" | "household-wealth-inspect-national-accounts") => {
            if args.len() != 1 {
                eprintln!("Usage: ./scripts/prepare.sh run -- {}", args[0]);
                std::process::exit(2);
            }
            let app_id = match crate::modules::estat_api::app_id::retrieve_estat_app_id() {
                Ok(id) => id,
                Err(_) => {
                    eprintln!("ESTAT_APP_ID not found");
                    std::process::exit(1);
                }
            };
            let result = if args[0] == "household-wealth-inspect-national-accounts" {
                capture_national_accounts(&app_id)
            } else {
                capture(&app_id).and_then(|_| derive_asset_shares())
            };
            if let Err(error) = result {
                eprintln!(
                    "Household wealth inspection failed: {}",
                    error.to_string().replace(&app_id, "[redacted]")
                );
                std::process::exit(1);
            }
            true
        }
        Some("household-wealth-derive") => {
            if args.len() != 1 {
                eprintln!("Usage: ./scripts/prepare.sh run -- household-wealth-derive");
                std::process::exit(2);
            }
            if let Err(error) = derive_asset_shares() {
                eprintln!("Household wealth derivation failed: {error}");
                std::process::exit(1);
            }
            true
        }
        _ => false,
    }
}

fn capture_national_accounts(app_id: &str) -> Result<(), Box<dyn Error>> {
    let data = EstatClient::new()?.get_stats_data(GetStatsDataParams::new(
        app_id,
        StatsDataId::Table("0004049902"),
        StatsDataOptions {
            meta_get_flg: Some("Y"),
            ..Default::default()
        },
    ))?;
    let mut payload: Value = serde_json::from_str(&data)?;
    redact_app_id(&mut payload);
    let rows = payload
        .pointer("/GET_STATS_DATA/STATISTICAL_DATA/DATA_INF/VALUE")
        .and_then(Value::as_array)
        .ok_or("National accounts response has no VALUE array")?;
    // Table 0004049902: 金額 (11), 4．正味資産 (750), 2024年末 (2024000001).
    let mut matches = rows.iter().filter(|row| {
        row["@tab"] == "11" && row["@cat01"] == "750" && row["@time"] == "2024000001"
    });
    let row = matches.next().ok_or("2024 household net worth is missing")?;
    if matches.next().is_some() || row["@unit"] != "10億円" {
        return Err("Unexpected duplicate or unit for 2024 household net worth".into());
    }
    let value = required_string(row, "$")?;
    let yen = (value.parse::<f64>()? * 1_000_000_000.0).round();
    if !yen.is_finite() || !(0.0..=9_007_199_254_740_991.0).contains(&yen) {
        return Err("2024 household net worth is outside the frontend integer range".into());
    }
    fs::create_dir_all(OUTPUT)?;
    fs::write(
        Path::new(OUTPUT).join("0004049902_data.json"),
        serde_json::to_vec_pretty(&payload)?,
    )?;
    println!(
        "e-Stat 0004049902: 2024 household net worth = {value} billion yen ({} yen)",
        yen as i64
    );
    Ok(())
}

fn capture(app_id: &str) -> Result<(), Box<dyn Error>> {
    let client = EstatClient::new()?;
    fs::create_dir_all(OUTPUT)?;
    let mut tables = Vec::new();
    for table_id in CANDIDATE_TABLES {
        let metadata = client.get_meta_info(
            GetMetaInfoParamsBuilder::new(MetaParams {
                app_id,
                stats_data_id: table_id,
            })
            .lang("J")
            .build(),
        )?;
        let mut metadata_json: Value = serde_json::from_str(&metadata)?;
        redact_app_id(&mut metadata_json);
        let meta_path = format!("{table_id}_metadata.json");
        let metadata_bytes = serde_json::to_vec_pretty(&metadata_json)?;
        fs::write(Path::new(OUTPUT).join(&meta_path), &metadata_bytes)?;

        let data = client.get_stats_data(GetStatsDataParams::new(
            app_id,
            StatsDataId::Table(table_id),
            StatsDataOptions {
                start_position: Some(1),
                limit: Some(100_000),
                meta_get_flg: Some("N"),
                ..Default::default()
            },
        ))?;
        let mut data_json: Value = serde_json::from_str(&data)?;
        redact_app_id(&mut data_json);
        let data_path = format!("{table_id}_data.json");
        let data_bytes = serde_json::to_vec_pretty(&data_json)?;
        fs::write(Path::new(OUTPUT).join(&data_path), &data_bytes)?;
        let statistical = &data_json["GET_STATS_DATA"]["STATISTICAL_DATA"];
        tables.push(serde_json::json!({
            "stats_data_id": table_id,
            "metadata_file": meta_path,
            "metadata_sha256": format!("{:x}", Sha256::digest(&metadata_bytes)),
            "data_file": data_path,
            "response_sha256": format!("{:x}", Sha256::digest(&data_bytes)),
            "reported_total_records": statistical["RESULT_INF"]["TOTAL_NUMBER"],
            "captured_records": value_count(&statistical["DATA_INF"]["VALUE"]),
            "table_title": metadata_json["GET_META_INFO"]["METADATA_INF"]["TABLE_INF"]["TITLE"]
        }));
    }
    let listed = client.get_stats_list(
        GetStatsListParamsBuilder::new(ListParams { app_id })
            .lang("J")
            .survey_years("2024")
            .search_word("全国家計構造調査")
            .limit(1000)
            .build(),
    )?;
    let mut list_json: Value = serde_json::from_str(&listed)?;
    redact_app_id(&mut list_json);
    let list_bytes = serde_json::to_vec_pretty(&list_json)?;
    fs::write(
        Path::new(OUTPUT).join("stats_list_search.json"),
        &list_bytes,
    )?;
    let manifest = serde_json::json!({
        "captured_at_unix": SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        "method": "e-Stat getMetaInfo/getStatsData/getStatsList through data_preparation/src/modules/estat_api",
        "search": {"endpoint": "getStatsList", "survey_years": "2024", "search_word": "全国家計構造調査", "limit": 1000, "response_file": "stats_list_search.json", "response_sha256": format!("{:x}", Sha256::digest(&list_bytes))},
        "data_request": {"endpoint": "getStatsData", "start_position": 1, "limit": 100000, "meta_get_flg": "N", "filters": "none; full table response"},
        "metadata_request": {"endpoint": "getMetaInfo", "lang": "J"},
        "tables": tables
    });
    fs::write(
        Path::new(OUTPUT).join("inspection_manifest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    println!("Saved e-Stat household wealth inspection to {OUTPUT}");
    Ok(())
}

fn derive_asset_shares() -> Result<(), Box<dyn Error>> {
    let (decile_782, hash_782) = select_means(
        "0004056298",
        "cat02",
        &(11..=20)
            .map(|code| format!("R{code:02}"))
            .collect::<Vec<_>>(),
        true,
    )?;
    let (decile_4212, hash_4212) = select_means(
        "0004056061",
        "cat05",
        &(1..=10)
            .map(|code| format!("{code:02}"))
            .collect::<Vec<_>>(),
        false,
    )?;
    let (quintile_4213, hash_4213) = select_means(
        "0004056025",
        "cat05",
        &(1..=5).map(|code| code.to_string()).collect::<Vec<_>>(),
        false,
    )?;
    let decile_codes = (1..=10)
        .map(|code| format!("{code:02}"))
        .collect::<Vec<_>>();
    let (households_4212, _) = select_household_counts("0004056061", "cat05", &decile_codes)?;
    let quintile_codes = (1..=5).map(|code| code.to_string()).collect::<Vec<_>>();
    let (households_4213, _) = select_household_counts("0004056025", "cat05", &quintile_codes)?;
    let (boundary_rows, boundary_hash) = load_data_rows("0004056264")?;
    let boundaries: Vec<Value> = boundary_rows
        .iter()
        .map(|row| {
            Ok(serde_json::json!({
                "code": required_string(row, "@cat01")?,
                "value": required_string(row, "$")?
            }))
        })
        .collect::<Result<_, Box<dyn Error>>>()?;

    let output = serde_json::json!({
        "year": 2024,
        "area": "全国",
        "population": "総世帯・全世帯・男女計",
        "measure": "純資産総額（純金融資産＋住宅・宅地）",
        "unit": "千円/世帯",
        "method": "Each published decile/quintile contains an equal share of households. Shares are calculated from the published mean net worth per group. National amounts multiply each published mean (thousand yen per household) by the same table's estimated household count and by 1,000 to convert to yen. No external aggregate is mixed in.",
        "calculations": {
            "table_7_82": {
                "stats_data_id": "0004056298",
                "mean_net_worth_by_decile": decile_782,
                "top_10_percent": share(&decile_782, 1)?,
                "top_20_percent": share(&decile_782, 2)?,
                "input_sha256": hash_782
            },
            "table_4_21_2": {
                "stats_data_id": "0004056061",
                "mean_net_worth_by_decile": decile_4212,
                "estimated_households_by_decile": households_4212,
                "top_10_percent": share(&decile_4212, 1)?,
                "top_20_percent": share(&decile_4212, 2)?,
                "top_30_percent": share(&decile_4212, 3)?,
                "top_10_percent_total_yen": total_for_tail(&decile_4212, &households_4212, 1)?,
                "top_20_percent_total_yen": total_for_tail(&decile_4212, &households_4212, 2)?,
                "top_30_percent_total_yen": total_for_tail(&decile_4212, &households_4212, 3)?,
                "total_net_wealth_from_deciles_yen": total_for_tail(&decile_4212, &households_4212, 10)?,
                "input_sha256": hash_4212
            },
            "table_4_21_3": {
                "stats_data_id": "0004056025",
                "mean_net_worth_by_quintile": quintile_4213,
                "estimated_households_by_quintile": households_4213,
                "top_20_percent": share(&quintile_4213, 1)?,
                "top_20_percent_total_yen": total_for_tail(&quintile_4213, &households_4213, 1)?,
                "input_sha256": hash_4213
            }
        },
        "table_7_64_boundaries": {
            "stats_data_id": "0004056264",
            "unit": "万円",
            "published_values": boundaries,
            "input_sha256": boundary_hash
        }
    });
    let output_path = Path::new(OUTPUT).join("derived_asset_shares.json");
    fs::write(&output_path, serde_json::to_vec_pretty(&output)?)?;
    println!("Wrote {}", output_path.display());
    Ok(())
}

fn select_means(
    table_id: &str,
    rank_dimension: &str,
    codes: &[String],
    table_7_82: bool,
) -> Result<(Vec<Value>, String), Box<dyn Error>> {
    let (rows, input_hash) = load_data_rows(table_id)?;
    let mut values = Vec::with_capacity(codes.len());
    for code in codes {
        let mut matches = rows.iter().filter(|row| {
            row.get("@tab").and_then(Value::as_str) == Some("04-2024")
                && row
                    .get(&format!("@{rank_dimension}"))
                    .and_then(Value::as_str)
                    == Some(code.as_str())
                && if table_7_82 {
                    row.get("@cat01").and_then(Value::as_str) == Some("4")
                } else {
                    row.get("@cat01").and_then(Value::as_str) == Some("0")
                        && row.get("@cat02").and_then(Value::as_str) == Some("0")
                        && row.get("@cat03").and_then(Value::as_str) == Some("0")
                        && row.get("@cat04").and_then(Value::as_str) == Some("4")
                }
        });
        let row = matches
            .next()
            .ok_or_else(|| format!("{table_id}: {code} matched no rows"))?;
        if matches.next().is_some() {
            return Err(format!("{table_id}: {code} matched multiple rows").into());
        }
        let raw_value = required_string(row, "$")?;
        let amount = raw_value
            .parse::<i64>()
            .map_err(|_| format!("{table_id}: {code} has non-numeric value {raw_value}"))?;
        values.push(serde_json::json!({
            "code": code,
            "value_thousand_yen_per_household": amount,
            "unit": row.get("@unit").and_then(Value::as_str).unwrap_or("千円 (tab metadata)")
        }));
    }
    Ok((values, input_hash))
}

fn select_household_counts(
    table_id: &str,
    rank_dimension: &str,
    codes: &[String],
) -> Result<(Vec<Value>, String), Box<dyn Error>> {
    let (rows, input_hash) = load_data_rows(table_id)?;
    let mut counts = Vec::with_capacity(codes.len());
    for code in codes {
        let mut matches = rows.iter().filter(|row| {
            row.get("@tab").and_then(Value::as_str) == Some("07-2024")
                && row
                    .get(&format!("@{rank_dimension}"))
                    .and_then(Value::as_str)
                    == Some(code.as_str())
                && row.get("@cat01").and_then(Value::as_str) == Some("0")
                && row.get("@cat02").and_then(Value::as_str) == Some("0")
                && row.get("@cat03").and_then(Value::as_str) == Some("0")
                && row.get("@cat04").and_then(Value::as_str) == Some("0")
        });
        let row = matches
            .next()
            .ok_or_else(|| format!("{table_id}: household count for {code} matched no rows"))?;
        if matches.next().is_some() {
            return Err(
                format!("{table_id}: household count for {code} matched multiple rows").into(),
            );
        }
        let raw_count = required_string(row, "$")?;
        let count = raw_count.parse::<i64>().map_err(|_| {
            format!("{table_id}: household count for {code} is not numeric: {raw_count}")
        })?;
        counts.push(serde_json::json!({
            "code": code,
            "estimated_households": count
        }));
    }
    Ok((counts, input_hash))
}

fn total_for_tail(
    means: &[Value],
    households: &[Value],
    tail_count: usize,
) -> Result<i64, Box<dyn Error>> {
    if means.len() != households.len() || tail_count == 0 || tail_count > means.len() {
        return Err("mean and household-count groups do not align".into());
    }
    means[means.len() - tail_count..]
        .iter()
        .zip(&households[households.len() - tail_count..])
        .try_fold(0_i64, |sum, (mean, household)| {
            let mean_thousand_yen = mean
                .get("value_thousand_yen_per_household")
                .and_then(Value::as_i64)
                .ok_or_else(|| "net-wealth mean is not an integer".to_owned())?;
            let household_count = household
                .get("estimated_households")
                .and_then(Value::as_i64)
                .ok_or_else(|| "estimated household count is not an integer".to_owned())?;
            let group_yen = mean_thousand_yen
                .checked_mul(1_000)
                .and_then(|value| value.checked_mul(household_count))
                .ok_or_else(|| "net-wealth group total overflowed i64".to_owned())?;
            sum.checked_add(group_yen)
                .ok_or_else(|| "net-wealth total overflowed i64".to_owned().into())
        })
}

fn load_data_rows(table_id: &str) -> Result<(Vec<Value>, String), Box<dyn Error>> {
    let path = Path::new(OUTPUT).join(format!("{table_id}_data.json"));
    let bytes = fs::read(&path)?;
    let payload: Value = serde_json::from_slice(&bytes)?;
    let rows = payload
        .pointer("/GET_STATS_DATA/STATISTICAL_DATA/DATA_INF/VALUE")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{} has no VALUE array", path.display()))?
        .clone();
    Ok((rows, format!("{:x}", Sha256::digest(&bytes))))
}

fn share(values: &[Value], tail_count: usize) -> Result<Value, Box<dyn Error>> {
    let amounts: Vec<i64> = values
        .iter()
        .map(|item| {
            item.get("value_thousand_yen_per_household")
                .and_then(Value::as_i64)
                .ok_or_else(|| "derived value is not an integer".into())
        })
        .collect::<Result<_, Box<dyn Error>>>()?;
    if tail_count == 0 || tail_count > amounts.len() {
        return Err("tail count is outside the value range".into());
    }
    let denominator: i64 = amounts.iter().sum();
    if denominator == 0 {
        return Err("share denominator is zero".into());
    }
    let numerator: i64 = amounts[amounts.len() - tail_count..].iter().sum();
    Ok(serde_json::json!({
        "numerator": numerator,
        "denominator": denominator,
        "share_percent": numerator as f64 / denominator as f64 * 100.0
    }))
}

fn required_string<'a>(value: &'a Value, key: &str) -> Result<&'a str, Box<dyn Error>> {
    value
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("required field {key} is missing or not a string").into())
}

fn value_count(value: &Value) -> usize {
    match value {
        Value::Array(items) => items.len(),
        Value::Object(_) => 1,
        _ => 0,
    }
}

fn redact_app_id(value: &mut Value) {
    match value {
        Value::Object(map) => {
            for (key, item) in map.iter_mut() {
                if key.eq_ignore_ascii_case("appid") {
                    *item = Value::String("REDACTED".into());
                } else {
                    redact_app_id(item);
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                redact_app_id(item);
            }
        }
        _ => {}
    }
}
