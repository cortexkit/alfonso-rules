//! What the asking Fonso did with a question's documents that the person hasn't seen yet: it answered their notes on one, or replaced one.
//!
//! The question's card in every list and the document's own row both say so, until the person has opened the document on this device.
//!
//! ```
//! use review_news::{File, News, Review};
//!
//! let reviews = [Review { id: "rv", file: Some("plan"), answered_at: Some(50) }];
//! let plan = File { artifact: "plan", earlier: &[], last_opened: Some("plan") };
//! let news = News::of_file(&plan, &reviews, |_| None);
//! assert!(news.answered && !news.changed);
//! assert!(!News::of_file(&plan, &reviews, |_| Some(50)).answered, "shown already");
//! ```

mod words {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

use sentences::{Filling, Language, Of, Sentence};
use words::news as w;

/// A review on one of the question's documents, as the question's row names it.
#[derive(Clone, Copy, Debug)]
pub struct Review<'a> {
    /// The review's id.
    pub id: &'a str,
    /// The version of the document that the notes are on. A review that was filed together with its question may not name one.
    pub file: Option<&'a str>,
    /// When the Fonso last answered a note, by the computer's clock.
    pub answered_at: Option<i64>,
}

/// One of the question's documents.
#[derive(Clone, Copy, Debug)]
pub struct File<'a> {
    /// The version that stands there now.
    pub artifact: &'a str,
    /// The versions that it replaced. The service names them only when it knows which document took whose place.
    pub earlier: &'a [&'a str],
    /// The version that this device opened last.
    pub last_opened: Option<&'a str>,
}

impl File<'_> {
    /// Whether `artifact` is this document, now or before it was replaced.
    fn is(&self, artifact: &str) -> bool {
        self.artifact == artifact || self.earlier.contains(&artifact)
    }
}

/// What the person hasn't seen yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct News<'a> {
    /// Notes have an answer that this device hasn't shown.
    pub answered: bool,
    /// The version that those notes are on. Nothing for a review that names no document.
    pub on: Option<&'a str>,
    /// The document was replaced since the person read it.
    pub changed: bool,
}

impl<'a> News<'a> {
    /// Of one document. `seen` gives the time of the last answer in that review that this device has shown.
    pub fn of_file(
        file: &File<'a>,
        reviews: &[Review<'a>],
        seen: impl Fn(&str) -> Option<i64>,
    ) -> Self {
        let is_earlier = |id: &str| id != file.artifact && file.is(id);
        let noted = || reviews.iter().filter_map(|review| review.file);
        // Whoever wrote notes has read the version they are on, on this device or on another one.
        let changed = match file.last_opened {
            Some(last) => is_earlier(last),
            None => noted().any(is_earlier) && !noted().any(|on| on == file.artifact),
        };
        let on = reviews
            .iter()
            .filter(|review| is_new(review, &seen))
            .filter_map(|review| review.file)
            .find(|on| file.is(on));
        Self {
            answered: on.is_some(),
            on,
            changed,
        }
    }

    /// Of the whole question: of all its documents, and of a review that belongs to none of them. It may not name one, or one that is gone,
    /// because the Fonso attached another file instead and nobody can say which took its place.
    pub fn of_question(
        files: &[File<'a>],
        reviews: &[Review<'a>],
        seen: impl Fn(&str) -> Option<i64>,
    ) -> Self {
        let start = Self {
            answered: on_none(files, reviews, &seen).is_some(),
            ..Self::default()
        };
        files.iter().fold(start, |all, file| {
            let news = Self::of_file(file, reviews, &seen);
            Self {
                answered: all.answered || news.answered,
                on: all.on.or(news.on),
                changed: all.changed || news.changed,
            }
        })
    }

    /// The line on the question's card, or nothing. A card has one short line for it, so both together are said more briefly.
    pub fn on_card(&self, fonso: &str, language: Language) -> Option<Sentence> {
        let line = match (self.answered, self.changed) {
            (true, true) => w::both,
            (true, false) => w::answered,
            (false, true) => w::changed,
            (false, false) => return None,
        };
        Some(line(language, named(fonso)))
    }

    /// The line below the document that shows `artifact`, or nothing. When the notes are on an earlier version, a press on the line opens
    /// that one: [`Self::on`].
    pub fn on_file(&self, artifact: &str, fonso: &str, language: Language) -> Option<Sentence> {
        let line = match (self.on, self.changed) {
            (Some(on), _) if on == artifact => w::answered,
            (Some(_), _) => w::answered_earlier,
            (None, true) => w::changed,
            (None, false) => return None,
        };
        Some(line(language, named(fonso)))
    }
}

/// The first review with a new answer that belongs to none of the documents. No document's row can say it, so the question's page does.
pub fn on_none<'r, 'a>(
    files: &[File<'_>],
    reviews: &'r [Review<'a>],
    seen: impl Fn(&str) -> Option<i64>,
) -> Option<&'r Review<'a>> {
    let elsewhere = |on: &str| !files.iter().any(|file| file.is(on));
    reviews
        .iter()
        .find(|review| review.file.is_none_or(elsewhere) && is_new(review, &seen))
}

/// The mark beside a document where the Fonso's name has no room.
pub fn mark(language: Language) -> Sentence {
    w::mark(language)
}

fn is_new(review: &Review<'_>, seen: impl Fn(&str) -> Option<i64>) -> bool {
    review
        .answered_at
        .is_some_and(|at| seen(review.id).is_none_or(|shown| shown < at))
}

fn named(fonso: &str) -> Filling {
    Filling::name(fonso, Of::Fonso, None).unwrap_or_else(|| Filling::unnamed("Fonso", "Fonso"))
}
