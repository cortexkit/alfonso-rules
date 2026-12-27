//! Choices named by more than one sentence rather than inferred from one use.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::ErrorKind,
};

use crate::{
    Folder, Place, Problem, Schema,
    functions::{camel, can_be_rust},
};

pub(crate) type Choices = BTreeMap<String, Vec<String>>;

pub(crate) fn read(folders: &[Folder], problems: &mut Vec<Problem>) -> Choices {
    let mut choices = Choices::new();
    for folder in folders
        .iter()
        .filter(|folder| matches!(folder.schema, Schema::FromEnglish))
    {
        let file = folder.path.join("choices.json");
        let mut report = |line, says| {
            problems.push(Problem {
                at: Place {
                    file: file.clone(),
                    line,
                },
                says,
            })
        };
        let text = match fs::read_to_string(&file) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => {
                report(0, format!("can’t be read: {error}"));
                continue;
            }
        };
        let found = match serde_json::from_str::<Choices>(&text) {
            Ok(found) => found,
            Err(error) => {
                report(
                    error.line(),
                    format!("a list of choices needs names and arrays of words: {error}"),
                );
                continue;
            }
        };
        for (name, mut words) in found {
            let key = format!("{name:?}");
            let line = text
                .lines()
                .position(|line| line.contains(&key))
                .map_or(1, |line| line + 1);
            if !can_be_rust(&name) {
                report(
                    line,
                    format!("`{name}` can’t be the name of a choice in Rust"),
                );
                continue;
            }
            let variants: BTreeSet<_> = words.iter().map(|word| camel(word)).collect();
            if words.is_empty()
                || words.len() != variants.len()
                || words.iter().any(|word| {
                    !can_be_rust(word)
                        || matches!(word.as_str(), "other" | "missing" | "here" | "unnamed")
                })
            {
                report(
                    line,
                    format!(
                        "`{name}` needs distinct words that can be Rust variants, not `other`, `missing`, `here` or `unnamed`"
                    ),
                );
                continue;
            }
            words.sort();
            match choices.get(&name) {
                Some(known) if known != &words => report(
                    line,
                    format!("`{name}` has different words in another folder"),
                ),
                None if choices.keys().any(|known| camel(known) == camel(&name)) => {
                    report(
                        line,
                        format!("another choice has the Rust name `{}`", camel(&name)),
                    );
                }
                Some(_) => {}
                None => {
                    choices.insert(name, words);
                }
            }
        }
    }
    choices
}
