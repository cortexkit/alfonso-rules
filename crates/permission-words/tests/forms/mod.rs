//! The forms of a word for something without a name that are wrong where they stand.

use sentences::Language;

/// Pieces of a text that can't be right in this language, in small letters and with the space before their first word.
fn wrong(language: Language) -> &'static [&'static str] {
    match language {
        // An English word is the same in every place.
        Language::English => &[],
        // "Ein" and "der" are only right for who does something. Behind these words it's "einem", "einen", "dem" or "den".
        Language::German => &[
            " von ein ",
            " von der computer",
            " auf ein ",
            " auf der computer",
            " bei ein ",
            " bei der computer",
            " mit ein ",
            " aus ein ",
            " zu ein ",
            " für ein ",
            " für der computer",
            " über ein ",
            " über der computer",
            " durch ein ",
            " ohne ein ",
            "„unbenannter dienst",
            "„ein unbenannter dienst",
        ],
        // These words are behind a name: "Cedar adlı Fonso", "studio bilgisayarında", "Kasa hizmetinin".
        Language::Turkish => &[
            "bir fonso adlı",
            "bir bilgisayar bilgisayar",
            " o bilgisayar bilgisayar",
            " bilgisayar bilgisayar",
            "(adsız) adlı",
            " hizmet hizmet",
            "bilgisayar ında",
        ],
        Language::Spanish => &[
            " de el ",
            " a el ",
            "«un servicio",
            "«servicio sin nombre",
            "servicio un servicio",
        ],
        Language::French => &[
            " de un ",
            " que un ",
            " de le fonso",
            " de le service",
            " à le service",
            " si il ",
            "« un service",
            "« service sans nom",
            "service un service",
        ],
        Language::SimplifiedChinese => &["“某个", "“未命名", "的 一", "上 一"],
    }
}

fn is_chinese(ch: char) -> bool {
    matches!(ch, '\u{3400}'..='\u{9fff}')
}

/// What is wrong in this line of a page.
pub(crate) fn mistake(language: Language, line: &str) -> Option<String> {
    // French has narrow spaces inside its quotation marks.
    let line = format!(" {}", line.trim()).replace(['\u{202f}', '\u{a0}'], " ");
    if language == Language::SimplifiedChinese {
        let letters: Vec<char> = line.chars().collect();
        for three in letters.windows(3) {
            if let [left, ' ', right] = three
                && is_chinese(*left)
                && is_chinese(*right)
            {
                return Some(format!("a space inside “{left} {right}”"));
            }
        }
        for (at, name) in line.match_indices("Fonso") {
            let before = line[..at].chars().next_back();
            let behind = line[at + name.len()..].chars().next();
            if before.is_some_and(is_chinese) || behind.is_some_and(is_chinese) {
                return Some("no space beside “Fonso”".to_owned());
            }
        }
    }
    let small = line.to_lowercase();
    if [" a fonso", " ein fonso", " un fonso", " bir fonso"]
        .iter()
        .any(|begins| small.starts_with(begins))
        && !line[1..].starts_with(char::is_uppercase)
    {
        return Some("a small letter at the beginning".to_owned());
    }
    (wrong(language).iter())
        .find(|wrong| small.contains(*wrong))
        .map(|wrong| format!("“{}”", wrong.trim()))
}
