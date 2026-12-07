use discordrs::formatters::{EscapeMarkdownOptions, escape_markdown};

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

/// Approximate rendered width: CJK characters are about two Latin characters wide.
pub fn width(text: &str) -> usize {
    text.chars().map(|c| if c.is_ascii() { 1 } else { 2 }).sum()
}
