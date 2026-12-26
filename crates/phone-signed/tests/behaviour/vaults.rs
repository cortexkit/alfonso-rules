//! Whose vault a card may name. Somebody who has taken over one computer mustn't get a signature that opens another one's vault.

use std::collections::BTreeSet;

use phone_signed::{CantSign, OnlyNo, Place, Reading, SignedCard, read};
use serde_json::{Value, json, value::to_raw_value};

use crate::requests::{ISSUED, cases};
use crate::support::{
    FILED, Phone, at, by, card_of_statement, home_of, parts, place, sample, statement,
};

const STRANGER: &str = "fed-computer:99999999999999999999999999999999";

/// The card, from the computer with this vault.
fn from(card: &Value, vault: Option<&str>) -> SignedCard {
    let place = Place {
        this_vault: vault.map(str::to_owned),
        ..place()
    };
    match read(&to_raw_value(card).unwrap(), &place) {
        Reading::Here(card) => *card,
        Reading::NotHere(why) => panic!("not here: {why:?}"),
    }
}

/// It can be read and declined, and nothing makes it sign.
fn offers_only_the_no(card: &SignedCard, choices: &[String], name: &str) {
    assert_eq!(card.only_no(), [OnlyNo::OtherVault], "{name}");
    assert!(card.facts().is_some(), "{name}: the person sees what it is");
    assert_eq!(card.choices().count(), 0, "{name}");
    assert_eq!(card.vault_first(), None, "{name}");
    assert!(card.decline().is_some(), "{name}");
    let key = Phone::new(7).key();
    let all: Vec<String> = card.on().to_vec();
    for card in [card.clone(), card.switched(&all)] {
        for choice in choices {
            for now in [ISSUED, FILED] {
                let made = card.prepare(choice, by(&key), at(now));
                assert_eq!(made.unwrap_err(), CantSign::NotOffered, "{name}");
            }
        }
    }
}

fn choices(card: &SignedCard) -> Vec<String> {
    card.choices().map(|choice| choice.id.clone()).collect()
}

/// Every sort of statement that there is, each on its card.
#[test]
fn a_statement_counts_only_on_a_card_of_its_own_computer() {
    let mut seen = BTreeSet::new();
    for case in cases("statements.json", "cases") {
        let name = case["name"].as_str().unwrap();
        let says = parts(&case["statement_b64url"]);
        let card = card_of_statement(&case["statement_b64url"]);
        let vault = says["member_id"].as_str().or(says["computer"].as_str());
        let asked_from = says["asking_member_id"].as_str();
        let version = says["v"].as_str().unwrap().to_owned();
        let Some(vault) = vault else {
            // This vault doesn't know its own id. The yes can only go to the one of the card's computer.
            for its in [None, Some(STRANGER)] {
                assert_eq!(from(&card, its).only_no(), [], "{name}");
            }
            seen.insert((version, "without a vault"));
            continue;
        };
        let right = from(&card, Some(asked_from.unwrap_or(vault)));
        let choices = choices(&right);
        assert_eq!(right.only_no(), [], "{name}");
        assert!(!choices.is_empty(), "{name}");
        // A computer that nobody has asked, and one that the phone can't name.
        offers_only_the_no(&from(&card, Some(STRANGER)), &choices, name);
        offers_only_the_no(&from(&card, None), &choices, name);
        if asked_from.is_some() {
            // The vault forwards a request to the computer that has asked, and has no card of its own for it.
            offers_only_the_no(&from(&card, Some(vault)), &choices, name);
        }
        let sort = if asked_from.is_some() {
            "forwarded"
        } else {
            "its own"
        };
        seen.insert((version, sort));
    }
    let seen: Vec<(&str, &str)> = seen.iter().map(|(v, sort)| (&**v, *sort)).collect();
    let expected = [
        ("ck-secret-flow-connect-statement/v1", "its own"),
        ("ck-secret-flow-connect-statement/v2", "its own"),
        ("ck-secret-flow-credential-statement/v1", "its own"),
        ("ck-secret-flow-credential-statement/v2", "its own"),
        ("ck-secret-flow-statement/v1", "its own"),
        ("ck-secret-flow-statement/v2", "forwarded"),
        ("ck-secret-flow-statement/v3", "forwarded"),
        ("ck-secret-flow-statement/v3", "its own"),
        ("ck-secret-local-use-statement/v1", "forwarded"),
        ("ck-secret-local-use-statement/v1", "its own"),
        ("ck-secret-local-use-statement/v2", "its own"),
        ("ck-secret-use-statement/v1", "its own"),
        ("ck-secret-use-statement/v2", "forwarded"),
        ("ck-secret-use-statement/v3", "forwarded"),
        ("ck-secret-use-statement/v3", "its own"),
        ("ck-secret-use-statement/v4", "its own"),
        ("ck-vault-access-statement/v1", "its own"),
        ("ck-vault-access-statement/v1", "without a vault"),
    ];
    assert_eq!(seen, expected);
}

/// "Once" and "for a day" on the card of a permission are a request of a vault, too. The lasting choices stand on the same card, and
/// nobody can say what else on it is wrong.
#[test]
fn a_permission_with_a_foreign_request_beside_it_leaves_only_the_no() {
    let all = sample("grant-card-alternatives-v1/cases.json");
    let card = &all["served"]["get"]["reply"]["result"];
    let home = home_of(card).expect("it has a request");
    let right = from(card, Some(&home));
    let choices = choices(&right);
    assert_eq!(right.only_no(), []);
    assert!(choices.len() > 2, "{choices:?}");
    offers_only_the_no(&from(card, Some(STRANGER)), &choices, "another vault");
    offers_only_the_no(&from(card, None), &choices, "nobody knows");
}

/// One foreign request among several is enough, also while it's switched off.
#[test]
fn a_foreign_request_among_others_leaves_only_the_no() {
    let all = sample("secret-rule-port-v1/install-card.json");
    let card = &all["paired-phone"]["get"]["reply"]["result"];
    let home = home_of(card).unwrap();
    assert_eq!(from(card, Some(&home)).only_no(), []);
    let mut mixed = card.clone();
    let mut says = parts(&card["flowInstall"]["secrets"][1]["statement_b64url"]);
    says["member_id"] = json!(STRANGER);
    mixed["flowInstall"]["secrets"][1]["statement_b64url"] = statement(&says);
    for its in [&home, STRANGER] {
        let read = from(&mixed, Some(its));
        assert_eq!(read.only_no(), [OnlyNo::Contradiction("member_id")]);
        assert_eq!(read.choices().count(), 0);
    }
}

/// Whatever the card says about its computer is that computer's own word.
#[test]
fn the_card_cannot_say_whose_it_is() {
    let case = &cases("statements.json", "cases")[0];
    let mut card = card_of_statement(&case["statement_b64url"]);
    let says = parts(&case["statement_b64url"]);
    for name in ["computer", "this_vault", "member_id", "asking_member_id"] {
        card[name] = says["member_id"].clone();
    }
    let read = from(&card, Some(STRANGER));
    assert_eq!(read.only_no(), [OnlyNo::OtherVault]);
}

/// A permission alone and a change of settings name no vault, so they don't need to know one.
#[test]
fn cards_without_a_request_do_not_ask_for_it() {
    let all = sample("secret-rule-port-v1/permission-card.json");
    let card = &all["paired-phone"]["get"]["reply"]["result"];
    assert_eq!(from(card, None).only_no(), []);
    assert_eq!(from(card, Some(STRANGER)).only_no(), []);
}
