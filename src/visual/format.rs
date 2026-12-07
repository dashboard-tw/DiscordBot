//! Turns raw dataset values into short, readable Discord text.

use discordrs::formatters::{EscapeMarkdownOptions, TimestampStyle, escape_markdown, timestamp};
use serde_json::{Map, Value};

/// How a dataset field is displayed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    Number,
    Integer,
    Timestamp,
    Date,
    Boolean,
    /// A county code shown as the county name.
    County,
    /// Coordinates and image geometry: kept for charts and images, never listed.
    Hidden,
}

/// One displayable field of a dataset row.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub key: &'static str,
    pub label: &'static str,
    pub unit: &'static str,
    pub kind: Kind,
    /// Code values and their labels, such as `("sale", "買賣")`.
    pub values: &'static [(&'static str, &'static str)],
}

pub const fn field(
    key: &'static str,
    label: &'static str,
    unit: &'static str,
    kind: Kind,
    values: &'static [(&'static str, &'static str)],
) -> Field {
    Field { key, label, unit, kind, values }
}

pub const COUNTIES: [(&str, &str); 22] = [
    ("臺北市", "63000"),
    ("新北市", "65000"),
    ("桃園市", "68000"),
    ("臺中市", "66000"),
    ("臺南市", "67000"),
    ("高雄市", "64000"),
    ("基隆市", "10017"),
    ("新竹市", "10018"),
    ("新竹縣", "10004"),
    ("苗栗縣", "10005"),
    ("彰化縣", "10007"),
    ("南投縣", "10008"),
    ("雲林縣", "10009"),
    ("嘉義市", "10020"),
    ("嘉義縣", "10010"),
    ("屏東縣", "10013"),
    ("宜蘭縣", "10002"),
    ("花蓮縣", "10015"),
    ("臺東縣", "10014"),
    ("澎湖縣", "10016"),
    ("金門縣", "09020"),
    ("連江縣", "09007"),
];

pub fn county_name(code: &str) -> Option<&'static str> {
    COUNTIES
        .iter()
        .find(|(_, c)| *c == code.trim())
        .map(|(name, _)| *name)
}

/// Escapes Discord markdown and mentions and cuts text to `limit` characters.
pub fn clean(text: &str, limit: usize) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut cut: String = text.chars().take(limit).collect();
    if text.chars().count() > limit {
        cut.push('…');
    }
    escape_markdown(&cut, EscapeMarkdownOptions::all())
        .replace('@', "＠")
        .replace('<', "‹")
}

/// Unix seconds of an RFC 3339 time such as `2026-12-04T11:29:09.146+08:00`.
pub fn parse_timestamp(text: &str) -> Option<i64> {
    let text = text.trim();
    let (date, time) = text.split_once(['T', ' '])?;
    let mut parts = date.splitn(3, '-').map(|p| p.parse::<i64>().ok());
    let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
    let offset_at = time
        .rfind(['+', '-'])
        .filter(|&i| i >= 5)
        .or_else(|| time.find('Z'));
    let (clock, zone) = offset_at.map_or((time, ""), |i| time.split_at(i));
    let mut clock = clock.split(':');
    let hour: i64 = clock.next()?.parse().ok()?;
    let minute: i64 = clock.next()?.parse().ok()?;
    let second: i64 = clock
        .next()
        .map(|s| s.split('.').next().unwrap_or("0").parse().ok())
        .unwrap_or(Some(0))?;
    let offset = match zone {
        "" => 8 * 3600, // dashboard.tw publishes Taiwan time
        "Z" => 0,
        zone => {
            let sign = if zone.starts_with('-') { -1 } else { 1 };
            let (h, m) = zone[1..].split_once(':').unwrap_or((&zone[1..], "0"));
            sign * (h.parse::<i64>().ok()? * 3600 + m.parse::<i64>().ok()? * 60)
        }
    };
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 {
        return None;
    }
    // Days from civil (Howard Hinnant).
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * 86_400 + hour * 3600 + minute * 60 + second - offset)
}

/// Discord timestamp markup, e.g. `<t:1733282949:s>`.
pub fn discord_time(unix: i64, style: TimestampStyle) -> String {
    timestamp(unix).style(style).to_string()
}

fn group_thousands(digits: &str) -> String {
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub fn format_number(value: f64, key: &str) -> String {
    let identifier = ["year", "_id", "code", "_no", "serial", "week", "month"]
        .iter()
        .any(|part| key.contains(part));
    let decimals = if value.fract() == 0.0 {
        0
    } else if value.abs() < 1.0 {
        4
    } else {
        2
    };
    let text = format!("{value:.decimals$}");
    let text = if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        text
    };
    if identifier || value.abs() < 10_000.0 {
        return text;
    }
    let (sign, rest) = text.strip_prefix('-').map_or(("", text.as_str()), |r| ("-", r));
    let (int, frac) = rest.split_once('.').map_or((rest, None), |(i, f)| (i, Some(f)));
    let mut out = format!("{sign}{}", group_thousands(int));
    if let Some(frac) = frac {
        out.push('.');
        out.push_str(frac);
    }
    out
}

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

/// Field keys that name a row, in priority order.
const SUBJECT_KEYS: &[&str] = &[
    "name", "station_name", "site_name", "hosp_name", "well_name", "unit_name", "plant_name",
    "team_name", "airline_name", "name_zh", "title", "headline", "crop", "product", "series",
    "indicator", "item", "spot", "place", "company", "market", "region", "country", "nationality",
    "cause", "disease", "phenomena", "district", "town", "township", "supply_area", "area",
    "road_name", "location", "flight_no", "train_no", "station_id", "site_id", "station_uid",
    "section_id", "station_code", "geocode", "unit_id", "reservoir_id", "aed_id", "animal_id",
];
const TIME_KEYS: &[&str] = &[
    "observed_at", "starts_at", "issued_at", "effective_at", "date", "day", "month", "year",
    "trade_date", "deal_date", "period", "quarter",
];

/// A row title built from its county and its main name, and the keys it used.
pub fn row_title(row: &Map<String, Value>, fields: &[Field]) -> Option<(String, Vec<&'static str>)> {
    let lookup = |key: &str| fields.iter().find(|f| f.key == key);
    let text = |key: &'static str| {
        let field = lookup(key).copied().unwrap_or(field(key, key, "", Kind::Text, &[]));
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

/// Approximate rendered width: CJK characters are about two Latin characters wide.
pub fn width(text: &str) -> usize {
    text.chars().map(|c| if c.is_ascii() { 1 } else { 2 }).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn timestamps_parse_with_offsets_and_fractions() {
        assert_eq!(parse_timestamp("1970-01-01T08:00:00+08:00"), Some(0));
        assert_eq!(parse_timestamp("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(
            parse_timestamp("2026-12-04T11:29:09.146019+08:00"),
            Some(1_796_354_949)
        );
        assert_eq!(parse_timestamp("2026-12-04"), None);
        assert_eq!(parse_timestamp("not a time"), None);
    }

    #[test]
    fn numbers_are_grouped_and_rounded_but_identifiers_are_not() {
        assert_eq!(format_number(267_576.0, "total_price"), "267,576");
        assert_eq!(format_number(105.659_323_5, "value"), "105.66");
        assert_eq!(format_number(0.213_51, "rate"), "0.2135");
        assert_eq!(format_number(2026.0, "year"), "2026");
        assert_eq!(format_number(1_234_567.0, "hosp_id"), "1234567");
        assert_eq!(format_number(-12_345.5, "value"), "-12,345.5");
    }

    #[test]
    fn values_use_code_labels_county_names_and_units() {
        let kind = field("kind", "類型", "", Kind::Text, &[("sale", "買賣")]);
        assert_eq!(format_value(&kind, &json!("sale")).unwrap(), "買賣");
        let county = field("county_code", "縣市", "", Kind::County, &[]);
        assert_eq!(format_value(&county, &json!("64000")).unwrap(), "高雄市");
        let price = field("price", "總價", "元", Kind::Integer, &[]);
        assert_eq!(format_value(&price, &json!(4_063_994)).unwrap(), "4,063,994 元");
        let hidden = field("lat", "緯度", "", Kind::Hidden, &[]);
        assert!(format_value(&hidden, &json!(25.0)).is_none());
        let text = field("name", "名稱", "", Kind::Text, &[]);
        assert_eq!(format_value(&text, &json!("<@1> *x*")).unwrap(), "‹＠1> \\*x\\*");
    }

    #[test]
    fn row_titles_prefer_county_and_name() {
        let fields = [field("district", "鄉鎮市區", "", Kind::Text, &[])];
        let row = json!({"county_code": "10004", "district": "湖口鄉"});
        let (title, used) = row_title(row.as_object().unwrap(), &fields).unwrap();
        assert_eq!(title, "新竹縣 湖口鄉");
        assert_eq!(used, ["county_code", "district"]);
        let row = json!({"county_code": "63000", "name": "臺北市立聯合醫院"});
        assert_eq!(row_title(row.as_object().unwrap(), &[]).unwrap().0, "臺北市立聯合醫院");
        let row = json!({"month": "2026-10", "value": 1});
        assert_eq!(row_title(row.as_object().unwrap(), &[]).unwrap().0, "2026-10");
    }
}
