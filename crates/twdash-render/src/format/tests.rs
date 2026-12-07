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
    assert_eq!(plain_value(&kind, &json!("sale")).unwrap(), "買賣");
    let county = field("county_code", "縣市", "", Kind::County, &[]);
    assert_eq!(plain_value(&county, &json!("64000")).unwrap(), "高雄市");
    let price = field("price", "總價", "元", Kind::Integer, &[]);
    assert_eq!(
        plain_value(&price, &json!(4_063_994)).unwrap(),
        "4,063,994 元"
    );
    let hidden = field("lat", "緯度", "", Kind::Hidden, &[]);
    assert!(format_parts(&hidden, &json!(25.0)).is_none());
}

#[test]
fn upstream_text_is_marked_and_left_unescaped() {
    let text = field("name", "名稱", "", Kind::Text, &[]);
    let parts = format_parts(&text, &json!("<@1> *x*")).unwrap();
    assert_eq!(
        parts.piece,
        Piece::Upstream {
            text: "<@1> *x*".into(),
            limit: 160
        }
    );
    assert_eq!(plain_value(&text, &json!("<@1> *x*")).unwrap(), "<@1> *x*");
    let time = field("observed_at", "時間", "", Kind::Timestamp, &[]);
    assert_eq!(
        plain_value(&time, &json!("2026-12-04T11:29:09+08:00")).unwrap(),
        "2026-12-04 11:29"
    );
    assert!(matches!(
        format_parts(&time, &json!("2026-12-04T11:29:09+08:00"))
            .unwrap()
            .piece,
        Piece::Time {
            unix: 1_796_354_949,
            ..
        }
    ));
}

#[test]
fn row_titles_prefer_county_and_name() {
    let fields = [field("district", "鄉鎮市區", "", Kind::Text, &[])];
    let row = json!({"county_code": "10004", "district": "湖口鄉"});
    let (title, used) = row_title(row.as_object().unwrap(), &fields).unwrap();
    assert_eq!(title, "新竹縣 湖口鄉");
    assert_eq!(used, ["county_code", "district"]);
    let row = json!({"county_code": "63000", "name": "臺北市立聯合醫院"});
    assert_eq!(
        row_title(row.as_object().unwrap(), &[]).unwrap().0,
        "臺北市立聯合醫院"
    );
    let row = json!({"month": "2026-10", "value": 1});
    assert_eq!(
        row_title(row.as_object().unwrap(), &[]).unwrap().0,
        "2026-10"
    );
}
