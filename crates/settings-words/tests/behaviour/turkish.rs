use sentences::Language;

use crate::{Kind, needed};

/// "Yorum gönderme" also says "don't send a comment". So a name of a setting ends like that only where nobody can read it as a no.
#[test]
fn a_turkish_name_never_reads_like_a_dont() {
    const HARMLESS: [&str; 5] = [
        // A search, the space where data is kept, and an app: all are nouns of every day.
        "arama",
        "depolama",
        "uygulama",
        // "Routing", as in the name of the part itself.
        "yönlendirme",
        // Here the setting really says that commands don't get something.
        "verme",
    ];
    for one in needed() {
        if !matches!(one.kind, Kind::Title | Kind::Group) {
            continue;
        }
        let said = one.said(Language::Turkish);
        // What stands in brackets, such as "(ms)", isn't the end of the name.
        let name = said.split(" (").next().unwrap_or_default();
        let last = name
            .split(' ')
            .next_back()
            .unwrap_or_default()
            .to_lowercase();
        let is_no = last.ends_with("me") || last.ends_with("ma");
        assert!(!is_no || HARMLESS.contains(&last.as_str()), "{said}");
    }
}

/// A choice is what the person wants, in the short form of a button: "Önce bana sor". A formal ending inside of it would mix two ways to speak.
#[test]
fn a_turkish_choice_is_never_formal() {
    const FORMAL: [&str; 8] = [
        "ınız", "iniz", "unuz", "ünüz", "sınız", "siniz", "ayın", "eyin",
    ];
    for one in needed().iter().filter(|one| one.kind == Kind::Choice) {
        let said = one.said(Language::Turkish).to_lowercase();
        for word in said.split([' ', ',', '(', ')']) {
            let is_formal = word == "siz" || FORMAL.iter().any(|end| word.contains(end));
            assert!(!is_formal, "{said}");
        }
    }
}
