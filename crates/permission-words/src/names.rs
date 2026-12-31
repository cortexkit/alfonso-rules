use phone_permissions::{ComputerName, Module, WhichComputer};
use sentences::{Filling, Of};

use crate::{Language, Sentence, words::permissions as w};

pub(crate) trait FillSentence {
    fn fill(self) -> Filling;
}

impl FillSentence for Sentence {
    fn fill(self) -> Filling {
        Filling::words(self)
    }
}

/// The names of what a signed permission allows, in the person's language. In English the computer's own words say it.
pub(crate) fn actions(lang: Language, words: &str, names_actions: bool) -> Option<Sentence> {
    (names_actions && lang != Language::English)
        .then(|| card_words::actions_by_label(lang, words))
        .flatten()
}

/// A name or a list of names on a line of its own.
pub(crate) fn alone(lang: Language, value: Filling) -> Sentence {
    w::alone(lang, value)
}

pub(crate) fn join(lang: Language, left: Sentence, right: Sentence) -> Sentence {
    w::beside(lang, left.fill(), right.fill())
}

pub(crate) fn listed(lang: Language, names: impl IntoIterator<Item = Filling>) -> Option<Filling> {
    Filling::named_list(lang, names.into_iter().collect(), 0)
}

pub(crate) fn commas(lang: Language, names: impl IntoIterator<Item = Filling>) -> Option<Filling> {
    names
        .into_iter()
        .reduce(|left, right| w::comma(lang, left, right).fill())
}

pub(crate) fn computer(lang: Language, one: &ComputerName) -> Filling {
    computer_name(
        lang,
        Some(&one.name),
        one.mark.as_deref(),
        Some(one.key.as_str()),
    )
}

pub(crate) fn computer_name(
    lang: Language,
    name: Option<&str>,
    mark: Option<&str>,
    id: Option<&str>,
) -> Filling {
    name.and_then(|name| Filling::name_with_mark(name, mark.unwrap_or_default(), Of::Computer, id))
        .or_else(|| only_marked(lang, w::a_computer_marked, mark?, id))
        .unwrap_or_else(|| unnamed_computer(lang))
}

/// A computer that has a mark but no name. The mark is all that tells it apart, so it's drawn as a name.
fn only_marked(
    lang: Language,
    words: fn(Language, Filling) -> Sentence,
    mark: &str,
    id: Option<&str>,
) -> Option<Filling> {
    let mark = Filling::name(mark, Of::Address, None)?;
    Filling::name(&sentences::text(&words(lang, mark)), Of::Computer, id)
}

/// The same as [`computer`] for a line of its own, alone or in a list. Give it to [`alone`].
pub(crate) fn computer_alone(lang: Language, one: &ComputerName) -> Filling {
    let name = computer(lang, one);
    if !name.is_unnamed() {
        return name;
    }
    Filling::unnamed(
        &sentences::text(&w::a_computer(lang)),
        &sentences::text(&w::computer_unnamed(lang)),
    )
}

/// The computer's name and its mark as a text, or `None` if it has neither.
pub(crate) fn computer_text(lang: Language, one: &ComputerName) -> Option<String> {
    let name = computer(lang, one);
    (!name.is_unnamed()).then(|| sentences::text(&alone(lang, name)))
}

fn unnamed_computer(lang: Language) -> Filling {
    Filling::unnamed(
        &sentences::text(&w::a_computer(lang)),
        &sentences::text(&w::the_computer(lang)),
    )
}

pub(crate) fn known(lang: Language, one: &WhichComputer, asked: bool) -> Option<Filling> {
    if let Some(paired) = &one.paired {
        return Some(computer(lang, paired));
    }
    // An unpaired computer's name is just a name another computer supplied. Beside an
    // action, show the id too so a borrowed name can't stand in for a known computer.
    let mark = if asked { one.short_id.as_ref() } else { "" };
    Filling::name_with_mark(one.name.as_deref()?, mark, Of::Computer, None)
}

/// The computer at the beginning of a line that is about it.
pub(crate) fn which(lang: Language, one: &WhichComputer, asked: bool) -> Filling {
    known(lang, one, asked).unwrap_or_else(|| {
        let another = w::another_computer(lang);
        if asked {
            Filling::name_with_mark(
                &sentences::text(&another),
                &one.short_id,
                Of::Computer,
                None,
            )
            .unwrap_or_else(|| another.fill())
        } else {
            another.fill()
        }
    })
}

/// The computer in a list of those that a question is about. Its id stands beside it if the app isn't paired with it.
pub(crate) fn which_listed(lang: Language, one: &WhichComputer) -> Filling {
    known(lang, one, true)
        .or_else(|| only_marked(lang, w::another_computer_marked, &one.short_id, None))
        .unwrap_or_else(|| another_computer(lang))
}

/// "Another computer" in a list of names.
pub(crate) fn another_computer(lang: Language) -> Filling {
    Filling::unnamed(
        &sentences::text(&w::another_computer_inside(lang)),
        &sentences::text(&w::another_computer(lang)),
    )
}

pub(crate) fn fonso(lang: Language, name: Option<&str>, id: Option<&str>) -> Filling {
    name.and_then(|name| Filling::name(name, Of::Fonso, id))
        .unwrap_or_else(|| {
            Filling::unnamed(
                &sentences::text(&w::a_fonso(lang)),
                &sentences::text(&w::a_fonso_first(lang)),
            )
        })
}

/// The Fonso where nothing stands around it, such as a title or a line of its own. There "a Fonso" would read like the beginning of a
/// sentence.
pub(crate) fn fonso_alone(lang: Language, name: Option<&str>, id: &str) -> Sentence {
    name.and_then(|name| Filling::name(name, Of::Fonso, Some(id)))
        .map_or_else(|| w::holder_unknown(lang), |name| alone(lang, name))
}

pub(crate) fn service(lang: Language, part: &Module) -> Filling {
    let known = cause_words::known_name(Of::Module, &part.id, lang);
    let name = known
        .as_deref()
        .or_else(|| (part.name != part.id).then_some(part.name.as_ref()));
    name.and_then(|name| Filling::name(name, Of::Module, Some(&part.id)))
        .unwrap_or_else(|| {
            Filling::unnamed(
                &sentences::text(&w::a_service(lang)),
                &sentences::text(&w::a_service_first(lang)),
            )
        })
}

#[cfg(test)]
#[path = "../tests/unit/unnamed.rs"]
mod unnamed;
