use serde_json::{Map, Value};
use twdash_core::schema::{Field, Kind, county_name, field};

use super::plain_value;

/// Field keys that name a row, in priority order.
const SUBJECT_KEYS: &[&str] = &[
    "name",
    "station_name",
    "site_name",
    "hosp_name",
    "well_name",
    "unit_name",
    "plant_name",
    "team_name",
    "airline_name",
    "name_zh",
    "title",
    "headline",
    "crop",
    "product",
    "series",
    "indicator",
    "item",
    "spot",
    "place",
    "company",
    "market",
    "region",
    "country",
    "nationality",
    "cause",
    "disease",
    "phenomena",
    "district",
    "town",
    "township",
    "supply_area",
    "area",
    "road_name",
    "location",
    "flight_no",
    "train_no",
    "station_id",
    "site_id",
    "station_uid",
    "section_id",
    "station_code",
    "geocode",
    "unit_id",
    "reservoir_id",
    "aed_id",
    "animal_id",
];
const TIME_KEYS: &[&str] = &[
    "observed_at",
    "starts_at",
    "issued_at",
    "effective_at",
    "date",
    "day",
    "month",
    "year",
    "trade_date",
    "deal_date",
    "period",
    "quarter",
];

/// A row title built from its county and its main name, and the keys it used.
pub fn row_title(
    row: &Map<String, Value>,
    fields: &[Field],
) -> Option<(String, Vec<&'static str>)> {
    let lookup = |key: &str| fields.iter().find(|f| f.key == key);
    let text = |key: &'static str| {
        let field = lookup(key)
            .copied()
            .unwrap_or(field(key, key, "", Kind::Text, &[]));
        let field = Field { unit: "", ..field };
        row.get(key).and_then(|v| plain_value(&field, v))
    };
    let mut used = Vec::new();
    let mut parts = Vec::new();
    if let Some(county) = row
        .get("county_code")
        .and_then(Value::as_str)
        .and_then(county_name)
    {
        used.push("county_code");
        parts.push(county.to_owned());
    }
    let subject = SUBJECT_KEYS
        .iter()
        .chain(if parts.is_empty() { TIME_KEYS } else { &[] })
        .find_map(|key| text(key).map(|value| (*key, value)));
    if let Some((key, value)) = subject {
        used.push(key);
        if !parts.iter().any(|p| value.starts_with(p.as_str())) {
            parts.push(value);
        } else {
            parts = vec![value];
        }
    }
    (!parts.is_empty()).then(|| (parts.join(" "), used))
}
