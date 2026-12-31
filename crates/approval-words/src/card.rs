//! Selects the card's words for the texts that really stand on this view.

use std::{collections::BTreeMap, sync::Arc};

use card_words::{Paragraph, Reader, Text};
use phone_approval::{
    At, CardText, Change, Check, CheckAbout, GlanceLine, GlanceReading, PageReading, Silence, What,
};
use sentences::{Filling, Language, Of, Piece, Sentence};

use crate::{App, OptionWords, parts};

/// The texts of the card that this view shows, in one language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardSays {
    /// What language a screen reader should use for the card's sentences.
    pub language: Language,
    texts: BTreeMap<Arc<str>, Text>,
    /// What the filer says about the text that the person opens, each as one sentence.
    pub(crate) notes: Vec<Sentence>,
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

    pub(crate) fn for_text(&self, text: &CardText) -> Option<&Text> {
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
    has_text_to_open: bool,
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
    let notes = (0..)
        .map_while(|at| words.preview_note(at).filter(|_| has_text_to_open))
        .filter_map(|note| joined(words.language, note));
    let notes = notes.collect();
    (!shown.is_empty()).then_some(CardSays {
        language: words.language,
        texts: shown,
        notes,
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
        if app_words.in_folder_choice {
            continue;
        }
        if app_words.title.is_none() {
            texts.push(&option.label);
        }
        texts.extend(&option.detail);
    }
    texts.extend(page.text.iter().map(|text| &text.label));
    read(reading.served(), texts, page.text.is_some(), lang, app)
        .or_else(|| everything_in_english(reading, app))
}

/// English normally uses the filed words. For a wildcard only the typed Everything phrase can stand in for the pattern,
/// so draw the phrase itself rather than letting an unrelated filed value hide what the yes would allow.
fn everything_in_english(reading: &PageReading<'_>, app: &App<'_>) -> Option<CardSays> {
    let What {
        tool: Some(tool),
        facts,
        ..
    } = reading.page().what.as_deref()?
    else {
        return None;
    };
    if !tool.has_lasting_yes
        || !tool
            .covers
            .as_ref()
            .is_some_and(|pattern| matches!(pattern.text.as_str(), "*" | "**"))
    {
        return None;
    }
    let mut paths = facts
        .iter()
        .filter_map(|row| everything_path(reading, &row.value))
        .peekable();
    paths.peek()?;
    let language = Language::English;
    let phrase = cause_words::phrase(
        &cause_words::Phrase::new("everything"),
        "cingulate",
        None,
        &Reader {
            language,
            names: app,
        },
    )
    .ok()?;
    let text = Text::Ours(vec![Paragraph {
        lines: vec![phrase],
    }]);
    Some(CardSays {
        language,
        texts: paths.map(|path| (path.clone(), text.clone())).collect(),
        notes: Vec::new(),
    })
}

pub(crate) fn everything_path<'a>(
    reading: &PageReading<'_>,
    source: &'a CardText,
) -> Option<&'a Arc<str>> {
    let At::Card(path) = &source.at else {
        return None;
    };
    let served = reading.served()?;
    let phrase = served
        .card()
        .pointer(&format!("/words/{path}"))?
        .as_object()?;
    let module = match phrase.get("module") {
        Some(module) => module.as_str(),
        None => served.filed_by(),
    };
    (module == Some("cingulate")
        && phrase.get("code").and_then(|code| code.as_str()) == Some("everything")
        && phrase
            .keys()
            .all(|key| matches!(key.as_str(), "module" | "code" | "values"))
        && phrase
            .get("values")
            .is_none_or(|values| values.as_object().is_some_and(|values| values.is_empty())))
    .then_some(path)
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
    read(reading.served(), [text], false, lang, app)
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
    read(reading.served(), texts, false, lang, app)
}

/// A card label sometimes also fills a place in a sentence of the app. Keep the translated pieces, including their names and values.
pub(crate) fn translated(card: Option<&CardSays>, text: &CardText) -> Option<Filling> {
    sentence(card, text).map(Filling::words)
}

/// A text of the card as one sentence, for a place that has room for no more.
pub(crate) fn sentence(card: Option<&CardSays>, text: &CardText) -> Option<Sentence> {
    let card = card?;
    joined(card.language, card.for_text(text)?)
}

fn joined(language: Language, text: &Text) -> Option<Sentence> {
    let Text::Ours(paragraphs) = text else {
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
    Some(Sentence { language, pieces })
}

pub(crate) fn quoted(card: Option<&CardSays>, text: &CardText, lang: Language) -> Option<Filling> {
    translated(card, text).or_else(|| parts::quoted(lang, Some(&text.text)))
}

pub(crate) fn named(card: Option<&CardSays>, text: &CardText) -> Option<Filling> {
    translated(card, text).or_else(|| parts::name(Some(&text.text), Of::Other, None))
}
