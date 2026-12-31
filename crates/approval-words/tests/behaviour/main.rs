//! Contract, Android wording cases, and recorded pages for approval words.

mod android;
mod devices;
mod enums;
mod folders;
mod glance;
mod media;
mod newer;
mod program;
mod recorded;
mod setting_names;
mod sign;
mod snapshot;
mod transfer_reader;
mod two_layers;

use approval_words::{App, CheckBy, Device};

fn page(source: &phone_approval::Page, app: &App<'_>) -> approval_words::Shown {
    approval_words::page(
        &phone_approval::PageReading::without_served(source.clone()),
        app,
    )
}
use phone_approval::{ChoicesVersion, End, Page, Place, Signed, Silence, State, Version, What};
use sentences::{Language, Piece, Sentence};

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
        folder_choice: None,
        only_decline: None,
        signed: None,
        key_note: None,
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
    let quotes = sentence.language.quotes();
    for (at, part) in sentence.pieces.iter().enumerate() {
        if matches!(part, Piece::Quote { .. }) {
            let before = at.checked_sub(1).and_then(|at| sentence.pieces.get(at));
            let after = sentence.pieces.get(at + 1);
            assert!(
                matches!((before, after), (Some(Piece::Words(left)), Some(Piece::Words(right))) if
                (left.trim_end().ends_with(quotes.open) && right.trim_start().starts_with(quotes.close))
                    || (left.trim_end().ends_with(quotes.inner_open) && right.trim_start().starts_with(quotes.inner_close))
                    || (left.ends_with('‹') && right.starts_with('›'))),
                "{sentence:?}"
            );
        }
    }
}

/// Keep the recorded approvals' USD spelling and raw clock markers in the snapshots.
fn text(sentence: &Sentence) -> String {
    let mut out = String::new();
    for piece in &sentence.pieces {
        if let Piece::Money { nanos, currency } = piece {
            assert_eq!(currency, "USD");
            let dollars = (nanos / 1_000_000_000).to_string();
            let mut fraction = format!("{:09}", nanos % 1_000_000_000);
            while fraction.len() > 2 && fraction.ends_with('0') {
                fraction.pop();
            }
            out.push('$');
            for (at, digit) in dollars.chars().enumerate() {
                if at > 0 && (dollars.len() - at).is_multiple_of(3) {
                    out.push(',');
                }
                out.push(digit);
            }
            out.push('.');
            out.push_str(&fraction);
        } else {
            out.push_str(&sentences::text(&Sentence {
                language: sentence.language,
                pieces: vec![piece.clone()],
            }));
        }
    }
    out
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
        let all = approval_words::changed_by(
            &ChangedBy {
                authors: vec![Author {
                    who,
                    by_command,
                    wrote: by_command.then(|| CardText {
                        text: "Tidy up".to_owned(),
                        at: phone_approval::At::AsWritten,
                    }),
                }],
                others,
            },
            Language::English,
        );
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
    let nobody = approval_words::changed_by(
        &ChangedBy {
            authors: Vec::new(),
            others: true,
        },
        Language::English,
    );
    assert!(nobody.authors.is_empty());
    assert_eq!(
        text(&nobody.others.unwrap()),
        "It isn’t known who changed it."
    );
}
