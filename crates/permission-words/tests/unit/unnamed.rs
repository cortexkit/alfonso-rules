//! Every sentence with a name in it, and what it says when nobody knows the name.

use std::{fmt::Write as _, fs, path::Path};

use phone_permissions::{ComputerName, Module, WhichComputer};
use sentences::{Entry, Filling, Kind, Language, Of, text};

use super::{another_computer, computer, fonso, listed, service, which_listed};
use crate::words::TABLE;

#[path = "../forms/mod.rs"]
mod forms;

/// These are only taken when there is a name.
const ONLY_WITH_A_NAME: [&str; 9] = [
    "history/history_alfonso_on",
    "history/history_unpaired_alfonso_on",
    "permissions/holder_with_workers",
    "permissions/perm_ask_must_ask",
    "permissions/perm_ask_must_ask_with_workers",
    "permissions/perm_ask_will_ask",
    "permissions/perm_sheet_again",
    "permissions/perm_sheet_older",
    "permissions/perm_still_counts_and_another",
];

fn named(name: &str, mark: Option<&str>) -> ComputerName {
    ComputerName {
        key: format!("key of {name}").into(),
        name: name.into(),
        mark: mark.map(Into::into),
    }
}

/// The computers of a signature. This list comes from the words of the approvals.
fn signed(lang: Language, names: &[Option<&str>]) -> Filling {
    let computers: Vec<_> = (names.iter())
        .map(|name| phone_signed::Computer {
            machine_id: "computer-1".into(),
            short_id: "fed7".into(),
            name: name.map(Into::into),
            named_by: "paired".into(),
            needs_id: false,
        })
        .collect();
    approval_words::outside::listed_computers(lang, &computers).expect("a list")
}

/// How this value is with a name and in every way without one. Nothing for a value that is no name.
fn ways(lang: Language, id: &str, value: &str) -> Option<Vec<(&'static str, Filling)>> {
    let one = |name, mark| computer(lang, &named(name, mark));
    let list = |names: Vec<Filling>| listed(lang, names).expect("a list");
    let part = |id: &str, name: &str| {
        let module = Module {
            id: id.into(),
            name: name.into(),
        };
        service(lang, &module)
    };
    let agent = |name| fonso(lang, name, Some("fonso-1"));
    let unpaired = WhichComputer {
        paired: None,
        name: None,
        short_id: "ef5".into(),
    };
    Some(match (id, value) {
        ("permissions/alone", _) => return None,
        (_, "computer") => vec![
            ("named", one("studio", None)),
            ("unnamed", one("", None)),
            ("marked", one("", Some("a12"))),
        ],
        (_, "other_computer") => vec![("named", one("loft", None)), ("unnamed", one(" ", None))],
        ("permissions/perm_sheet_goes_away_on", _) => vec![
            ("named", signed(lang, &[Some("studio"), Some("loft")])),
            ("unnamed", signed(lang, &[None])),
            ("first", signed(lang, &[None, Some("loft")])),
            ("last", signed(lang, &[Some("studio"), None])),
        ],
        (_, "computers") => vec![
            ("named", list(vec![one("studio", None), one("loft", None)])),
            ("unnamed", list(vec![one("", None)])),
            ("first", list(vec![one("", None), one("loft", None)])),
            ("last", list(vec![one("studio", None), one("", None)])),
            (
                "marked",
                list(vec![one("studio", None), one("", Some("a12"))]),
            ),
            (
                "unpaired",
                list(vec![one("studio", None), which_listed(lang, &unpaired)]),
            ),
            (
                "both",
                list(vec![
                    one("studio", None),
                    one("", None),
                    another_computer(lang),
                ]),
            ),
        ],
        (_, "fonsos") => vec![
            (
                "named",
                list(vec![agent(Some("Cedar")), agent(Some("Pine"))]),
            ),
            ("unnamed", list(vec![agent(None)])),
            ("first", list(vec![agent(None), agent(Some("Pine"))])),
            ("last", list(vec![agent(Some("Cedar")), agent(None)])),
            ("several", list(vec![agent(None), agent(None), agent(None)])),
        ],
        (_, "fonso" | "name" | "holder") => {
            vec![("named", agent(Some("Cedar"))), ("unnamed", agent(None))]
        }
        (_, "service") => vec![
            ("named", part("example", "Example")),
            ("unnamed", part("example", "example")),
        ],
        _ => return None,
    })
}

/// A value that is no name.
fn other(kind: &Kind<&str>, count: u64) -> Filling {
    match kind {
        Kind::Choice(options) => Filling::choice(options.first().expect("an option")),
        Kind::Count => Filling::count(count),
        Kind::Time => Filling::time(0),
        _ => Filling::name("x", Of::Other, None).expect("a name"),
    }
}

fn has_name_or_mark(way: &str) -> bool {
    !["=unnamed", "=first", "=last", "=both", "=several"]
        .iter()
        .any(|without| way.ends_with(without))
}

/// All ways to say this sentence, each with what it was given.
fn said(lang: Language, entry: &Entry<'_>) -> Vec<(String, String)> {
    let wants = entry.wants();
    let mut rows: Vec<(String, Vec<Option<Filling>>)> = vec![(String::new(), Vec::new())];
    let mut has_name = false;
    for want in &wants {
        let ways: Vec<(String, Filling)> = match ways(lang, entry.key(), want.name) {
            Some(ways) => {
                has_name = true;
                let ways = ways.into_iter();
                ways.map(|(way, value)| (format!(" ${}={way}", want.name), value))
                    .collect()
            }
            None if want.kind == Kind::Count => [1, 2]
                .map(|n| (format!(" ${}={n}", want.name), other(&want.kind, n)))
                .into(),
            None => vec![(String::new(), other(&want.kind, 1))],
        };
        rows = (rows.iter())
            .flat_map(|(label, values)| {
                ways.iter().map(move |(way, value)| {
                    let mut values = values.clone();
                    values.push(Some(value.clone()));
                    (format!("{label}{way}"), values)
                })
            })
            .collect();
    }
    if !has_name {
        return Vec::new();
    }
    let only_named = ONLY_WITH_A_NAME.contains(&entry.key());
    let message = entry.message(lang).expect("the words");
    (rows.into_iter())
        .filter(|(label, _)| !only_named || label.split_whitespace().all(has_name_or_mark))
        .map(|(label, values)| {
            let said = message.say(&values).expect("a sentence");
            assert_eq!(said.says.language, lang, "{}", entry.key());
            (label, text(&said.says))
        })
        .collect()
}

/// The recorded files say how each sentence reads with a name and without one. No form of a neutral word is wrong where it stands.
#[test]
fn every_sentence_reads_right_without_a_name() {
    let mut different = Vec::new();
    let mut mistakes = Vec::new();
    for lang in Language::ALL {
        let mut page = String::new();
        let mut count = 0;
        for entry in TABLE.entries() {
            let said = said(lang, &entry);
            if said.is_empty() {
                continue;
            }
            writeln!(page, "\n{}", entry.key()).expect("a string takes it");
            for (label, line) in said {
                count += 1;
                writeln!(page, "  {} → {line}", label.trim()).expect("a string takes it");
                if let Some(wrong) = forms::mistake(lang, &line) {
                    mistakes.push(format!(
                        "{lang:?} {}{label}: {wrong} in “{line}”",
                        entry.key()
                    ));
                }
            }
        }
        assert!(count > 200, "only {count} sentences");
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/every");
        let file = dir.join(format!("{}.txt", lang.tag()));
        if std::env::var_os("UPDATE").is_some() {
            fs::create_dir_all(&dir).expect("a folder");
            fs::write(&file, &page).expect("a file");
        }
        if fs::read_to_string(&file).ok().as_deref() != Some(&page) {
            different.push(file);
        }
    }
    assert!(mistakes.is_empty(), "{}", mistakes.join("\n"));
    assert!(
        different.is_empty(),
        "review the words and update: {different:?}"
    );
}

/// `mistake` finds a neutral word in a form that is wrong where it stands, and lets a right one pass.
#[test]
fn a_wrong_form_is_found() {
    for (lang, line) in [
        (Language::German, "von ein Fonso"),
        (Language::German, "Hilfsagent von ein Fonso"),
        (Language::German, "Gilt auf ein Computer noch nicht"),
        (Language::German, "Für ein Fonso, ein Fonso und ein Fonso"),
        (
            Language::German,
            "was „Unbenannter Dienst“ auf studio erlaubt",
        ),
        (Language::Turkish, "bir Fonso adlı Fonsonun cevabı"),
        (
            Language::Turkish,
            "bir bilgisayar bilgisayarında geri alındı",
        ),
        (
            Language::Turkish,
            "studio bilgisayarındaki Adsız hizmet hizmetinin izinleri",
        ),
        (Language::French, "Un des agents auxiliaires de un Fonso"),
        (
            Language::Spanish,
            "Permisos de «Servicio sin nombre» en studio",
        ),
        (Language::SimplifiedChinese, "由 一个 Fonso 回答"),
        (Language::SimplifiedChinese, "一个Fonso 的回答"),
        (Language::English, "a Fonso’s answer"),
    ] {
        assert!(forms::mistake(lang, line).is_some(), "{line}");
    }
    for (lang, line) in [
        (Language::German, "Antwort von einem Fonso auf dem Computer"),
        (Language::Turkish, "Cedar adlı Fonsonun cevabı"),
        (Language::SimplifiedChinese, "由一个 Fonso 回答"),
        (Language::English, "by a Fonso"),
    ] {
        assert_eq!(forms::mistake(lang, line), None);
    }
}
