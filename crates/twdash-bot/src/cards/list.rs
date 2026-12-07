//! The paged list card with its controls.

use super::{
    markup::clean,
    rows::{fields_for, image_key, page_size, row_lines},
    state::State,
    text::{footer, summary},
    theme::ACCENT,
};
use crate::logger;
use discordrs::{
    builders::{
        ActionRowBuilder, ComponentsV2Message, ContainerBuilder, CustomButtonBuilder,
        LinkButtonBuilder, MediaGalleryBuilder, SectionBuilder, SelectMenuBuilder,
        SeparatorBuilder, TextDisplayBuilder,
    },
    model::{ButtonStyle, SeparatorSpacing},
    types::{MediaGalleryItem, SelectOption},
};
use serde_json::Value;
use twdash_core::datasets::{DatasetResponse, Endpoint};
use twdash_core::presentation::presentation;
use twdash_render::{
    chart::ChartOptions,
    format::{COUNTIES, Kind, row_title},
};

pub(super) fn button(
    state: &State,
    action: &str,
    label: &str,
    style: ButtonStyle,
    disabled: bool,
) -> Option<CustomButtonBuilder> {
    Some(
        CustomButtonBuilder::new(state.id(action)?)
            .style(style)
            .disabled(disabled)
            .label(label),
    )
}

/// Inputs to a card besides the fetched rows.
pub struct Extras<'a> {
    pub chart: Option<&'a ChartOptions>,
    /// `attachment://…` or https URL for the media gallery.
    pub media: Option<String>,
    pub media_alt: String,
}

pub(super) fn card(
    state: &State,
    response: &DatasetResponse<Value>,
    extras: &Extras,
    detail_buttons: bool,
) -> Result<ComponentsV2Message, &'static str> {
    let info = presentation(&state.dataset);
    let fields = fields_for(&info, state.endpoint);
    let rows = response.body["data"]
        .as_array()
        .ok_or("目前無法解析資料，請稍後再試。")?;
    let size = page_size(&state.dataset, state.endpoint, fields);
    let pages = rows.len().div_ceil(size).max(1);
    if state.page == 0 || state.page as usize > pages {
        return Err("頁碼超出範圍，請從第1頁開始查詢。");
    }
    let start = (state.page as usize - 1) * size;
    let shown = rows.len().saturating_sub(start).min(size);
    let image_field = image_key(&state.dataset, state.endpoint, fields);

    let mut container = ContainerBuilder::new()
        .accent_color(ACCENT)
        .add_text_display(TextDisplayBuilder::new(summary(
            &info,
            state,
            response,
            rows.len(),
            start,
            shown,
        )));
    for (offset, row) in rows.iter().skip(start).take(size).enumerate() {
        let index = start + offset;
        let Some(row) = row.as_object() else { continue };
        let (title, used) =
            row_title(row, fields).unwrap_or_else(|| (format!("第 {} 筆", index + 1), Vec::new()));
        let mut skip = used.clone();
        skip.extend(image_field);
        // Text fields that only repeat the title.
        for field in fields {
            if field.kind == Kind::Text
                && row
                    .get(field.key)
                    .and_then(Value::as_str)
                    .is_some_and(|v| title.contains(v.trim()))
            {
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
        container = container.add_separator(
            SeparatorBuilder::new()
                .divider(offset == 0)
                .spacing(SeparatorSpacing::SMALL),
        );
        let detail = detail_buttons
            .then(|| {
                button(
                    state,
                    &format!("d{index}"),
                    "詳細",
                    ButtonStyle::SECONDARY,
                    false,
                )
            })
            .flatten();
        container = match detail {
            Some(detail) => container.add_section(
                SectionBuilder::new()
                    .add_text_display(TextDisplayBuilder::new(body))
                    .set_button_accessory(detail),
            ),
            None => container.add_text_display(TextDisplayBuilder::new(body)),
        };
    }
    if let Some(media) = &extras.media {
        let item = MediaGalleryItem::new(media).description(&clean(&extras.media_alt, 200));
        container = container.add_media_gallery(MediaGalleryBuilder::new().add_item(item));
    }
    container = container
        .add_separator(
            SeparatorBuilder::new()
                .divider(true)
                .spacing(SeparatorSpacing::SMALL),
        )
        .add_text_display(TextDisplayBuilder::new(footer(response)));

    let mut message = ComponentsV2Message::new().add_container(container);

    // Navigation, station list toggle and source link.
    let mut nav = ActionRowBuilder::new();
    if pages > 1 {
        if let (Some(prev), Some(page), Some(next)) = (
            button(
                &state.with(|s| s.page = state.page.saturating_sub(1).max(1)),
                "g",
                "上一頁",
                ButtonStyle::SECONDARY,
                state.page <= 1,
            ),
            button(
                state,
                "i",
                &format!("{} / {}", state.page, pages),
                ButtonStyle::SECONDARY,
                true,
            ),
            button(
                &state.with(|s| s.page = (state.page + 1).min(pages as u32)),
                "n",
                "下一頁",
                ButtonStyle::SECONDARY,
                state.page as usize >= pages,
            ),
        ) {
            nav = nav.add_button(prev).add_button(page).add_button(next);
        }
    }
    if !info.site_fields.is_empty() && !info.fields.is_empty() {
        let sites = matches!(state.endpoint, Endpoint::Sites);
        let target = state.with(|s| {
            s.endpoint = if sites {
                Endpoint::Latest
            } else {
                Endpoint::Sites
            };
            s.page = 1;
            s.measure = None;
            s.chart = None;
        });
        if let Some(b) = button(
            &target,
            "g",
            if sites {
                "即時資料"
            } else {
                "測站清單"
            },
            ButtonStyle::SECONDARY,
            false,
        ) {
            nav = nav.add_button(b);
        }
    }
    let source = if info.source_url.starts_with("https://") {
        info.source_url
    } else {
        "https://dashboard.tw"
    };
    nav = nav.add_button(LinkButtonBuilder::new(source).label("資料來源"));
    message = message.add_action_row(nav);

    if info.county {
        if let Some(id) = state.id("c") {
            let mut select = SelectMenuBuilder::string(id)
                .placeholder("選擇縣市")
                .add_option(
                    SelectOption::new("全部縣市", "all").default_selected(state.county.is_none()),
                );
            for (name, code) in COUNTIES {
                select = select.add_option(
                    SelectOption::new(name, code)
                        .default_selected(state.county.as_deref() == Some(code)),
                );
            }
            message = message.add_action_row(select);
        }
    }
    if let Some(chart) = extras.chart {
        if chart.measures.len() > 1 {
            if let Some(id) = state.id("m") {
                let mut select = SelectMenuBuilder::string(id).placeholder("圖表數值");
                for (i, field) in chart.measures.iter().enumerate() {
                    let label = if field.unit.is_empty() {
                        field.label.to_owned()
                    } else {
                        format!("{}（{}）", field.label, field.unit)
                    };
                    select = select.add_option(
                        SelectOption::new(&clean(&label, 90), &i.to_string())
                            .default_selected(field.key == chart.measure.key),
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
                if let Some(b) = button(
                    &target,
                    &format!("k{}", kind.code()),
                    kind.label(),
                    if current {
                        ButtonStyle::PRIMARY
                    } else {
                        ButtonStyle::SECONDARY
                    },
                    current,
                ) {
                    row = row.add_button(b);
                }
            }
            message = message.add_action_row(row);
        }
    }
    Ok(message)
}

/// The message components for a card, as JSON for the interaction APIs.
pub fn build_view(
    state: &State,
    response: &DatasetResponse<Value>,
    extras: &Extras,
) -> Result<Value, &'static str> {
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
