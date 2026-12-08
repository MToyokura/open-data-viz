//! Native Rust implementation of the Phase 5 longitudinal indicators.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::{BTreeMap, BTreeSet}, error::Error, fs, path::{Path, PathBuf}};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const YEARS: [u32; 4] = [2021, 2022, 2023, 2024];
const PRIMARY: [&str; 9] = ["1001","1002","1004","1006","1007","1008","1009","1010","1011"];
const MIN_COVERAGE:f64=95.0;
const ROOT: &str = ".";

fn read(path:&Path)->Result<Value>{Ok(serde_json::from_slice(&fs::read(path)?)?)}
fn hash(bytes:&[u8])->String{format!("{:x}",Sha256::digest(bytes))}
fn hash_file(path:&Path)->Result<String>{Ok(hash(&fs::read(path)?))}
fn output_dir()->PathBuf{PathBuf::from(ROOT).join("output/fresh_produce_paper/2024/longitudinal")}
fn write(name:&str,v:&Value)->Result<()>{
    let d=output_dir();fs::create_dir_all(&d)?;
    let tmp=d.join(format!("{name}.json.tmp"));
    fs::write(&tmp,format!("{}\n",serde_json::to_string_pretty(v)?))?;
    fs::rename(tmp,d.join(format!("{name}.json")))?;Ok(())
}
fn items()->Result<Vec<(String,String)>>{
    let p=PathBuf::from(ROOT).join("inspections/vegetable_production_relay/product_inventory_2021_2023.json");
    let inv=read(&p)?;let rows=inv["products"].as_array().ok_or("inventory products missing")?;
    rows.iter().map(|r|Ok((r["key"].as_str().ok_or("inventory key missing")?.to_owned(),r["label"].as_str().ok_or("inventory label missing")?.to_owned()))).collect()
}
fn number(v:&Value)->Option<f64>{v.as_f64().or_else(||v.as_str()?.parse::<f64>().ok())}
fn region_label(code:&str)->&'static str{match code{
    "1001"=>"北海道","1002"=>"東北","1003"=>"東北_仙台・盛岡","1004"=>"関東","1005"=>"関東_京浜","1006"=>"北陸","1007"=>"東海","1008"=>"近畿","1009"=>"中国","1010"=>"四国","1011"=>"九州","1012"=>"九州_北九州",_=>""}}
fn area_for_origin(n:&str)->Option<&'static str>{match n{
    "北海道"=>Some("北海道"),
    "青森"|"岩手"|"宮城"|"秋田"|"山形"|"福島"=>Some("東北"),
    "茨城"|"栃木"|"群馬"|"埼玉"|"千葉"|"東京"|"神奈川"=>Some("関東"),
    "新潟"|"富山"|"石川"|"福井"=>Some("北陸"),
    "山梨"|"長野"|"岐阜"|"静岡"|"愛知"|"三重"=>Some("東海"),
    "滋賀"|"京都"|"大阪"|"兵庫"|"奈良"|"和歌山"=>Some("近畿"),
    "鳥取"|"島根"|"岡山"|"広島"|"山口"=>Some("中国"),
    "徳島"|"香川"|"愛媛"|"高知"=>Some("四国"),
    "福岡"|"佐賀"|"長崎"|"熊本"|"大分"|"宮崎"|"鹿児島"|"沖縄"=>Some("九州"),_=>None}}

/// Load verified historical source rows normalized into the Phase 5 row schema.
/// This is public so downstream Rust phases can reuse the same checked capture reader.
pub fn historical_rows(item:&str,year:u32)->Result<(Vec<Value>,Value)>{
    if !(2021..=2023).contains(&year){return Err(format!("historical year out of range: {year}").into());}
    let base=PathBuf::from(ROOT).join("inspections/vegetable_production_relay");
    let inventory=read(&base.join("product_inventory_2021_2023.json"))?;
    let product=inventory["products"].as_array().and_then(|xs|xs.iter().find(|p|p["key"]==item)).ok_or_else(||format!("unknown item {item}"))?;
    let ys=year.to_string();
    let cross_rel=product["mapping_evidence"].as_str().ok_or("mapping evidence missing")?;
    let cross_path=base.join(cross_rel);let cross=read(&cross_path)?;
    let ymeta=&cross["years"][&ys];
    if !["VALUE_MATCH_VERIFIED","VALUE_MATCH_VERIFIED_WITH_EQUIVALENT_BLOCKS"].contains(&cross["status"].as_str().unwrap_or("")){
        return Err(format!("unverified temporal crosswalk: {item}").into());
    }
    let periods=ymeta["periods"].as_array().ok_or("crosswalk periods missing")?;
    if periods.len()!=13||periods.iter().any(|p|p["compared_cells"]!=1152||p["matching_cells"]!=1152||p["exact_match_candidates"].as_array().is_none_or(Vec::is_empty)){
        return Err(format!("official Excel temporal crosswalk is incomplete: {item}/{year}").into());
    }
    let obs_ref=&product["observation_runs"][&ys];let meta_ref=&product["metadata_runs"][&ys];
    let runs=base.join("runs");
    let obs_path=runs.join(obs_ref["run_id"].as_str().ok_or("observation run id missing")?).join("source_observations.json");
    let meta_path=runs.join(meta_ref["run_id"].as_str().ok_or("metadata run id missing")?).join("response.bin");
    let obs_bytes=fs::read(&obs_path)?;let meta_bytes=fs::read(&meta_path)?;
    if hash(&obs_bytes)!=obs_ref["observation_sha256"].as_str().unwrap_or("")
        ||hash(&meta_bytes)!=meta_ref["metadata_sha256"].as_str().unwrap_or("") {
        return Err(format!("saved API capture hash mismatch: {item}/{year}").into());
    }
    let source:Value=serde_json::from_slice(&obs_bytes)?;let metadata:Value=serde_json::from_slice(&meta_bytes)?;
    let table=ymeta["table_id"].as_str().ok_or("crosswalk table id missing")?;
    if source["table_id"]!=table||metadata["GET_META_INFO"]["METADATA_INF"]["TABLE_INF"]["@id"]!=table
        ||source["count"]!=14976||source["rows"].as_array().is_none_or(|r|r.len()!=14976){
        return Err(format!("API source/table count mismatch: {item}/{year}").into());
    }
    let metadata_inf=&metadata["GET_META_INFO"]["METADATA_INF"];
    let class_objs=metadata_inf["CLASS_INF"]["CLASS_OBJ"].as_array().ok_or("metadata class axes missing")?;
    let axis=(|id:&str|->Result<Vec<Value>>{
        let obj=class_objs.iter().find(|o|o["@id"]==id).ok_or_else(||format!("missing axis {id}"))?;
        let cls=obj["CLASS"].as_array().ok_or("metadata classes missing")?;Ok(cls.clone())
    });
    let origin_classes=axis("cat01")?;let measure_classes=axis("cat02")?;let category_classes=axis("cat03")?;
    let origin_map:BTreeMap<String,String>=origin_classes.iter().map(|c|(c["@code"].as_str().unwrap_or("").to_owned(),c["@name"].as_str().unwrap_or("").to_owned())).collect();
    let measure_map:BTreeMap<String,String>=measure_classes.iter().map(|c|(c["@code"].as_str().unwrap_or("").to_owned(),c["@name"].as_str().unwrap_or("").to_owned())).collect();
    let mut block_month=BTreeMap::<usize,u8>::new();
    for p in periods{let per=p["period"].as_str().unwrap_or("");if per!="total"{let suffix=&per[per.len().saturating_sub(2)..];block_month.insert(p["block"].as_u64().ok_or("period block missing")? as usize,suffix.parse()?);}}
    let rows=source["rows"].as_array().ok_or("source rows missing")?;
    let mut rows_by_category:BTreeMap<&str,Vec<&Value>>=BTreeMap::new();
    for row in rows{let code=row["attributes"]["@cat03"].as_str().unwrap_or("");rows_by_category.entry(code).or_default().push(row);}
    let mut result=Vec::new();let mut seen=BTreeSet::new();
    for (block,month) in block_month{
        let start=(block-1)*12;
        for i in 0..12{
            let cat=category_classes.get(start+i).ok_or("category axis too short")?;
            let region=format!("{}",1001+i);
            if cat["@name"].as_str()!=Some(region_label(&region)){return Err(format!("unexpected region label {item}/{year}/{block}/{region}").into());}
            let cat_code=cat["@code"].as_str().unwrap_or("");
            for r in rows_by_category.get(cat_code).into_iter().flatten(){
                let attrs=&r["attributes"];if attrs["@cat03"].as_str()!=Some(cat_code){continue;}
                let origin=attrs["@cat01"].as_str().unwrap_or("");let mcode=attrs["@cat02"].as_str().unwrap_or("");
                let Some(measure)=measure_map.get(mcode) else{continue};
                let key=format!("{month}/{region}/{origin}/{measure}");if !seen.insert(key.clone()){return Err(format!("duplicate source coordinate {key}").into());}
                let raw=r["raw_value"].as_str().unwrap_or("");
                let state=match raw{"0"=>"below_display_unit","-"=>"no_fact","…"=>"unknown_or_uncollected",_=>"reported"};
                let raw_num=raw.parse::<f64>().ok();
                let quantity=if measure=="数量"{raw_num.or_else(||if raw=="0"||raw=="-"{Some(0.0)}else{None})}else{None};
                let price=if measure=="価格"{raw_num}else{None};
                result.push(json!({"year":year,"month":month,"region_code":region,"region_label":region_label(&region),
                    "origin_code":origin,"origin_label":origin_map.get(origin).cloned().unwrap_or_default(),"raw_value":raw,
                    "measure_label":measure,"quantity_t":quantity,"price_yen_per_kg":price,"value_state":state,"table_id":table}));
            }
        }
    }
    if result.len()!=48*12*12*2{return Err(format!("unexpected historic grid size {item}/{year}: {}",result.len()).into());}
    let meta=json!({"year":year,"table_id":table,"input_path":obs_path.to_string_lossy(),"input_sha256":hash(&obs_bytes),
        "metadata_path":meta_path.to_string_lossy(),"metadata_sha256":hash(&meta_bytes),"temporal_crosswalk_sha256":hash_file(&cross_path)?,
        "official_excel_period_matches":13,"official_excel_exact_cells_per_month":1152,"observation_count":result.len(),
        "quantity_observation_count":result.iter().filter(|r|r["measure_label"]=="数量").count()});
    Ok((result,meta))
}

pub fn load_historical_quantity_rows()->Result<Vec<Value>>{
    load_historical_quantities(&[2021,2022,2023])
}

fn load_historical_quantities(years:&[u32])->Result<Vec<Value>>{
    let mut result=Vec::new();
    for (item,label) in items()?{for year in years{let(rows,_)=historical_rows(&item,*year)?;for mut r in rows{if r["measure_label"]=="数量"{r["item_code"]=json!(item);r["item_label"]=json!(label);result.push(r);}}}}
    Ok(result)
}

pub fn load_quantity_rows_2022_2024()->Result<Vec<Value>>{
    let mut rows=load_historical_quantities(&[2022,2023])?;
    let base=PathBuf::from(ROOT).join("output/fresh_produce_paper/2024/vegetable_origin");
    for(item,label)in items()?{
        let path=base.join(format!("{item}.observations.json"));if !path.exists(){continue;}let src=read(&path)?;
        for r in src["observations"].as_array().ok_or("Phase 2 observations missing")?{
            if r["is_annual_total"]==true||r["is_origin_total"]==true||r["measure_label"]!="数量"{continue;}
            rows.push(json!({"year":2024,"item_code":item,"item_label":label,"month":r["month"],"region_code":r["region_code"],
                "region_label":r["region_label"],"origin_code":r["origin_code"],"origin_label":r["origin_label"],
                "raw_value":r["raw_value"],"quantity_t":r["numeric_value"],"value_state":r["value_state"],"table_id":r["table_id"]}));
        }
    }
    Ok(rows)
}

pub fn run()->Result<()> { generate()?; Ok(()) }

fn generate()->Result<()>{
    let inspection=PathBuf::from(ROOT).join("inspections/vegetable_production_relay");
    let phase2=PathBuf::from(ROOT).join("output/fresh_produce_paper/2024/vegetable_origin");
    let inventory=read(&inspection.join("product_inventory_2021_2023.json"))?;
    let mut obs=Vec::<Value>::new();let mut sources=Vec::<Value>::new();
    let selected_items=items()?;
    for (item,label) in &selected_items{
        for year in 2021..=2023{
            let (mut rows,meta)=historical_rows(item,year)?;
            for r in &mut rows{r["item_code"]=json!(item);r["item_label"]=json!(label);}
            obs.extend(rows);
            sources.push(json!({"item_code":item,"year":year,"table_id":meta["table_id"],"input_path":meta["input_path"],
                "input_sha256":meta["input_sha256"],"temporal_crosswalk_sha256":meta["temporal_crosswalk_sha256"],
                "official_excel_period_matches":meta["official_excel_period_matches"],
                "official_excel_exact_cells_per_month":meta["official_excel_exact_cells_per_month"],
                "observation_count":meta["observation_count"],"quantity_observation_count":meta["quantity_observation_count"]}));
        }
        let path=phase2.join(format!("{item}.observations.json"));if !path.exists(){continue;}let src=read(&path)?;
        let source_rows=src["observations"].as_array().ok_or("Phase 2 observations missing")?;
        for r in source_rows{
            if r["is_annual_total"]==true{continue;}
            obs.push(json!({"year":2024,"month":r["month"],"region_code":r["region_code"],"region_label":r["region_label"],
                "origin_code":r["origin_code"],"origin_label":r["origin_label"],"raw_value":r["raw_value"],
                "measure_label":r["measure_label"],"quantity_t":if r["measure_label"]=="数量"{r["numeric_value"].clone()}else{Value::Null},
                "price_yen_per_kg":if r["measure_label"]=="価格"{r["numeric_value"].clone()}else{Value::Null},
                "value_state":r["value_state"],"table_id":r["table_id"],"item_code":item,"item_label":label}));
        }
        sources.push(json!({"item_code":item,"year":2024,"table_id":source_rows.first().map(|r|r["table_id"].clone()).unwrap_or(Value::Null),
            "capture_path":path.strip_prefix(ROOT).unwrap_or(&path).to_string_lossy(),"capture_sha256":hash_file(&path)?,
            "observation_count":source_rows.iter().filter(|r|r["is_annual_total"]!=true).count(),
            "quantity_observation_count":source_rows.iter().filter(|r|r["measure_label"]=="数量"&&r["is_annual_total"]!=true).count()}));
    }
    if inventory["products"].as_array().is_none(){return Err("historical inventory products missing".into());}

    let mut groups:BTreeMap<(u32,String,String,u8),Vec<Value>>=BTreeMap::new();
    for r in obs{let region=r["region_code"].as_str().unwrap_or("");if PRIMARY.contains(&region){let key=(r["year"].as_u64().unwrap_or(0) as u32,r["item_code"].as_str().unwrap_or("").to_owned(),region.to_owned(),r["month"].as_u64().unwrap_or(0) as u8);groups.entry(key).or_default().push(r);}}
    let mut monthly=Vec::new();let mut shares=Vec::new();
    let mut mi:BTreeMap<(u32,String,String,u8),Value>=BTreeMap::new();
    let mut si:BTreeMap<(u32,String,String,u8),Vec<Value>>=BTreeMap::new();
    for ((year,item,region,month),rows) in &groups{
        let qr:Vec<_>=rows.iter().filter(|r|r["measure_label"]=="数量").collect();
        let pr:Vec<_>=rows.iter().filter(|r|r["measure_label"]=="価格").collect();
        let total=qr.iter().find(|r|["計","産地計"].contains(&r["origin_label"].as_str().unwrap_or("")));
        let ptotal=pr.iter().find(|r|["計","産地計"].contains(&r["origin_label"].as_str().unwrap_or("")));
        let detail:Vec<_>=qr.iter().filter(|r|!["計","産地計"].contains(&r["origin_label"].as_str().unwrap_or(""))).collect();
        let origins:Vec<_>=detail.iter().copied().filter(|r|number(&r["quantity_t"]).is_some_and(|q|q>0.0)).collect();
        let mut states=serde_json::Map::new();
        for state in ["reported","below_display_unit","no_fact","unknown_or_uncollected"]{states.insert(state.to_owned(),json!(detail.iter().filter(|r|r["value_state"]==state).count()));}
        let denom:f64=origins.iter().filter_map(|r|number(&r["quantity_t"])).sum();
        let published=total.and_then(|r|number(&r["quantity_t"]));
        let coverage=published.filter(|q|*q>0.0).map(|q|denom/q*100.0);
        let eligible=published.is_some_and(|q|q>0.0)&&denom>0.0&&coverage.is_some_and(|x|x>=MIN_COVERAGE);
        let consumer=region_label(region).split('_').next().unwrap_or("");
        let mut local=0.0;let mut weighted_q=0.0;let mut weighted_n=0.0;
        let prices:BTreeMap<&str,Option<f64>>=pr.iter().filter(|r|!["計","産地計"].contains(&r["origin_label"].as_str().unwrap_or(""))).map(|r|(r["origin_code"].as_str().unwrap_or(""),number(&r["price_yen_per_kg"]))).collect();
        let mut cell_shares=Vec::new();
        for r in origins{
            let q=number(&r["quantity_t"]).unwrap_or(0.0);
            if area_for_origin(r["origin_label"].as_str().unwrap_or(""))==Some(consumer){local+=q;}
            if let Some(Some(p))=prices.get(r["origin_code"].as_str().unwrap_or("")){weighted_q+=q;weighted_n+=q*p;}
            let share=q/denom;
            let s=json!({"year":year,"item_code":item,"region_code":region,"region_label":r["region_label"],"month":month,
                "origin_code":r["origin_code"],"origin_label":r["origin_label"],"quantity_t":q,"share":share,
                "eligible":eligible,"coverage_percent":coverage,"table_id":r["table_id"]});
            cell_shares.push(s.clone());shares.push(s);
        }
        cell_shares.sort_by(|a,b|number(&b["share"]).unwrap_or(0.0).total_cmp(&number(&a["share"]).unwrap_or(0.0)).then_with(||a["origin_label"].as_str().cmp(&b["origin_label"].as_str())));
        let hhi=eligible.then(||cell_shares.iter().filter_map(|r|number(&r["share"])).map(|x|x*x).sum::<f64>());
        let wp=(weighted_q>0.0).then_some(weighted_n/weighted_q);
        let wcoverage=published.filter(|q|*q>0.0).map(|q|weighted_q/q*100.0);
        let row=json!({"year":year,"item_code":item,"region_code":region,"region_label":region_label(region),"month":month,
            "published_quantity_t":published,"origin_quantity_sum_t":denom,"coverage_percent":coverage,"eligible":eligible,
            "origin_quantity_value_state_counts":states,"same_consumer_area_origin_quantity_t":local,
            "same_consumer_area_origin_share":if denom>0.0{Some(local/denom)}else{None},"same_consumer_area_eligible":eligible,
            "unavailable_reason":if eligible{None}else if published.is_none_or(|q|q<=0.0){Some("published_quantity_missing_or_nonpositive")}else{Some("origin_coverage_below_95_percent")},
            "hhi":hhi,"effective_origin_count":hhi.filter(|h|*h>0.0).map(|h|1.0/h),
            "top_origin_code":cell_shares.first().and_then(|r|r["origin_code"].as_str()),
            "top_origin_label":cell_shares.first().and_then(|r|r["origin_label"].as_str()),
            "top_origin_share":cell_shares.first().and_then(|r|number(&r["share"])),
            "published_price_yen_per_kg":ptotal.and_then(|r|number(&r["price_yen_per_kg"])),
            "weighted_origin_price_yen_per_kg":wp,"weighted_price_quantity_t":weighted_q,"weighted_price_coverage_percent":wcoverage,
            "weighted_price_eligible":wp.is_some()&&wcoverage.is_some_and(|x|x>=MIN_COVERAGE),
            "table_id":rows.first().map(|r|r["table_id"].as_str().unwrap_or("")).unwrap_or("")});
        mi.insert((*year,item.clone(),region.clone(),*month),row.clone());si.insert((*year,item.clone(),region.clone(),*month),cell_shares);monthly.push(row);
    }

    let transitions=build_transitions(&mi,&si);
    let annual=build_annual(&mi,&si,&selected_items);
    let network=build_network(&mi,&si,&selected_items);
    let comparisons=build_comparisons(&mi,&si,&selected_items);
    let seasonal=build_seasonal(&mi,&si,&selected_items);
    let sensitivity=build_sensitivity(&mi,&si);
    let names=["monthly_indicators","origin_shares","transitions","annual_diversity","same_month_comparisons","seasonal_summaries","supply_network"];
    for (n,v) in names.iter().zip([json!(monthly),json!(shares),json!(transitions),json!(annual),json!(comparisons),json!(seasonal),json!(network)]){write(n,&v)?;}
    let mut outputs=serde_json::Map::new();for n in names{outputs.insert(format!("{n}.json"),json!(hash_file(&output_dir().join(format!("{n}.json")))?));}
    let input_manifest=PathBuf::from(ROOT).join("inspections/fresh_produce_paper/phase5_inputs/manifest.json");
    let generator=PathBuf::from(ROOT).join("src/modules/projects/fresh_produce_paper/04_longitudinal_supply.rs");
    let manifest=json!({"schema_version":1,"years":YEARS,"generator_path":"src/modules/projects/fresh_produce_paper/04_longitudinal_supply.rs",
        "generator_sha256":hash_file(&generator)?,"longitudinal_supply_input_manifest_sha256":hash_file(&input_manifest).unwrap_or_default(),
        "regime_breaks":[{"after_year":2021,"reason":"2022 onward survey target was changed; 2021 separate"}],
        "inputs":sources,"row_counts":{"monthly_indicators":monthly.len(),"origin_shares":shares.len(),"transitions":transitions.len(),
            "annual_diversity":annual.len(),"same_month_comparisons":comparisons.len(),"seasonal_summaries":seasonal.len(),"supply_network":network.len()},
        "threshold_sensitivity":sensitivity,
        "methods":{"coverage_threshold_percent":95,"turnover":"half the sum of absolute origin-share changes",
            "annual_hhi":"HHI of the twelve monthly quantities pooled by origin; only when all twelve months are eligible",
            "seasonal_reference":"unweighted mean origin-share vector for eligible years among 2022–2024, at least two reference years required",
            "same_consumer_area_origin_share":{"definition":"share of positive origin quantities whose source prefecture is in the same operational macro-area as the consumer region","area_assignments":{"1001":"北海道","1002":"東北","1004":"関東","1006":"北陸","1007":"東海","1008":"近畿","1009":"中国","1010":"四国","1011":"九州"},"interpretation":"coarse same-area proxy; not physical distance or causal local preference"},
            "2021":"reported descriptively in a separate survey-frame segment; excluded from 2022–2024 baseline","primary_regions_only":true},
        "output_sha256":outputs});
    write("manifest",&manifest)?;
    println!("{}",serde_json::to_string_pretty(&json!({"output_dir":output_dir(),"row_counts":manifest["row_counts"],"threshold_sensitivity":manifest["threshold_sensitivity"]}))?);
    Ok(())
}

type K=(u32,String,String,u8);
fn total_variation(a:&[Value],b:&[Value])->f64{
    let mut x=BTreeMap::<String,f64>::new();let mut y=BTreeMap::<String,f64>::new();
    for r in a{x.insert(r["origin_code"].as_str().unwrap_or("").to_owned(),number(&r["share"]).unwrap_or(0.0));}
    for r in b{y.insert(r["origin_code"].as_str().unwrap_or("").to_owned(),number(&r["share"]).unwrap_or(0.0));}
    let keys:BTreeSet<_>=x.keys().chain(y.keys()).collect();
    keys.into_iter().map(|k|(x.get(k).copied().unwrap_or(0.0)-y.get(k).copied().unwrap_or(0.0)).abs()).sum::<f64>()/2.0
}
fn mean_share(si:&BTreeMap<K,Vec<Value>>,item:&str,region:&str,month:u8,years:&[u32])->BTreeMap<String,f64>{
    let mut m=BTreeMap::new();if years.is_empty(){return m;}
    for y in years{if let Some(rows)=si.get(&(*y,item.to_owned(),region.to_owned(),month)){for r in rows{*m.entry(r["origin_code"].as_str().unwrap_or("").to_owned()).or_insert(0.0)+=number(&r["share"]).unwrap_or(0.0)/years.len() as f64;}}
    }m
}
fn distance(shares:&[Value],reference:&BTreeMap<String,f64>)->f64{
    let mut observed=BTreeMap::new();for r in shares{observed.insert(r["origin_code"].as_str().unwrap_or("").to_owned(),number(&r["share"]).unwrap_or(0.0));}
    let keys:BTreeSet<_>=observed.keys().chain(reference.keys()).collect();
    keys.into_iter().map(|k|(observed.get(k).copied().unwrap_or(0.0)-reference.get(k).copied().unwrap_or(0.0)).abs()).sum::<f64>()/2.0
}
fn build_transitions(mi:&BTreeMap<K,Value>,si:&BTreeMap<K,Vec<Value>>)->Vec<Value>{
    let mut out=Vec::new();
    for ((year,item,region,month),cur) in mi{if *month==1{continue;}let old=mi.get(&(*year,item.clone(),region.clone(),month-1));let eligible=old.is_some_and(|r|r["eligible"]==true)&&cur["eligible"]==true;
        let change=if eligible{Some(total_variation(si.get(&(*year,item.clone(),region.clone(),month-1)).map(Vec::as_slice).unwrap_or(&[]),si.get(&(*year,item.clone(),region.clone(),*month)).map(Vec::as_slice).unwrap_or(&[])))}else{None};
        let switched=if eligible{Some(old.unwrap()["top_origin_code"]!=cur["top_origin_code"])}else{None};
        out.push(json!({"year":year,"item_code":item,"region_code":region,"from_month":month-1,"to_month":month,
            "composition_change_index":change,"overlap_index":change.map(|x|1.0-x),"primary_origin_switched":switched,
            "eligible":eligible,"unavailable_reason":if eligible{None}else{Some("one_or_both_months_fail_95_percent_coverage")}}));
    }out
}
fn build_annual(mi:&BTreeMap<K,Value>,si:&BTreeMap<K,Vec<Value>>,items:&[(String,String)])->Vec<Value>{
    let mut out=Vec::new();
    for y in YEARS{for(item,_)in items{for region in PRIMARY{
        let months:Vec<_>=(1..=12).filter_map(|m|mi.get(&(y,item.clone(),region.to_owned(),m))).collect();
        let eligible=months.iter().filter(|r|r["eligible"]==true).count();
        let mut totals=BTreeMap::<String,f64>::new();
        for m in 1..=12{if let Some(rows)=si.get(&(y,item.clone(),region.to_owned(),m)){for r in rows{*totals.entry(r["origin_code"].as_str().unwrap_or("").to_owned()).or_default()+=number(&r["quantity_t"]).unwrap_or(0.0);}}}
        let sum:f64=totals.values().sum();let hhi=if eligible==12&&sum>0.0{Some(totals.values().map(|q|(q/sum).powi(2)).sum::<f64>())}else{None};
        let mhhi=if eligible==12{Some(months.iter().filter_map(|r|number(&r["hhi"])).sum::<f64>()/12.0)}else{None};
        out.push(json!({"year":y,"item_code":item,"region_code":region,"months_available":months.len(),"months_eligible":eligible,
            "annual_quantity_t":sum,"annual_hhi":hhi,"mean_monthly_hhi":mhhi,
            "difference_annual_minus_monthly_mean":hhi.zip(mhhi).map(|(a,b)|a-b),"eligible":eligible==12}));
    }}}out
}
fn build_network(mi:&BTreeMap<K,Value>,si:&BTreeMap<K,Vec<Value>>,items:&[(String,String)])->Vec<Value>{
    let mut m=BTreeMap::<(u32,String,String),(String,f64,BTreeSet<String>,BTreeSet<String>)>::new();
    for y in YEARS{for(item,_)in items{for region in PRIMARY{for month in 1..=12{
        let key=(y,item.clone(),region.to_owned(),month);let top=mi.get(&key).and_then(|r|r["top_origin_code"].as_str()).unwrap_or("");
        if let Some(rows)=si.get(&key){for r in rows{let code=r["origin_code"].as_str().unwrap_or("").to_owned();let e=m.entry((y,item.clone(),code)).or_insert((r["origin_label"].as_str().unwrap_or("").to_owned(),0.0,BTreeSet::new(),BTreeSet::new()));
            e.1+=number(&r["quantity_t"]).unwrap_or(0.0);e.2.insert(region.to_owned());if r["origin_code"].as_str()==Some(top){e.3.insert(region.to_owned());}}
        }
    }}}}
    let mut out=Vec::new();
    for((y,item,origin),(label,q,regions,tops))in &m{let total:f64=m.iter().filter(|((yy,it,_),_)|yy==y&&it==item).map(|(_,e)|e.1).sum();
        out.push(json!({"year":y,"item_code":item,"origin_code":origin,"origin_label":label,"quantity_t_all_primary_regions":q,
            "share_of_primary_region_quantity":if total>0.0{Some(q/total)}else{None},"consumer_region_count":regions.len(),
            "consumer_region_codes":regions,"top_origin_region_count":tops.len(),"top_origin_region_codes":tops,
            "survey_frame":if *y==2021{"separate_2021"}else{"2022_2024"}}));
    }out
}
fn build_comparisons(mi:&BTreeMap<K,Value>,si:&BTreeMap<K,Vec<Value>>,items:&[(String,String)])->Vec<Value>{
    let mut out=Vec::new();
    for(item,_)in items{for region in PRIMARY{for month in 1..=12{
        let years:Vec<u32>=[2022,2023,2024].into_iter().filter(|y|mi.get(&(*y,item.clone(),region.to_owned(),month)).is_some_and(|r|r["eligible"]==true)).collect();
        for year in YEARS{let row=mi.get(&(year,item.clone(),region.to_owned(),month));let refs:Vec<_>=if year>=2022{years.iter().copied().filter(|y|*y!=year).collect()}else{vec![]};
            let refmean=mean_share(si,item,region,month,&refs);let own=si.get(&(year,item.clone(),region.to_owned(),month)).cloned().unwrap_or_default();
            let dist=if row.is_some_and(|r|r["eligible"]==true)&&refs.len()>=2{Some(distance(&own,&refmean))}else{None};
            let top=row.and_then(|r|r["top_origin_code"].as_str());let topq=own.iter().find(|r|r["origin_code"].as_str()==top).and_then(|r|number(&r["quantity_t"]));
            out.push(json!({"item_code":item,"region_code":region,"month":month,"year":year,
                "hhi":row.and_then(|r|number(&r["hhi"])),"top_origin_code":row.and_then(|r|r["top_origin_code"].as_str()),
                "top_origin_label":row.and_then(|r|r["top_origin_label"].as_str()),"top_origin_share":row.and_then(|r|number(&r["top_origin_share"])),
                "top_origin_quantity_t":topq,"published_quantity_t":row.and_then(|r|number(&r["published_quantity_t"])),
                "origin_quantity_sum_t":row.and_then(|r|number(&r["origin_quantity_sum_t"])),"coverage_percent":row.and_then(|r|number(&r["coverage_percent"])),
                "same_consumer_area_origin_share":row.and_then(|r|number(&r["same_consumer_area_origin_share"])),
                "published_price_yen_per_kg":row.and_then(|r|number(&r["published_price_yen_per_kg"])),
                "weighted_origin_price_yen_per_kg":row.and_then(|r|number(&r["weighted_origin_price_yen_per_kg"])),
                "weighted_price_coverage_percent":row.and_then(|r|number(&r["weighted_price_coverage_percent"])),
                "weighted_price_eligible":row.is_some_and(|r|r["weighted_price_eligible"]==true),
                "distance_from_leave_one_out_reference":dist,"reference_years":refs,
                "annual_regime":if year==2021{"2021_separate_survey_frame"}else{"2022_2024_central_wholesale_market_frame"}}));
        }
    }}}out
}
fn build_seasonal(mi:&BTreeMap<K,Value>,si:&BTreeMap<K,Vec<Value>>,items:&[(String,String)])->Vec<Value>{
    let mut out=Vec::new();
    for(item,_)in items{for region in PRIMARY{for to in 2..=12{
        let from=to-1;
        let shared:Vec<u32>=[2022,2023,2024].into_iter().filter(|y|
            mi.get(&(*y,item.clone(),region.to_owned(),from)).is_some_and(|r|r["eligible"]==true)
            &&mi.get(&(*y,item.clone(),region.to_owned(),to)).is_some_and(|r|r["eligible"]==true)).collect();
        let a=mean_share(si,item,region,from,&shared);let b=mean_share(si,item,region,to,&shared);
        let season=if shared.len()>=2{Some(distance_from_means(&a,&b))}else{None};
        for target in [2022,2023,2024]{
            let leave:Vec<_>=shared.iter().copied().filter(|y|*y!=target).collect();
            let ba=mean_share(si,item,region,from,&leave);let bb=mean_share(si,item,region,to,&leave);
            let baseline=if leave.len()>=2{Some(distance_from_means(&ba,&bb))}else{None};
            let target_change=if mi.get(&(target,item.clone(),region.to_owned(),from)).is_some_and(|r|r["eligible"]==true)
                &&mi.get(&(target,item.clone(),region.to_owned(),to)).is_some_and(|r|r["eligible"]==true){
                Some(total_variation(si.get(&(target,item.clone(),region.to_owned(),from)).map(Vec::as_slice).unwrap_or(&[]),si.get(&(target,item.clone(),region.to_owned(),to)).map(Vec::as_slice).unwrap_or(&[])))
            }else{None};
            out.push(json!({"item_code":item,"region_code":region,"from_month":from,"to_month":to,"target_year":target,
                "reference_years":shared,"leave_one_out_reference_years":leave,"seasonal_reference_change_index":season,
                "target_year_change_index":target_change,"leave_one_out_baseline_change_index":baseline,
                "year_specific_deviation":target_change.zip(baseline).map(|(a,b)|a-b),"eligible":season.is_some()}));
        }
    }}}out
}
fn distance_from_means(a:&BTreeMap<String,f64>,b:&BTreeMap<String,f64>)->f64{
    let keys:BTreeSet<_>=a.keys().chain(b.keys()).collect();keys.into_iter().map(|k|(a.get(k).copied().unwrap_or(0.0)-b.get(k).copied().unwrap_or(0.0)).abs()).sum::<f64>()/2.0
}
fn build_sensitivity(mi:&BTreeMap<K,Value>,si:&BTreeMap<K,Vec<Value>>)->Vec<Value>{
    let mut out=Vec::new();
    for threshold in [90.0,95.0,99.0]{for year in YEARS{
        let applicable:Vec<_>=mi.iter().filter(|((y,_,_,_),_)|*y==year).collect();
        let eligible:Vec<_>=applicable.iter().filter(|(_,r)|number(&r["coverage_percent"]).is_some_and(|c|c>=threshold)&&number(&r["published_quantity_t"]).is_some_and(|q|q>0.0)).collect();
        let mut changes=Vec::new();let mut switches=0;
        for ((y,item,region,month),r) in mi{if *y!=year||*month==1||!number(&r["coverage_percent"]).is_some_and(|c|c>=threshold)||!number(&r["published_quantity_t"]).is_some_and(|q|q>0.0){continue;}
            if let Some(prev)=mi.get(&(*y,item.clone(),region.clone(),month-1)){if number(&prev["coverage_percent"]).is_some_and(|c|c>=threshold)&&number(&prev["published_quantity_t"]).is_some_and(|q|q>0.0){
                changes.push(total_variation(si.get(&(*y,item.clone(),region.clone(),month-1)).map(Vec::as_slice).unwrap_or(&[]),si.get(&(*y,item.clone(),region.clone(),*month)).map(Vec::as_slice).unwrap_or(&[])));
                if prev["top_origin_code"]!=r["top_origin_code"]{switches+=1;}
            }}
        }
        let hhis:Vec<f64>=eligible.iter().filter_map(|(_,r)|number(&r["hhi"])).collect();
        out.push(json!({"year":year,"coverage_threshold_percent":threshold,"eligible_monthly_rows":eligible.len(),
            "total_monthly_rows":applicable.len(),"eligible_share_percent":if applicable.is_empty(){None}else{Some(eligible.len() as f64/applicable.len() as f64*100.0)},
            "mean_monthly_hhi":mean(&hhis),"eligible_adjacent_month_pairs":changes.len(),"major_origin_switches":switches,"mean_composition_change_index":mean(&changes)}));
    }}out
}
fn mean(v:&[f64])->Option<f64>{if v.is_empty(){None}else{Some(v.iter().sum::<f64>()/v.len() as f64)}}
