//! Compares the lists of causes that a release carries with the words of `cause-words`.
//!
//! ```text
//! cause-check causes-insula.json causes-….json    before a release: every cause for which the words are missing or no longer fit
//! cause-check --translations                      how much each language has, and what is missing
//! cause-check --cards <folder> <causes.json> --now-ms <ms> --offset-minutes <minutes>
//! cause-check --notices <file.json> <causes.json> --now-ms <ms> --offset-minutes <minutes>
//! ```
//!
//! It ends with 0 if everything is right, with 1 if it has found something, and with 2 if it couldn't look.

use std::{env, fs, process::ExitCode};

use cause_words::{line_of, line_of_error, lists};
use cortexkit_causes::{CauseList, Problem, compatible};
use sentences::Language;

mod cards;

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    match arguments.as_slice() {
        [] => {
            eprintln!(
                "cause-check <causes-….json>…\ncause-check --translations\n{}\n{}",
                cards::USAGE,
                cards::NOTICES_USAGE
            );
            ExitCode::from(2)
        }
        [only] if only == "--translations" => {
            translations();
            ExitCode::SUCCESS
        }
        [option, args @ ..] if option == "--cards" => cards::run(args),
        [option, args @ ..] if option == "--notices" => cards::run_notices(args),
        files => files
            .iter()
            .map(|file| check(file))
            .max()
            .map_or(ExitCode::SUCCESS, ExitCode::from),
    }
}

/// Looks at one list, and gives the number with which the program ends.
fn check(file: &str) -> u8 {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("{file}: can’t be read: {error}");
            return 2;
        }
    };
    let findings = match CauseList::parse(&text) {
        Ok(list) => {
            let findings = findings(&list, &text);
            if findings.is_empty() {
                let count = list.causes.iter().filter(|cause| !cause.retired).count();
                println!(
                    "{file}: all {count} causes of {} have their words",
                    list.owner
                );
            }
            findings
        }
        Err(error) => vec![(line_of_error(&text, &error), error.to_string())],
    };
    for (line, says) in &findings {
        if *line == 0 {
            println!("{file}: {says}");
        } else {
            println!("{file}:{line}: {says}");
        }
    }
    u8::from(!findings.is_empty())
}

/// Everything because of which a person would read a general sentence instead of the right one, or a program breaks the rules for a
/// newer list. Each with its line.
fn findings(list: &CauseList, text: &str) -> Vec<(usize, String)> {
    let known = lists()
        .iter()
        .filter_map(|known| CauseList::parse(known).ok());
    let known = known
        .into_iter()
        .find(|known| known.owner == list.owner)
        .unwrap_or_else(|| CauseList::new(list.owner.clone()));
    let has_words = |code: &str| known.causes.iter().any(|cause| cause.code == code);
    let sent = list.causes.iter().filter(|cause| !cause.retired);
    let mut findings: Vec<(usize, String)> = sent
        .filter(|cause| !has_words(&cause.code))
        .map(|cause| {
            (
                line_of(text, &cause.code),
                format!("`{}` has no words", cause.code),
            )
        })
        .collect();
    let changes = compatible(&known, list).into_iter();
    findings.extend(
        changes
            // Words may be ahead of a program, so a code that only they have says nothing about the program.
            .filter(|change| !matches!(change, Problem::RemovedCode { .. }))
            .map(|change| {
                (
                    line_of(text, change.code().unwrap_or_default()),
                    change.to_string(),
                )
            }),
    );
    findings.sort();
    findings
}

fn translations() {
    let all: Vec<_> = cause_words::table().entries().collect();
    for language in Language::ALL {
        let missing: Vec<_> = all.iter().filter(|entry| !entry.has(language)).collect();
        println!(
            "{}: {} of {}",
            language.tag(),
            all.len() - missing.len(),
            all.len()
        );
        for entry in missing {
            // The general sentences and the names of the parts have keys that begin with a sign.
            println!("    {}", entry.key().trim_start_matches('@'));
        }
    }
}
