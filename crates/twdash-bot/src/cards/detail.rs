//! The private card with every field of one row.

use super::{
    markup::{clean, format_value},
    rows::{fields_for, row_image},
    state::State,
    text::footer,
    theme::ACCENT,
};
use discordrs::{
    builders::{
        ComponentsV2Message, ContainerBuilder, MediaGalleryBuilder, SeparatorBuilder,
        TextDisplayBuilder,
    },
    types::MediaGalleryItem,
};
use serde_json::Value;
use twdash_core::datasets::DatasetResponse;
use twdash_core::presentation::presentation;
use twdash_render::format::row_title;

/// A private card with every field of one row.
pub fn build_detail(
    state: &State,
    response: &DatasetResponse<Value>,
    index: usize,
) -> Result<Value, &'static str> {
    let info = presentation(&state.dataset);
    let fields = fields_for(&info, state.endpoint);
    let row = response.body["data"]
        .as_array()
        .and_then(|rows| rows.get(index))
        .and_then(Value::as_object)
        .ok_or("這筆資料已經更新或不存在，請重新查詢。")?;
    let title = row_title(row, fields).map_or_else(|| format!("第 {} 筆", index + 1), |(t, _)| t);
    let mut lines = vec![
        format!("## {}", clean(&title, 80)),
        format!("-# {}", clean(info.title, 80)),
    ];
    let mut used = 0;
    for field in fields {
        let Some(value) = row.get(field.key).and_then(|v| format_value(field, v)) else {
            continue;
        };
        let line = format!("**{}**　{value}", field.label);
        used += line.len();
        if used > 3500 {
            lines.push("-# 內容太長，其餘欄位請到資料來源查看。".to_owned());
            break;
        }
        lines.push(line);
    }
    let mut container = ContainerBuilder::new()
        .accent_color(ACCENT)
        .add_text_display(TextDisplayBuilder::new(lines.join("\n")));
    if let Some(url) = row
        .get("image_url")
        .or_else(|| row.get("url"))
        .and_then(|_| {
            row_image(
                &state.dataset,
                state.endpoint,
                fields,
                &Value::Object(row.clone()),
            )
        })
    {
        container = container
            .add_media_gallery(MediaGalleryBuilder::new().add_item(MediaGalleryItem::new(&url)));
    }
    container = container
        .add_separator(SeparatorBuilder::new().divider(true))
        .add_text_display(TextDisplayBuilder::new(footer(response)));
    let message = ComponentsV2Message::new().add_container(container);
    serde_json::to_value(message.build()).map_err(|_| "目前無法顯示資料，請稍後再試。")
}
