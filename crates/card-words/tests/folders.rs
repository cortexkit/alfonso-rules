//! The choice of a folder on a card about a file: what is offered on the path, what each answer covers, and when there's nothing to choose.
//!
//! `filings/folders.json` has invented cards in the form in which Approvals sends them. The recorded ones are those of `phone-approval`.

mod whole_cards;

use std::fmt::Write as _;

use card_words::folders::{Card, CardOption, Choice, Folders, read, renewed};
use sentences::{Language, Piece, Sentence, text};
use serde_json::{Value, json};

const HOME: &str = "/Users/alice";
const EN: Language = Language::English;

fn cards() -> Vec<(String, Value)> {
    let filed: Value = serde_json::from_str(include_str!("filings/folders.json")).unwrap();
    let recorded: Value = serde_json::from_str(include_str!(
        "../../phone-approval/fixtures/folder-choice-v1-pretag/cards.json"
    ))
    .unwrap();
    let invented = (filed.as_array().unwrap().iter()).map(|one| {
        (
            one["case"].as_str().unwrap().to_owned(),
            one["card"].clone(),
        )
    });
    let recorded = ["phone-with", "rtl-folder", "windows-drive", "windows-share"].map(|case| {
        (
            format!("recorded: {case}"),
            recorded[case]["get"]["reply"]["result"].clone(),
        )
    });
    invented.chain(recorded).collect()
}

fn read_card(card: &Value, language: Language) -> Option<Folders> {
    let options: Vec<_> = (card["options"].as_array().unwrap().iter())
        .map(|one| CardOption {
            id: one["id"].as_str().unwrap(),
            effect: one["effect"].as_str().unwrap(),
            folder: one["folder"].as_str(),
        })
        .collect();
    let paths: Vec<_> = (card["paths"].as_array().unwrap().iter())
        .map(|path| path.as_str().unwrap())
        .collect();
    let card = Card {
        operation: card["operation"].as_str().unwrap(),
        options: &options,
        home: card["home"].as_str(),
        suggested_is: card["suggestedIs"].as_str(),
        paths: &paths,
    };
    read(&card, language)
}

/// A card with these folders, from the narrowest to the widest. The one with the number `suggested` is the suggested one.
fn card(folders: &[&str], suggested: usize, paths: &[&str]) -> Value {
    let mut options = vec![json!({"id": "allow_once", "effect": "grant"})];
    for (at, folder) in folders.iter().enumerate() {
        let id = if at == suggested {
            "allow_scope".to_owned()
        } else {
            format!("allow_scope_{}", at + 1)
        };
        options.push(json!({"id": id, "effect": "grant", "folder": folder}));
    }
    options.push(json!({"id": "deny", "effect": "decline"}));
    json!({"operation": "write", "home": HOME, "paths": paths, "options": options})
}

fn names(folders: &Folders) -> Vec<&str> {
    folders.parts.iter().map(|part| &*part.name).collect()
}

/// Each answer from the widest to the narrowest: its folder, what it covers, and its button.
fn answers(folders: &Folders) -> Vec<(&str, String, String)> {
    let answers = folders.parts.iter().filter_map(|part| part.answer.as_ref());
    answers
        .map(|one| (&*one.choice.folder, text(&one.covers), text(&one.button)))
        .collect()
}

fn covers(card: &Value) -> Vec<String> {
    let folders = read_card(card, EN).unwrap();
    answers(&folders).into_iter().map(|one| one.1).collect()
}

fn choice(id: &str, folder: &str) -> Choice {
    Choice {
        id: id.to_owned(),
        folder: folder.to_owned(),
    }
}

#[test]
fn the_choice_reads_whole_in_every_language() {
    for language in Language::ALL {
        let mut page = String::new();
        for (title, card) in cards() {
            let folders = read_card(&card, language).unwrap_or_else(|| panic!("{title}"));
            if !page.is_empty() {
                page.push('\n');
            }
            writeln!(page, "=== {title}\n\n{}", text(&folders.title)).unwrap();
            // The folders that can be chosen stand in brackets, and the chosen one has a star.
            for part in &folders.parts {
                let name = &part.name;
                let drawn = match &part.answer {
                    None => format!("  {name}"),
                    Some(one) if one.choice == folders.chosen => format!("* [{name}]"),
                    Some(_) => format!("  [{name}]"),
                };
                writeln!(page, "  {drawn}").unwrap();
                if let Some(answer) = &part.answer {
                    writeln!(page, "        {}", text(&answer.covers)).unwrap();
                    writeln!(page, "        [ {} ]", text(&answer.button)).unwrap();
                }
            }
        }
        whole_cards::compare("folders", language, &page);
    }
}

#[test]
fn six_folders_stand_on_one_path_and_the_project_is_chosen() {
    let folders = read_card(&cards()[0].1, EN).unwrap();
    assert_eq!(text(&folders.title), "Always allow changes in");
    assert_eq!(
        names(&folders),
        [
            "~", "Work", "Projects", "Gardens", "orchard", "plans", "2027"
        ]
    );
    let home = &folders.parts[0];
    assert_eq!((&*home.folder, &home.answer), (HOME, &None));
    let ids: Vec<_> = (folders.parts.iter())
        .filter_map(|part| Some(&*part.answer.as_ref()?.choice.id))
        .collect();
    assert_eq!(
        ids,
        [
            "allow_scope_6",
            "allow_scope_5",
            "allow_scope_4",
            "allow_scope",
            "allow_scope_2",
            "allow_scope_1"
        ]
    );
    let project = "/Users/alice/Work/Projects/Gardens/orchard";
    assert_eq!(folders.chosen, choice("allow_scope", project));
    let says = answers(&folders);
    let covers: Vec<_> = says.iter().map(|one| &*one.1).collect();
    assert_eq!(
        covers,
        [
            "Covers everything in Work.",
            "Covers everything in Projects.",
            "Covers everything in Gardens.",
            "Covers this project (suggested).",
            "Covers this folder of the project.",
            "Covers only the folder of this file.",
        ]
    );
    assert_eq!(says[3].0, project);
    assert_eq!(says[3].2, "Always allow in orchard");
}

#[test]
fn reading_and_changing_have_titles_of_their_own_and_nothing_else_has_one() {
    let mut card = card(&["/a/b", "/a"], 0, &["/a/b/c"]);
    for (operation, title) in [
        ("write", Some("Always allow changes in")),
        ("read", Some("Always allow reading in")),
        ("exec", None),
        ("", None),
    ] {
        card["operation"] = json!(operation);
        let said = read_card(&card, EN).map(|folders| text(&folders.title));
        assert_eq!(said.as_deref(), title, "{operation}");
    }
}

/// Every card here differs in one thing from one that can be read.
#[test]
fn whatever_is_in_doubt_leaves_the_ordinary_buttons() {
    let paths = &["/a/b/c/file"][..];
    let good = card(&["/a/b/c", "/a/b", "/a"], 1, paths);
    assert!(read_card(&good, EN).is_some());

    let change = |what: &str, change: &dyn Fn(&mut Value)| {
        let mut card = good.clone();
        change(&mut card["options"]);
        assert_ne!(card, good, "{what}");
        assert_eq!(read_card(&card, EN), None, "{what}");
    };
    change("only one folder", &|options| {
        options.as_array_mut().unwrap().drain(3..5);
        // What is left is the suggested one, so nothing else is missing.
        options[1]["id"] = json!("allow_scope");
    });
    change("no folder at all", &|options| {
        for option in options.as_array_mut().unwrap() {
            option.as_object_mut().unwrap().remove("folder");
        }
    });
    change("none is suggested", &|options| {
        options[2]["id"] = json!("allow_scope_2");
    });
    change("two are suggested", &|options| {
        options[3]["id"] = json!("allow_scope");
    });
    change("the suggested one has no folder", &|options| {
        options[2].as_object_mut().unwrap().remove("folder");
    });
    change("an id comes twice", &|options| {
        options[3]["id"] = json!("allow_scope_1");
    });
    change("another option has the id of a folder", &|options| {
        options[4]["id"] = json!("allow_scope_1");
    });
    for at in 1..=3 {
        change("one doesn't allow", &|options| {
            options[at]["effect"] = json!("decline");
        });
    }
    change("from the widest to the narrowest", &|options| {
        options.as_array_mut().unwrap()[1..=3].reverse();
    });
}

#[test]
fn each_folder_has_to_lie_in_the_next_one() {
    let is_read = |folders: &[&str]| read_card(&card(folders, 0, &[]), EN).is_some();
    assert!(is_read(&["/a/b/c", "/a/b"]) && is_read(&["/a/b/c", "/a"]) && is_read(&["/a", "/"]));
    for folders in [
        // The same letters at the beginning aren't the same folder.
        ["/a/bc", "/a/b"],
        ["/a/b", "/a/b"],
        ["/a", "/a/b"],
        ["/c/b", "/a"],
        ["/A/b", "/a"],
        // The same letter with its accent in one sign and in two.
        ["/\u{e9}/b", "/e\u{301}"],
        // Not absolute, or not in the one form in which each folder is written once.
        ["a/b", "a"],
        ["~/a/b", "~/a"],
        ["", ""],
        ["/a/./b", "/a"],
        ["/a/b/.", "/a"],
        ["/a/b/../c", "/a"],
        ["/a/..", "/"],
        ["/a/b/", "/a"],
        ["/a//b", "/a"],
        ["//a/b", "//a"],
        ["/a/b", "/a/"],
        // Windows
        [r"C:\ab", r"C:\a"],
        [r"C:\a\b", r"c:\a"],
        [r"C:\A\b", r"C:\a"],
        [r"C:\a\b", r"D:\a"],
        ["C:/a/b", "C:/a"],
        [r"C:\a\b/../c", r"C:\a"],
        [r"C:\a\..\b", r"C:\a"],
        [r"C:\a\.. \b", r"C:\a"],
        [r"C:\a\\b", r"C:\a"],
        [r"C:\a\b\", r"C:\a"],
        [r"C:a\b", r"C:a"],
        [r"C:\a", "C:"],
        [r"\a\b", r"\a"],
        [r"\\server\share\a", r"\\server"],
        [r"\\server\share\a", r"\\server\share\"],
        [r"\\server\share2\a", r"\\server\share"],
        [r"\\server\..\a\b", r"\\server\..\a"],
        [r"\\?\C:\a\b", r"\\?\C:\a"],
        [r"\\.\C:\a\b", r"\\.\C:\a"],
        ["/a/b", r"C:\a"],
    ] {
        assert!(!is_read(&folders), "{folders:?}");
    }
}

#[test]
fn a_path_begins_at_home_or_at_its_root() {
    let drawn = |home: Option<&str>, folders: &[&str]| {
        let mut card = card(folders, 0, &[]);
        card["home"] = json!(home);
        let folders = read_card(&card, EN).unwrap();
        (folders.parts.iter())
            .map(|part| {
                let mark = if part.answer.is_some() { "*" } else { "" };
                format!("{}{mark} = {}", part.name, part.folder)
            })
            .collect::<Vec<_>>()
    };
    let work = ["/Users/alice/w/x", "/Users/alice/w"];
    assert_eq!(
        drawn(Some(HOME), &work),
        [
            "~ = /Users/alice",
            "w* = /Users/alice/w",
            "x* = /Users/alice/w/x"
        ]
    );
    let from_the_root = [
        "/ = /",
        "Users = /Users",
        "alice = /Users/alice",
        "w* = /Users/alice/w",
        "x* = /Users/alice/w/x",
    ];
    // Another person whose name begins with the same letters, and what isn't a home folder.
    for home in [
        None,
        Some("/Users/ali"),
        Some("/"),
        Some(""),
        Some("Users/alice"),
        Some("/Users/alice/"),
        Some(r"C:\Users"),
    ] {
        assert_eq!(drawn(home, &work), from_the_root, "{home:?}");
    }
    // The home folder itself is offered.
    assert_eq!(
        drawn(Some(HOME), &["/Users/alice/w", HOME]),
        ["~* = /Users/alice", "w* = /Users/alice/w"]
    );
    // What lies above the home folder is an answer, too, so it needs its place on the path.
    assert_eq!(
        drawn(Some(HOME), &["/Users/alice/w", "/Users"]),
        [
            "/ = /",
            "Users* = /Users",
            "alice = /Users/alice",
            "w* = /Users/alice/w"
        ]
    );
    assert_eq!(drawn(None, &["/a", "/"]), ["/* = /", "a* = /a"]);
    // The part of the home folder has the sign of it, and a folder that is really called so has its name.
    assert_eq!(
        drawn(Some(HOME), &["/Users/alice/~/x", "/Users/alice/~"]),
        [
            "~ = /Users/alice",
            "~* = /Users/alice/~",
            "x* = /Users/alice/~/x"
        ]
    );
    assert_eq!(
        drawn(None, &[r"C:\a b\c", r"C:\"]),
        [r"C:\* = C:\", r"a b = C:\a b", r"c* = C:\a b\c"]
    );
    assert_eq!(
        drawn(None, &[r"\\attic\photos\2024\May", r"\\attic\photos\2024"]),
        [
            r"\\attic\photos = \\attic\photos",
            r"2024* = \\attic\photos\2024",
            r"May* = \\attic\photos\2024\May"
        ]
    );
    // Elsewhere a backslash is a letter like any other.
    assert_eq!(
        drawn(None, &[r"/a\b/c", r"/a\b"]),
        ["/ = /", r"a\b* = /a\b", r"c* = /a\b/c"]
    );
}

#[test]
fn a_folder_without_a_name_of_its_own_is_called_by_its_path() {
    let folders = |folders: &[&str]| read_card(&card(folders, 0, &[]), EN).unwrap();
    for (read, button) in [
        (folders(&["/a", "/"]), "Always allow in /"),
        (folders(&[r"C:\a", r"C:\"]), r"Always allow in C:\"),
        (folders(&[r"\\s\t\a", r"\\s\t"]), r"Always allow in \\s\t"),
        // On the path it's `~`, but a button says which one.
        (folders(&["/Users/alice/w", HOME]), "Always allow in alice"),
    ] {
        assert_eq!(answers(&read)[0].2, button);
    }
}

#[test]
fn what_an_answer_covers_depends_on_the_suggestion() {
    let mut card = card(&["/a/b/c", "/a/b", "/a"], 1, &["/a/b/c/file"]);
    for (word, middle, narrowest) in [
        (
            json!("project"),
            "Covers this project (suggested).",
            "Covers only the folder of this file.",
        ),
        (
            json!("folder"),
            "Covers everything in b (suggested).",
            "Covers only the folder of this file.",
        ),
        (
            json!(null),
            "Covers everything in b (suggested).",
            "Covers only the folder of this file.",
        ),
        (
            json!("Project"),
            "Covers everything in b (suggested).",
            "Covers only the folder of this file.",
        ),
    ] {
        card["suggestedIs"] = word;
        assert_eq!(
            covers(&card),
            ["Covers everything in a.", middle, narrowest]
        );
    }
}

#[test]
fn the_suggested_folder_can_be_the_narrowest_one() {
    let mut card = card(&["/a/b", "/a"], 0, &["/a/b/file"]);
    assert_eq!(
        covers(&card)[1],
        "Covers only the folder of this file (suggested)."
    );
    card["suggestedIs"] = json!("project");
    assert_eq!(covers(&card)[1], "Covers this project (suggested).");
}

#[test]
fn only_the_folder_of_one_file_is_called_so() {
    let folders = ["/a/b/c", "/a/b", "/a"];
    for paths in [
        &[][..],
        &["/a/b/c/one", "/a/b/c/two"],
        // Deeper, somewhere else, the folder itself, and what can't be read.
        &["/a/b/c/d/file"],
        &["/a/b/file"],
        &["/a/b/c"],
        &["/a/b/c/../c/file"],
        &["/a/b/c/"],
        &["file"],
    ] {
        let mut card = card(&folders, 1, paths);
        assert_eq!(covers(&card)[2], "Covers everything in c.", "{paths:?}");
        card["suggestedIs"] = json!("project");
        assert_eq!(
            covers(&card)[2],
            "Covers this folder of the project.",
            "{paths:?}"
        );
    }
    let card = card(&[r"C:\a\b", r"C:\a"], 1, &[r"C:\a\b\file"]);
    assert_eq!(covers(&card)[1], "Covers only the folder of this file.");
}

/// The name of a folder in all places where it's shown.
fn shown(name: &str) -> String {
    let folder = format!("/a/{name}");
    let folders = read_card(&card(&[&folder, "/a"], 1, &[]), Language::German).unwrap();
    let part = folders.parts.last().unwrap();
    let answer = part.answer.as_ref().unwrap();
    assert_eq!((&part.folder, &answer.choice.folder), (&folder, &folder));
    for sentence in [&answer.covers, &answer.button] {
        let in_it: Vec<_> = (sentence.pieces.iter())
            .filter_map(|piece| match piece {
                Piece::Name { text, id, .. } => Some((text, id)),
                _ => None,
            })
            .collect();
        assert_eq!(in_it, [(&part.name, &None)]);
    }
    part.name.clone()
}

#[test]
fn a_name_is_shown_as_it_is() {
    let long = "ä".repeat(200);
    let longer = "x".repeat(5000);
    for name in [
        "orchard",
        &long,
        &longer,
        "Our  photos",
        " a ",
        " ",
        "a\u{a0}b",
        "I'm “here”",
        "{ $folder }",
        "…",
        "🌳",
        // Newer than the letters that `sentences` knows.
        "\u{1fae0}",
        "👨\u{200d}👩\u{200d}👧",
        "👩🏽\u{200d}💻",
        "🏳\u{fe0f}\u{200d}🌈",
        "❤\u{fe0f}\u{200d}🔥 a",
        "❤\u{fe0e}",
        "1\u{fe0f}\u{20e3}",
        "🇩🇪",
        "书房",
        // Hindi and Sinhala, whose spelling needs a joiner behind the mark that takes the vowel.
        "क्\u{200d}ष",
        "क्\u{200c}ष",
        "ශ්\u{200d}රී",
    ] {
        assert_eq!(shown(name), name);
    }
}

#[test]
fn a_name_from_right_to_left_keeps_its_direction_to_itself() {
    for name in ["مشاريع", "a מ", "كتاب 2027", "می\u{200c}خواهم"] {
        assert_eq!(shown(name), format!("\u{2068}{name}\u{2069}"));
    }
}

#[test]
fn a_sign_that_nobody_can_see_has_a_mark_in_its_place() {
    for (name, expected) in [
        ("a\nb", "a\u{fffd}b"),
        ("a\r\n\tb", "a\u{fffd}\u{fffd}\u{fffd}b"),
        ("a\u{2028}b", "a\u{fffd}b"),
        ("\u{200b}", "\u{fffd}"),
        ("a\u{ad}b", "a\u{fffd}b"),
        ("a\u{202e}b", "a\u{fffd}b"),
        ("a\u{2068}b", "a\u{fffd}b"),
        ("\u{2068}a\u{2069}", "\u{fffd}a\u{fffd}"),
        // Joiners between other letters, at an end, twice, and between two scripts.
        ("a\u{200d}b", "a\u{fffd}b"),
        ("a\u{200c}b", "a\u{fffd}b"),
        ("क\u{200d}", "क\u{fffd}"),
        ("\u{200c}क", "\u{fffd}क"),
        ("क\u{200c}\u{200c}क", "क\u{fffd}\u{fffd}क"),
        ("क\u{200d}a", "क\u{fffd}a"),
        ("क\u{200d}ক", "क\u{fffd}ক"),
        ("🌳\u{200d}a", "🌳\u{fffd}a"),
        ("🌳\u{200c}🌳", "🌳\u{fffd}🌳"),
        ("🌳\u{200d}", "🌳\u{fffd}"),
        // Where the sign for a coloured picture changes nothing.
        ("a\u{fe0f}", "a\u{fffd}"),
        ("🌳\u{fe0f}", "🌳\u{fffd}"),
        ("❤\u{fe0f}\u{fe0f}", "❤\u{fe0f}\u{fffd}"),
        ("1\u{fe0f}", "1\u{fffd}"),
        // Letters that hide in the flag of a region.
        ("🏴\u{e0067}", "🏴\u{fffd}"),
    ] {
        assert_eq!(shown(name), expected, "{name:?}");
    }
    assert_eq!(shown("م\u{200d}"), "\u{2068}م\u{fffd}\u{2069}");
}

/// In Chinese a name of Chinese signs has no space beside it.
#[test]
fn a_chinese_name_closes_up_with_its_sentence() {
    let folders = read_card(
        &card(&["/书房/a", "/书房"], 0, &[]),
        Language::SimplifiedChinese,
    );
    let folders = folders.unwrap();
    assert_eq!(answers(&folders)[0].2, "在书房中始终允许");
    assert_eq!(answers(&folders)[1].2, "在 a 中始终允许");
}

#[test]
fn a_renewed_card_keeps_a_choice_only_with_its_id_and_its_folder() {
    let old = read_card(&card(&["/a/b/c", "/a/b", "/a"], 1, &[]), EN).unwrap();
    let narrow = choice("allow_scope_1", "/a/b/c");
    assert_eq!(renewed(&narrow, &old), narrow);
    assert_eq!(renewed(&old.chosen, &old), old.chosen);

    // The same id is another folder now, narrower or wider.
    for folders in [["/a/b/c/d", "/a/b/c"], ["/a/b", "/a"]] {
        let new = read_card(&card(&folders, 1, &[]), EN).unwrap();
        assert_eq!(renewed(&narrow, &new), choice("allow_scope", folders[1]));
    }
    // The same folder has another id now, or isn't offered any more.
    let new = read_card(&card(&["/a/b/c/d", "/a/b/c", "/a"], 2, &[]), EN).unwrap();
    assert_eq!(renewed(&narrow, &new), choice("allow_scope", "/a"));
    // The person had left the suggestion as it was, and it's another one now.
    assert_eq!(renewed(&old.chosen, &new), choice("allow_scope", "/a"));
    // A folder on the path that can't be allowed is no choice.
    let not_offered = choice("allow_scope_9", "/a/b");
    assert_eq!(renewed(&not_offered, &new), new.chosen);
}

#[test]
fn every_text_is_in_the_language_that_was_asked_for() {
    for language in Language::ALL {
        for (title, card) in cards() {
            let folders = read_card(&card, language).unwrap();
            let is_ours = |one: &Sentence| one.language == language;
            assert!(is_ours(&folders.title), "{title}");
            for answer in folders.parts.iter().filter_map(|part| part.answer.as_ref()) {
                assert!(
                    is_ours(&answer.covers) && is_ours(&answer.button),
                    "{title}"
                );
            }
        }
    }
}

/// The same numbers in every run.
struct Random(u64);

impl Random {
    fn below(&mut self, end: usize) -> usize {
        // The random numbers of the method xorshift64.
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(end).unwrap()).unwrap()
    }
}

#[test]
fn the_parts_put_together_again_are_the_folder_of_the_answer() {
    const PIECES: [&str; 14] = [
        "a",
        "b",
        "bc",
        " ",
        ".",
        "..",
        "~",
        "é",
        "书",
        "م",
        "🌳",
        "❤\u{fe0f}",
        "C:",
        "-",
    ];
    let mut random = Random(0x0095_1230);
    let mut seen = [0; 4];
    for _ in 0..5000 {
        let (root, separator) = [("/", "/"), (r"C:\", r"\"), (r"\\s\t", r"\")][random.below(3)];
        let mut names = Vec::new();
        for _ in 0..=random.below(8) {
            let name: String = (0..=random.below(3))
                .map(|_| PIECES[random.below(PIECES.len())])
                .collect();
            // A name of dots and spaces is a test of its own.
            if !name.trim_end_matches(['.', ' ']).is_empty() {
                names.push(name);
            }
        }
        // The folders of this tree from the root on, put together here from their names alone.
        let mut tree = vec![root.to_owned()];
        for name in &names {
            let above = tree.last().unwrap();
            let between = if above.ends_with(separator) {
                ""
            } else {
                separator
            };
            tree.push(format!("{above}{between}{name}"));
        }
        let mut offered: Vec<_> = tree
            .iter()
            .filter(|_| random.below(2) == 0)
            .map(|one| &**one)
            .collect();
        offered.reverse();
        if offered.len() < 2 {
            continue;
        }
        let suggested = random.below(offered.len());
        let mut card = card(&offered, suggested, &[]);
        let home = &tree[random.below(tree.len())];
        card["home"] = json!(home);

        let folders = read_card(&card, EN).unwrap_or_else(|| panic!("{offered:?}"));
        let mut together = String::new();
        let mut answered = Vec::new();
        for part in &folders.parts {
            let name = (part.name.strip_prefix('\u{2068}'))
                .and_then(|name| name.strip_suffix('\u{2069}'))
                .unwrap_or(&part.name);
            if together.is_empty() {
                let begins_at_home = name == "~";
                seen[usize::from(begins_at_home)] += 1;
                together = if begins_at_home { home } else { name }.to_owned();
            } else {
                if !together.ends_with(separator) {
                    together.push_str(separator);
                }
                together.push_str(name);
            }
            assert_eq!(part.folder, together);
            if let Some(answer) = &part.answer {
                assert_eq!(answer.choice.folder, together);
                assert_eq!(renewed(&answer.choice, &folders), answer.choice);
                answered.push(&*answer.choice.folder);
            }
        }
        // Every answer has its place, and the path ends with the narrowest one.
        answered.reverse();
        assert_eq!(answered, offered);
        assert_eq!(together, offered[0]);
        assert_eq!(folders.chosen, choice("allow_scope", offered[suggested]));
        seen[2 + usize::from(separator == r"\")] += 1;
    }
    assert!(seen.iter().all(|&times| times > 100), "{seen:?}");
}
