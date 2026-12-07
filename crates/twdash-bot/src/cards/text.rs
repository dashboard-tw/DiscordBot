//! The summary line above the rows and the source footer below them.

use super::{
    markup::{clean, discord_time},
    state::State,
};
use discordrs::formatters::TimestampStyle;
use serde_json::Value;
use std::time::Duration;
use twdash_core::datasets::{DatasetResponse, Endpoint};
use twdash_core::presentation::Presentation;
use twdash_render::format;

pub(super) fn summary(
    info: &Presentation,
    state: &State,
    response: &DatasetResponse<Value>,
    total: usize,
    start: usize,
    shown: usize,
) -> String {
    let mut parts = vec![if total == 0 {
        "目前沒有符合條件的資料".to_owned()
    } else if shown == 1 {
        format!(
            "共 **{}** 筆，第 **{}** 筆",
            format::format_number(total as f64, ""),
            start + 1
        )
    } else {
        format!(
            "共 **{}** 筆，第 **{}–{}** 筆",
            format::format_number(total as f64, ""),
            start + 1,
            start + shown
        )
    }];
    if let Some(name) = state.county.as_deref().and_then(format::county_name) {
        parts.push(name.to_owned());
    }
    if let Some(site) = &state.site {
        parts.push(format!("測站 {}", clean(site, 30)));
    }
    let mut text = format!("## {}", clean(info.title, 80));
    if matches!(state.endpoint, Endpoint::Sites) {
        text.push_str("｜測站清單");
    }
    text.push('\n');
    text.push_str(&parts.join("・"));
    if let Some(unix) = response
        .body
        .pointer("/meta/last_observed_at")
        .and_then(Value::as_str)
        .and_then(format::parse_timestamp)
    {
        text.push_str(&format!(
            "\n資料時間 {}（{}）",
            discord_time(unix, TimestampStyle::ShortDateShortTime),
            discord_time(unix, TimestampStyle::RelativeTime)
        ));
    }
    if response
        .body
        .pointer("/meta/status")
        .and_then(Value::as_str)
        .is_some_and(|s| s != "ok")
    {
        text.push_str("\n> 來源可能尚未更新，請留意資料時間。");
    }
    if response
        .body
        .pointer("/meta/next_cursor")
        .and_then(Value::as_str)
        .is_some()
    {
        text.push_str("\n-# 來源還有更多資料，加上縣市或測站可以縮小範圍。");
    }
    text
}

/// "45 秒", "12 分鐘", "3 小時".
pub(super) fn format_age(age: Duration) -> String {
    match age.as_secs() {
        s if s < 60 => format!("{s} 秒"),
        s if s < 3600 => format!("{} 分鐘", s / 60),
        s => format!("{} 小時", s / 3600),
    }
}

pub(super) fn footer(response: &DatasetResponse<Value>) -> String {
    let agency = response
        .body
        .pointer("/meta/source/agency")
        .and_then(Value::as_str)
        .unwrap_or("臺灣儀表板");
    let license = response
        .body
        .pointer("/meta/source/license")
        .and_then(Value::as_str)
        .unwrap_or("依來源授權條款");
    let cache = if response.stale {
        format!(
            "・來源暫時無法連線，顯示 {} 前的資料",
            format_age(response.age)
        )
    } else if response.cached {
        format!("・快取於 {} 前", format_age(response.age))
    } else {
        String::new()
    };
    format!(
        "-# 來源：{}・{}{cache}",
        clean(agency, 60),
        clean(license, 60)
    )
}
