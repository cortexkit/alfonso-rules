//! Facts a yes would allow that the localized view doesn't name.

use card_words::said::{self, Text};
use phone_approval::{CardText, PageReading};

use sentences::{Language, Sentence};

use crate::{CardSays, CardWording, FolderWords, Shown, card::everything_path, w};

/// Bare values to draw below the question, without shortening or translating them.
///
/// They are the bytes of the card. A sign that nobody can see, or one that turns the direction of the text, is still in them, so draw them
/// the way every other raw text of a card is drawn.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LeftOut {
    /// The heading above them, right below the question. It's there whenever one of the others is.
    ///
    /// "This request also covers" stands there only if the card says nothing of them at all. If it has the short name of a file, its
    /// whole path isn't something further, so then it's "This request covers".
    pub heading: Option<Sentence>,
    /// The command as filed.
    pub command: Option<String>,
    /// The unnamed paths in the card's order.
    pub paths: Vec<String>,
    /// The filed pattern of a lasting yes.
    pub pattern: Option<String>,
}

pub(crate) fn left_out(reading: &PageReading<'_>, drawn: &Shown, language: Language) -> LeftOut {
    let page = reading.page();
    let Some(what) = &page.what else {
        return LeftOut::default();
    };
    let Some(tool) = &what.tool else {
        return LeftOut::default();
    };
    let allowed = said::Allowed {
        command: tool.command.as_ref().map(|one| one.text.as_str()),
        paths: tool.paths.iter().map(|one| one.text.as_str()).collect(),
        pattern: tool
            .covers
            .as_ref()
            .filter(|_| tool.has_lasting_yes)
            .map(|one| one.text.as_str()),
        home: tool.home.as_deref(),
    };
    let mut shown = said::Shown::default();
    let card = drawn.card.as_ref();
    if let Some(question) = &drawn.question {
        shown.question.push(Text::Ours(&question.title));
        shown.question.extend(question.line.iter().map(Text::Ours));
    } else {
        for one in what.title.iter().chain(&what.prompt) {
            filed(&mut shown.question, card, one);
        }
    }
    for row in &what.facts {
        filed(&mut shown.rows, card, &row.value);
        if matches!(
            card.and_then(|card| card.for_text(&row.value)),
            Some(CardWording::Ours(_))
        ) && everything_path(reading, &row.value).is_some()
        {
            shown.rows.push(Text::Everything);
        }
    }
    for (option, words) in page.options.iter().zip(&drawn.options) {
        if words.in_folder_choice {
            continue;
        }
        if let Some(title) = &words.title {
            shown.buttons.push(Text::Ours(title));
        } else {
            filed(&mut shown.buttons, card, &option.label);
        }
        if let Some(detail) = &option.detail {
            filed(&mut shown.buttons, card, detail);
        }
    }
    if let Some(group) = &drawn.folder_choice {
        folders(&mut shown, group);
    }
    let left = said::left_out(&allowed, &shown);
    if left == said::LeftOut::default() {
        return LeftOut::default();
    }
    LeftOut {
        heading: Some(if said::says_a_part(&left, &shown) {
            w::approval::request_covers(language)
        } else {
            w::approval::request_also_covers(language)
        }),
        command: left.command.map(str::to_owned),
        paths: left.paths.into_iter().map(str::to_owned).collect(),
        pattern: left.pattern.map(str::to_owned),
    }
}

fn filed<'a>(texts: &mut Vec<Text<'a>>, card: Option<&'a CardSays>, source: &'a CardText) {
    match card.and_then(|card| card.for_text(source)) {
        Some(CardWording::Ours(paragraphs)) => {
            texts.extend(paragraphs.iter().flat_map(|one| &one.lines).map(Text::Ours));
        }
        _ => texts.push(Text::Filed(&source.text)),
    }
}

fn folders<'a>(shown: &mut said::Shown<'a>, group: &'a FolderWords) {
    shown.buttons.extend([
        Text::Ours(&group.title),
        Text::Ours(&group.covers),
        Text::Ours(&group.button),
    ]);
    // The parts draw the whole path together. Each selectable prefix is named by that path, not by its last part alone.
    shown.buttons.extend(
        group
            .parts
            .iter()
            .filter(|part| part.option.is_some())
            .map(|part| Text::Filed(&part.folder)),
    );
}
