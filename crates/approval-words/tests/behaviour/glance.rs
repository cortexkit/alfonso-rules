//! The one line about a card in a list.

use super::text;
use approval_words::{App, Device, Headline, glance};
use phone_approval::{
    CardText, Fonso, Glance, GlanceAsker, GlanceLine, GlanceReading, MediaKind, Place,
    SecretGlance, Who,
};
use phone_signed::Decision;

use super::{APP, no_naked_quotes};

fn from(line: GlanceLine, asker: GlanceAsker) -> GlanceReading {
    GlanceReading::without_served(Glance {
        line,
        asker,
        place: Place::On("home-pc".into()),
        expires_at_ms: None,
        state: None,
        protected: false,
    })
}

fn fonso(name: Option<&str>) -> Fonso {
    Fonso {
        id: "agent-1".into(),
        name: name.map(str::to_owned),
        needs_id: false,
    }
}

fn ada() -> GlanceAsker {
    GlanceAsker::Person {
        person: Who::Fonso(fonso(Some("Ada"))),
    }
}

fn line(line: GlanceLine, asker: GlanceAsker) -> String {
    match glance(&from(line, asker), &APP).line {
        Headline::App(sentence) => {
            no_naked_quotes(&sentence);
            text(&sentence)
        }
        Headline::Card(CardText { text: own, .. }) => format!("card: {own}"),
    }
}

#[test]
fn every_line_says_what_the_page_would() {
    let secret = |one| GlanceLine::Secret(one);
    let access = |who, new_plugin| GlanceLine::VaultAccess { who, new_plugin };
    let plugin = || phone_signed::Who::Plugin("notes".into());
    let permission = |decision, count| GlanceLine::Permission { decision, count };
    for (one, expected) in [
        (
            GlanceLine::Question(CardText {
                text: "Open the gate?".into(),
                at: phone_approval::At::AsWritten,
            }),
            "card: Open the gate?",
        ),
        (GlanceLine::Sandbox, "Run one command outside the sandbox?"),
        (GlanceLine::Spending, "Spending limit reached."),
        (permission(Decision::Use, 1), "Allow this access?"),
        (permission(Decision::Use, 3), "Allow these 3 permissions?"),
        (
            permission(Decision::KeepExisting, 2),
            "Keep these 2 permissions?",
        ),
        (
            permission(Decision::InstallAndUse, 2),
            "Install this and allow 2 permissions?",
        ),
        (
            secret(SecretGlance::Use { count: 1 }),
            "Ada wants to use a secret",
        ),
        (
            secret(SecretGlance::Use { count: 3 }),
            "Ada wants to use 3 secrets",
        ),
        (
            secret(SecretGlance::Login {
                name: "work".into(),
                origins: vec!["https://example.com".into()],
            }),
            "Sign in to example.com with the saved login “work”?",
        ),
        (
            secret(SecretGlance::Sudo {
                user: "root".into(),
            }),
            "Ada wants to run a command as the administrator",
        ),
        (
            secret(SecretGlance::Sudo { user: "bob".into() }),
            "Ada wants to run a command as “bob”",
        ),
        (
            secret(SecretGlance::Ssh {
                host: "example.com".into(),
            }),
            "Ada wants to log in to “example.com”",
        ),
        (
            GlanceLine::Settings,
            "A setting was changed in CortexKit’s files",
        ),
        (
            GlanceLine::Install {
                flow: "queue".into(),
            },
            "Install the automation “queue”?",
        ),
        (access(plugin(), true), "Add the plugin “notes”?"),
        (
            access(plugin(), false),
            "Give the plugin “notes” more access?",
        ),
        (
            access(phone_signed::Who::Module("basal".into()), false),
            "Give Automations more access?",
        ),
        (GlanceLine::RecoveryFile, "Make a recovery passkey file"),
        (
            GlanceLine::Unreadable,
            "This version of Alfonso can’t read this request.",
        ),
    ] {
        assert_eq!(line(one, ada()), expected);
    }
}

#[test]
fn a_media_line_begins_with_the_cost_and_holds_apart_what_is_reserved() {
    let media = |reservation_nanos| GlanceLine::Media {
        kind: MediaKind::Video,
        output: CardText {
            text: "one 10-second video".into(),
            at: phone_approval::At::AsWritten,
        },
        estimate_nanos: 1_120_000_000,
        reservation_nanos,
    };
    let fixed = "Cost: $1.12 · Ada: “one 10-second video”";
    assert_eq!(line(media(None), ada()), fixed);
    // An amount that is no higher than the estimate is a fixed cost.
    assert_eq!(line(media(Some(1_120_000_000)), ada()), fixed);
    assert_eq!(
        line(media(Some(1_680_000_000)), ada()),
        "Estimate: $1.12 · To reserve: $1.68 · Ada: “one 10-second video”"
    );
}

#[test]
fn above_the_line_stands_who_asks_or_which_computer() {
    let person = |person| GlanceAsker::Person { person };
    let issuer = |module: &str| GlanceAsker::Issuer {
        module: module.into(),
    };
    for (asker, expected) in [
        (ada(), "Ada asks"),
        (person(Who::Fonso(fonso(None))), "A Fonso asks"),
        (
            person(Who::Worker {
                of: fonso(Some("Ada")),
                title: None,
            }),
            "One of Ada’s workers asks",
        ),
        (
            person(Who::QuickSession { project: None }),
            "A quick session asks",
        ),
        (person(Who::NotNamed), "Approval needed"),
        (issuer("claustrum"), "Credential Vault asks"),
        (issuer("something-new"), "Unnamed service asks"),
        (GlanceAsker::Computer, "From home-pc"),
        (GlanceAsker::ApprovalNeeded, "Approval needed"),
    ] {
        let said = glance(&from(GlanceLine::Unreadable, asker), &APP);
        assert_eq!(text(&said.above), expected);
        assert_eq!(text(&said.place), "On home-pc");
    }
}

#[test]
fn a_list_that_does_not_know_who_asks_does_not_say_that_a_fonso_does() {
    let secret = || GlanceLine::Secret(SecretGlance::Use { count: 1 });
    assert_eq!(
        line(secret(), GlanceAsker::ApprovalNeeded),
        "Something on home-pc wants to use a secret"
    );
    let nobody = GlanceAsker::Person {
        person: Who::Fonso(fonso(None)),
    };
    let iphone = App {
        device: Device::IPhone,
        ..APP
    };
    let Headline::App(said) = glance(&from(secret(), nobody), &iphone).line else {
        panic!("the app's own sentence");
    };
    assert_eq!(
        text(&said),
        "A Fonso this iPhone doesn’t know wants to use a secret"
    );
}

#[test]
fn a_card_for_every_computer_says_so_and_who_has_it() {
    let said = glance(
        &GlanceReading::without_served(Glance {
            place: Place::EveryComputer {
                asked_on: "home-pc".into(),
            },
            ..from(GlanceLine::Sandbox, ada()).into_glance()
        }),
        &APP,
    );
    assert_eq!(text(&said.place), "On every computer");
    assert_eq!(text(&said.asked_on.unwrap()), "Asked on home-pc");
}
