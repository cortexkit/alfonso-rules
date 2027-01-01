use sentences::Language;

use crate::{name, names};

/// The 249 officially assigned codes of ISO 3166-1, and `XK`.
const COUNT: usize = 250;

#[test]
fn every_language_has_the_same_codes_in_order() {
    let codes = |language| names(language).iter().map(|(code, _)| *code);
    for language in Language::ALL {
        assert_eq!(codes(language).count(), COUNT, "{language:?}");
        assert!(
            codes(language).is_sorted_by(|a, b| a < b),
            "{language:?} isn't sorted, or has a code twice"
        );
        assert!(codes(language).eq(codes(Language::English)), "{language:?}");
    }
    for code in codes(Language::English) {
        assert!(
            code.len() == 2 && code.bytes().all(|one| one.is_ascii_uppercase()),
            "{code:?}"
        );
    }
}

#[test]
fn every_code_has_a_name_in_either_letter_case() {
    for language in Language::ALL {
        for (code, said) in names(language) {
            assert!(!said.is_empty(), "{language:?}: {code} has an empty name");
            assert_eq!(said.trim(), *said, "{language:?}: {code}");
            assert_eq!(name(code, language), Some(*said));
            let small = code.to_lowercase();
            assert_eq!(name(&small, language), Some(*said));
            let mixed = format!("{}{}", &small[..1], &code[1..]);
            assert_eq!(name(&mixed, language), Some(*said));
        }
    }
}

#[test]
fn only_the_known_codes_have_a_name() {
    let letters = || ('A'..='Z').chain('0'..='9');
    for language in Language::ALL {
        let all = letters().flat_map(|a| letters().map(move |b| format!("{a}{b}")));
        let known = all.filter(|code| name(code, language).is_some());
        assert_eq!(known.count(), COUNT, "{language:?}");
    }
}

/// Written down by hand, and not taken from the files.
#[test]
fn well_known_countries() {
    let codes = ["US", "DE", "TR", "CN", "GB", "BR"];
    for (language, expected) in [
        (
            Language::English,
            [
                "United States",
                "Germany",
                "Türkiye",
                "China",
                "United Kingdom",
                "Brazil",
            ],
        ),
        (
            Language::Turkish,
            [
                "Amerika Birleşik Devletleri",
                "Almanya",
                "Türkiye",
                "Çin",
                "Birleşik Krallık",
                "Brezilya",
            ],
        ),
        (
            Language::Spanish,
            [
                "Estados Unidos",
                "Alemania",
                "Turquía",
                "China",
                "Reino Unido",
                "Brasil",
            ],
        ),
        (
            Language::German,
            [
                "Vereinigte Staaten",
                "Deutschland",
                "Türkei",
                "China",
                "Vereinigtes Königreich",
                "Brasilien",
            ],
        ),
        (
            Language::French,
            [
                "États-Unis",
                "Allemagne",
                "Turquie",
                "Chine",
                "Royaume-Uni",
                "Brésil",
            ],
        ),
        (
            Language::SimplifiedChinese,
            ["美国", "德国", "土耳其", "中国", "英国", "巴西"],
        ),
    ] {
        assert_eq!(
            codes.map(|code| name(code, language)),
            expected.map(Some),
            "{language:?}"
        );
    }
    assert_eq!(name("XK", Language::English), Some("Kosovo"));
}

#[test]
fn the_plain_names_and_not_the_short_or_variant_forms() {
    assert_eq!(
        name("HK", Language::English),
        Some("Hong Kong SAR China"),
        "the short form is “Hong Kong”"
    );
    assert_eq!(
        name("CZ", Language::English),
        Some("Czechia"),
        "the variant is “Czech Republic”"
    );
}

#[test]
fn anything_else_has_no_name() {
    for code in [
        // Names of CLDR for what isn't a country, and codes that are reserved or not used any more.
        "AC", "EU", "UN", "XA", "ZZ", "UK", "AN", "SU", "AA",
        // Not two letters. `ı` and `é` are two bytes each.
        "", "D", "DEU", "276", "D ", " DE", "DE ", "D\0", "49", "ı", "é", "ＤＥ", "🇩🇪",
    ] {
        for language in Language::ALL {
            assert_eq!(name(code, language), None, "{code:?}");
        }
    }
}
