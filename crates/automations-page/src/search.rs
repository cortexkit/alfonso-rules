//! What a search finds, and in which order.

use crate::{
    Automations, Key, LeftOut, Stands, TheirWords,
    automations::{Narrow, Row},
    letters::folded,
    work::Counter,
};

/// So much of what was typed is looked at, in characters. Nobody types more, and somebody may paste a whole letter.
const LONGEST: usize = 200;

/// So many words of it.
const MOST_WORDS: usize = 16;

/// What was found: one list without headings.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// First what has the words at the beginning of its name, then at the beginning of a word in the name, then anywhere in the name,
    /// then only in its other texts. Inside of each by name.
    pub rows: Vec<FoundRow>,
    /// What isn't in the list. A review leaves nothing out here: what it holds can be found.
    pub left_out: LeftOut,
}

/// A found automation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundRow {
    /// Which one.
    pub key: Key,
    /// What stands below its name, if there's anything to say.
    pub says: Option<FoundSays>,
    /// Whether “Paused” stands at the right.
    pub is_paused: bool,
}

/// What stands below the name of a found automation: its kind, or without one its short line. If a word was found neither there nor in the
/// name, it's the text that has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FoundSays {
    /// The name of its kind.
    Kind(TheirWords),
    /// Its short line, or its purpose.
    Line(TheirWords),
    /// Something that it was set up with.
    Value(TheirWords),
    /// The name of its Fonso.
    Fonso(TheirWords),
}

/// The folded words of a search.
pub(crate) struct Words {
    /// All of them with one space between, as they stand in a name.
    together: String,
}

impl Words {
    pub(crate) fn new(typed: &str, work: &Counter) -> Self {
        if typed.is_empty() {
            return Self {
                together: String::new(),
            };
        }
        work.folded();
        let typed: String = typed.chars().take(LONGEST).collect();
        let folded = folded(&typed);
        let words: Vec<&str> = folded.split(' ').take(MOST_WORDS).collect();
        Self {
            together: words.join(" "),
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.together.is_empty()
    }

    fn each(&self) -> impl Iterator<Item = &str> {
        self.together.split(' ').filter(|word| !word.is_empty())
    }
}

/// The folded texts of an automation, apart from its name and that of its kind.
#[derive(Default)]
pub(crate) struct Texts {
    line: String,
    purpose: String,
    fonso: String,
    values: Vec<String>,
}

impl Texts {
    fn new(row: &Row, work: &Counter) -> Self {
        let of = |text: &TheirWords| {
            work.folded();
            folded(text.as_str())
        };
        let its = &row.its;
        let line = its.line.as_ref().map(of).unwrap_or_default();
        Self {
            // They're often the same.
            purpose: match &its.purpose {
                Some(purpose) if its.line.as_ref() != Some(purpose) => of(purpose),
                _ => String::new(),
            },
            line,
            fonso: (its.fonso.as_ref())
                .and_then(|fonso| fonso.name.as_ref())
                .map(of)
                .unwrap_or_default(),
            values: its.values.iter().map(of).collect(),
        }
    }

    fn all(&self) -> impl Iterator<Item = &str> {
        let values = self.values.iter();
        [&self.line, &self.purpose, &self.fonso]
            .into_iter()
            .chain(values)
            .map(String::as_str)
    }
}

/// How well a name fits. The smallest comes first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Fit {
    Beginning,
    BeginningOfWord,
    Inside,
    Elsewhere,
}

/// How well a word, or all of them together, fits a name.
fn fit(name: &str, word: &str) -> Fit {
    if name.starts_with(word) {
        return Fit::Beginning;
    }
    let mut best = Fit::Elsewhere;
    for (at, _) in name.match_indices(word) {
        let before = name.get(..at).and_then(|before| before.chars().next_back());
        if before.is_none_or(|before| !before.is_alphanumeric()) {
            return Fit::BeginningOfWord;
        }
        best = Fit::Inside;
    }
    best
}

impl Automations {
    fn texts(&self, place: usize) -> Option<&Texts> {
        let texts = self.texts.get_or_init(|| {
            let of = |row: &Row| Texts::new(row, &self.work);
            self.rows.iter().map(of).collect()
        });
        texts.get(place)
    }

    fn kind_name(&self, row: &Row) -> &str {
        let kind = row.kind.and_then(|kind| self.kinds.get(kind));
        kind.map_or("", |kind| &kind.name)
    }

    /// Whether each word stands somewhere in the texts of an automation.
    pub(crate) fn has_words(&self, place: usize, words: &Words) -> bool {
        let Some(row) = self.rows.get(place).filter(|_| !words.is_empty()) else {
            return true;
        };
        let kind = self.kind_name(row);
        words.each().all(|word| {
            row.name.contains(word)
                || kind.contains(word)
                || (self.texts(place))
                    .is_some_and(|texts| texts.all().any(|text| text.contains(word)))
        })
    }

    pub(crate) fn found(&self, mut narrow: Narrow<'_>) -> Found {
        let mut rows: Vec<(Fit, usize, FoundRow)> = Vec::new();
        for (place, row) in self.rows.iter().enumerate() {
            if !narrow.lets_through(place, row) {
                continue;
            }
            let words = &narrow.words;
            let each = words.each().map(|word| fit(&row.name, word)).max();
            let best = fit(&row.name, &words.together).min(match each {
                // Two words that both begin a name stand at its beginning only together.
                Some(Fit::Beginning) if words.each().nth(1).is_some() => Fit::BeginningOfWord,
                Some(each) => each,
                None => Fit::Elsewhere,
            });
            let found = FoundRow {
                key: row.its.key.clone(),
                says: self.says(place, row, words),
                is_paused: row.its.stands == Stands::Paused,
            };
            rows.push((best, place, found));
        }
        rows.sort_by_key(|(fit, place, _)| (*fit, *place));
        Found {
            rows: rows.into_iter().map(|(.., row)| row).collect(),
            left_out: narrow.left_out,
        }
    }

    /// The text below the name: the usual one, unless another has more of the words that the name lacks.
    fn says(&self, place: usize, row: &Row, words: &Words) -> Option<FoundSays> {
        let its = &row.its;
        let kind = row.kind.and_then(|kind| self.kinds.get(kind));
        let kind = || kind.map(|kind| FoundSays::Kind(kind.title.clone()));
        let usual = || kind().or_else(|| its.short_line().cloned().map(FoundSays::Line));
        let missing: Vec<&str> = (words.each())
            .filter(|word| !row.name.contains(word))
            .collect();
        let Some(texts) = self.texts(place).filter(|_| !missing.is_empty()) else {
            return usual();
        };
        let has = |text: &str| missing.iter().filter(|word| text.contains(**word)).count();
        let usual_has = match (row.kind, &its.line) {
            (Some(_), _) => has(self.kind_name(row)),
            (None, Some(line)) if line.is_seen() => has(&texts.line),
            (None, _) => has(&texts.purpose),
        };
        let line = |text: &TheirWords| FoundSays::Line(text.clone());
        let fonso = its.fonso.as_ref().and_then(|fonso| fonso.name.as_ref());
        let others = [
            (has(&texts.line), its.line.as_ref().map(line)),
            (has(&texts.purpose), its.purpose.as_ref().map(line)),
            (has(&texts.fonso), fonso.cloned().map(FoundSays::Fonso)),
        ];
        let values = texts.values.iter().zip(&its.values);
        let values = values.map(|(text, value)| (has(text), Some(FoundSays::Value(value.clone()))));
        let mut best = (usual_has, None);
        for (count, says) in others.into_iter().chain(values) {
            if count > best.0 {
                best = (count, says);
            }
        }
        best.1.or_else(usual)
    }
}
