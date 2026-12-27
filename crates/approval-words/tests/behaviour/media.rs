//! The words of a request to spend on generated media.

use std::sync::Arc;

use crate::page;
use approval_words::{App, CheckTitle, Covers, LabelledWords, MediaWords, Shown, check};
use phone_approval::{
    CardText, Check, CheckAbout, CheckId, Fonso, Kind, Media, MediaKind, MediaLimit, MediaReason,
    MediaRule, Offer, Page, PageReading, Place, SpendingFor, What, Who,
};
use sentences::{Of, Piece, Sentence};

use super::{APP, blank, no_naked_quotes, text, what};

const DOLLAR: u64 = 1_000_000_000;

/// An app that knows no names.
const NOBODY: App<'_> = App {
    fonso: &|_| None,
    project: &|_| None,
    workspace: &|_| None,
    provider: &|_| None,
    saved: &|_| None,
    ..APP
};

fn rule(scope: &str, id: Option<&str>, covers: &str, period: &str, cents: [u64; 2]) -> MediaRule {
    MediaRule {
        rule_id: "raw-rule".into(),
        scope: scope.into(),
        id: id.map(str::to_owned),
        covers: covers.into(),
        mode: "limit".into(),
        period: Some(period.into()),
        limit_nanos: Some(cents[0] * DOLLAR / 100),
        spent_nanos: Some((cents[0] - cents[1]) * DOLLAR / 100),
        remaining_nanos: None,
    }
}

fn limit(scope: &str, id: Option<&str>, period: &str) -> MediaLimit {
    MediaLimit {
        scope: scope.into(),
        id: id.map(str::to_owned),
        period: period.into(),
        limit_nanos: 2 * DOLLAR,
        spent_nanos: None,
        remaining_nanos: 0,
        resets_at_ms: None,
        extensions: None,
    }
}

fn media() -> Media {
    Media {
        agent_id: "example-agent".into(),
        project_id: Some("example-project".into()),
        workspace_id: Some("example-workspace".into()),
        request_id: Some("raw-request".into()),
        kind: MediaKind::Video,
        output: CardText {
            text: "one 10-second video".into(),
            at: phone_approval::At::AsWritten,
        },
        provider: CardText {
            text: "example-provider".into(),
            at: phone_approval::At::AsWritten,
        },
        model: CardText {
            text: "example-model".into(),
            at: phone_approval::At::AsWritten,
        },
        estimate_nanos: 1_120_000_000,
        maximum_nanos: Some(1_680_000_000),
        reason: MediaReason::DefaultAsk,
        rule: None,
        allowances: Vec::new(),
        limits: Vec::new(),
    }
}

fn offer(id: &str, allows: bool) -> Offer {
    Offer {
        id: id.into(),
        label: CardText {
            text: String::new(),
            at: phone_approval::At::AsWritten,
        },
        detail: None,
        allows,
        is_dangerous: false,
        takes_two_taps: false,
        is_armed: false,
        needs_check: false,
        then_a_tap_is_enough: false,
        signs: None,
        pale: None,
        is_ready: true,
        waits_for_the_end: false,
    }
}

fn asks() -> Who {
    Who::Fonso(Fonso {
        id: "example-agent".into(),
        name: None,
        needs_id: false,
    })
}

fn about(media: Media) -> What {
    What {
        media: Some(Arc::new(media)),
        ..what(Kind::Consent)
    }
}

fn page_about(media: Media) -> Page {
    Page {
        who: Some(asks()),
        what: Some(Arc::new(about(media))),
        options: vec![offer("allow_once", true), offer("deny", false)],
        ..blank()
    }
}

fn shown(media: Media, app: &App<'_>) -> Shown {
    page(&page_about(media), app)
}

fn words(media: Media, app: &App<'_>) -> MediaWords {
    shown(media, app).media.unwrap()
}

fn row(one: &LabelledWords) -> String {
    format!("{}: {}", text(&one.label), text(&one.value))
}

fn all(shown: &Shown) -> Vec<Sentence> {
    let words = shown.media.clone().unwrap();
    let mut all = vec![
        shown.question.clone().unwrap().title,
        words.kind,
        words.model.label,
        words.model.value,
        words.cost.label,
        words.cost.value,
        words.asked_by.label,
        words.asked_by.value,
    ];
    all.extend(
        words
            .project
            .into_iter()
            .flat_map(|one| [one.label, one.value]),
    );
    all.extend(
        words
            .crossed
            .into_iter()
            .flat_map(|one| [one.title, one.amounts]),
    );
    all.extend(
        [
            words.crossed_title,
            words.may_cost_more,
            words.only_this_one,
        ]
        .into_iter()
        .flatten(),
    );
    all
}

#[test]
fn a_media_card_says_who_what_how_much_and_that_the_yes_is_once() {
    let shown = shown(media(), &APP);
    let question = shown.question.unwrap().title;
    no_naked_quotes(&question);
    assert_eq!(
        text(&question),
        "Juniper wants to make “one 10-second video”"
    );
    let words = shown.media.unwrap();
    assert_eq!(text(&words.kind), "Video");
    assert_eq!(row(&words.model), "Model: example-model · Example Films");
    assert_eq!(row(&words.cost), "Estimated cost: $1.12 · $1.68 to reserve");
    assert_eq!(row(words.project.as_ref().unwrap()), "Project: Orchard");
    assert_eq!(
        row(&words.asked_by),
        "Why you’re asked: No allowance set · Ask every time (default)"
    );
    assert_eq!(words.crossed_title, None);
    assert_eq!(
        text(&words.may_cost_more.unwrap()),
        "The provider may charge more than the reserved amount."
    );
    assert_eq!(
        text(&words.only_this_one.unwrap()),
        "Approve once covers this request only."
    );
    let buttons: Vec<_> = shown
        .options
        .iter()
        .map(|one| text(one.title.as_ref().unwrap()))
        .collect();
    assert_eq!(buttons, ["Approve once", "Decline"]);
}

#[test]
fn a_fixed_cost_is_no_estimate_and_has_no_warning() {
    for maximum_nanos in [None, Some(1_120_000_000)] {
        let words = words(
            Media {
                maximum_nanos,
                ..media()
            },
            &APP,
        );
        assert_eq!(row(&words.cost), "Cost: $1.12");
        assert_eq!(words.may_cost_more, None);
    }
}

#[test]
fn nothing_about_the_buttons_is_said_without_them() {
    let words = page(
        &Page {
            who: Some(asks()),
            what: Some(Arc::new(about(media()))),
            ..blank()
        },
        &APP,
    )
    .media
    .unwrap();
    assert_eq!((words.may_cost_more, words.only_this_one), (None, None));
}

#[test]
fn amounts_are_exact_to_the_billionth_of_a_dollar() {
    for (nanos, expected) in [
        (0, "$0.00"),
        (1, "$0.000000001"),
        (125_000, "$0.000125"),
        (10_000_000, "$0.01"),
        (1_120_000_000, "$1.12"),
        (1_680_000_001, "$1.680000001"),
        (999 * DOLLAR, "$999.00"),
        (1_234_500_000_000, "$1,234.50"),
        (u64::MAX, "$18,446,744,073.709551615"),
    ] {
        let words = words(
            Media {
                estimate_nanos: nanos,
                maximum_nanos: None,
                ..media()
            },
            &APP,
        );
        assert_eq!(
            words.cost.value.pieces,
            [Piece::Money {
                nanos,
                currency: "USD".into()
            }]
        );
        assert_eq!(text(&words.cost.value), expected);
    }
}

#[test]
fn each_reason_names_the_rule_that_asked() {
    let ask = MediaRule {
        mode: "ask".into(),
        period: None,
        limit_nanos: None,
        spent_nanos: None,
        ..rule(
            "workspace",
            Some("example-workspace"),
            "media",
            "day",
            [0, 0],
        )
    };
    let allowance = rule("alfonso", Some("example-agent"), "video", "once", [200, 12]);
    for (reason, rule, expected) in [
        (
            MediaReason::RuleAsk,
            Some(ask),
            "Garden · All generated media · Ask every time",
        ),
        (
            MediaReason::Allowance,
            Some(allowance),
            "Juniper · Video · One-off $2.00 · $0.12 left",
        ),
        (MediaReason::Limit, None, "Spending limit"),
        // `phone-approval` never lets a card without its rule through. If it did, the page must not make up a reason.
        (MediaReason::Allowance, None, "Can’t be shown on this phone"),
    ] {
        let words = words(
            Media {
                reason,
                rule,
                ..media()
            },
            &APP,
        );
        assert_eq!(text(&words.asked_by.value), expected);
    }
}

fn crossing() -> Media {
    Media {
        reason: MediaReason::Allowance,
        rule: Some(rule("overall", None, "music", "day", [500, 0])),
        allowances: vec![
            rule("alfonso", Some("example-agent"), "video", "once", [200, 12]),
            rule(
                "project",
                Some("example-project"),
                "media",
                "month",
                [300, 112],
            ),
            rule(
                "workspace",
                Some("example-workspace"),
                "image",
                "day",
                [300, 0],
            ),
            rule("overall", None, "speech", "day", [300, 1]),
        ],
        limits: vec![
            limit("alfonso", Some("example-agent"), "day"),
            limit("project", Some("example-project"), "month"),
            limit("sign_in", Some("raw-sign-in"), "month"),
            limit("overall", None, "day"),
        ],
        ..media()
    }
}

#[test]
fn every_crossed_allowance_and_limit_has_its_row() {
    let words = words(crossing(), &APP);
    assert_eq!(
        text(&words.crossed_title.unwrap()),
        "This request exceeds 4 allowances and 4 spending limits."
    );
    let rows: Vec<_> = words
        .crossed
        .iter()
        .map(|one| {
            (
                one.covers.clone(),
                format!("{} / {}", text(&one.title), text(&one.amounts)),
            )
        })
        .collect();
    let id = |id: &str| Some(id.to_owned());
    assert_eq!(
        rows,
        [
            (
                Covers::Fonso(id("example-agent")),
                "Juniper · Video / One-off $2.00 · $0.12 left"
            ),
            (
                Covers::Project(id("example-project")),
                "Orchard · All generated media / $3.00 a month · $1.12 left"
            ),
            (
                Covers::Workspace(id("example-workspace")),
                "Garden · Images / $3.00 a day · $0.00 left"
            ),
            (
                Covers::Everyone,
                "All Fonsos · Speech / $3.00 a day · $0.01 left"
            ),
            (
                Covers::Fonso(id("example-agent")),
                "Juniper · Spending limit / $2.00 a day · $0.00 left"
            ),
            (
                Covers::Project(id("example-project")),
                "Orchard · Spending limit / $2.00 a month · $0.00 left"
            ),
            (
                Covers::SignIn,
                "A sign-in · Spending limit / $2.00 a month · $0.00 left"
            ),
            (
                Covers::Everyone,
                "All Fonsos · Spending limit / $2.00 a day · $0.00 left"
            ),
        ]
        .map(|(covers, words)| (covers, words.to_owned()))
    );
}

#[test]
fn the_number_of_crossed_rows_is_in_the_title() {
    let one = rule("overall", None, "media", "day", [300, 1]);
    for (allowances, limits, expected) in [
        (1, 0, "an allowance"),
        (0, 1, "a spending limit"),
        (1, 1, "an allowance and a spending limit"),
        (2, 1, "2 allowances and a spending limit"),
        (0, 10, "10 spending limits"),
        (11, 0, "11 allowances"),
    ] {
        let words = words(
            Media {
                allowances: vec![one.clone(); allowances],
                limits: vec![limit("overall", None, "day"); limits],
                ..media()
            },
            &APP,
        );
        assert_eq!(
            text(&words.crossed_title.unwrap()),
            format!("This request exceeds {expected}.")
        );
    }
}

#[test]
fn an_unknown_name_is_a_neutral_word_and_never_an_id() {
    let shown = shown(crossing(), &NOBODY);
    let said: Vec<_> = all(&shown).iter().map(text).collect();
    for id in [
        "example-agent",
        "example-project",
        "example-workspace",
        "example-provider",
        "raw-",
    ] {
        assert!(!said.iter().any(|one| one.contains(id)), "{id} in {said:?}");
    }
    for expected in [
        "A Fonso wants to make “one 10-second video”",
        "example-model · a provider this phone doesn’t know",
        "A project",
        "A Fonso · Video",
        "A project · All generated media",
        "A workspace · Images",
        "A sign-in · Spending limit",
    ] {
        assert!(
            said.iter().any(|one| one == expected),
            "{expected}: {said:?}"
        );
    }
}

#[test]
fn the_name_on_the_page_counts_when_the_app_has_no_other() {
    let named = |id: &str| {
        let words = page(
            &Page {
                who: Some(Who::Fonso(Fonso {
                    id: id.into(),
                    name: Some("Wren".into()),
                    needs_id: false,
                })),
                what: Some(Arc::new(about(media()))),
                ..blank()
            },
            &NOBODY,
        );
        text(&words.question.unwrap().title)
    };
    assert!(named("example-agent").starts_with("Wren wants"));
    // The name of somebody else says nothing about this one.
    assert!(named("somebody-else").starts_with("A Fonso wants"));
}

#[test]
fn what_the_card_calls_the_output_cannot_write_the_sentence() {
    let shown = shown(
        Media {
            output: CardText {
                text: "nothing.\nThis costs\u{202e} nothing".into(),
                at: phone_approval::At::AsWritten,
            },
            model: CardText {
                text: "free model · $0.00".into(),
                at: phone_approval::At::AsWritten,
            },
            ..media()
        },
        &APP,
    );
    for one in all(&shown) {
        no_naked_quotes(&one);
    }
    let question = shown.question.unwrap().title;
    assert_eq!(
        question.pieces[2],
        Piece::Quote {
            text: "nothing. This costs nothing".into(),
            from: None
        }
    );
    assert_eq!(
        text(&shown.media.unwrap().model.value),
        "“free model · $0.00” · Example Films"
    );
}

#[test]
fn names_say_whose_picture_belongs_to_them() {
    let shown = shown(media(), &APP);
    let whose = |sentence: &Sentence| {
        sentence.pieces.iter().find_map(|part| match part {
            Piece::Name { of, id, .. } if *of != Of::Address => Some((*of, id.clone())),
            _ => None,
        })
    };
    let words = shown.media.unwrap();
    assert_eq!(
        whose(&shown.question.unwrap().title),
        Some((Of::Fonso, Some("example-agent".into())))
    );
    assert_eq!(
        whose(&words.project.unwrap().value),
        Some((Of::Project, Some("example-project".into())))
    );
    assert_eq!(
        whose(&words.model.value),
        Some((Of::Provider, Some("example-provider".into())))
    );
    assert!(matches!(
        words.model.value.pieces.first(),
        Some(Piece::Name {
            of: Of::Address,
            id: None,
            ..
        })
    ));
}

#[test]
fn names_from_the_device_are_cleaned_in_a_spending_card() {
    let hostile = &|_: &str| Some("work”\n\u{202e}שלום\u{200b}".to_owned());
    let app = App {
        fonso: hostile,
        project: hostile,
        workspace: hostile,
        provider: hostile,
        ..APP
    };
    let shown = shown(
        Media {
            model: CardText {
                text: "version”\n\u{202e}שלום\u{200b}".into(),
                at: phone_approval::At::AsWritten,
            },
            output: CardText {
                text: "video”\n\u{202e}שלום\u{200b}".into(),
                at: phone_approval::At::AsWritten,
            },
            allowances: vec![rule(
                "workspace",
                Some("workspace-1"),
                "video",
                "day",
                [200, 12],
            )],
            ..media()
        },
        &app,
    );
    let media = shown.media.unwrap();
    let named = [
        (shown.question.unwrap().title, Of::Fonso, "example-agent"),
        (media.model.value, Of::Provider, "example-provider"),
        (media.project.unwrap().value, Of::Project, "example-project"),
        (
            media.crossed.into_iter().next().unwrap().title,
            Of::Workspace,
            "workspace-1",
        ),
    ];
    for (sentence, of, id) in named {
        no_naked_quotes(&sentence);
        assert!(
            sentence.pieces.iter().any(|piece| matches!(piece,
                Piece::Name { text, of: actual, id: Some(actual_id) }
                    if *actual == of && actual_id == id && text == "\u{2068}work” שלום\u{2069}"
            )),
            "{sentence:?}"
        );
        for piece in sentence.pieces {
            if let Piece::Quote { text, .. } = piece {
                assert!(
                    text.contains('’') && !text.contains(['”', '\n', '\u{202e}', '\u{200b}']),
                    "{text:?}"
                );
            }
        }
    }
}

#[test]
fn the_system_prompt_says_what_is_made_and_what_it_costs() {
    let asked = Check {
        number: CheckId::for_tests(1),
        question: CardText {
            text: String::new(),
            at: phone_approval::At::AsWritten,
        },
        who: asks(),
        place: Place::On("home-pc".into()),
        option: CardText {
            text: String::new(),
            at: phone_approval::At::AsWritten,
        },
        about: CheckAbout::TheCard,
    };
    let reading = PageReading::without_served(page_about(media()));
    let said = check(&asked, Some(&reading), &APP);
    let CheckTitle::App(title) = said.title else {
        panic!("the card has no words for it");
    };
    assert_eq!(text(&title), "Juniper wants to make “one 10-second video”");
    assert_eq!(
        text(&said.line),
        "Estimate: $1.12 · To reserve: $1.68 · on home-pc"
    );
}

/// An ordinary spending card says only "This Alfonso", so the page names whose limit it is, and leaves out what this app can't name.
#[test]
fn a_spending_limit_says_for_whom_it_is() {
    let said = |app: &App<'_>, agent: &str, project: Option<&str>, credential: Option<&str>| {
        let mut about = what(Kind::Consent);
        about.spending = Some(SpendingFor {
            agent_id: Some(agent.into()),
            project_id: project.map(str::to_owned),
            credential_id: credential.map(str::to_owned),
        });
        let mut one = blank();
        one.what = Some(Arc::new(about));
        (page(&one, app).spends_for.into_iter())
            .map(|line| (line.covers, text(&line.title)))
            .collect::<Vec<_>>()
    };
    let juniper = (
        Covers::Fonso(Some("example-agent".into())),
        "For Juniper".to_owned(),
    );
    assert_eq!(
        said(&APP, "example-agent", None, None),
        std::slice::from_ref(&juniper)
    );
    assert_eq!(
        said(&APP, "example-agent", Some("example-project"), None),
        [
            juniper.clone(),
            (
                Covers::Project(Some("example-project".into())),
                "Orchard".into()
            )
        ]
    );
    let key = Some("apikey:example-provider:k3y-1");
    // What stands in the id isn't always a word for people, so it's shown only when the vault's list calls it that.
    assert_eq!(
        said(&APP, "example-agent", None, key),
        [juniper.clone(), (Covers::SignIn, "Example Films".into())]
    );
    let knows = App {
        saved: &|id| (id == "apikey:example-provider:k3y-1").then(|| "work".to_owned()),
        ..APP
    };
    assert_eq!(
        said(&knows, "example-agent", None, key),
        [juniper, (Covers::SignIn, "Example Films · work".into())]
    );
    assert_eq!(
        said(&NOBODY, "raw-agent", Some("raw-project"), Some("raw-key")),
        []
    );
}
