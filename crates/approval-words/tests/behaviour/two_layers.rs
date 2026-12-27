//! The sentences in the rows of a list in which things lie inside another.

use super::text;
use crate::page;
use approval_words::{RowWords, SectionWords};
use phone_approval::{CardText, Choosing, Mark, Section, Thing, Ticked};

use super::{APP, blank};

/// Two things, the second one within the first. The first no longer stands for everything in it.
fn shown(noun: Option<&str>, more: Option<u64>, can_change: bool) -> SectionWords {
    let whole = Thing {
        more,
        ..Thing::new(
            "whole",
            CardText {
                text: "iCloud".into(),
                at: phone_approval::At::AsWritten,
            },
        )
    };
    let junk = Thing {
        within: Some("whole".into()),
        stays_out: true,
        ..Thing::new(
            "junk",
            CardText {
                text: "Junk".into(),
                at: phone_approval::At::AsWritten,
            },
        )
    };
    let row = |mark, no_longer_follows| Ticked {
        mark,
        can_change,
        no_longer_follows,
    };
    let choosing = Choosing {
        section: Section::for_tests(
            "mail".into(),
            CardText {
                text: "Mail it may read".into(),
                at: phone_approval::At::AsWritten,
            },
            noun.map(str::to_owned),
            (1, 64),
            vec![whole, junk],
            false,
        ),
        chosen: vec!["junk".into()],
        rows: vec![row(Mark::Partly, true), row(Mark::On, false)],
        fits: true,
    };
    let source = phone_approval::Page {
        sections: vec![choosing],
        ..blank()
    };
    page(&source, &APP).sections.remove(0)
}

fn sentences(words: &RowWords) -> Vec<String> {
    [&words.stays_out, &words.more, &words.no_longer_follows]
        .into_iter()
        .flatten()
        .map(text)
        .collect()
}

#[test]
fn mail_has_words_of_its_own() {
    let mail = |more| sentences(&shown(Some("mailbox"), more, true).rows[0]);
    assert_eq!(
        mail(None),
        ["New mailboxes in iCloud no longer come along."]
    );
    assert_eq!(
        mail(Some(1)),
        [
            "1 more mailbox, only with the whole account.",
            "New mailboxes in iCloud no longer come along, and neither does the one that isn’t listed.",
        ]
    );
    assert_eq!(
        mail(Some(120)),
        [
            "120 more mailboxes, only with the whole account.",
            "New mailboxes in iCloud no longer come along, and neither do the 120 that aren’t listed.",
        ]
    );
}

/// The card's word is only for one thing, and "boxs" is no word. So the others do without.
#[test]
fn other_things_do_without_a_word_for_several() {
    for noun in [None, Some("box")] {
        let other = |more| sentences(&shown(noun, more, true).rows[0]);
        assert_eq!(other(None), ["What’s new in iCloud no longer comes along."]);
        assert_eq!(
            other(Some(1)),
            [
                "1 more, only if you allow all of it.",
                "What’s new in iCloud no longer comes along, and neither does the one that isn’t listed.",
            ]
        );
        assert_eq!(
            other(Some(2)),
            [
                "2 more, only if you allow all of it.",
                "What’s new in iCloud no longer comes along, and neither do the 2 that aren’t listed.",
            ]
        );
    }
}

#[test]
fn what_stays_out_says_so_also_with_its_tick() {
    let words = shown(Some("mailbox"), None, true);
    assert_eq!(sentences(&words.rows[1]), ["Stays out unless you tick it"]);
}

#[test]
fn a_full_list_says_why_nothing_more_can_be_ticked() {
    assert_eq!(shown(None, None, true).full, None);
    assert_eq!(
        text(&shown(None, None, false).full.unwrap()),
        "At most 64 can be ticked one by one."
    );
}
