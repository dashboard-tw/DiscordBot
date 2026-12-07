use serde_json::Value;
use twdash_core::schema::{Field, Kind, county_name};

use super::{format_number, parse_timestamp, truncate};

/// The main text of one field value, split by where it came from.
#[derive(Debug, Clone, PartialEq)]
pub enum Piece {
    /// Text built here (labels, county names, numbers); safe to show as it is.
    Ready(String),
    /// Text from upstream, to be escaped and cut to `limit` characters.
    Upstream { text: String, limit: usize },
    /// A point in time, and the text it was read from.
    Time { unix: i64, raw: String },
}

/// One field value ready to be written out, with the field's unit if it has one.
#[derive(Debug, Clone, PartialEq)]
pub struct Formatted {
    pub piece: Piece,
    pub unit: &'static str,
}

/// The parts of one field value, or `None` when it is empty or hidden.
pub fn format_parts(field: &Field, value: &Value) -> Option<Formatted> {
    if field.kind == Kind::Hidden {
        return None;
    }
    let text = match value {
        Value::Null => return None,
        Value::String(s) if s.trim().is_empty() => return None,
        Value::Bool(b) => {
            let piece = Piece::Ready(if *b { "是" } else { "否" }.to_owned());
            return Some(Formatted { piece, unit: "" });
        }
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
    let upstream = |text: String, limit| Piece::Upstream { text, limit };
    let piece = if let Some((_, label)) = field.values.iter().find(|(code, _)| *code == text) {
        Piece::Ready((*label).to_owned())
    } else {
        match field.kind {
            Kind::County => county_name(&text)
                .map_or_else(|| upstream(text, 20), |name| Piece::Ready(name.to_owned())),
            Kind::Timestamp => match parse_timestamp(&text) {
                Some(unix) => Piece::Time { unix, raw: text },
                None => upstream(text, 40),
            },
            Kind::Number | Kind::Integer => match text.parse::<f64>() {
                Ok(v) if v.is_finite() => Piece::Ready(format_number(v, field.key)),
                _ => upstream(text, 40),
            },
            _ => upstream(text, 160),
        }
    };
    Some(Formatted {
        piece,
        unit: field.unit,
    })
}

/// Plain text for places that cannot render markup, such as chart labels.
pub fn plain_value(field: &Field, value: &Value) -> Option<String> {
    let Formatted { piece, unit } = format_parts(field, value)?;
    let text = match piece {
        Piece::Ready(text) => text,
        Piece::Upstream { text, limit } => truncate(&text, limit),
        // Shown as published (Taiwan time), minutes only.
        Piece::Time { raw, .. } => match raw.split_once(['T', ' ']) {
            Some((date, time)) => format!("{date} {}", time.get(..5).unwrap_or(time)),
            None => truncate(&raw, 40),
        },
    };
    Some(if unit.is_empty() {
        text
    } else {
        format!("{text} {}", truncate(unit, 16))
    })
}
