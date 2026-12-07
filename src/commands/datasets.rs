//! Dataset replies as interactive Components V2 cards.
//!
//! The card state lives in each component's `custom_id`, so buttons and menus keep working
//! after a restart. Action rows sit at the top level, outside the container: serenity 0.12
//! skips top-level components it does not know (containers) but still parses action rows,
//! so component interactions on these messages reach the event handler.

use super::presentation::{Presentation, presentation};
use crate::{
    bot::{Context, Data, Error},
    config::GITHUB_URL,
    http::datasets::{DatasetResponse, Endpoint, Query},
    logger,
    visual::{
        chart::{self, ChartKind, ChartOptions},
        format::{self, COUNTIES, Field, Kind, clean, discord_time, format_value, row_title, width},
    },
};
use discordrs::{
    builders::{
        ActionRowBuilder, ComponentsV2Message, ContainerBuilder, CustomButtonBuilder,
        LinkButtonBuilder, MediaGalleryBuilder, SectionBuilder, SelectMenuBuilder,
        SeparatorBuilder, TextDisplayBuilder,
    },
    formatters::TimestampStyle,
    model::{ButtonStyle, SeparatorSpacing},
    types::{MediaGalleryItem, SelectOption},
};
use poise::serenity_prelude::{
    self as serenity, ComponentInteraction, ComponentInteractionDataKind, CreateAttachment,
    LightMethod, Request, Route,
};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

#[cfg(test)]
mod tests;

const FLAG_EPHEMERAL: u64 = 1 << 6;
const FLAG_COMPONENTS_V2: u64 = 1 << 15;
const PREFIX: &str = "ds";
const CHART_FILE: &str = "chart.png";

pub(super) fn county_code(input: Option<String>) -> Result<Option<String>, &'static str> {
    let Some(input) = input
        .map(|s| s.trim().replace('台', "臺"))
        .filter(|s| !s.is_empty())
    else {
        return Ok(None);
    };
    COUNTIES
        .iter()
        .find(|(name, code)| input == *name || input == *code)
        .map(|(_, code)| Some((*code).to_owned()))
        .ok_or("請輸入有效的縣市名稱或代碼，例如臺北市、63000。")
}

fn topic_colour(topic: &str) -> u32 {
    match topic {
        "weather" => 0x3b82f6,
        "disaster" => 0xdc2626,
        "environment" => 0x16a34a,
        "energy" => 0xf59e0b,
        "living" => 0x14b8a6,
        "medical" => 0xec4899,
        "transport" => 0x6366f1,
        "business" => 0x0ea5e9,
        "labor" => 0xa16207,
        "agriculture" => 0x65a30d,
        "land" => 0x8b5cf6,
        "facility" => 0x0891b2,
        "population" => 0x7c3aed,
        "society" => 0xe11d48,
        "election" => 0x2563eb,
        "tourism" => 0x059669,
        _ => 0x4bbda6,
    }
}

fn topic_emoji(topic: &str) -> &'static str {
    match topic {
        "weather" => "🌤️",
        "disaster" => "🚨",
        "environment" => "🌿",
        "energy" => "⚡",
        "living" => "🏠",
        "medical" => "🏥",
        "transport" => "🚆",
        "business" => "📈",
        "labor" => "👷",
        "agriculture" => "🌾",
        "land" => "🏘️",
        "facility" => "🏛️",
        "population" => "👥",
        "society" => "⚖️",
        "election" => "🗳️",
        "tourism" => "🧭",
        _ => "📊",
    }
}

// ---------------------------------------------------------------------------
// Card state
// ---------------------------------------------------------------------------

/// Everything a card needs to redraw itself, carried in `custom_id`s.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub dataset: String,
    pub endpoint: Endpoint,
    pub county: Option<String>,
    pub site: Option<String>,
    pub page: u32,
    /// Index into the chart's measure list.
    pub measure: Option<usize>,
    pub chart: Option<ChartKind>,
    /// Who may change the card in place; anyone else gets a private copy.
    pub owner: u64,
}

impl State {
    pub fn new(dataset: &str, endpoint: Endpoint, county: Option<String>, site: Option<String>, page: u32, owner: u64) -> Self {
        Self { dataset: dataset.to_owned(), endpoint, county, site, page, measure: None, chart: None, owner }
    }

    /// `ds|action|dataset|l/s|county|page|measure|chart|owner|site`, or `None` past Discord's 100 characters.
    pub fn id(&self, action: &str) -> Option<String> {
        let id = format!(
            "{PREFIX}|{action}|{}|{}|{}|{}|{}|{}|{}|{}",
            self.dataset,
            if matches!(self.endpoint, Endpoint::Sites) { 's' } else { 'l' },
            self.county.as_deref().unwrap_or("-"),
            self.page,
            self.measure.map_or("-".to_owned(), |m| m.to_string()),
            self.chart.map_or('-', ChartKind::code),
            self.owner,
            self.site.as_deref().unwrap_or(""),
        );
        (id.chars().count() <= 100).then_some(id)
    }

    pub fn parse(id: &str) -> Option<(String, Self)> {
        let mut parts = id.splitn(10, '|');
        if parts.next()? != PREFIX {
            return None;
        }
        let action = parts.next()?.to_owned();
        let dataset = parts.next()?.to_owned();
        if dataset.is_empty() || !dataset.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return None;
        }
        let endpoint = match parts.next()? {
            "s" => Endpoint::Sites,
            "l" => Endpoint::Latest,
            _ => return None,
        };
        let county = Some(parts.next()?).filter(|c| *c != "-").map(str::to_owned);
        let page = parts.next()?.parse().ok().filter(|p| *p > 0)?;
        let measure = parts.next()?.parse().ok();
        let chart = parts.next()?.chars().next().and_then(ChartKind::from_code);
        let owner = parts.next()?.parse().ok()?;
        let site = parts.next().filter(|s| !s.is_empty()).map(str::to_owned);
        Some((action, Self { dataset, endpoint, county, site, page, measure, chart, owner }))
    }

    fn with(&self, change: impl FnOnce(&mut Self)) -> Self {
        let mut next = self.clone();
        change(&mut next);
        next
    }
}

// ---------------------------------------------------------------------------
// Card building
// ---------------------------------------------------------------------------

fn image_key(dataset: &str, endpoint: Endpoint, fields: &[Field]) -> Option<&'static str> {
    if matches!(endpoint, Endpoint::Sites) {
        None
    } else if fields.iter().any(|f| f.key == "image_url") {
        Some("image_url")
    } else if matches!(dataset, "radar_image" | "satellite_image" | "radar_layer" | "cloud_layer" | "wind_layer") {
        Some("url")
    } else {
        None
    }
}

fn page_size(dataset: &str, endpoint: Endpoint, fields: &[Field]) -> usize {
    if image_key(dataset, endpoint, fields).is_some() { 1 } else { 3 }
}

fn fields_for<'a>(info: &'a Presentation, endpoint: Endpoint) -> &'a [Field] {
    if matches!(endpoint, Endpoint::Sites) { info.site_fields } else { info.fields }
}

/// The image of a row as an absolute http(s) URL, resolving dashboard.tw paths.
pub fn row_image(dataset: &str, endpoint: Endpoint, fields: &[Field], row: &Value) -> Option<String> {
    let key = image_key(dataset, endpoint, fields)?;
    let raw = row.get(key)?.as_str()?.trim();
    if raw.is_empty() {
        return None;
    }
    let url = reqwest::Url::parse("https://dashboard.tw").ok()?.join(raw).ok()?;
    (matches!(url.scheme(), "http" | "https") && url.host_str().is_some()).then(|| url.to_string())
}

/// Field lines of one row: short values share a line, long ones get their own.
fn row_lines(row: &Map<String, Value>, fields: &[Field], skip: &[&str], limit: usize) -> (Vec<String>, usize) {
    let mut lines: Vec<String> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    let mut current_width = 0;
    let mut used = 0;
    let mut hidden = 0;
    for field in fields {
        if skip.contains(&field.key) {
            continue;
        }
        let Some(value) = row.get(field.key).and_then(|v| format_value(field, v)) else { continue };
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

fn summary(info: &Presentation, state: &State, response: &DatasetResponse<Value>, total: usize, start: usize, shown: usize) -> String {
    let mut parts = vec![if total == 0 {
        "目前沒有符合條件的資料".to_owned()
    } else if shown == 1 {
        format!("共 **{}** 筆，第 **{}** 筆", format::format_number(total as f64, ""), start + 1)
    } else {
        format!("共 **{}** 筆，第 **{}–{}** 筆", format::format_number(total as f64, ""), start + 1, start + shown)
    }];
    if let Some(name) = state.county.as_deref().and_then(format::county_name) {
        parts.push(format!("📍 {name}"));
    }
    if let Some(site) = &state.site {
        parts.push(format!("🏷️ {}", clean(site, 30)));
    }
    let mut text = format!("## {} {}", topic_emoji(info.topic), clean(info.title, 80));
    if matches!(state.endpoint, Endpoint::Sites) {
        text.push_str("｜測站清單");
    }
    text.push('\n');
    text.push_str(&parts.join("　"));
    if let Some(unix) = response
        .body
        .pointer("/meta/last_observed_at")
        .and_then(Value::as_str)
        .and_then(format::parse_timestamp)
    {
        text.push_str(&format!(
            "\n🕒 資料時間 {}（{}）",
            discord_time(unix, TimestampStyle::ShortDateShortTime),
            discord_time(unix, TimestampStyle::RelativeTime)
        ));
    }
    if response.body.pointer("/meta/status").and_then(Value::as_str).is_some_and(|s| s != "ok") {
        text.push_str("\n> ⚠️ 來源可能尚未更新，請留意資料時間。");
    }
    if response.body.pointer("/meta/next_cursor").and_then(Value::as_str).is_some() {
        text.push_str("\n-# 來源還有更多資料，加上縣市或測站可以縮小範圍。");
    }
    text
}

fn footer(response: &DatasetResponse<Value>) -> String {
    let agency = response.body.pointer("/meta/source/agency").and_then(Value::as_str).unwrap_or("臺灣儀表板");
    let license = response.body.pointer("/meta/source/license").and_then(Value::as_str).unwrap_or("依來源授權條款");
    let cache = if response.cached { format!("・快取於 {} 秒前", response.age.as_secs()) } else { String::new() };
    format!("-# 來源：{}・{}{cache}", clean(agency, 60), clean(license, 60))
}

fn button(state: &State, action: &str, label: &str, emoji: &str, style: ButtonStyle, disabled: bool) -> Option<CustomButtonBuilder> {
    let mut b = CustomButtonBuilder::new(state.id(action)?).style(style).disabled(disabled);
    if !label.is_empty() {
        b = b.label(label);
    }
    if !emoji.is_empty() {
        b = b.emoji_unicode(emoji);
    }
    Some(b)
}

/// Inputs to a card besides the fetched rows.
pub struct Extras<'a> {
    pub chart: Option<&'a ChartOptions>,
    /// `attachment://…` or https URL for the media gallery.
    pub media: Option<String>,
    pub media_alt: String,
}

fn card(state: &State, response: &DatasetResponse<Value>, extras: &Extras, detail_buttons: bool) -> Result<ComponentsV2Message, &'static str> {
    let info = presentation(&state.dataset);
    let fields = fields_for(&info, state.endpoint);
    let rows = response.body["data"].as_array().ok_or("目前無法解析資料，請稍後再試。")?;
    let size = page_size(&state.dataset, state.endpoint, fields);
    let pages = rows.len().div_ceil(size).max(1);
    if state.page == 0 || state.page as usize > pages {
        return Err("頁碼超出範圍，請從第1頁開始查詢。");
    }
    let start = (state.page as usize - 1) * size;
    let shown = rows.len().saturating_sub(start).min(size);
    let image_field = image_key(&state.dataset, state.endpoint, fields);

    let mut container = ContainerBuilder::new()
        .accent_color(topic_colour(info.topic))
        .add_text_display(TextDisplayBuilder::new(summary(&info, state, response, rows.len(), start, shown)));
    for (offset, row) in rows.iter().skip(start).take(size).enumerate() {
        let index = start + offset;
        let Some(row) = row.as_object() else { continue };
        let (title, used) = row_title(row, fields).unwrap_or_else(|| (format!("第 {} 筆", index + 1), Vec::new()));
        let mut skip = used.clone();
        skip.extend(image_field);
        // Text fields that only repeat the title.
        for field in fields {
            if field.kind == Kind::Text && row.get(field.key).and_then(Value::as_str).is_some_and(|v| title.contains(v.trim())) {
                skip.push(field.key);
            }
        }
        let (lines, hidden) = row_lines(row, fields, &skip, 700);
        let mut body = format!("### {}", clean(&title, 80));
        if !lines.is_empty() {
            body.push('\n');
            body.push_str(&lines.join("\n"));
        }
        if hidden > 0 {
            body.push_str(&format!("\n-# 還有 {hidden} 項，按「詳細」查看"));
        }
        container = container.add_separator(SeparatorBuilder::new().divider(offset == 0).spacing(SeparatorSpacing::SMALL));
        let detail = detail_buttons
            .then(|| button(state, &format!("d{index}"), "詳細", "🔎", ButtonStyle::SECONDARY, false))
            .flatten();
        container = match detail {
            Some(detail) => container.add_section(SectionBuilder::new().add_text_display(TextDisplayBuilder::new(body)).set_button_accessory(detail)),
            None => container.add_text_display(TextDisplayBuilder::new(body)),
        };
    }
    if let Some(media) = &extras.media {
        let item = MediaGalleryItem::new(media).description(&clean(&extras.media_alt, 200));
        container = container.add_media_gallery(MediaGalleryBuilder::new().add_item(item));
    }
    container = container
        .add_separator(SeparatorBuilder::new().divider(true).spacing(SeparatorSpacing::SMALL))
        .add_text_display(TextDisplayBuilder::new(footer(response)));

    let mut message = ComponentsV2Message::new().add_container(container);

    // Navigation, station list toggle and source link.
    let mut nav = ActionRowBuilder::new();
    if pages > 1 {
        if let (Some(prev), Some(page), Some(next)) = (
            button(&state.with(|s| s.page = state.page.saturating_sub(1).max(1)), "g", "", "◀️", ButtonStyle::SECONDARY, state.page <= 1),
            button(state, "i", &format!("{} / {}", state.page, pages), "", ButtonStyle::SECONDARY, true),
            button(&state.with(|s| s.page = (state.page + 1).min(pages as u32)), "n", "", "▶️", ButtonStyle::SECONDARY, state.page as usize >= pages),
        ) {
            nav = nav.add_button(prev).add_button(page).add_button(next);
        }
    }
    if !info.site_fields.is_empty() && !info.fields.is_empty() {
        let sites = matches!(state.endpoint, Endpoint::Sites);
        let target = state.with(|s| {
            s.endpoint = if sites { Endpoint::Latest } else { Endpoint::Sites };
            s.page = 1;
            s.measure = None;
            s.chart = None;
        });
        if let Some(b) = button(&target, "g", if sites { "即時資料" } else { "測站清單" }, if sites { "📡" } else { "📋" }, ButtonStyle::SECONDARY, false) {
            nav = nav.add_button(b);
        }
    }
    let source = if info.source_url.starts_with("https://") { info.source_url } else { "https://dashboard.tw" };
    nav = nav.add_button(LinkButtonBuilder::new(source).label("資料來源").emoji_unicode("🔗"));
    message = message.add_action_row(nav);

    if info.county {
        if let Some(id) = state.id("c") {
            let mut select = SelectMenuBuilder::string(id).placeholder("📍 選擇縣市").add_option(
                SelectOption::new("全部縣市", "all").emoji("🇹🇼").default_selected(state.county.is_none()),
            );
            for (name, code) in COUNTIES {
                select = select.add_option(SelectOption::new(name, code).default_selected(state.county.as_deref() == Some(code)));
            }
            message = message.add_action_row(select);
        }
    }
    if let Some(chart) = extras.chart {
        if chart.measures.len() > 1 {
            if let Some(id) = state.id("m") {
                let mut select = SelectMenuBuilder::string(id).placeholder("📐 圖表數值");
                for (i, field) in chart.measures.iter().enumerate() {
                    let label = if field.unit.is_empty() { field.label.to_owned() } else { format!("{}（{}）", field.label, field.unit) };
                    select = select.add_option(
                        SelectOption::new(&clean(&label, 90), &i.to_string()).default_selected(field.key == chart.measure.key),
                    );
                }
                message = message.add_action_row(select);
            }
        }
        if chart.kinds.len() > 1 {
            let mut row = ActionRowBuilder::new();
            for kind in &chart.kinds {
                let current = *kind == chart.kind;
                let target = state.with(|s| s.chart = Some(*kind));
                if let Some(b) = button(&target, &format!("k{}", kind.code()), kind.label(), kind.emoji(), if current { ButtonStyle::PRIMARY } else { ButtonStyle::SECONDARY }, current) {
                    row = row.add_button(b);
                }
            }
            message = message.add_action_row(row);
        }
    }
    Ok(message)
}

/// The message components for a card, as JSON for the interaction APIs.
pub fn build_view(state: &State, response: &DatasetResponse<Value>, extras: &Extras) -> Result<Value, &'static str> {
    let message = card(state, response, extras, true)?;
    let message = match message.validate() {
        Ok(()) => message,
        Err(error) => {
            logger::debug!("Card over Discord limits ({error}); dropping detail buttons");
            card(state, response, extras, false)?
        }
    };
    if let Err(error) = message.validate() {
        logger::error!("Dataset card still invalid: {error}");
    }
    serde_json::to_value(message.build()).map_err(|_| "目前無法顯示資料，請稍後再試。")
}

/// A private card with every field of one row.
pub fn build_detail(state: &State, response: &DatasetResponse<Value>, index: usize) -> Result<Value, &'static str> {
    let info = presentation(&state.dataset);
    let fields = fields_for(&info, state.endpoint);
    let row = response.body["data"]
        .as_array()
        .and_then(|rows| rows.get(index))
        .and_then(Value::as_object)
        .ok_or("這筆資料已經更新或不存在，請重新查詢。")?;
    let title = row_title(row, fields).map_or_else(|| format!("第 {} 筆", index + 1), |(t, _)| t);
    let mut lines = vec![format!("## {} {}", topic_emoji(info.topic), clean(&title, 80)), format!("-# {}", clean(info.title, 80))];
    let mut used = 0;
    for field in fields {
        let Some(value) = row.get(field.key).and_then(|v| format_value(field, v)) else { continue };
        let line = format!("**{}**　{value}", field.label);
        used += line.len();
        if used > 3500 {
            lines.push("-# 內容太長，其餘欄位請到資料來源查看。".to_owned());
            break;
        }
        lines.push(line);
    }
    let mut container = ContainerBuilder::new()
        .accent_color(topic_colour(info.topic))
        .add_text_display(TextDisplayBuilder::new(lines.join("\n")));
    if let Some(url) = row.get("image_url").or_else(|| row.get("url")).and_then(|_| row_image(&state.dataset, state.endpoint, fields, &Value::Object(row.clone()))) {
        container = container.add_media_gallery(MediaGalleryBuilder::new().add_item(MediaGalleryItem::new(&url)));
    }
    container = container
        .add_separator(SeparatorBuilder::new().divider(true))
        .add_text_display(TextDisplayBuilder::new(footer(response)));
    let message = ComponentsV2Message::new().add_container(container);
    serde_json::to_value(message.build()).map_err(|_| "目前無法顯示資料，請稍後再試。")
}

pub fn build_error(message: &str) -> Value {
    let container = ContainerBuilder::new()
        .accent_color(0xda373c)
        .add_text_display(TextDisplayBuilder::new(format!("### ⚠️ 查詢失敗\n{message}")));
    let row = ActionRowBuilder::new().add_button(LinkButtonBuilder::new(GITHUB_URL).label("回報問題"));
    serde_json::to_value(ComponentsV2Message::new().add_container(container).add_action_row(row).build())
        .unwrap_or_else(|_| json!([]))
}

// ---------------------------------------------------------------------------
// Rendering with media
// ---------------------------------------------------------------------------

pub struct Rendered {
    pub components: Value,
    pub attachment: Option<CreateAttachment>,
}

fn chart_subtitle(response: &DatasetResponse<Value>) -> String {
    let agency = response.body.pointer("/meta/source/agency").and_then(Value::as_str).unwrap_or("");
    let time = response
        .body
        .pointer("/meta/last_observed_at")
        .and_then(Value::as_str)
        .and_then(|t| t.split_once('T').map(|(d, h)| format!("{d} {}", h.get(..5).unwrap_or(""))))
        .unwrap_or_default();
    [agency, time.as_str()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join("｜")
}

/// Keys that name a station both in latest rows and in the station list.
const SITE_KEYS: &[&str] = &["site_id", "station_id", "reservoir_id", "station_uid", "station_code"];

fn has_sites(dataset: &str) -> bool {
    crate::models::DATASETS
        .iter()
        .chain(crate::models::stations::DATASETS.iter())
        .any(|(id, _, sites)| *id == dataset && *sites)
}

fn site_key(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.trim().to_owned()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// The station key latest rows identify themselves by, when they carry no station name.
fn unnamed_site_key(rows: &[Value]) -> Option<&'static str> {
    if rows.is_empty() || rows.iter().any(|r| r.get("name").is_some()) {
        return None;
    }
    SITE_KEYS.iter().copied().find(|key| rows.iter().all(|r| r.get(*key).is_some()))
}

/// Copies each station's name and county from the station list onto rows that only carry
/// its id, so cards and charts say "臺北市 士林" instead of "測站編號 11".
pub fn attach_sites(rows: &mut [Value], sites: &[Value]) {
    let Some(key) = unnamed_site_key(rows) else { return };
    let index: HashMap<String, &Map<String, Value>> = sites
        .iter()
        .filter_map(Value::as_object)
        .filter_map(|site| site.get(key).and_then(site_key).map(|id| (id, site)))
        .collect();
    for row in rows.iter_mut().filter_map(Value::as_object_mut) {
        let Some(site) = row.get(key).and_then(site_key).and_then(|id| index.get(&id)) else { continue };
        for field in ["name", "county_code"] {
            if !row.contains_key(field) {
                if let Some(value) = site.get(field).filter(|v| !v.is_null()) {
                    row.insert(field.to_owned(), value.clone());
                }
            }
        }
    }
}

/// Fetches the rows for `state` and renders the card with its chart or image.
pub async fn render(data: &Data, state: &mut State) -> Result<Rendered, String> {
    let mut response = data
        .datasets
        .request::<Value>(&state.dataset, state.endpoint, Query { county: state.county.clone(), site: state.site.clone() })
        .await
        .map_err(|error| {
            logger::error!("Dataset {}/{} failed: {error}", state.dataset, state.endpoint.as_str());
            "目前無法取得資訊，可能是來源服務暫時異常或查詢條件不受支援，請稍後再試。".to_owned()
        })?;
    // Latest rows of some datasets name stations only by id; borrow names from the station list.
    let needs_names = matches!(state.endpoint, Endpoint::Latest)
        && has_sites(&state.dataset)
        && response.body["data"].as_array().is_some_and(|rows| unnamed_site_key(rows).is_some());
    if needs_names {
        let query = Query { county: state.county.clone(), site: None };
        match data.datasets.request::<Value>(&state.dataset, Endpoint::Sites, query).await {
            Ok(sites) => {
                let sites = sites.body["data"].as_array().cloned().unwrap_or_default();
                if let Some(rows) = response.body["data"].as_array_mut() {
                    attach_sites(rows, &sites);
                }
            }
            Err(error) => logger::error!("Station names for {} failed: {error}", state.dataset),
        }
    }
    let info = presentation(&state.dataset);
    let fields = fields_for(&info, state.endpoint);
    let rows = response.body["data"].as_array().cloned().unwrap_or_default();
    let size = page_size(&state.dataset, state.endpoint, fields);

    let mut attachment = None;
    let mut media = None;
    let mut media_alt = String::new();
    let mut chart_options = None;
    let page_row = rows.get((state.page as usize).saturating_sub(1) * size);
    if let Some(url) = page_row.and_then(|row| row_image(&state.dataset, state.endpoint, fields, row)) {
        match crate::http::image::download(&url).await {
            Ok(file) => {
                media = Some(format!("attachment://{}", file.filename));
                media_alt = info.title.to_owned();
                attachment = Some(file);
            }
            Err(error) => logger::error!("Dataset image download failed: {error}"),
        }
    } else if matches!(state.endpoint, Endpoint::Latest) {
        let measure_key = state.measure.and_then(|i| {
            chart::plan(info.title, "", fields, &rows, None, None).and_then(|(o, _)| o.measures.get(i).map(|f| f.key))
        });
        let subtitle = chart_subtitle(&response);
        if let Some((options, spec)) = chart::plan(info.title, &subtitle, fields, &rows, measure_key, state.chart) {
            let rendered = tokio::task::spawn_blocking(move || chart::render(&spec).map_err(|e| e.to_string())).await;
            match rendered {
                Ok(Ok(png)) => {
                    attachment = Some(CreateAttachment::bytes(png, CHART_FILE));
                    media = Some(format!("attachment://{CHART_FILE}"));
                    media_alt = format!("{}：{}", info.title, options.measure.label);
                    state.measure = options.measures.iter().position(|f| f.key == options.measure.key);
                    state.chart = Some(options.kind);
                    chart_options = Some(options);
                }
                Ok(Err(error)) => logger::error!("Chart for {} failed; sending text only: {error}", state.dataset),
                Err(error) => logger::error!("Chart task for {} failed: {error}", state.dataset),
            }
        }
    }
    let extras = Extras { chart: chart_options.as_ref(), media, media_alt };
    let components = build_view(state, &response, &extras).map_err(str::to_owned)?;
    Ok(Rendered { components, attachment })
}

// ---------------------------------------------------------------------------
// Discord transport
// ---------------------------------------------------------------------------

/// Edits the original interaction response without parsing the reply: serenity 0.12 cannot
/// read Components V2 messages back.
async fn edit_original(http: &serenity::Http, token: &str, components: Value, attachment: Option<CreateAttachment>) -> Result<(), Error> {
    let application_id = http.application_id().ok_or("Application ID is not known yet")?;
    let attachments: Vec<Value> = attachment.iter().map(|a| json!({"id": 0, "filename": a.filename})).collect();
    let payload = json!({
        "flags": FLAG_COMPONENTS_V2,
        "components": components,
        "attachments": attachments,
        "allowed_mentions": {"parse": []},
    });
    let route = Route::WebhookOriginalInteractionResponse { application_id, token };
    let mut request = Request::new(route, LightMethod::Patch);
    request = match attachment {
        Some(file) => request.multipart(Some(serenity::Multipart {
            upload: serenity::MultipartUpload::Attachments(vec![file]),
            payload_json: Some(payload.to_string()),
            fields: vec![],
        })),
        None => request.body(Some(serde_json::to_vec(&payload)?)),
    };
    http.request(request).await?;
    Ok(())
}

async fn send_rendered(http: &serenity::Http, data: &Data, token: &str, state: &mut State) -> Result<(), Error> {
    match render(data, state).await {
        Ok(rendered) => edit_original(http, token, rendered.components, rendered.attachment).await,
        Err(message) => edit_original(http, token, build_error(&message), None).await,
    }
}

pub async fn send_dataset(
    ctx: Context<'_>,
    dataset: &str,
    endpoint: Endpoint,
    county: Option<String>,
    site: Option<String>,
    page: Option<u32>,
) -> Result<(), Error> {
    let poise::Context::Application(app) = ctx else {
        ctx.say("請使用斜線指令查詢。").await?;
        return Ok(());
    };
    ctx.defer().await?;
    let token = app.interaction.token.as_str();
    let county = match county_code(county) {
        Ok(county) => county,
        Err(message) => return edit_original(ctx.http(), token, build_error(message), None).await,
    };
    let site = site.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
    if site.as_ref().is_some_and(|s| s.chars().count() > 100 || s.chars().any(|c| c.is_control() || c == '|')) || page == Some(0) {
        return edit_original(ctx.http(), token, build_error("測站代碼或頁碼錯誤。"), None).await;
    }
    let site = if matches!(endpoint, Endpoint::Sites) { None } else { site };
    let mut state = State::new(dataset, endpoint, county, site, page.unwrap_or(1), ctx.author().id.get());
    send_rendered(ctx.http(), ctx.data(), token, &mut state).await
}

async fn acknowledge(http: &serenity::Http, interaction: &ComponentInteraction, private: bool) -> Result<(), Error> {
    let body = if private {
        json!({"type": 5, "data": {"flags": FLAG_EPHEMERAL}})
    } else {
        json!({"type": 6})
    };
    http.create_interaction_response(interaction.id, &interaction.token, &body, vec![]).await?;
    Ok(())
}

/// Handles buttons and menus on dataset cards. Returns `false` for other components.
pub async fn handle_component(http: &serenity::Http, data: &Data, interaction: &ComponentInteraction) -> Result<bool, Error> {
    let Some((action, mut state)) = State::parse(&interaction.data.custom_id) else {
        return Ok(false);
    };
    let selected = match &interaction.data.kind {
        ComponentInteractionDataKind::StringSelect { values } => values.first().cloned(),
        _ => None,
    };
    let user = interaction.user.id.get();

    if let Some(index) = action.strip_prefix('d').and_then(|i| i.parse::<usize>().ok()) {
        acknowledge(http, interaction, true).await?;
        let response = data
            .datasets
            .request::<Value>(&state.dataset, state.endpoint, Query { county: state.county.clone(), site: state.site.clone() })
            .await;
        let components = match response {
            Ok(response) => build_detail(&state, &response, index).unwrap_or_else(build_error),
            Err(_) => build_error("目前無法取得資訊，請稍後再試。"),
        };
        return edit_original(http, &interaction.token, components, None).await.map(|()| true);
    }

    match action.as_str() {
        "c" => {
            state.county = selected.filter(|v| v != "all" && format::county_name(v).is_some());
            state.page = 1;
            state.measure = None;
        }
        "m" => state.measure = selected.and_then(|v| v.parse().ok()),
        _ => {}
    }
    let private = state.owner != user;
    if private {
        state.owner = user;
    }
    acknowledge(http, interaction, private).await?;
    send_rendered(http, data, &interaction.token, &mut state).await?;
    Ok(true)
}
