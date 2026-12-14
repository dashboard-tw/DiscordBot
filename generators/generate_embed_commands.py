import json
from common import ROOT, arguments, field_entry, read_json, write_rust

args = arguments('Generate user-facing Discord commands and Embed field metadata.')
root = ROOT
catalog = read_json(args.catalog)['data']
outputs = {}
single_page = {'radar_image', 'satellite_image', 'radar_layer', 'cloud_layer', 'wind_layer', 'power_load'}
aliases = {'weather_obs':'observation','county_forecast':'forecast','rain_obs':'rain','aqi_obs':'air_quality','uv_obs':'uv','reservoir_obs':'reservoir','bike_availability':'bike','tra_live':'train','ev_live':'charging','election':'results'}
names = {"weather": "天氣", "uv": "紫外線", "rain": "雨量", "observation": "天氣觀測", "forecast": "天氣預報", "radar_image": "雷達回波圖", "satellite_image": "衛星雲圖", "radar_layer": "雷達回波圖層", "cloud_layer": "動態雲圖", "wind_layer": "風場", "town_forecast": "鄉鎮預報", "town_forecast_week": "鄉鎮一週預報", "tide_forecast": "潮汐預報", "sun_moon": "日月出沒", "health_weather": "健康氣象", "climate": "氣候", "marine_obs": "海況監測", "disaster": "防災", "typhoon_track": "颱風路徑", "typhoon_warning": "颱風警報", "weather_warning": "天氣警特報", "earthquake": "顯著有感地震", "earthquake_local": "小區域有感地震", "disaster_alert": "防災示警", "debris_alert": "土石流警戒", "flood_sensor": "淹水感測", "work_closure": "停班停課", "shelter": "避難收容處所", "shelter_report": "收容所開設通報", "fire_incident": "火災事件", "tsunami": "海嘯", "weather_advisory": "低溫高溫濃霧", "environment": "環境", "air_quality": "空氣品質", "aqi_forecast": "空品預報", "reservoir": "水庫水情", "river_level": "河川水位", "river_quality": "河川水質", "waste": "垃圾回收", "drought_alert": "枯旱預警", "recycling": "資源回收量", "aqi_days": "空品概況", "pollution_complaint": "公害陳情", "groundwater_level": "地下水位", "land_subsidence": "地層下陷", "energy": "能源", "power_gen": "機組發電量", "power_region": "各區電力", "power_load": "今日用電", "power_peak_daily": "尖峰備轉", "power_supply_daily": "電力供需", "power_supply_forecast": "電力供需預測", "renewable_month": "再生能源發電", "power_sales": "售電量", "fuel_price": "油價", "fuel_station": "加油站", "charging": "充電站", "crude_oil": "國際原油", "energy_consumption": "能源消費", "renewable_county": "再生能源躉購", "living": "民生", "water_outage": "停水資訊", "water_outage_taipei": "臺北停水", "power_outage": "停電資訊", "water_use": "生活用水量", "medical": "醫療", "medical_facility": "醫事機構", "ltc_facility": "長照據點", "food_rejection": "邊境不合格食品", "dengue_daily": "登革熱", "nhi_visit": "健保就診人次", "er_crowding": "急診壅塞", "nhi_indicator": "健保品質指標", "imaging_device": "影像設備", "self_pay_item": "自付差額特材", "home_care": "居家醫療", "drug_claim": "藥品申報量", "death_cause": "死因統計", "cancer_incidence": "癌症發生", "cdc_weekly": "法定傳染病", "drug_recall": "回收藥品", "ems_month": "緊急救護", "transport": "交通", "freeway_traffic": "國道路況", "rail_alert": "鐵路通阻", "train": "臺鐵列車", "bike": "公共自行車", "flight": "航班動態", "traffic_accident": "交通事故", "car_park": "停車場", "bus_stop": "公車站牌", "vehicle_county": "汽機車登記", "traffic_enforcement": "交通違規取締", "business": "經濟", "econ_indicator": "經濟指標", "income_town": "鄉鎮所得", "tax_revenue": "賦稅收入", "company_county": "公司登記", "market_daily": "匯率股價", "trade": "進出口貿易", "industry_stat": "工業生產", "cpi": "消費者物價", "business_count": "營利事業家數", "invoice_prize_county": "發票中獎", "labor": "勞動", "unemp_county": "失業率", "wage_month": "薪資", "occ_injury": "職業災害", "labor_violation": "違反勞動法令", "migrant_county": "移工人數", "agriculture": "農業", "farm_price": "果菜花卉行情", "poultry_price": "家禽行情", "hog_trade": "毛豬行情", "crop_output": "農產品產量", "fishery": "漁業生產", "agri_disaster_crop": "農作物災損", "land": "住宅建設", "real_estate": "實價登錄", "building_permit": "建造執照", "facility": "公共設施", "aed": "aed", "public_toilet": "公廁", "library": "圖書館", "sports_venue": "運動場館", "library_county": "圖書館統計", "population": "人口", "population_year": "戶數人口", "vital_month": "出生死亡婚姻", "school": "學校名錄", "childcare_center": "托嬰中心", "foreign_resident": "外僑居留", "school_students": "學生數", "dependency": "扶養比", "migration_month": "遷入遷出", "society": "社會", "shelter_animal": "認養動物", "shelter_stats": "收容所統計", "crime_month": "刑事案件", "low_income": "低收入戶", "welfare_facility": "社福機構", "parental_leave": "育嬰留停", "protection_case": "保護通報", "elder_home_county": "老人福利機構", "drug_prosecution_month": "毒品案件", "election": "選舉", "results": "選舉結果", "referendum": "公民投票", "election_live": "即時開票", "tourism": "觀光", "tourism_attraction": "觀光景點", "tourism_hotel": "旅館民宿", "visitor_arrival": "來台旅客", "tourism_spot_visitors": "遊憩據點人次"}
def literal(value):
    return json.dumps(value, ensure_ascii=False)

presentation_dir = root / 'crates/twdash-core/src/presentation'
commands_dir = root / 'crates/twdash-bot/src/commands/categories'
topics = []
for topic in catalog['topics']:
    datasets = [d for d in catalog['datasets'] if d['topic'] == topic['id']]
    group = topic['id']
    topics.append(group)
    names = [aliases.get(d['id'], d['id']) for d in datasets]
    command_names = names + (['stations'] if group == 'weather' else [])
    metadata = ['use super::Presentation;', 'use crate::schema::{Field, Kind};',
                f'/// Display metadata for the {topic["name"]} datasets.',
                'pub(super) fn lookup(dataset: &str) -> Option<Presentation> { Some(match dataset {']
    text = 'use crate::app::{Context, Data, Error};\nuse crate::cards::send_dataset;\nuse twdash_core::datasets::Endpoint;\n'
    if group == 'weather':
        text += 'use crate::commands::stations::stations;\n'
    text += f'#[poise::command(rename = {literal(names[group])}, slash_command, subcommands(' + ', '.join(literal(n) for n in command_names) + '))]\n'
    text += f'pub async fn {group}(_ctx: Context<\'_>) -> Result<(), Error> {{ Ok(()) }}\n'
    for dataset, name in zip(datasets, names):
        identifier = dataset['id']
        text += f'#[poise::command(rename = {literal(names[name])}, slash_command)]\n'
        text += f'pub async fn {name}(ctx: Context<\'_>,\n'
        if dataset['has_county']:
            text += '#[description = "縣市名稱或五位數代碼，例如臺北市或63000"] county: Option<String>,\n'
        if dataset['has_sites']:
            text += '#[description = "測站或觀測點代碼"] site: Option<String>,\n#[description = "顯示測站清單以查找代碼"] stations: Option<bool>,\n'
        if identifier not in single_page:
            text += '#[description = "顯示頁碼"] page: Option<u32>,\n'
        text += ') -> Result<(), Error> {\n'
        endpoint = 'if stations.unwrap_or(false) { Endpoint::Sites } else { Endpoint::Latest }' if dataset['has_sites'] else 'Endpoint::Latest'
        page = 'None' if identifier in single_page else 'page'
        text += f'send_dataset(ctx, "{identifier}", {endpoint}, {"county" if dataset["has_county"] else "None"}, {"site" if dataset["has_sites"] else "None"}, {page}).await\n}}\n'
        def fields(key):
            return '&[' + ','.join(field_entry(f['name'], f.get('description', ''), f.get('unit', ''), f.get('type', 'string')) for f in dataset.get(key, [])) + ']'
        metadata.append(f'{literal(identifier)} => Presentation {{ title: {literal(dataset["name"])}, topic: {literal(group)}, source_url: {literal(dataset.get("source_url") or "")}, county: {str(dataset["has_county"]).lower()}, fields: {fields("latest_fields")}, site_fields: {fields("site_fields")} }},')
    metadata.append('_ => return None, }) }')
    outputs[presentation_dir / f'{group}.rs'] = '\n'.join(metadata) + '\n'
    text += 'pub fn command() -> poise::Command<Data, Error> {\n'
    text += f'let mut command = {group}();\ncommand.description = Some({literal(topic["name"]+"資訊查詢")}.into());\n'
    text += 'for subcommand in &mut command.subcommands { subcommand.description = Some(match subcommand.identifying_name.as_ref() {\n'
    for d,n in zip(datasets,names):
        text += f'{literal(n)} => {literal("查詢"+d["name"])},\n'
    if group == 'weather':
        text += '"stations" => "查詢氣候、健康氣象、海況、潮汐與鄉鎮預報的測站清單",\n'
    text += '_ => "資訊查詢",\n}.into()); }\ncommand\n}\n'
    outputs[commands_dir / f'{group}.rs'] = text

modules = ''.join(f'mod {t};\n' for t in sorted(topics))
lookups = ', '.join(f'{t}::lookup' for t in topics)
outputs[presentation_dir / 'mod.rs'] = f'''//! How each dataset is shown: title, topic, source and field labels.
//! Generated by `generators/generate_embed_commands.py`, one file per topic.
{modules}
use crate::schema::Field;

pub struct Presentation {{ pub title: &'static str, pub topic: &'static str, pub source_url: &'static str, pub county: bool, pub fields: &'static [Field], pub site_fields: &'static [Field] }}

const TOPICS: &[fn(&str) -> Option<Presentation>] = &[{lookups}];

pub fn presentation(dataset: &str) -> Presentation {{
    TOPICS.iter().find_map(|lookup| lookup(dataset)).unwrap_or_else(|| match crate::models::stations::metadata(dataset) {{
        Some((title, fields)) => Presentation {{ title, topic: "weather", source_url: "", county: crate::models::stations::DATASETS.iter().any(|(id, county, _)| *id == dataset && *county), fields: &[], site_fields: fields }},
        None => Presentation {{ title: "即時資訊", topic: "", source_url: "", county: false, fields: &[], site_fields: &[] }},
    }})
}}
'''

category_modules = ''.join(f'pub mod {t};\n' for t in sorted(topics))
outputs[commands_dir / 'mod.rs'] = f'''//! One slash command per dashboard.tw topic, with a subcommand per dataset.
//! Generated by `generators/generate_embed_commands.py`.
{category_modules}
use crate::app::{{Data, Error}};

/// Every topic command, in catalog order.
pub fn all() -> Vec<poise::Command<Data, Error>> {{
    vec![{', '.join(f'{t}::command()' for t in topics)}]
}}
'''
write_rust(outputs)
print(f'Generated commands for {len(catalog["datasets"])} datasets and Embed field metadata.')
