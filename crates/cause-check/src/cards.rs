//! Compares the English on a served card or notice with the English produced from its facts.

use std::{
    fs,
    io::{self, Read},
    path::Path,
    process::ExitCode,
};

use card_words::{Difference, Reader, Where, Why, Words, explain, explain_notice};
use chrono::FixedOffset;
use cortexkit_causes::CauseList;
use sentences::{EnglishZone, Language};
use serde_json::Value;

pub(crate) const USAGE: &str =
    "cause-check --cards <folder> <causes.json> --now-ms <ms> --offset-minutes <minutes>";

pub(crate) const NOTICES_USAGE: &str =
    "cause-check --notices <file.json> <causes.json> --now-ms <ms> --offset-minutes <minutes>";

const MAX_FILE: u64 = 1_048_576;

/// What both checks are told: what to look at, whose texts they are, and the clock with which they were written.
struct Asked<'a> {
    path: &'a str,
    owner: String,
    zone: EnglishZone,
}

impl<'a> Asked<'a> {
    fn read(args: &'a [String], usage: &str) -> Result<Self, ExitCode> {
        let zone = |now_flag: &str, now: &str, offset_flag: &str, offset: &str| {
            if now_flag != "--now-ms" || offset_flag != "--offset-minutes" {
                return None;
            }
            let offset = offset.parse::<i32>().ok()?.checked_mul(60)?;
            Some(EnglishZone {
                now: now.parse().ok()?,
                offset: FixedOffset::east_opt(offset)?,
            })
        };
        let asked = match args {
            [path, list, now_flag, now, offset_flag, offset] => {
                zone(now_flag, now, offset_flag, offset).map(|zone| (path, list, zone))
            }
            _ => None,
        };
        let Some((path, list, zone)) = asked else {
            eprintln!("{usage}");
            return Err(ExitCode::from(2));
        };
        match owner_list(Path::new(list)) {
            Ok(list) => Ok(Self {
                path,
                owner: list.owner,
                zone,
            }),
            Err(why) => {
                eprintln!("{list}: {why}");
                Err(ExitCode::from(2))
            }
        }
    }
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    let asked = match Asked::read(args, USAGE) {
        Ok(asked) => asked,
        Err(end) => return end,
    };
    let folder = asked.path;
    let paths = match card_files(Path::new(folder)) {
        Ok(paths) if !paths.is_empty() => paths,
        Ok(_) => {
            eprintln!("{folder}: no JSON card files");
            return ExitCode::from(2);
        }
        Err(error) => {
            eprintln!("{folder}: {error}");
            return ExitCode::from(2);
        }
    };
    let status = paths
        .iter()
        .map(|path| check(path, &asked.owner, asked.zone))
        .max()
        .unwrap_or(0);
    ExitCode::from(status)
}

/// Looks at recorded notices: a list of rows and of opened alerts, bare or below `row` and `plaintext`, as the module that sent them records them.
pub(crate) fn run_notices(args: &[String]) -> ExitCode {
    let asked = match Asked::read(args, NOTICES_USAGE) {
        Ok(asked) => asked,
        Err(end) => return end,
    };
    let file = asked.path;
    let source = match limited(Path::new(file)) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("{file}: {error}");
            return ExitCode::from(2);
        }
    };
    let cases: Vec<Value> = match serde_json::from_str(&source) {
        Ok(cases) => cases,
        Err(error) => {
            eprintln!("{file}: not a JSON list of notices: {error}");
            return ExitCode::from(2);
        }
    };
    let mut status = 0;
    let mut with_words = 0;
    for (at, case) in cases.iter().enumerate() {
        let name = case.get("case").and_then(Value::as_str);
        let name = name.map_or_else(
            || format!("notice {}", at + 1),
            |name| name.escape_debug().to_string(),
        );
        let notice = ["row", "plaintext"].iter().find_map(|key| case.get(*key));
        let words = explain_notice(
            notice.unwrap_or(case),
            &asked.owner,
            &Where::Here,
            &english(),
        );
        let words = match words {
            Ok(words) => words,
            // An old notice, or one without room for words. Whoever recorded it has to know whether that's meant.
            Err(why) if why.reason == Why::MissingWords => {
                println!("{file}: {name}: {why}, so it stays as it came");
                continue;
            }
            Err(why) => {
                with_words += 1;
                status = 1;
                println!("{file}: {name}: {why}");
                continue;
            }
        };
        with_words += 1;
        let place = format!("{file}: {name}");
        if tell_all(&place, &words, asked.zone) {
            status = 1;
        } else {
            println!("{place}: English matches");
        }
    }
    if with_words == 0 {
        eprintln!("{file}: no notice with words");
        return ExitCode::from(2);
    }
    ExitCode::from(status)
}

/// Names every text that differs. A notice has only two, so the second needn't wait until the first is right.
fn tell_all(place: &str, words: &Words, zone: EnglishZone) -> bool {
    let mut any = false;
    for different in words.differences(zone) {
        tell(place, &different);
        any = true;
    }
    any
}

fn tell(place: &str, different: &Difference<'_>) {
    println!(
        "{place}: {} differs at character {}\n  Filed: {:?}\n  Words: {:?}",
        different.path.escape_debug(),
        different.index + 1,
        different.filed,
        different.rendered
    );
}

fn english() -> Reader<'static> {
    Reader {
        language: Language::English,
        names: &(),
    }
}

fn card_files(folder: &Path) -> io::Result<Vec<std::path::PathBuf>> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "json") && entry.file_type()?.is_file() {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}

fn owner_list(path: &Path) -> Result<CauseList, String> {
    let text = limited(path).map_err(|error| error.to_string())?;
    let list = CauseList::parse(text).map_err(|error| error.to_string())?;
    let known = cause_words::lists()
        .iter()
        .filter_map(|known| CauseList::parse(known).ok())
        .find(|known| known.owner == list.owner);
    if known.is_none_or(|known| known.phrases != list.phrases) {
        return Err(format!(
            "the built words do not have this phrase list for {}; build cause-check with this owner's words first",
            list.owner
        ));
    }
    Ok(list)
}

fn limited(path: &Path) -> io::Result<String> {
    let mut text = String::new();
    fs::File::open(path)?
        .take(MAX_FILE + 1)
        .read_to_string(&mut text)?;
    if text.len() as u64 > MAX_FILE {
        return Err(io::Error::other("the file exceeds 1 MiB"));
    }
    Ok(text)
}

fn check(path: &Path, owner: &str, zone: EnglishZone) -> u8 {
    let file = path.display();
    let source = match limited(path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("{file}: {error}");
            return 2;
        }
    };
    let card: Value = match serde_json::from_str(&source) {
        Ok(card) => card,
        Err(error) => {
            eprintln!("{file}: not a JSON card: {error}");
            return 2;
        }
    };
    let words = match explain(&card, owner, &english()) {
        Ok(words) => words,
        Err(error) => {
            println!("{file}: {error}");
            return 1;
        }
    };
    if let Some(diff) = words.first_difference(zone) {
        tell(&file.to_string(), &diff);
        return 1;
    }
    let notes = words
        .all()
        .filter(|(path, _)| words.filed(path).is_none())
        .count();
    if notes == 0 {
        println!("{file}: English matches");
    } else {
        println!(
            "{file}: comparable English matches; {notes} preview notes have no text of their own to compare"
        );
    }
    0
}
