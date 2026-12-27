//! Contract, Android wording cases, and recorded pages for approval words.

mod android;
mod devices;
mod enums;
mod glance;
mod media;
mod newer;
mod recorded;
mod sign;
mod snapshot;
mod two_layers;

use std::collections::BTreeSet;

use approval_words::{App, CheckBy, Device, Language, Part, Sentence, text};
use phone_approval::{ChoicesVersion, End, Page, Place, Signed, Silence, State, Version, What};

const APP: App<'_> = App {
    language: Language::English,
    check: CheckBy::Fingerprint,
    device: Device::AndroidPhone,
    computer: &|_| None,
    fonso: &|id| (id == "example-agent").then(|| "Juniper".to_owned()),
    project: &|id| (id == "example-project").then(|| "Orchard".to_owned()),
    workspace: &|id| (id == "example-workspace").then(|| "Garden".to_owned()),
    provider: &|id| (id == "example-provider").then(|| "Example Films".to_owned()),
    saved: &|_| None,
};

fn blank() -> Page {
    Page {
        id: "example".into(),
        version: Version(1),
        choices: ChoicesVersion(1),
        state: State::Open { without: None },
        place: Place::On("home-pc".into()),
        who: None,
        request_calls_itself: None,
        filed_by: None,
        what: None,
        end: End::Never,
        continue_until: None,
        silence: Silence::NotSaid,
        sections: Vec::new(),
        ticks_allow: None,
        text: None,
        programs: None,
        has_lookalikes: false,
        options: Vec::new(),
        only_decline: None,
        signed: None,
        line: None,
    }
}

fn what(kind: phone_approval::Kind) -> What {
    What {
        kind,
        media: None,
        spending: None,
        title: None,
        prompt: None,
        target: None,
        command: None,
        tool: None,
        note: None,
        facts: Vec::new(),
        explanation: None,
        changes: None,
        preview: None,
        source: None,
        dry_run: None,
        warnings: Vec::new(),
        comparison: None,
        capabilities: Vec::new(),
        field: None,
        has_sign_in: false,
    }
}

fn signed() -> Signed {
    Signed {
        facts: None,
        only_no: Vec::new(),
        says_itself: None,
        changes: [].into(),
        no_does: phone_approval::NoDoes::PutsBack,
        things: Vec::new(),
        lengths: Vec::new(),
        length: None,
        yes: None,
        no_yes: None,
        vault: None,
    }
}

fn no_naked_quotes(sentence: &Sentence) {
    for (at, part) in sentence.parts.iter().enumerate() {
        if matches!(part, Part::Quoted(_)) {
            let before = at.checked_sub(1).and_then(|at| sentence.parts.get(at));
            let after = sentence.parts.get(at + 1);
            assert!(
                matches!((before, after), (Some(Part::Words(left)), Some(Part::Words(right))) if
                (left.ends_with('“') && right.starts_with('”')) || (left.ends_with('‹') && right.starts_with('›'))),
                "{sentence:?}"
            );
        }
    }
}

#[test]
fn every_pattern_has_exactly_the_places_that_its_fillings_name() {
    let table = include_str!("../../src/en.rs")
        .split_once("\ntable! {\n")
        .unwrap()
        .1;
    let mut keys = BTreeSet::new();
    let mut resources = BTreeSet::new();
    for line in table.lines().take_while(|line| *line != "}") {
        let (key, rest) = line.trim().split_once(" (\"").unwrap();
        let (resource, rest) = rest.split_once("\") ").unwrap();
        let (patterns, places) = rest.rsplit_once(" [").unwrap();
        assert!(keys.insert(key), "duplicate key {key}");
        assert!(resources.insert(resource), "duplicate resource {resource}");
        let places = places.strip_suffix("];").unwrap();
        let ordered: Vec<_> = places
            .split(", ")
            .filter(|place| !place.is_empty())
            .collect();
        let places: BTreeSet<_> = ordered.iter().copied().collect();
        assert_eq!(ordered.len(), places.len(), "duplicate filling in {key}");
        let patterns: Vec<String> = serde_json::from_str(&format!("[{patterns}]")).unwrap();
        assert!(patterns.len() == 1 || patterns.len() == 2, "{key}");
        assert!(patterns.iter().all(|pattern| !pattern.is_empty()), "{key}");
        let mut used = BTreeSet::new();
        for mut pattern in patterns.iter().map(String::as_str) {
            while let Some((before, tail)) = pattern.split_once('{') {
                assert!(!before.contains('}'), "unbalanced brace in {key}");
                let (name, after) = tail.split_once('}').unwrap();
                assert!(places.contains(name), "no filling for {name} in {key}");
                used.insert(name);
                pattern = after;
            }
            assert!(!pattern.contains('}'), "unbalanced brace in {key}");
        }
        assert_eq!(places, used, "unused filling in {key}");
    }
    assert!(keys.len() > 300, "parsed only {} keys", keys.len());
}

/// The English of who changed a setting. Another program that lists changed settings asks for it without a card.
#[test]
fn who_changed_a_setting_is_said_for_each_kind_of_author() {
    use phone_approval::{Author, CardText, ChangedBy, Fonso, Who};
    let fonso = |name: Option<&str>| Fonso {
        id: "agent_1".to_owned(),
        name: name.map(str::to_owned),
        needs_id: name.is_none(),
    };
    let said = |who: Who, by_command: bool, others: bool| {
        let all = approval_words::changed_by(&ChangedBy {
            authors: vec![Author {
                who,
                by_command,
                wrote: by_command.then(|| CardText("Tidy up".to_owned())),
            }],
            others,
        });
        let author = &all.authors[0];
        [
            Some(&author.line),
            author.wrote.as_ref(),
            all.others.as_ref(),
        ]
        .into_iter()
        .flatten()
        .map(text)
        .collect::<Vec<_>>()
        .join(" / ")
    };
    let worker = |name| Who::Worker {
        of: fonso(name),
        title: None,
    };
    let quick = || Who::QuickSession { project: None };
    let cedar = || Who::Fonso(fonso(Some("Cedar")));
    for (who, by_command, others, expected) in [
        (cedar(), false, false, "Changed by Cedar"),
        (
            cedar(),
            true,
            true,
            "Changed while a command of Cedar ran. / Cedar wrote: “Tidy up” / A person or another program changed it, too.",
        ),
        (
            Who::Fonso(fonso(None)),
            true,
            false,
            "Changed while a command of a Fonso ran. / A Fonso wrote: “Tidy up”",
        ),
        (
            worker(Some("Cedar")),
            false,
            false,
            "Changed by one of Cedar’s workers",
        ),
        (
            worker(None),
            true,
            false,
            "Changed while a command of one of a Fonso’s workers ran. / The worker wrote: “Tidy up”",
        ),
        (quick(), false, false, "Changed in a quick session"),
        (
            quick(),
            true,
            false,
            "Changed while a command of a quick session ran. / The quick session wrote: “Tidy up”",
        ),
    ] {
        assert_eq!(said(who, by_command, others), expected);
    }
    let nobody = approval_words::changed_by(&ChangedBy {
        authors: Vec::new(),
        others: true,
    });
    assert!(nobody.authors.is_empty());
    assert_eq!(
        text(&nobody.others.unwrap()),
        "It isn’t known who changed it."
    );
}
