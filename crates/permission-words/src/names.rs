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

pub(crate) fn alone(lang: Language, value: Filling) -> Sentence {
    Sentence {
        language: lang,
        pieces: value.pieces().to_vec(),
    }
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
        .unwrap_or_else(|| match mark {
            Some(mark) => Filling::name_with_mark(
                &sentences::text(&w::a_computer(lang)),
                mark,
                Of::Computer,
                id,
            )
            .unwrap_or_else(|| unnamed_computer(lang)),
            None => unnamed_computer(lang),
        })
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

pub(crate) fn fonso(lang: Language, name: Option<&str>, id: Option<&str>) -> Filling {
    name.and_then(|name| Filling::name(name, Of::Fonso, id))
        .unwrap_or_else(|| w::a_fonso(lang).fill())
}

pub(crate) fn service(lang: Language, part: &Module) -> Filling {
    let known = cause_words::known_name(Of::Module, &part.id, lang);
    let name = known
        .as_deref()
        .or_else(|| (part.name != part.id).then_some(part.name.as_ref()));
    name.and_then(|name| Filling::name(name, Of::Module, Some(&part.id)))
        .unwrap_or_else(|| w::a_service(lang).fill())
}
