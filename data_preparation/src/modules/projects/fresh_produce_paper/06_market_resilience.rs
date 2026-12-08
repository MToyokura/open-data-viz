//! Rust implementations of the Phase 7 and Phase 8 fresh produce analyses.
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    path::Path,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const OUT: &str = "output/fresh_produce_paper/2024/longitudinal";
const INPUTS: &str = "inspections/fresh_produce_paper/phase7_inputs";
const REGIONS: [&str; 9] = [
    "1001", "1002", "1004", "1006", "1007", "1008", "1009", "1010", "1011",
];
const ITEMS: [&str; 6] = ["veg-01", "veg-03", "veg-07", "veg-12", "veg-23", "veg-24"];
const YEARS: [i64; 3] = [2022, 2023, 2024];

pub fn run(phase: u8) -> Result<()> {
    match phase {
        7 => phase7(),
        8 => phase8(),
        _ => Err(format!("unsupported fresh produce phase {phase}").into()),
    }
}

fn read(path: impl AsRef<Path>) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}
fn bytes(path: impl AsRef<Path>) -> Result<Vec<u8>> {
    Ok(fs::read(path)?)
}
fn sha(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
fn sha_file(path: impl AsRef<Path>) -> Result<String> {
    Ok(sha(&bytes(path)?))
}
fn write_json(name: &str, v: &Value) -> Result<Vec<u8>> {
    let b = format!("{}\n", serde_json::to_string_pretty(v)?).into_bytes();
    fs::create_dir_all(OUT)?;
    fs::write(Path::new(OUT).join(format!("{name}.json")), &b)?;
    Ok(b)
}
fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn n(v: &Value) -> Option<f64> {
    v.as_f64()
        .or_else(|| v.as_str().and_then(|x| x.parse().ok()))
}
fn oi(v: &Value) -> Option<i64> {
    v.as_i64()
        .or_else(|| v.as_str().and_then(|x| x.parse().ok()))
}
fn arr(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or(&[])
}
fn nullable(x: Option<f64>) -> Value {
    x.map_or(Value::Null, |x| json!(x))
}
fn pearson(a: &[f64], b: &[f64]) -> Option<f64> {
    if a.len() < 2 || a.len() != b.len() {
        return None;
    }
    let am = a.iter().sum::<f64>() / a.len() as f64;
    let bm = b.iter().sum::<f64>() / b.len() as f64;
    let (mut num, mut da, mut db) = (0., 0., 0.);
    for (x, y) in a.iter().zip(b) {
        num += (x - am) * (y - bm);
        da += (x - am).powi(2);
        db += (y - bm).powi(2)
    }
    if da > 0. && db > 0. {
        Some(num / (da * db).sqrt())
    } else {
        None
    }
}

fn phase7() -> Result<()> {
    fs::create_dir_all(OUT)?;
    let mut market_rows = Vec::new();
    let mut series = Vec::new();
    for year in YEARS {
        for market in ["sapporo", "ota"] {
            let table = match (year, market) {
                (2022, "sapporo") => "0002121892",
                (2022, _) => "0002121901",
                (2023, "sapporo") => "0002112446",
                (2023, _) => "0002112455",
                (2024, "sapporo") => "0004036991",
                _ => "0004037000",
            };
            let label = if market == "sapporo" {
                "札幌市中央卸売市場"
            } else {
                "東京都中央卸売市場　大田市場"
            };
            let (obs, meta, product_label, parent, count) = if year == 2024 && market == "sapporo" {
                let v = read(
                    "output/fresh_produce_paper/2024/representative_tables/vegetable_market_sapporo.observations.json",
                )?;
                if s(&v["source"], "table_id") != table {
                    return Err("Sapporo representative capture table id mismatch".into());
                }
                let product = arr(&v["categories"]["cat01"])
                    .iter()
                    .find(|x| s(x, "code") == "1002")
                    .ok_or("daikon product missing")?;
                (
                    arr(&v["observations"]).to_vec(),
                    v["categories"]["cat02"].clone(),
                    s(product, "label").to_owned(),
                    product.get("parent_code").cloned().unwrap_or(Value::Null),
                    oi(&v["observation_count"]).unwrap_or(0),
                )
            } else {
                let prefix = format!("{INPUTS}/{market}_{year}");
                let m = read(format!("{prefix}_metadata.json"))?;
                let o = read(format!("{prefix}_observations.json"))?;
                let md = &m["GET_META_INFO"]["METADATA_INF"];
                let st = &o["GET_STATS_DATA"]["STATISTICAL_DATA"];
                if s(&st["TABLE_INF"], "@id") != table
                    || !s(&st["TABLE_INF"]["TITLE"], "$").contains(if market == "sapporo" {
                        "札幌市中央卸売市場"
                    } else {
                        "東京都中央卸売市場　大田市場"
                    })
                {
                    return Err(format!("{market} {year} table mismatch").into());
                }
                let p = arr(&st["DATA_INF"]["VALUE"]);
                let product = arr(&md["CLASS_INF"]["CLASS_OBJ"])
                    .iter()
                    .find(|x| s(x, "@id") == "cat01")
                    .and_then(|x| arr(&x["CLASS"]).iter().find(|c| s(c, "@code") == "1002"))
                    .ok_or("daikon category missing")?;
                if !s(product, "@name").ends_with("だいこん") || p.len() != 1647 {
                    return Err(format!("{market} {year} incomplete table").into());
                }
                (
                    p.to_vec(),
                    md["CLASS_INF"]["CLASS_OBJ"].clone(),
                    s(product, "@name").into(),
                    product.get("@parentCode").cloned().unwrap_or(Value::Null),
                    oi(&st["RESULT_INF"]["TOTAL_NUMBER"]).unwrap_or(0),
                )
            };
            let measure_classes = if year == 2024 && market == "sapporo" {
                arr(&meta).to_vec()
            } else {
                arr(&meta)
                    .iter()
                    .find(|x| s(x, "@id") == "cat02")
                    .map(|x| arr(&x["CLASS"]).to_vec())
                    .unwrap_or_default()
            };
            let mut measure_names = BTreeMap::new();
            for c in measure_classes {
                measure_names.insert(
                    if year == 2024 && market == "sapporo" {
                        s(&c, "code").to_owned()
                    } else {
                        s(&c, "@code").to_owned()
                    },
                    if year == 2024 && market == "sapporo" {
                        s(&c, "label").to_owned()
                    } else {
                        s(&c, "@name").to_owned()
                    },
                );
            }
            let mut months: BTreeMap<i64, BTreeMap<String, Value>> = BTreeMap::new();
            for (idx, o) in obs.iter().enumerate() {
                let codes = if year == 2024 && market == "sapporo" {
                    &o["source_codes"]
                } else {
                    o
                };
                let cat = if year == 2024 && market == "sapporo" {
                    s(codes, "cat01")
                } else {
                    s(codes, "@cat01")
                };
                if cat != "1002" {
                    continue;
                }
                let mc = if year == 2024 && market == "sapporo" {
                    s(codes, "cat02")
                } else {
                    s(codes, "@cat02")
                };
                let ml = measure_names.get(mc).cloned().unwrap_or_default();
                let label = if year == 2024 && market == "sapporo" {
                    s(&o["source_labels"], "cat02").to_owned()
                } else {
                    ml
                };
                let Some((period, mname)) = label.rsplit_once('_') else {
                    continue;
                };
                let month = match period {
                    "１月" => 1,
                    "２月" => 2,
                    "３月" => 3,
                    "４月" => 4,
                    "５月" => 5,
                    "６月" => 6,
                    "７月" => 7,
                    "８月" => 8,
                    "９月" => 9,
                    "１０月" | "10月" => 10,
                    "１１月" | "11月" => 11,
                    "１２月" | "12月" => 12,
                    _ => continue,
                };
                if !["数量", "価格"].contains(&mname) {
                    continue;
                }
                let raw = if year == 2024 && market == "sapporo" {
                    &o["raw_value"]
                } else {
                    &o["$"]
                };
                let unit = if year == 2024 && market == "sapporo" {
                    &o["unit"]
                } else {
                    &o["@unit"]
                };
                let state = if year == 2024 && market == "sapporo" {
                    s(o, "value_state").to_owned()
                } else {
                    raw_state(raw)
                };
                let pos = if year == 2024 && market == "sapporo" {
                    o["source_position"].clone()
                } else {
                    json!(idx + 1)
                };
                months.entry(month).or_default().insert(
                    mname.into(),
                    json!({"raw":raw,"unit":unit,"state":state,"position":pos,"category_code":mc}),
                );
            }
            if months.len() != 12 || months.values().any(|m| m.len() != 2) {
                return Err(format!("{market} {year} monthly categories incomplete").into());
            }
            for month in 1..=12 {
                let m = &months[&month];
                let a = &m["数量"];
                let b = &m["価格"];
                let aq = n(&a["raw"]);
                let ap = n(&b["raw"]);
                // Market pairs are assembled after both captures have been normalized.
                series.push(json!({"year":year,"month":month,"market":market,"market_label":label,"table_id":table,"product_code":"1002","product_label":product_label,"parent_code":parent,"observation_count":count,"quantity_raw":a["raw"],"quantity_state":a["state"],"quantity_t":aq,"unit_quantity":a["unit"],"quantity_position":a["position"],"price_raw":b["raw"],"price_state":b["state"],"price":ap,"unit_price":b["unit"],"price_position":b["position"]}));
            }
        }
    }
    let mut normalized = BTreeMap::new();
    for r in &series {
        normalized.insert(
            (
                oi(&r["year"]).unwrap(),
                s(r, "market").to_owned(),
                oi(&r["month"]).unwrap(),
            ),
            r.clone(),
        );
    }
    for year in YEARS {
        for month in 1..=12 {
            let a = &normalized[&(year, "sapporo".into(), month)];
            let b = &normalized[&(year, "ota".into(), month)];
            let ap = n(&a["price"]);
            let bp = n(&b["price"]);
            let aq = n(&a["quantity_t"]);
            let bq = n(&b["quantity_t"]);
            market_rows.push(json!({"year":year,"month":month,"item_code":"veg-01","item_label":"だいこん","market_id":"sapporo_central","market_label":a["market_label"],"table_id":a["table_id"],"quantity_t":aq,"quantity_state":a["quantity_state"],"quantity_raw":a["quantity_raw"],"unit_quantity":a["unit_quantity"],"price_yen_per_kg":ap,"price_state":a["price_state"],"price_raw":a["price_raw"],"unit_price":a["unit_price"],"source_position_quantity":a["quantity_position"],"source_position_price":a["price_position"],"ota_market_id":"tokyo_ota_central","ota_market_label":b["market_label"],"ota_table_id":b["table_id"],"ota_quantity_t":bq,"ota_quantity_state":b["quantity_state"],"ota_quantity_raw":b["quantity_raw"],"ota_unit_quantity":b["unit_quantity"],"ota_price_yen_per_kg":bp,"ota_price_state":b["price_state"],"ota_price_raw":b["price_raw"],"ota_unit_price":b["unit_price"],"ota_source_position_quantity":b["quantity_position"],"ota_source_position_price":b["price_position"],"sapporo_item_classification":a["product_label"],"sapporo_item_parent_code":a["parent_code"],"ota_item_classification":b["product_label"],"ota_item_parent_code":b["parent_code"],"price_difference_a_minus_b_yen_per_kg":if let (Some(x),Some(y))=(ap,bp){if x>0.&&y>0.{Some(x-y)}else{None}}else{None},"absolute_log_price_difference":if let (Some(x),Some(y))=(ap,bp){if x>0.&&y>0.{Some((x.ln()-y.ln()).abs())}else{None}}else{None}}));
        }
    }
    let (comparisons, pair_stats) = compare_market_prices(&market_rows);
    let overlap = regional_overlap()?;
    let market_bytes = write_json("phase7_market_monthly", &json!(market_rows))?;
    let comparison_bytes = write_json("phase7_market_comparisons", &json!(comparisons))?;
    let overlap_bytes = write_json("phase7_origin_overlap", &json!(overlap))?;
    let mut input_hashes = Map::new();
    let base_inputs = [
        "output/fresh_produce_paper/2024/representative_tables/vegetable_market_sapporo.observations.json",
        "inspections/fresh_produce_paper/phase7_inputs/capture_manifest.json",
        "output/fresh_produce_paper/2024/longitudinal/origin_shares.json",
        "output/fresh_produce_paper/2024/longitudinal/monthly_indicators.json",
        "output/fresh_produce_paper/2024/longitudinal/manifest.json",
    ];
    for path in base_inputs {
        input_hashes.insert(path.to_owned(), json!(sha_file(path)?));
    }
    for year in YEARS {
        for market in ["sapporo", "ota"] {
            if year == 2024 && market == "sapporo" {
                continue;
            }
            for suffix in ["metadata", "observations"] {
                let p = format!("{INPUTS}/{market}_{year}_{suffix}.json");
                input_hashes.insert(format!("{market}_{year}_{suffix}"), json!(sha_file(p)?));
            }
        }
    }
    let manifest = json!({
        "schema_version":1,"phase":7,"years":YEARS,"item_codes":ITEMS,"primary_regions":REGIONS,
        "market_comparison_status":{"status":"captured_api_pair","candidate_market":"東京都中央卸売市場 大田市場","candidate_table_id":"0004037000","comparison_years":YEARS,"comparison_rows":comparisons.len(),"reason":"Selected by table number, item code/name, units, and common months before pairwise prices."},
        "market_pair_methods":pair_stats,
        "row_counts":{"market_monthly":market_rows.len(),"market_comparisons":comparisons.len(),"market_pair_price_comparable":comparisons.iter().filter(|r|r["price_comparable"]==true).count(),"market_pair_quantity_comparable":comparisons.iter().filter(|r|r["quantity_comparable"]==true).count(),"origin_overlap":overlap.len(),"origin_overlap_eligible":overlap.iter().filter(|r|r["eligible"]==true).count(),"origin_overlap_with_comparable_prices":overlap.iter().filter(|r|r["price_comparable"]==true).count(),"origin_overlap_with_both_eligible_and_prices":overlap.iter().filter(|r|r["eligible"]==true&&r["price_comparable"]==true).count()},
        "input_sha256":input_hashes,"generator_sha256":sha_file("src/modules/projects/fresh_produce_paper/06_market_resilience.rs")?,
        "output_sha256":{"phase7_market_monthly":sha(&market_bytes),"phase7_market_comparisons":sha(&comparison_bytes),"phase7_origin_overlap":sha(&overlap_bytes)},
        "limitations":["Market-specific series are short, and the 2022–2023 captures have not been individually matched to official Excel."]
    });
    fs::write(
        Path::new(OUT).join("phase7_manifest.json"),
        format!("{}\n", serde_json::to_string_pretty(&manifest)?),
    )?;
    println!(
        "{{\"market_monthly\":{},\"market_comparisons\":{},\"origin_overlap\":{}}}",
        market_rows.len(),
        comparisons.len(),
        overlap.len()
    );
    Ok(())
}

fn raw_state(v: &Value) -> String {
    if v.is_null() {
        "not_in_source".into()
    } else {
        match v.as_str().unwrap_or("") {
            "0" => "below_display_unit",
            "-" => "no_fact",
            "…" => "unknown_or_uncollected",
            x if x.parse::<f64>().is_ok() => "reported",
            _ => "special_value",
        }
        .into()
    }
}
fn compare_market_prices(markets: &[Value]) -> (Vec<Value>, Value) {
    let mut rows = Vec::new();
    let (mut a_prices, mut b_prices, mut a_returns, mut b_returns, mut a_yoy, mut b_yoy) = (
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );
    let mut prev: Option<(Option<f64>, Option<f64>)> = None;
    for r in markets {
        let (a, b) = (n(&r["price_yen_per_kg"]), n(&r["ota_price_yen_per_kg"]));
        let (qa, qb) = (n(&r["quantity_t"]), n(&r["ota_quantity_t"]));
        let ok = a.is_some_and(|x| x > 0.) && b.is_some_and(|x| x > 0.);
        if ok {
            a_prices.push(a.unwrap());
            b_prices.push(b.unwrap());
        }
        if let Some((pa, pb)) = prev {
            if ok && pa.is_some_and(|x| x > 0.) && pb.is_some_and(|x| x > 0.) {
                a_returns.push(a.unwrap().ln() - pa.unwrap().ln());
                b_returns.push(b.unwrap().ln() - pb.unwrap().ln());
            }
        }
        rows.push(json!({"year":r["year"],"month":r["month"],"item_code":r["item_code"],"item_label":r["item_label"],"market_a_id":"sapporo_central","market_a_label":"札幌市中央卸売市場","table_a_id":r["table_id"],"market_b_id":"tokyo_ota_central","market_b_label":"東京都中央卸売市場 大田市場","table_b_id":r["ota_table_id"],"quantity_a_t":qa,"quantity_b_t":qb,"quantity_comparable":qa.is_some()&&qb.is_some(),"price_a_yen_per_kg":a,"price_b_yen_per_kg":b,"price_difference_a_minus_b_yen_per_kg":if ok{nullable(Some(a.unwrap()-b.unwrap()))}else{Value::Null},"absolute_log_price_difference":if ok{nullable(Some((a.unwrap().ln()-b.unwrap().ln()).abs()))}else{Value::Null},"price_comparable":ok,"exclusion_reason":if ok{Value::Null}else{json!(format!("nonpositive_or_special_price_{}_{}",s(r,"price_state"),s(r,"ota_price_state")))}}));
        prev = Some((a, b));
    }
    let lookup: BTreeMap<(i64, i64), &Value> = markets
        .iter()
        .map(|r| {
            (
                (oi(&r["year"]).unwrap_or(0), oi(&r["month"]).unwrap_or(0)),
                r,
            )
        })
        .collect();
    for y in [2023, 2024] {
        for m in 1..=12 {
            let c = lookup[&(y, m)];
            let p = lookup[&(y - 1, m)];
            let v = [
                n(&c["price_yen_per_kg"]),
                n(&c["ota_price_yen_per_kg"]),
                n(&p["price_yen_per_kg"]),
                n(&p["ota_price_yen_per_kg"]),
            ];
            if v.iter().all(|x| x.is_some_and(|z| z > 0.)) {
                a_yoy.push(v[0].unwrap().ln() - v[2].unwrap().ln());
                b_yoy.push(v[1].unwrap().ln() - v[3].unwrap().ln());
            }
        }
    }
    let am = month_demeaned(markets, "price_yen_per_kg");
    let bm = month_demeaned(markets, "ota_price_yen_per_kg");
    let stats = json!({"price_level_correlation":pearson(&a_prices,&b_prices),"price_level_n":a_prices.len(),"log_return_correlation":pearson(&a_returns,&b_returns),"log_return_n":a_returns.len(),"same_month_year_over_year_log_change_correlation":pearson(&a_yoy,&b_yoy),"same_month_year_over_year_n":a_yoy.len(),"month_demeaned_log_price_correlation":pearson(&am,&bm),"month_demeaned_log_price_n":am.len(),"market_size_price_stability_status":"descriptive_case_study_only; two markets and three years"});
    (rows, stats)
}
fn month_demeaned(markets: &[Value], field: &str) -> Vec<f64> {
    let mut out = Vec::new();
    for month in 1..=12 {
        let v: Vec<f64> = markets
            .iter()
            .filter(|r| oi(&r["month"]) == Some(month))
            .filter_map(|r| n(&r[field]).filter(|x| *x > 0.).map(f64::ln))
            .collect();
        if !v.is_empty() {
            let mean = v.iter().sum::<f64>() / v.len() as f64;
            for r in markets.iter().filter(|r| oi(&r["month"]) == Some(month)) {
                if let Some(x) = n(&r[field]).filter(|x| *x > 0.) {
                    out.push(x.ln() - mean)
                }
            }
        }
    }
    out
}

fn regional_overlap() -> Result<Vec<Value>> {
    let origins = read(Path::new(OUT).join("origin_shares.json"))?;
    let monthly = read(Path::new(OUT).join("monthly_indicators.json"))?;
    let mut om: BTreeMap<(i64, String, String, i64), BTreeMap<String, Value>> = BTreeMap::new();
    for r in arr(&origins) {
        let y = oi(&r["year"]).unwrap_or(0);
        let item = s(r, "item_code");
        let region = s(r, "region_code");
        if YEARS.contains(&y) && ITEMS.contains(&item) && REGIONS.contains(&region) {
            om.entry((y, item.into(), region.into(), oi(&r["month"]).unwrap_or(0)))
                .or_default()
                .insert(s(r, "origin_code").into(), r.clone());
        }
    }
    let mut mm = BTreeMap::new();
    for r in arr(&monthly) {
        let y = oi(&r["year"]).unwrap_or(0);
        let item = s(r, "item_code");
        let region = s(r, "region_code");
        if YEARS.contains(&y) && ITEMS.contains(&item) && REGIONS.contains(&region) {
            mm.insert(
                (y, item.into(), region.into(), oi(&r["month"]).unwrap_or(0)),
                r.clone(),
            );
        }
    }
    let mut out = Vec::new();
    for y in YEARS {
        for item in ITEMS {
            for month in 1..=12 {
                for i in 0..REGIONS.len() {
                    for j in i + 1..REGIONS.len() {
                        let (a, b) = (REGIONS[i], REGIONS[j]);
                        let key_a = (y, item.to_owned(), a.to_owned(), month);
                        let key_b = (y, item.to_owned(), b.to_owned(), month);
                        let left = om.get(&key_a);
                        let right = om.get(&key_b);
                        let ma = mm.get(&key_a);
                        let mb = mm.get(&key_b);
                        let eligible = ma.is_some_and(|m| m["eligible"] == true)
                            && mb.is_some_and(|m| m["eligible"] == true)
                            && left.is_some_and(|x| !x.is_empty())
                            && right.is_some_and(|x| !x.is_empty());
                        let mut codes = BTreeSet::new();
                        if let Some(l) = left {
                            codes.extend(l.keys().cloned())
                        }
                        if let Some(r) = right {
                            codes.extend(r.keys().cloned())
                        }
                        let overlap = if eligible {
                            Some(
                                codes
                                    .iter()
                                    .map(|c| {
                                        left.unwrap()
                                            .get(c)
                                            .and_then(|v| n(&v["share"]))
                                            .unwrap_or(0.)
                                            .min(
                                                right
                                                    .unwrap()
                                                    .get(c)
                                                    .and_then(|v| n(&v["share"]))
                                                    .unwrap_or(0.),
                                            )
                                    })
                                    .sum::<f64>(),
                            )
                        } else {
                            None
                        };
                        let mut common = Vec::new();
                        if eligible {
                            for code in left
                                .unwrap()
                                .keys()
                                .filter(|c| right.unwrap().contains_key(*c))
                            {
                                let l = &left.unwrap()[code];
                                let r = &right.unwrap()[code];
                                let x = n(&l["share"]).unwrap_or(0.);
                                let z = n(&r["share"]).unwrap_or(0.);
                                common.push(json!({"origin_code":code,"origin_label":l["origin_label"],"share_a":x,"share_b":z,"shared_share":x.min(z)}));
                            }
                            common.sort_by(|a, b| {
                                n(&b["shared_share"])
                                    .partial_cmp(&n(&a["shared_share"]))
                                    .unwrap_or(std::cmp::Ordering::Equal)
                                    .then_with(|| s(a, "origin_label").cmp(s(b, "origin_label")))
                            });
                            common.truncate(5)
                        }
                        let pa = ma.map(|x| n(&x["published_price_yen_per_kg"])).flatten();
                        let pb = mb.map(|x| n(&x["published_price_yen_per_kg"])).flatten();
                        let pok = pa.is_some_and(|x| x > 0.) && pb.is_some_and(|x| x > 0.);
                        let labels = [
                            ("1001", "北海道"),
                            ("1002", "東北"),
                            ("1004", "関東"),
                            ("1006", "北陸"),
                            ("1007", "東海"),
                            ("1008", "近畿"),
                            ("1009", "中国"),
                            ("1010", "四国"),
                            ("1011", "九州"),
                        ];
                        let la = labels.iter().find(|x| x.0 == a).unwrap().1;
                        let lb = labels.iter().find(|x| x.0 == b).unwrap().1;
                        let il = match item {
                            "veg-01" => "だいこん",
                            "veg-03" => "にんじん",
                            "veg-07" => "はくさい",
                            "veg-12" => "キャベツ",
                            "veg-23" => "ブロッコリー",
                            _ => "レタス",
                        };
                        out.push(json!({"year":y,"month":month,"item_code":item,"item_label":il,"region_a_code":a,"region_a_label":la,"region_b_code":b,"region_b_label":lb,"overlap_coefficient":overlap,"eligible":eligible,"unavailable_reason":if eligible{Value::Null}else{json!("one_or_both_regions_fail_phase5_95_percent_quantity_coverage")},"coverage_a_percent":ma.map_or(Value::Null,|x|x["coverage_percent"].clone()),"coverage_b_percent":mb.map_or(Value::Null,|x|x["coverage_percent"].clone()),"quantity_a_t":ma.map_or(Value::Null,|x|x["published_quantity_t"].clone()),"quantity_b_t":mb.map_or(Value::Null,|x|x["published_quantity_t"].clone()),"price_a_yen_per_kg":nullable(pa),"price_b_yen_per_kg":nullable(pb),"price_difference_a_minus_b_yen_per_kg":if pok{nullable(Some(pa.unwrap()-pb.unwrap()))}else{Value::Null},"absolute_log_price_difference":if pok{nullable(Some((pa.unwrap().ln()-pb.unwrap().ln()).abs()))}else{Value::Null},"price_comparable":pok,"common_origins":common,"source_table_a":ma.map_or(Value::Null,|x|x["table_id"].clone()),"source_table_b":mb.map_or(Value::Null,|x|x["table_id"].clone())}));
                    }
                }
            }
        }
    }
    Ok(out)
}

fn phase8() -> Result<()> {
    let origins =
        crate::modules::projects::fresh_produce_paper::longitudinal_supply::load_quantity_rows_2022_2024()?;
    let mut origin_rows: BTreeMap<String, Value> = BTreeMap::new();
    let mut scopes: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for r in origins {
        let year = oi(&r["year"]).unwrap_or(0);
        let item = s(&r, "item_code");
        let region = s(&r, "region_code");
        let month = oi(&r["month"]).unwrap_or(0);
        let origin = s(&r, "origin_code");
        if !YEARS.contains(&year)
            || !ITEMS.contains(&item)
            || !REGIONS.contains(&region)
            || month < 1
            || month > 12
        {
            continue;
        }
        let key = origin_key(year, item, region, month, origin);
        scopes
            .entry(scope_key(year, item, region, month))
            .or_default()
            .insert(origin.to_owned());
        let mut row = r.clone();
        if row["value_state"] == "below_display_unit" || row["value_state"] == "no_fact" {
            row["quantity_t"] = json!(0.0);
        }
        origin_rows.insert(key, row);
    }
    let monthly = read(Path::new(OUT).join("monthly_indicators.json"))?;
    let mut month_rows = BTreeMap::new();
    for r in arr(&monthly) {
        let y = oi(&r["year"]).unwrap_or(0);
        let item = s(&r, "item_code");
        let region = s(&r, "region_code");
        let m = oi(&r["month"]).unwrap_or(0);
        if YEARS.contains(&y) && REGIONS.contains(&region) && ITEMS.contains(&item) {
            month_rows.insert(scope_key(y, item, region, m), r.clone());
        }
    }
    let mut rows = Vec::new();
    for year in YEARS {
        for item in ITEMS {
            for region in REGIONS {
                for month in 1..=12 {
                    rows.push(build_baseline(
                        year,
                        item,
                        region,
                        month,
                        &origin_rows,
                        &scopes,
                        &month_rows,
                    ));
                }
            }
        }
    }
    let mut events = Vec::new();
    let mut sensitivity_events = Vec::new();
    for row in &rows {
        for decline in [0.1, 0.2, 0.3] {
            for min_share in [0., 0.05, 0.1] {
                if let Some(event) = event_metrics(row, decline, min_share) {
                    if decline == 0.2 && min_share == 0.05 {
                        events.push(event.clone());
                    }
                    sensitivity_events.push(event);
                }
            }
        }
    }
    let sensitivity = summarize_sensitivity(&rows, &sensitivity_events);
    let recovery = build_recovery(&rows);
    let overlap = read(Path::new(OUT).join("phase7_origin_overlap.json"))?;
    let pairs = selected_pairs(arr(&overlap));
    let pair_rows = build_pair_rows(&rows, &month_rows, &pairs);
    let scenarios = build_scenarios(&rows);
    let hand = json!({"target_origin_decline_t":100,"other_origin_changes_t":[80,-20],"gross_complement_rate":0.8,"net_complement_rate":0.6,"comparison_supply_change_t":-40});
    let monthly_clean: Vec<Value> = rows
        .iter()
        .map(|r| {
            let mut x = r.clone();
            x.as_object_mut().map(|o| o.remove("_origins"));
            x
        })
        .collect();
    let blobs = [
        (
            "phase8_monthly_resilience",
            write_json("phase8_monthly_resilience", &json!(monthly_clean))?,
        ),
        (
            "phase8_decline_events",
            write_json("phase8_decline_events", &json!(events))?,
        ),
        (
            "phase8_event_sensitivity",
            write_json("phase8_event_sensitivity", &json!(sensitivity))?,
        ),
        (
            "phase8_recovery_episodes",
            write_json("phase8_recovery_episodes", &json!(recovery))?,
        ),
        (
            "phase8_region_pairs",
            write_json("phase8_region_pairs", &json!(pair_rows))?,
        ),
        (
            "phase8_scenarios",
            write_json("phase8_scenarios", &json!(scenarios))?,
        ),
    ];
    let mut hashes = Map::new();
    for (name, data) in &blobs {
        hashes.insert((*name).to_owned(), json!(sha(data)));
    }
    let phase5_manifest_path = Path::new(OUT).join("manifest.json");
    let phase5_manifest = read(&phase5_manifest_path)?;
    let mut input_hashes = Map::new();
    input_hashes.insert(
        "phase5_manifest".to_owned(),
        json!(sha_file(&phase5_manifest_path)?),
    );
    let monthly_path = Path::new(OUT).join("monthly_indicators.json");
    input_hashes.insert(
        "longitudinal_supply_monthly_indicators".to_owned(),
        json!(sha_file(&monthly_path)?),
    );
    let overlap_path = Path::new(OUT).join("phase7_origin_overlap.json");
    input_hashes.insert(
        "phase7_origin_overlap".to_owned(),
        json!(sha_file(&overlap_path)?),
    );
    for entry in arr(&phase5_manifest["inputs"]) {
        if YEARS.contains(&oi(&entry["year"]).unwrap_or(0))
            && ITEMS.contains(&s(entry, "item_code"))
        {
            let rel = s(entry, "compressed_path");
            if !rel.is_empty() {
                input_hashes.insert(
                    format!(
                        "phase5_capture_{}_{}",
                        s(entry, "item_code"),
                        oi(&entry["year"]).unwrap_or(0)
                    ),
                    json!(sha_file(rel)?),
                );
            }
        }
    }
    for item in ITEMS {
        let path =
            format!("output/fresh_produce_paper/2024/vegetable_origin/{item}.observations.json");
        input_hashes.insert(
            format!("phase2_observations_{item}_2024"),
            json!(sha_file(path)?),
        );
    }
    let generator_hash = sha_file("src/modules/projects/fresh_produce_paper/06_market_resilience.rs")?;
    let summary = json!({"schema_version":1,"phase":8,"years":YEARS,"item_codes":ITEMS,"primary_regions":REGIONS,"baseline":{"method":"leave-one-year-out same-calendar-month median of the other two years","reference_year_count":2,"reference_years_by_target_year":{"2022":[2023,2024],"2023":[2022,2024],"2024":[2022,2023]},"coverage_threshold_percent":95.0},"hand_calculation":hand,"row_counts":{"monthly_resilience":rows.len(),"eligible_monthly_resilience":rows.iter().filter(|r|r["eligible"]==true).count(),"primary_decline_event_months":events.len(),"primary_decline_origins":events.iter().map(|r|arr(&r["event_origins"]).len()).sum::<usize>(),"event_sensitivity_rows":sensitivity.len(),"recovery_episodes":recovery.len(),"region_pair_months":pair_rows.len(),"scenario_rows":scenarios.len()},"event_sensitivity":sensitivity,"selected_region_pairs":pairs,"input_sha256":input_hashes,"generator_sha256":generator_hash,"output_sha256":hashes,"limitations":["Three annual reference points are a short descriptive baseline; they are not long-run normal supply.","Observed increases in other origins do not establish causal substitution."]});
    fs::write(
        Path::new(OUT).join("phase8_manifest.json"),
        format!("{}\n", serde_json::to_string_pretty(&summary)?),
    )?;
    println!("{}", serde_json::to_string(&summary["row_counts"])?);
    Ok(())
}

fn origin_key(y: i64, item: &str, region: &str, m: i64, origin: &str) -> String {
    format!("{y}|{item}|{region}|{m}|{origin}")
}
fn scope_key(y: i64, item: &str, region: &str, m: i64) -> String {
    format!("{y}|{item}|{region}|{m}")
}
fn med2(a: f64, b: f64) -> f64 {
    (a + b) / 2.
}
fn region_label(code: &str) -> &'static str {
    match code {
        "1001" => "北海道",
        "1002" => "東北",
        "1004" => "関東",
        "1006" => "北陸",
        "1007" => "東海",
        "1008" => "近畿",
        "1009" => "中国",
        "1010" => "四国",
        _ => "九州",
    }
}
fn build_baseline(
    year: i64,
    item: &str,
    region: &str,
    month: i64,
    origins: &BTreeMap<String, Value>,
    scopes: &BTreeMap<String, BTreeSet<String>>,
    monthly: &BTreeMap<String, Value>,
) -> Value {
    let refs: Vec<i64> = YEARS.into_iter().filter(|y| *y != year).collect();
    let years = std::iter::once(year)
        .chain(refs.iter().copied())
        .collect::<Vec<_>>();
    let periods: Vec<Option<&Value>> = years
        .iter()
        .map(|y| monthly.get(&scope_key(*y, item, region, month)))
        .collect();
    let coverage_ok = periods.iter().all(|p| {
        p.is_some_and(|r| {
            n(&r["published_quantity_t"]).is_some()
                && n(&r["coverage_percent"]).unwrap_or(0.) >= 95.
        })
    });
    let public_refs: Vec<f64> = periods
        .iter()
        .skip(1)
        .filter_map(|p| {
            p.and_then(|r| n(&r["published_quantity_t"]))
                .filter(|x| *x > 0.)
        })
        .collect();
    let public_baseline = if public_refs.len() == 2 {
        Some(med2(public_refs[0], public_refs[1]))
    } else {
        None
    };
    let actual = periods[0].and_then(|r| n(&r["published_quantity_t"]));
    let mut union = BTreeSet::new();
    for y in &years {
        if let Some(v) = scopes.get(&scope_key(*y, item, region, month)) {
            union.extend(v.iter().cloned());
        }
    }
    let mut by_origin = Map::new();
    let mut excluded = Vec::new();
    let mut base_sum = 0.;
    let mut actual_sum = 0.;
    let mut excluded_counts: BTreeMap<String, usize> = BTreeMap::new();
    for origin in union {
        let cells: Vec<Option<&Value>> = years
            .iter()
            .map(|y| origins.get(&origin_key(*y, item, region, month, &origin)))
            .collect();
        let label = cells
            .iter()
            .flatten()
            .next()
            .map(|r| s(r, "origin_label"))
            .unwrap_or(&origin)
            .to_owned();
        let states: Vec<Value> = cells
            .iter()
            .map(|c| c.map_or(json!("missing"), |r| r["value_state"].clone()))
            .collect();
        let raws: Vec<Value> = cells
            .iter()
            .map(|c| c.map_or(Value::Null, |r| r["raw_value"].clone()))
            .collect();
        let reason = if !coverage_ok {
            Some(
                "target_or_reference_month_below_95_percent_longitudinal_supply_coverage_or_missing_public_quantity",
            )
        } else if cells.iter().any(Option::is_none) {
            Some("missing_origin_observation_in_target_or_reference_year")
        } else if cells
            .iter()
            .flatten()
            .any(|r| r["value_state"] == "unknown_or_uncollected" || n(&r["quantity_t"]).is_none())
        {
            Some("unknown_or_uncollected_quantity_in_target_or_reference_year")
        } else if cells
            .iter()
            .flatten()
            .any(|r| !["reported", "below_display_unit", "no_fact"].contains(&s(r, "value_state")))
        {
            Some("unsupported_quantity_state")
        } else {
            None
        };
        if let Some(reason) = reason {
            *excluded_counts.entry(reason.into()).or_default() += 1;
            excluded.push(json!({"origin_code":origin,"origin_label":label,"reason":reason,"states":states,"raw_values":raws}));
            continue;
        }
        let qs: Vec<f64> = cells
            .iter()
            .map(|c| n(&c.unwrap()["quantity_t"]).unwrap_or(0.))
            .collect();
        let b = med2(qs[1], qs[2]);
        let a = qs[0];
        base_sum += b;
        actual_sum += a;
        let mut vals = Map::new();
        for (i, y) in refs.iter().enumerate() {
            vals.insert(y.to_string(), json!(qs[i + 1]));
        }
        let mut state_map = Map::new();
        let mut raw_map = Map::new();
        for (i, y) in refs.iter().enumerate() {
            state_map.insert(y.to_string(), cells[i + 1].unwrap()["value_state"].clone());
            raw_map.insert(y.to_string(), cells[i + 1].unwrap()["raw_value"].clone());
        }
        by_origin.insert(origin.clone(),json!({"origin_code":origin,"origin_label":label,"baseline_quantity_t":b,"actual_quantity_t":a,"baseline_year_values_t":vals,"reference_years":refs,"target_state":cells[0].unwrap()["value_state"],"target_raw_value":cells[0].unwrap()["raw_value"],"reference_states":state_map,"reference_raw_values":raw_map}));
    }
    for (_, o) in by_origin.iter_mut() {
        let b = n(&o["baseline_quantity_t"]).unwrap_or(0.);
        let a = n(&o["actual_quantity_t"]).unwrap_or(0.);
        o["baseline_share"] = if base_sum > 0. {
            json!(b / base_sum)
        } else {
            Value::Null
        };
        o["decline_quantity_t"] = json!(b - a);
        o["decline_rate"] = if b > 0. {
            json!((b - a) / b)
        } else {
            Value::Null
        };
    }
    let eligible = coverage_ok && public_baseline.is_some() && !by_origin.is_empty();
    let unavailable = if !coverage_ok {
        Some(
            "target_or_reference_month_below_95_percent_longitudinal_supply_coverage_or_missing_public_quantity",
        )
    } else if public_baseline.is_none() {
        Some("two_positive_reference_year_public_quantities_required")
    } else if by_origin.is_empty() {
        Some("no_origin_observations_aligned_across_target_and_both_reference_years")
    } else {
        None
    };
    let states = ["reported", "below_display_unit", "no_fact"];
    let counts: Map<String, Value> = states
        .iter()
        .map(|st| {
            (
                st.to_string(),
                json!(
                    by_origin
                        .values()
                        .filter(|r| s(r, "target_state") == *st)
                        .count()
                ),
            )
        })
        .collect();
    let mut primary_exclusions: BTreeMap<String, usize> = BTreeMap::new();
    if eligible {
        for o in by_origin.values() {
            let b = n(&o["baseline_quantity_t"]).unwrap_or(0.);
            let share = n(&o["baseline_share"]);
            let rate = n(&o["decline_rate"]);
            let reason = if b <= 0. {
                Some("nonpositive_baseline_quantity")
            } else if share.is_none_or(|x| x < 0.05) {
                Some("baseline_share_below_5_percent")
            } else if rate.is_none_or(|x| x < 0.2) {
                Some("decline_below_20_percent")
            } else {
                None
            };
            *primary_exclusions
                .entry(reason.unwrap_or("qualifies_for_primary_event").to_owned())
                .or_default() += 1;
        }
    }
    let p0 = periods[0];
    json!({"year":year,"item_code":item,"region_code":region,"region_label":region_label(region),"month":month,"reference_years":refs,"target_published_quantity_t":actual,"reference_published_quantities_t":{refs[0].to_string():periods[1].map_or(Value::Null,|r|r["published_quantity_t"].clone()),refs[1].to_string():periods[2].map_or(Value::Null,|r|r["published_quantity_t"].clone())},"baseline_published_quantity_t":public_baseline,"public_quantity_ratio":if actual.is_some()&&public_baseline.is_some_and(|x|x!=0.){json!(actual.unwrap()/public_baseline.unwrap())}else{Value::Null},"target_coverage_percent":p0.map_or(Value::Null,|r|r["coverage_percent"].clone()),"reference_coverage_percent":{refs[0].to_string():periods[1].map_or(Value::Null,|r|r["coverage_percent"].clone()),refs[1].to_string():periods[2].map_or(Value::Null,|r|r["coverage_percent"].clone())},"target_origin_quantity_sum_t":p0.map_or(Value::Null,|r|r["origin_quantity_sum_t"].clone()),"coverage_eligible":coverage_ok,"eligible":eligible,"unavailable_reason":unavailable,"aligned_origin_count":by_origin.len(),"excluded_origin_count":excluded.len(),"aligned_baseline_origin_quantity_t":base_sum,"aligned_actual_origin_quantity_t":actual_sum,"origin_quantity_ratio":if base_sum>0.{json!(actual_sum/base_sum)}else{Value::Null},"special_state_counts":counts,"primary_event_exclusion_counts":primary_exclusions,"excluded_origins":excluded,"_origins":by_origin})
}

fn event_metrics(row: &Value, decline: f64, min_share: f64) -> Option<Value> {
    if row["eligible"] != true {
        return None;
    }
    let origins = row["_origins"].as_object()?;
    let mut targets = Vec::new();
    let mut excluded: BTreeMap<String, usize> = BTreeMap::new();
    for o in origins.values() {
        let b = n(&o["baseline_quantity_t"]).unwrap_or(0.);
        let share = n(&o["baseline_share"]);
        let rate = n(&o["decline_rate"]);
        let mut reasons = Vec::new();
        if b <= 0. {
            reasons.push("nonpositive_baseline_quantity")
        }
        if share.is_none_or(|x| x < min_share) {
            reasons.push("baseline_share_below_minimum")
        }
        if rate.is_none_or(|x| x < decline) {
            reasons.push("decline_below_threshold")
        }
        if reasons.is_empty() {
            targets.push(o.clone())
        } else {
            for r in reasons {
                *excluded.entry(r.into()).or_default() += 1;
            }
        }
    }
    if targets.is_empty() {
        return None;
    }
    targets.sort_by(|a, b| {
        n(&b["decline_quantity_t"])
            .unwrap_or(0.)
            .total_cmp(&n(&a["decline_quantity_t"]).unwrap_or(0.))
            .then_with(|| s(a, "origin_label").cmp(s(b, "origin_label")))
    });
    let ids: BTreeSet<String> = targets
        .iter()
        .map(|o| s(o, "origin_code").to_owned())
        .collect();
    let decline_t = targets
        .iter()
        .map(|o| n(&o["decline_quantity_t"]).unwrap_or(0.))
        .sum::<f64>();
    let mut gross = 0.;
    let mut net = 0.;
    for (id, o) in origins {
        if !ids.contains(id) {
            let d = n(&o["actual_quantity_t"]).unwrap_or(0.)
                - n(&o["baseline_quantity_t"]).unwrap_or(0.);
            gross += d.max(0.);
            net += d;
        }
    }
    let ratio = n(&row["public_quantity_ratio"]);
    Some(
        json!({"event_key":format!("{}:{}:{}:{}:{}:{}",oi(&row["year"]).unwrap_or(0),s(row,"item_code"),s(row,"region_code"),oi(&row["month"]).unwrap_or(0),(decline*100.)as i64,(min_share*100.)as i64),"year":row["year"],"item_code":row["item_code"],"region_code":row["region_code"],"region_label":row["region_label"],"month":row["month"],"decline_threshold_percent":decline*100.,"minimum_baseline_share_percent":min_share*100.,"reference_years":row["reference_years"],"coverage_percent":row["target_coverage_percent"],"event_origin_count":targets.len(),"event_origins":targets,"non_event_origin_exclusion_counts":excluded,"target_origin_decline_t":decline_t,"gross_complement_increase_t":gross,"net_complement_change_t":net,"gross_complement_rate":if decline_t>0.{json!(gross/decline_t)}else{Value::Null},"net_complement_rate":if decline_t>0.{json!(net/decline_t)}else{Value::Null},"origin_quantity_retention_rate":row["origin_quantity_ratio"],"region_quantity_retention_rate":ratio,"region_below_90":ratio.map_or(Value::Null,|x|json!(x<0.9)),"region_below_95":ratio.map_or(Value::Null,|x|json!(x<0.95)),"region_below_100":ratio.map_or(Value::Null,|x|json!(x<1.0)),"aligned_origin_count":row["aligned_origin_count"],"excluded_origin_count":row["excluded_origin_count"],"excluded_origins":row["excluded_origins"],"regional_shortage_despite_origin_event":ratio.map_or(Value::Null,|x|json!(x<0.95))}),
    )
}

fn mean(v: &[f64]) -> Option<f64> {
    if v.is_empty() {
        None
    } else {
        Some(v.iter().sum::<f64>() / v.len() as f64)
    }
}
fn median(v: &[f64]) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    let mut x = v.to_vec();
    x.sort_by(f64::total_cmp);
    Some(if x.len() % 2 == 0 {
        (x[x.len() / 2 - 1] + x[x.len() / 2]) / 2.
    } else {
        x[x.len() / 2]
    })
}
fn summarize_sensitivity(rows: &[Value], events: &[Value]) -> Vec<Value> {
    let mut out = Vec::new();
    for decline in [10., 20., 30.] {
        for share in [0., 5., 10.] {
            let es: Vec<&Value> = events
                .iter()
                .filter(|e| {
                    n(&e["decline_threshold_percent"]) == Some(decline)
                        && n(&e["minimum_baseline_share_percent"]) == Some(share)
                })
                .collect();
            let gross: Vec<f64> = es
                .iter()
                .filter_map(|e| n(&e["gross_complement_rate"]))
                .collect();
            let net: Vec<f64> = es
                .iter()
                .filter_map(|e| n(&e["net_complement_rate"]))
                .collect();
            let keep: Vec<f64> = es
                .iter()
                .filter_map(|e| n(&e["origin_quantity_retention_rate"]))
                .collect();
            out.push(json!({"decline_threshold_percent":decline,"minimum_baseline_share_percent":share,"eligible_months":rows.iter().filter(|r|r["eligible"]==true).count(),"event_months":es.len(),"event_origin_count":es.iter().map(|e|arr(&e["event_origins"]).len()).sum::<usize>(),"region_quantity_maintained_95_event_months":es.iter().filter(|e|n(&e["region_quantity_retention_rate"]).is_some_and(|x|x>=0.95)).count(),"mean_gross_complement_rate":mean(&gross),"median_gross_complement_rate":median(&gross),"mean_net_complement_rate":mean(&net),"median_net_complement_rate":median(&net),"mean_origin_quantity_retention_rate":mean(&keep),"median_origin_quantity_retention_rate":median(&keep)}));
        }
    }
    out
}

fn build_recovery(rows: &[Value]) -> Vec<Value> {
    let mut map: BTreeMap<(String, String, i64), BTreeMap<i64, &Value>> = BTreeMap::new();
    for r in rows {
        map.entry((
            s(r, "item_code").into(),
            s(r, "region_code").into(),
            oi(&r["year"]).unwrap_or(0),
        ))
        .or_default()
        .insert(oi(&r["month"]).unwrap_or(0), r);
    }
    let mut out = Vec::new();
    for ((item, region, year), months) in map {
        let mut m = 1;
        while m <= 12 {
            let Some(startrow) = months.get(&m) else {
                m += 1;
                continue;
            };
            let ratio = n(&startrow["public_quantity_ratio"]);
            if startrow["eligible"] != true || ratio.is_none_or(|x| x >= 0.95) {
                m += 1;
                continue;
            }
            let start = m;
            let mut follow = Vec::new();
            while m <= 12 {
                let Some(r) = months.get(&m) else { break };
                let x = n(&r["public_quantity_ratio"]);
                if r["eligible"] != true || x.is_none() {
                    break;
                }
                follow.push(*r);
                m += 1;
            }
            if follow.is_empty() {
                m = start + 1;
                continue;
            }
            let last = oi(&follow.last().unwrap()["month"]).unwrap_or(start);
            let first_95 = follow
                .iter()
                .skip(1)
                .find(|r| n(&r["public_quantity_ratio"]).is_some_and(|x| x >= 0.95))
                .and_then(|r| oi(&r["month"]));
            let mut rec = Map::new();
            for threshold in [0.9, 0.95, 1.0] {
                let found = follow
                    .iter()
                    .skip(1)
                    .find(|r| n(&r["public_quantity_ratio"]).is_some_and(|x| x >= threshold));
                let key = ((threshold * 100.) as i64).to_string();
                if let Some(r) = found {
                    let rm = oi(&r["month"]).unwrap_or(start);
                    let next = months.get(&(rm + 1));
                    rec.insert(key,json!({"status":"recovered","month":rm,"months_to_recovery":rm-start,"sustained_next_month":next.and_then(|z|n(&z["public_quantity_ratio"])).map(|x|x>=threshold)}));
                } else {
                    let next = months.get(&(last + 1));
                    let reason = if last == 12 {
                        "year_end"
                    } else if next.is_none_or(|r| r["eligible"] != true) {
                        "missing_or_ineligible_followup"
                    } else {
                        "not_recovered_by_observation_end"
                    };
                    rec.insert(key,json!({"status":"censored","month":null,"months_to_recovery":null,"sustained_next_month":null,"censor_reason":reason}));
                }
            }
            let shortage_rows: Vec<&&Value> = follow
                .iter()
                .filter(|r| {
                    first_95.is_none_or(|rec_month| oi(&r["month"]).unwrap_or(0) <= rec_month)
                })
                .collect();
            let shortage = shortage_rows
                .iter()
                .filter_map(|r| {
                    Some((
                        n(&r["baseline_published_quantity_t"])?,
                        n(&r["target_published_quantity_t"])?,
                    ))
                })
                .map(|(b, a)| (b - a).max(0.))
                .sum::<f64>();
            let shortage_through = first_95.unwrap_or(last);
            out.push(json!({"episode_key":format!("{year}:{item}:{region}:{start}"),"year":year,"item_code":item,"region_code":region,"region_label":region_label(&region),"start_month":start,"trigger_threshold_percent":95,"reference_years":startrow["reference_years"],"start_public_quantity_t":startrow["target_published_quantity_t"],"start_baseline_quantity_t":startrow["baseline_published_quantity_t"],"start_ratio":startrow["public_quantity_ratio"],"observed_through_month":last,"shortage_through_month":shortage_through,"cumulative_shortage_t_until_95_recovery_or_censor":shortage,"recovery_thresholds":rec,"censored_at_calendar_year_end":last==12&&rec["95"]["status"]=="censored","censor_reason":if rec["95"]["status"]=="censored"{rec["95"]["censor_reason"].clone()}else{Value::Null}}));
            m = first_95.map_or(last + 1, |x| x + 1);
        }
    }
    out
}

fn selected_pairs(overlap: &[Value]) -> Vec<Value> {
    let mut m: BTreeMap<(String, String), Vec<f64>> = BTreeMap::new();
    let mut labels = BTreeMap::new();
    for r in overlap {
        if r["eligible"] == true {
            if let Some(x) = n(&r["overlap_coefficient"]) {
                let k = (s(r, "region_a_code").into(), s(r, "region_b_code").into());
                m.entry(k.clone()).or_default().push(x);
                labels.insert(
                    k,
                    (
                        s(r, "region_a_label").to_owned(),
                        s(r, "region_b_label").to_owned(),
                    ),
                );
            }
        }
    }
    let mut ranked: Vec<_> = m
        .iter()
        .filter_map(|(k, v)| mean(v).map(|a| (a, k.clone(), labels[k].clone())))
        .collect();
    ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut out = Vec::new();
    for (kind, option) in [
        ("high", ranked.first()),
        ("high", ranked.get(1)),
        ("low", ranked.last()),
    ] {
        if let Some((m, k, names)) = option {
            out.push(json!({"pair_type":kind,"mean_phase7_overlap":m,"region_a_code":k.0,"region_a_label":names.0,"region_b_code":k.1,"region_b_label":names.1}));
        }
    }
    out
}

fn build_pair_rows(
    rows: &[Value],
    monthly: &BTreeMap<String, Value>,
    pairs: &[Value],
) -> Vec<Value> {
    let lookup: BTreeMap<String, &Value> = rows
        .iter()
        .map(|r| {
            (
                scope_key(
                    oi(&r["year"]).unwrap_or(0),
                    s(r, "item_code"),
                    s(r, "region_code"),
                    oi(&r["month"]).unwrap_or(0),
                ),
                r,
            )
        })
        .collect();
    let mut out = Vec::new();
    for p in pairs {
        let a = s(p, "region_a_code");
        let b = s(p, "region_b_code");
        for y in YEARS {
            for item in ITEMS {
                for m in 1..=12 {
                    let Some(l) = lookup.get(&scope_key(y, item, a, m)) else {
                        continue;
                    };
                    let Some(r) = lookup.get(&scope_key(y, item, b, m)) else {
                        continue;
                    };
                    let lo = l["_origins"].as_object().unwrap();
                    let ro = r["_origins"].as_object().unwrap();
                    let eligible = l["eligible"] == true && r["eligible"] == true;
                    let mut shared = Vec::new();
                    for (code, x) in lo {
                        if let Some(z) = ro.get(code) {
                            let sa = n(&x["baseline_share"]).unwrap_or(0.);
                            let sb = n(&z["baseline_share"]).unwrap_or(0.);
                            shared.push(json!({"origin_code":code,"origin_label":x["origin_label"],"baseline_share_a":sa,"baseline_share_b":sb,"shared_baseline_share":sa.min(sb),"declined_20_percent_a":sa>=0.05&&n(&x["decline_rate"]).unwrap_or(0.)>=0.2,"declined_20_percent_b":sb>=0.05&&n(&z["decline_rate"]).unwrap_or(0.)>=0.2,"quantity_a_t":x["actual_quantity_t"],"quantity_b_t":z["actual_quantity_t"],"baseline_quantity_a_t":x["baseline_quantity_t"],"baseline_quantity_b_t":z["baseline_quantity_t"]}));
                        }
                    }
                    let both = shared
                        .iter()
                        .filter(|x| {
                            x["declined_20_percent_a"] == true && x["declined_20_percent_b"] == true
                        })
                        .count();
                    shared.sort_by(|x, y| {
                        n(&y["shared_baseline_share"])
                            .partial_cmp(&n(&x["shared_baseline_share"]))
                            .unwrap_or(std::cmp::Ordering::Equal)
                    });
                    let display:Vec<Value>=shared.iter().take(5).map(|x|json!({"origin_code":x["origin_code"],"origin_label":x["origin_label"],"baseline_share_a":x["baseline_share_a"],"baseline_share_b":x["baseline_share_b"],"shared_baseline_share":x["shared_baseline_share"],"declined_20_percent_a":x["declined_20_percent_a"],"declined_20_percent_b":x["declined_20_percent_b"]})).collect();
                    let ra = n(&l["public_quantity_ratio"]);
                    let rb = n(&r["public_quantity_ratio"]);
                    let ma = monthly.get(&scope_key(y, item, a, m));
                    let mb = monthly.get(&scope_key(y, item, b, m));
                    out.push(json!({"year":y,"item_code":item,"month":m,"pair_type":p["pair_type"],"region_a_code":a,"region_a_label":p["region_a_label"],"region_b_code":b,"region_b_label":p["region_b_label"],"mean_phase7_overlap":p["mean_phase7_overlap"],"eligible":eligible,"baseline_overlap_coefficient":if eligible{Some(shared.iter().map(|x|n(&x["shared_baseline_share"]).unwrap_or(0.)).sum::<f64>())}else{None},"public_quantity_ratio_a":ra,"public_quantity_ratio_b":rb,"public_both_below_95_percent":if eligible{Some(ra.is_some_and(|x|x<0.95)&&rb.is_some_and(|x|x<0.95))}else{None},"public_quantity_a_t":ma.map_or(Value::Null,|x|x["published_quantity_t"].clone()),"public_quantity_b_t":mb.map_or(Value::Null,|x|x["published_quantity_t"].clone()),"common_origins":display,"common_origin_count":shared.len(),"common_origins_declined_20_percent_in_both_regions":both}));
                }
            }
        }
    }
    out
}

fn build_scenarios(rows: &[Value]) -> Vec<Value> {
    let find = |region: &str| {
        rows.iter().find(|r| {
            r["year"] == 2024
                && r["item_code"] == "veg-01"
                && r["region_code"] == region
                && r["month"] == 2
        })
    };
    let (Some(a), Some(b)) = (find("1007"), find("1008")) else {
        return Vec::new();
    };
    let (Some(ao), Some(bo)) = (a["_origins"].as_object(), b["_origins"].as_object()) else {
        return Vec::new();
    };
    let mut best: Option<(f64, String, &Value)> = None;
    for (code, x) in ao {
        if let Some(y) = bo.get(code) {
            if n(&x["baseline_quantity_t"]).unwrap_or(0.) > 0.
                && n(&y["baseline_quantity_t"]).unwrap_or(0.) > 0.
            {
                let overlap = n(&x["baseline_share"])
                    .unwrap_or(0.)
                    .min(n(&y["baseline_share"]).unwrap_or(0.));
                if best.as_ref().is_none_or(|v| overlap > v.0) {
                    best = Some((overlap, code.clone(), x));
                }
            }
        }
    }
    let Some((_, code, _origin)) = best else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (region, label, row) in [("1007", "東海", a), ("1008", "近畿", b)] {
        let Some(o) = row["_origins"].get(&code) else {
            continue;
        };
        if row["eligible"] != true {
            continue;
        }
        for shock in [20., 50., 100.] {
            out.push(json!({"scenario":format!("2024年2月だいこん・東海–近畿・{}の表示数量を仮想的に減少",s(o,"origin_label")),"year":2024,"month":2,"item_code":"veg-01","region_code":region,"region_label":label,"origin_code":code,"origin_label":o["origin_label"],"origin_baseline_share":o["baseline_share"],"assumed_origin_quantity_reduction_percent":shock,"direct_region_quantity_reduction_percent":n(&o["baseline_share"]).unwrap_or(0.)*shock,"baseline_years":row["reference_years"],"assumptions":"Static sensitivity only; holds other origins, demand, prices, and routes fixed, with no substitution."}));
        }
    }
    out
}
