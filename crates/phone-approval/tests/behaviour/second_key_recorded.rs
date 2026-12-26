//! The stories that Approvals itself has recorded of a phone whose second key signs after a tap: what the page says in each, what it has
//! signed with which key, and that every call leaves as it was recorded.

use phone_approval::{
    Action, AnswerId, Answered, By, Ending, Event, Line, SecondKey, SignByTap, SignEnd, SignedLine,
    Signer, SigningHere, State,
};
use phone_signed::PublicKey;
use serde_json::Value;

use crate::choices::{as_sent, ticks_as_recorded, without_features};
use crate::signed_support::{decode, recorded, sign_of};
use crate::support::{Phone, SECOND, answer_of, bytes, id, read_of};

fn all() -> Value {
    recorded("option-grant-v1/tap.json")
}

/// The first card in the reply to this call.
fn card_in(call: &Value) -> Value {
    let result = &call["reply"]["result"];
    [&result["records"][0], &result["elicitation"], result]
        .into_iter()
        .find(|its| its["elicitationId"].is_string())
        .expect("a card")
        .clone()
}

/// A phone with both recorded keys, of which the computer knows both, and this card open at the time of its recording.
fn opens(all: &Value, card: &Value) -> Phone {
    let key = |list: &str| {
        let key = &all["key_book"][list][0]["public_key_b64url"];
        PublicKey::new(&decode(key)).unwrap()
    };
    let mut phone = Phone::new();
    phone.now.real = 10_000 - SECOND;
    phone.opens(Some(card), id(card));
    phone.reads(card);
    phone.second = SecondKey::Known(key("tap_devices"));
    phone.may_sign(SigningHere::Ready(Box::new(Signer {
        key: key("devices"),
        pairing: None,
        session: None,
    })));
    phone.waits(SECOND);
    phone
}

fn by_tap(actions: &[Action]) -> Option<SignByTap> {
    actions.iter().find_map(|action| match action {
        Action::SignByTap(sign) => Some((**sign).clone()),
        _ => None,
    })
}

fn signature_in(call: &Value) -> SignEnd {
    let params = &call["params"];
    let one = &params["grantSignatures"][0]["signature_b64url"];
    let of_several = &params["grantListSignature"]["signature_b64url"];
    SignEnd::Signature(decode(if one.is_string() { one } else { of_several }))
}

/// The same press as in the recording. It takes this key, over the recorded bytes, and then exactly the recorded call leaves.
fn answers(phone: &mut Phone, case: &Value, call: &str, with: &str) -> AnswerId {
    let call = &case[call];
    let option = call["params"]["choiceId"].as_str().unwrap();
    let is_a_tap = with == "signed_with_tap";
    assert_eq!(phone.offer(option).needs_check, !is_a_tap);
    let actions = phone.taps(option);
    let (sign, bytes) = match (sign_of(&actions), by_tap(&actions)) {
        (Some(sign), None) if !is_a_tap => (sign.id, sign.bytes),
        (None, Some(sign)) if is_a_tap => (sign.id, sign.bytes),
        other => panic!("{other:?}"),
    };
    assert_eq!(bytes, decode(&case[with]["text_b64url"]));
    let actions = phone.does(Event::Signed(sign, signature_in(call)));
    let (number, params) = answer_of(&actions).expect("the yes leaves");
    assert_eq!(without_features(&params), as_sent(&call["params"]));
    number
}

fn is_replied(phone: &mut Phone, number: AnswerId, call: &Value) -> Vec<Action> {
    let reply = &call["reply"];
    let end = match reply.get("error") {
        Some(error) => Answered::Refused {
            code: error["code"].as_str().unwrap().to_owned(),
            message: error["message"].as_str().unwrap().to_owned(),
        },
        None => Answered::Answered(bytes(reply), phone.age()),
    };
    phone.does(Event::Answered(number, end))
}

fn is_allowed_by_us(phone: &Phone) {
    let State::Settled(settled) = phone.state() else {
        panic!("{:?}", phone.state())
    };
    assert_eq!(settled.by, By::ThisPhone);
    assert!(matches!(settled.how, Ending::Allowed(_)), "{settled:?}");
}

/// Nothing was allowed, and the card still waits.
fn is_open_with(phone: &Phone, line: Option<Line>) {
    assert_eq!(phone.state(), State::Open { without: None });
    assert_eq!(phone.page().line, line);
}

/// This fails when a newer recording has a story for which there's no test below yet.
#[test]
fn every_recorded_story_is_played() {
    let all = all();
    let stories = all.as_object().unwrap().iter();
    let stories = stories.filter(|(_, story)| story.get("file").is_some());
    let names: Vec<&str> = stories.map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "option",
            "option_after_stricter_setting",
            "option_on_card_with_check",
            "sections_with_one_everyday",
            "sections_with_two_everyday",
            "signature_over_something_else",
        ]
    );
    assert_eq!(all["setting"]["card_check"], "tap");
}

#[test]
fn a_tap_is_enough_for_the_permission_behind_an_option() {
    let all = all();
    let case = &all["option"];
    let mut phone = opens(&all, &card_in(&case["list"]));
    let signs = phone.offer("always_exact").signs.unwrap();
    let choice = signs.choice.unwrap();
    // The label of the option speaks of one address. What is signed allows more, and that stands on the button. The phone doesn't know this
    // Fonso by itself, so its id stands there, too.
    let text = "Cedar ‹agent-cedar› may send an email with Gmail.";
    assert_eq!(choice.lines[0].text, text);
    let number = answers(&mut phone, case, "answer", "signed_with_tap");
    is_replied(&mut phone, number, &case["answer"]);
    is_allowed_by_us(&phone);
}

/// The phone hears of the stricter setting only by the refusal. The next yes takes the first key.
#[test]
fn a_tap_that_is_refused_after_a_stricter_setting_gives_way_to_the_finger() {
    let all = all();
    let case = &all["option_after_stricter_setting"];
    let mut phone = opens(&all, &card_in(&case["list"]));
    let refused = "answer_with_tap_refused";
    let number = answers(&mut phone, case, refused, "signed_with_tap");
    is_replied(&mut phone, number, &case[refused]);
    is_open_with(&phone, Some(Line::NothingApproved));
    phone.waits(SECOND);
    let number = answers(&mut phone, case, "answer", "signed_with_check");
    is_replied(&mut phone, number, &case["answer"]);
    is_allowed_by_us(&phone);
}

/// The same when the notice is quicker than the person. Then no tap is refused at all.
#[test]
fn a_stricter_setting_that_is_told_in_time_costs_no_refusal() {
    let all = all();
    let case = &all["option_after_stricter_setting"];
    let mut phone = opens(&all, &card_in(&case["list"]));
    assert!(!phone.offer("always_exact").needs_check);
    phone.hears(&card_in(&case["list_again"]));
    is_open_with(&phone, None);
    let number = answers(&mut phone, case, "answer", "signed_with_check");
    is_replied(&mut phone, number, &case["answer"]);
    is_allowed_by_us(&phone);
}

#[test]
fn a_card_that_asks_for_the_check_itself_takes_the_finger() {
    let all = all();
    let case = &all["option_on_card_with_check"];
    let mut phone = opens(&all, &card_in(&case["get"]));
    let number = answers(&mut phone, case, "answer", "signed_with_check");
    // The refusal of a tap was recorded, too. This phone never sends that one, and reads its reply as what it is.
    let mut other = opens(&all, &card_in(&case["get"]));
    let its = answers(&mut other, case, "answer", "signed_with_check");
    is_replied(&mut other, its, &case["answer_with_tap_refused"]);
    is_open_with(&other, Some(Line::Signed(SignedLine::NotVerified)));

    is_replied(&mut phone, number, &case["answer"]);
    is_allowed_by_us(&phone);
}

/// Two permissions behind the ticks take the first key, also when each of them says that a tap is enough.
#[test]
fn a_tap_never_signs_what_stands_behind_two_sections() {
    let all = all();
    for name in ["sections_with_one_everyday", "sections_with_two_everyday"] {
        let case = &all[name];
        // The card as it waits. It was recorded only in the reply to the refused tap, which doesn't say that a list is taken.
        let mut card = card_in(&case["answer_with_tap_refused"]);
        card["signatureList"] = true.into();
        let mut phone = opens(&all, &card);
        ticks_as_recorded(&mut phone, &case["picked_grants"]);
        let number = answers(&mut phone, case, "answer", "signed_with_check");
        is_replied(&mut phone, number, &case["answer"]);
        is_allowed_by_us(&phone);
    }
}

/// A signature over something else never leaves. If a computer finds one all the same, the card is read again, and although it still says
/// that a tap is enough, the next yes takes the first key.
#[test]
fn a_signature_over_something_else_stays_here() {
    let all = all();
    let case = &all["signature_over_something_else"];
    let card = card_in(&case["get"]);
    let mut phone = opens(&all, &card);
    let sign = by_tap(&phone.taps("always_exact")).unwrap();
    let wrong = signature_in(&case["answer_refused"]);
    let actions = phone.does(Event::Signed(sign.id, wrong));
    assert_eq!(answer_of(&actions), None);
    is_open_with(&phone, Some(Line::Signed(SignedLine::WrongSignature)));

    let mut phone = opens(&all, &card);
    let number = answers(&mut phone, &all["option"], "answer", "signed_with_tap");
    let actions = is_replied(&mut phone, number, &case["answer_refused"]);
    assert!(read_of(&actions).is_some());
    phone.reads(&card_in(&case["get_again"]));
    is_open_with(&phone, Some(Line::NothingApproved));
    phone.waits(SECOND);
    assert!(phone.offer("always_exact").needs_check);
    assert!(sign_of(&phone.taps("always_exact")).is_some());
}
