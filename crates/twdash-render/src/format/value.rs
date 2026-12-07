use discordrs::formatters::TimestampStyle;
use serde_json::Value;
use twdash_core::schema::{Field, Kind, county_name};

use super::{clean, discord_time, format_number, parse_timestamp};

/// The display text of one field value, or `None` when it is empty or hidden.
pub fn format_value(field: &Field, value: &Value) -> Option<String> {
    if field.kind == Kind::Hidden {
        return None;
    }
    let text = match value {
        Value::Null => return None,
        Value::String(s) if s.trim().is_empty() => return None,
        Value::Bool(b) => return Some(if *b { "是" } else { "否" }.to_owned()),
        Value::Number(n) => n.as_f64().map(|v| format_number(v, field.key))?,
        Value::String(s) => s.trim().to_owned(),
        Value::Array(items) => items
            .iter()
            .filter_map(|v| match v {
                Value::String(s) => Some(s.clone()),
                Value::Number(n) => Some(n.to_string()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("、"),
        Value::Object(_) => return None,
    };
    if text.is_empty() {
        return None;
    }
    if let Some((_, label)) = field.values.iter().find(|(code, _)| *code == text) {
        return Some((*label).to_owned());
    }
    let text = match field.kind {
        Kind::County => county_name(&text).map_or_else(|| clean(&text, 20), str::to_owned),
        Kind::Timestamp => parse_timestamp(&text).map_or_else(
            || clean(&text, 40),
            |unix| discord_time(unix, TimestampStyle::ShortDateShortTime),
        ),
        Kind::Number | Kind::Integer => match text.parse::<f64>() {
            Ok(v) if v.is_finite() => format_number(v, field.key),
            _ => clean(&text, 40),
        },
        _ => clean(&text, 160),
    };
    Some(if field.unit.is_empty() {
        text
    } else {
        format!("{text} {}", clean(field.unit, 16))
    })
}

/// Plain text for places that cannot render markup, such as chart labels.
pub fn plain_value(field: &Field, value: &Value) -> Option<String> {
    let text = match (field.kind, value) {
        (Kind::Timestamp, Value::String(s)) => {
            let (date, time) = s.split_once('T')?;
            format!("{date} {}", time.get(..5)?)
        }
        _ => format_value(field, value)?,
    };
    Some(text.replace('\\', ""))
}
