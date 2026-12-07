use super::{
    canvas::value_text,
    output::render,
    plan::plan,
    spec::{ChartData, ChartKind},
    style::{HEIGHT, WIDTH},
};
use crate::format::field;
use crate::format::{self, Field, Kind};
use serde_json::Value;
use serde_json::json;

const FIELDS: &[Field] = &[
    field("county_code", "縣市", "", Kind::County, &[]),
    field("name", "測站", "", Kind::Text, &[]),
    field("observed_at", "觀測時間", "", Kind::Timestamp, &[]),
    field("temp_c", "氣溫", "°C", Kind::Number, &[]),
    field("station_id", "測站代碼", "", Kind::Integer, &[]),
];

fn rows() -> Vec<Value> {
    format::COUNTIES
        .iter()
        .enumerate()
        .map(|(i, (name, code))| json!({"county_code": code, "name": format!("{name}站"), "temp_c": 12.0 + i as f64, "station_id": i}))
        .collect()
}

#[test]
fn maps_and_bars_show_one_period_not_an_average() {
    // A forecast: the earliest (current) period wins; past data: the latest rows win.
    for (times, expected) in [
        (
            ["2099-01-01T06:00:00+08:00", "2099-01-01T18:00:00+08:00"],
            10.0,
        ),
        (
            ["2020-01-01T06:00:00+08:00", "2020-01-01T18:00:00+08:00"],
            30.0,
        ),
    ] {
        let rows: Vec<Value> = format::COUNTIES
            .iter()
            .take(6)
            .flat_map(|(_, code)| {
                [
                    json!({"county_code": code, "observed_at": times[0], "temp_c": 10}),
                    json!({"county_code": code, "observed_at": times[1], "temp_c": 30}),
                ]
            })
            .collect();
        for kind in [ChartKind::Map, ChartKind::Bar] {
            let (_, spec) = plan("x", "", FIELDS, &rows, None, Some(kind)).unwrap();
            let values: Vec<f64> = match spec.data {
                ChartData::Map(v) | ChartData::Bar(v) => v.into_iter().map(|(_, v)| v).collect(),
                ChartData::Line(_) => unreachable!(),
            };
            assert!(values.iter().all(|v| *v == expected), "{kind:?} {values:?}");
        }
    }
    assert_eq!(value_text(30.0, "%"), "30%");
    assert_eq!(value_text(1200.0, "元"), "1200 元");
}

fn png_size(bytes: &[u8]) -> (u32, u32) {
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let reader = decoder.read_info().unwrap();
    (reader.info().width, reader.info().height)
}

#[test]
fn county_rows_default_to_a_map_and_can_switch_to_bars() {
    let (options, spec) = plan("氣溫", "氣象署", FIELDS, &rows(), None, None).unwrap();
    assert_eq!(options.kind, ChartKind::Map);
    assert_eq!(options.measure.key, "temp_c");
    assert_eq!(options.measures.len(), 1, "identifiers are not measures");
    assert!(options.kinds.contains(&ChartKind::Bar));
    let png = render(&spec).unwrap();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    assert_eq!(png_size(&png), (WIDTH, HEIGHT));

    let (options, spec) = plan(
        "氣溫",
        "",
        FIELDS,
        &rows(),
        Some("temp_c"),
        Some(ChartKind::Bar),
    )
    .unwrap();
    assert_eq!(options.kind, ChartKind::Bar);
    let ChartData::Bar(items) = &spec.data else {
        panic!()
    };
    assert_eq!(items.len(), 8, "bars stay large enough to read in Discord");
    assert!(items[0].1 >= items[1].1);
    render(&spec).unwrap();
}

#[test]
fn time_rows_draw_lines() {
    let rows: Vec<Value> = (1..=6)
        .map(|d| json!({"name": "臺北", "observed_at": format!("2026-12-0{d}T10:00:00+08:00"), "temp_c": 20 + d}))
        .collect();
    let (options, spec) = plan("氣溫", "", FIELDS, &rows, None, None).unwrap();
    assert_eq!(options.kind, ChartKind::Line);
    let ChartData::Line(series) = &spec.data else {
        panic!()
    };
    assert_eq!(series[0].1.len(), 6);
    render(&spec).unwrap();
}

#[test]
fn rows_without_measures_have_no_chart() {
    let rows = vec![
        json!({"name": "A", "station_id": 1}),
        json!({"name": "B", "station_id": 2}),
    ];
    assert!(plan("x", "", FIELDS, &rows, None, None).is_none());
    assert!(plan("x", "", FIELDS, &[], None, None).is_none());
}
