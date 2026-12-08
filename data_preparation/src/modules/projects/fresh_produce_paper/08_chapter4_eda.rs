//! Chapter 4 whole-universe eligibility, sensitivity and exploratory case selection.
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, error::Error, fs, path::Path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const OUT: &str = "output/fresh_produce_paper/2024/indicators";
const THRESHOLDS: [f64; 3] = [90.0, 95.0, 99.0];
type Key = (String, String, u64);

fn read(path: &Path) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}
fn write(path: &Path, value: &Value) -> Result<()> {
    fs::write(path, format!("{}\n", serde_json::to_string_pretty(value)?))?;
    Ok(())
}
fn sha(path: &Path) -> Result<String> {
    Ok(format!("{:x}", Sha256::digest(fs::read(path)?)))
}
fn num(row: &Value, key: &str) -> Option<f64> {
    row[key].as_f64()
}
fn eligible(row: &Value, threshold: f64) -> bool {
    num(row, "published_quantity_t").is_some_and(|x| x > 0.0)
        && num(row, "origin_quantity_sum_t").is_some_and(|x| x > 0.0)
        && num(row, "origin_quantity_coverage_percent").is_some_and(|x| x >= threshold)
}
fn quantile(values: &[f64], p: f64) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let pos = (sorted.len() - 1) as f64 * p;
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    Some(sorted[lo] + (sorted[hi] - sorted[lo]) * (pos - lo as f64))
}
fn stats(values: &[f64]) -> Value {
    json!({"n":values.len(),"mean":if values.is_empty(){Value::Null}else{json!(values.iter().sum::<f64>()/values.len() as f64)},
        "median":quantile(values,0.5),"q1":quantile(values,0.25),"q3":quantile(values,0.75)})
}
fn reason_counts(rows: &[&Value], threshold: f64) -> Value {
    let mut counts = BTreeMap::<String, usize>::new();
    for row in rows {
        if eligible(row, threshold) {
            continue;
        }
        let reason = if num(row, "published_quantity_t").is_none_or(|x| x <= 0.0) {
            "published_quantity_not_positive_numeric"
        } else if num(row, "origin_quantity_sum_t").is_none_or(|x| x <= 0.0) {
            "observed_origin_sum_not_positive"
        } else if num(row, "origin_quantity_coverage_percent").is_none() {
            "coverage_unavailable"
        } else {
            "coverage_below_threshold"
        };
        *counts.entry(reason.to_owned()).or_default() += 1;
    }
    serde_json::to_value(counts).unwrap_or(json!({}))
}

pub fn run() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = root.join(OUT);
    let mut catalog = read(&out.join("catalog.json"))?;
    let monthly_value = read(&out.join("monthly_indicators.json"))?;
    let shares_value = read(&out.join("origin_shares.json"))?;
    let rows: Vec<&Value> = monthly_value
        .as_array()
        .ok_or("monthly indicators missing")?
        .iter()
        .filter(|r| r["region_is_subset"] != true)
        .collect();
    let share_rows = shares_value.as_array().ok_or("origin shares missing")?;
    let items: Vec<Value> = catalog["items"]
        .as_array()
        .ok_or("catalog items missing")?
        .iter()
        .filter(|i| i["group"] == "vegetable")
        .cloned()
        .collect();
    let regions: Vec<Value> = catalog["regions"]
        .as_array()
        .ok_or("catalog regions missing")?
        .iter()
        .filter(|r| r["is_subset"] != true)
        .cloned()
        .collect();
    let mut monthly = BTreeMap::<Key, &Value>::new();
    for row in &rows {
        monthly.insert(
            (
                row["item_code"].as_str().unwrap_or("").to_owned(),
                row["region_code"].as_str().unwrap_or("").to_owned(),
                row["month"].as_u64().unwrap_or(0),
            ),
            row,
        );
    }
    let mut shares = BTreeMap::<Key, BTreeMap<String, f64>>::new();
    for row in share_rows.iter().filter(|r| r["region_is_subset"] != true) {
        let key = (
            row["item_code"].as_str().unwrap_or("").to_owned(),
            row["region_code"].as_str().unwrap_or("").to_owned(),
            row["month"].as_u64().unwrap_or(0),
        );
        shares.entry(key).or_default().insert(
            row["origin_code"].as_str().unwrap_or("").to_owned(),
            row["share"].as_f64().unwrap_or(0.0),
        );
    }
    let top = shares
        .iter()
        .map(|(key, values)| {
            (
                key.clone(),
                values
                    .iter()
                    .max_by(|a, b| a.1.total_cmp(b.1).then_with(|| a.0.cmp(b.0)))
                    .map(|x| x.0.clone())
                    .unwrap_or_default(),
            )
        })
        .collect::<BTreeMap<_, _>>();

    let mut eligibility_rows = Vec::new();
    for item in &items {
        let code = item["code"].as_str().unwrap_or("");
        let label = item["label"].as_str().unwrap_or("");
        for region in &regions {
            let region_code = region["code"].as_str().unwrap_or("");
            let cell: Vec<&Value> = (1..=12)
                .filter_map(|m| {
                    monthly
                        .get(&(code.to_owned(), region_code.to_owned(), m))
                        .copied()
                })
                .collect();
            let coverage: Vec<f64> = cell
                .iter()
                .filter_map(|r| num(r, "origin_quantity_coverage_percent"))
                .collect();
            let mut states = BTreeMap::<String, u64>::new();
            for row in &cell {
                if let Some(values) = row["origin_quantity_state_counts"].as_object() {
                    for (state, count) in values {
                        *states.entry(state.clone()).or_default() += count.as_u64().unwrap_or(0);
                    }
                }
            }
            let thresholds = THRESHOLDS
                .iter()
                .map(|t| {
                    let count = cell.iter().filter(|r| eligible(r, *t)).count();
                    (
                        format!("{}", *t as u64),
                        json!({"eligible_month_count":count,"ineligible_month_count":12-count,
                    "ineligible_reasons":reason_counts(&cell,*t)}),
                    )
                })
                .collect::<serde_json::Map<_, _>>();
            eligibility_rows.push(json!({"item_code":code,"item_label":label,"region_code":region_code,
                "region_label":region["label"],"observed_month_count":cell.iter().filter(|r|num(r,"published_quantity_t").is_some()).count(),
                "coverage_observed_month_count":coverage.len(),"median_coverage_percent":quantile(&coverage,0.5),
                "coverage_q1_percent":quantile(&coverage,0.25),"coverage_q3_percent":quantile(&coverage,0.75),
                "special_value_counts":states,"thresholds":thresholds}));
        }
    }

    let mut region_summaries = Vec::new();
    let mut monthly_cells = Vec::new();
    let mut item_threshold_data = BTreeMap::<String, BTreeMap<String, Value>>::new();
    let mut transition_points = Vec::new();
    for row in &rows {
        let item_code = row["item_code"].as_str().unwrap_or("").to_owned();
        let region_code = row["region_code"].as_str().unwrap_or("").to_owned();
        let month = row["month"].as_u64().unwrap_or(0);
        let key = (item_code.clone(), region_code.clone(), month);
        let comp = shares.get(&key);
        let threshold_values = THRESHOLDS
            .iter()
            .map(|t| {
                let ok = eligible(row, *t);
                let hhi = if ok {
                    comp.map(|v| v.values().map(|x| x * x).sum::<f64>())
                } else {
                    None
                };
                let max_share = if ok {
                    comp.and_then(|v| v.values().copied().max_by(f64::total_cmp))
                } else {
                    None
                };
                (
                    format!("{}", *t as u64),
                    json!({"eligible":ok,"hhi":hhi,"top_origin_share":max_share}),
                )
            })
            .collect::<serde_json::Map<_, _>>();
        monthly_cells.push(json!({"item_code":item_code,"item_label":row["item_label"],"region_code":region_code,
            "region_label":row["region_label"],"month":month,"coverage_percent":row["origin_quantity_coverage_percent"],
            "published_quantity_t":row["published_quantity_t"],"origin_quantity_sum_t":row["origin_quantity_sum_t"],
            "thresholds":threshold_values}));
    }
    for item in &items {
        let code = item["code"].as_str().unwrap_or("").to_owned();
        let mut threshold_data = BTreeMap::new();
        for t in THRESHOLDS {
            let mut all_hhi = Vec::new();
            let mut all_top = Vec::new();
            let mut all_cov = Vec::new();
            let mut all_change = Vec::new();
            let mut switch_count = 0usize;
            let mut transitions = 0usize;
            for region in &regions {
                let rc = region["code"].as_str().unwrap_or("").to_owned();
                let mut rhhi = Vec::new();
                let mut rtop = Vec::new();
                let mut rcov = Vec::new();
                let mut rchange = Vec::new();
                let mut rswitch = 0usize;
                for month in 1..=12 {
                    let row = monthly[&(code.clone(), rc.clone(), month)];
                    if eligible(row, t) {
                        if let Some(comp) = shares.get(&(code.clone(), rc.clone(), month)) {
                            rhhi.push(comp.values().map(|x| x * x).sum::<f64>());
                            rtop.push(comp.values().copied().max_by(f64::total_cmp).unwrap_or(0.0));
                            if let Some(cov) = num(row, "origin_quantity_coverage_percent") {
                                rcov.push(cov);
                            }
                        }
                    }
                }
                for month in 2..=12 {
                    let old_row = monthly[&(code.clone(), rc.clone(), month - 1)];
                    let new_row = monthly[&(code.clone(), rc.clone(), month)];
                    if !eligible(old_row, t) || !eligible(new_row, t) {
                        continue;
                    }
                    let old = shares
                        .get(&(code.clone(), rc.clone(), month - 1))
                        .cloned()
                        .unwrap_or_default();
                    let new = shares
                        .get(&(code.clone(), rc.clone(), month))
                        .cloned()
                        .unwrap_or_default();
                    let keys = old
                        .keys()
                        .chain(new.keys())
                        .collect::<std::collections::BTreeSet<_>>();
                    let change = 0.5
                        * keys
                            .iter()
                            .map(|k| {
                                (old.get(*k).copied().unwrap_or(0.0)
                                    - new.get(*k).copied().unwrap_or(0.0))
                                .abs()
                            })
                            .sum::<f64>();
                    let switched = top.get(&(code.clone(), rc.clone(), month - 1))
                        != top.get(&(code.clone(), rc.clone(), month));
                    rchange.push(change);
                    all_change.push(change);
                    transitions += 1;
                    switch_count += usize::from(switched);
                    rswitch += usize::from(switched);
                    transition_points.push(json!({"item_code":code,"item_label":item["label"],"region_code":rc,
                        "region_label":region["label"],"to_month":month,"change":change,"switched":switched,"threshold":t as u64}));
                }
                all_hhi.extend(rhhi.iter());
                all_top.extend(rtop.iter());
                all_cov.extend(rcov.iter());
                region_summaries.push(json!({"item_code":code,"item_label":item["label"],"region_code":rc,
                    "region_label":region["label"],"threshold":t as u64,"eligible_month_count":rhhi.len(),
                    "eligible_transition_count":rchange.len(),"hhi":stats(&rhhi),"top_origin_share":stats(&rtop),
                    "coverage_percent":stats(&rcov),"mean_composition_change":if rchange.is_empty(){Value::Null}else{json!(rchange.iter().sum::<f64>()/rchange.len() as f64)},
                    "primary_origin_switch_count":rswitch}));
            }
            threshold_data.insert(format!("{}",t as u64),json!({"eligible_month_count":all_hhi.len(),"total_month_count":rows.len()/items.len(),
                "eligible_transition_count":transitions,"primary_origin_switch_count":switch_count,
                "hhi":stats(&all_hhi),"top_origin_share":stats(&all_top),"coverage_percent":stats(&all_cov),
                "composition_change":stats(&all_change),"switch_rate":if transitions==0{Value::Null}else{json!(switch_count as f64/transitions as f64)}}));
        }
        item_threshold_data.insert(code, threshold_data);
    }
    for item in &items {
        let code = item["code"].as_str().unwrap_or("");
        let values = &item_threshold_data[code];
        let summaries = THRESHOLDS
            .iter()
            .map(|t| &values[&format!("{}", *t as u64)])
            .collect::<Vec<_>>();
        let hhi = summaries
            .iter()
            .filter_map(|x| x["hhi"]["median"].as_f64())
            .collect::<Vec<_>>();
        let change = summaries
            .iter()
            .filter_map(|x| x["composition_change"]["mean"].as_f64())
            .collect::<Vec<_>>();
        let eligible_n = summaries
            .iter()
            .filter_map(|x| x["eligible_month_count"].as_u64())
            .min()
            .unwrap_or(0);
        let avg = |v: &[f64]| {
            if v.is_empty() {
                None
            } else {
                Some(v.iter().sum::<f64>() / v.len() as f64)
            }
        };
        item_threshold_data.get_mut(code).unwrap().insert("_selection".into(),json!({"hhi_median":avg(&hhi),"change_mean":avg(&change),"min_eligible_months":eligible_n}));
    }
    let sensitivity=THRESHOLDS.iter().map(|t|{
        let vals=items.iter().map(|i|&item_threshold_data[i["code"].as_str().unwrap_or("")][&format!("{}",*t as u64)]).collect::<Vec<_>>();
        let hhi=vals.iter().filter_map(|v|v["hhi"]["median"].as_f64()).collect::<Vec<_>>();
        let change=vals.iter().filter_map(|v|v["composition_change"]["mean"].as_f64()).collect::<Vec<_>>();
        json!({"threshold_percent":*t as u64,"eligible_month_rows":vals.iter().map(|v|v["eligible_month_count"].as_u64().unwrap_or(0)).sum::<u64>(),
            "total_month_rows":vals.iter().map(|v|v["total_month_count"].as_u64().unwrap_or(0)).sum::<u64>(),
            "eligible_transition_rows":vals.iter().map(|v|v["eligible_transition_count"].as_u64().unwrap_or(0)).sum::<u64>(),
            "switch_count":vals.iter().map(|v|v["primary_origin_switch_count"].as_u64().unwrap_or(0)).sum::<u64>(),
            "equal_item_median_hhi":stats(&hhi),"equal_item_mean_composition_change":stats(&change)})
    }).collect::<Vec<_>>();

    let mut candidates=items.iter().filter(|i|item_threshold_data[i["code"].as_str().unwrap_or("")]["_selection"]["min_eligible_months"].as_u64().unwrap_or(0)>=24).cloned().collect::<Vec<_>>();
    candidates.sort_by(|a, b| {
        item_threshold_data[a["code"].as_str().unwrap_or("")]["_selection"]["hhi_median"]
            .as_f64()
            .unwrap_or(0.0)
            .total_cmp(
                &item_threshold_data[b["code"].as_str().unwrap_or("")]["_selection"]["hhi_median"]
                    .as_f64()
                    .unwrap_or(0.0),
            )
    });
    let mut picked: Vec<Value> = Vec::new();
    let mut add_pick = |item: &Value, reason: &str| {
        let code = item["code"].as_str().unwrap_or("");
        if picked.len() < 6 && !picked.iter().any(|x| x["item_code"] == code) {
            picked.push(json!({"item_code":code,"item_label":item["label"],"selection_reason":reason,
                "threshold_values":item_threshold_data[code].iter().filter(|(k,_)|k.as_str()!="_selection").map(|(k,v)|(k.clone(),v.clone())).collect::<Map<String,Value>>()}));
        }
    };
    if !candidates.is_empty() {
        add_pick(
            &candidates[0],
            "90/95/99%基準の品目別中央値HHIを平均した順位が低位。",
        );
        add_pick(
            candidates.last().unwrap(),
            "90/95/99%基準の品目別中央値HHIを平均した順位が高位。",
        );
    }
    let mut by_change = candidates.clone();
    by_change.sort_by(|a, b| {
        item_threshold_data[a["code"].as_str().unwrap_or("")]["_selection"]["change_mean"]
            .as_f64()
            .unwrap_or(0.0)
            .total_cmp(
                &item_threshold_data[b["code"].as_str().unwrap_or("")]["_selection"]["change_mean"]
                    .as_f64()
                    .unwrap_or(0.0),
            )
    });
    if !by_change.is_empty() {
        add_pick(
            by_change.last().unwrap(),
            "適格な年内隣接月比較の平均構成変化が大きい。",
        );
        add_pick(
            &by_change[0],
            "適格な年内隣接月比較の平均構成変化が小さい。",
        );
    }
    if !candidates.is_empty() {
        let hhis = candidates
            .iter()
            .filter_map(|i| {
                item_threshold_data[i["code"].as_str().unwrap_or("")]["_selection"]["hhi_median"]
                    .as_f64()
            })
            .collect::<Vec<_>>();
        let median_hhi = quantile(&hhis, 0.5).unwrap_or(0.0);
        let typical = candidates
            .iter()
            .min_by(|a, b| {
                let av = (item_threshold_data[a["code"].as_str().unwrap_or("")]["_selection"]
                        ["hhi_median"]
                        .as_f64()
                        .unwrap_or(0.0)
                        - median_hhi)
                        .abs();
                let bv = (item_threshold_data[b["code"].as_str().unwrap_or("")]["_selection"]
                        ["hhi_median"]
                        .as_f64()
                        .unwrap_or(0.0)
                        - median_hhi)
                        .abs();
                av.total_cmp(&bv)
            })
            .unwrap();
        add_pick(typical, "品目別中央値HHIが全体中央値に最も近い典型例。");
    }
    drop(add_pick);
    let selected_codes = picked
        .iter()
        .filter_map(|row| row["item_code"].as_str())
        .collect::<std::collections::BTreeSet<_>>();
    let mut discordant = region_summaries
        .iter()
        .filter(|row| {
            row["threshold"] == 95 && row["eligible_transition_count"].as_u64().unwrap_or(0) >= 6
        })
        .filter_map(|row| {
            let count = row["eligible_transition_count"].as_f64()?;
            let rate = row["primary_origin_switch_count"].as_f64()? / count;
            let change = row["mean_composition_change"].as_f64()?;
            let score = if rate >= 0.45 && change <= 0.15 {
                rate - change
            } else if rate <= 0.10 && change >= 0.15 {
                change - rate
            } else {
                return None;
            };
            let code = row["item_code"].as_str()?;
            (!selected_codes.contains(code)).then_some((score, row))
        })
        .collect::<Vec<_>>();
    discordant.sort_by(|a, b| b.0.total_cmp(&a.0));
    if let Some((_, region_case)) = discordant.first() {
        let code = region_case["item_code"].as_str().unwrap_or("");
        let item = items.iter().find(|item| item["code"] == code).unwrap();
        let region_label = region_case["region_label"].as_str().unwrap_or("");
        picked.push(json!({
            "item_code":code,
            "item_label":item["label"],
            "region_code":region_case["region_code"],
            "region_label":region_case["region_label"],
            "selection_reason":format!("{}の首位交代頻度と構成変化が一致しにくい（95%基準、適格遷移{}件）。",region_label,region_case["eligible_transition_count"]),
            "threshold_values":item_threshold_data[code].iter()
                .filter(|(key,_)|key.as_str()!="_selection")
                .map(|(key,value)|(key.clone(),value.clone())).collect::<Map<String,Value>>()
        }));
    }
    let item_threshold_summaries=items.iter().map(|i|{
        let code=i["code"].as_str().unwrap_or("");
        json!({"item_code":code,"item_label":i["label"],"thresholds":item_threshold_data[code].iter()
            .filter(|(k,_)|k.as_str()!="_selection").map(|(k,v)|(k.clone(),v.clone())).collect::<Map<String,Value>>()})
    }).collect::<Vec<_>>();
    let input_hashes = json!({"phase3_manifest":sha(&out.join("manifest.json"))?,"monthly_indicators":sha(&out.join("monthly_indicators.json"))?,
        "origin_shares":sha(&out.join("origin_shares.json"))?,"transitions":sha(&out.join("transitions.json"))?});
    let analysis = json!({"schema_version":1,"year":2024,"coverage_thresholds_percent":[90,95,99],
        "grain":"vegetable item x primary consumer region x month; within-year adjacent-month transitions",
        "eligibility":eligibility_rows,"monthly_cells":monthly_cells,"item_region_summaries":region_summaries,
        "item_threshold_summaries":item_threshold_summaries,"threshold_sensitivity":sensitivity,
        "transition_points":transition_points,"selected_cases":picked,
        "selection_method":"After EDA, select low/high equal-item median HHI, low/high mean adjacent-month total-variation distance, a typical HHI item, and where available a region-item case with frequent switching but small composition change or rare switching but larger change. Require at least 24 monthly rows for item-level cases and at least six transitions for a discordant region-item case. Sensitivity is recorded for all cases. Exploratory, not confirmatory.",
        "input_sha256":input_hashes,"generator_path":"src/modules/projects/fresh_produce_paper/08_chapter4_eda.rs",
        "generator_sha256":sha(&root.join("src/modules/projects/fresh_produce_paper/08_chapter4_eda.rs"))?});
    write(&out.join("chapter4_analysis.json"), &analysis)?;
    let selected=picked.iter().map(|x|json!({"item_code":x["item_code"],"item_label":x["item_label"],"region_code":x["region_code"],"region_label":x["region_label"],"selection_reason":x["selection_reason"]})).collect::<Vec<_>>();
    catalog["chapter4_analysis_file"] = json!("chapter4_analysis.json");
    catalog["threshold_sensitivity"] = json!(sensitivity);
    catalog["item_threshold_summaries"] = json!(item_threshold_summaries);
    catalog["item_region_summaries"] = json!(region_summaries);
    catalog["eligibility"] = json!(eligibility_rows);
    catalog["selected_cases"] = json!(selected);
    catalog["chapter4_scope"] = json!({"year":2024,"vegetable_count":items.len(),"primary_region_count":regions.len(),
        "primary_regions_only":true,"primary_coverage_threshold_percent":95,"thresholds_percent":[90,95,99]});
    write(&out.join("catalog.json"), &catalog)?;
    let mut manifest = read(&out.join("manifest.json"))?;
    manifest["outputs"]["chapter4_analysis"] = json!("chapter4_analysis.json");
    manifest["output_sha256"]["chapter4_analysis.json"] =
        json!(sha(&out.join("chapter4_analysis.json"))?);
    manifest["output_sha256"]["catalog.json"] = json!(sha(&out.join("catalog.json"))?);
    manifest["chapter4_analysis"] = json!({"generator_path":"src/modules/projects/fresh_produce_paper/08_chapter4_eda.rs",
        "generator_sha256":sha(&root.join("src/modules/projects/fresh_produce_paper/08_chapter4_eda.rs"))?,
        "threshold_sensitivity":sensitivity,"selected_cases":selected});
    write(&out.join("manifest.json"), &manifest)?;
    let mut md = String::from(
        "# 第4章 EDA・個別品目選定記録\n\nPhase 3 Rust出力から再生成。入力・生成コードのSHA-256と完全な集計値は indicators/chapter4_analysis.json と manifest.json に記録。\n\n## データ適格性・閾値感度\n\n| 基準 | 適格月行 | 総月行 | 適格遷移 | 首位交代 | 品目別中央値HHIの等重み中央値 |\n|---:|---:|---:|---:|---:|---:|\n",
    );
    for row in &sensitivity {
        md.push_str(&format!(
            "| {}% | {} | {} | {} | {} | {:.4} |\n",
            row["threshold_percent"],
            row["eligible_month_rows"],
            row["total_month_rows"],
            row["eligible_transition_rows"],
            row["switch_count"],
            row["equal_item_median_hhi"]["median"]
                .as_f64()
                .unwrap_or(0.0)
        ));
    }
    md.push_str("\n## 個別事例の選定\n\n選定は90/95/99%基準で適格観測数を確認した後に行った。探索的な事例であり、同一データによる確認的検証ではない。\n\n| 品目 | 理由 | 適格月行数（90/95/99%） | HHI中央値（90/95/99%） | 平均構成変化（90/95/99%） |\n|---|---|---:|---:|---:|\n");
    for case in picked.as_slice() {
        let vals = &case["threshold_values"];
        let case_label = match case["region_label"].as_str() {
            Some(region) => format!("{}・{}", case["item_label"].as_str().unwrap_or(""), region),
            None => case["item_label"].as_str().unwrap_or("").to_owned(),
        };
        let mut counts = Vec::new();
        let mut hhis = Vec::new();
        let mut changes = Vec::new();
        for t in ["90", "95", "99"] {
            counts.push(
                vals[t]["eligible_month_count"]
                    .as_u64()
                    .unwrap_or(0)
                    .to_string(),
            );
            hhis.push(format!(
                "{:.3}",
                vals[t]["hhi"]["median"].as_f64().unwrap_or(0.0)
            ));
            changes.push(format!(
                "{:.3}",
                vals[t]["composition_change"]["mean"]
                    .as_f64()
                    .unwrap_or(0.0)
            ));
        }
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            case_label,
            case["selection_reason"].as_str().unwrap_or(""),
            counts.join("/"),
            hhis.join("/"),
            changes.join("/")
        ));
    }
    md.push_str("\n## 定義と注意\n\n- HHIは正の表示数量を分母とし、90/95/99%基準ごとに再計算。構成変化は全変動距離で、同じ年の隣接月のみを比較。\n- 集計単位は品目×親消費地域×月。品目間の要約は各品目を等しく扱う。\n- 特殊値は補完しない。単年の月差を反復する季節性として解釈しない。\n");
    fs::write(
        root.join("inspections/fresh_produce_paper/chapter4_eda.md"),
        md,
    )?;
    println!(
        "{}",
        json!({"chapter4_analysis":"generated","selected_cases":selected})
    );
    Ok(())
}
