//! A phrase has no fallback and may not alter a value to make it fit.

use cortexkit_causes::{Phrase, Value};
use sentences::{Filling, Kind, Language, Of, Sentence, Where, outside};

use crate::{
    Reader, fill, is_module, known_name,
    listed::{COMPANY, Note, PROVIDER},
    table,
};

/// Why an exact phrase could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PhraseProblem {
    /// There is no phrase with this module and code.
    Unknown,
    /// The phrase isn't translated into the requested language.
    Untranslated,
    /// The value is absent, unlisted, or doesn't have its listed form.
    Value(String),
    /// Showing the value would change its text.
    Changed(String),
    /// A supplied optional value didn't take part in the sentence.
    Unused(String),
}

/// Reads a phrase with no English fallback and no cleaning that changes a value.
///
/// `on` is the computer that sent it, for a text that says "this computer". Without one such a phrase can't be read.
pub fn phrase(
    phrase: &Phrase,
    filed_by: &str,
    on: Option<&Where>,
    reader: &Reader<'_>,
) -> Result<Sentence, PhraseProblem> {
    render(phrase, filed_by, on, reader, Form::Any)
}

/// What a window of the operating system says about a yes, where the system puts it into a sentence of its own. macOS does: "CortexKit is
/// trying to **allow the change of 3 settings**." For Windows and polkit, where the text stands alone, take [`system_question`].
///
/// The reader's language is the system's, not the app's. Only phrases listed as `system_reason` are accepted, and nothing is made to fit:
/// if a value would change, a sent one isn't used, or the language lacks the phrase, it's `None`. Then show the English that came along.
/// A window of the operating system is on the computer that asks, so it always uses the `[here]` wording.
///
/// The filed English is the English of this form, on every system. So whoever compares reads this one in English and compares it letter
/// for letter. If a system has room for only so many characters and this is longer, show that English and never cut a text.
pub fn system_reason(phrase: &Phrase, filed_by: &str, system: &Reader<'_>) -> Option<Sentence> {
    render(phrase, filed_by, Some(&Where::Here), system, Form::Reason).ok()
}

/// The same as [`system_reason`] where the text stands alone, as in Windows Hello and with polkit on Linux: "Allow the change of
/// 3 settings?"
///
/// It's as strict, has the same values and uses the same `[here]` wording. **Don't compare this form with the English that came along,**
/// also not in English: that one is the English of [`system_reason`]. If this form is `None`, or longer than the system has room for,
/// show that English and never cut a text.
pub fn system_question(phrase: &Phrase, filed_by: &str, system: &Reader<'_>) -> Option<Sentence> {
    render(phrase, filed_by, Some(&Where::Here), system, Form::Question).ok()
}

/// Which form of which phrases is read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Form {
    /// The first form of any phrase.
    Any,
    /// The first form, only of a phrase for a window of the system.
    Reason,
    /// The form of such a phrase that stands alone.
    Question,
}

fn render(
    phrase: &Phrase,
    filed_by: &str,
    on: Option<&Where>,
    reader: &Reader<'_>,
    form: Form,
) -> Result<Sentence, PhraseProblem> {
    // The sample mail phrases are only built when the test catalog is enabled.
    let module = phrase.module.as_deref().unwrap_or(filed_by);
    let module = if cfg!(feature = "example")
        && module == "sample-mail"
        && phrase.code == "wants_to_send_email"
    {
        "example"
    } else {
        module
    };
    if !is_module(module) || phrase.code.len() > cortexkit_causes::MAX_CODE_CHARS {
        return Err(PhraseProblem::Unknown);
    }
    let entry = table()
        .find(&format!("{module}/{}", phrase.code))
        .ok_or(PhraseProblem::Unknown)?;
    let note = Note::from_number(entry.note());
    if !note.is_phrase || form != Form::Any && !note.system_reason {
        return Err(PhraseProblem::Unknown);
    }
    let message = entry
        .message(reader.language)
        .filter(|_| entry.has(reader.language))
        .ok_or(PhraseProblem::Untranslated)?;
    let wants = entry.wants();
    if let Some(extra) = phrase
        .values
        .keys()
        .find(|key| !wants.iter().any(|want| want.name == *key))
    {
        return Err(PhraseProblem::Value(extra.clone()));
    }
    let mut fillings = Vec::with_capacity(wants.len());
    for want in &wants {
        let filling = match phrase.values.get(want.name) {
            // Nobody sends a value of this kind.
            Some(_) if want.kind == Kind::Place => {
                return Err(PhraseProblem::Value(want.name.to_owned()));
            }
            None if want.kind == Kind::Place => on.cloned().map(Filling::place),
            None if want.name == COMPANY => phrase
                .values
                .get(PROVIDER)
                .and_then(|provider| fill::company(provider, reader.language, reader.names)),
            Some(value) => Some(exact_value(&want.kind, want.name, value, reader)?),
            None if want.is_optional => None,
            None => return Err(PhraseProblem::Value(want.name.to_owned())),
        };
        fillings.push(filling);
    }
    let read = match form {
        Form::Any | Form::Reason => message.primary(&fillings),
        Form::Question => message.alone(&fillings),
    };
    let (mut sentence, shows) = read.ok_or_else(|| {
        let place = wants.iter().find(|want| want.kind == Kind::Place);
        let missing = place
            .filter(|_| on.is_none())
            .map_or(phrase.code.as_str(), |place| place.name);
        PhraseProblem::Value(missing.to_owned())
    })?;
    let shows_company = wants
        .iter()
        .zip(&shows)
        .any(|(want, shown)| want.name == COMPANY && *shown);
    for (want, shown) in wants.iter().zip(shows) {
        let is_sent = phrase.values.contains_key(want.name);
        if is_sent && !shown && !(want.name == PROVIDER && shows_company) {
            return Err(PhraseProblem::Unused(want.name.to_owned()));
        }
    }
    // Pixel dimensions are written as 1280 × 720, not as quantities with thousands separators.
    // Keep both inputs as checked counts until the template has accounted for each of them.
    if module == "astrocyte" && phrase.code == "media_size" {
        for piece in &mut sentence.pieces {
            if let sentences::Piece::Count(pixels) = piece {
                *piece = sentences::Piece::Words(pixels.to_string());
            }
        }
    }
    Ok(sentence)
}

fn exact_value(
    kind: &Kind<&str>,
    key: &str,
    value: &Value,
    reader: &Reader<'_>,
) -> Result<Filling, PhraseProblem> {
    let wrong = || PhraseProblem::Value(key.to_owned());
    let exact = |text: &str| {
        unchanged(text)
            .then_some(())
            .ok_or_else(|| PhraseProblem::Changed(key.to_owned()))
    };
    let result = match (kind, value) {
        (Kind::Thing(of), Value::Thing { id, name }) => {
            let filed = name.as_deref().ok_or_else(wrong)?;
            exact(id)?;
            exact(filed)?;
            // A part of CortexKit has a name in every language. Its id alone isn't enough: whoever filed another name means something else.
            let ours = || {
                let is_ours = *of == Of::Module
                    && known_name(*of, id, Language::English).as_deref() == Some(filed);
                is_ours.then(|| known_name(*of, id, reader.language))?
            };
            let local = reader.names.name(*of, id).or_else(ours);
            let name = local.as_deref().unwrap_or(filed);
            exact(name)?;
            Filling::name(name, *of, Some(id))
        }
        (Kind::Name, Value::String(name)) => {
            exact(name)?;
            fill::value(kind, value, reader.language, reader.names)
        }
        (Kind::Names, Value::Names { names, total }) => {
            if names.is_empty()
                || names.len() > cortexkit_causes::MAX_NAMES
                || *total < names.len() as u64
            {
                return Err(wrong());
            }
            for name in names {
                exact(name)?;
            }
            fill::value(kind, value, reader.language, reader.names)
        }
        (Kind::Quote, Value::Quote { text, from }) => {
            exact(text)?;
            if let Some(from) = from {
                exact(from)?;
            }
            let marks = reader.language.quotes();
            if text.contains([marks.open, marks.close]) {
                return Err(PhraseProblem::Changed(key.to_owned()));
            }
            fill::value(kind, value, reader.language, reader.names)
        }
        (Kind::Choices(options), Value::Choices { choices, total }) => {
            fill::choices_value(options, choices, *total, true).flatten()
        }
        _ => fill::value(kind, value, reader.language, reader.names),
    };
    result.ok_or_else(wrong)
}

fn unchanged(text: &str) -> bool {
    text.len() <= 4 * sentences::LONGEST
        && !text.contains(['\u{2068}', '\u{2069}'])
        && outside(text).is_some_and(|safe| {
            safe == text
                || safe
                    .strip_prefix('\u{2068}')
                    .and_then(|safe| safe.strip_suffix('\u{2069}'))
                    == Some(text)
        })
}
