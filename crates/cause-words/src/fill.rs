//! From a value as it came to what stands in the sentence. What doesn't have the form that the list says gives `None`.

use cortexkit_causes::{MAX_SAFE_INTEGER, Value};
use sentences::{Filling, Kind, Language, Millis, Of, outside};

use crate::{Names, Quote, known};

pub(crate) fn value(
    kind: &Kind<&str>,
    value: &Value,
    language: Language,
    names: &dyn Names,
) -> Option<Filling> {
    match (kind, value) {
        (Kind::Thing(of), Value::Thing { id, name }) => {
            thing(*of, id, name.as_deref(), language, names)
        }
        (Kind::Name, Value::String(name)) => Filling::name(name, Of::Other, None),
        (Kind::Names, Value::Names { names, total }) => several(names, *total, language),
        (Kind::Quote, Value::Quote { text, from }) => {
            Filling::quote(language, text, from.as_deref())
        }
        (Kind::Choice(options), Value::String(word)) => options
            .contains(&word.as_str())
            .then(|| Filling::choice(word)),
        (Kind::Choices(options), Value::Choices { choices, total }) => {
            choices_value(options, choices, *total, false).flatten()
        }
        (Kind::Money, Value::Money { nanos, currency }) => Filling::money(exact(*nanos)?, currency),
        (Kind::Count, Value::Integer(count)) => exact(*count).map(Filling::count),
        (Kind::Size, Value::Integer(bytes)) => exact(*bytes).map(Filling::size),
        (Kind::Time, Value::Integer(at)) => millis(*at).map(Filling::time),
        (Kind::Duration, Value::Integer(took)) => millis(*took).map(Filling::duration),
        _ => None,
    }
}

pub(crate) fn choices_value(
    options: &[&str],
    words: &[String],
    total: u64,
    strict: bool,
) -> Option<Option<Filling>> {
    let total = exact(total)?;
    if words.is_empty() || words.len() > cortexkit_causes::MAX_NAMES || total < words.len() as u64 {
        return None;
    }
    let mut shown = Vec::new();
    for (at, word) in words.iter().enumerate() {
        if words.iter().take(at).any(|before| before == word) {
            return None;
        }
        match options.iter().position(|option| *option == word) {
            Some(index) => shown.push(index),
            None if strict => return None,
            None => {}
        }
    }
    Some((!shown.is_empty()).then(|| Filling::choices(shown, total)))
}

/// A thing by the best name that somebody has for it: the app, this crate, the program that sent it. What has none gets a neutral
/// word if its id says nothing to a person, and otherwise the id.
pub(crate) fn thing(
    of: Of,
    id: &str,
    name: Option<&str>,
    language: Language,
    names: &dyn Names,
) -> Option<Filling> {
    best(
        of,
        id,
        known::known_name(of, id, language),
        name,
        language,
        names,
    )
}

/// The company behind a provider. Where nobody knows one, the provider's own name says it.
pub(crate) fn company(provider: &Value, language: Language, names: &dyn Names) -> Option<Filling> {
    let Value::Thing { id, name } = provider else {
        return None;
    };
    let company = known::same_everywhere("company", id);
    let ours = company.or_else(|| known::same_everywhere("provider", id));
    let ours = ours.map(str::to_owned);
    best(Of::Provider, id, ours, name.as_deref(), language, names)
}

fn best(
    of: Of,
    id: &str,
    ours: Option<String>,
    name: Option<&str>,
    language: Language,
    names: &dyn Names,
) -> Option<Filling> {
    if id.is_empty() {
        return None;
    }
    let show = |name: &str| Filling::name(name, of, Some(id));
    names
        .name(of, id)
        .and_then(|name| show(&name))
        .or_else(|| show(&ours?))
        .or_else(|| show(name?))
        .or_else(|| match of {
            _ if of.can_be_unnamed() => Some(unnamed(of, language)),
            Of::Provider => show(&as_words(id)),
            _ => show(id),
        })
}

/// "kimi-for-coding" is "Kimi For Coding". The apps' page with the limits names a provider the same way.
fn as_words(id: &str) -> String {
    let words = id.split('-').filter(|word| !word.is_empty());
    let words: Vec<String> = words
        .map(|word| {
            let mut letters = word.chars();
            let first = letters.next().into_iter().flat_map(char::to_uppercase);
            first.chain(letters.clone()).collect()
        })
        .collect();
    words.join(" ")
}

/// "a computer", in this language.
pub(crate) fn unnamed(of: Of, language: Language) -> Filling {
    let (inside, first) = match of {
        Of::Fonso => ("a_fonso", "a_fonso_first"),
        Of::Project => ("a_project", "a_project_first"),
        _ => ("a_computer", "a_computer_first"),
    };
    let words = |id| known::general(id, language, &[]).map(|said| sentences::text(&said.says));
    Filling::unnamed(
        &words(inside).unwrap_or_default(),
        &words(first).unwrap_or_default(),
    )
}

/// A quote by itself. It needs no marks around it, so it stays as it came.
pub(crate) fn quote(value: &Value) -> Option<Quote> {
    let Value::Quote { text, from } = value else {
        return None;
    };
    Some(Quote {
        text: outside(text)?,
        from: from.as_deref().and_then(outside),
    })
}

/// "A, B and 3 more".
fn several(names: &[String], total: u64, language: Language) -> Option<Filling> {
    let total = exact(total)?;
    if total < names.len() as u64 {
        return None;
    }
    let mut seen: Vec<&str> = names
        .iter()
        .map(String::as_str)
        .filter(|name| outside(name).is_some())
        .collect();
    seen.truncate(cortexkit_causes::MAX_NAMES);
    let more = total - seen.len() as u64;
    if more == 0 {
        return Filling::names(language, seen, Of::Other);
    }
    let shown = Filling::first_names(language, seen, Of::Other)?;
    let values = [Some(shown), Some(Filling::count(more))];
    let said = known::general("names_and_more", language, &values)?;
    Some(Filling::words(said.says).counting(total))
}

/// A number that every program can read exactly.
fn exact(number: u64) -> Option<u64> {
    (number <= MAX_SAFE_INTEGER).then_some(number)
}

fn millis(number: u64) -> Option<Millis> {
    Millis::try_from(exact(number)?).ok()
}
