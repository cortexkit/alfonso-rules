//! Every sentence as a person reads it: `tests/pages` has a file for each language that the chat speaks, with the English beside it.
//!
//! After a change of words, run this test with `UPDATE=1` and read what changed in the files. A value stands as ‹its name›.

use std::{collections::BTreeSet, fmt::Write as _, fs, path::Path};

use sentences::{Entry, Filling, Kind, Language, Of, Wanted, Where, text};

use crate::{has, words::TABLE};

/// What stands where a value without a name would be. A sentence that shows it has no words for that.
const NOTHING: &str = "‹›";
/// More combinations than these say nothing new: then one value changes at a time.
const MOST: usize = 256;

#[test]
fn all_sentences_read_as_they_did() {
    let mut changed = Vec::new();
    for language in Language::ALL.into_iter().filter(|one| has(*one)) {
        let page = page(language);
        let name = format!("{}.txt", language.tag());
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/pages")
            .join(&name);
        if std::env::var_os("UPDATE").is_some() {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, &page).unwrap();
        }
        if fs::read_to_string(&path).is_ok_and(|before| before == page) {
            continue;
        }
        changed.push(name);
    }
    assert!(
        changed.is_empty(),
        "run this test with UPDATE=1 and read what changed in {changed:?}"
    );
}

fn page(language: Language) -> String {
    let mut page = String::new();
    for entry in TABLE.entries() {
        let _ = writeln!(page, "{}", entry.key());
        let wants = entry.wants();
        let mut before = BTreeSet::new();
        for picks in combinations(&wants) {
            let said = |language| say(&entry, language, &wants, &picks);
            let (english, own) = (said(Language::English), said(language));
            if english.contains(NOTHING) || !before.insert((english.clone(), own.clone())) {
                continue;
            }
            let _ = writeln!(page, "    {english}");
            if language != Language::English {
                let _ = writeln!(page, "    {own}\n");
            }
        }
        assert!(!before.is_empty(), "nothing to read for {}", entry.key());
        page.push('\n');
    }
    page
}

fn say(entry: &Entry<'_>, language: Language, wants: &[Wanted<&str>], picks: &[usize]) -> String {
    let values: Vec<Option<Filling>> = (wants.iter().zip(picks))
        .map(|(want, pick)| samples(want, language).swap_remove(*pick))
        .collect();
    let said = entry.message(language).unwrap().say(&values);
    let said = said.unwrap_or_else(|| panic!("{} with {picks:?}", entry.key()));
    assert_eq!(said.says.language, language, "{}", entry.key());
    text(&said.says)
}

/// Which sample stands in each place of a sentence: every combination, or, if those are more than [`MOST`], each sample once, with the
/// first one in all other places.
fn combinations(wants: &[Wanted<&str>]) -> Vec<Vec<usize>> {
    let counts: Vec<usize> = (wants.iter())
        .map(|want| samples(want, Language::English).len())
        .collect();
    if counts.iter().product::<usize>() > MOST {
        let one = |at: usize| {
            (0..counts[at]).map(move |pick| {
                let mut picks = vec![0; wants.len()];
                picks[at] = pick;
                picks
            })
        };
        return (0..wants.len()).flat_map(one).collect();
    }
    let mut all = vec![Vec::new()];
    for count in counts {
        all = (all.iter())
            .flat_map(|picks: &Vec<usize>| {
                (0..count).map(move |pick| [&picks[..], &[pick]].concat())
            })
            .collect();
    }
    all
}

/// Samples for one place in a sentence. A sentence can choose between its forms by the word, the number or the absence of a value, so there
/// is one for each of those.
fn samples(want: &Wanted<&str>, language: Language) -> Vec<Option<Filling>> {
    let shown = format!("‹{}›", want.name);
    let named = |of| {
        [
            Filling::name(&shown, of, None),
            Some(Filling::unnamed(NOTHING, NOTHING)),
        ]
    };
    let mut all: Vec<Option<Filling>> = match &want.kind {
        Kind::Thing(of) => named(*of).into(),
        Kind::Name | Kind::Any => named(Of::Other).into(),
        Kind::Names => vec![Filling::names(
            language,
            [&*shown, &*format!("{shown} 2")],
            Of::Other,
        )],
        Kind::Quote => vec![Filling::quote(language, &shown, None)],
        Kind::Choice(words) => words
            .iter()
            .map(|word| Some(Filling::choice(word)))
            .collect(),
        Kind::Count => [3, 1, 2, 5].map(|count| Some(Filling::count(count))).into(),
        Kind::Size => vec![Some(Filling::size(1_500_000))],
        Kind::Money => vec![Filling::money(2_500_000_000, "USD")],
        Kind::Time => vec![Some(Filling::time(1_797_940_800_000))],
        Kind::Duration => vec![Some(Filling::duration(120_000))],
        Kind::Place => {
            let there = Filling::name("studio", Of::Computer, None).unwrap();
            [Where::Here, Where::On(there)]
                .map(|place| Some(Filling::place(place)))
                .into()
        }
        Kind::Choices(words) => {
            let all = words.len().min(2);
            vec![Some(Filling::choices((0..all).collect(), all as u64))]
        }
        Kind::Countdown => vec![Some(Filling::countdown(0))],
    };
    if want.is_optional {
        all.push(None);
    }
    all
}
