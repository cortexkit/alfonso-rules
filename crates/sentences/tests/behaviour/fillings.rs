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
        (Language::SimplifiedChinese, "A和B", "A、B和C"),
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
fn a_currency_is_three_letters() {
    assert!(Filling::money(1, "USD").is_some());
    for wrong in ["", "usd", "US", "USDT", "U\nD", "€"] {
        assert_eq!(Filling::money(1, wrong), None, "{wrong:?}");
    }
}
