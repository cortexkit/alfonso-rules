use sentences::{Language, Plural};

#[test]
fn a_device_gets_the_first_of_its_languages_that_the_apps_speak() {
    let choose = |tags: &[&str]| Language::choose(tags.iter().copied()).tag();
    for (tag, language) in [
        ("en-GB", "en"),
        ("tr", "tr"),
        ("TR_tr.UTF-8", "tr"),
        ("es-419", "es"),
        ("de-AT", "de"),
        ("de_DE@euro", "de"),
        ("fr-CA", "fr"),
        ("zh", "zh-Hans"),
        ("zh-CN", "zh-Hans"),
        ("zh-SG", "zh-Hans"),
        ("zh-Hans-CN", "zh-Hans"),
        ("zh-Hans-HK", "zh-Hans"),
        ("zh_CN.GB18030", "zh-Hans"),
        ("zh-cmn-Hans-CN", "zh-Hans"),
        ("zh-TW", "en"),
        ("zh-HK", "en"),
        ("zh-MO", "en"),
        ("zh-Hant", "en"),
        ("zh-Hant-CN", "en"),
        // Behind the "u" stands a kind of digits, not a script.
        ("zh-TW-u-nu-hans", "en"),
        ("yue-Hans", "en"),
        ("nl", "en"),
        ("den", "en"),
        ("C", "en"),
        ("", "en"),
    ] {
        assert_eq!(choose(&[tag]), language, "{tag}");
    }
    assert_eq!(choose(&["nl-NL", "de-DE", "fr-FR"]), "de");
    assert_eq!(choose(&["zh-HK", "zh-CN"]), "zh-Hans");
    assert_eq!(choose(&[]), "en");
    for language in Language::ALL {
        assert_eq!(Language::from_tag(language.tag()), Some(language));
    }
}

/// The numbers are the samples that Unicode's CLDR gives for each form.
#[test]
fn each_language_counts_as_unicode_says() {
    use Plural::{Many, One, Other};
    let numbers = [
        0, 1, 2, 5, 11, 101, 999_999, 1_000_000, 1_000_001, 1_500_000, 2_000_000,
    ];
    let one_only = [
        Other, One, Other, Other, Other, Other, Other, Other, Other, Other, Other,
    ];
    let spanish = [
        Other, One, Other, Other, Other, Other, Other, Many, Other, Other, Many,
    ];
    let french = [
        One, One, Other, Other, Other, Other, Other, Many, Other, Other, Many,
    ];
    for (language, forms) in [
        (Language::English, one_only),
        (Language::Turkish, one_only),
        (Language::German, one_only),
        (Language::Spanish, spanish),
        (Language::French, french),
        (Language::SimplifiedChinese, [Other; 11]),
    ] {
        for (number, form) in numbers.into_iter().zip(forms) {
            assert_eq!(language.plural(number), form, "{number} in {language:?}");
            assert!(language.plurals().contains(&form));
        }
    }
}

#[test]
fn a_number_is_written_as_the_language_writes_it() {
    for (language, mark, four, seven) in [
        (Language::English, '.', "1,234", "1,234,567"),
        (Language::Turkish, ',', "1.234", "1.234.567"),
        (Language::Spanish, ',', "1234", "1.234.567"),
        (Language::German, ',', "1.234", "1.234.567"),
        (
            Language::French,
            ',',
            "1\u{202f}234",
            "1\u{202f}234\u{202f}567",
        ),
        (Language::SimplifiedChinese, '.', "1,234", "1,234,567"),
    ] {
        assert_eq!(language.decimal_mark(), mark, "{language:?}");
        assert_eq!(language.grouped("1234"), four, "{language:?}");
        assert_eq!(language.grouped("1234567"), seven, "{language:?}");
        for short in ["", "7", "234"] {
            assert_eq!(language.grouped(short), short, "{language:?}");
        }
    }
    assert_eq!(Language::Spanish.grouped("12345"), "12.345");
}
