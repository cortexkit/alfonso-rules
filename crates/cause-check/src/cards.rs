//! Compares the English on a served card with the English produced from its facts.

use std::{
    fs,
    io::{self, Read},
    path::Path,
    process::ExitCode,
};

use card_words::{Reader, explain};
use chrono::FixedOffset;
use cortexkit_causes::CauseList;
use sentences::{EnglishZone, Language};
use serde_json::Value;

pub(crate) const USAGE: &str =
    "cause-check --cards <folder> <causes.json> --now-ms <ms> --offset-minutes <minutes>";

const MAX_FILE: u64 = 1_048_576;

pub(crate) fn run(args: &[String]) -> ExitCode {
    let [folder, list, now_flag, now, offset_flag, offset] = args else {
        return usage();
    };
    if now_flag != "--now-ms" || offset_flag != "--offset-minutes" {
        return usage();
    }
    let now = now.parse();
    let offset = offset
        .parse::<i32>()
        .ok()
        .and_then(|offset| offset.checked_mul(60))
        .and_then(FixedOffset::east_opt);
    let (Ok(now), Some(offset)) = (now, offset) else {
        return usage();
    };
    let list = match owner_list(Path::new(list)) {
        Ok(list) => list,
        Err(why) => {
            eprintln!("{list}: {why}");
            return ExitCode::from(2);
        }
    };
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
    let zone = EnglishZone { now, offset };
    let status = paths
        .iter()
        .map(|path| check(path, &list.owner, zone))
        .max()
        .unwrap_or(0);
    ExitCode::from(status)
}

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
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
    let reader = Reader {
        language: Language::English,
        names: &(),
    };
    let words = match explain(&card, owner, &reader) {
        Ok(words) => words,
        Err(error) => {
            println!("{file}: {error}");
            return 1;
        }
    };
    if let Some(diff) = words.first_difference(zone) {
        println!(
            "{file}: {} differs at character {}\n  Filed: {:?}\n  Words: {:?}",
            diff.path.escape_debug(),
            diff.index + 1,
            diff.filed,
            diff.rendered
        );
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
