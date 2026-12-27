//! Whether this phone may sign for a card. The page says it before anybody presses, and the no never depends on it.

use phone_approval::{
    Event, Line, NoYes, NotHere, SignedLine, Signer, Signing, SigningHere, SignsFor, State,
};
use phone_signed::{OnlyNo, VaultFirst};
use serde_json::{Value, json};

use crate::signed_support::{
    HERE, HOME, PAIRING, access_card, access_request, all_names, connection, fleet_request,
    install, permission, request, request_at_home, session, settings, sign_of, signer, unverified,
    uses,
};
use crate::support::{Phone, SECOND, START, answer_of, ended, with};

/// Opens the card, says why this phone can't sign, and looks at what the page offers.
fn offers_only_the_no(card: &Value, why: NotHere) {
    let mut phone = Phone::with(card);
    phone.cannot(why.clone());
    phone.waits(SECOND);
    let signed = phone.signed();
    assert_eq!(signed.yes, None, "{why:?}");
    assert_eq!(signed.no_yes, Some(NoYes::NotHere(why.clone())));
    assert_eq!(phone.state(), State::Open { without: None });
    let (_, params) = answer_of(&phone.taps("decline")).expect("the no works");
    assert_eq!(params["choiceId"], "decline", "{why:?}");
    assert_eq!(params.get("envelope_b64url"), None);
}

#[test]
fn ready_offers_the_yes() {
    let mut phone = Phone::with(&uses(&[fleet_request(1)]));
    phone.is_ready();
    phone.waits(SECOND);
    assert_eq!(phone.signed().no_yes, None);
    assert!(sign_of(&phone.allows()).is_some());
}

#[test]
fn preparing() {
    offers_only_the_no(&uses(&[fleet_request(1)]), NotHere::Preparing);
    // As long as nobody has said anything, it's the same.
    let phone = Phone::with(&settings(0));
    let why = Some(NoYes::NotHere(NotHere::Preparing));
    assert_eq!(phone.signed().no_yes, why);
    assert_eq!(phone.offered(), ["decline"]);
}

#[test]
fn no_screen_lock() {
    offers_only_the_no(&uses(&[fleet_request(1)]), NotHere::NoScreenLock);
}

#[test]
fn not_accepted() {
    offers_only_the_no(&settings(0), NotHere::NotAccepted);
}

#[test]
fn not_accepted_by_the_vaults_computer() {
    offers_only_the_no(&uses(&[request_at_home(1)]), NotHere::NotAcceptedAtTheVault);
}

/// The envelope is checked by the vault's computer and each permission by the card's. With one of the two alone, there's
/// only one computer that has to know the key.
#[test]
fn an_automation_with_both_needs_both_computers() {
    let both = |permissions: &[Value], requests: &[Value]| {
        let phone = Phone::with(&install(permissions, requests));
        let about = phone.approval.signs_for().expect("it could be signed");
        (about.vault.is_some(), about.card_checks_too)
    };
    let (permission, request) = (permission(1, START), connection(1, true));
    assert_eq!(
        both(
            std::slice::from_ref(&permission),
            std::slice::from_ref(&request),
        ),
        (true, true)
    );
    assert_eq!(both(&[], &[request]), (true, false));
    assert_eq!(both(&[permission], &[]), (false, false));
}

/// An app can keep a key of its own for vaults. It has to know which of the two signs before the person presses.
#[test]
fn an_older_statement_names_the_pairing_and_a_newer_one_the_key() {
    let names_the_pairing = |card: &Value| {
        let about = Phone::with(card).approval.signs_for();
        about.expect("it could be signed").names_the_pairing
    };
    let permissions = [permission(1, START)];
    assert!(names_the_pairing(&uses(&[request(1)])));
    assert!(names_the_pairing(&install(&[], &[connection(1, false)])));
    assert!(!names_the_pairing(&install(&[], &[connection(1, true)])));
    assert!(!names_the_pairing(&install(
        &permissions,
        &[connection(1, true)]
    )));
    assert!(!names_the_pairing(&install(&permissions, &[])));
    assert!(!names_the_pairing(&settings(0)));
}

#[test]
fn the_vault_takes_no_phones() {
    offers_only_the_no(&uses(&[request(1)]), NotHere::VaultTakesNoPhones);
}

#[test]
fn the_vault_refuses_this_phone() {
    offers_only_the_no(&uses(&[request(1)]), NotHere::VaultRefusesThisPhone);
}

#[test]
fn the_vault_wants_a_word() {
    let phone = PAIRING.to_owned();
    offers_only_the_no(&uses(&[request(1)]), NotHere::VaultWantsAWord { phone });
}

#[test]
fn the_vault_is_elsewhere() {
    offers_only_the_no(&uses(&[request_at_home(1)]), NotHere::VaultIsElsewhere);
}

#[test]
fn the_vault_is_away() {
    offers_only_the_no(&uses(&[request_at_home(1)]), NotHere::VaultIsAway);
}

/// The older statements name the pairing with the vault's computer. Without one no waiting helps, so it isn't "Preparing".
#[test]
fn a_phone_that_is_not_paired_with_the_vaults_computer() {
    let bare = || {
        SigningHere::Ready(Box::new(Signer {
            pairing: None,
            session: None,
            ..signer()
        }))
    };
    let mut phone = Phone::with(&uses(&[request_at_home(1)]));
    phone.may_sign(bare());
    let why = Some(NoYes::NotHere(NotHere::VaultIsElsewhere));
    assert_eq!(phone.signed().no_yes, why);
    // A new computer needs nothing but the key.
    for card in [
        uses(&[fleet_request(1)]),
        install(&[], &[connection(1, true)]),
    ] {
        let mut phone = Phone::with(&card);
        phone.may_sign(bare());
        assert_eq!(phone.signed().no_yes, None);
    }
}

/// The session belongs to the statement for settings and is gone with the connection.
#[test]
fn settings_need_a_session() {
    let mut phone = Phone::signs(&settings(0));
    assert_eq!(phone.signed().no_yes, None);
    phone.may_sign(SigningHere::Ready(Box::new(Signer {
        session: None,
        ..signer()
    })));
    let why = Some(NoYes::NotHere(NotHere::Preparing));
    assert_eq!(phone.signed().no_yes, why);
    phone.is_ready();
    assert_eq!(phone.allows(), [], "the button is new");
    phone.waits(SECOND);
    assert!(sign_of(&phone.allows()).is_some());
}

/// What is known for another computer or vault doesn't count here.
#[test]
fn what_is_said_for_another_computer_is_not_used() {
    let mut phone = Phone::with(&uses(&[request_at_home(1)]));
    let vault = |id: &str| {
        let vault = Some(id.to_owned());
        Some(VaultFirst { vault })
    };
    let about = |computer: &str, vault| SignsFor {
        computer: computer.to_owned(),
        vault,
        card_checks_too: false,
        names_the_pairing: true,
    };
    let right = about("computer-studio", vault(HOME));
    assert_eq!(phone.approval.signs_for(), Some(right));
    for wrong in [
        about("computer-attic", vault(HOME)),
        about("computer-studio", vault(HERE)),
        about("computer-studio", None),
    ] {
        phone.does(Event::Signing(Signing {
            about: wrong,
            here: SigningHere::Ready(Box::new(signer())),
            clock: Some(0),
            second: phone_approval::SecondKey::Not,
        }));
        let why = Some(NoYes::NotHere(NotHere::Preparing));
        assert_eq!(phone.signed().no_yes, why);
    }
    // And when the card changes to another vault, what was said before is forgotten.
    phone.is_ready();
    assert_eq!(phone.signed().no_yes, None);
    phone.hears(&uses(&[request(1)]));
    let why = Some(NoYes::NotHere(NotHere::Preparing));
    assert_eq!(phone.signed().no_yes, why);
}

/// The caller says it when the question or the answer changes. Opening the same card again changes neither.
#[test]
fn the_same_card_opened_again_still_knows_it() {
    let card = uses(&[fleet_request(1)]);
    let mut phone = Phone::signs(&card);
    let about = phone.approval.signs_for();
    phone.opens(Some(&card), "el_1");
    assert_eq!(phone.approval.signs_for(), about);
    assert_eq!(phone.signed().no_yes, None);
    // Another card with another question knows nothing.
    phone.opens(Some(&uses(&[request(1)])), "el_1");
    phone.reads(&uses(&[request(1)]));
    let why = Some(NoYes::NotHere(NotHere::Preparing));
    assert_eq!(phone.signed().no_yes, why);
}

/// For a moment nothing on the page could be signed, and with that the page has forgotten who signs. The question is the same before and
/// after that moment, so the caller can't see it from the question.
#[test]
fn a_page_says_when_it_has_forgotten_who_signs() {
    let card = settings(0);
    let mut phone = Phone::signs(&card);
    let about = phone.approval.signs_for();
    assert!(phone.approval.knows_who_signs());
    // Another card is opened that isn't there yet, and comes right behind.
    phone.opens(None, "el_1");
    phone.reads(&card);
    assert_eq!(phone.approval.signs_for(), about);
    assert!(!phone.approval.knows_who_signs());
    phone.is_ready();
    assert!(phone.approval.knows_who_signs());
    // The card ends, and the computer asks the same once more under the same id.
    phone.hears(&ended(&card, "expired"));
    phone.hears(&unverified(1));
    assert_eq!(phone.approval.signs_for(), about);
    assert!(!phone.approval.knows_who_signs());
}

/// The time in what is signed is that of the computer which checks it. If it hasn't said one, it's the phone's own.
#[test]
fn the_time_is_that_of_the_computer_that_checks_it() {
    for ahead in [Some(90 * SECOND), Some(-90 * SECOND), None] {
        for card in [
            settings(0),
            uses(&[request_at_home(1)]),
            uses(&[fleet_request(1)]),
        ] {
            let mut phone = Phone::with(&card);
            phone.waits(100 * SECOND);
            let clock = ahead.map(|ahead| phone.now.real - phone.now.steady + ahead);
            phone.may_sign_at(SigningHere::Ready(Box::new(signer())), clock);
            phone.waits(SECOND);
            let expected = phone.now.real + ahead.unwrap_or(0);
            let sign = phone.allows_for_sure();
            let says: Value = serde_json::from_slice(&sign.bytes).unwrap();
            let time = &says["issued_at_ms"];
            let time = time.as_i64().or_else(|| time.as_str()?.parse().ok());
            assert_eq!(time, Some(expected));
        }
    }
}

/// Another key or another session than at the tap: what was made doesn't fit it, so nothing goes out.
#[test]
fn a_key_or_a_session_that_changes_while_the_phone_signs() {
    let other_key = Signer {
        key: crate::signed_support::Key::new(9).public(),
        ..signer()
    };
    let other_session = Signer {
        session: Some(session(2)),
        ..signer()
    };
    for here in [
        SigningHere::Ready(Box::new(other_key)),
        SigningHere::Ready(Box::new(other_session)),
        SigningHere::Not(NotHere::Preparing),
        SigningHere::Not(NotHere::NoScreenLock),
    ] {
        let mut phone = Phone::signs(&settings(0));
        let sign = phone.allows_for_sure();
        let actions = phone.may_sign(here);
        assert_eq!(actions, [phone_approval::Action::EndSign(sign.id)]);
        let line = Line::Signed(SignedLine::ChangedMeanwhile);
        assert_eq!(phone.page().line, Some(line));
        assert_eq!(phone.gives(&sign), []);
    }
    // The same once more, with a clock that has been read again, changes nothing.
    let mut phone = Phone::signs(&settings(0));
    let sign = phone.allows_for_sure();
    let page = phone.page();
    let clock = Some(phone.now.real - phone.now.steady + 40);
    phone.may_sign_at(SigningHere::Ready(Box::new(signer())), clock);
    assert_eq!(phone.page(), page);
    assert!(answer_of(&phone.gives(&sign)).is_some());
}

/// A computer that somebody has taken over sends a request of another computer's vault. Nothing on this page can sign it, and the no
/// works as always.
#[test]
fn a_request_of_another_computers_vault_has_only_the_no() {
    let for_home = with(request(1), |says| says["member_id"] = json!(HOME));
    let forwarded_to_another = with(request_at_home(1), |says| {
        says["asking_member_id"] = json!("fed-computer:33333333333333333333333333333333");
    });
    let fleet_at_home = with(fleet_request(1), |says| says["member_id"] = json!(HOME));
    let connection_at_home = with(connection(1, true), |says| says["member_id"] = json!(HOME));
    let access_at_home = with(access_request(START), |says| {
        says["computer"] = json!(HOME);
    });
    for card in [
        uses(&[for_home]),
        uses(&[forwarded_to_another]),
        uses(&[fleet_at_home]),
        install(&[], &[connection_at_home]),
        access_card(&access_at_home),
    ] {
        let mut phone = Phone::with(&card);
        phone.does(Event::Names(all_names()));
        phone.waits(SECOND);
        assert_eq!(
            phone.approval.signs_for(),
            None,
            "nobody is asked for a signature"
        );
        let signed = phone.signed();
        assert_eq!(signed.only_no, [OnlyNo::OtherVault]);
        assert_eq!((signed.yes, signed.no_yes), (None, Some(NoYes::OnlyNo)));
        assert!(signed.facts.is_some(), "the person sees what was asked for");
        assert!(answer_of(&phone.taps("decline")).is_some());
    }
}

/// Before the phone knows the vault of the card's computer, there's no yes. It comes by itself when it does.
#[test]
fn a_yes_waits_until_the_computers_vault_is_known() {
    let card = uses(&[request(1)]);
    let mut phone = Phone::with(&card);
    let mut unknown = all_names();
    unknown.computers.this_vault = None;
    phone.does(Event::Names(unknown));
    assert_eq!(phone.signed().only_no, [OnlyNo::OtherVault]);
    phone.does(Event::Names(all_names()));
    phone.is_ready();
    phone.waits(SECOND);
    assert_eq!(phone.signed().only_no, []);
    phone.allows_for_sure();
}
