//! What fills a place in a sentence.

use crate::{Language, Millis, Of, Piece, Sentence, TimeForm, outside};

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
    /// It has no name, and a neutral word stands for it. This is the same word at the beginning of a sentence.
    Unnamed {
        at_start: String,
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
    pub fn name(text: &str, of: Of, id: Option<&str>) -> Option<Self> {
        let id = id.map(str::to_owned);
        Some(Self::of(Piece::Name {
            text: outside(text)?,
            of,
            id,
        }))
    }

    /// Several names with the language's words between them: "A, B and C". Names that can't be seen are left out, and `None`
    /// comes if none is left. The sentence can choose its form by their number.
    pub fn names<'a>(
        language: Language,
        names: impl IntoIterator<Item = &'a str>,
        of: Of,
    ) -> Option<Self> {
        Self::row(language, names, of, true)
    }

    /// The beginning of a longer list, for a sentence that goes on with "and 3 more": "A, B".
    pub fn first_names<'a>(
        language: Language,
        names: impl IntoIterator<Item = &'a str>,
        of: Of,
    ) -> Option<Self> {
        Self::row(language, names, of, false)
    }

    fn row<'a>(
        language: Language,
        names: impl IntoIterator<Item = &'a str>,
        of: Of,
        is_whole: bool,
    ) -> Option<Self> {
        let names: Vec<String> = names.into_iter().filter_map(outside).collect();
        let (last, others) = names.split_last()?;
        let (before_last, before) = language.between_names(last);
        let before_last = if is_whole { before_last } else { before };
        let mut pieces = Vec::with_capacity(names.len() * 2);
        for (at, name) in names.iter().enumerate() {
            if at > 0 {
                let between = if at == others.len() {
                    before_last
                } else {
                    before
                };
                pieces.push(Piece::Words(between.to_owned()));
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
                _ => ch,
            })
            .collect();
        Some(Self::of(Piece::Quote {
            text,
            from: from.and_then(outside),
        }))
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
                at_start: at_start.to_owned(),
            },
        }
    }

    /// A whole number, which also picks the plural form.
    pub fn count(count: u64) -> Self {
        Self::of(Piece::Count(count)).counting(count)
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
