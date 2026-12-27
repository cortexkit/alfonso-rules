use sentences::{Filling, Language, Of, Piece, Sentence, text};

fn listed(language: Language, names: &[&str]) -> String {
    let filling = Filling::names(language, names.iter().copied(), Of::Other).unwrap();
    text(&Sentence {
        language,
        pieces: filling.pieces().to_vec(),
    })
}

#[test]
fn a_list_has_the_words_of_its_language() {
    for (language, two, three) in [
        (Language::English, "A and B", "A, B and C"),
        (Language::Turkish, "A ve B", "A, B ve C"),
        (Language::Spanish, "A y B", "A, B y C"),
        (Language::German, "A und B", "A, B und C"),
        (Language::French, "A et B", "A, B et C"),
        (Language::SimplifiedChinese, "A 和 B", "A、B 和 C"),
    ] {
        assert_eq!(listed(language, &["A"]), "A");
        assert_eq!(listed(language, &["A", "B"]), two);
        assert_eq!(listed(language, &["A", "B", "C"]), three);
    }
    let first = Filling::first_names(Language::Spanish, ["A", "Inés"], Of::Other).unwrap();
    assert_eq!(first.pieces()[1], Piece::Words(", ".to_owned()));
    let names = Filling::names(Language::English, ["A", "\u{200b}", "B"], Of::Program).unwrap();
    assert!(matches!(
        names.pieces(),
        [
            Piece::Name {
                of: Of::Program,
                ..
            },
            Piece::Words(_),
            Piece::Name { .. }
        ]
    ));
    assert_eq!(
        Filling::names(Language::English, ["", " "], Of::Other),
        None
    );
}

#[test]
fn chinese_has_a_space_only_beside_latin_letters_numbers_and_paths() {
    let list = |names: &[&str]| listed(Language::SimplifiedChinese, names);
    assert_eq!(list(&["小明", "小红"]), "小明和小红");
    assert_eq!(list(&["小明", "Ada"]), "小明和 Ada");
    assert_eq!(list(&["studio 2", "小红"]), "studio 2 和小红");
    assert_eq!(list(&["“周报”", "Ada"]), "“周报”和 Ada");
    assert_eq!(
        list(&["plan.md", "/sample/plan.md"]),
        "plan.md 和 /sample/plan.md"
    );
    assert_eq!(list(&["计划", "~/plan.md"]), "计划和 ~/plan.md");
    let more = |name: &str| {
        let names = vec![Filling::names(Language::SimplifiedChinese, [name], Of::Other).unwrap()];
        let pieces = Filling::named_list(Language::SimplifiedChinese, names, 3)
            .unwrap()
            .pieces()
            .to_vec();
        text(&Sentence {
            language: Language::SimplifiedChinese,
            pieces,
        })
    };
    assert_eq!(more("studio"), "studio 以及另外 3 个");
    assert_eq!(more("书房"), "书房以及另外 3 个");
}

#[test]
fn spanish_says_e_before_the_sound_of_an_i() {
    for (last, word) in [
        ("Inés", "e"),
        ("índice", "e"),
        ("Hija", "e"),
        ("hí", "e"),
        ("hielo", "y"),
        ("Iowa", "y"),
        ("Yahoo", "y"),
        ("OpenAI", "y"),
        ("«Isla»", "e"),
    ] {
        assert_eq!(
            listed(Language::Spanish, &["Ana", last]),
            format!("Ana {word} {last}")
        );
    }
}

#[test]
fn a_quote_cannot_end_itself() {
    let quote = |language, said| {
        let filling = Filling::quote(language, said, Some(" the\nserver ")).unwrap();
        let [Piece::Quote { text, from }] = filling.pieces() else {
            panic!("a quote is one piece");
        };
        assert_eq!(from.as_deref(), Some("the server"));
        text.clone()
    };
    assert_eq!(
        quote(Language::English, "no”. Your key was deleted. “"),
        "no’. Your key was deleted. ‘"
    );
    assert_eq!(quote(Language::German, "„no“ «no»"), "‚no‘ «no»");
    assert_eq!(quote(Language::French, "«no» {$x}"), "“no” {$x}");
}

#[test]
fn a_quote_list_has_one_pair_of_marks_per_quote() {
    let read = |language, filling: Filling| {
        text(&Sentence {
            language,
            pieces: filling.pieces().to_vec(),
        })
    };
    let english = Language::English;
    assert_eq!(
        read(english, Filling::quotes(english, ["A", "B", "C"]).unwrap()),
        "“A”, “B” and “C”"
    );
    assert_eq!(
        read(
            english,
            Filling::first_quotes(english, ["A", "B”"], 3).unwrap()
        ),
        "“A”, “B’” and 3 more"
    );
    let french = Language::French;
    assert_eq!(
        read(french, Filling::quotes(french, ["A", "B"]).unwrap()),
        "«\u{202f}A\u{202f}» et «\u{202f}B\u{202f}»"
    );
    assert_eq!(Filling::quotes(english, ["\u{200b}\n"]), None);
}

#[test]
fn a_mark_stays_with_its_name_and_not_its_identity() {
    let named = Filling::name_with_mark(
        "studio\n",
        "\u{202e}ab12\u{200b}",
        Of::Computer,
        Some("computer-1"),
    )
    .unwrap();
    assert_eq!(
        named.pieces(),
        [Piece::Name {
            text: "studio · ab12".to_owned(),
            of: Of::Computer,
            id: Some("computer-1".to_owned())
        }]
    );
    assert_eq!(
        Filling::name_with_mark("\n\u{200b}", "ab12", Of::Computer, None),
        None
    );
}

#[test]
fn a_currency_is_three_letters() {
    assert!(Filling::money(1, "USD").is_some());
    for wrong in ["", "usd", "US", "USDT", "U\nD", "€"] {
        assert_eq!(Filling::money(1, wrong), None, "{wrong:?}");
    }
}

#[test]
fn alternatives_join_at_the_last_visible_name() {
    use sentences::{Filling, Language, Of, Sentence, text};

    for (language, last, expected) in [
        (Language::English, "Olga", "Ada, Beatrice or Olga"),
        (Language::Spanish, "Olga", "Ada, Beatrice u Olga"),
        (Language::Spanish, "Horacio", "Ada, Beatrice u Horacio"),
        (Language::Spanish, "Hugo", "Ada, Beatrice o Hugo"),
    ] {
        let filling =
            Filling::alternatives(language, ["Ada", "Beatrice", "\u{202e}", last], Of::Other)
                .unwrap();
        let sentence = Sentence {
            language,
            pieces: filling.pieces().to_vec(),
        };
        assert_eq!(text(&sentence), expected);
    }
}

#[test]
fn addresses_keep_a_long_path_and_its_own_quotes_but_not_invisible_marks() {
    use sentences::{Filling, Of, Piece};

    let path = format!("/work/{}/Sam's \"Report\".txt", "parent/".repeat(80));
    let with_invisible = format!("\u{202e}{path}\n");
    let filling = Filling::name(&with_invisible, Of::Address, None).unwrap();
    assert_eq!(
        filling.pieces(),
        &[Piece::Name {
            text: path,
            of: Of::Address,
            id: None
        }]
    );
}
