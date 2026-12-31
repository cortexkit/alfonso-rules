//! What a table says that was made a moment ago.

use std::fs;

use sentences::{Filling, Kind, Language, Of, Piece, TimeForm, Wanted, text};
use sentences_build::{Built, Folder, Listed, Phrase, Place, Schema, Sources, build};

/// A table from these files, with a list of values for the only sentence, `sample`.
fn made(name: &str, files: &[(&str, &str)], values: Vec<Wanted<String>>) -> Built {
    // The tests run at the same time, and two of them can have a list of the same name.
    static TURN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let turn = TURN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "sentences-build-{}-{turn}-{name}",
        std::process::id()
    ));
    fs::create_dir_all(&path).unwrap();
    for (language, words) in files {
        fs::write(path.join(format!("{language}.ftl")), words).unwrap();
    }
    let listed = Listed {
        id: "sample".to_owned(),
        values,
        note: 41,
        is_retired: false,
        at: Place {
            file: "list".into(),
            line: 1,
        },
    };
    let built = build(&Sources {
        terms: Vec::new(),
        folders: vec![Folder {
            path: path.clone(),
            name: "words".to_owned(),
            schema: Schema::Listed(vec![listed]),
        }],
        names: Vec::new(),
    });
    fs::remove_dir_all(path).unwrap();
    built.unwrap_or_else(|problems| panic!("{problems:#?}"))
}

fn wanted(name: &str, kind: Kind<String>, is_optional: bool) -> Wanted<String> {
    Wanted {
        name: name.to_owned(),
        kind,
        is_optional,
    }
}

fn says(built: &Built, language: Language, values: &[Option<Filling>]) -> Option<String> {
    let entry = built.table().find("words/sample").unwrap();
    assert_eq!(entry.note(), 41);
    let said = entry.message(language).unwrap().say(values)?;
    Some(text(&said.says))
}

#[test]
fn an_exact_number_wins_over_a_plural_word_and_each_language_has_its_own() {
    let english = "sample = { $n ->\n    [one] one\n    [1] exactly one\n    [0] none\n   *[other] { $n }\n}\n";
    let french =
        "sample = { $n ->\n    [one] une ({ $n })\n    [many] beaucoup\n   *[other] { $n }\n}\n";
    let built = made(
        "plural",
        &[("en", english), ("fr", french)],
        vec![wanted("n", Kind::Count, false)],
    );
    for (count, in_english, in_french) in [
        (0, "none", "une (0)"),
        (1, "exactly one", "une (1)"),
        (2, "2", "2"),
        (1_000_000, "1000000", "beaucoup"),
    ] {
        let values = [Some(Filling::count(count))];
        assert_eq!(
            says(&built, Language::English, &values).unwrap(),
            in_english
        );
        assert_eq!(says(&built, Language::French, &values).unwrap(), in_french);
        assert_eq!(says(&built, Language::German, &values).unwrap(), in_english);
    }
}

/// Fluent has no dot in the name of a form, so a file writes `[events_edit]` for the word `events.edit`.
#[test]
fn a_word_with_a_dot_has_its_form_with_an_underscore() {
    let words = "sample = { $change ->\n    [events_edit] Edit an event\n    [notes_edit] Edit a note\n   *[other] Change something\n}\n";
    let change = |options: [&str; 2]| {
        let options = options.map(str::to_owned).to_vec();
        vec![wanted("change", Kind::Choice(options), false)]
    };
    let built = made(
        "dots",
        &[("en", words)],
        change(["events.edit", "notes.edit"]),
    );
    for (word, expected) in [
        ("events.edit", "Edit an event"),
        ("notes.edit", "Edit a note"),
        ("events_edit", "Change something"),
    ] {
        let said = says(&built, Language::English, &[Some(Filling::choice(word))]);
        assert_eq!(said.as_deref(), Some(expected), "{word}");
    }
}

#[test]
fn a_sentence_never_has_a_hole() {
    let english = "sample = { $n ->\n    [missing] { $who } is here.\n   *[other] { $who } is here { $n } times.\n}\n";
    let values = vec![
        wanted("n", Kind::Count, true),
        wanted("who", Kind::Name, false),
    ];
    let built = made("hole", &[("en", english)], values);
    let who = Filling::name("Lark", Of::Other, None);
    let count = Some(Filling::count(3));
    let says = |values: &[_]| says(&built, Language::English, values);
    assert_eq!(says(&[None, who.clone()]).unwrap(), "Lark is here.");
    assert_eq!(
        says(&[count.clone(), who]).unwrap(),
        "Lark is here 3 times."
    );
    assert_eq!(says(&[count.clone(), None]), None);
    assert_eq!(says(&[count]), None);
    assert_eq!(says(&[None, Some(Filling::choice("Lark"))]), None);
}

#[test]
fn a_french_clock_has_no_space_before_its_colon() {
    let english =
        "sample = { $hour }:{ $minute }:{ $second }\n    .help = See https://example.com.\n";
    let french =
        "sample = { $hour }:{ $minute }:{ $second }\n    .help = Voir https://example.com.\n";
    let built = made(
        "clock",
        &[("en", english), ("fr", french)],
        ["hour", "minute", "second"]
            .map(|name| wanted(name, Kind::Name, false))
            .into(),
    );
    let values = ["14", "06", "05"].map(|digits| Filling::name(digits, Of::Other, None));
    assert_eq!(says(&built, Language::French, &values).unwrap(), "14:06:05");
}

#[test]
fn a_translation_counts_only_as_a_whole() {
    let english = "sample = Two keys\n    .short = Keys\n    .help = Remove one.\n";
    let german = "sample = Zwei Schlüssel\n    .short = Schlüssel\n";
    let spanish = "sample = Dos claves\n    .short = Claves\n    .help = Quita una.\n";
    let built = made(
        "whole",
        &[("en", english), ("de", german), ("es", spanish)],
        Vec::new(),
    );
    let entry = built.table().find("words/sample").unwrap();
    assert!(!entry.has(Language::German) && entry.has(Language::Spanish));
    for (language, expected, help) in [
        (Language::German, Language::English, "Remove one."),
        (Language::Spanish, Language::Spanish, "Quita una."),
    ] {
        let said = entry.message(language).unwrap().say(&[]).unwrap();
        let help_said = said.help.unwrap();
        assert_eq!(
            (said.says.language, help_said.language),
            (expected, expected)
        );
        assert_eq!(text(&help_said), help);
    }
}

#[test]
fn a_neutral_word_is_large_only_at_the_beginning() {
    let english = "sample = { $c } sleeps. { $c } sleeps, and { $c } too.\n";
    let built = made(
        "start",
        &[("en", english)],
        vec![wanted("c", Kind::Thing(Of::Computer), false)],
    );
    let unnamed = [Some(Filling::unnamed("a computer", "A computer"))];
    assert_eq!(
        says(&built, Language::English, &unnamed).unwrap(),
        "A computer sleeps. A computer sleeps, and a computer too."
    );
}

/// A list says who is in it in the form for something without a name, too, because "ein Computer" doesn't fit behind "auf".
#[test]
fn a_list_with_a_neutral_word_takes_the_form_without_a_name() {
    let english = "sample = { $c ->\n    [unnamed] { $c }: off.\n   *[other] Off on { $c }.\n}\n";
    let built = made(
        "list",
        &[("en", english)],
        vec![wanted("c", Kind::Any, false)],
    );
    let name = |name| Filling::name(name, Of::Computer, None).unwrap();
    let unnamed = || Filling::unnamed("a computer", "A computer");
    for (names, is_unnamed, expected) in [
        (
            vec![name("studio"), name("loft")],
            false,
            "Off on studio and loft.",
        ),
        (
            vec![unnamed(), name("loft")],
            true,
            "A computer and loft: off.",
        ),
        (
            vec![name("studio"), unnamed()],
            true,
            "studio and a computer: off.",
        ),
        (
            vec![unnamed(), unnamed()],
            true,
            "A computer and a computer: off.",
        ),
    ] {
        let list = Filling::named_list(Language::English, names, 0).unwrap();
        assert_eq!(list.is_unnamed(), is_unnamed);
        assert_eq!(
            says(&built, Language::English, &[Some(list)]).unwrap(),
            expected
        );
    }
}

/// What stands in the place of a value can end in a Chinese sign or in a Latin letter, and the words beside it can't know which.
#[test]
fn chinese_sets_the_space_beside_the_apps_own_words_and_changes_nothing_in_a_name() {
    let chinese = Language::SimplifiedChinese;
    let say = |name: &str, words: &str, value: Filling| {
        let built = made(
            name,
            &[("en", "sample = { $who }\n"), ("zh-Hans", words)],
            vec![wanted("who", Kind::Any, false)],
        );
        says(&built, chinese, &[Some(value)]).unwrap()
    };
    let apart = "sample = 请在 { $who } 中查看\n";
    let close = "sample = 请在{ $who }中查看\n";
    let own = |words: &str| Filling::unnamed(words, words);
    for words in [apart, close] {
        assert_eq!(say("own", words, own("一个项目")), "请在一个项目中查看");
        assert_eq!(
            say("own", words, own("这部 iPhone")),
            "请在这部 iPhone 中查看"
        );
    }

    let name = |name| Filling::name(name, Of::Other, None).unwrap();
    let cut = |first| Filling::named_list(chinese, vec![name(first)], 1).unwrap();
    assert_eq!(
        say("cut", apart, cut("a.txt")),
        "请在 a.txt 以及另外 1 个中查看"
    );
    assert_eq!(
        say("cut", apart, cut("书房")),
        "请在书房以及另外 1 个中查看"
    );

    // A name keeps each of its own characters, however they stand.
    assert_eq!(say("name", apart, name("书 房B 中")), "请在书 房B 中中查看");
    assert_eq!(say("name", apart, name("B书房2")), "请在 B书房2 中查看");

    // A date has no spaces, also where a part of it comes as words.
    let date = "sample = 2027年{ $who }2日\n";
    assert_eq!(say("date", date, own("1月")), "2027年1月2日");
    // And no other language is touched.
    let built = made(
        "other",
        &[("en", "sample = in { $who } 中\n")],
        vec![wanted("who", Kind::Any, false)],
    );
    let said = says(&built, Language::English, &[Some(own("一个项目"))]);
    assert_eq!(said.unwrap(), "in 一个项目 中");
}

#[test]
fn fluents_own_signs_in_a_value_are_only_letters() {
    let english = "sample = “{ $said }” by { $who }.\n";
    let values = vec![
        wanted("said", Kind::Quote, false),
        wanted("who", Kind::Name, false),
    ];
    let built = made("signs", &[("en", english)], values);
    let nasty = "{ $who } { -vault } *[other] }";
    let values = [
        Filling::quote(Language::English, nasty, None),
        Filling::name(nasty, Of::Other, None),
    ];
    assert_eq!(
        says(&built, Language::English, &values).unwrap(),
        format!("“{nasty}” by {nasty}.")
    );
}

#[test]
fn a_moment_is_shown_in_the_form_that_the_sentence_wants() {
    let english = "sample = { $at }, { DAY($at) }, { LEFT($at) }\n";
    let built = made(
        "time",
        &[("en", english)],
        vec![wanted("at", Kind::Time, false)],
    );
    let entry = built.table().find("words/sample").unwrap();
    let said = entry
        .message(Language::English)
        .unwrap()
        .say(&[Some(Filling::time(7))])
        .unwrap();
    let time = |form| Piece::Time { at: 7, form };
    let comma = || Piece::Words(", ".to_owned());
    assert_eq!(
        said.says.pieces,
        [
            time(TimeForm::Moment),
            comma(),
            time(TimeForm::Day),
            comma(),
            time(TimeForm::Left)
        ]
    );
}

#[test]
fn the_table_gives_back_what_the_list_says() {
    let values = vec![
        wanted("a", Kind::Thing(Of::Model), false),
        wanted(
            "b",
            Kind::Choice(vec!["x".to_owned(), "long-one".to_owned()]),
            true,
        ),
        wanted("c", Kind::Money, true),
    ];
    let built = made("list", &[("en", "sample = Hello.\n")], values.clone());
    let wants = built.table().find("words/sample").unwrap().wants();
    let expected: Vec<Wanted<&str>> = vec![
        Wanted {
            name: "a",
            kind: Kind::Thing(Of::Model),
            is_optional: false,
        },
        Wanted {
            name: "b",
            kind: Kind::Choice(vec!["x", "long-one"]),
            is_optional: true,
        },
        Wanted {
            name: "c",
            kind: Kind::Money,
            is_optional: true,
        },
    ];
    assert_eq!(wants, expected);
}

/// A name is said although its description isn't translated yet, and the description has its own key.
#[test]
fn a_name_can_have_a_description_that_a_translation_lacks() {
    let path = std::env::temp_dir().join(format!("sentences-build-{}-names", std::process::id()));
    fs::create_dir_all(&path).unwrap();
    let write = |language: &str, words: &str| {
        fs::write(path.join(format!("{language}.ftl")), words).unwrap();
    };
    write("en", "sample = Name\n    .description = What it does.\n");
    write("de", "sample = Name auf Deutsch\n");
    write("tr", "sample = Ad\n    .description = Ne yaptığı.\n");
    let sources = Sources {
        terms: Vec::new(),
        folders: vec![Folder {
            path: path.clone(),
            name: "words".to_owned(),
            schema: Schema::Described(vec![Listed {
                id: "sample".to_owned(),
                values: Vec::new(),
                note: 0,
                is_retired: false,
                at: Place {
                    file: "list".into(),
                    line: 1,
                },
            }]),
        }],
        names: Vec::new(),
    };
    let built = build(&sources).unwrap();
    let says = |key: &str, language| {
        let entry = built.table().find(key)?;
        let said = entry.has(language).then(|| entry.message(language))??;
        Some(text(&said.say(&[])?.says))
    };
    assert_eq!(
        says("words/sample", Language::German).as_deref(),
        Some("Name auf Deutsch")
    );
    assert_eq!(
        says("words/sample.description", Language::English).as_deref(),
        Some("What it does.")
    );
    assert_eq!(
        says("words/sample.description", Language::Turkish).as_deref(),
        Some("Ne yaptığı.")
    );
    assert_eq!(says("words/sample.description", Language::German), None);

    write("en", "sample = Name\n");
    let problems = build(&sources).unwrap_err();
    fs::remove_dir_all(&path).unwrap();
    let says: Vec<&str> = problems.iter().map(|one| one.says.as_str()).collect();
    assert_eq!(says, ["the English `sample` has no `.description`"]);
}

/// Exactly as many characters as a window of the system has room for, in the longest branch and without the value.
#[test]
fn a_phrase_for_a_window_of_the_system_has_a_form_that_stands_alone() {
    let path = std::env::temp_dir().join(format!("sentences-build-{}-alone", std::process::id()));
    fs::create_dir_all(&path).unwrap();
    let room = "é".repeat(119);
    let words = format!(
        "sample = {room} {{ $n }}\n    .alone = {{ $n ->\n        [1] One?\n       *[other] {{ $n }}{room}?\n    }}\n"
    );
    fs::write(path.join("en.ftl"), words).unwrap();
    let phrase = Phrase {
        listed: Listed {
            id: "sample".to_owned(),
            values: vec![wanted("n", Kind::Count, false)],
            note: 0,
            is_retired: false,
            at: Place {
                file: "list".into(),
                line: 1,
            },
        },
        usage: "system_reason".to_owned(),
        step: None,
        derived: Vec::new(),
    };
    let built = build(&Sources {
        terms: Vec::new(),
        folders: vec![Folder {
            path: path.clone(),
            name: "words".to_owned(),
            schema: Schema::WithPhrases {
                causes: Vec::new(),
                phrases: vec![phrase],
            },
        }],
        names: Vec::new(),
    });
    fs::remove_dir_all(path).unwrap();
    let built = built.unwrap_or_else(|problems| panic!("{problems:#?}"));
    let entry = built.table().find("words/sample").unwrap();
    let message = entry.message(Language::English).unwrap();
    for (count, alone) in [(1, "One?".to_owned()), (5, format!("5{room}?"))] {
        let values = [Some(Filling::count(count))];
        let read = |form: Option<(sentences::Sentence, Vec<bool>)>| {
            let (sentence, shows) = form.unwrap();
            assert_eq!(shows, [true]);
            text(&sentence)
        };
        assert_eq!(read(message.primary(&values)), format!("{room} {count}"));
        assert_eq!(read(message.alone(&values)), alone);
    }
    assert_eq!(message.alone(&[None]), None);
}

/// The page for translators shows what a file may have. Every example on it is right, or somebody would copy a mistake.
#[test]
fn the_examples_for_translators_are_right() {
    let page = include_str!("../../../../docs/words.md");
    let (mut terms, mut sentences) = (String::new(), String::new());
    let blocks = page.split("```\n").skip(1).step_by(2);
    let mut count = 0;
    for block in blocks.filter(|block| block.contains(" = ")) {
        count += 1;
        for entry in block.split("\n\n") {
            let file = if entry.starts_with('-') {
                &mut terms
            } else {
                &mut sentences
            };
            file.push_str(entry);
            file.push('\n');
        }
    }
    assert!(count >= 9, "only {count} examples were found");
    let path = std::env::temp_dir().join(format!("sentences-build-{}-docs", std::process::id()));
    for (folder, words) in [("terms", terms), ("page", sentences)] {
        fs::create_dir_all(path.join(folder)).unwrap();
        fs::write(path.join(folder).join("en.ftl"), words).unwrap();
    }
    let built = build(&Sources {
        terms: vec![path.join("terms")],
        folders: vec![Folder {
            path: path.join("page"),
            name: "page".to_owned(),
            schema: Schema::FromEnglish,
        }],
        names: Vec::new(),
    });
    fs::remove_dir_all(path).unwrap();
    if let Err(problems) = built {
        panic!("{problems:#?}");
    }
}
