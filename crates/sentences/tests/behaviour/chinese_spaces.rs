//! The spaces in all recorded Chinese pages of this repository. Chinese has none between two of its own characters, and one between
//! its characters and a Latin letter or a digit: "在 studio 上", "以及另外 3 个", but "在一个项目中".

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

/// What the pages have and what is right all the same. Each one is the text around the place and the reason. A path, a command, a name
/// between quotation marks and a text that a computer has written keep the spaces that they came with: if a page shows one that
/// breaks a rule, it belongs here, too.
const EXCEPTIONS: [(&str, &str); 3] = [
    ("为这个项目选定 ", BESIDE),
    ("此类型的默认记忆包 ", BESIDE),
    ("内置的默认记忆包 ", BESIDE),
];

const BESIDE: &str =
    "the page of a memory pack puts two texts of the app beside each other in one line, each whole";

#[test]
fn the_recorded_chinese_pages_have_a_space_only_beside_latin_letters_and_digits() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut wrong = Vec::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut needed = BTreeSet::new();
    for of in children(&crates) {
        let name = of.file_name().unwrap().to_string_lossy().into_owned();
        for page in pages(&of.join("tests")) {
            for (at, line) in fs::read_to_string(&page).unwrap().lines().enumerate() {
                *seen.entry(name.clone()).or_default() += usize::from(line.contains(is_chinese));
                for place in faults(line) {
                    let before = &line[..place];
                    match EXCEPTIONS.iter().find(|(text, _)| before.ends_with(text)) {
                        Some((text, _)) => drop(needed.insert(*text)),
                        None => wrong.push(format!("{}:{}: {line}", page.display(), at + 1)),
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));

    // An exception that nothing needs any more would only hide the next slip.
    for (text, reason) in EXCEPTIONS {
        assert!(needed.contains(text), "nothing needs “{text}”: {reason}");
    }
    // If a crate moves its pages, this test must not go on without them.
    for of in [
        "approval-words",
        "card-words",
        "cause-words",
        "chat-facts",
        "chat-words",
        "devices-page",
        "key-edit",
        "model-change",
        "outbox-words",
        "package-words",
        "permission-words",
        "remove-computer",
        "restore-words",
        "review-news",
    ] {
        assert!(
            seen.get(of).is_some_and(|lines| *lines > 0),
            "no Chinese page of {of} was read"
        );
    }
}

#[test]
fn both_rules_find_a_slip_and_leave_the_rest() {
    for wrong in [
        "在 一个项目中",
        "在一个项目  中",
        "这部 iPhone目前",
        "检查studio 上",
        "另外 3个",
        "已用 5%和9秒",
        "2027年底有3天",
    ] {
        assert!(!faults(wrong).is_empty(), "{wrong}");
    }
    for right in [
        "在 studio 上，以及另外 3 个",
        "这部 iPhone 目前",
        "“{ $name }”的 1.5 GB",
        "下次尝试：2027年1月2日 23:15",
        "‹year›年12月3日",
        "正在运行：ls -la",
        "周报 · 图片 | 网页",
    ] {
        assert!(faults(right).is_empty(), "{right}");
    }
}

/// The places in a line where a space is too much or missing, each as the byte index of the character that follows.
fn faults(line: &str) -> Vec<usize> {
    let mut faults = Vec::new();
    // The last character that is no space, and whether spaces followed it.
    let (mut last, mut spaced) = (None, false);
    for (at, ch) in line.char_indices() {
        if ch == ' ' {
            spaced = true;
            continue;
        }
        if let Some(before) = last {
            let is_wrong = if spaced {
                is_chinese(before) && is_chinese(ch)
            } else {
                is_chinese(before) && ch.is_ascii_alphanumeric()
                    || before.is_ascii_alphanumeric() && is_chinese(ch)
            };
            if is_wrong && !is_inside_a_date(&line[..at], &line[at..]) {
                faults.push(at);
            }
        }
        (last, spaced) = (Some(ch), false);
    }
    faults
}

/// A date is written without spaces: "2027年1月2日". A page can have a placeholder for the year: "‹year›年1月2日".
fn is_inside_a_date(before: &str, after: &str) -> bool {
    let digits_before = before.ends_with(|ch: char| ch.is_ascii_digit());
    let sign_follows = after.starts_with(['年', '月', '日']);
    let rest = after.trim_start_matches(|ch: char| ch.is_ascii_digit());
    let number_of_a_date = rest.len() < after.len() && rest.starts_with(['月', '日']);
    digits_before && sign_follows || before.ends_with(['年', '月']) && number_of_a_date
}

fn is_chinese(ch: char) -> bool {
    matches!(ch, '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{20000}'..='\u{3ffff}')
}

/// Every recorded page below, whatever its language: some have all languages in one file.
fn pages(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for path in children(folder) {
        if path.is_dir() {
            found.extend(pages(&path));
        } else if path.extension().is_some_and(|ending| ending == "txt") {
            found.push(path);
        }
    }
    found
}

fn children(folder: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .map(|entry| entry.unwrap().path())
        .collect();
    found.sort();
    found
}
