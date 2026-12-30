//! The languages, how each counts, and which one a device asks for.

use crate::Piece;

/// A language that the apps speak.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Language {
    /// English, which has every sentence and stands in where another language lacks one.
    #[default]
    English,
    /// Turkish.
    Turkish,
    /// Spanish.
    Spanish,
    /// German.
    German,
    /// French.
    French,
    /// Chinese in simplified characters.
    SimplifiedChinese,
}

/// The form of a word beside a whole number. The names are those of the CLDR, Unicode's collection of facts about languages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Plural {
    /// "1 key"; in French "0 clé", too.
    One,
    /// Whole millions in Spanish and French: "1 000 000 de clés".
    Many,
    /// Every other number.
    Other,
}

/// The quotation marks of a language. A quote inside of a quote has the inner ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quotes {
    /// Before a quote.
    pub open: char,
    /// Behind a quote.
    pub close: char,
    /// Before a quote inside of a quote.
    pub inner_open: char,
    /// Behind a quote inside of a quote.
    pub inner_close: char,
}

/// How several texts on the same line are joined.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinMark {
    /// Full sentences (the sentences already carry their own punctuation).
    Sentences,
    /// Middle dots.
    Dots,
    /// Commas.
    Commas,
    /// Semicolons.
    Semicolons,
}

impl Language {
    /// The separator, with its spaces, between two texts on the same line.
    pub const fn join_mark(self, mark: JoinMark) -> &'static str {
        match (self, mark) {
            (Self::SimplifiedChinese, JoinMark::Sentences) => "",
            (_, JoinMark::Sentences) => " ",
            (_, JoinMark::Dots) => " · ",
            (Self::SimplifiedChinese, JoinMark::Commas) => "，",
            (_, JoinMark::Commas) => ", ",
            (Self::SimplifiedChinese, JoinMark::Semicolons) => "；",
            (Self::French, JoinMark::Semicolons) => " ; ",
            (_, JoinMark::Semicolons) => "; ",
        }
    }

    /// What stands before a fraction: "3.2" in English and Chinese, "3,2" in the others.
    pub const fn decimal_mark(self) -> char {
        match self {
            Self::English | Self::SimplifiedChinese => '.',
            Self::Turkish | Self::Spanish | Self::German | Self::French => ',',
        }
    }

    /// The digits of a whole number in groups of three: "1,234", "1.234" in German and Turkish, with a narrow space in French.
    ///
    /// Spanish leaves four digits together and begins to group at five. The digits come as text, because an amount that somebody else
    /// counted can be larger than any number here.
    pub fn grouped(self, digits: &str) -> String {
        let (mark, from) = match self {
            Self::English | Self::SimplifiedChinese => (',', 4),
            Self::Turkish | Self::German => ('.', 4),
            Self::Spanish => ('.', 5),
            Self::French => ('\u{202f}', 4),
        };
        let count = digits.chars().count();
        let mut out = String::new();
        for (index, digit) in digits.chars().enumerate() {
            if index != 0 && count >= from && (count - index).is_multiple_of(3) {
                out.push(mark);
            }
            out.push(digit);
        }
        out
    }

    /// All languages, English first. The table keeps its columns in this order.
    pub const ALL: [Self; 6] = [
        Self::English,
        Self::Turkish,
        Self::Spanish,
        Self::German,
        Self::French,
        Self::SimplifiedChinese,
    ];

    /// The tag for a screen reader's voice and for the names of the word files, such as `zh-Hans`.
    pub const fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Turkish => "tr",
            Self::Spanish => "es",
            Self::German => "de",
            Self::French => "fr",
            Self::SimplifiedChinese => "zh-Hans",
        }
    }

    /// The first language of the device's list that the apps speak, or English.
    ///
    /// The tags come in the person's order, as the system gives them: `de-AT`, `zh-Hans-CN`, or `tr_TR.UTF-8` in a terminal.
    pub fn choose<T: AsRef<str>>(tags: impl IntoIterator<Item = T>) -> Self {
        tags.into_iter()
            .find_map(|tag| Self::from_tag(tag.as_ref()))
            .unwrap_or_default()
    }

    /// The language of one tag, if the apps speak it. Traditional Chinese isn't Simplified Chinese: whoever reads one may not
    /// want to read the other, so `zh-TW`, `zh-HK` and `zh-Hant` give `None`.
    pub fn from_tag(tag: &str) -> Option<Self> {
        let tag = tag.split(['.', '@']).next().unwrap_or_default();
        // Behind a single letter come details such as a calendar or a kind of digits, where the same words mean something else.
        let mut parts = tag
            .split(['-', '_'])
            .take_while(|part| part.len() > 1)
            .map(str::to_ascii_lowercase);
        match parts.next()?.as_str() {
            "en" => Some(Self::English),
            "tr" => Some(Self::Turkish),
            "es" => Some(Self::Spanish),
            "de" => Some(Self::German),
            "fr" => Some(Self::French),
            "zh" | "cmn" => {
                let parts: Vec<String> = parts.collect();
                let has = |wanted: &str| parts.iter().any(|part| part == wanted);
                let region = parts.iter().find(|part| part.len() == 2);
                let is_simplified = has("hans")
                    || !has("hant")
                        && region
                            .is_none_or(|region| matches!(region.as_str(), "cn" | "sg" | "my"));
                is_simplified.then_some(Self::SimplifiedChinese)
            }
            _ => None,
        }
    }

    /// The form that a word has beside `count`, by the CLDR's rules for whole numbers (see [`Plural`]).
    pub const fn plural(self, count: u64) -> Plural {
        let is_whole_millions = count != 0 && count.is_multiple_of(1_000_000);
        match self {
            Self::English | Self::Turkish | Self::German if count == 1 => Plural::One,
            Self::Spanish if count == 1 => Plural::One,
            Self::French if count <= 1 => Plural::One,
            Self::Spanish | Self::French if is_whole_millions => Plural::Many,
            _ => Plural::Other,
        }
    }

    /// The forms that this language has. A word file may choose only by these.
    pub const fn plurals(self) -> &'static [Plural] {
        match self {
            Self::English | Self::Turkish | Self::German => &[Plural::One, Plural::Other],
            Self::Spanish | Self::French => &[Plural::One, Plural::Many, Plural::Other],
            Self::SimplifiedChinese => &[Plural::Other],
        }
    }

    /// This language's quotation marks.
    pub const fn quotes(self) -> Quotes {
        let (open, close, inner_open, inner_close) = match self {
            Self::English | Self::Turkish | Self::SimplifiedChinese => ('“', '”', '‘', '’'),
            Self::German => ('„', '“', '‚', '‘'),
            Self::Spanish | Self::French => ('«', '»', '“', '”'),
        };
        Quotes {
            open,
            close,
            inner_open,
            inner_close,
        }
    }

    /// What stands before the last name of a list, with its spaces, and what stands before the others.
    pub(crate) fn between_names(self, last: &str) -> (&'static str, &'static str) {
        match self {
            Self::English => (" and ", ", "),
            Self::Turkish => (" ve ", ", "),
            Self::Spanish if begins_with_spanish_i(last) => (" e ", ", "),
            Self::Spanish => (" y ", ", "),
            Self::German => (" und ", ", "),
            Self::French => (" et ", ", "),
            Self::SimplifiedChinese => ("和", "、"),
        }
    }

    /// What stands before the last one of several choices, with its spaces.
    pub(crate) fn or_before(self, last: &str) -> &'static str {
        match self {
            Self::English => " or ",
            Self::Turkish => " veya ",
            Self::Spanish if begins_with_spanish_o(last) => " u ",
            Self::Spanish => " o ",
            Self::German => " oder ",
            Self::French => " ou ",
            Self::SimplifiedChinese => "或",
        }
    }

    /// A joining word between two names, with the spaces that it needs beside these names. Chinese has a space between its own signs and Latin
    /// letters or numbers, and none between two of its signs: "studio 和 laptop", but "小明和小红".
    pub(crate) fn beside_names(self, before: &str, join: &str, after: &str) -> String {
        if self != Self::SimplifiedChinese {
            return join.to_owned();
        }
        let mut words = String::with_capacity(join.len() + 2);
        if self.wants_a_space(before, join) {
            words.push(' ');
        }
        words.push_str(join);
        if self.wants_a_space(join, after) {
            words.push(' ');
        }
        words
    }

    /// Whether a space belongs where these meet, because one is written in Chinese and the other in Latin letters.
    pub(crate) fn wants_a_space(self, left: &str, right: &str) -> bool {
        let (Some(left), Some(right)) = (left.chars().next_back(), right.chars().next()) else {
            return false;
        };
        self == Self::SimplifiedChinese
            && (is_han(left) && is_latin_like(right) || is_latin_like(left) && is_han(right))
    }

    /// Puts some of the app's own words behind others. In Chinese, what a value stands for can end in a Chinese sign or in a Latin letter:
    /// "这部手机" and "这部 iPhone", "一个项目" in place of a name, "a.txt 以及另外 1 个" for a list that was cut. The words beside it can't
    /// know that, so the space between the two is set here. Only that one space changes, and nothing inside of either.
    pub(crate) fn join_words(self, before: &mut String, words: &str) {
        if self != Self::SimplifiedChinese {
            before.push_str(words);
            return;
        }
        let ends_in_han = |text: &str| text.chars().next_back().is_some_and(is_han);
        let begins_in_han = |text: &str| text.chars().next().is_some_and(is_han);
        let mut words = words;
        if let Some(rest) = words.strip_prefix(' ')
            && ends_in_han(before)
            && begins_in_han(rest)
        {
            words = rest;
        } else if before.strip_suffix(' ').is_some_and(ends_in_han) && begins_in_han(words) {
            before.pop();
        } else if self.wants_a_space(before, words) && !is_inside_a_date(before, words) {
            before.push(' ');
        }
        before.push_str(words);
    }

    /// Takes out the space beside a name that is written in Chinese itself. The word files have one there, because most names aren't:
    /// "在 studio 上", but "在书房电脑上".
    pub(crate) fn close_up(self, pieces: &mut [Piece]) {
        if self != Self::SimplifiedChinese {
            return;
        }
        let name_ends = |piece: Option<&Piece>, last: bool| match piece {
            Some(Piece::Name { text, .. }) => {
                let mut chars = text.chars();
                let end = if last {
                    chars.next_back()
                } else {
                    chars.next()
                };
                end.is_some_and(is_han)
            }
            _ => false,
        };
        for at in 0..pieces.len() {
            let before = at.checked_sub(1).and_then(|before| pieces.get(before));
            let (opens, closes) = (
                name_ends(before, true),
                name_ends(pieces.get(at + 1), false),
            );
            if let Some(Piece::Words(words)) = pieces.get_mut(at) {
                if opens
                    && words
                        .strip_prefix(' ')
                        .is_some_and(|rest| rest.starts_with(is_han))
                {
                    words.remove(0);
                }
                if closes
                    && words
                        .strip_suffix(' ')
                        .is_some_and(|rest| rest.ends_with(is_han))
                {
                    words.pop();
                }
            }
        }
    }

    /// What surrounds the number of unlisted members of a translated set.
    pub(crate) fn more_words(self, count: u64) -> (&'static str, &'static str) {
        match self {
            Self::English => (" and ", " more"),
            Self::Turkish => (" ve ", " tane daha"),
            Self::Spanish => (" y ", " más"),
            Self::German => (" und noch ", ""),
            Self::French => (
                " et ",
                match self.plural(count) {
                    Plural::One => " autre",
                    Plural::Many => " d’autres",
                    Plural::Other => " autres",
                },
            ),
            Self::SimplifiedChinese => ("以及另外 ", " 个"),
        }
    }
}

impl Plural {
    /// The word for it in a word file.
    pub const fn word(self) -> &'static str {
        match self {
            Self::One => "one",
            Self::Many => "many",
            Self::Other => "other",
        }
    }
}

/// A Chinese sign, and not one of the marks between sentences.
fn is_han(ch: char) -> bool {
    matches!(ch, '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{20000}'..='\u{3ffff}')
}

/// A letter or number of a script that is written with spaces, or a sign that a path or an address begins with.
fn is_latin_like(ch: char) -> bool {
    (ch.is_alphanumeric() || matches!(ch, '/' | '~' | '.' | '@' | '\\'))
        && !is_han(ch)
        && !matches!(ch, '\u{3040}'..='\u{30ff}' | '\u{ac00}'..='\u{d7af}')
}

/// A date is written without spaces, "2027年1月2日", also where its month comes as a value.
fn is_inside_a_date(left: &str, right: &str) -> bool {
    let (Some(left), Some(right)) = (left.chars().next_back(), right.chars().next()) else {
        return false;
    };
    matches!(left, '年' | '月') && right.is_ascii_digit()
        || left.is_ascii_digit() && matches!(right, '年' | '月' | '日')
}

/// Spanish says "e" instead of "y" before the sound of an i: "Ana e Inés", "madre e hija". Before "hielo" or "Iowa" the i is only
/// the beginning of another sound, and "y" stays.
fn begins_with_spanish_i(name: &str) -> bool {
    let mut letters = name
        .chars()
        .filter(|letter| letter.is_alphanumeric())
        .flat_map(char::to_lowercase);
    let mut first = letters.next();
    if first == Some('h') {
        first = letters.next();
    }
    match first {
        Some('í') => true,
        Some('i') => !matches!(letters.next(), Some('a' | 'e' | 'o' | 'á' | 'é' | 'ó')),
        _ => false,
    }
}

/// Spanish says "u" instead of "o" before the sound of an o: "Ada u Olga", "mujeres u hombres", "7 u 8".
fn begins_with_spanish_o(name: &str) -> bool {
    let mut letters = name
        .chars()
        .filter(|letter| letter.is_alphanumeric())
        .flat_map(char::to_lowercase);
    let mut first = letters.next();
    if first == Some('h') {
        first = letters.next();
    }
    matches!(first, Some('o' | 'ó' | '8'))
}
