//! The red card shown when a query fails.

use super::theme::ERROR_ACCENT;
use crate::app::links::GITHUB_URL;
use discordrs::builders::{
    ActionRowBuilder, ComponentsV2Message, ContainerBuilder, LinkButtonBuilder, TextDisplayBuilder,
};
use serde_json::{Value, json};

pub fn build_error(message: &str) -> Value {
    let container = ContainerBuilder::new()
        .accent_color(ERROR_ACCENT)
        .add_text_display(TextDisplayBuilder::new(format!("### 查詢失敗\n{message}")));
    let row =
        ActionRowBuilder::new().add_button(LinkButtonBuilder::new(GITHUB_URL).label("回報問題"));
    serde_json::to_value(
        ComponentsV2Message::new()
            .add_container(container)
            .add_action_row(row)
            .build(),
    )
    .unwrap_or_else(|_| json!([]))
}
