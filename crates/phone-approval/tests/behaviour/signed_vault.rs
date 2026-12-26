//! What the page says while a yes is with the Credential Vault, and after it.

use phone_approval::{
    AtVault, By, Ending, Event, LeftOut, Line, NoYes, Outcome, SignedLine, State, StaysOff,
    VaultNews, VaultStage,
};
use serde_json::{Value, json};
use service_answers::VaultCode;

use crate::signed_support::{
    access, connection, handed_of, install, on, own_key, request, request_id, uses,
};
use crate::support::{
    MINUTE, OTHER, OWN, Phone, SECOND, START, STUDIO, answer_of, answered, ended, with,
};

const OPEN: State = State::Open { without: None };

/// A phone whose yes to two requests is with the vault.
fn at_the_vault() -> Phone {
    of(&card())
}

fn card() -> Value {
    uses(&[request(1), request(2)])
}

fn of(card: &Value) -> Phone {
    let mut phone = Phone::signs(card);
    let yes = handed_of(&phone.allows_and_signs()).expect("it's for the vault");
    phone.does(Event::Handed(yes.number, phone_approval::Handed::Kept));
    phone
}

/// There's neither a yes nor a no, whatever is tapped.
fn nothing_can_be_tapped(phone: &mut Phone) {
    phone.waits(SECOND);
    assert_eq!((phone.offered(), phone.signed().yes), (vec![], None));
    assert_eq!(phone.taps("decline"), []);
}

fn a_new_yes_can_be_given(phone: &mut Phone) {
    phone.waits(SECOND);
    assert_eq!(phone.offered(), ["decline"]);
    assert!(handed_of(&phone.allows_and_signs()).is_some());
}

fn left_out(number: u32, code: VaultCode) -> LeftOut {
    LeftOut {
        request: request_id(number),
        code,
    }
}

fn allowed(left_out: Vec<LeftOut>, heard: bool) -> VaultStage {
    VaultStage::Allowed { left_out, heard }
}

#[test]
fn asking() {
    let mut phone = at_the_vault();
    // It says so from the last signature on, and not only when the chain does.
    assert_eq!(phone.state(), State::AtTheVault(AtVault::Asking));
    phone.vault_says(VaultStage::Asking);
    assert_eq!(phone.state(), State::AtTheVault(AtVault::Asking));
    assert_eq!(
        phone.signed().vault.unwrap().name.as_deref(),
        Some("studio")
    );
    nothing_can_be_tapped(&mut phone);
}

#[test]
fn unsure() {
    let mut phone = at_the_vault();
    phone.vault_says(VaultStage::Unsure);
    assert_eq!(phone.state(), State::AtTheVault(AtVault::Unsure));
    nothing_can_be_tapped(&mut phone);
}

#[test]
fn telling() {
    let mut phone = at_the_vault();
    phone.vault_says(VaultStage::Telling);
    assert_eq!(phone.state(), State::AtTheVault(AtVault::Telling));
    nothing_can_be_tapped(&mut phone);
}

#[test]
fn over_allowed_and_what_was_left_out() {
    let mut phone = at_the_vault();
    let left = left_out(2, VaultCode::CredentialReplaced);
    phone.vault_says(allowed(vec![left], true));
    let State::Settled(settled) = phone.state() else {
        panic!("{:?}", phone.state())
    };
    assert_eq!(
        (settled.how, settled.by),
        (Ending::Allowed(None), By::ThisPhone)
    );
    // It's told in the row of the request itself, because nobody can match a list below to several requests.
    let things = phone.signed().things;
    assert_eq!(things[0].left_out, None);
    assert_eq!(things[1].left_out, Some(VaultCode::CredentialReplaced));
    nothing_can_be_tapped(&mut phone);
    // What became of it still comes.
    phone.hears(&with(answered(&card(), "allow", Some(OWN)), |card| {
        card["execution"] = json!("executed");
    }));
    let State::Settled(settled) = phone.state() else {
        panic!("{:?}", phone.state())
    };
    assert_eq!(settled.outcome, Some(Outcome::Done));
}

#[test]
fn over_allowed_and_nobody_has_heard_it() {
    let mut phone = at_the_vault();
    phone.vault_says(allowed(vec![], false));
    assert_eq!(phone.state(), State::AtTheVault(AtVault::NotHeard));
    nothing_can_be_tapped(&mut phone);
}

/// What the vault has allowed is allowed, whatever the card ends with.
#[test]
fn what_the_vault_has_allowed_stays_so() {
    for end in [
        ended(&card(), "expired"),
        ended(&card(), "withdrawn"),
        answered(&card(), "decline", Some(OTHER)),
    ] {
        // Before the vault's word, and after it.
        for is_first in [true, false] {
            let mut phone = at_the_vault();
            if is_first {
                phone.hears(&end);
                assert_eq!(phone.state(), State::AtTheVault(AtVault::Asking));
            }
            phone.vault_says(allowed(vec![], true));
            phone.hears(&end);
            let State::Settled(settled) = phone.state() else {
                panic!("{:?}", phone.state())
            };
            assert_eq!(settled.how, Ending::Allowed(None), "{end}");
            assert_eq!(settled.outcome, None);
        }
    }
}

#[test]
fn over_not_allowed_of_an_automation_names_what_is_missing() {
    let card = install(&[], &[connection(1, true), connection(2, true)]);
    let mut phone = of(&card);
    let stage = VaultStage::NotAllowed {
        granted: vec![request_id(1)],
        refused: vec![left_out(2, VaultCode::GrantConflict)],
    };
    phone.vault_says(stage);
    let line = Line::Signed(SignedLine::VaultNotAllowed {
        granted: vec![request_id(1)],
        refused: vec![left_out(2, VaultCode::GrantConflict)],
    });
    assert_eq!((phone.state(), phone.page().line), (OPEN, Some(line)));
    // The next yes is for all of them again.
    phone.waits(SECOND);
    let yes = handed_of(&phone.allows_and_signs()).unwrap();
    assert_eq!(yes.requests, [request_id(1), request_id(2)]);
    assert!(yes.all_or_nothing);
}

#[test]
fn over_not_allowed_of_others() {
    let mut phone = at_the_vault();
    let refused = vec![
        left_out(1, VaultCode::LimitExceeded),
        left_out(2, VaultCode::LimitExceeded),
    ];
    phone.vault_says(VaultStage::NotAllowed {
        granted: vec![],
        refused,
    });
    assert_eq!(phone.state(), OPEN);
    assert_eq!(on(&phone.signed().things), [true, true]);
    a_new_yes_can_be_given(&mut phone);
}

/// By the table of the refusals: after some the card is read and a new yes is possible, after all others there's only the no.
#[test]
fn over_refused() {
    for (code, reads) in [
        (VaultCode::ApprovalInvalid, true),
        (VaultCode::AlreadyDecided, true),
        (VaultCode::Expired, true),
        (VaultCode::StatementChanged, true),
        (VaultCode::LocalProgramsDisabled, false),
        (VaultCode::HomeElsewhere, false),
        (VaultCode::NotFound, false),
        (VaultCode::PhoneAccessOff, false),
        (VaultCode::PhoneNotRegistered, false),
        (VaultCode::PhoneNotAttested, false),
        (VaultCode::Other("someday".to_owned()), false),
    ] {
        let mut phone = at_the_vault();
        let actions = phone.vault_says(VaultStage::Refused(code.clone()));
        let line = Some(Line::Signed(SignedLine::VaultRefused(code.clone())));
        if reads {
            assert_eq!(phone.state(), State::Looking, "{code:?}");
            assert!(crate::support::read_of(&actions).is_some());
            phone.reads(&card());
        }
        assert_eq!((phone.state(), phone.page().line), (OPEN, line), "{code:?}");
        if reads {
            a_new_yes_can_be_given(&mut phone);
        } else {
            let why = Some(NoYes::VaultRefused(code.clone()));
            assert_eq!(phone.signed().no_yes, why);
            // The same card once more doesn't bring the yes back. Another one does.
            phone.hears(&card());
            assert_eq!(phone.signed().no_yes, why);
            phone.waits(SECOND);
            assert!(answer_of(&phone.taps("decline")).is_some(), "{code:?}");
        }
    }
}

#[test]
fn over_needs_another_yes() {
    let mut phone = at_the_vault();
    phone.vault_says(VaultStage::NeedsAnotherYes);
    let line = Line::Signed(SignedLine::VaultNotReached);
    assert_eq!((phone.state(), phone.page().line), (OPEN, Some(line)));
    a_new_yes_can_be_given(&mut phone);
}

/// Nobody knows. An end of the card that sounds like a no doesn't replace that, and a yes does.
#[test]
fn over_may_be_allowed() {
    for end in [
        ended(&card(), "expired"),
        ended(&card(), "withdrawn"),
        answered(&card(), "decline", Some(OTHER)),
    ] {
        let mut phone = at_the_vault();
        phone.vault_says(VaultStage::MayBeAllowed);
        assert_eq!(phone.state(), State::AtTheVault(AtVault::MayBeAllowed));
        nothing_can_be_tapped(&mut phone);
        phone.hears(&end);
        assert_eq!(
            phone.state(),
            State::AtTheVault(AtVault::MayBeAllowed),
            "{end}"
        );
    }
    let mut phone = at_the_vault();
    phone.vault_says(VaultStage::MayBeAllowed);
    phone.hears(&answered(&card(), "allow", Some(OTHER)));
    let State::Settled(settled) = phone.state() else {
        panic!("{:?}", phone.state())
    };
    assert_eq!(
        (settled.how, settled.by),
        (Ending::Allowed(None), By::AnotherDevice)
    );
}

#[test]
fn over_too_late() {
    let mut phone = at_the_vault();
    let actions = phone.vault_says(VaultStage::TooLate);
    assert_eq!(phone.state(), State::Over);
    assert!(crate::support::read_of(&actions).is_some());
    phone.reads(&ended(&card(), "expired"));
    let State::Settled(settled) = phone.state() else {
        panic!("{:?}", phone.state())
    };
    assert_eq!(settled.how, Ending::Expired);

    // The card itself may live longer than its requests. Then only the no is left, and it's a true answer.
    let mut phone = of(&with(card(), |card| {
        card["expiresAtMs"] = json!(START + 60 * MINUTE)
    }));
    phone.waits(9 * MINUTE);
    phone.vault_says(VaultStage::TooLate);
    phone.reads(&with(card(), |card| {
        card["expiresAtMs"] = json!(START + 60 * MINUTE)
    }));
    assert_eq!(phone.state(), OPEN);
    assert_eq!(phone.signed().no_yes, Some(NoYes::RequestOver));
    assert_eq!(phone.signed().things[0].stays_off, Some(StaysOff::Over));
    assert_eq!(phone.offered(), ["decline"]);
}

/// While the vault is asked, only its end says whether something was allowed. When that is a no, the card's own end counts.
#[test]
fn a_card_that_ends_while_the_vault_is_asked() {
    for (stage, asks) in [
        (VaultStage::Asking, AtVault::Asking),
        (VaultStage::Unsure, AtVault::Unsure),
        (VaultStage::Telling, AtVault::Telling),
    ] {
        let mut phone = at_the_vault();
        phone.vault_says(stage);
        phone.hears(&answered(&card(), "decline", Some(OTHER)));
        assert_eq!(phone.state(), State::AtTheVault(asks));
        // A list from before doesn't bring it back.
        phone.lists(&[card()]);
        assert_eq!(phone.state(), State::AtTheVault(asks));
        phone.vault_says(VaultStage::NeedsAnotherYes);
        let State::Settled(settled) = phone.state() else {
            panic!("{:?}", phone.state())
        };
        assert_eq!(
            (settled.how, settled.by),
            (Ending::Declined(None), By::AnotherDevice)
        );
    }
}

/// The list has lost the card while the vault was asked. Before anything can be tapped again, it's read.
#[test]
fn a_card_that_left_the_list_while_the_vault_was_asked() {
    let mut phone = at_the_vault();
    phone.waits(SECOND);
    phone.lists(&[]);
    assert_eq!(phone.state(), State::AtTheVault(AtVault::Asking));
    phone.vault_says(VaultStage::NeedsAnotherYes);
    assert_eq!(phone.state(), State::Looking);
    phone.reads(&ended(&card(), "withdrawn"));
    assert!(matches!(phone.state(), State::Settled(_)));
}

/// A page that is opened later knows of the yes, also of one from before the app's start. It doesn't offer a second one, and
/// no no beside a doubt.
#[test]
fn a_page_that_is_opened_while_the_vault_is_asked() {
    // The chain has found a line at the start.
    let news = |stage| VaultNews {
        computer: STUDIO.to_owned(),
        id: "el_1".to_owned(),
        round: 0,
        stage,
    };
    for (stage, state) in [
        (VaultStage::Unsure, AtVault::Unsure),
        (VaultStage::MayBeAllowed, AtVault::MayBeAllowed),
        (allowed(vec![], false), AtVault::NotHeard),
    ] {
        let mut before = Phone::new();
        before.does(Event::Vault(news(stage.clone())));
        before.opens(Some(&card()), "el_1");
        let mut after = Phone::signs(&card());
        after.does(Event::Vault(news(stage)));
        for mut phone in [before, after] {
            phone.reads(&card());
            assert_eq!(phone.state(), State::AtTheVault(state));
            nothing_can_be_tapped(&mut phone);
        }
    }
    // A page that was closed with the yes on its way, before the chain has said its first word.
    let mut phone = Phone::signs(&card());
    let yes = handed_of(&phone.allows_and_signs()).unwrap();
    phone.does(Event::Close);
    phone.opens(Some(&card()), "el_1");
    assert_eq!(phone.state(), State::AtTheVault(AtVault::Asking));
    phone.does(Event::Handed(yes.number, phone_approval::Handed::NotSent));
    assert_eq!(
        (phone.state(), phone.page().line),
        (OPEN, Some(Line::NotSent))
    );
    // One that has come to nothing is forgotten.
    let mut phone = at_the_vault();
    phone.vault_says(VaultStage::NeedsAnotherYes);
    phone.opens(Some(&card()), "el_1");
    assert_eq!(phone.state(), OPEN);
}

/// A doubt from before the start is told late, while the no is on its way. The page says the doubt, and the end of the no
/// changes nothing.
#[test]
fn a_doubt_that_is_told_while_a_no_is_on_its_way() {
    let mut phone = Phone::signs(&card());
    let (number, _) = answer_of(&phone.taps("decline")).unwrap();
    phone.vault_says(VaultStage::Unsure);
    assert_eq!(phone.state(), State::AtTheVault(AtVault::Unsure));
    let reply = crate::support::yes(&answered(&card(), "decline", Some(OWN)));
    phone.is_answered(number, reply);
    assert_eq!(phone.state(), State::AtTheVault(AtVault::Unsure));
    phone.vault_says(allowed(vec![], true));
    let State::Settled(settled) = phone.state() else {
        panic!("{:?}", phone.state())
    };
    assert_eq!(settled.how, Ending::Allowed(None));
}

/// Until its computer has answered for the card, a card for the vault offers no yes: the app may have ended just before the
/// last word about another one.
#[test]
fn a_card_for_the_vault_is_read_before_it_offers_a_yes() {
    for (card, waits) in [
        (card(), true),
        (access(), true),
        (uses(&[crate::signed_support::fleet_request(1)]), false),
    ] {
        let mut phone = Phone::new();
        phone.opens(Some(&card), "el_1");
        phone.is_ready();
        phone.waits(SECOND);
        assert_eq!(phone.signed().no_yes, waits.then_some(NoYes::NotReadYet));
        assert_eq!(phone.offered(), ["decline"]);
        phone.reads(&card);
        assert_eq!(phone.signed().no_yes, None);
    }
}

/// The first reading found nothing, and then the card came by itself. It's read once more, or it would never offer a yes.
#[test]
fn a_card_that_comes_by_itself_is_read_too() {
    let mut phone = Phone::new();
    let number = phone.opens(None, "el_1");
    let age = phone.age();
    let refused = phone_approval::Reading::Refused("not_found".to_owned(), age);
    phone.does(Event::Read(number, refused));
    let actions = phone.hears(&card());
    assert!(crate::support::read_of(&actions).is_some());
    phone.is_ready();
    assert_eq!(phone.signed().no_yes, Some(NoYes::NotReadYet));
    phone.reads(&card());
    assert_eq!(phone.signed().no_yes, None);
}

/// Another yes is a new signature with a new time. The bytes of the first never go out again from here.
#[test]
fn another_yes_is_signed_anew() {
    let mut phone = Phone::signs(&card());
    let first = phone.allows_for_sure();
    handed_of(&phone.gives(&first)).unwrap();
    phone.vault_says(VaultStage::NeedsAnotherYes);
    phone.waits(2 * MINUTE);
    let second = phone.allows_for_sure();
    assert_ne!(second.bytes, first.bytes);
    // The first signature doesn't fit the second yes.
    let old = own_key().sign(&first.bytes);
    let actions = phone.does(Event::Signed(
        second.id,
        phone_approval::SignEnd::Signature(old),
    ));
    assert_eq!(handed_of(&actions), None);
}
