//! Numbers, names and sentences of a chat in the languages that it speaks.

use alfonso_chat_facts::{Language, money, sizes, transcript::ModelList};

#[test]
fn an_amount_a_size_and_a_large_number_are_written_as_the_language_writes_them() {
    for (language, amount, size, large) in [
        (Language::English, "$1,234.05", "4.1 MB", "12,480"),
        (Language::Turkish, "$1.234,05", "4,1 MB", "12.480"),
        (Language::Spanish, "1234,05\u{a0}$", "4,1 MB", "12.480"),
        (Language::German, "1.234,05\u{a0}$", "4,1 MB", "12.480"),
        (Language::SimplifiedChinese, "$1,234.05", "4.1 MB", "12,480"),
    ] {
        assert_eq!(money::dollars(123_405, language), amount);
        assert_eq!(sizes::size(4_100_000, language), size);
        assert_eq!(money::group_digits("12480", language), large);
    }
    let french = money::dollars(123_405, Language::French);
    assert_eq!(french, "1\u{202f}234,05\u{a0}$");
    assert_eq!(sizes::size(4_100_000, Language::French), "4,1\u{a0}Mo");
}

/// Most computers have a name in Latin letters, and the words have a space beside it. A Chinese name stands without one.
#[test]
fn a_chinese_name_has_no_space_beside_it() {
    let waits = |computer: &str| {
        let says = ModelList::Unchecked.waiting(computer, Language::SimplifiedChinese);
        says.expect("why it waits")
    };
    assert!(waits("studio").contains("studio "));
    let named = waits("书房电脑");
    assert!(named.contains("书房电脑"));
    assert!(
        !named.contains("书房电脑 ") && !named.contains(" 书房电脑"),
        "{named}"
    );
}
