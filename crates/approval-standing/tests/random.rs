//! Sessions, pages, answers, key changes and taps in any order, beside a computer that remembers what it was asked and when.

use approval_standing::{
    Action, AskEnd, Event, Front, Number, PhoneKey, Session, Standing, read, verify,
};

const KEYS: [&str; 2] = [
    "256b1be32745d1d1c9d49121cc87bc451c4f2dfa756d89b4c910afaeb6258ae0",
    "550baec2e009d8c4ba938306605e9c55657d613e13ee25e208736c90567b6d88",
];
/// The one after which a tap does something comes more often.
const WORDS: [&str; 7] = [
    "counts",
    "waits",
    "not_listed",
    "not_listed",
    "not_listed",
    "not_known",
    "later",
];

/// The same numbers in every run of a case.
struct Random(u64);

impl Random {
    fn below(&mut self, end: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (mixed ^ (mixed >> 31)) % end
    }

    fn of<T: Clone>(&mut self, some: &[T]) -> T {
        some[self.below(some.len() as u64) as usize].clone()
    }
}

/// The session without what its catalog offers: a change of anything else forgets everything.
fn context(session: &Option<Session>) -> Option<Session> {
    session.clone().map(|its| Session {
        offers_standing: true,
        offers_register: true,
        ..its
    })
}

/// Mostly the one that counts, and often an old one.
fn one_of(all: &[Number], newest: Option<Number>, random: &mut Random) -> Option<Number> {
    if newest.is_some() && random.below(3) != 0 {
        return newest;
    }
    (!all.is_empty()).then(|| random.of(all))
}

#[test]
fn any_order_of_events() {
    let mut shown = 0;
    let mut registered = 0;
    for case in 0..4_000 {
        let (notes, taps) = run(case);
        shown += notes;
        registered += taps;
    }
    assert!(shown > 1_000, "only {shown} steps had something to show");
    assert!(registered > 1_000, "only {registered} registrations");
}

fn run(case: u64) -> (u64, u64) {
    let mut random = Random(case ^ 0x5DEE_CE66);
    let mut phone = PhoneKey::default();
    let mut session: Option<Session> = None;
    let mut front: Option<Front> = None;
    // All that ever went out, and the one of each whose end still counts.
    let mut questions = Vec::<Number>::new();
    let mut newest: Option<Number> = None;
    let mut registrations = Vec::<Number>::new();
    let mut under_way: Option<Number> = None;
    let (mut taps, mut sent, mut notes, mut ids) = (0_u64, 0_u64, 0_u64, 0_u64);

    for step in 0..60 {
        let before = phone.view();
        let known = context(&session);
        let mut may_change = false;
        let mut is_tap = false;
        let event = match random.below(12) {
            0 => {
                ids += 1;
                session = (random.below(4) != 0).then(|| Session {
                    id: ids,
                    pairing: random.of(&["one", "two"]).to_owned(),
                    account: "account".to_owned(),
                    key: (random.below(8) != 0).then(|| random.of(&KEYS).to_owned()),
                    offers_standing: random.below(6) != 0,
                    offers_register: random.below(6) != 0,
                });
                Event::Session(session.clone())
            }
            1 => {
                if let Some(its) = &mut session {
                    match random.below(4) {
                        0 => its.key = Some(random.of(&KEYS).to_owned()),
                        1 => its.pairing = random.of(&["one", "two"]).to_owned(),
                        2 => its.account = random.of(&["account", "other"]).to_owned(),
                        _ => its.offers_standing = !its.offers_standing,
                    }
                }
                Event::Session(session.clone())
            }
            2..=4 => {
                let card = Front::Settings {
                    card: random.of(&["el_1", "el_2"]).to_owned(),
                };
                let request = Front::Verify {
                    request: "request".to_owned(),
                };
                front = random.of(&[None, Some(card), Some(request), Some(Front::Computer)]);
                Event::Front(front.clone())
            }
            5..=7 => {
                let Some(number) = one_of(&questions, newest, &mut random) else {
                    continue;
                };
                // Mostly it's about the phone's present key.
                let own = known.as_ref().and_then(|its| its.key.clone());
                let key = match own.filter(|_| random.below(4) != 0) {
                    Some(own) => KEYS.into_iter().find(|key| *key == own).unwrap(),
                    None => random.of(&KEYS),
                };
                let word = random.of(&WORDS);
                let reply = (random.below(5) != 0).then(|| {
                    format!(r#"{{"approving":"{word}","fingerprint":"{key}"}}"#).into_bytes()
                });
                let is_current = newest == Some(number);
                let own = known.as_ref().and_then(|its| its.key.as_deref());
                if is_current && reply.is_some() && own == Some(key) {
                    let said = read(reply.as_deref().unwrap()).standing;
                    let event = Event::Answered { number, reply };
                    assert_eq!(phone.handle(event), [], "{case}/{step}");
                    assert_eq!(phone.view().standing, said, "{case}/{step}");
                    newest = None;
                    continue;
                }
                if is_current {
                    newest = None;
                    // After a registration that ended well, no answer means that nobody knows it.
                    may_change = true;
                }
                Event::Answered { number, reply }
            }
            8..=9 => {
                taps += 1;
                is_tap = true;
                Event::AskAgain
            }
            _ => {
                let Some(number) = one_of(&registrations, under_way, &mut random) else {
                    continue;
                };
                may_change = under_way.take_if(|its| *its == number).is_some();
                if may_change {
                    // A question from before that end can't know what it has changed.
                    newest = None;
                }
                let end = random.of(&[AskEnd::Sent, AskEnd::Refused, AskEnd::Unknown]);
                Event::Asked { number, end }
            }
        };
        let was_said = format!("{case}/{step}: {event:?}");
        let is_same_context = known == context(&session);
        if !is_same_context {
            (newest, under_way) = (None, None);
        }
        for action in phone.handle(event) {
            let its = session.as_ref().expect("nothing goes without a session");
            match action {
                Action::Read {
                    number,
                    session: over,
                } => {
                    assert_eq!(over, its.id, "{was_said}");
                    assert!(its.offers_standing && its.key.is_some(), "{was_said}");
                    assert!(front.is_some(), "nothing needs it: {was_said}");
                    assert!(!questions.contains(&number), "{was_said}");
                    questions.push(number);
                    newest = Some(number);
                }
                Action::Register {
                    number,
                    session: over,
                    key,
                } => {
                    assert!(is_tap, "a registration without a tap: {was_said}");
                    assert!(!before.ask_again.unwrap().is_under_way, "{was_said}");
                    assert_eq!((over, Some(key)), (its.id, its.key.clone()), "{was_said}");
                    assert!(!registrations.contains(&number), "{was_said}");
                    registrations.push(number);
                    under_way = Some(number);
                    sent += 1;
                }
            }
        }
        let now = phone.view();
        if !is_same_context {
            assert_eq!(now, Default::default(), "{was_said}");
        } else if !may_change {
            assert_eq!(now.standing, before.standing, "{was_said}");
        }
        assert!(sent <= taps, "{was_said}");
        for number in questions.iter().chain(&registrations) {
            let is_out = newest == Some(*number) || under_way == Some(*number);
            assert_eq!(phone.may_leave(*number), is_out, "{was_said}");
        }
        assert_eq!(now.ask_again.is_some(), now.standing == Standing::NotListed);
        assert_eq!(
            verify(now.standing).may_say_yes,
            now.standing.note().is_none()
        );
        notes += u64::from(now.standing.note().is_some());
    }
    (notes, sent)
}
