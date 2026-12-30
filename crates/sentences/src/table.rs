//! The table of words that a build has made, and how a sentence is read from it.
//!
//! It's one block of text and two lists of numbers, so it needs no work when the app starts and no memory of its own. `sentences-build`
//! writes it; [`layout`] is what both agree on. A number that doesn't fit gives `None`, never a wrong place in memory.

use crate::{Filling, Language, Of, Piece, Plural, Sentence, TimeForm, filling::Picks};

/// All words of one crate, in all languages.
#[derive(Clone, Copy, Debug)]
pub struct Table<'a> {
    text: &'a str,
    index: &'a [u32],
    code: &'a [u32],
}

/// The numbers in a [`Table`].
///
/// `index` has the place of each entry in `code`, sorted by the entries' keys. An entry is
///
/// ```text
/// key: start, length · note · how many values · command: start, length (0 if there is none)
/// link: start, length (0 if there is none)
/// for each language: the place of its message, or 0
/// then for each value: start of its name · length | kind << 16 | of << 24 | optional << 31
///      and for a choice or set of choices: how many words, and for each word: start, length
/// ```
///
/// A message is four patterns: the sentence, its short form, what to do, and the form that stands alone. Each begins with its
/// length, and 0 means that it isn't there. A pattern is a row of the steps below; the highest four bits say which one.
pub mod layout {
    /// The numbers of an entry before its languages: key, note, how many values, command, and link.
    pub const LANGUAGES: usize = 8;
    /// The numbers of an entry before its values: those, and six languages.
    pub const HEAD: usize = LANGUAGES + 6;
    /// Set in a value's numbers when it can be missing.
    pub const OPTIONAL: u32 = 1 << 31;
    /// Where the kind of step stands.
    pub const STEP: u32 = 28;
    /// The bits below it.
    pub const REST: u32 = (1 << STEP) - 1;

    /// Words: the length, and in the next number the start.
    pub const WORDS: u32 = 1;
    /// A value: which one, and from bit 24 the form of a time.
    pub const VALUE: u32 = 2;
    /// A choice: which value, and from bit 16 how many branches. The branches follow.
    pub const CHOOSE: u32 = 3;
    /// A set: which value, then the number of options and for each its text start and length.
    pub const CHOICES: u32 = 4;
    /// Where the form of a time stands.
    pub const FORM: u32 = 24;
    /// Where the number of branches stands.
    pub const BRANCHES: u32 = 16;

    /// A branch for everything that no other took. Each branch begins with its kind and the length of its pattern.
    pub const OTHER: u32 = 1;
    /// A branch for a value that isn't there.
    pub const MISSING: u32 = 2;
    /// A branch for something without a name.
    pub const UNNAMED: u32 = 3;
    /// A branch for the plural word "one".
    pub const ONE: u32 = 4;
    /// A branch for the plural word "many".
    pub const MANY: u32 = 5;
    /// A branch for exactly the number that comes next.
    pub const EXACT: u32 = 6;
    /// A branch for one word of a choice: its start and its length come next.
    pub const WORD: u32 = 7;

    /// A branch for this very computer.
    pub const HERE: u32 = 8;

    /// How deep choices may stand in one another.
    pub const DEEPEST: usize = 8;
}

/// The words for one key, in all languages that have them.
#[derive(Clone, Copy, Debug)]
pub struct Entry<'a> {
    table: Table<'a>,
    at: usize,
}

/// The words for one key in one language.
#[derive(Clone, Copy, Debug)]
pub struct Message<'a> {
    /// The language of these words.
    pub language: Language,
    command: Option<&'a str>,
    link: Option<&'a str>,
    table: Table<'a>,
    at: usize,
}

/// Everything that is said for one key, in one language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    /// The sentence.
    pub says: Sentence,
    /// A short form for a small place.
    pub short: Option<Sentence>,
    /// What the person can do.
    pub help: Option<Sentence>,
    /// A command for a terminal that does what `help` says. It's the same in every language.
    pub command: Option<String>,
    /// The address of a web page that helps with it. It's the same in every language and never comes from outside.
    pub link: Option<String>,
    /// For each value, in the order of [`Entry::wants`], whether one of the three shows it.
    pub shows: Vec<bool>,
}

/// A value that a sentence asks for. `S` is a text: borrowed from the table, or owned while the words are being built.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wanted<S> {
    /// Its name in the word files.
    pub name: S,
    /// What it is.
    pub kind: Kind<S>,
    /// Whether the sentences also do without it.
    pub is_optional: bool,
}

/// What a value is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind<S> {
    /// Something with an id and perhaps a name.
    Thing(Of),
    /// A name without an id.
    Name,
    /// Several names.
    Names,
    /// Words from outside.
    Quote,
    /// One of these words.
    Choice(Vec<S>),
    /// A whole number.
    Count,
    /// Bytes.
    Size,
    /// An amount of money.
    Money,
    /// A moment.
    Time,
    /// How long something takes.
    Duration,
    /// Whatever the caller puts there.
    Any,
    /// The computer that the sentence is about: this one, or one with a name.
    Place,
    /// Several of these words, each named by a term in the sentence.
    Choices(Vec<S>),
    /// A deadline on the app's steady clock.
    Countdown,
}

impl<S> Kind<S> {
    /// How the table writes this kind.
    pub const fn number(&self) -> u32 {
        match self {
            Self::Thing(_) => 0,
            Self::Name => 1,
            Self::Names => 2,
            Self::Quote => 3,
            Self::Choice(_) => 4,
            Self::Count => 5,
            Self::Size => 6,
            Self::Money => 7,
            Self::Time => 8,
            Self::Duration => 9,
            Self::Any => 10,
            Self::Place => 11,
            Self::Choices(_) => 12,
            Self::Countdown => 13,
        }
    }
}

/// What a table needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    /// Sentences, short forms, helps and forms that stand alone, in all languages.
    pub sentences: usize,
    /// Bytes of text. The same words stand there only once.
    pub text: usize,
    /// Bytes beside the text.
    pub beside: usize,
}

impl<'a> Table<'a> {
    /// The table from its three parts, as `sentences-build` writes them.
    pub const fn new(text: &'a str, index: &'a [u32], code: &'a [u32]) -> Self {
        Self { text, index, code }
    }

    /// The entry with this key.
    pub fn find(&self, key: &str) -> Option<Entry<'a>> {
        let at = self
            .index
            .binary_search_by(|&at| self.key(at).unwrap_or_default().cmp(key))
            .ok()?;
        self.entry(at)
    }

    /// The entry at this place, in the order of the keys.
    pub fn entry(&self, place: usize) -> Option<Entry<'a>> {
        let at = usize::try_from(*self.index.get(place)?).ok()?;
        Some(Entry { table: *self, at })
    }

    /// The words for the entry at this place, for the functions that `sentences-build` writes. They always give what the entry
    /// needs, so there is always a sentence; a filling that has nothing to show would give an empty one.
    pub fn say(&self, place: usize, language: Language, values: &[Option<Filling>]) -> Said {
        self.entry(place)
            .and_then(|entry| entry.message(language)?.say(values))
            .unwrap_or_else(|| Said {
                says: Sentence {
                    language,
                    pieces: Vec::new(),
                },
                short: None,
                help: None,
                command: None,
                link: None,
                shows: Vec::new(),
            })
    }

    /// All entries, in the order of their keys.
    pub fn entries(&self) -> impl Iterator<Item = Entry<'a>> {
        let table = *self;
        (0..self.index.len()).filter_map(move |place| table.entry(place))
    }

    /// How much there is, and what it needs.
    pub fn size(&self) -> Size {
        let sentences = self
            .entries()
            .flat_map(|entry| Language::ALL.map(|language| entry.own(language)))
            .flatten()
            .map(|message| {
                (0..4)
                    .filter(|&part| message.pattern(part).is_some())
                    .count()
            })
            .sum();
        Size {
            sentences,
            text: self.text.len(),
            beside: 4 * (self.index.len() + self.code.len()),
        }
    }

    fn key(&self, at: u32) -> Option<&'a str> {
        let at = usize::try_from(at).ok()?;
        self.words(self.number(at)?, self.number(at + 1)?)
    }

    fn number(&self, at: usize) -> Option<u32> {
        self.code.get(at).copied()
    }

    fn words(&self, start: u32, length: u32) -> Option<&'a str> {
        let start = usize::try_from(start).ok()?;
        let length = usize::try_from(length).ok()?;
        self.text.get(start..start.checked_add(length)?)
    }
}

impl<'a> Entry<'a> {
    /// The key.
    pub fn key(&self) -> &'a str {
        u32::try_from(self.at)
            .ok()
            .and_then(|at| self.table.key(at))
            .unwrap_or_default()
    }

    /// A number that the crate with the words has put here for itself.
    pub fn note(&self) -> u32 {
        self.table.number(self.at + 2).unwrap_or_default()
    }

    /// A command for a terminal that belongs to these words. It's the same in every language.
    pub fn command(&self) -> Option<&'a str> {
        self.text_at(4)
    }

    /// The address of a web page that belongs to these words, with `https://`. It's the same in every language.
    pub fn link(&self) -> Option<&'a str> {
        self.text_at(6)
    }

    /// The text whose start and length are these two numbers of the entry.
    fn text_at(&self, place: usize) -> Option<&'a str> {
        let start = self.table.number(self.at + place)?;
        let text = self
            .table
            .words(start, self.table.number(self.at + place + 1)?)?;
        (!text.is_empty()).then_some(text)
    }

    /// The values, in the order in which [`Message::say`] takes them.
    pub fn wants(&self) -> Vec<Wanted<&'a str>> {
        self.read_wants().unwrap_or_default()
    }

    /// Whether this language has all words of this entry.
    pub fn has(&self, language: Language) -> bool {
        self.own(language).is_some()
    }

    /// The words in this language, or in English as a whole if one of them is missing there.
    pub fn message(&self, language: Language) -> Option<Message<'a>> {
        self.own(language).or_else(|| self.own(Language::English))
    }

    fn own(&self, language: Language) -> Option<Message<'a>> {
        let column = Language::ALL.iter().position(|one| *one == language)?;
        let at = self.table.number(self.at + layout::LANGUAGES + column)?;
        (at != 0).then_some(Message {
            language,
            command: self.command(),
            link: self.link(),
            table: self.table,
            at: usize::try_from(at).ok()?,
        })
    }

    fn read_wants(&self) -> Option<Vec<Wanted<&'a str>>> {
        let mut at = self.at + layout::HEAD;
        let mut next = || {
            at += 1;
            self.table.number(at - 1)
        };
        let count = self.table.number(self.at + 3)?;
        let mut wants = Vec::new();
        for _ in 0..count {
            let start = next()?;
            let what = next()?;
            let name = self.table.words(start, what & 0xffff)?;
            let of = (what >> 24) & 0x7f;
            // The same numbers as in `Kind::number`.
            let kind = match (what >> 16) & 0xff {
                0 => Kind::Thing(*Of::ALL.get(usize::try_from(of).ok()?)?),
                1 => Kind::Name,
                2 => Kind::Names,
                3 => Kind::Quote,
                kind @ (4 | 12) => {
                    let words = next()?;
                    let mut options = Vec::new();
                    for _ in 0..words {
                        let start = next()?;
                        options.push(self.table.words(start, next()?)?);
                    }
                    if kind == 4 {
                        Kind::Choice(options)
                    } else {
                        Kind::Choices(options)
                    }
                }
                5 => Kind::Count,
                6 => Kind::Size,
                7 => Kind::Money,
                8 => Kind::Time,
                9 => Kind::Duration,
                10 => Kind::Any,
                11 => Kind::Place,
                13 => Kind::Countdown,
                _ => return None,
            };
            wants.push(Wanted {
                name,
                kind,
                is_optional: what & layout::OPTIONAL != 0,
            });
        }
        Some(wants)
    }
}

impl Message<'_> {
    /// Reads only the main text, with which values were shown or selected exactly in that text.
    pub fn primary(&self, values: &[Option<Filling>]) -> Option<(Sentence, Vec<bool>)> {
        self.exactly(0, values)
    }

    /// The same for the form that stands alone, which only a text for a window of the system has.
    pub fn alone(&self, values: &[Option<Filling>]) -> Option<(Sentence, Vec<bool>)> {
        self.exactly(3, values)
    }

    fn exactly(&self, part: usize, values: &[Option<Filling>]) -> Option<(Sentence, Vec<bool>)> {
        let mut shows = vec![false; values.len()];
        let sentence = self.lay(self.pattern(part)?, values, &mut shows, true)?;
        Some((sentence, shows))
    }

    fn lay(
        &self,
        pattern: &[u32],
        values: &[Option<Filling>],
        shows: &mut [bool],
        exact_shows: bool,
    ) -> Option<Sentence> {
        let mut laid = Laid {
            table: self.table,
            language: self.language,
            values,
            shows,
            pieces: Vec::new(),
            is_beside_unnamed: false,
            exact_shows,
        };
        laid.lay(pattern, 0)?;
        let mut pieces = laid.pieces;
        self.language.close_up(&mut pieces);
        Some(Sentence {
            language: self.language,
            pieces,
        })
    }

    /// The words with these values in their places, in the order of [`Entry::wants`]. `None` if one of the sentences needs a value
    /// that isn't there: a sentence never has a hole.
    pub fn say(&self, values: &[Option<Filling>]) -> Option<Said> {
        let mut shows = vec![false; values.len()];
        let mut part = |part| match self.pattern(part) {
            None => Some(None),
            Some(pattern) => Some(Some(self.lay(pattern, values, &mut shows, false)?)),
        };
        let says = part(0)??;
        let short = part(1)?;
        let help = part(2)?;
        Some(Said {
            says,
            short,
            help,
            command: self.command.map(str::to_owned),
            link: self.link.map(str::to_owned),
            shows,
        })
    }

    fn pattern(&self, part: usize) -> Option<&[u32]> {
        let mut rest = self.table.code.get(self.at..)?;
        for _ in 0..part {
            let (length, behind) = rest.split_first()?;
            rest = behind.get(usize::try_from(*length).ok()?..)?;
        }
        let (length, behind) = rest.split_first()?;
        let pattern = behind.get(..usize::try_from(*length).ok()?)?;
        (!pattern.is_empty()).then_some(pattern)
    }
}

struct Laid<'a> {
    table: Table<'a>,
    language: Language,
    values: &'a [Option<Filling>],
    shows: &'a mut [bool],
    pieces: Vec<Piece>,
    /// The next words stand beside the app's own words for something without a name. In Chinese some of these end in Latin letters and
    /// some don't: "这个 Fonso", "这段聊天". So a sentence leaves out the space beside them, and it's put in where it belongs.
    is_beside_unnamed: bool,
    exact_shows: bool,
}

impl Laid<'_> {
    fn lay(&mut self, mut pattern: &[u32], depth: usize) -> Option<()> {
        if depth > layout::DEEPEST {
            return None;
        }
        while let Some((&step, behind)) = pattern.split_first() {
            pattern = behind;
            let rest = step & layout::REST;
            match step >> layout::STEP {
                layout::WORDS => {
                    let (&start, behind) = pattern.split_first()?;
                    pattern = behind;
                    self.add_words(self.table.words(start, rest)?);
                }
                layout::VALUE => {
                    let which = usize::try_from(rest & 0xffff).ok()?;
                    self.add_value(which, rest >> layout::FORM)?;
                }
                layout::CHOOSE => pattern = self.choose(pattern, rest, depth)?,
                layout::CHOICES => pattern = self.choices(pattern, rest)?,
                _ => return None,
            }
        }
        Some(())
    }

    /// Lays the branch that fits the value, and gives back what comes behind all branches.
    fn choose<'p>(&mut self, mut pattern: &'p [u32], rest: u32, depth: usize) -> Option<&'p [u32]> {
        let which = usize::try_from(rest & 0xffff).ok()?;
        let value = self.values.get(which)?.as_ref();
        let mut taken = None;
        for _ in 0..rest >> layout::BRANCHES {
            let (&head, behind) = pattern.split_first()?;
            pattern = behind;
            let picks = value.map(|value| &value.picks);
            let kind = head >> layout::STEP;
            let fits = match kind {
                layout::OTHER => value.is_some(),
                layout::MISSING => value.is_none(),
                layout::UNNAMED => matches!(picks, Some(Picks::Unnamed { .. })),
                layout::HERE => matches!(picks, Some(Picks::Here)),
                layout::ONE => self.has_plural(picks, Plural::One),
                layout::MANY => self.has_plural(picks, Plural::Many),
                layout::EXACT => {
                    let (&number, behind) = pattern.split_first()?;
                    pattern = behind;
                    matches!(picks, Some(&Picks::Count(count) | &Picks::Choices { total: count, .. }) if count == u64::from(number))
                }
                layout::WORD => {
                    let (&start, behind) = pattern.split_first()?;
                    let (&length, behind) = behind.split_first()?;
                    pattern = behind;
                    let word = self.table.words(start, length)?;
                    matches!(picks, Some(Picks::Word(picked)) if picked == word)
                }
                _ => return None,
            };
            let length = usize::try_from(head & layout::REST).ok()?;
            let branch = pattern.get(..length)?;
            pattern = pattern.get(length..)?;
            if fits && taken.is_none() {
                taken = Some(branch);
                if self.exact_shows
                    && (kind == layout::WORD
                        || kind == layout::EXACT
                            && value.is_some_and(|value| {
                                matches!(value.pieces.as_slice(), [Piece::Count(_)])
                            }))
                {
                    *self.shows.get_mut(which)? = true;
                }
            }
        }
        self.lay(taken?, depth + 1)?;
        Some(pattern)
    }

    fn has_plural(&self, picks: Option<&Picks>, plural: Plural) -> bool {
        matches!(picks, Some(&Picks::Count(count) | &Picks::Choices { total: count, .. }) if self.language.plural(count) == plural)
    }

    fn choices<'p>(&mut self, pattern: &'p [u32], rest: u32) -> Option<&'p [u32]> {
        let which = usize::try_from(rest).ok()?;
        let (&len, choices) = pattern.split_first()?;
        let len = usize::try_from(len).ok()?.checked_mul(2)?;
        let options = choices.get(..len)?;
        let Picks::Choices { words, total } = &self.values.get(which)?.as_ref()?.picks else {
            return None;
        };
        let more = total.checked_sub(u64::try_from(words.len()).ok()?)?;
        let (last, _) = words.split_last()?;
        let table = self.table;
        let translated = |word: usize| {
            let at = word.checked_mul(2)?;
            table.words(*options.get(at)?, *options.get(at.checked_add(1)?)?)
        };
        let (before_last, before) = self.language.between_names(translated(*last)?);
        for (at, word) in words.iter().enumerate() {
            if at != 0 {
                let join = if at + 1 == words.len() && more == 0 {
                    before_last
                } else {
                    before
                };
                let left = translated(*words.get(at.checked_sub(1)?)?)?;
                self.add_words(&self.language.beside_names(left, join, translated(*word)?));
            }
            self.add_words(translated(*word)?);
        }
        if more != 0 {
            let (before, after) = self.language.more_words(more);
            self.add_words(&self.language.beside_names(translated(*last)?, before, ""));
            self.pieces.push(Piece::Count(more));
            self.add_words(after);
        }
        *self.shows.get_mut(which)? = true;
        choices.get(len..)
    }

    fn add_value(&mut self, which: usize, form: u32) -> Option<()> {
        let values = self.values;
        let value = values.get(which)?.as_ref()?;
        if value.pieces.is_empty() {
            return None;
        }
        match (form, value.pieces.as_slice()) {
            (0, [Piece::Countdown { .. }]) => return None,
            (3, [Piece::Countdown { .. }]) | (1 | 2, [Piece::Time { .. }]) | (0, _) => {}
            _ => return None,
        }
        if let Some(shows) = self.shows.get_mut(which) {
            *shows = true;
        }
        let unnamed = match &value.picks {
            Picks::Unnamed { at_start } => Some(at_start),
            _ => None,
        };
        self.is_beside_unnamed = unnamed.is_some();
        if let Some(at_start) = unnamed
            && self.is_at_start()
        {
            self.add_words(at_start);
        } else {
            for piece in &value.pieces {
                match piece {
                    Piece::Words(words) => self.add_words(words),
                    Piece::Time { at, .. } if form != 0 => self.pieces.push(Piece::Time {
                        at: *at,
                        form: match form {
                            1 => TimeForm::Day,
                            _ => TimeForm::Left,
                        },
                    }),
                    _ => self.pieces.push(piece.clone()),
                }
            }
        }
        self.is_beside_unnamed = unnamed.is_some();
        Some(())
    }

    /// Words beside words are one piece.
    fn add_words(&mut self, words: &str) {
        let is_beside_unnamed = std::mem::take(&mut self.is_beside_unnamed);
        if let Some(Piece::Words(before)) = self.pieces.last_mut() {
            if is_beside_unnamed && self.language.wants_a_space(before, words) {
                before.push(' ');
            }
            before.push_str(words);
        } else {
            self.pieces.push(Piece::Words(words.to_owned()));
        }
    }

    fn is_at_start(&self) -> bool {
        match self.pieces.last() {
            None => true,
            Some(Piece::Words(before)) => before
                .trim_end()
                .ends_with(['.', '!', '?', '…', '。', '！', '？']),
            Some(_) => false,
        }
    }
}
