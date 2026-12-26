//! "Verify it's you" is switched on or off for all everyday cards while one of them is open.

use phone_approval::{Action, By, Checked, Line, NEW_BUTTONS_WAIT, State};
use phone_approval_fakes::sample;
use serde_json::{Value, json};

use crate::support::{Phone, answer_of, bytes, check_of};

const OPEN: State = State::Open { without: None };

/// The steps that a phone sees of a card while the setting changes three times: each list and each notice.
fn steps() -> Vec<Value> {
    let sample = sample("card-check-setting-v1/switch-while-open.json");
    sample["steps"].as_array().expect("a list").clone()
}

/// The answers in there, and what became of them: one without a check that is refused, and one with it.
fn answers() -> [(Value, Value); 2] {
    let steps = steps().into_iter();
    let steps = steps.filter(|step| step["method"] == "consent.answer");
    let all: Vec<(Value, Value)> = steps
        .map(|step| (step["params"].clone(), step["reply"].clone()))
        .collect();
    all.try_into().expect("two answers")
}

/// The card as it is under this value of the setting.
fn under(card_check: &str) -> Value {
    let steps = steps();
    let set = steps
        .iter()
        .position(|step| step["setting"]["card_check"] == card_check);
    let mut later = steps[set.expect("it's set")..].iter();
    let list = later.find(|step| step["method"] == "consent.list_pending");
    list.expect("a list follows")["reply"]["result"]["records"][0].clone()
}

fn without_features(params: &Value) -> Value {
    let mut params = params.clone();
    params.as_object_mut().unwrap().remove("clientFeatures");
    params
}

#[test]
fn a_card_that_is_open_while_the_setting_changes() {
    let mut phone = Phone::with(&under("tap"));
    let first = phone.page();
    assert!(!phone.offer("allow").needs_check);
    let (mut asks, mut changes) = (false, 0);
    for step in steps() {
        if let Some(value) = step["setting"]["card_check"].as_str() {
            changes += usize::from(asks != (value == "tap_and_check"));
            asks = value == "tap_and_check";
        } else if step["watch_item"]["card"]["state"] == "pending" {
            assert_eq!(phone.hears(&step["watch_item"]["card"]), []);
        } else if step["method"] == "consent.list_pending" {
            let records = step["reply"]["result"]["records"].as_array().unwrap();
            assert_eq!(phone.lists(records), []);
        } else {
            continue;
        }
        if step.get("setting").is_some() {
            continue;
        }
        // It's the same request with the same buttons. Only their words are others.
        let page = phone.page();
        assert_eq!(phone.offer("allow").needs_check, asks);
        assert!(!phone.offer("deny").needs_check);
        assert_eq!((&page.state, &page.line), (&OPEN, &None));
        assert_eq!((page.version, &page.what), (first.version, &first.what));
    }
    assert_eq!((changes, asks), (3, true));

    // Nobody waits for the buttons again: the tap comes in the same moment as the last change.
    let mut phone = Phone::with(&under("tap"));
    phone.hears(&under("tap_and_check"));
    assert!(check_of(&phone.taps("allow")).is_some());
    let mut phone = Phone::with(&under("tap_and_check"));
    phone.hears(&under("tap"));
    let (_, params) = answer_of(&phone.taps("allow")).expect("a tap is enough");
    assert_eq!(params.get("userPresence"), None);
}

/// The phone hasn't heard of the change yet, and the computer refuses the tap.
#[test]
fn a_tap_that_needs_the_check_by_now() {
    let [(bare, refusal), (checked, reply)] = answers();
    let mut phone = Phone::with(&under("tap"));
    let (number, params) = answer_of(&phone.taps("allow")).unwrap();
    assert_eq!(without_features(&params), bare);
    let actions = phone.is_answered(number, bytes(&refusal));
    assert_eq!(answer_of(&actions), None);
    assert_eq!(
        (phone.state(), phone.page().line),
        (OPEN, Some(Line::ConfirmationNowNeeded))
    );
    let later = phone.waits(60_000);
    assert_eq!((answer_of(&later), check_of(&later)), (None, None));
    assert!(phone.offer("allow").needs_check);

    let check = check_of(&phone.taps("allow")).expect("Android is asked now");
    let actions = phone.is_checked(check, Checked::Verified);
    let (number, params) = answer_of(&actions).unwrap();
    assert_eq!(without_features(&params), checked);
    phone.is_answered(number, bytes(&reply));
    let State::Settled(settled) = phone.state() else {
        panic!("{:?}", phone.state())
    };
    assert_eq!(settled.by, By::ThisPhone);

    // The refusal can also come without the card. Then it's read before anything can be tapped.
    let mut phone = Phone::with(&under("tap"));
    let (number, _) = answer_of(&phone.taps("allow")).unwrap();
    let bare = json!({"result": {"ok": false, "code": "elicitation_presence_required"}});
    phone.is_answered(number, bytes(&bare));
    assert_eq!(phone.state(), State::Looking);
    phone.reads(&under("tap_and_check"));
    phone.waits(NEW_BUTTONS_WAIT);
    assert!(check_of(&phone.taps("allow")).is_some());
}

#[test]
fn after_a_presence_refusal_a_stale_card_still_requires_the_check() {
    let mut phone = Phone::with(&under("tap"));
    let (number, _) = answer_of(&phone.taps("allow")).unwrap();
    phone.is_answered(
        number,
        crate::support::no("elicitation_presence_required", Some(&under("tap"))),
    );
    assert_eq!(phone.page().line, Some(Line::ConfirmationNowNeeded));
    phone.waits(NEW_BUTTONS_WAIT);
    let check = check_of(&phone.taps("allow")).unwrap();
    let (number, verified) = answer_of(&phone.is_checked(check, Checked::Verified)).unwrap();
    assert_eq!(verified["userPresence"], checked_member());
    phone.is_answered(
        number,
        crate::support::no("elicitation_presence_required", Some(&under("tap"))),
    );
    assert_eq!(phone.page().line, Some(Line::PhoneNotAccepted));
}

fn checked_member() -> Value {
    answers()[1].0["userPresence"].clone()
}

/// The setting goes to "only a tap" while Android's page is open. The person has just shown who they are, so that counts.
#[test]
fn a_check_goes_on_when_none_is_needed_any_more() {
    let recorded = sample("card-check-setting-v1/phone.json");
    for name in ["website", "sandbox"] {
        let card = |setting: &str| recorded[name][setting]["get"]["reply"]["result"].clone();
        let mut phone = Phone::with(&card("tap_and_check"));
        let answer = &recorded[name]["tap"]["answer"];
        let option = answer["params"]["choiceId"].as_str().unwrap();
        let check = check_of(&phone.taps(option)).expect("it asks for it");
        assert_eq!(phone.hears(&card("tap")), [] as [Action; 0], "{name}");
        assert!(matches!(phone.state(), State::Checking { .. }));
        let actions = phone.is_checked(check, Checked::Verified);
        let (number, params) = answer_of(&actions).expect("it counts");
        // The card asks for nothing now, so the answer says nothing of the check.
        assert_eq!(
            without_features(&params),
            without_features(&answer["params"])
        );
        phone.is_answered(number, bytes(&answer["reply"]));
        assert!(matches!(phone.state(), State::Settled(_)), "{name}");
    }
}
