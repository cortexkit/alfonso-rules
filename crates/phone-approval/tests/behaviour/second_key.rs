//! Everyday permissions: one finger introduces the phone's second key, and from then on a tap is enough.

use phone_approval::{
    Action, Answered, Event, Introduce, Introduced, Line, NoCheck, Reading, SecondKey, SignByTap,
    SignEnd, SignedLine, State, TicksAllow,
};
use serde_json::{Value, json};

use crate::choice_support::{
    asks_always, asks_who, behind_with, everyday_row, grant, grant_id, names, question_of, row,
    to_anna,
};
use crate::signed_support::{Key, all_names, decode, own_key, sign_of};
use crate::support::{Phone, SECOND, START, answer_of, id, no, read_of, with};

/// The second key as it would lie in the phone.
fn second() -> Key {
    Key::new(30)
}

fn says(card: Value, word: &str) -> Value {
    with(card, |card| {
        card["options"][1]["grant"]["signing"] = json!(word);
    })
}

/// A Fonso may always use Gmail, which is an everyday permission.
fn everyday_card() -> Value {
    asks_always(grant(1, &[everyday_row("cedar")], START))
}

/// The same on a computer where a tap is enough for it.
fn by_tap() -> Value {
    says(everyday_card(), "tap")
}

/// What the computer says of these ticks: each Fonso may use Gmail, and this word for the key.
fn ticked(card: &Value, number: u64, fonsos: &[&str], word: &str) -> Value {
    let reply = behind_with(card, number, fonsos, START, &names(), everyday_row);
    with(reply, |reply| reply["grants"][0]["signing"] = json!(word))
}

/// A phone with this card open, and this second key.
fn everyday(card: &Value, key: SecondKey) -> Phone {
    let mut phone = Phone::signs(card);
    phone.second = key;
    phone.is_ready();
    phone
}

fn new() -> SecondKey {
    SecondKey::New(second().public())
}

fn known() -> SecondKey {
    SecondKey::Known(second().public())
}

fn tapped(actions: &[Action]) -> Option<SignByTap> {
    actions.iter().find_map(|action| match action {
        Action::SignByTap(sign) => Some((**sign).clone()),
        _ => None,
    })
}

fn introduced(actions: &[Action]) -> Option<Introduce> {
    actions.iter().find_map(|action| match action {
        Action::Introduce(its) => Some((**its).clone()),
        _ => None,
    })
}

/// Android signs with the second key.
fn signs(phone: &mut Phone, sign: &SignByTap) -> Vec<Action> {
    let signature = SignEnd::Signature(second().sign(&sign.bytes));
    phone.does(Event::Signed(sign.id, signature))
}

/// The tap and the finger, up to the introduction.
fn gives_the_finger(phone: &mut Phone) -> Introduce {
    let sign = phone.asks_to_sign("always");
    let actions = phone.gives(&sign);
    assert_eq!(answer_of(&actions), None, "nothing is allowed yet");
    introduced(&actions).expect("the finger was for the introduction")
}

/// The answer carries one permission, signed by the second key.
fn is_by_the_second_key(params: &Value, sign: &SignByTap) {
    let one = &params["grantSignatures"][0];
    assert_eq!(one["grant_id"], json!(grant_id(1)));
    assert_eq!(one["signer"], second().public().fingerprint().as_str());
    assert!(second().fits(&sign.bytes, &decode(&one["signature_b64url"])));
    assert_eq!(params.get("userPresence"), None);
}

fn nothing_was_allowed(phone: &Phone, line: Line) {
    assert_eq!(phone.page().line, Some(line));
    assert_eq!(phone.state(), State::Open { without: None });
}

#[test]
fn one_finger_introduces_the_second_key_and_allows() {
    let mut phone = everyday(&by_tap(), SecondKey::Not);
    assert!(phone.approval.could_take_a_tap());
    let offer = phone.offer("always");
    assert!(offer.needs_check && !offer.then_a_tap_is_enough);

    // Android has made it, and no button is a new one because of that.
    phone.second = new();
    phone.is_ready();
    let offer = phone.offer("always");
    assert!(offer.needs_check && offer.then_a_tap_is_enough);
    let sign = phone.asks_to_sign("always");
    let first = own_key().public();
    let statement: Value = serde_json::from_slice(&sign.bytes).unwrap();
    assert_eq!(statement["v"], "ck-tap-key/v1");
    assert_eq!(
        statement["approval_key_fingerprint"],
        first.fingerprint().as_str()
    );
    let signing = State::Signing {
        length: "always".to_owned(),
    };
    let actions = phone.gives(&sign);
    let its = introduced(&actions).unwrap();
    assert_eq!(
        (its.statement.clone(), actions.len()),
        (sign.bytes.clone(), 1)
    );
    assert!(own_key().fits(&its.statement, &its.signature));
    assert_eq!(phone.state(), signing);

    phone.waits(3 * SECOND);
    phone.second = known();
    assert_eq!(phone.is_ready(), []);
    let actions = phone.does(Event::Introduced(its.id, Introduced::Taken));
    assert_eq!((sign_of(&actions), answer_of(&actions)), (None, None));
    assert_eq!(phone.state(), signing);
    let sign = tapped(&actions).expect("the second key signs");
    let (_, params) = answer_of(&signs(&mut phone, &sign)).expect("the yes leaves");
    assert_eq!(params["choiceId"], "always");
    is_by_the_second_key(&params, &sign);
}

#[test]
fn from_then_on_a_tap_is_enough() {
    let mut phone = everyday(&by_tap(), known());
    let offer = phone.offer("always");
    assert!(!offer.needs_check && !offer.then_a_tap_is_enough);
    let actions = phone.taps("always");
    assert_eq!(sign_of(&actions), None, "nobody is asked");
    let sign = tapped(&actions).unwrap();
    let (_, params) = answer_of(&signs(&mut phone, &sign)).unwrap();
    is_by_the_second_key(&params, &sign);
    let written = format!("{sign:?} {:?}", phone.approval);
    let signature = params["grantSignatures"][0]["signature_b64url"].as_str();
    assert!(!written.contains(signature.unwrap()));
}

/// The same for a permission behind a tick.
#[test]
fn a_tick_alone_can_take_a_tap() {
    let card = asks_who();
    let mut phone = everyday(&card, known());
    let (number, _) = phone.ticks(&["cedar"]);
    // No finger comes after this tap, so nothing but the page keeps it from allowing something that was never in sight.
    phone.has_a_small_screen = true;
    phone.is_told(number, &ticked(&card, 1, &["cedar"], "tap"));
    phone.waits(SECOND);
    assert_eq!(phone.taps("allow"), []);
    phone.has_a_small_screen = false;
    phone.does(Event::Tick);
    phone.waits(SECOND);
    let sign = tapped(&phone.taps("allow")).expect("one permission");
    let (_, params) = answer_of(&signs(&mut phone, &sign)).unwrap();
    is_by_the_second_key(&params, &sign);
}

/// Everything else takes the first key, which is always right.
#[test]
fn the_first_key_signs_everything_else() {
    let both = with(asks_who(), |card| {
        card["options"] = by_tap()["options"].clone();
        card["signatureList"] = json!(true);
    });
    let checked = with(by_tap(), |card| card["requirePresence"] = json!(true));
    let option = with(by_tap(), |card| {
        card["options"][1]["require_presence"] = json!(true);
    });
    let other = with(grant(1, &[everyday_row("cedar")], START), |grant| {
        grant.as_object_mut().unwrap().remove("signing");
    });
    // The computer's word alone isn't enough. This phone has to find an everyday permission in the bytes, too, and in all of them.
    let mixed = [everyday_row("cedar"), row("cedar", "anna@example.com")];
    let cards = [
        says(everyday_card(), "check"),
        says(everyday_card(), "a new word"),
        asks_always(other),
        checked,
        option,
        says(to_anna(), "tap"),
        says(asks_always(grant(1, &mixed, START)), "tap"),
    ];
    for card in cards {
        for key in [new(), known()] {
            let mut phone = everyday(&card, key);
            let offer = phone.offer("always");
            assert!(offer.needs_check && !offer.then_a_tap_is_enough, "{card}");
            assert!(!phone.approval.could_take_a_tap());
            let (_, params) = phone.taps_and_signs("always");
            let signer = own_key().public().fingerprint().as_str().to_owned();
            assert_eq!(params["grantSignatures"][0]["signer"], json!(signer));
        }
    }

    // Two things, although a tap would be enough for each of them.
    let mut phone = everyday(&both, known());
    let (number, _) = phone.ticks(&["marble"]);
    phone.is_told(number, &ticked(&both, 2, &["marble"], "tap"));
    phone.waits(SECOND);
    assert!(phone.offer("always").needs_check);
    assert!(!phone.offer("once").needs_check, "one thing");
    phone.asks_to_sign("always");
}

/// Whatever goes wrong after the finger, nothing was allowed, and the page says so.
#[test]
fn a_second_key_that_is_not_taken_allows_nothing() {
    let not_set_up = Line::Signed(SignedLine::TapNotSetUp);
    let mut phone = everyday(&by_tap(), new());
    let its = gives_the_finger(&mut phone);
    let end = Event::Introduced(its.id, Introduced::NotTaken);
    assert_eq!(phone.does(end), []);
    nothing_was_allowed(&phone, not_set_up.clone());
    // Until the next session the first key signs there.
    phone.second = SecondKey::Not;
    phone.is_ready();
    phone.waits(SECOND);
    phone.taps_and_signs("always");

    // No answer in ten seconds. One that comes later changes nothing.
    let mut phone = everyday(&by_tap(), new());
    let its = gives_the_finger(&mut phone);
    phone.waits(10 * SECOND - 1);
    assert!(matches!(phone.state(), State::Signing { .. }));
    let actions = phone.waits(1);
    assert_eq!(actions, [Action::EndSign(its.id)]);
    nothing_was_allowed(&phone, not_set_up.clone());
    let late = phone.does(Event::Introduced(its.id, Introduced::Taken));
    assert_eq!(late, []);

    // It was taken, and Android can't sign with it, or signs with another, or never answers.
    let bad = SignEnd::Signature(own_key().sign(b"something else"));
    let ends = [
        (Some(SignEnd::KeyGone), not_set_up.clone()),
        (
            Some(SignEnd::NotPossible(NoCheck::Other)),
            not_set_up.clone(),
        ),
        (Some(bad), Line::Signed(SignedLine::WrongSignature)),
        (None, not_set_up),
    ];
    for (end, line) in ends {
        let mut phone = everyday(&by_tap(), new());
        let its = gives_the_finger(&mut phone);
        let actions = phone.does(Event::Introduced(its.id, Introduced::Taken));
        let sign = tapped(&actions).unwrap();
        let actions = match end {
            Some(end) => phone.does(Event::Signed(sign.id, end)),
            None => phone.waits(10 * SECOND),
        };
        assert_eq!((answer_of(&actions), sign_of(&actions)), (None, None));
        nothing_was_allowed(&phone, line);
    }
}

/// What the finger was given for is another card by the time that the second key could sign.
#[test]
fn a_card_that_wants_the_check_by_then_is_not_signed_by_tap() {
    let mut phone = everyday(&by_tap(), new());
    let its = gives_the_finger(&mut phone);
    // For the person that's the same card, so the page doesn't change.
    assert_eq!(phone.hears(&says(everyday_card(), "check")), []);
    let actions = phone.does(Event::Introduced(its.id, Introduced::Taken));
    assert_eq!(actions, []);
    nothing_was_allowed(&phone, Line::Signed(SignedLine::ChangedMeanwhile));

    // The phone was locked.
    let mut phone = everyday(&by_tap(), new());
    let its = gives_the_finger(&mut phone);
    phone.does(Event::Signed(its.id, SignEnd::Cancelled));
    nothing_was_allowed(&phone, Line::NothingApproved);
    let late = phone.does(Event::Introduced(its.id, Introduced::Taken));
    assert_eq!(late, []);
}

/// Android can bring the app back a moment after the finger.
#[test]
fn the_second_key_waits_until_the_card_is_on_the_screen() {
    let mut phone = everyday(&by_tap(), new());
    let its = gives_the_finger(&mut phone);
    phone.does(Event::InFront(false));
    let taken = Event::Introduced(its.id, Introduced::Taken);
    assert_eq!(phone.does(taken), []);
    phone.waits(5 * SECOND);
    let actions = phone.does(Event::InFront(true));
    let sign = tapped(&actions).expect("now it signs");
    // Once it's asked, the yes goes on.
    phone.does(Event::InFront(false));
    assert!(answer_of(&signs(&mut phone, &sign)).is_some());
}

/// The option promised a tap, and Android can't keep that. The same press asks for the finger.
#[test]
fn a_second_key_that_cannot_sign_gives_way_to_the_finger() {
    for end in [SignEnd::KeyGone, SignEnd::NotPossible(NoCheck::Other)] {
        let mut phone = everyday(&by_tap(), known());
        let sign = tapped(&phone.taps("always")).unwrap();
        let actions = phone.does(Event::Signed(sign.id, end));
        let sign = sign_of(&actions).expect("the finger is asked for");
        let (_, params) = answer_of(&phone.gives(&sign)).unwrap();
        let signer = own_key().public().fingerprint().as_str().to_owned();
        assert_eq!(params["grantSignatures"][0]["signer"], json!(signer));
    }
}

/// The computer wants the check after all. Then this card stays with the first key, whatever it says, also when it's opened again.
#[test]
fn a_refused_tap_is_not_tried_again() {
    let codes = [
        "elicitation_presence_required",
        "elicitation_invalid_answer",
    ];
    for code in codes {
        let card = by_tap();
        let mut phone = everyday(&card, known());
        let sign = tapped(&phone.taps("always")).unwrap();
        let (number, _) = answer_of(&signs(&mut phone, &sign)).unwrap();
        phone.is_answered(number, no(code, Some(&card)));
        nothing_was_allowed(&phone, Line::NothingApproved);
        phone.waits(SECOND);
        assert!(phone.offer("always").needs_check);
        phone.asks_to_sign("always");

        phone.does(Event::Close);
        phone.opens(Some(&card), id(&card));
        phone.is_ready();
        phone.waits(SECOND);
        assert!(phone.offer("always").needs_check, "{code}");
    }
}

/// Another signature would be a contradiction, so the same goes out again, and nobody signs a second time.
#[test]
fn after_a_lost_answer_the_tap_goes_again_as_it_was() {
    let card = by_tap();
    let mut phone = everyday(&card, known());
    let sign = tapped(&phone.taps("always")).unwrap();
    let (number, first) = answer_of(&signs(&mut phone, &sign)).unwrap();
    phone.does(Event::Answered(number, Answered::NotKnown(None)));
    assert!(read_of(&phone.reads(&card)).is_none());
    phone.waits(SECOND);
    let actions = phone.taps("always");
    assert_eq!((tapped(&actions), sign_of(&actions)), (None, None));
    assert_eq!(answer_of(&actions).unwrap().1, first);
}

/// What was made is the last word: a phone that is told of another first key throws the yes away.
#[test]
fn another_first_key_ends_a_yes_that_waits() {
    let mut phone = everyday(&by_tap(), new());
    let its = gives_the_finger(&mut phone);
    let other = phone_approval::Signer {
        key: Key::new(8).public(),
        ..crate::signed_support::signer()
    };
    phone.second = SecondKey::Not;
    let here = phone_approval::SigningHere::Ready(Box::new(other));
    assert_eq!(phone.may_sign(here), [Action::EndSign(its.id)]);
    nothing_was_allowed(&phone, Line::Signed(SignedLine::ChangedMeanwhile));
}

// ---- The person changes on the computer whether a tap is enough ----

/// The button stays where it is and means the same, so a tap on it counts at once. Only the finger is asked for now.
#[test]
fn an_option_that_wants_the_check_since_takes_the_finger() {
    let mut phone = everyday(&by_tap(), known());
    let page = phone.page();
    assert!(!phone.offer("always").needs_check);
    phone.hears(&says(everyday_card(), "check"));
    assert!(phone.offer("always").needs_check);
    assert_eq!(
        (phone.page().version, phone.page().line),
        (page.version, None)
    );
    phone.asks_to_sign("always");
    // And back.
    let mut phone = everyday(&says(everyday_card(), "check"), known());
    phone.hears(&by_tap());
    assert!(!phone.offer("always").needs_check);
    assert!(tapped(&phone.taps("always")).is_some());
}

/// The card says nothing of what stands behind the ticks, so with a change it's the same card. The computer is asked once more for the same
/// ticks. Until it has answered, the first key signs. What the ticks allow is known all the while, and the button can be tapped.
#[test]
fn ticks_are_asked_for_again_when_the_computer_says_that_something_has_changed() {
    let card = asks_who();
    let open = || {
        let mut phone = everyday(&card, known());
        let (number, params) = phone.ticks(&["cedar"]);
        phone.is_told(number, &ticked(&card, 1, &["cedar"], "tap"));
        phone.waits(SECOND);
        assert!(!phone.offer("allow").needs_check);
        (phone, params)
    };
    let (mut phone, params) = open();
    let page = phone.page();
    let is_as_before = |phone: &Phone| {
        let now = phone.page();
        assert_eq!(now.ticks_allow, page.ticks_allow);
        assert_eq!((now.version, now.choices), (page.version, page.choices));
        assert!(phone.offer("allow").is_ready);
    };
    let (number, again) = question_of(&phone.hears(&card)).expect("it's asked again");
    assert_eq!(again, params);
    assert!(phone.offer("allow").needs_check, "nobody knows it");
    is_as_before(&phone);
    phone.is_told(number, &ticked(&card, 1, &["cedar"], "check"));
    assert!(phone.offer("allow").needs_check);
    is_as_before(&phone);
    phone.asks_to_sign("allow");

    // Something else had changed, or it's back. Two changes in a row: only the answer to the last question counts.
    let (mut phone, _) = open();
    let (first, _) = question_of(&phone.hears(&card)).unwrap();
    let (last, _) = question_of(&phone.hears(&card)).unwrap();
    phone.is_told(first, &ticked(&card, 1, &["cedar"], "check"));
    phone.is_told(last, &ticked(&card, 1, &["cedar"], "tap"));
    assert!(!phone.offer("allow").needs_check);
    assert!(tapped(&phone.taps("allow")).is_some());

    // There's no answer. The first key is always right, and it's asked again with the next look.
    let (mut phone, _) = open();
    let (number, _) = question_of(&phone.hears(&card)).unwrap();
    phone.does(Event::Read(number, Reading::Failed));
    is_as_before(&phone);
    assert!(phone.offer("allow").needs_check);
    let (number, _) = question_of(&phone.does(Event::LookAgain)).expect("once more");
    phone.is_told(number, &ticked(&card, 1, &["cedar"], "tap"));
    assert!(!phone.offer("allow").needs_check);

    // The names of the computers have changed meanwhile. That makes the old word no truer.
    let (mut phone, _) = open();
    phone.hears(&card);
    let mut names = all_names();
    names.computers.own_names.clear();
    phone.does(Event::Names(names));
    assert!(phone.offer("allow").needs_check);

    // The change comes while the first question is still open. Its answer can be from before.
    let mut phone = everyday(&card, known());
    let (first, _) = phone.ticks(&["cedar"]);
    let (last, _) = question_of(&phone.hears(&card)).expect("it's asked again");
    phone.is_told(first, &ticked(&card, 1, &["cedar"], "tap"));
    assert_eq!(phone.page().ticks_allow, Some(TicksAllow::Reading));
    phone.is_told(last, &ticked(&card, 1, &["cedar"], "check"));
    assert!(phone.offer("allow").needs_check);
}

/// The computer still says "tap" for the ticks, and has refused one. A second refusal would only come again.
#[test]
fn a_refused_tap_on_ticks_is_not_tried_again() {
    let card = asks_who();
    let mut phone = everyday(&card, known());
    let (number, _) = phone.ticks(&["cedar"]);
    phone.is_told(number, &ticked(&card, 1, &["cedar"], "tap"));
    phone.waits(SECOND);
    let sign = tapped(&phone.taps("allow")).unwrap();
    let (number, _) = answer_of(&signs(&mut phone, &sign)).unwrap();
    phone.is_answered(number, no("elicitation_presence_required", Some(&card)));
    nothing_was_allowed(&phone, Line::NothingApproved);
    if let Some((number, _)) = question_of(&phone.hears(&card)) {
        phone.is_told(number, &ticked(&card, 1, &["cedar"], "tap"));
    }
    phone.waits(SECOND);
    assert!(phone.offer("allow").needs_check);
    phone.asks_to_sign("allow");
}
