use super::{
    detail::build_detail,
    error::build_error,
    list::{Extras, build_view},
    render::{attach_sites, unnamed_site_key},
    rows::row_image,
    state::{State, county_code},
    theme::{ACCENT, ERROR_ACCENT},
};
use serde_json::json;
use serde_json::{Map, Value};
use std::time::Duration;
use twdash_core::datasets::{DatasetResponse, Endpoint};
use twdash_core::presentation::presentation;
use twdash_render::{
    chart::{self, ChartKind},
    format::{self, Kind},
};

fn response(body: Value) -> DatasetResponse<Value> {
    DatasetResponse {
        body,
        cached: false,
        stale: false,
        age: Duration::ZERO,
        version: 1,
    }
}

fn no_extras() -> Extras<'static> {
    Extras {
        chart: None,
        media: None,
        media_alt: String::new(),
    }
}

/// Every component in the payload, depth first.
fn walk(value: &Value, out: &mut Vec<Value>) {
    if let Some(items) = value.as_array() {
        for item in items {
            walk(item, out);
        }
    } else if value.is_object() {
        out.push(value.clone());
        for key in ["components", "accessory"] {
            if let Some(child) = value.get(key) {
                walk(child, out);
            }
        }
    }
}

fn components(view: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    walk(view, &mut out);
    out
}

fn text(view: &Value) -> String {
    components(view)
        .iter()
        .filter_map(|c| c.get("content").and_then(Value::as_str).map(str::to_owned))
        .collect::<Vec<_>>()
        .join("\n")
}

fn is_emoji(c: char) -> bool {
    matches!(c as u32, 0x1F000..=0x1FFFF | 0x2600..=0x27BF | 0x2B00..=0x2BFF | 0xFE0F | 0x2190..=0x21FF | 0x23E9..=0x23FA)
}

fn custom_ids(view: &Value) -> Vec<String> {
    components(view)
        .iter()
        .filter_map(|c| {
            c.get("custom_id")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .collect()
}

#[test]
fn state_round_trips_through_custom_ids() {
    let state = State {
        dataset: "weather_obs".into(),
        endpoint: Endpoint::Sites,
        county: Some("63000".into()),
        site: Some("466920".into()),
        page: 3,
        measure: Some(2),
        chart: Some(ChartKind::Bar),
        owner: 123_456_789_012_345_678,
    };
    let id = state.id("g").unwrap();
    assert!(id.len() <= 100);
    assert_eq!(State::parse(&id), Some(("g".to_owned(), state.clone())));
    let plain = State::new("aqi_obs", Endpoint::Latest, None, None, 1, 1);
    assert_eq!(State::parse(&plain.id("c").unwrap()).unwrap().1, plain);
    assert!(State::parse("other|g|x").is_none());
    assert!(State::parse("ds|g|bad-name|l|-|1|-|-|1|").is_none());
    assert!(State::parse("ds|g|weather_obs|l|-|0|-|-|1|").is_none());
    let long = State::new(
        "weather_obs",
        Endpoint::Latest,
        None,
        Some("x".repeat(90)),
        1,
        1,
    );
    assert!(
        long.id("g").is_none(),
        "ids over 100 characters are not used"
    );
}

#[test]
fn county_input_accepts_names_codes_and_empty_values() {
    for input in ["台北市", "臺北市", " 63000 "] {
        assert_eq!(county_code(Some(input.into())), Ok(Some("63000".into())));
    }
    assert_eq!(county_code(None), Ok(None));
    assert_eq!(county_code(Some("  ".into())), Ok(None));
    assert!(county_code(Some("invalid".into())).is_err());
}

#[test]
fn cards_page_rows_and_reject_out_of_range_pages() {
    let rows: Vec<_> = (1..=4)
        .map(|id| json!({"station_id": format!("station-{id}"), "temp_c": 25.5}))
        .collect();
    let body = response(json!({"data": rows}));
    let state = State::new("weather_obs", Endpoint::Latest, None, None, 1, 7);
    let first = build_view(&state, &body, &no_extras()).unwrap();
    let content = text(&first);
    assert!(content.contains("共 **4** 筆，第 **1–3** 筆"), "{content}");
    assert!(content.contains("station-1") && content.contains("station-3"));
    assert!(!content.contains("station-4"));

    let second = build_view(&state.with(|s| s.page = 2), &body, &no_extras()).unwrap();
    let content = text(&second);
    assert!(content.contains("station-4") && content.contains("25.5"));
    let page_label = components(&second).iter().find_map(|c| {
        c.get("label")
            .and_then(Value::as_str)
            .filter(|l| l.contains(" / "))
            .map(str::to_owned)
    });
    assert_eq!(page_label.as_deref(), Some("2 / 2"));

    for page in [0, 3] {
        assert!(build_view(&state.with(|s| s.page = page), &body, &no_extras()).is_err());
    }
}

#[test]
fn cards_are_valid_components_v2_with_controls_outside_the_container() {
    let rows: Vec<_> = (0..30)
        .map(|i| json!({"county_code": "63000", "name": format!("醫院 {i}"), "level": "regional", "phone": "02-1234"}))
        .collect();
    let state = State::new("medical_facility", Endpoint::Latest, None, None, 2, 9);
    let view = build_view(&state, &response(json!({"data": rows})), &no_extras()).unwrap();
    let top = view.as_array().unwrap();
    assert_eq!(top[0]["type"], 17, "content is one container");
    assert!(
        top[1..].iter().all(|c| c["type"] == 1),
        "controls are top-level action rows"
    );
    assert!(components(&view).len() <= 40);
    let ids = custom_ids(&view);
    let unique: std::collections::HashSet<_> = ids.iter().collect();
    assert_eq!(unique.len(), ids.len(), "custom ids are unique");
    assert!(ids.iter().all(|id| State::parse(id).is_some()));
    assert!(
        ids.iter().any(|id| id.starts_with("ds|d3|")),
        "rows have detail buttons"
    );
    // County menu lists every county plus "all".
    let menu = components(&view)
        .into_iter()
        .find(|c| c["type"] == 3)
        .unwrap();
    assert_eq!(menu["options"].as_array().unwrap().len(), 23);
}

#[test]
fn row_text_uses_labels_code_names_and_county_names() {
    let row = json!({
        "serial": "Q1", "kind": "sale", "county_code": "10004", "district": "湖口鄉",
        "total_price": 267_576, "special": false, "deal_date": "2026-06-16"
    });
    let state = State::new("real_estate", Endpoint::Latest, None, None, 1, 1);
    let content =
        text(&build_view(&state, &response(json!({"data": [row]})), &no_extras()).unwrap());
    assert!(content.contains("### 新竹縣 湖口鄉"), "{content}");
    assert!(content.contains("類型 **買賣**"), "{content}");
    assert!(content.contains("267,576 元"), "{content}");
    assert!(!content.contains("sale"), "codes are translated: {content}");
    assert!(
        !content.contains("縣市"),
        "county is in the title, not repeated: {content}"
    );
}

#[test]
fn station_names_replace_bare_ids_in_cards_and_charts() {
    let mut rows = vec![
        json!({"site_id": 11, "aqi": 62}),
        json!({"site_id": 12, "aqi": 65}),
        json!({"site_id": 999, "aqi": 40}),
    ];
    let sites = vec![
        json!({"site_id": 11, "name": "士林", "county_code": "63000"}),
        json!({"site_id": 12, "name": "中山", "county_code": "63000"}),
    ];
    attach_sites(&mut rows, &sites);
    assert_eq!(rows[0]["name"], "士林");
    assert_eq!(rows[1]["county_code"], "63000");
    assert!(
        rows[2].get("name").is_none(),
        "unknown stations keep their id"
    );

    let state = State::new("aqi_obs", Endpoint::Latest, None, None, 1, 1);
    let content = text(
        &build_view(
            &state,
            &response(json!({"data": rows.clone()})),
            &no_extras(),
        )
        .unwrap(),
    );
    assert!(content.contains("### 臺北市 士林"), "{content}");

    let fields = presentation("aqi_obs").fields;
    let (_, spec) =
        chart::plan("空品", "", fields, &rows, Some("aqi"), Some(ChartKind::Bar)).unwrap();
    let chart::ChartData::Bar(bars) = spec.data else {
        panic!("bar chart")
    };
    assert!(
        bars.iter().any(|(label, _)| label == "臺北市 中山"),
        "{bars:?}"
    );

    // Rows that already have names are left alone, and so are rows without a station id.
    let mut named = vec![json!({"site_id": 11, "name": "自訂"})];
    attach_sites(&mut named, &sites);
    assert_eq!(named[0]["name"], "自訂");
    assert!(unnamed_site_key(&[json!({"aqi": 1})]).is_none());
}

#[test]
fn detail_lists_every_field_and_errors_for_missing_rows() {
    let row = json!({"name": "臺北市立聯合醫院", "phone": "(02)2555", "departments": "內科,外科"});
    let state = State::new("medical_facility", Endpoint::Latest, None, None, 1, 1);
    let body = response(json!({"data": [row]}));
    let content = text(&build_detail(&state, &body, 0).unwrap());
    assert!(content.contains("臺北市立聯合醫院") && content.contains("內科,外科"));
    assert!(build_detail(&state, &body, 5).is_err());
}

#[test]
fn image_rows_resolve_site_paths_and_reject_other_schemes() {
    let fields = presentation("radar_image").fields;
    let row = json!({"url": "/images/radar.png"});
    assert_eq!(
        row_image("radar_image", Endpoint::Latest, fields, &row).as_deref(),
        Some("https://dashboard.tw/images/radar.png")
    );
    for url in [
        json!(null),
        json!("  "),
        json!("javascript:alert(1)"),
        json!("file:///x.png"),
    ] {
        assert!(
            row_image(
                "radar_image",
                Endpoint::Latest,
                fields,
                &json!({ "url": url })
            )
            .is_none()
        );
    }
    assert!(row_image("radar_image", Endpoint::Sites, fields, &row).is_none());
}

#[test]
fn media_and_chart_controls_are_added_when_present() {
    let rows: Vec<Value> = format::COUNTIES
        .iter()
        .enumerate()
        .map(|(i, (_, code))| json!({"county_code": code, "station_id": format!("S{i}"), "temp_c": 10 + i, "humidity_pct": 50 + i}))
        .collect();
    let fields = presentation("weather_obs").fields;
    let (options, _) = chart::plan("天氣", "", fields, &rows, None, None).unwrap();
    let extras = Extras {
        chart: Some(&options),
        media: Some("attachment://chart.png".into()),
        media_alt: "圖".into(),
    };
    let state = State::new("weather_obs", Endpoint::Latest, None, None, 1, 1);
    let view = build_view(&state, &response(json!({"data": rows})), &extras).unwrap();
    let all = components(&view);
    assert!(all.iter().any(|c| c["type"] == 12), "media gallery");
    assert!(
        custom_ids(&view).iter().any(|id| id.starts_with("ds|m|")),
        "measure menu"
    );
    assert!(
        custom_ids(&view).iter().any(|id| id.starts_with("ds|km|")),
        "chart kind buttons"
    );
    assert!(all.len() <= 40);
}

#[test]
fn errors_render_as_red_containers() {
    let view = build_error("出錯了");
    assert_eq!(view[0]["type"], 17);
    assert_eq!(view[0]["accent_color"], ERROR_ACCENT);
    assert!(text(&view).contains("出錯了"));
}

#[test]
fn single_page_commands_have_no_page_parameter() {
    let commands = crate::commands::all();
    for name in [
        "radar_image",
        "satellite_image",
        "radar_layer",
        "cloud_layer",
        "wind_layer",
        "power_load",
    ] {
        let command = commands
            .iter()
            .flat_map(|group| &group.subcommands)
            .find(|command| command.identifying_name == name)
            .unwrap();
        assert!(
            !command.parameters.iter().any(|p| p.name == "page"),
            "{name}"
        );
    }
}

#[test]
fn every_dataset_card_fits_discord_limits() {
    for (dataset, _, _) in twdash_core::models::DATASETS {
        let info = presentation(dataset);
        let row: Map<String, Value> = info
            .fields
            .iter()
            .map(|f| {
                (
                    f.key.to_owned(),
                    match f.kind {
                        Kind::Number | Kind::Integer => json!(12_345.678),
                        Kind::Boolean => json!(true),
                        Kind::Timestamp => json!("2026-12-04T11:29:09+08:00"),
                        Kind::Date => json!("2026-12-04"),
                        Kind::County => json!("63000"),
                        _ => json!("測試資料".repeat(20)),
                    },
                )
            })
            .collect();
        let rows = vec![Value::Object(row); 5];
        let state = State::new(
            dataset,
            Endpoint::Latest,
            None,
            None,
            1,
            123_456_789_012_345_678,
        );
        let view = build_view(&state, &response(json!({"data": rows})), &no_extras()).unwrap();
        assert!(components(&view).len() <= 40, "{dataset}");
        assert!(text(&view).chars().count() <= 4000, "{dataset}");
        assert_eq!(
            view[0]["accent_color"], ACCENT,
            "{dataset}: one accent colour"
        );
        let shown = view.to_string();
        assert!(
            !shown.chars().any(is_emoji),
            "{dataset}: no decorative emoji in {shown}"
        );
    }
}

#[test]
fn field_values_are_escaped_for_discord() {
    use super::markup::format_value;
    let text = format::field("name", "名稱", "", Kind::Text, &[]);
    assert_eq!(
        format_value(&text, &json!("<@1> *x*")).unwrap(),
        r"‹＠1> \*x\*"
    );
    let time = format::field("observed_at", "時間", "", Kind::Timestamp, &[]);
    assert_eq!(
        format_value(&time, &json!("2026-12-04T11:29:09+08:00")).unwrap(),
        "<t:1796354949:s>"
    );
    let price = format::field("price", "總價", "元", Kind::Integer, &[]);
    assert_eq!(
        format_value(&price, &json!(4_063_994)).unwrap(),
        "4,063,994 元"
    );
}
