//! What the page of changed settings says about this phone's key before the person answers, and that no other page says it.

use phone_approval::{
    Action, Answered, By, Ending, Event, KeyNote, Line, Page, Settled, SignEnd, SignedLine,
    Standing, State, Without,
};
use serde_json::{Value, json};

use crate::signed_support::{
    access, fleet_request, install, own_key, permission, settings, sign_of, unverified, uses,
};
use crate::support::{
    OWN, Phone, Random, SECOND, START, STUDIO, answer_of, answered, card, cases, choosing,
    dangerous, ended, with, yes,
};

const OPEN: State = State::Open { without: None };
const ONLY_CLOSE: State = State::Open {
    without: Some(Without::KeyNotListed),
};
const ALL: [Standing; 5] = [
    Standing::Counts,
    Standing::Waits,
    Standing::NotListed,
    Standing::NotKnown,
    Standing::NoKey,
];

fn stands_on(computer: &str, standing: Standing) -> Event {
    Event::Standing {
        computer: computer.to_owned(),
        standing,
    }
}

fn stands(phone: &mut Phone, standing: Standing) -> Vec<Action> {
    phone.does(stands_on(STUDIO, standing))
}

/// A phone with this card open, that may sign for it if it takes a signature.
fn opened(card: &Value) -> Phone {
    let mut phone = Phone::with(card);
    if phone.approval.signs_for().is_some() {
        phone.is_ready();
        phone.waits(SECOND);
    }
    phone
}

/// The page without the numbers of its versions.
fn unnumbered(page: Page) -> Page {
    Page {
        version: phone_approval::Version(0),
        choices: phone_approval::ChoicesVersion(0),
        ..page
    }
}

/// Nothing can be answered on it, and the note says why.
fn offers_nothing(phone: &Phone) {
    let page = phone.page();
    assert_eq!(page.key_note, Some(KeyNote::NotListed));
    assert_eq!(page.options, []);
    let signed = page.signed.expect("a signed card");
    assert_eq!((signed.yes, signed.no_yes), (None, None));
}

#[test]
fn while_the_computer_still_asks_the_page_has_a_note_and_its_buttons() {
    let mut phone = Phone::signs(&settings(0));
    let before = phone.page();
    assert_eq!(phone.approval.needs_standing(), Some(STUDIO));
    assert_eq!(stands(&mut phone, Standing::Waits), []);
    let page = phone.page();
    assert_ne!(page.version, before.version);
    assert_eq!(page.key_note, Some(KeyNote::Waits));
    let without = Page {
        key_note: None,
        ..page
    };
    assert_eq!(unnumbered(without), unnumbered(before));
    phone.waits(SECOND);
    let (_, params) = answer_of(&phone.allows_and_signs()).expect("the yes goes out");
    assert_eq!(params["choiceId"], "approve");
    assert_eq!(phone.page().key_note, Some(KeyNote::Waits));

    let mut phone = Phone::signs(&settings(0));
    stands(&mut phone, Standing::Waits);
    phone.waits(SECOND);
    let (_, params) = answer_of(&phone.taps("decline")).expect("the no goes out");
    assert_eq!(params["choiceId"], "decline");
}

#[test]
fn a_phone_that_is_not_listed_is_offered_nothing() {
    let mut phone = Phone::signs(&settings(0));
    let before = phone.page();
    assert_eq!(stands(&mut phone, Standing::NotListed), []);
    offers_nothing(&phone);
    let page = phone.page();
    assert_eq!(page.state, ONLY_CLOSE);
    assert_ne!(page.version, before.version);
    assert_eq!((page.what, page.line), (before.what, None));
    phone.waits(SECOND);
    assert_eq!(answer_of(&phone.taps("decline")), None);
    assert_eq!(phone.state(), ONLY_CLOSE);
    // Neither does a phone that isn't set up for it say so beside the note.
    phone.cannot(phone_approval::NotHere::NoScreenLock);
    offers_nothing(&phone);

    stands(&mut phone, Standing::Waits);
    phone.waits(SECOND);
    assert_eq!(phone.offered(), ["decline"]);
    assert_eq!(phone.state(), OPEN);
}

#[test]
fn the_first_word_changes_nothing_if_there_is_nothing_to_say() {
    for standing in [Standing::Counts, Standing::NotKnown, Standing::NoKey] {
        let mut phone = Phone::signs(&settings(0));
        let before = phone.page();
        assert_eq!(stands(&mut phone, standing), []);
        assert_eq!(phone.page(), before, "{standing:?}");
    }
}

/// Every other card stays letter for letter as it is, also one that the same key signs, and its answer goes out.
#[test]
fn no_other_kind_of_card_says_anything() {
    for card in [
        card(),
        dangerous(),
        choosing(),
        uses(&[fleet_request(1)]),
        install(&[permission(1, START)], &[]),
        access(),
    ] {
        for standing in ALL {
            let mut phone = opened(&card);
            let before = phone.page();
            assert_eq!(phone.approval.needs_standing(), None);
            assert_eq!(stands(&mut phone, standing), []);
            assert_eq!(phone.page(), before, "{standing:?}");
            let no = before.options.iter().find(|offer| !offer.allows);
            let no = &no.expect("a no").id;
            let (number, _) = answer_of(&phone.taps(no)).expect("it goes out");
            stands(&mut phone, Standing::Counts);
            stands(&mut phone, Standing::NotListed);
            assert!(phone.approval.may_leave(number));
        }
    }
}

/// A card of settings that can't be read or can't be answered here doesn't ask for an answer.
#[test]
fn a_page_without_an_answer_does_not_ask_for_one() {
    let broken = with(settings(0), |card| {
        card["options"] = json!([]);
        card["configPlan"] = json!({});
    });
    let mut phone = Phone::with(&broken);
    let before = phone.page();
    assert_eq!(before.options, []);
    stands(&mut phone, Standing::Waits);
    assert_eq!(phone.page(), before);
    stands(&mut phone, Standing::NotListed);
    assert_eq!(phone.page().key_note, Some(KeyNote::NotListed));
    assert_eq!(phone.state(), ONLY_CLOSE);
}

#[test]
fn an_old_tap_does_not_answer_a_page_that_says_something_else() {
    for standing in [Standing::Waits, Standing::NotListed] {
        let mut phone = Phone::signs(&settings(0));
        let (old, yes) = (phone.page(), phone.yes());
        stands(&mut phone, standing);
        phone.waits(SECOND);
        let allow = phone_approval::Allow {
            version: old.version,
            length: yes.choice.id,
            things: yes.things,
        };
        assert_eq!(phone.does(Event::Allow(allow)), []);
        let tap = phone_approval::Tap {
            version: old.version,
            choices: old.choices,
            option: "decline".to_owned(),
        };
        assert_eq!(phone.does(Event::Tap(tap)), []);
    }
}

#[test]
fn a_signature_under_way_is_thrown_away() {
    let mut phone = Phone::signs(&settings(0));
    let sign = phone.allows_for_sure();
    let actions = stands(&mut phone, Standing::NotListed);
    assert_eq!(actions, [Action::EndSign(sign.id)]);
    offers_nothing(&phone);
    assert_eq!((phone.state(), phone.page().line), (ONLY_CLOSE, None));
    let signature = SignEnd::Signature(own_key().sign(&sign.bytes));
    assert_eq!(phone.is_signed(sign.id, signature), []);

    // A word that leaves the buttons doesn't take the prompt away.
    let mut phone = Phone::signs(&settings(0));
    let sign = phone.allows_for_sure();
    assert_eq!(stands(&mut phone, Standing::Waits), []);
    assert!(answer_of(&phone.gives(&sign)).is_some());
}

/// The computer may be away when somebody taps, and the answer waits for it. It never leaves after the page has said that it wouldn't count,
/// whatever is said later.
#[test]
fn an_answer_that_still_waits_stays_here() {
    for is_closed in [false, true] {
        for option in ["approve", "decline"] {
            let mut phone = Phone::signs(&settings(0));
            let actions = match option {
                "approve" => phone.allows_and_signs(),
                _ => phone.taps(option),
            };
            let (number, _) = answer_of(&actions).unwrap();
            assert!(phone.approval.may_leave(number));
            if is_closed {
                phone.does(Event::Close);
            }
            phone.does(stands_on("another-computer", Standing::NotListed));
            assert!(phone.approval.may_leave(number));
            stands(&mut phone, Standing::NotListed);
            assert!(!phone.approval.may_leave(number), "{is_closed} {option}");
            stands(&mut phone, Standing::Waits);
            assert!(!phone.approval.may_leave(number), "{is_closed} {option}");
            stands(&mut phone, Standing::NotListed);
            assert_eq!(phone.does(Event::Answered(number, Answered::NotSent)), []);
            if !is_closed {
                offers_nothing(&phone);
                assert_eq!((phone.state(), phone.page().line), (ONLY_CLOSE, None));
            }
        }
    }
}

/// The answer had left before anybody knew. Then the computer's word about it counts, and only a doubt opens the page again.
#[test]
fn an_answer_that_had_left_still_has_its_end() {
    let mut phone = Phone::signs(&settings(0));
    let (number, _) = answer_of(&phone.allows_and_signs()).unwrap();
    stands(&mut phone, Standing::NotListed);
    offers_nothing(&phone);
    assert!(matches!(phone.state(), State::Sending { .. }));
    phone.is_answered(number, yes(&answered(&settings(0), "approve", Some(OWN))));
    let State::Settled(Settled { how, by, .. }) = phone.state() else {
        panic!("{:?}", phone.state());
    };
    assert_eq!((how, by), (Ending::Allowed(None), By::ThisPhone));
    assert_eq!(phone.page().key_note, None);

    let mut phone = Phone::signs(&settings(0));
    let (number, _) = answer_of(&phone.allows_and_signs()).unwrap();
    stands(&mut phone, Standing::NotListed);
    phone.does(Event::Answered(number, Answered::NotKnown(None)));
    assert_eq!(
        (phone.state(), phone.page().key_note),
        (State::Unsure, None)
    );
    phone.reads(&settings(0));
    assert_eq!((phone.state(), phone.page().line), (ONLY_CLOSE, None));
}

#[test]
fn an_ended_card_says_nothing_about_the_phone() {
    for standing in ALL {
        let mut phone = Phone::signs(&settings(0));
        phone.hears(&ended(&settings(0), "expired"));
        let before = phone.page();
        assert_eq!(phone.approval.needs_standing(), None);
        stands(&mut phone, standing);
        assert_eq!(phone.page(), before, "{standing:?}");
    }
}

/// One word is enough for all pages of a computer, until it changes.
#[test]
fn it_is_kept_for_the_next_page_of_the_same_computer() {
    let mut phone = Phone::new();
    stands(&mut phone, Standing::NotListed);
    phone.does(stands_on("another-computer", Standing::Counts));
    phone.opens(Some(&settings(0)), "el_1");
    phone.reads(&settings(0));
    offers_nothing(&phone);
    phone.does(Event::Close);
    phone.opens(Some(&settings(0)), "el_1");
    offers_nothing(&phone);

    let next = with(settings(0), |card| {
        card["elicitationId"] = json!("el_2");
        card["replaces"] = json!(["el_1"]);
    });
    phone.lists(&[next]);
    assert_eq!(phone.page().id, "el_2");
    offers_nothing(&phone);
    assert_eq!(phone.page().line, Some(Line::Replaced));
}

/// The news about the request itself stay, because nobody would understand the page without them.
#[test]
fn the_same_settings_filed_again() {
    let mut phone = Phone::signs(&settings(0));
    stands(&mut phone, Standing::NotListed);
    phone.hears(&unverified(1));
    offers_nothing(&phone);
    let not_verified = Some(Line::Signed(SignedLine::NotVerified));
    assert_eq!(phone.page().line, not_verified);
    stands(&mut phone, Standing::Waits);
    assert_eq!(phone.page().line, not_verified);
}

/// Two phones hear and do the same, and only one of them is told how its key stands.
#[test]
fn any_order_of_events_on_another_kind_of_card() {
    cases("any_order_of_events_on_another_kind_of_card", 300, |case| {
        let mut random = Random::new(case);
        let card = random
            .of(&[card(), uses(&[fleet_request(1)]), access(), dangerous()])
            .clone();
        let mut phones = [opened(&card), opened(&card)];
        for _ in 0..40 {
            let standing = *random.of(&ALL);
            stands(&mut phones[0], standing);
            let what = random.below(7);
            let span = random.below(2_000) as i64;
            let heard = phones.each_mut().map(|phone| any(phone, &card, what, span));
            assert_eq!(heard[0], heard[1]);
            assert_eq!(phones[0].approval.page(), phones[1].approval.page());
        }
    });
}

/// Something that can happen, made only from what the phone itself shows.
fn any(phone: &mut Phone, card: &Value, what: u64, span: i64) -> Vec<Action> {
    match what {
        0 => phone.waits(span),
        1 => {
            let no = phone.page().options.into_iter().find(|it| !it.allows);
            no.map_or_else(Vec::new, |no| phone.taps(&no.id))
        }
        2 => {
            let has_yes = (phone.page().signed).is_some_and(|signed| signed.yes.is_some());
            if has_yes { phone.allows() } else { Vec::new() }
        }
        3 => phone.hears(card),
        4 => {
            phone.does(Event::Close);
            phone.opens(Some(card), "el_1");
            phone.reads(card)
        }
        5 if phone.approval.signs_for().is_some() => phone.is_ready(),
        _ => phone.does(Event::LookAgain),
    }
}

/// Whatever comes in which order: once a page has said that this phone isn't listed, no answer that was begun before leaves, and none begins.
#[test]
fn any_order_of_events_on_a_card_of_settings() {
    let sent = std::sync::atomic::AtomicU64::new(0);
    cases("any_order_of_events_on_a_card_of_settings", 600, |case| {
        let mut random = Random::new(case);
        let mut phone = Phone::signs(&settings(0));
        let mut standing = Standing::NotKnown;
        let mut out = Vec::new();
        let mut blocked = Vec::new();
        let mut sign = None;
        let mut old: Option<Event> = None;
        for _ in 0..60 {
            let before = phone.page();
            let actions = match random.below(10) {
                0..=2 => {
                    standing = *random.of(&ALL);
                    let actions = stands(&mut phone, standing);
                    if standing == Standing::NotListed {
                        blocked.append(&mut out);
                    }
                    let after = phone.page();
                    let is_same = before.key_note == after.key_note;
                    assert_eq!(is_same, before.version == after.version);
                    actions
                }
                3 => {
                    let span = random.below(3_000) as i64;
                    phone.waits(span)
                }
                4 if (phone.page().signed).is_some_and(|its| its.yes.is_some()) => {
                    let yes = phone.yes();
                    let allow = Event::Allow(phone_approval::Allow {
                        version: before.version,
                        length: yes.choice.id,
                        things: yes.things,
                    });
                    // Some taps come late.
                    let event = if random.one_in(3) {
                        old.replace(allow)
                    } else {
                        Some(allow)
                    };
                    event.map_or_else(Vec::new, |event| phone.does(event))
                }
                5 => phone.taps("decline"),
                6 => match &sign {
                    Some(sign) => phone.gives(sign),
                    None => Vec::new(),
                },
                7 => {
                    let all: Vec<_> = out.iter().chain(&blocked).copied().collect();
                    if all.is_empty() {
                        continue;
                    }
                    let number = *random.of(&all);
                    out.retain(|it| *it != number);
                    phone.does(Event::Answered(number, Answered::NotSent))
                }
                8 => {
                    phone.does(Event::Close);
                    phone.opens(Some(&settings(0)), "el_1");
                    let actions = phone.reads(&settings(0));
                    phone.is_ready();
                    actions
                }
                _ => phone.hears(&settings(0)),
            };
            sign = sign_of(&actions).or(sign);
            if let Some((number, _)) = answer_of(&actions) {
                out.push(number);
                sent.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            if standing == Standing::NotListed {
                assert!(sign_of(&actions).is_none() && answer_of(&actions).is_none());
                let page = phone.page();
                assert_eq!(page.options, []);
                assert_eq!(page.signed.unwrap().yes, None);
            }
            for number in &blocked {
                assert!(!phone.approval.may_leave(*number));
            }
        }
    });
    assert!(sent.into_inner() > 100, "hardly any answer went out");
}
