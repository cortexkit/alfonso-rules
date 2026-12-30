use phone_install::phone_signed::OnlyNo;
use phone_install::{Action, Event, NoYes, Pale, SignEnd, SignId, State};

use crate::offers::{ADA, answer_for_ticks, approval_key};
use crate::support::*;
use crate::ticks::plugin;

const PICKED: &str = "catalog.review_picked_grants";
const LIST: &str = "alfonsos";

fn ceremony(phone: &mut Phone) -> (SignId, Vec<u8>) {
    phone.says_yes();
    assert_eq!(phone.state(), State::Signing);
    let [Action::Sign { id, bytes }] = phone.said.as_slice() else {
        panic!("one signature requested")
    };
    (*id, bytes.0.clone())
}

#[test]
fn identical_ticks_cannot_borrow_a_picked_answer_with_an_old_review_digest() {
    let before = plugin("same permissions", 10 * MINUTE);
    let mut after = before.clone();
    after["review_digest"] = json!("fe".repeat(32));
    let selected = json!({LIST: [ADA]});
    let old = answer_for_ticks(&before, &selected, true);
    let mut phone = Phone::with(&before);
    phone.chooses(LIST, ADA, true);
    phone.wait(300);
    let (old_id, old_args) = phone.ask(PICKED);
    assert_eq!(old_args["selections"], selected);
    phone.event(Event::Close);
    phone.opens(&after);
    phone.chooses(LIST, ADA, true);
    phone.wait(300);
    let (id, args) = phone.ask(PICKED);
    assert_eq!(args["review_id"], old_args["review_id"]);
    assert_eq!(args["review_digest"], after["review_digest"]);
    assert_eq!(args["selections"], selected);
    phone.replies(old_id, answer(&old));
    assert_eq!(phone.page().no_yes, Some(NoYes::ReadingTicks));
    phone.replies(id, answer(&old));
    assert_eq!(
        phone.page().no_yes,
        Some(NoYes::CannotSign(Pale::CannotBeSigned(
            OnlyNo::Contradiction("review_digest")
        )))
    );
    phone.says_yes();
    assert!(phone.is_quiet());
}

#[test]
fn an_old_signature_does_not_finish_the_new_computers_ceremony() {
    let before = plugin("first review", 10 * MINUTE);
    let mut after = plugin("second review", 10 * MINUTE);
    after["review_id"] = json!("second-signed-review");
    after["review_digest"] = json!("ee".repeat(32));
    let selected = json!({LIST: [ADA]});
    let mut phone = Phone::with(&before);
    phone.chooses(LIST, ADA, true);
    phone.wait(300);
    let (id, args) = phone.ask(PICKED);
    assert_eq!(args["selections"], selected);
    phone.replies(id, answer(&answer_for_ticks(&before, &selected, true)));
    let (old, old_bytes) = ceremony(&mut phone);
    phone.event(Event::Close);

    let mut asked = asked_for(&after).unwrap();
    asked.computer = ATTIC.to_owned();
    phone.opens_as(asked, &after);
    phone.chooses(LIST, ADA, true);
    phone.wait(300);
    let (id, args) = phone.ask(PICKED);
    assert_eq!(phone.asks()[0].1.computer, ATTIC);
    assert_eq!(args["selections"], selected);
    phone.replies(id, answer(&answer_for_ticks(&after, &selected, true)));
    let (new, new_bytes) = ceremony(&mut phone);
    assert_ne!(old, new);
    phone.event(Event::Signed(
        old,
        SignEnd::Signature(approval_key().sign(&old_bytes)),
    ));
    assert_eq!(phone.state(), State::Signing);
    assert!(phone.is_quiet());

    phone.event(Event::Signed(
        new,
        SignEnd::Signature(approval_key().sign(&new_bytes)),
    ));
    let (_, args) = phone.apply();
    assert_eq!(args["review_id"], "second-signed-review");
    assert_eq!(args["review_digest"], after["review_digest"]);
    assert_eq!(args["selections"], selected);
    assert!(
        phone
            .said
            .iter()
            .any(|action| matches!(action, Action::Apply {call, ..} if call.computer == ATTIC))
    );
}
