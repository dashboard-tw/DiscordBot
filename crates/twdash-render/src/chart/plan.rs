//! Choosing a chart for dataset rows: measure, kind, snapshot and aggregation.

use serde_json::{Map, Value};
use std::collections::BTreeMap;

use super::spec::{ChartData, ChartKind, ChartOptions, ChartSpec};
use crate::format::{self, Field, Kind, county_name, plain_value, row_title};
use crate::levels::{self, SERIES};

/// Keys that hold numbers but are not measurements.
pub(super) fn is_identifier(key: &str) -> bool {
    [
        "_id", "code", "_no", "year", "month", "week", "seq", "rank", "serial", "lat", "lon",
    ]
    .iter()
    .any(|part| key.contains(part))
        || matches!(key, "id" | "day" | "width" | "height")
}

pub(super) fn number(value: &Value) -> Option<f64> {
    let n = match value {
        Value::Number(n) => n.as_f64()?,
        Value::String(s) => s.trim().parse().ok()?,
        _ => return None,
    };
    n.is_finite().then_some(n)
}

/// Sortable position of a time value: timestamps, dates, `YYYY-MM` months and years.
pub(super) fn time_position(value: &Value) -> Option<f64> {
    let text = value
        .as_str()
        .map(str::to_owned)
        .or_else(|| value.as_i64().map(|y| y.to_string()))?;
    let text = text.trim();
    let full = match text.len() {
        4 => format!("{text}-01-01T00:00:00+08:00"),
        7 => format!("{text}-01T00:00:00+08:00"),
        10 => format!("{text}T00:00:00+08:00"),
        _ => text.to_owned(),
    };
    format::parse_timestamp(&full).map(|t| t as f64)
}

pub(super) fn time_field(fields: &[Field]) -> Option<&Field> {
    fields
        .iter()
        .find(|f| matches!(f.kind, Kind::Timestamp | Kind::Date))
        .or_else(|| {
            fields.iter().find(|f| {
                matches!(
                    f.key,
                    "month" | "date" | "day" | "year" | "trade_date" | "period"
                )
            })
        })
}

/// Averages are shown with at most one decimal; "59.43" for an AQI reads as noise.
pub(super) fn one_decimal(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

/// Picks the chart for `rows`, honouring a requested measure key and chart kind.
pub fn plan(
    title: &str,
    subtitle: &str,
    fields: &[Field],
    rows: &[Value],
    measure: Option<&str>,
    kind: Option<ChartKind>,
) -> Option<(ChartOptions, ChartSpec)> {
    let rows: Vec<&Map<String, Value>> = rows.iter().filter_map(Value::as_object).collect();
    let measures: Vec<Field> = fields
        .iter()
        .filter(|f| matches!(f.kind, Kind::Number | Kind::Integer) && !is_identifier(f.key))
        .filter(|f| {
            rows.iter()
                .filter(|r| r.get(f.key).and_then(number).is_some())
                .count()
                >= 1
        })
        .take(25)
        .copied()
        .collect();
    let chosen = measure
        .and_then(|key| measures.iter().find(|f| f.key == key))
        .or_else(|| {
            measures
                .iter()
                .find(|f| !f.unit.is_empty() || matches!(f.key, "aqi" | "uvi"))
        })
        .or(measures.first())
        .copied()?;
    let valued: Vec<(&Map<String, Value>, f64)> = rows
        .iter()
        .filter_map(|r| r.get(chosen.key).and_then(number).map(|v| (*r, v)))
        .collect();

    let time = time_field(fields);
    // Maps and bars show one moment: the current period of a forecast, else the latest rows.
    let snapshot: Vec<(&Map<String, Value>, f64)> = match time {
        Some(time) => {
            let at = |row: &Map<String, Value>| row.get(time.key).and_then(time_position);
            let times: Vec<f64> = valued.iter().filter_map(|(r, _)| at(r)).collect();
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0.0, |d| d.as_secs_f64());
            let pick = if times.iter().any(|t| *t > now) {
                times.iter().copied().fold(f64::INFINITY, f64::min)
            } else {
                times.iter().copied().fold(f64::NEG_INFINITY, f64::max)
            };
            valued
                .iter()
                .copied()
                .filter(|(r, _)| at(r).is_none_or(|t| t == pick))
                .collect()
        }
        None => valued.clone(),
    };

    let mut by_county: BTreeMap<String, (f64, usize)> = BTreeMap::new();
    for (row, value) in &snapshot {
        if let Some(code) = row
            .get("county_code")
            .and_then(Value::as_str)
            .filter(|c| county_name(c).is_some())
        {
            let entry = by_county.entry(code.trim().to_owned()).or_default();
            entry.0 += value;
            entry.1 += 1;
        }
    }
    let mut series: BTreeMap<String, Vec<(f64, String, f64)>> = BTreeMap::new();
    if let Some(time) = time {
        for (row, value) in &valued {
            let Some(x) = row.get(time.key).and_then(time_position) else {
                continue;
            };
            let label = row
                .get(time.key)
                .and_then(|v| plain_value(&Field { unit: "", ..*time }, v))
                .unwrap_or_default();
            // "2026-12-07 18:00" reads as "12/07 18:00" on a crowded axis.
            let label = match label.as_bytes() {
                [_, _, _, _, b'-', _, _, b'-', _, _, b' ', ..] => {
                    format!("{}/{}", &label[5..7], &label[8..])
                }
                _ => label,
            };
            let mut without_time: Map<String, Value> = (*row).clone();
            without_time.remove(time.key);
            for key in [
                "observed_at",
                "starts_at",
                "ends_at",
                "updated_at",
                "fetched_at",
            ] {
                without_time.remove(key);
            }
            let name = row_title(&without_time, fields)
                .map(|(t, _)| t)
                .unwrap_or_else(|| chosen.label.to_owned());
            series.entry(name).or_default().push((x, label, *value));
        }
    }
    let mut series: Vec<_> = series.into_iter().filter(|(_, p)| p.len() >= 3).collect();
    for (_, points) in &mut series {
        points.sort_by(|a, b| a.0.total_cmp(&b.0));
        points.dedup_by(|a, b| a.0 == b.0);
    }
    // Longest series first, then the highest latest value.
    let last = |points: &[(f64, String, f64)]| points.last().map_or(f64::NEG_INFINITY, |p| p.2);
    series.sort_by(|a, b| {
        b.1.len()
            .cmp(&a.1.len())
            .then(last(&b.1).total_cmp(&last(&a.1)))
    });
    series.truncate(SERIES.len());

    let mut bars: Vec<(String, f64, usize)> = Vec::new();
    for (row, value) in &snapshot {
        let Some((mut label, keys)) = row_title(row, fields) else {
            continue;
        };
        // A bare station number means nothing on its own; name the field it came from.
        if label.chars().all(|c| c.is_ascii_digit()) {
            if let Some(field) = keys
                .first()
                .and_then(|k| fields.iter().find(|f| f.key == *k))
            {
                label = format!("{} {label}", field.label);
            }
        }
        match bars.iter_mut().find(|(l, _, _)| *l == label) {
            Some(bar) => {
                bar.1 += value;
                bar.2 += 1;
            }
            None => bars.push((label, *value, 1)),
        }
    }
    let mut bars: Vec<(String, f64)> = bars
        .into_iter()
        .map(|(l, sum, n)| (l, one_decimal(sum / n as f64)))
        .collect();
    bars.sort_by(|a, b| b.1.total_cmp(&a.1));
    bars.truncate(8);

    let mut kinds = Vec::new();
    if by_county.len() >= 5 {
        kinds.push(ChartKind::Map);
    }
    if !series.is_empty() {
        kinds.push(ChartKind::Line);
    }
    if bars.len() >= 2 {
        kinds.push(ChartKind::Bar);
    }
    let kind = kind
        .filter(|k| kinds.contains(k))
        .or(kinds.first().copied())?;
    let values: Vec<f64> = match kind {
        ChartKind::Map => by_county.values().map(|(sum, n)| sum / *n as f64).collect(),
        ChartKind::Bar => bars.iter().map(|(_, v)| *v).collect(),
        ChartKind::Line => valued.iter().map(|(_, v)| *v).collect(),
    };
    let data = match kind {
        ChartKind::Map => ChartData::Map(
            by_county
                .into_iter()
                .map(|(c, (sum, n))| (c, one_decimal(sum / n as f64)))
                .collect(),
        ),
        ChartKind::Bar => ChartData::Bar(bars),
        ChartKind::Line => ChartData::Line(series),
    };
    let spec = ChartSpec {
        title: title.to_owned(),
        subtitle: subtitle.to_owned(),
        measure: chosen.label.to_owned(),
        unit: chosen.unit.to_owned(),
        levels: levels::scale_for(chosen.key, chosen.unit, &values),
        data,
    };
    Some((
        ChartOptions {
            measures,
            kinds,
            measure: chosen,
            kind,
        },
        spec,
    ))
}
