//! Try the typed fillings and the branches of the whole approval table, not a few hand-picked pages.

use sentences::{Filling, Kind, Language, Of, Wanted, text};

use crate::{language, parts::unnamed, w};

mod reference;

fn samples(want: &Wanted<&str>) -> Vec<Option<Filling>> {
    let named = || Filling::name("sample", Of::Other, None).unwrap();
    let mut samples = match &want.kind {
        Kind::Choice(words) => words.iter().map(|word| Filling::choice(word)).collect(),
        Kind::Count => [0, 1, 3].map(Filling::count).to_vec(),
        Kind::Countdown => vec![Filling::countdown(17)],
        Kind::Time => vec![Filling::time(42)],
        Kind::Any if matches!(want.name, "home" | "fonso") => vec![named(), unnamed()],
        _ => vec![named()],
    }
    .into_iter()
    .map(Some)
    .collect::<Vec<_>>();
    if want.is_optional {
        samples.push(None);
    }
    samples
}

#[test]
fn every_message_renders_without_gaps_or_another_devices_words() {
    let mut seen = 0;
    for entry in w::TABLE.entries() {
        let wants = entry.wants();
        let device = wants.iter().position(|want| want.name == "device");
        let mut combinations = vec![vec![]];
        for want in &wants {
            let variants = samples(want);
            combinations = combinations
                .into_iter()
                .flat_map(|before| {
                    variants.iter().map(move |next| {
                        let mut values = before.clone();
                        values.push(next.clone());
                        values
                    })
                })
                .collect();
        }
        let message = entry.message(Language::English).unwrap();
        for values in combinations {
            let said = message
                .say(&values)
                .unwrap_or_else(|| panic!("{} has a gap: {values:?}", entry.key()));
            let said = text(&said.says);
            assert!(
                !said.trim().is_empty() && !said.contains("  "),
                "{}: {said:?}",
                entry.key()
            );
            if let Some(at) = device
                && values[at] != Some(Filling::choice("android_phone"))
            {
                assert!(!said.contains("Android"), "{}: {said}", entry.key());
            }
        }
        seen += 1;
    }
    assert!(seen > 300, "only {seen} app sentences");
}

#[test]
fn the_effective_language_is_the_same_for_every_area() {
    for wanted in Language::ALL {
        let expected = language(wanted);
        for entry in w::TABLE.entries() {
            assert_eq!(
                entry.message(wanted).unwrap().language,
                expected,
                "{}",
                entry.key()
            );
        }
    }
}
