//! What fills a place in a sentence.

use crate::{Language, Millis, Of, Piece, Sentence, TimeForm, outside, outside_up_to};

enum Join {
    All,
    Any,
    First,
}

/// What stands in one place of a sentence, and by what the sentence may choose its form.
///
/// Every text from outside gets in through one of these functions, and each of them cleans it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Filling {
    pub(crate) pieces: Vec<Piece>,
    pub(crate) picks: Picks,
}

/// By what a sentence chooses between its forms.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Picks {
    /// Only by whether it's there.
    Nothing,
    /// By a number: a plural word or exactly this number.
    Count(u64),
    /// By one word of a fixed set.
    Word(String),
    Choices {
        words: Vec<usize>,
        total: u64,
    },
    /// It has no name, and a neutral word stands for it, or it's a list with such a word. At the beginning of a sentence these words
    /// stand in place of the first piece. A list that begins with a name needs none.
    Unnamed {
        at_start: Option<String>,
    },
    /// This very computer, for which each sentence has its own words.
    Here,
}

/// The computer that a sentence is about.
///
/// "On this computer" and "on studio" are often built differently, so a sentence that says it has both forms.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Where {
    /// The computer that the person sits at.
    #[default]
    Here,
    /// Another one: its name from [`Filling::name`], or [`Filling::unnamed`].
    On(Filling),
}

impl Filling {
    /// A name, or `None` if nothing of it can be seen. `id` is what the app can look up; it's never shown.
    /// An address has room for a complete ordinary path or URL, but still goes through the same safety checks.
    pub fn name(text: &str, of: Of, id: Option<&str>) -> Option<Self> {
        let id = id.map(str::to_owned);
        let text = if of == Of::Address {
            outside_up_to(text, 4096)?
        } else {
            outside(text)?
        };
        Some(Self::of(Piece::Name { text, of, id }))
    }

    /// A name followed by a mark that distinguishes it from others with the same name. The whole piece is still one name.
    pub fn name_with_mark(text: &str, mark: &str, of: Of, id: Option<&str>) -> Option<Self> {
        let text = outside(text)?;
        let text = match outside(mark) {
            Some(mark) => format!("{text} · {mark}"),
            None => text,
        };
        Some(Self::of(Piece::Name {
            text,
            of,
            id: id.map(str::to_owned),
        }))
    }

    /// Several names with the language's words between them: "A, B and C". Names that can't be seen are left out, and `None`
    /// comes if none is left. The sentence can choose its form by their number.
    pub fn names<'a>(
        language: Language,
        names: impl IntoIterator<Item = &'a str>,
        of: Of,
    ) -> Option<Self> {
        Self::row(language, names, of, Join::All)
    }

    /// Choices joined with the language's word for “or”; invisible names are left out.
    pub fn alternatives<'a>(
        language: Language,
        names: impl IntoIterator<Item = &'a str>,
        of: Of,
    ) -> Option<Self> {
        Self::row(language, names, of, Join::Any)
    }

    /// The beginning of a longer list, for a sentence that goes on with "and 3 more": "A, B".
    pub fn first_names<'a>(
        language: Language,
        names: impl IntoIterator<Item = &'a str>,
        of: Of,
    ) -> Option<Self> {
        Self::row(language, names, of, Join::First)
    }

    /// A list of names that already carry their identities, and how many names were left out. A neutral word from
    /// [`Filling::unnamed`] can stand where the app doesn't know a name. The sentence then takes its form for something without a name,
    /// because the word that stands for it may not fit where a list of names does.
    pub fn named_list(language: Language, names: Vec<Self>, more: u64) -> Option<Self> {
        let (last, others) = names.split_last()?;
        let [Piece::Name { text, .. } | Piece::Words(text)] = last.pieces() else {
            return None;
        };
        let (before_last, before) = language.between_names(text);
        let last_index = others.len();
        let at_start = names.first().and_then(|first| match &first.picks {
            Picks::Unnamed { at_start } => at_start.clone(),
            _ => None,
        });
        let has_unnamed = names.iter().any(Self::is_unnamed);
        let mut pieces: Vec<Piece> = Vec::new();
        for (at, name) in names.into_iter().enumerate() {
            if at > 0 {
                let join = if at == last_index && more == 0 {
                    before_last
                } else {
                    before
                };
                let (left, right) = (
                    pieces.last().map_or("", text_of),
                    name.pieces.first().map_or("", text_of),
                );
                pieces.push(Piece::Words(language.beside_names(left, join, right)));
            }
            pieces.extend(name.pieces);
        }
        let mut list = Self::end_list(language, pieces, last_index, more);
        if has_unnamed {
            list.picks = Picks::Unnamed { at_start };
        }
        Some(list)
    }

    /// Whether a neutral word stands in it for something that has no name.
    pub const fn is_unnamed(&self) -> bool {
        matches!(self.picks, Picks::Unnamed { .. })
    }

    fn row<'a>(
        language: Language,
        names: impl IntoIterator<Item = &'a str>,
        of: Of,
        join: Join,
    ) -> Option<Self> {
        let names: Vec<String> = names.into_iter().filter_map(outside).collect();
        let (last, others) = names.split_last()?;
        let (before_last, before) = language.between_names(last);
        let before_last = match join {
            Join::All => before_last,
            Join::Any => language.or_before(last),
            Join::First => before,
        };
        let mut pieces: Vec<Piece> = Vec::with_capacity(names.len() * 2);
        for (at, name) in names.iter().enumerate() {
            if at > 0 {
                let between = if at == others.len() {
                    before_last
                } else {
                    before
                };
                let left = pieces.last().map_or("", text_of);
                pieces.push(Piece::Words(language.beside_names(left, between, name)));
            }
            pieces.push(Piece::Name {
                text: name.clone(),
                of,
                id: None,
            });
        }
        Some(Self {
            pieces,
            picks: Picks::Count(names.len() as u64),
        })
    }

    /// Words from outside, for a place between quotation marks; `None` if nothing of them can be seen.
    ///
    /// A mark in them that is the same as the sentence's own marks becomes the mark for a quote inside of a quote. So the quote
    /// ends where the sentence ends it, also where an app or a screen reader has only the plain text.
    pub fn quote(language: Language, text: &str, from: Option<&str>) -> Option<Self> {
        let marks = language.quotes();
        let text = outside(text)?
            .chars()
            .map(|ch| match ch {
                _ if ch == marks.open => marks.inner_open,
                _ if ch == marks.close => marks.inner_close,
                '‹' if language == Language::English => marks.inner_open,
                '›' if language == Language::English => marks.inner_close,
                _ => ch,
            })
            .collect();
        Some(Self::of(Piece::Quote {
            text,
            from: from.and_then(outside),
        }))
    }

    /// Several quotes with the language's marks and joining words: “A”, “B” and “C”. Unreadable quotes are left out.
    pub fn quotes<'a>(
        language: Language,
        quotes: impl IntoIterator<Item = &'a str>,
    ) -> Option<Self> {
        Self::quote_row(language, quotes, 0)
    }

    /// The beginning of a longer row, with the number left out: “A”, “B” and 3 more.
    pub fn first_quotes<'a>(
        language: Language,
        quotes: impl IntoIterator<Item = &'a str>,
        more: u64,
    ) -> Option<Self> {
        Self::quote_row(language, quotes, more)
    }

    fn quote_row<'a>(
        language: Language,
        quotes: impl IntoIterator<Item = &'a str>,
        more: u64,
    ) -> Option<Self> {
        let quotes: Vec<_> = quotes
            .into_iter()
            .filter_map(|text| Self::quote(language, text, None))
            .collect();
        let (last, others) = quotes.split_last()?;
        let [Piece::Quote { text, .. }] = last.pieces() else {
            return None;
        };
        let (before_last, before) = language.between_names(text);
        let last_index = others.len();
        let marks = language.quotes();
        let space = if language == Language::French {
            "\u{202f}"
        } else {
            ""
        };
        let mut pieces = Vec::new();
        let mut words = format!("{}{space}", marks.open);
        for (at, quote) in quotes.into_iter().enumerate() {
            pieces.push(Piece::Words(std::mem::take(&mut words)));
            pieces.extend(quote.pieces);
            words = format!("{space}{}", marks.close);
            if at < last_index {
                words.push_str(if at + 1 == last_index && more == 0 {
                    before_last
                } else {
                    before
                });
                words.push(marks.open);
                words.push_str(space);
            }
        }
        pieces.push(Piece::Words(words));
        Some(Self::end_list(language, pieces, last_index, more))
    }

    fn end_list(language: Language, mut pieces: Vec<Piece>, last_index: usize, more: u64) -> Self {
        if more != 0 {
            let (before, after) = language.more_words(more);
            let before = language.beside_names(pieces.last().map_or("", text_of), before, "");
            if let Some(Piece::Words(words)) = pieces.last_mut() {
                words.push_str(&before);
            } else {
                pieces.push(Piece::Words(before));
            }
            pieces.push(Piece::Count(more));
            if !after.is_empty() {
                pieces.push(Piece::Words(after.to_owned()));
            }
        }
        Self {
            pieces,
            picks: Picks::Count((last_index as u64 + 1).saturating_add(more)),
        }
    }

    /// The app's own words, from another sentence.
    pub fn words(sentence: Sentence) -> Self {
        Self {
            pieces: sentence.pieces,
            picks: Picks::Nothing,
        }
    }

    /// A neutral word for something that has no name here, such as "a computer". `at_start` is the same at the beginning of a
    /// sentence. Both are the app's own words.
    pub fn unnamed(words: &str, at_start: &str) -> Self {
        Self {
            pieces: vec![Piece::Words(words.to_owned())],
            picks: Picks::Unnamed {
                at_start: Some(at_start.to_owned()),
            },
        }
    }

    /// A whole number, which also picks the plural form.
    pub fn count(count: u64) -> Self {
        Self::of(Piece::Count(count)).counting(count)
    }

    /// The digits of a whole number, grouped as the language does it. For a number that is larger than any type here, or that's only
    /// a part of what is shown, such as the whole dollars of an amount. `None` if anything else than digits is in it.
    pub fn grouped(digits: &str, language: Language) -> Option<Self> {
        let is_number = !digits.is_empty() && digits.bytes().all(|one| one.is_ascii_digit());
        // The app's own words: the door for text from outside would make an ordinary space of the narrow one in "1 234" in French.
        is_number.then(|| Self::of(Piece::Words(language.grouped(digits))))
    }

    /// Bytes.
    pub fn size(bytes: u64) -> Self {
        Self::of(Piece::Size(bytes))
    }

    /// An amount in billionths of the currency's unit; `None` if the currency isn't three capital letters.
    pub fn money(nanos: u64, currency: &str) -> Option<Self> {
        let is_currency =
            currency.len() == 3 && currency.bytes().all(|byte| byte.is_ascii_uppercase());
        is_currency.then(|| {
            Self::of(Piece::Money {
                nanos,
                currency: currency.to_owned(),
            })
        })
    }

    /// A moment. The sentence says whether it shows the time, only the day, or how long it is until then.
    pub fn time(at: Millis) -> Self {
        Self::of(Piece::Time {
            at,
            form: TimeForm::Moment,
        })
    }

    /// The time of day of a moment, for a sentence that names the day in its own words.
    pub fn clock(at: Millis) -> Self {
        Self::of(Piece::Time {
            at,
            form: TimeForm::Clock,
        })
    }

    /// The deadline on the app's steady clock. The app shows how long is left before that deadline.
    pub fn countdown(until: Millis) -> Self {
        Self::of(Piece::Countdown { until })
    }

    /// How long something takes.
    pub fn duration(millis: Millis) -> Self {
        Self::of(Piece::Duration(millis))
    }

    /// The computer that a sentence is about.
    pub fn place(place: Where) -> Self {
        match place {
            Where::Here => Self {
                pieces: Vec::new(),
                picks: Picks::Here,
            },
            Where::On(name) => name,
        }
    }

    /// One word of a fixed set. The sentence chooses by it and never shows it.
    pub fn choice(word: &str) -> Self {
        Self {
            pieces: Vec::new(),
            picks: Picks::Word(word.to_owned()),
        }
    }

    /// A set of words as indices into the list's options, in the order to show them.
    /// `total` includes words left out of the list.
    pub fn choices(words: Vec<usize>, total: u64) -> Self {
        Self {
            pieces: Vec::new(),
            picks: Picks::Choices { words, total },
        }
    }

    /// The same filling, with a number by which the sentence chooses its form: "A and B **are**", "A **is**".
    #[must_use]
    pub fn counting(mut self, count: u64) -> Self {
        self.picks = Picks::Count(count);
        self
    }

    /// What it puts into its place.
    pub fn pieces(&self) -> &[Piece] {
        &self.pieces
    }

    fn of(piece: Piece) -> Self {
        Self {
            pieces: vec![piece],
            picks: Picks::Nothing,
        }
    }
}

/// What a name or a word shows, to see which letters stand beside each other.
fn text_of(piece: &Piece) -> &str {
    match piece {
        Piece::Name { text, .. } | Piece::Quote { text, .. } | Piece::Words(text) => text,
        _ => "",
    }
}
