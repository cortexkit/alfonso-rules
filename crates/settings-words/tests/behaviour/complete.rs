use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

use sentences::Language;

use crate::{Kind, PUBLISHED, needed, published};

#[test]
fn every_published_text_is_there_in_every_language() {
    let needed = needed();
    assert!(needed.len() > 1_000, "{} texts", needed.len());
    for language in Language::ALL {
        for one in &needed {
            let said = one.said(language);
            assert!(!said.is_empty(), "{language:?}: {one:?}");
            if language == Language::English {
                assert_eq!(said, one.english);
            }
        }
    }
}

/// A sentence that is missing would come in English without a word. So this reads the files themselves.
#[test]
fn every_file_has_the_same_sentences() {
    let words = Path::new(env!("CARGO_MANIFEST_DIR")).join("words");
    let parts: BTreeSet<String> = needed().into_iter().map(|one| one.part).collect();
    for part in parts {
        let keys = |language: Language| -> BTreeSet<String> {
            let file = words.join(&part).join(format!("{}.ftl", language.tag()));
            let file = fs::read_to_string(&file)
                .unwrap_or_else(|error| panic!("{}: {error}", file.display()));
            let own = file.lines().filter(|line| !line.starts_with(['#', ' ']));
            own.filter_map(|line| Some(line.split_once(" = ")?.0.to_owned()))
                .collect()
        };
        let english = keys(Language::English);
        for language in Language::ALL {
            assert_eq!(keys(language), english, "{part}, {language:?}");
        }
    }
}

/// Two choices that sound the same would let somebody take one and think of the other.
#[test]
fn no_two_choices_of_a_setting_sound_the_same() {
    for language in Language::ALL {
        let mut seen = BTreeMap::new();
        for one in needed().iter().filter(|one| one.kind == Kind::Choice) {
            let said = one.said(language).to_lowercase();
            let key = (one.part.clone(), one.path.clone(), said);
            if let Some(other) = seen.insert(key, one.of.clone()) {
                panic!("{language:?}: {one:?} sounds like {other}");
            }
        }
    }
}

/// They may follow later, so this only counts them.
#[test]
fn the_descriptions_are_counted() {
    let mut all = published(PUBLISHED);
    all.retain(|one| one.kind == Kind::Description);
    for language in Language::ALL {
        let known = all
            .iter()
            .filter(|one| one.say(language, &one.english).is_some());
        println!(
            "{}: {} of {} descriptions",
            language.tag(),
            known.count(),
            all.len()
        );
    }
}
