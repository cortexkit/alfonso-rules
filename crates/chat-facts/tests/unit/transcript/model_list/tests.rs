//! A reply stopped between two steps, in Occipital's recorded pages
//! (`fixtures/phone-reader-catalog-withdrawn-v1`), and with a cause
//! changed where no recording has it.

use serde_json::json;

use super::super::{Ending, Tone, recorded_run};
use super::*;
use crate::clock::Zone;

const WITHDRAWN_PAGE: &[u8] =
    fixture_bytes!("phone-reader-catalog-withdrawn-v1/06-page-run-stopped-withdrawn.json");
const REPLACED_PAGE: &[u8] =
    fixture_bytes!("phone-reader-catalog-withdrawn-v1/07-page-run-stopped-replaced.json");
const UNREADABLE_PAGE: &[u8] =
    fixture_bytes!("phone-reader-catalog-withdrawn-v1/08-page-run-stopped-unreadable.json");

/// The recorded run without a cause, given one that no recording has.
fn with_cause(cause: &str) -> LastRun {
    let mut run = recorded_run(WITHDRAWN_PAGE);
    run.error.as_mut().unwrap().cause = Some(cause.into());
    run
}

/// A reply stopped between two steps reads calmly and says why for each
/// cause; one this app doesn't know reads as any temporary error does and
/// never as withdrawn.
#[test]
fn a_stopped_reply_says_what_is_wrong_with_the_model_list_and_stays_calm() {
    let unchecked = "The reply stopped: Studio couldn\u{2019}t check the list of AI models.";
    for (run, words) in [
        (
            recorded_run(WITHDRAWN_PAGE),
            "The reply stopped: CortexKit no longer trusts its list of AI models.",
        ),
        (recorded_run(UNREADABLE_PAGE), unchecked),
        (with_cause("model_list_refresh_failed"), unchecked),
        (
            recorded_run(REPLACED_PAGE),
            "The reply stopped because the list of AI models changed. Send a message to continue.",
        ),
        (
            with_cause("a_cause_of_next_year"),
            "A temporary error stopped the reply.",
        ),
    ] {
        assert_eq!(
            run.ending_on(0, Zone::Utc, "Studio", crate::Language::English),
            Some(Ending {
                cancelled: false,
                tone: Tone::Stopped,
                words: words.into(),
                said: None,
            }),
            "{:?}",
            run.error
        );
    }
}

/// Earlier steps of the reply ran, so its line never tells the person that
/// sending their message again may work, although each recorded run says
/// that the sender ends the wait, and also when it names a time for it.
#[test]
fn a_stopped_reply_never_offers_to_send_the_message_again() {
    let mut run = with_cause("a_cause_of_next_year");
    for next in [None, Some(60_000)] {
        let awaits = run.awaits.as_mut().expect("the recorded wait");
        assert_eq!(awaits.party, "caller");
        awaits.next_ms = next;
        assert_eq!(
            run.ending(0, Zone::Utc, crate::Language::English)
                .unwrap()
                .words,
            "A temporary error stopped the reply."
        );
    }
}

/// Without a name, a chat this computer serves and one a paired computer
/// serves are told apart.
#[test]
fn a_computer_without_a_name_is_this_one_or_the_other_one() {
    assert_eq!(
        computer_label(Some("Studio"), true, crate::Language::English),
        "Studio"
    );
    assert_eq!(
        computer_label(None, false, crate::Language::English),
        "This computer"
    );
    assert_eq!(
        computer_label(Some(" "), true, crate::Language::English),
        "The other computer"
    );
    // Inside a sentence, the person's own computer needs no name.
    assert_eq!(
        computer_within(Some("Studio"), true, crate::Language::English),
        "Studio"
    );
    assert_eq!(
        computer_within(Some("Studio"), false, crate::Language::English),
        "this computer"
    );
    assert_eq!(
        computer_within(None, false, crate::Language::English),
        "this computer"
    );
    assert_eq!(
        computer_within(Some(" "), true, crate::Language::English),
        "the other computer"
    );
    let run = recorded_run(UNREADABLE_PAGE);
    assert_eq!(
        run.ending(0, Zone::Utc, crate::Language::English)
            .unwrap()
            .words,
        "The reply stopped: This computer couldn\u{2019}t check the list of AI models."
    );
}

/// A `cause` of null in a refusal is no cause, and one that isn't text is
/// one this app doesn't know.
#[test]
fn a_refusals_cause_is_read_whatever_its_shape() {
    let of = |detail| ModelList::of_refusal(Some(&detail));
    assert_eq!(of(json!({"cause": null})), Some(ModelList::Withdrawn));
    assert_eq!(of(json!({"cause": {"newer": "shape"}})), None);
    // A replaced list keeps no message waiting, so a refusal never names it.
    assert_eq!(of(json!({"cause": "model_list_replaced"})), None);
}
