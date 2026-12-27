//! `tests/refused` has a small folder for each thing that stops a build, and beside its files `refused.txt` with the messages.

use std::fs;

use sentences::{Kind, Of, Wanted};
use sentences_build::{Derived, Folder, Listed, Name, Phrase, Place, Schema, Sources, build};

use crate::{folder, same_as_file};

fn listed() -> Vec<Listed> {
    let value = |name: &str, kind, is_optional| Wanted {
        name: name.to_owned(),
        kind,
        is_optional,
    };
    vec![Listed {
        id: "sample".to_owned(),
        values: vec![
            value("provider", Kind::Thing(Of::Provider), false),
            value("computer", Kind::Thing(Of::Computer), false),
            value("total", Kind::Count, false),
            value("count", Kind::Count, true),
            value(
                "reason",
                Kind::Choice(vec!["ended".to_owned(), "revoked".to_owned()]),
                false,
            ),
            value("said", Kind::Quote, true),
            value("at", Kind::Time, false),
            value("place", Kind::Place, false),
        ],
        note: 0,
        is_retired: false,
        at: Place {
            file: "the list".into(),
            line: 5,
        },
    }]
}

#[test]
fn each_broken_file_is_refused_with_its_line() {
    let mut wrong = Vec::new();
    let mut count = 0;
    for case in fs::read_dir(folder("refused")).unwrap() {
        let path = case.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap().to_owned();
        let schema = if name.starts_with("page-") {
            Schema::FromEnglish
        } else if let Some((case, usage)) = (name.strip_prefix("phrase-"))
            .map(|case| (case, "sentence"))
            .or_else(|| Some((name.strip_prefix("system-reason-")?, "system_reason")))
        {
            let mut entry = listed().remove(0);
            let field = match case.strip_prefix("alone-").unwrap_or(case) {
                "omits-fact" => "provider",
                "incomplete-choice" => "reason",
                "hides-count" | "too-long" => "total",
                "another-time-form" => "at",
                "forgets-the-computer" => "place",
                "with-another-value" => "count",
                _ => "",
            };
            entry.values.retain(|one| one.name == field);
            Schema::WithPhrases {
                causes: vec![],
                phrases: vec![Phrase {
                    listed: entry,
                    usage: usage.to_owned(),
                    derived: vec![Derived {
                        name: "place".to_owned(),
                        by: None,
                    }],
                    step: (case == "offers-a-step").then(|| Place {
                        file: path.join("steps.json"),
                        line: 1,
                    }),
                }],
            }
        } else {
            Schema::Listed(listed())
        };
        let sources = Sources {
            terms: vec![folder("terms"), path.join("terms")],
            folders: vec![Folder {
                path: path.clone(),
                name: "words".to_owned(),
                schema,
            }],
            names: Vec::new(),
        };
        let Err(problems) = build(&sources) else {
            wrong.push(format!("{name} isn't refused"));
            continue;
        };
        let start = format!("{}/", path.display());
        let said: String = problems
            .iter()
            .map(|problem| format!("{problem}\n").replace(&start, ""))
            .collect();
        if !same_as_file(&path.join("refused.txt"), &said) {
            wrong.push(format!("{name}:\n{said}"));
        }
        count += 1;
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(count > 40);
}

#[test]
fn a_folder_without_english_and_a_name_without_a_term_are_refused() {
    let sources = Sources {
        terms: vec![folder("terms")],
        folders: vec![Folder {
            path: "nowhere".into(),
            name: "words".to_owned(),
            schema: Schema::FromEnglish,
        }],
        names: vec![Name {
            key: "part/vault".to_owned(),
            term: "vualt".to_owned(),
            at: Place {
                file: "names.json".into(),
                line: 3,
            },
        }],
    };
    let said: Vec<String> = build(&sources)
        .unwrap_err()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        said,
        [
            "names.json:3: there is no English term `-vualt`",
            "nowhere/en.ftl: can’t be read"
        ]
    );
}
