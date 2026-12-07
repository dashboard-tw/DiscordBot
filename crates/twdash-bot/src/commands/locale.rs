//! Slash command translations, applied to every command, subcommand, parameter and choice in
//! one pass when the command list is built.
//!
//! Command names stay English (so existing commands and prefix commands keep working) and gain
//! Chinese localizations. A Chinese name is derived from the command's own Chinese description:
//! "查詢顯著有感地震報告" becomes "顯著有感地震報告" and "防災資訊查詢" becomes "防災". Only
//! names that cannot be derived are listed below.

use crate::app::{Data, Error};
use poise::Command;
use std::borrow::Cow;
use std::collections::HashSet;

/// Discord locales that get the Chinese names. Simplified-Chinese clients see Traditional
/// Chinese too: closer to what they read than the English fallback.
pub const LOCALES: &[&str] = &["zh-TW", "zh-CN"];

/// Commands whose description does not make a good name.
const COMMAND_NAMES: &[(&str, &str)] = &[
    ("ping", "延遲"),
    ("info", "關於"),
    ("refresh", "重新整理"),
    ("docs", "開發文件"),
    ("sample", "範例程式"),
    ("stations", "測站清單"),
];

/// Parameter names, shared by every command that uses them.
const PARAMETER_NAMES: &[(&str, &str)] = &[
    ("county", "縣市"),
    ("page", "頁數"),
    ("site", "測站代碼"),
    ("stations", "測站清單"),
    ("dataset", "資料類型"),
    ("language", "程式語言"),
];

/// Discord's limit for command and option names.
pub const MAX_NAME: usize = 32;

fn lookup(table: &[(&str, &'static str)], key: &str) -> Option<&'static str> {
    table.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

/// A valid Discord name: letters, digits, `-` and `_`, lower case, at most 32 characters.
pub fn sanitize(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
        .flat_map(char::to_lowercase)
        .take(MAX_NAME)
        .collect()
}

/// Text with every bracketed aside removed: "空氣品質指標（AQI）概況" → "空氣品質指標概況".
fn without_brackets(text: &str) -> String {
    let mut depth = 0usize;
    text.chars()
        .filter(|c| match c {
            '（' | '(' => {
                depth += 1;
                false
            }
            '）' | ')' => {
                depth = depth.saturating_sub(1);
                false
            }
            _ => depth == 0,
        })
        .collect()
}

/// "查詢颱風路徑（熱帶氣旋）" → "颱風路徑"; "住宅與建設資訊查詢" → "住宅與建設";
/// "查詢各縣市每月刑事案件發生件數" → "每月刑事案件發生件數" (the county option covers 各縣市).
pub fn name_from_description(description: &str) -> Option<String> {
    let text = without_brackets(description);
    let text = text.split(['，', ',', '：']).next()?.trim();
    let text = text.strip_prefix("查詢").unwrap_or(text);
    let text = text
        .strip_suffix("資訊查詢")
        .or_else(|| text.strip_suffix("查詢"))
        .unwrap_or(text);
    let text = text.strip_prefix("各縣市").unwrap_or(text);
    let text = match text.strip_prefix("全國") {
        Some(rest) if !rest.starts_with('性') && !rest.is_empty() => rest,
        _ => text,
    };
    let name = sanitize(text);
    (!name.is_empty()).then_some(name)
}

fn chinese_name(command: &Command<Data, Error>) -> Option<String> {
    lookup(COMMAND_NAMES, &command.name)
        .map(str::to_owned)
        .or_else(|| {
            command
                .description
                .as_deref()
                .and_then(name_from_description)
        })
}

fn localized(value: &str) -> Cow<'static, [(Cow<'static, str>, Cow<'static, str>)]> {
    LOCALES
        .iter()
        .map(|locale| (Cow::Borrowed(*locale), Cow::Owned(value.to_owned())))
        .collect::<Vec<_>>()
        .into()
}

/// Adds Chinese names and descriptions to `commands` and everything under them.
pub fn localize(commands: &mut [Command<Data, Error>]) {
    let mut taken = HashSet::new();
    for command in commands.iter_mut() {
        localize_command(command, &mut taken);
    }
}

fn localize_command(command: &mut Command<Data, Error>, siblings: &mut HashSet<String>) {
    if let Some(name) = chinese_name(command) {
        // Sibling names must stay unique; a clash keeps the English name for that command.
        if siblings.insert(name.clone()) {
            command.name_localizations = localized(&name);
        }
    }
    if let Some(description) = command.description.clone() {
        command.description_localizations = localized(&description);
    }
    let mut children = HashSet::new();
    for subcommand in &mut command.subcommands {
        localize_command(subcommand, &mut children);
    }
    for parameter in &mut command.parameters {
        if let Some(name) = lookup(PARAMETER_NAMES, &parameter.name) {
            parameter.name_localizations = localized(name);
        }
        if let Some(description) = parameter.description.clone() {
            parameter.description_localizations = localized(&description);
        }
        for choice in parameter.choices.to_mut() {
            choice.localizations = localized(&choice.name);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name_of(command: &Command<Data, Error>) -> Option<&str> {
        command
            .name_localizations
            .iter()
            .find(|(l, _)| l == "zh-TW")
            .map(|(_, n)| n.as_ref())
    }

    /// Discord's rule for names: `^[-_\p{L}\p{N}]{1,32}$`, lower case where it applies.
    fn valid(name: &str) -> bool {
        let count = name.chars().count();
        (1..=MAX_NAME).contains(&count)
            && name
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
            && name.to_lowercase() == name
    }

    #[test]
    fn descriptions_become_short_names() {
        assert_eq!(
            name_from_description("查詢颱風路徑（熱帶氣旋）").as_deref(),
            Some("颱風路徑")
        );
        assert_eq!(
            name_from_description("住宅與建設資訊查詢").as_deref(),
            Some("住宅與建設")
        );
        assert_eq!(
            name_from_description("查詢 PM2.5 濃度").as_deref(),
            Some("pm25濃度")
        );
        assert_eq!(name_from_description("（）"), None);
        assert_eq!(
            name_from_description("查詢空氣品質指標（AQI）概況").as_deref(),
            Some("空氣品質指標概況")
        );
        assert_eq!(
            name_from_description("查詢各縣市每月刑事案件發生件數").as_deref(),
            Some("每月刑事案件發生件數")
        );
        assert_eq!(
            name_from_description("查詢全國公廁").as_deref(),
            Some("公廁")
        );
        assert_eq!(
            name_from_description("查詢全國性公民投票結果").as_deref(),
            Some("全國性公民投票結果")
        );
        assert_eq!(sanitize(&"長".repeat(40)).chars().count(), MAX_NAME);
    }

    #[test]
    fn every_command_parameter_and_choice_is_translated_validly() {
        let commands = crate::commands::all();
        fn check(commands: &[Command<Data, Error>], path: &str) {
            let mut seen = HashSet::new();
            for command in commands {
                let here = format!("{path}/{}", command.name);
                let name = name_of(command).unwrap_or_else(|| panic!("{here} has no Chinese name"));
                assert!(valid(name), "{here}: {name:?}");
                assert!(seen.insert(name.to_owned()), "{here}: duplicate {name:?}");
                assert_eq!(command.name_localizations.len(), LOCALES.len(), "{here}");
                assert!(
                    !command.description_localizations.is_empty(),
                    "{here}: description"
                );
                let mut parameters = HashSet::new();
                for parameter in &command.parameters {
                    let name = parameter
                        .name_localizations
                        .first()
                        .map(|(_, n)| n.as_ref());
                    let name = name.unwrap_or_else(|| {
                        panic!("{here}: parameter {} untranslated", parameter.name)
                    });
                    assert!(
                        valid(name) && parameters.insert(name.to_owned()),
                        "{here}: {name:?}"
                    );
                    assert!(
                        parameter
                            .choices
                            .iter()
                            .all(|c| !c.localizations.is_empty()),
                        "{here}"
                    );
                }
                check(&command.subcommands, &here);
            }
        }
        check(&commands, "");
    }
}
