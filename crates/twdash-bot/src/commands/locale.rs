//! Slash command translations, applied to every command, subcommand, parameter and choice in
//! one pass when the command list is built.

use crate::app::{Data, Error};
use poise::Command;
use std::borrow::Cow;

/// Discord locales that get the Chinese names. Simplified-Chinese clients see Traditional
/// Chinese too: closer to what they read than the English fallback.
pub const LOCALES: &[&str] = &["zh-TW", "zh-CN"];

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

fn localized(value: &str) -> Cow<'static, [(Cow<'static, str>, Cow<'static, str>)]> {
    LOCALES
        .iter()
        .map(|locale| (Cow::Borrowed(*locale), Cow::Owned(value.to_owned())))
        .collect::<Vec<_>>()
        .into()
}

/// Adds Chinese descriptions and parameter names to `commands` and everything under them.
pub fn localize(commands: &mut [Command<Data, Error>]) {
    for command in commands.iter_mut() {
        localize_command(command);
    }
}

fn localize_command(command: &mut Command<Data, Error>) {
    if let Some(description) = command.description.clone() {
        command.description_localizations = localized(&description);
    }
    for subcommand in &mut command.subcommands {
        localize_command(subcommand);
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
    use std::collections::HashSet;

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
    fn every_command_parameter_and_choice_is_named_validly() {
        let commands = crate::commands::all();
        fn check(commands: &[Command<Data, Error>], path: &str) {
            let mut seen = HashSet::new();
            for command in commands {
                let name: &str = &command.name;
                let here = format!("{path}/{name}");
                assert!(valid(name), "{here}");
                assert!(seen.insert(name.to_owned()), "{here}: duplicate");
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
