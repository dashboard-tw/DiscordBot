//! Discord markup: escaping upstream text and writing times as Discord timestamps.

use discordrs::formatters::{EscapeMarkdownOptions, TimestampStyle, escape_markdown, timestamp};
use serde_json::Value;
use twdash_render::format::{Field, Formatted, Piece, format_parts, truncate};

/// Escapes Discord markdown and mentions and cuts text to `limit` characters.
pub(super) fn clean(text: &str, limit: usize) -> String {
    escape_markdown(&truncate(text, limit), EscapeMarkdownOptions::all())
        .replace('@', "＠")
        .replace('<', "‹")
}

/// Discord timestamp markup, e.g. `<t:1733282949:s>`.
pub(super) fn discord_time(unix: i64, style: TimestampStyle) -> String {
    timestamp(unix).style(style).to_string()
}

/// The Discord text of one field value, or `None` when it is empty or hidden.
pub(super) fn format_value(field: &Field, value: &Value) -> Option<String> {
    let Formatted { piece, unit } = format_parts(field, value)?;
    let text = match piece {
        Piece::Ready(text) => text,
        Piece::Upstream { text, limit } => clean(&text, limit),
        Piece::Time { unix, .. } => discord_time(unix, TimestampStyle::ShortDateShortTime),
    };
    Some(if unit.is_empty() {
        text
    } else {
        format!("{text} {}", clean(unit, 16))
    })
}
