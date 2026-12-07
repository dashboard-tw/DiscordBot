//! What each row shows: its fields, its image, how many fit on a page.

use super::markup::format_value;
use serde_json::{Map, Value};
use twdash_core::datasets::Endpoint;
use twdash_core::presentation::Presentation;
use twdash_render::format::{Field, width};

pub(super) fn image_key(
    dataset: &str,
    endpoint: Endpoint,
    fields: &[Field],
) -> Option<&'static str> {
    if matches!(endpoint, Endpoint::Sites) {
        None
    } else if fields.iter().any(|f| f.key == "image_url") {
        Some("image_url")
    } else if matches!(
        dataset,
        "radar_image" | "satellite_image" | "radar_layer" | "cloud_layer" | "wind_layer"
    ) {
        Some("url")
    } else {
        None
    }
}

pub(super) fn page_size(dataset: &str, endpoint: Endpoint, fields: &[Field]) -> usize {
    if image_key(dataset, endpoint, fields).is_some() {
        1
    } else {
        3
    }
}

pub(super) fn fields_for<'a>(info: &'a Presentation, endpoint: Endpoint) -> &'a [Field] {
    if matches!(endpoint, Endpoint::Sites) {
        info.site_fields
    } else {
        info.fields
    }
}

/// The image of a row as an absolute http(s) URL, resolving dashboard.tw paths.
pub fn row_image(
    dataset: &str,
    endpoint: Endpoint,
    fields: &[Field],
    row: &Value,
) -> Option<String> {
    let key = image_key(dataset, endpoint, fields)?;
    let raw = row.get(key)?.as_str()?.trim();
    if raw.is_empty() {
        return None;
    }
    let url = reqwest::Url::parse("https://dashboard.tw")
        .ok()?
        .join(raw)
        .ok()?;
    (matches!(url.scheme(), "http" | "https") && url.host_str().is_some()).then(|| url.to_string())
}

/// Field lines of one row: short values share a line, long ones get their own.
pub(super) fn row_lines(
    row: &Map<String, Value>,
    fields: &[Field],
    skip: &[&str],
    limit: usize,
) -> (Vec<String>, usize) {
    let mut lines: Vec<String> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    let mut current_width = 0;
    let mut used = 0;
    let mut hidden = 0;
    for field in fields {
        if skip.contains(&field.key) {
            continue;
        }
        let Some(value) = row.get(field.key).and_then(|v| format_value(field, v)) else {
            continue;
        };
        let plain_width = width(field.label) + width(&value).min(40);
        if used > limit {
            hidden += 1;
            continue;
        }
        if plain_width <= 30 {
            let part = format!("{} **{value}**", field.label);
            if current_width + plain_width + 3 > 58 && !current.is_empty() {
                lines.push(current.join("　·　"));
                current.clear();
                current_width = 0;
            }
            current_width += plain_width + 3;
            used += part.len();
            current.push(part);
        } else {
            if !current.is_empty() {
                lines.push(current.join("　·　"));
                current.clear();
                current_width = 0;
            }
            let line = format!("{}：{value}", field.label);
            used += line.len();
            lines.push(line);
        }
    }
    if !current.is_empty() {
        lines.push(current.join("　·　"));
    }
    (lines, hidden)
}
