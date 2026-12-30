//! Ticks that allow something for good on all computers: what is asked, what is shown, what is signed, and what goes.

use phone_install::phone_signed::{OnlyNo, TimeState};
use phone_install::{
    Action, AskId, Ended, Event, Line, Millis, NoCheck, NoYes, NotHere, NotSent, Pale, Refusal,
    Reply, SignEnd, SignId, SignedLine, State, TicksAllow, Yes,
};

use crate::offers::*;
use crate::support::*;

const PICKED: &str = "catalog.review_picked_grants";
const GRACE: &str = "agent_0000000000000002";
const SAM: &str = "agent_0000000000000003";
const LIST: &str = "alfonsos";

/// The recorded update of a plugin for which nobody is ticked in advance, with a promise behind its three Fonsos.
pub fn plugin(round: &str, until: Millis) -> Value {
    let mut review = review(
        "plugin-update-picks-preselected.json",
        "phone-plugin-update-picks-preselected-not_accepted-prepare",
    );
    promises(&mut review, 1, round, 1, until);
    review
}

fn good() -> Value {
    plugin("first", 10 * MINUTE)
}

fn ticks(ids: &[&str]) -> Value {
    json!({ LIST: ids })
}

/// The Fonsos in the order of the list.
fn opened(review: &Value, fonsos: &[&str]) -> Phone {
    let mut phone = Phone::with(review);
    phone.reads();
    for fonso in fonsos {
        tick(&mut phone, fonso, true);
    }
    phone
}

fn tick(phone: &mut Phone, fonso: &str, on: bool) {
    let version = phone.page().version;
    phone.event(Event::Choose {
        version,
        list: LIST.to_owned(),
        choice: fonso.to_owned(),
        on,
    });
}

/// The computer is asked for the ticks on the page.
fn asks(phone: &mut Phone) -> (AskId, Value) {
    phone.wait(300);
    phone.ask(PICKED)
}

/// These are ticked, read and seen.
fn read(review: &Value, fonsos: &[&str]) -> Phone {
    let mut phone = opened(review, fonsos);
    let (id, params) = asks(&mut phone);
    let answered = answer_for_ticks(review, &params["selections"], true);
    phone.replies(id, answer(&answered));
    phone.reads();
    phone
}

fn says(phone: &mut Phone) -> Yes {
    let yes = phone.yes();
    phone.event(Event::Yes(yes.clone()));
    yes
}

fn sign_of(phone: &Phone) -> (SignId, Vec<u8>) {
    let [Action::Sign { id, bytes }] = &phone.said[..] else {
        panic!("only a signature: {:?}", phone.said);
    };
    (*id, bytes.0.clone())
}

fn signature(bytes: &[u8]) -> SignEnd {
    SignEnd::Signature(approval_key().sign(bytes))
}

/// The yes, and the finger for it.
fn signs(phone: &mut Phone) {
    says(phone);
    let (id, bytes) = sign_of(phone);
    phone.event(Event::Signed(id, signature(&bytes)));
}

fn sentences(phone: &Phone) -> Vec<String> {
    let Some(TicksAllow::These(all)) = phone.page().ticks_allow else {
        panic!("{:?}", phone.page().ticks_allow);
    };
    let lines = all.iter().flat_map(|its| &its.lines);
    lines.map(|line| line.text.clone()).collect()
}

#[test]
fn the_computer_is_asked_300_ms_after_the_last_tick() {
    let review = good();
    let mut phone = opened(&review, &[ADA]);
    assert_eq!(phone.page().ticks_allow, Some(TicksAllow::Reading));
    assert_eq!(phone.page().no_yes, Some(NoYes::ReadingTicks));
    phone.wait(299);
    tick(&mut phone, SAM, true);
    phone.wait(299);
    assert_eq!(phone.asks(), []);
    phone.wait(1);
    let (id, params) = phone.ask(PICKED);
    assert_eq!(
        params,
        json!({
            "review_id": review["review_id"], "review_digest": review["review_digest"],
            "selections": ticks(&[ADA, SAM]),
        })
    );
    phone.replies(
        id,
        answer(&answer_for_ticks(&review, &params["selections"], true)),
    );
    // The names are this phone's own, and one that it doesn't know has its id.
    assert_eq!(
        sentences(&phone),
        [
            "Ada may read things with Things.".to_owned(),
            format!("Mallory ‹{SAM}› may read things with Things.")
        ]
    );
    // It has only just appeared under the finger.
    let page = phone.page();
    assert!(page.can_say_yes);
    assert_eq!(page.yes_ready_at, phone.now.steady + 700);
    phone.wait(699);
    says(&mut phone);
    assert!(phone.is_quiet());
    phone.wait(1);
    says(&mut phone);
    sign_of(&phone);
}

/// Somebody who ticks one Fonso after another loses no tap when an answer comes in between.
#[test]
fn a_tick_counts_also_right_after_an_answer() {
    let review = good();
    let mut phone = opened(&review, &[ADA]);
    let (id, params) = asks(&mut phone);
    phone.replies(
        id,
        answer(&answer_for_ticks(&review, &params["selections"], true)),
    );
    tick(&mut phone, GRACE, true);
    assert_eq!(phone.page().choosing[0].chosen.len(), 2);
    assert_eq!(phone.page().ticks_allow, Some(TicksAllow::Reading));
}

#[test]
fn ticks_that_promise_nothing_ask_nothing_and_sign_nothing() {
    let mut phone = opened(&good(), &[ADA]);
    tick(&mut phone, ADA, false);
    phone.wait(MINUTE);
    assert_eq!(phone.asks(), []);
    assert_eq!(phone.page().ticks_allow, None);
    says(&mut phone);
    let (_, params) = phone.apply();
    assert_eq!(params["selections"], ticks(&[]));
    assert_eq!(params.get("grant_containers"), None);
}

/// The person is asked once. Only then the request is written down, with what is signed in it, and only then it leaves.
#[test]
fn one_check_for_the_installation_and_all_that_is_ticked() {
    let review = good();
    let mut phone = read(&review, &[ADA, GRACE]);
    says(&mut phone);
    let (id, bytes) = sign_of(&phone);
    assert_eq!(phone.state(), State::Signing);
    assert!(phone.records.is_empty());
    // Nothing on the page behind Android's prompt can be tapped.
    let version = phone.page().version;
    tick(&mut phone, ADA, false);
    phone.event(Event::CheckAgain);
    says(&mut phone);
    assert!(phone.is_quiet() && phone.asks().is_empty());
    assert_eq!(
        (phone.page().version, phone.state()),
        (version, State::Signing)
    );

    phone.event(Event::Signed(id, signature(&bytes)));
    let [
        Action::Keep {
            record,
            signed: Some(signed),
            ..
        },
        Action::Apply { .. },
    ] = &phone.said[..]
    else {
        panic!("{:?}", phone.said);
    };
    let (_, params) = phone.apply();
    assert!(takes(&review, &params, phone.now.real));
    let sent = params["grant_containers"].as_array().expect("containers");
    assert_eq!(sent.len(), 2);
    for one in sent {
        let container = one["container_b64url"].as_str().expect("a text");
        assert!(signed.0.contains(container));
        assert!(!record.0.contains(container), "it lies sealed");
        assert!(
            !format!("{:?} {:?}", phone.said, phone.install).contains(container),
            "a signature belongs into no log"
        );
    }
    assert_eq!(phone.state(), State::Saving);
}

#[test]
fn only_the_answer_for_the_ticks_on_the_page_counts() {
    let review = good();
    let mut old_answer = Value::Null;
    // The first answer comes before the next question, or after it.
    for is_later in [false, true] {
        let mut phone = opened(&review, &[ADA]);
        let (old, params) = asks(&mut phone);
        old_answer = answer_for_ticks(&review, &params["selections"], true);
        tick(&mut phone, GRACE, true);
        if !is_later {
            phone.replies(old, answer(&old_answer));
            assert_eq!(phone.page().ticks_allow, Some(TicksAllow::Reading));
        }
        let (new, params) = asks(&mut phone);
        if is_later {
            phone.replies(old, answer(&old_answer));
            assert_eq!(phone.page().ticks_allow, Some(TicksAllow::Reading));
        }
        let its = answer_for_ticks(&review, &params["selections"], true);
        phone.replies(new, answer(&its));
        assert_eq!(sentences(&phone).len(), 2);
    }

    // The newest question, answered for other ticks.
    let mut phone = opened(&review, &[ADA, GRACE]);
    let (id, _) = asks(&mut phone);
    phone.replies(id, answer(&old_answer));
    let why = OnlyNo::Contradiction("selections");
    assert_eq!(
        phone.page().no_yes,
        Some(NoYes::CannotSign(Pale::CannotBeSigned(why)))
    );
    phone.reads();
    says(&mut phone);
    assert!(phone.is_quiet());
}

#[test]
fn what_could_not_be_read_is_read_again() {
    let review = good();
    let mut phone = opened(&review, &[ADA]);
    let (id, _) = asks(&mut phone);
    phone.replies(id, Reply::NoAnswer);
    let page = phone.page();
    assert_eq!(
        (page.ticks_allow, page.no_yes),
        (Some(TicksAllow::NotRead), Some(NoYes::TicksNotRead))
    );
    phone.event(Event::ReadTicksAgain);
    let (id, _) = phone.ask(PICKED);
    // A word that says nothing about the review.
    phone.replies(id, refused("something_new", &Value::Null));
    assert_eq!(phone.page().ticks_allow, Some(TicksAllow::NotRead));
    // The computer is there again.
    phone.event(Event::Connected(STUDIO.to_owned(), true));
    let (id, params) = phone.ask(PICKED);
    phone.replies(
        id,
        answer(&answer_for_ticks(&review, &params["selections"], true)),
    );
    assert_eq!(sentences(&phone).len(), 1);
    // Then there's nothing to read again.
    phone.event(Event::ReadTicksAgain);
    assert_eq!(phone.asks(), []);
}

#[test]
fn an_answer_for_the_ticks_can_end_the_review() {
    let review = good();
    let mut phone = opened(&review, &[ADA]);
    let (id, _) = asks(&mut phone);
    phone.replies(id, refused("review_expired", &Value::Null));
    assert_eq!(phone.page().no_yes, Some(NoYes::Expired));

    let mut phone = opened(&review, &[ADA]);
    let (id, _) = asks(&mut phone);
    phone.replies(
        id,
        refused("review_replaced", &json!({"review_id": "the next"})),
    );
    assert_eq!(
        phone.ask("catalog.review_get").1["review_id"],
        json!("the next")
    );
    assert_eq!(phone.page().line, Some(Line::ReviewChanged));
}

/// One permission can be signed for a computer that takes no list. Two can't.
#[test]
fn a_computer_that_takes_no_list() {
    let review = good();
    for (fonsos, can) in [(&[ADA][..], true), (&[ADA, GRACE][..], false)] {
        let mut phone = opened(&review, fonsos);
        let (id, params) = asks(&mut phone);
        let its = answer_for_ticks(&review, &params["selections"], false);
        phone.replies(id, answer(&its));
        let no_yes = (!can).then_some(NoYes::CannotSign(Pale::ComputerTooOld));
        assert_eq!(phone.page().no_yes, no_yes);
        // What they would allow is there to be read in any case.
        assert_eq!(sentences(&phone).len(), fonsos.len());
        phone.reads();
        says(&mut phone);
        assert_eq!(phone.is_quiet(), !can);
    }
}

#[test]
fn a_phone_that_cannot_sign_installs_without_the_ticks() {
    let review = good();
    for why in [
        NotHere::Preparing,
        NotHere::NoScreenLock,
        NotHere::NotAccepted,
    ] {
        let mut phone = read(&review, &[ADA]);
        phone.event(cannot_sign(why.clone()));
        let no_yes = NoYes::CannotSign(Pale::NotHere(why));
        assert_eq!(phone.page().no_yes, Some(no_yes));
        phone.reads();
        says(&mut phone);
        assert!(phone.is_quiet());
        tick(&mut phone, ADA, false);
        phone.reads();
        says(&mut phone);
        assert_eq!(phone.apply().1.get("grant_containers"), None);
    }
    // It can now, and that is only just under the finger.
    let mut phone = read(&review, &[ADA]);
    phone.event(cannot_sign(NotHere::Preparing));
    phone.event(signing(STUDIO, "Ada", ready()));
    says(&mut phone);
    assert!(phone.is_quiet());
    phone.reads();
    says(&mut phone);
    sign_of(&phone);
}

#[test]
fn a_check_that_ends_without_a_signature_leaves_the_review_as_it_was() {
    let review = good();
    let ends = [
        (SignEnd::Cancelled, Line::NothingApproved),
        (
            SignEnd::NotPossible(NoCheck::Other),
            Line::NoCheck(NoCheck::Other),
        ),
        (SignEnd::KeyGone, Line::NoCheck(NoCheck::KeyGone)),
        (
            signature(b"something else"),
            Line::Signed(SignedLine::WrongSignature),
        ),
    ];
    for (end, line) in ends {
        let mut phone = read(&review, &[ADA]);
        let before = phone.page();
        says(&mut phone);
        let (id, _) = sign_of(&phone);
        phone.event(Event::Signed(id, end));
        assert_eq!(phone.said, []);
        let page = phone.page();
        assert_eq!((&page.state, page.line), (&State::Reviewing, Some(line)));
        assert_eq!(
            (page.review, page.choosing, page.ticks_allow),
            (before.review, before.choosing, before.ticks_allow)
        );
        // A new yes asks anew.
        phone.reads();
        says(&mut phone);
        let (again, _) = sign_of(&phone);
        assert_ne!(again, id);
    }
}

/// The review runs out while Android asks. It's read anew, and the signature isn't used.
#[test]
fn a_review_that_runs_out_during_the_check() {
    // Once the review itself is over, and once only what the ticks allow.
    for (until, last) in [(20, 10), (2, 2)] {
        let review = plugin("first", until * MINUTE);
        let mut phone = read(&review, &[ADA]);
        phone.wait((last - 1) * MINUTE - phone.now.steady);
        says(&mut phone);
        let (id, bytes) = sign_of(&phone);
        phone.wait(MINUTE);
        assert!(phone.said.contains(&Action::EndSign(id)), "{last}");
        let (_, params) = phone.ask("catalog.review_prepare");
        assert_eq!(params["replaces"], review["review_id"]);
        assert_eq!(phone.page().line, Some(Line::NotSent(NotSent::Expired)));
        phone.event(Event::Signed(id, signature(&bytes)));
        assert_eq!(phone.said, []);
        assert_eq!(phone.state(), State::Checking);
    }
}

#[test]
fn a_sheet_that_is_closed_during_the_check() {
    let mut phone = read(&good(), &[ADA]);
    says(&mut phone);
    let (id, bytes) = sign_of(&phone);
    phone.event(Event::Close);
    assert_eq!(phone.said, [Action::EndSign(id)]);
    phone.event(Event::Signed(id, signature(&bytes)));
    assert_eq!(phone.said, []);
    // Nor does it count for a sheet that was opened meanwhile.
    phone.opens(&good());
    phone.event(Event::Signed(id, signature(&bytes)));
    assert_eq!(phone.said, []);
    assert_eq!(phone.state(), State::Reviewing);
}

/// The words that are signed are those that were read, and the key is the one that they were made for.
#[test]
fn something_changes_during_the_check() {
    let not_any_more = cannot_sign(NotHere::NoScreenLock);
    for event in [signing(STUDIO, "Adele", ready()), not_any_more] {
        let mut phone = read(&good(), &[ADA]);
        says(&mut phone);
        let (id, bytes) = sign_of(&phone);
        phone.event(event);
        assert_eq!(phone.said, [Action::EndSign(id)]);
        let page = phone.page();
        let line = Line::Signed(SignedLine::ChangedMeanwhile);
        assert_eq!((page.state, page.line), (State::Reviewing, Some(line)));
        phone.event(Event::Signed(id, signature(&bytes)));
        assert_eq!(phone.said, []);
    }
    // Names of the other computer are nothing to it.
    let mut phone = read(&good(), &[ADA]);
    says(&mut phone);
    phone.event(signing(ATTIC, "Adele", ready()));
    assert_eq!((&phone.said[..], phone.state()), (&[][..], State::Signing));
}

#[test]
fn nobody_waits_for_a_prompt_for_ever() {
    let mut phone = read(&good(), &[ADA]);
    says(&mut phone);
    let (id, _) = sign_of(&phone);
    phone.wait(3 * MINUTE);
    assert_eq!(phone.said, [Action::EndSign(id)]);
    assert_eq!(phone.page().line, Some(Line::NothingApproved));
}

/// A request whose answer was lost and that never arrived.
fn never_arrived(phone: &mut Phone) -> Value {
    signs(phone);
    let (id, params) = phone.apply();
    phone.ends(id, Ended::NotKnown);
    let (ask, _) = phone.ask("catalog.review_status");
    phone.replies(ask, answer(&json!({"state": "unknown"})));
    assert_eq!(phone.state(), State::NeverArrived);
    params
}

/// The same request has the same bytes, also after a new start of the app, and nobody is asked for a finger again.
#[test]
fn a_request_that_never_arrived_goes_again_with_the_same_signature() {
    let review = good();
    for restarts in [false, true] {
        let mut phone = read(&review, &[ADA, GRACE]);
        let first = never_arrived(&mut phone);
        if restarts {
            phone = phone.restarts();
            phone.event(Event::Open(asked_for(&review).expect("tapped")));
            phone.event(Event::Connected(STUDIO.to_owned(), false));
            phone.wait(MINUTE);
            phone.event(Event::Connected(STUDIO.to_owned(), true));
            let (ask, _) = phone.ask("catalog.review_status");
            phone.replies(ask, answer(&json!({"state": "unknown"})));
            // The key is gone meanwhile, and nobody needs it.
            phone.event(cannot_sign(NotHere::NoScreenLock));
        }
        phone.event(Event::CheckAgain);
        let (ask, _) = phone.ask("catalog.review_get");
        phone.replies(ask, answer(&review));
        // What goes stands on the page once more before the yes.
        let (ask, params) = phone.ask(PICKED);
        assert!(!phone.page().can_say_yes);
        phone.replies(
            ask,
            answer(&answer_for_ticks(&review, &params["selections"], true)),
        );
        let page = phone.page();
        assert!(page.can_say_yes && page.choices_are_fixed);
        assert_eq!(sentences(&phone).len(), 2);
        phone.reads();
        says(&mut phone);
        assert_eq!(phone.apply().1, first);
    }
}

/// The seal is broken. The computer is still asked what became of the request, as after each lost answer, but it never goes again.
#[test]
fn a_request_whose_signature_is_gone_never_goes_again() {
    let review = good();
    let started = || {
        let mut phone = read(&review, &[ADA]);
        never_arrived(&mut phone);
        phone.signed.clear();
        let mut phone = phone.restarts();
        phone.event(Event::Open(asked_for(&review).expect("tapped")));
        phone.event(Event::Connected(STUDIO.to_owned(), false));
        assert_eq!(phone.state(), State::NoReply { is_asking: true });
        phone.wait(MINUTE);
        phone.event(Event::Connected(STUDIO.to_owned(), true));
        let (ask, _) = phone.ask("catalog.review_status");
        (phone, ask)
    };
    let (mut phone, ask) = started();
    phone.replies(ask, answer(&json!({"state": "applied", "generation": 3})));
    assert!(matches!(phone.state(), State::Saved(_)));

    let (mut phone, ask) = started();
    phone.replies(ask, answer(&json!({"state": "unknown"})));
    assert_eq!(phone.state(), State::NeverArrived);
    phone.event(Event::CheckAgain);
    let (_, params) = phone.ask("catalog.review_prepare");
    assert_eq!(params["replaces"], review["review_id"]);
}

/// The storage opens the seal only after the review is on the page once more. Until then the button waits.
#[test]
fn a_signature_that_comes_late_from_the_storage() {
    let review = good();
    for is_there in [true, false] {
        let mut phone = read(&review, &[ADA]);
        let first = never_arrived(&mut phone);
        let kept = phone.signed.first().expect("sealed").clone();
        let (install, said) = phone_install::Install::start(phone.records.clone(), phone.now);
        assert_eq!(said, [Action::FindSigned(kept.0.clone())]);
        phone.install = install;
        phone.event(Event::Computers(names()));
        phone.event(signing(STUDIO, "Ada", ready()));
        phone.event(Event::Connected(STUDIO.to_owned(), true));
        let (ask, _) = phone.ask("catalog.review_status");
        phone.replies(ask, answer(&json!({"state": "unknown"})));
        phone.event(Event::Open(asked_for(&review).expect("tapped")));
        let (ask, _) = phone.ask("catalog.review_status");
        phone.replies(ask, answer(&json!({"state": "unknown"})));
        phone.event(Event::CheckAgain);
        let (ask, _) = phone.ask("catalog.review_get");
        phone.replies(ask, answer(&review));
        let (ask, params) = phone.ask(PICKED);
        let its = answer_for_ticks(&review, &params["selections"], true);
        phone.replies(ask, answer(&its));
        phone.reads();
        assert_eq!(phone.page().no_yes, Some(NoYes::ReadingTicks));
        says(&mut phone);
        assert!(phone.is_quiet());
        let its = is_there.then(|| phone_install::RecordText(kept.1.clone()));
        phone.event(Event::FoundSigned(kept.0, its));
        if is_there {
            phone.reads();
            says(&mut phone);
            assert_eq!(phone.apply().1, first);
        } else {
            phone.ask("catalog.review_prepare");
        }
    }
}

/// One signature is over 64 permissions at most. That is said with the tick, and no computer is asked for it.
#[test]
fn too_many_ticks_are_known_while_ticking() {
    let mut review = good();
    let section = &mut review["picks"]["sections"][0];
    let fonsos: Vec<String> = (0..33)
        .map(|number| format!("agent_{number:016}"))
        .collect();
    let options = fonsos.iter().map(|id| json!({"id": id, "label": id}));
    section["options"] = options.collect();
    section["max"] = json!(33);
    // The owner's library takes 32 in one section, so the last one has none.
    promises(&mut review, 1, "many", 1, 10 * MINUTE);
    let grant = &mut review["picks"]["sections"][0]["grant"];
    grant["records"].as_array_mut().expect("records").pop();
    let first = review["picks"]["sections"][0].clone();
    let sections = review["picks"]["sections"]
        .as_array_mut()
        .expect("sections");
    for (section, key) in ["others", "more"].into_iter().enumerate() {
        let mut other = first.clone();
        other["key"] = json!(key);
        let records = other["grant"]["records"].as_array_mut().expect("records");
        for (number, record) in records.iter_mut().enumerate() {
            record["grant_id"] = json!(format!("{:032x}", 100 * section + number));
        }
        sections.push(other);
    }

    let mut phone = opened(&review, &[]);
    let count = |phone: &Phone| phone.page().permissions.map(|its| (its.ticked, its.most));
    let tick_in = |phone: &mut Phone, list: &str, fonso: &str| {
        phone.event(Event::Choose {
            version: phone.page().version,
            list: list.to_owned(),
            choice: fonso.to_owned(),
            on: true,
        });
    };
    assert_eq!(count(&phone), Some((0, 64)));
    for fonso in &fonsos {
        tick(&mut phone, fonso, true);
    }
    assert_eq!(count(&phone), Some((32, 64)));
    for fonso in &fonsos[..32] {
        tick_in(&mut phone, "others", fonso);
    }
    assert_eq!(count(&phone), Some((64, 64)));
    let page = phone.page();
    assert_eq!(page.no_yes, Some(NoYes::ReadingTicks));
    // The one without a permission counts only where the page comes from.
    assert_eq!(page.choosing[0].only_here, [fonsos[32].clone()]);
    tick_in(&mut phone, "more", &fonsos[0]);
    assert_eq!(count(&phone), Some((65, 64)));
    let why = Pale::CannotBeSigned(OnlyNo::TooManyThings(65));
    assert_eq!(phone.page().no_yes, Some(NoYes::CannotSign(why)));
    phone.wait(MINUTE);
    assert_eq!(phone.asks(), []);
    tick(&mut phone, &fonsos[1], false);
    assert_eq!(phone.page().no_yes, Some(NoYes::ReadingTicks));
}

/// Whoever is ticked in a list without a promise can use it only on the computer of the page, and the page says so.
/// The person would allow something on another computer than they think.
#[test]
fn a_computer_whose_id_another_paired_one_has_too_has_no_name_behind_the_ticks() {
    let mut phone = read(&good(), &[ADA]);
    let first = |phone: &Phone| {
        let Some(TicksAllow::These(all)) = phone.page().ticks_allow else {
            panic!("{:?}", phone.page().ticks_allow);
        };
        all[0].permission.computers[0].clone()
    };
    assert_eq!(first(&phone).name.as_deref(), Some("studio"));
    let mut knows = signing(STUDIO, "Ada", ready());
    let Event::Signing { place, .. } = &mut knows else {
        panic!("it's one")
    };
    let mut twin = place.own_names[0].clone();
    twin.name = "attic".to_owned();
    place.own_names.push(twin);
    phone.event(knows);
    let computer = first(&phone);
    assert_eq!(computer.machine_id, ON[0]);
    assert_eq!((&computer.name, computer.needs_id), (&None, true));
}

#[test]
fn a_tick_that_counts_only_on_one_computer() {
    let mut phone = opened(&good(), &[ADA]);
    assert!(phone.page().choosing[0].only_here.is_empty());
    phone.event(Event::Close);
    let plain = review(
        "plugin-update-picks-preselected.json",
        "phone-plugin-update-picks-preselected-not_accepted-prepare",
    );
    phone.opens(&plain);
    phone.reads();
    tick(&mut phone, ADA, true);
    let page = phone.page();
    assert_eq!(page.choosing[0].only_here, [ADA]);
    assert_eq!((page.permissions, page.ticks_allow), (None, None));

    // Some of a list have a permission, and some have none.
    let mut review = good();
    let grant = &mut review["picks"]["sections"][0]["grant"];
    let records = grant["records"].as_array_mut().expect("records");
    records.retain(|record| record["holders"].get(GRACE).is_none());
    let mut phone = opened(&review, &[ADA, GRACE]);
    assert_eq!(phone.page().choosing[0].only_here, [GRACE]);
    let (id, params) = asks(&mut phone);
    let its = answer_for_ticks(&review, &params["selections"], true);
    phone.replies(id, answer(&its));
    assert_eq!(sentences(&phone).len(), 1);
    phone.reads();
    says(&mut phone);
    sign_of(&phone);
}

/// The computer has something else behind the same ticks, or nobody takes the permissions any more. Then it's another installation.
#[test]
fn what_was_signed_does_not_go_for_anything_else() {
    let review = good();
    let mut phone = read(&review, &[ADA]);
    never_arrived(&mut phone);
    phone.event(Event::CheckAgain);
    let (ask, _) = phone.ask("catalog.review_get");
    phone.replies(ask, answer(&review));
    let (ask, params) = phone.ask(PICKED);
    let mut other = review.clone();
    other["picks"]["sections"][0]["grant"]["issued_at_ms"] = json!(2);
    phone.replies(
        ask,
        answer(&answer_for_ticks(&other, &params["selections"], true)),
    );
    let (_, params) = phone.ask("catalog.review_prepare");
    assert_eq!(params["replaces"], review["review_id"]);
    assert_eq!(phone.page().line, Some(Line::ReviewChanged));

    let review = plugin("first", MINUTE);
    let mut phone = read(&review, &[ADA]);
    never_arrived(&mut phone);
    phone.wait(MINUTE);
    phone.event(Event::CheckAgain);
    let (ask, _) = phone.ask("catalog.review_get");
    phone.replies(ask, answer(&review));
    phone.ask("catalog.review_prepare");
}

/// "This has changed meanwhile." Nothing was installed, the ticks are read again, and only a new finger goes.
#[test]
fn other_permissions_need_a_new_yes_and_a_new_check() {
    let review = good();
    for is_late in [false, true] {
        let mut phone = read(&review, &[ADA]);
        signs(&mut phone);
        let (id, first) = phone.apply();
        if is_late {
            phone.ends(id, Ended::NotKnown);
            let (ask, _) = phone.ask("catalog.review_status");
            let state = json!({"state": "refused", "code": "grant_containers_mismatch"});
            phone.replies(ask, answer(&state));
        } else {
            phone.ends(id, no("grant_containers_mismatch", &Value::Null));
        }
        let page = phone.page();
        assert_eq!(
            (page.state, page.line, page.ticks_allow),
            (
                State::Reviewing,
                Some(Line::PermissionsChanged),
                Some(TicksAllow::Reading)
            )
        );
        assert!(phone.records.is_empty(), "that request is over");
        let (ask, params) = phone.ask(PICKED);
        assert_eq!(params["selections"], ticks(&[ADA]));
        phone.replies(
            ask,
            answer(&answer_for_ticks(&review, &params["selections"], true)),
        );
        phone.reads();
        signs(&mut phone);
        let (_, second) = phone.apply();
        assert_ne!(second["request_key"], first["request_key"]);
        assert!(takes(&review, &second, phone.now.real));
    }
    // Without its review it's a refusal like any other.
    let mut phone = read(&review, &[ADA]);
    signs(&mut phone);
    let (id, _) = phone.apply();
    phone.event(Event::Close);
    phone.ends(id, no("grant_containers_mismatch", &Value::Null));
    phone.event(Event::Open(asked_for(&review).expect("tapped")));
    assert_eq!(phone.state(), State::Refused(Refusal::OtherPermissions));
}

/// A review that is over asks for nothing any more, and nothing on its page waits for an answer that nobody has asked for.
#[test]
fn a_review_that_is_over_reads_no_ticks() {
    let mut phone = opened(&good(), &[ADA]);
    let (id, _) = asks(&mut phone);
    phone.replies(id, refused("review_expired", &Value::Null));
    for event in [
        Event::ReadTicksAgain,
        Event::Connected(STUDIO.to_owned(), true),
    ] {
        phone.event(event);
        phone.wait(MINUTE);
        let page = phone.page();
        assert_eq!(phone.asks(), []);
        assert_eq!(
            (page.ticks_allow, page.no_yes),
            (None, Some(NoYes::Expired))
        );
    }
}

/// More than six rows stand in a sheet, and the yes waits until its last one was on the screen.
#[test]
fn many_rows_have_to_be_read_to_their_end() {
    let mut review = good();
    promises(&mut review, 4, "many", 1, 10 * MINUTE);
    let mut phone = read(&review, &[ADA]);
    let on_a_sheet = |phone: &Phone| phone.page().rows.map(|rows| rows.on_a_sheet);
    assert_eq!(
        (sentences(&phone).len(), on_a_sheet(&phone)),
        (4, Some(false))
    );
    tick(&mut phone, GRACE, true);
    let (id, params) = asks(&mut phone);
    phone.replies(
        id,
        answer(&answer_for_ticks(&review, &params["selections"], true)),
    );
    let page = phone.page();
    let sheet = page.rows.expect("a sheet");
    assert_eq!((sheet.on_a_sheet, sheet.was_read), (true, false));
    assert_eq!((page.no_yes, page.can_say_yes), (None, false));
    assert!(page.waits_for_the_end);
    phone.reads();
    says(&mut phone);
    assert!(phone.is_quiet());
    phone.event(Event::RowsWereRead(sheet.id));
    // The button has only just become one.
    assert!(phone.page().can_say_yes);
    says(&mut phone);
    assert!(phone.is_quiet());
    phone.reads();
    says(&mut phone);
    sign_of(&phone);

    // Other rows are another sheet.
    let mut phone = read(&review, &[ADA, GRACE]);
    let first = phone.page().rows.expect("a sheet");
    tick(&mut phone, SAM, true);
    let (id, params) = asks(&mut phone);
    phone.replies(
        id,
        answer(&answer_for_ticks(&review, &params["selections"], true)),
    );
    phone.event(Event::RowsWereRead(first.id));
    assert!(!phone.page().can_say_yes);
}

/// The rows stand below the list, and the button at the foot of the screen. Even a single row could be out of sight, so the yes waits
/// until it was on the screen, and the page says why.
#[test]
fn one_row_has_to_be_on_the_screen() {
    let review = good();
    let mut phone = opened(&review, &[ADA]);
    phone.has_a_small_screen = true;
    let is_told = |phone: &mut Phone| {
        let (id, params) = asks(phone);
        let its = answer_for_ticks(&review, &params["selections"], true);
        phone.replies(id, answer(&its));
        phone.reads();
        let page = phone.page();
        assert_eq!(page.no_yes, None);
        assert!(!page.can_say_yes && page.waits_for_the_end);
        says(phone);
        assert!(phone.is_quiet());
        page.rows.expect("one row")
    };
    let first = is_told(&mut phone);
    assert_eq!((sentences(&phone).len(), first.on_a_sheet), (1, false));

    // Other ticks are other words.
    tick(&mut phone, GRACE, true);
    assert!(!phone.page().waits_for_the_end, "nothing is there");
    let second = is_told(&mut phone);
    assert_ne!(second.id, first.id);
    phone.event(Event::RowsWereRead(first.id));
    assert!(phone.page().waits_for_the_end);

    phone.event(Event::RowsWereRead(second.id));
    let page = phone.page();
    assert!(page.can_say_yes && !page.waits_for_the_end);
    phone.reads();
    // The same names once more leave the same words, and they stay read.
    phone.event(signing(STUDIO, "Ada", ready()));
    let first = never_arrived(&mut phone);

    // The signature is there already. But it's a new yes, and the person has to see what it's for.
    phone.event(Event::CheckAgain);
    let (ask, _) = phone.ask("catalog.review_get");
    phone.replies(ask, answer(&review));
    let (id, params) = phone.ask(PICKED);
    let its = answer_for_ticks(&review, &params["selections"], true);
    phone.replies(id, answer(&its));
    phone.reads();
    says(&mut phone);
    assert!(phone.is_quiet());
    let rows = phone.page().rows.expect("two rows");
    phone.event(Event::RowsWereRead(rows.id));
    phone.reads();
    says(&mut phone);
    assert_eq!(phone.apply().1, first);

    // Another name is another word.
    let mut phone = read(&review, &[ADA]);
    phone.has_a_small_screen = true;
    phone.event(signing(STUDIO, "Adele", ready()));
    assert!(phone.page().waits_for_the_end);
}

/// The button says before the press that the person will be asked two times.
#[test]
fn the_page_says_when_the_computer_will_ask_too() {
    let mut phone = opened(&good(), &[]);
    assert!(!phone.page().asks_twice);
    tick(&mut phone, ADA, true);
    assert!(!phone.page().asks_twice, "it's CortexKit's own");

    let mut review = review("plugin-picks-packages.json", "phone-three-new-prepare");
    promises(&mut review, 1, "foreign", 1, 10 * MINUTE);
    let mut phone = opened(&review, &[]);
    assert!(!phone.page().asks_twice, "nothing is signed");
    tick(&mut phone, ADA, true);
    assert!(phone.page().asks_twice);
    tick(&mut phone, ADA, false);
    assert!(!phone.page().asks_twice);
    // One foreign package among others is enough.
    let packages = review["packages"].as_array_mut().expect("packages");
    for package in packages.iter_mut().skip(1) {
        package["publisher"]["first_party"] = json!(true);
    }
    assert!(opened(&review, &[ADA]).page().asks_twice);
    review["packages"][0]["publisher"]["first_party"] = json!(true);
    assert!(!opened(&review, &[ADA]).page().asks_twice);
}

/// The storage is full. The finger was for nothing, the page says so, and the signature is forgotten.
#[test]
fn a_signed_request_that_could_not_be_written_down() {
    let mut phone = read(&good(), &[ADA]);
    phone.stores = false;
    let yes = says(&mut phone);
    let (id, bytes) = sign_of(&phone);
    phone.event(Event::Signed(id, signature(&bytes)));
    assert!(phone.applies().is_empty());
    phone.event(Event::NotKept(yes.key));
    let page = phone.page();
    assert_eq!(
        (page.state, page.line),
        (State::Reviewing, Some(Line::NotSent(NotSent::NotStored)))
    );
    phone.reads();
    says(&mut phone);
    sign_of(&phone);
}

/// What couldn't be written down later is said before anybody gives a finger for it.
#[test]
fn an_answer_that_is_too_large_is_none() {
    let review = good();
    let mut phone = opened(&review, &[ADA]);
    let (id, params) = asks(&mut phone);
    let its = answer_for_ticks(&review, &params["selections"], true);
    let mut body = json!({ "result": its }).to_string().into_bytes();
    body.resize((1 << 20) + 1, b' ');
    phone.replies(id, Reply::Answered(body));
    let why = Pale::CannotBeSigned(OnlyNo::Unreadable("grants"));
    assert_eq!(phone.page().no_yes, Some(NoYes::CannotSign(why)));
}

/// The page says how much it is and how much there can be, and other installations that aren't over take of the room. A yes that has its
/// signatures already needs none.
#[test]
fn permissions_that_take_too_much_room() {
    let mut review = good();
    let section = &mut review["picks"]["sections"][0];
    let fonsos: Vec<String> = (0..12)
        .map(|number| format!("agent_{number:016}"))
        .collect();
    let options = fonsos.iter().map(|id| json!({"id": id, "label": id}));
    section["options"] = options.collect();
    section["max"] = json!(12);
    promises(&mut review, 1, "large", 1, 10 * MINUTE);
    let access = review["picks"]["sections"][0]["grant"]["access"][0].clone();
    let many = (0..16).map(|number| {
        let mut one = access.clone();
        one["subject"]["id"] = json!(format!("@example/plugin-{number:02}"));
        let actions = (0..12).map(|action| {
            let mut its = one["actions"][0].clone();
            its["id"] = json!(format!("read-{action:02}"));
            its["label"] = json!(format!(
                "Read everything that number {action} has in this service"
            ));
            its
        });
        one["actions"] = actions.collect();
        one
    });
    let grant = &mut review["picks"]["sections"][0]["grant"];
    grant["access"] = many.collect();
    // Only what is in the rows can have a name.
    grant
        .as_object_mut()
        .expect("a promise")
        .remove("subject_names");
    cingulate_grant::picked(grant, &fonsos).expect("a good promise");
    let ticked: Vec<&str> = fonsos.iter().map(String::as_str).collect();
    let mut phone = opened(&review, &ticked);
    let (id, params) = asks(&mut phone);
    let its = answer_for_ticks(&review, &params["selections"], true);
    phone.replies(id, answer(&its));
    let its = phone.page().permissions.expect("there are some");
    let size = its.size.expect("the computer has said it");
    assert_eq!(its.room, phone_install::SIGNED_ROOM);
    assert!(size > its.room, "{size}");
    assert_eq!(phone.page().no_yes, Some(NoYes::TooLarge));
    phone.reads();
    says(&mut phone);
    assert_eq!(phone.said, []);

    // With fewer it works, and while that installation isn't over, there's less room for the next one.
    for fonso in &fonsos[4..] {
        tick(&mut phone, fonso, false);
    }
    let (id, params) = asks(&mut phone);
    let its = answer_for_ticks(&review, &params["selections"], true);
    phone.replies(id, answer(&its));
    let rows = phone.page().rows.expect("many rows");
    phone.event(Event::RowsWereRead(rows.id));
    phone.reads();
    says(&mut phone);
    let (id, bytes) = sign_of(&phone);
    let its = phone.page().permissions.expect("there are some");
    phone.event(Event::Signed(id, signature(&bytes)));
    let taken: usize = phone.signed.iter().map(|(_, signed)| signed.len()).sum();
    assert!(taken <= its.size.expect("it's known"), "{taken}");
    phone.event(Event::Close);
    let mut other = crate::support::review(
        "plugin-picks-packages.json",
        "phone-three-new-split-prepare",
    );
    promises(&mut other, 1, "other", 1, 10 * MINUTE);
    phone.opens(&other);
    let left = phone
        .page()
        .permissions
        .expect("it promises something")
        .room;
    assert!(left < phone_install::SIGNED_ROOM - taken / 2, "{left}");
}

/// A clock that is wrong by hours. The page says it instead of counting the permissions as over.
#[test]
fn permissions_from_the_future_say_that_a_clock_is_wrong() {
    let mut review = good();
    promises(&mut review, 1, "late", 60 * MINUTE, 70 * MINUTE);
    let mut phone = read(&review, &[ADA]);
    says(&mut phone);
    assert_eq!(phone.said, []);
    let Some(Line::Signed(SignedLine::Time(timing))) = phone.page().line else {
        panic!("{:?}", phone.page().line);
    };
    assert_eq!(timing.state, TimeState::CheckClock);
}

/// The service that has promised is the one that runs the plugin, and nobody can be ticked for somebody else.
#[test]
fn a_promise_that_does_not_fit_takes_the_yes_away() {
    type Change = fn(&mut Value);
    let changes: [Change; 3] = [
        |section| section["grant"]["issuer"] = json!("cerebellum"),
        |section| {
            section["grant"]["records"][0]["holders"][GRACE]["holder"]["agent_id"] = json!("other");
        },
        // Somebody who can't be ticked.
        |section| drop(section["options"].as_array_mut().expect("options").pop()),
    ];
    for change in changes {
        let mut review = good();
        let section = &mut review["picks"]["sections"][0];
        change(section);
        section["max"] = json!(section["options"].as_array().expect("options").len());
        let phone = Phone::with(&review);
        assert_eq!(phone.page().no_yes, Some(NoYes::NotClear { places: 1 }));
        let flaws = phone.page().review.expect("a review").flaws.clone();
        assert_eq!(flaws[0].place, "picks.sections[0].grant");
    }
}

/// The recorded exchanges of the owner. Their review comes from a stand-in: it has a list of a kind that this phone doesn't know, and no
/// facts about its plugin. So its list for Fonsos is put beside the facts of another recorded plugin.
#[test]
fn the_recorded_ticks_go_as_they_went() {
    let recorded = |file: &str, case: &str| -> (Value, Value) {
        let all = phone_signed_fakes::sample(&format!("catalog-option-grants-v1/{file}"));
        let its = all
            .as_array()
            .expect("a list")
            .iter()
            .find(|its| its["case"] == case)
            .expect("this case");
        let read = |name: &str| -> Value {
            serde_json::from_str(its[name].as_str().expect("bytes")).expect("JSON")
        };
        (read("request_bytes")["params"].clone(), read("reply_bytes"))
    };
    let whole = recorded("review.json", "two-sections-with-grants").1["result"].take();
    // As it is, the page shows it and has no yes, and the promises aren't the reason.
    let page = Phone::with(&whole).page();
    assert!(matches!(page.no_yes, Some(NoYes::UpdateTheApp { .. })));
    let flaws = page.review.expect("a review").flaws.clone();
    assert!(flaws.iter().all(|flaw| !flaw.place.contains("grant")));

    let make = |mut review: Value| {
        let theirs = exchange("agent-plugin-server.json", "agent-plugin-server-prepare");
        let mut section = theirs.reply["sections"][0].clone();
        let mut needs = theirs.reply["needs"].clone();
        for its in [&mut section["facts"][0], &mut needs[0]] {
            its["package"] = json!("@cortexkit/plugin-mail");
            its["version"] = json!("1.0.0");
        }
        review["needs"] = needs;
        review["sections"] = json!([section]);
        let sections = review["picks"]["sections"]
            .as_array_mut()
            .expect("sections");
        sections.truncate(1);
        review
    };
    let review = make(whole);
    let mut phone = Phone::with(&review);
    let page = phone.page();
    assert_eq!(page.no_yes, None, "{:?}", page.review.expect("one").flaws);
    phone.reads();
    let ada = "agent_000000000000000a";
    tick(&mut phone, ada, true);
    let (ask, params) = asks(&mut phone);
    let (theirs, mut reply) = recorded("picked-grants.json", "ticked-fonsos");
    assert_eq!(params["review_digest"], theirs["review_digest"]);
    reply["result"]["selections"] = params["selections"].clone();
    let grants = reply["result"]["grants"].as_array_mut().expect("grants");
    grants.truncate(1);
    phone.replies(ask, Reply::Answered(reply.to_string().into_bytes()));
    assert_eq!(
        sentences(&phone),
        [format!("Ada ‹{ada}› may read mail with Mail.")]
    );
    phone.reads();
    signs(&mut phone);
    let (id, params) = phone.apply();
    let (theirs, done) = recorded("apply.json", "one-container");
    let sent = &params["grant_containers"][0];
    let expected = &theirs["grant_containers"][0];
    assert_eq!(
        (&sent["section"], &sent["grant_id"]),
        (&expected["section"], &expected["grant_id"])
    );
    let names = |value: &Value| -> std::collections::BTreeSet<String> {
        value
            .as_object()
            .expect("members")
            .keys()
            .cloned()
            .collect()
    };
    assert_eq!(
        (names(&params), names(sent)),
        (names(&theirs), names(expected))
    );
    let [(_, mismatch), (_, changed)] =
        ["grant-containers-mismatch", "review-changed"].map(|case| recorded("apply.json", case));
    let mut others = [under_way(&review, ada), under_way(&review, ada)];
    phone.ends(id, Ended::Answered(done.to_string().into_bytes()));
    assert!(matches!(phone.state(), State::Saved(_)));

    let end = |reply: &Value, detail: &Value| no(reply["code"].as_str().expect("a code"), detail);
    let (id, _) = others[0].1.clone();
    others[0].0.ends(id, end(&mismatch, &mismatch["detail"]));
    assert_eq!(others[0].0.page().line, Some(Line::PermissionsChanged));
    let (id, _) = others[1].1.clone();
    others[1]
        .0
        .ends(id, end(&changed, &make(changed["detail"].clone())));
    let page = others[1].0.page();
    assert_eq!(
        (page.state, page.line),
        (State::Reviewing, Some(Line::ReviewChanged))
    );
    assert_ne!(page.review.expect("the new one").id, review["review_id"]);
}

/// Another phone with the same review and the same tick, whose request is out.
fn under_way(review: &Value, fonso: &str) -> (Phone, (phone_install::ApplyId, Value)) {
    let mut phone = read(review, &[fonso]);
    signs(&mut phone);
    let out = phone.apply();
    (phone, out)
}
