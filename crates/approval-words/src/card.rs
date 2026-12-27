//! Selects the card's words for the texts that really stand on this view.

use std::{collections::BTreeMap, sync::Arc};

use card_words::{Reader, Text};
use phone_approval::{
    At, CardText, Change, Check, CheckAbout, GlanceLine, GlanceReading, PageReading, Silence,
};
use sentences::{Filling, Language, Of, Piece, Sentence};

use crate::{App, OptionWords, parts};

/// The texts of the card that this view shows, in one language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardSays {
    /// What language a screen reader should use for the card's sentences.
    pub language: Language,
    texts: BTreeMap<Arc<str>, Text>,
}

impl CardSays {
    /// The text at the path held in `phone_approval::At::Card`. An `AsWritten` text stays as filed.
    pub fn get(&self, path: &str) -> Option<&Text> {
        self.texts.get(path)
    }

    /// Every path that this view shows, with its text.
    pub fn all(&self) -> impl Iterator<Item = (&str, &Text)> {
        self.texts.iter().map(|(path, text)| (path.as_ref(), text))
    }

    fn for_text(&self, text: &CardText) -> Option<&Text> {
        let At::Card(path) = &text.at else {
            return None;
        };
        self.get(path)
    }
}

impl card_words::ReaderNames for App<'_> {
    fn name(&self, of: Of, id: &str) -> Option<String> {
        match of {
            Of::Computer => (self.computer)(id),
            Of::Fonso => (self.fonso)(id),
            Of::Project => (self.project)(id),
            Of::Workspace => (self.workspace)(id),
            Of::Provider => (self.provider)(id),
            _ => None,
        }
    }
}

fn read<'a>(
    served: Option<&phone_approval::Served>,
    texts: impl IntoIterator<Item = &'a CardText>,
    lang: Language,
    app: &App<'_>,
) -> Option<CardSays> {
    let served = served?;
    let reader = Reader {
        language: lang,
        names: app,
    };
    let words = card_words::read(
        served.card(),
        served.filed_by().unwrap_or_default(),
        &reader,
    )?;
    let mut shown = BTreeMap::new();
    for text in texts {
        match &text.at {
            At::Piece => return None,
            At::AsWritten => {}
            At::Card(path) => {
                shown.insert(path.clone(), words.get(path)?.clone());
            }
        }
    }
    (!shown.is_empty()).then_some(CardSays {
        language: words.language,
        texts: shown,
    })
}

pub(crate) fn for_page(
    reading: &PageReading<'_>,
    uses_card_question: bool,
    options: &[OptionWords],
    lang: Language,
    app: &App<'_>,
) -> Option<CardSays> {
    let page = reading.page();
    let mut texts = Vec::new();
    if let Some(what) = &page.what {
        if uses_card_question {
            texts.extend(what.title.iter().chain(&what.prompt));
        }
        texts.extend(what.target.iter().map(|target| &target.label));
        texts.extend(what.command.iter().flat_map(|command| &command.note));
        texts.extend(&what.note);
        texts.extend(&what.warnings);
        for row in what.facts.iter().chain(&what.capabilities) {
            texts.extend([&row.label, &row.value]);
        }
        for part in [&what.explanation, &what.changes, &what.preview]
            .into_iter()
            .flatten()
        {
            texts.extend([&part.label, &part.text]);
        }
        if let Some(comparison) = &what.comparison {
            texts.push(&comparison.against);
            texts.extend(&comparison.note);
            for row in &comparison.rows {
                texts.push(&row.label);
                match &row.change {
                    Change::Changed { before, after } => texts.extend(before.iter().chain([after])),
                    Change::Added(text) | Change::Removed(text) => texts.push(text),
                    Change::Other(all) => texts.extend(all),
                }
            }
        }
        if let Some(dry) = &what.dry_run {
            texts.push(&dry.summary);
            texts.extend(dry.would.iter().chain(&dry.problems));
        }
        texts.extend(what.field.iter().map(|field| &field.label));
        texts.extend(what.media.iter().map(|media| &media.output));
    }
    if let Silence::Option(text) | Silence::Words(text) = &page.silence {
        texts.push(text);
    }
    for section in &page.sections {
        texts.push(&section.section.label);
        for row in &section.section.options {
            texts.push(&row.title);
            texts.extend(&row.detail);
        }
    }
    for (option, app_words) in page.options.iter().zip(options) {
        if app_words.title.is_none() {
            texts.push(&option.label);
        }
        texts.extend(&option.detail);
    }
    texts.extend(page.text.iter().map(|text| &text.label));
    read(reading.served(), texts, lang, app)
}

pub(crate) fn for_glance(
    reading: &GlanceReading,
    lang: Language,
    app: &App<'_>,
) -> Option<CardSays> {
    let (GlanceLine::Question(text) | GlanceLine::Media { output: text, .. }) =
        &reading.glance().line
    else {
        return None;
    };
    read(reading.served(), [text], lang, app)
}

/// What stands on the system's window for this check. Only if the page still shows the card that was tapped: the window is about that one.
pub(crate) fn for_check(
    reading: &PageReading<'_>,
    check: &Check,
    lang: Language,
    app: &App<'_>,
) -> Option<CardSays> {
    let page = reading.page();
    let what = page.what.as_deref()?;
    let mut texts = Vec::new();
    if let Some(media) = &what.media {
        texts.push(&media.output);
    }
    if check.about == CheckAbout::TheCard && !check.question.text.is_empty() {
        let mut questions = what.title.iter().chain(&what.prompt);
        texts.push(questions.find(|text| **text == check.question)?);
    }
    if !check.option.text.is_empty() {
        let mut labels = page.options.iter().map(|option| &option.label);
        texts.push(labels.find(|label| **label == check.option)?);
    }
    read(reading.served(), texts, lang, app)
}

/// A card label sometimes also fills a place in a sentence of the app. Keep the translated pieces, including their names and values.
pub(crate) fn translated(card: Option<&CardSays>, text: &CardText) -> Option<Filling> {
    sentence(card, text).map(Filling::words)
}

/// A text of the card as one sentence, for a place that has room for no more.
pub(crate) fn sentence(card: Option<&CardSays>, text: &CardText) -> Option<Sentence> {
    let card = card?;
    let Text::Ours(paragraphs) = card.for_text(text)? else {
        return None;
    };
    let mut pieces = Vec::new();
    for (i, paragraph) in paragraphs.iter().enumerate() {
        for (j, line) in paragraph.lines.iter().enumerate() {
            if i != 0 || j != 0 {
                pieces.push(Piece::Words(" ".into()));
            }
            pieces.extend(line.pieces.iter().cloned());
        }
    }
    Some(Sentence {
        language: card.language,
        pieces,
    })
}

pub(crate) fn quoted(card: Option<&CardSays>, text: &CardText, lang: Language) -> Option<Filling> {
    translated(card, text).or_else(|| parts::quoted(lang, Some(&text.text)))
}

pub(crate) fn named(card: Option<&CardSays>, text: &CardText) -> Option<Filling> {
    translated(card, text).or_else(|| parts::name(Some(&text.text), Of::Other, None))
}
