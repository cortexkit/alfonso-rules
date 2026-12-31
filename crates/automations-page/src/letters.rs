//! How two texts are compared, in a search and in an order.

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// A text without capitals, accents, anything invisible and more than one space at a time.
///
/// Some letters aren't an accent on another one, and still somebody types them without: a Turkish "ı" as "i", a German "ß" as "ss", a
/// French "œ" as "oe". Without this, "ışık" wouldn't even find "Işık", because the small letter of "I" is "i" everywhere but in
/// Turkish. A phone also writes an apostrophe in two ways.
pub(crate) fn folded(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space_before = false;
    let mut add = |one: char| {
        if one.is_whitespace() {
            space_before = !out.is_empty();
            return;
        }
        if std::mem::take(&mut space_before) {
            out.push(' ');
        }
        match one {
            'ı' => out.push('i'),
            'ß' => out.push_str("ss"),
            'æ' => out.push_str("ae"),
            'œ' => out.push_str("oe"),
            '’' | '‘' => out.push('\''),
            _ => out.push(one),
        }
    };
    if text.is_ascii() {
        (text
            .chars()
            .filter(|one| !one.is_control() || one.is_whitespace()))
        .for_each(|one| add(one.to_ascii_lowercase()));
    } else {
        text.nfd()
            .filter(|one| !is_combining_mark(*one))
            .filter(|one| {
                one.is_ascii() && !one.is_control()
                    || one.is_whitespace()
                    || sentences::is_visible(*one)
            })
            .flat_map(char::to_lowercase)
            .for_each(&mut add);
    }
    out
}

/// The last part of an id in words: "cortexkit--check-mail" is "Check mail". For a kind whose name nobody says.
pub(crate) fn id_in_words(id: &str) -> String {
    let last = id
        .rsplit("--")
        .find(|part| part.contains(char::is_alphanumeric));
    let words: Vec<&str> = (last.unwrap_or(id))
        .split(|one: char| one.is_whitespace() || matches!(one, '-' | '_' | '.' | '/'))
        .filter(|word| !word.is_empty())
        .collect();
    let words = words.join(" ");
    let mut letters = words.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => id.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_compared_without_capitals_and_accents_in_every_language() {
        for (text, same) in [
            ("Zoë", "zoe"),
            // The accent is a character of its own here.
            ("Zoe\u{308}", "zoe"),
            ("İpek", "ipek"),
            ("IŞIK", "isik"),
            ("ışık", "isik"),
            ("Straße", "strasse"),
            ("STRASSE", "strasse"),
            ("Œuvre d’été", "oeuvre d'ete"),
            ("  Mañana\n\t a las 9 ", "manana a las 9"),
            ("\u{202e}Mail\u{200b}", "mail"),
            ("服务器检查", "服务器检查"),
            ("\u{200b}", ""),
            ("", ""),
        ] {
            assert_eq!(folded(text), same, "{text}");
        }
    }

    #[test]
    fn an_id_becomes_words() {
        for (id, words) in [
            ("cortexkit--flow-remind-at", "Flow remind at"),
            ("module-notes", "Module notes"),
            ("inbox", "Inbox"),
            ("a--", "A"),
            ("--", "--"),
            ("éclair_x", "Éclair x"),
        ] {
            assert_eq!(id_in_words(id), words);
        }
    }
}
