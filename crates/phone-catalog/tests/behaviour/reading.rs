//! When a computer is read, what its watch leads to, and how long its word counts.

use crate::support::*;

const FLOW: &str = "@example/flow";

fn flow(version: &str) -> Value {
    installed(&[held(FLOW, version)])
}

fn seen(phone: &Phone) -> Seen {
    phone.package(FLOW).computers[0].seen
}

fn state(phone: &Phone) -> State {
    phone.package(FLOW).computers[0].state.clone()
}

fn version(phone: &Phone) -> String {
    phone.package(FLOW).computers[0].versions[0]
        .version
        .to_string()
}

#[test]
fn nothing_is_asked_while_nobody_looks() {
    let mut phone = Phone::new(1);
    phone.session(0);
    phone.wait(60 * MINUTE);
    assert_eq!(
        (phone.reads.len(), phone.watches.len(), phone.fetches.len()),
        (0, 0, 0)
    );
    phone.event(Event::Opens);
    assert_eq!(
        (phone.reads.len(), phone.watches.len(), phone.fetches.len()),
        (1, 1, 1)
    );
    phone.event(Event::Closes);
    assert_eq!(
        (phone.reads.len(), phone.watches.len(), phone.fetches.len()),
        (0, 0, 0)
    );
    assert_eq!(phone.catalog.wake_at(), None);
}

/// The watch may say that something has changed after the reading has begun. Then that one can't know of it.
#[test]
fn a_notice_wants_a_reading_that_begins_after_it() {
    let mut phone = Phone::open(1);
    phone.wait(SECOND);
    phone.notices(0, 4);
    assert_eq!(phone.reads.len(), 1, "one at a time");
    phone.says(0, &flow("1.0.0"));
    assert_eq!(phone.reads.len(), 0);
    phone.wait(SECOND);
    assert_eq!(phone.reads.len(), 1, "two seconds after the first");
    phone.says(0, &flow("1.1.0"));
    assert_eq!(version(&phone), "1.1.0");
    phone.wait(60 * MINUTE);
    assert_eq!(phone.reads.len(), 0, "the watch would say it");
}

/// A watch that is opened anew first says where the computer is. If that's where the last reading came from, there's nothing
/// to read.
#[test]
fn the_place_that_is_known_already_wants_no_reading() {
    let mut phone = Phone::open(1);
    phone.notices(0, 4);
    phone.says(0, &flow("1.0.0"));
    phone.wait(2 * SECOND);
    phone.says(0, &flow("1.0.0"));
    let watch = phone.watch(0).expect("a watch");
    phone.watches.clear();
    phone.event(Event::WatchEnded(watch));
    phone.wait(5 * SECOND);
    phone.notices(0, 4);
    phone.wait(60 * MINUTE);
    assert_eq!(phone.reads.len(), 0);
    phone.notices(0, 5);
    assert_eq!(phone.reads.len(), 1);
    // Another beginning of the computer counts from zero, and it's another place.
    phone.says(0, &flow("1.0.0"));
    let watch = phone.watch(0).expect("a watch");
    let other = json!({"kind": "resync", "cursor": {"incarnation": "fedcba9876543210", "seq": 5}});
    phone.wait(3 * SECOND);
    phone.event(Event::Noticed(watch, bytes(&other)));
    assert_eq!(phone.reads.len(), 1);
}

#[test]
fn what_a_watch_says_in_an_unknown_way_is_a_change_all_the_same() {
    for words in [
        json!({"kind": "later", "cursor": {"incarnation": "a", "seq": 1}}),
        json!([]),
        json!({}),
    ] {
        let mut phone = Phone::read(&[], &[flow("1.0.0")]);
        phone.wait(3 * SECOND);
        let watch = phone.watch(0).expect("a watch");
        phone.event(Event::Noticed(watch, bytes(&words)));
        assert_eq!((phone.reads.len(), phone.notes.len()), (1, 1), "{words}");
    }
}

/// Without a watch nobody tells of a change.
#[test]
fn without_a_watch_a_computer_is_read_every_half_minute() {
    let mut phone = Phone::read(&[], &[flow("1.0.0")]);
    phone.wait(29 * SECOND);
    assert_eq!(phone.reads.len(), 0);
    phone.wait(SECOND);
    phone.says(0, &flow("1.0.0"));
    // It's opened again after growing pauses.
    for pause in [5, 30, 30] {
        let watch = phone.watch(0).expect("a watch");
        phone.watches.clear();
        phone.event(Event::WatchEnded(watch));
        phone.wait((pause - 1) * SECOND);
        assert_eq!(phone.watch(0), None);
        phone.wait(SECOND);
        assert!(phone.watch(0).is_some());
        while phone.is_read(0) {
            phone.says(0, &flow("1.0.0"));
        }
    }
    assert_eq!(seen(&phone), Seen::Now);
}

/// Lines and buttons would blink at each notice otherwise. But an answer that doesn't come makes the word an old one.
#[test]
fn the_last_word_counts_for_ten_seconds_after_the_news_of_a_change() {
    let update = with(held(FLOW, "1.0.0"), json!({"update": {"version": "1.1.0"}}));
    let mut phone = Phone::read(&[listing(FLOW)], &[installed(&[update])]);
    phone.wait(MINUTE);
    phone.says(
        0,
        &installed(&[with(
            held(FLOW, "1.0.0"),
            json!({"update": {"version": "1.1.0"}}),
        )]),
    );
    phone.notices(0, 2);
    // More news doesn't make it longer: a computer that says so every second would keep an old word alive.
    for seq in 3..12 {
        phone.wait(SECOND);
        phone.notices(0, seq);
        assert!(phone.row(FLOW).update && seen(&phone) == Seen::Now);
        assert!(matches!(phone.package(FLOW).button, Button::Update { .. }));
    }
    phone.wait(SECOND);
    assert!(!phone.row(FLOW).update);
    assert_eq!(seen(&phone), Seen::Earlier { at: REAL + MINUTE });
    assert_eq!(phone.package(FLOW).button, Button::None(NoButton::Checking));
    // The version is still shown, as what it was.
    assert_eq!(version(&phone), "1.0.0");
}

/// A reading that began after the first news knows of it, and the ten seconds count from the first one that it doesn't know of.
#[test]
fn a_busy_computer_is_current_as_long_as_its_answers_come() {
    let mut phone = Phone::read(&[], &[flow("1.0.0")]);
    phone.wait(3 * SECOND);
    phone.notices(0, 1);
    for seq in 2..40 {
        phone.wait(SECOND);
        phone.notices(0, seq);
        phone.says(0, &flow("1.0.0"));
        assert_eq!(seen(&phone), Seen::Now);
        phone.wait(SECOND);
        assert!(phone.is_read(0));
    }
}

#[test]
fn a_computer_that_fails_says_nothing_new_and_its_old_word_is_marked() {
    for came in [
        Came::NoAnswer,
        Came::Answer(Body(b"nonsense".to_vec())),
        Came::Answer(bytes(&json!({"packages": 5}))),
    ] {
        let mut phone = Phone::read(&[listing(FLOW)], &[flow("1.0.0")]);
        phone.wait(3 * SECOND);
        phone.notices(0, 1);
        phone.came(0, came);
        assert_eq!(
            (state(&phone), seen(&phone)),
            (State::Offline, Seen::Earlier { at: REAL })
        );
        let page = phone.package(FLOW);
        assert_eq!(
            page.computers[0].versions[0].state,
            State::Ready { is_going: false }
        );
        assert_eq!(page.button, Button::None(NoButton::NoComputerAnswers));
        assert!(!page.users.is_all);
        let note = &phone.list().notes[0];
        assert!(
            matches!(
                note,
                Note::Silent {
                    since: Some(REAL),
                    ..
                }
            ),
            "{note:?}"
        );
        // It's asked again after a while.
        phone.wait(5 * SECOND);
        phone.says(0, &flow("1.0.0"));
        assert_eq!(
            (state(&phone), seen(&phone)),
            (State::Ready { is_going: false }, Seen::Now)
        );
        assert_eq!(phone.list().notes, []);
    }
}

/// An older computer, or one that doesn't let this phone see it. It's there, and nobody knows what it has.
#[test]
fn a_computer_that_refuses_is_not_offline() {
    let mut phone = Phone::open(1);
    phone.lists(&[listing(FLOW)]);
    phone.came(0, Came::Refused("unknown_operation".into()));
    assert_eq!((state(&phone), seen(&phone)), (State::Unknown, Seen::Never));
    assert!(matches!(
        phone.list().notes[..],
        [Note::Refused { since: None, .. }]
    ));
    assert_eq!(phone.row(FLOW).used, Used::NotKnown);
}

/// "Offline" while the connection is just being made would be a lie that the person sees each time.
#[test]
fn a_computer_without_a_session_is_waited_for_before_it_is_offline() {
    let mut phone = Phone::new(1);
    phone.event(Event::Opens);
    phone.lists(&[listing(FLOW)]);
    phone.wait(29 * SECOND);
    assert_eq!(state(&phone), State::Unknown);
    assert_eq!(phone.package(FLOW).button, Button::None(NoButton::Checking));
    phone.wait(SECOND);
    assert_eq!(state(&phone), State::Offline);
    phone.session(0);
    assert_eq!(state(&phone), State::Unknown);
    phone.says(0, &installed(&[]));
    assert_eq!(state(&phone), State::NotInstalled);
    phone.no_session(0);
    assert_eq!(
        (state(&phone), seen(&phone)),
        (
            State::Unknown,
            Seen::Earlier {
                at: REAL + 30 * SECOND
            }
        )
    );
    phone.wait(30 * SECOND);
    assert_eq!(state(&phone), State::Offline);
}

/// What a computer has said in an earlier session or for another question lands nowhere.
#[test]
fn a_late_answer_counts_for_nothing() {
    let mut phone = Phone::open(1);
    let (old, _) = phone.reads[0].clone();
    let watch = phone.watch(0).expect("a watch");
    phone.session(0);
    phone.event(Event::Heard(old, Came::Answer(bytes(&flow("9.0.0")))));
    phone.event(Event::Noticed(watch, notice(1)));
    assert_eq!(phone.names(), [""; 0]);
    let (first, _) = phone.reads[0].clone();
    // Something was installed: only a reading that begins now knows of it.
    phone.event(Event::MustRead(key(0)));
    assert!(phone.reads.len() == 1 && phone.reads[0].0 != first);
    phone.event(Event::Heard(first, Came::Answer(bytes(&flow("1.0.0")))));
    assert_eq!(phone.names(), [""; 0]);
    phone.says(0, &flow("2.0.0"));
    assert_eq!(version(&phone), "2.0.0");
}

#[test]
fn a_reading_without_any_end_is_given_up() {
    let mut phone = Phone::open(1);
    phone.wait(39 * SECOND);
    assert!(matches!(phone.list().notes[..], [Note::Checking { .. }]));
    phone.wait(SECOND);
    assert!(matches!(phone.list().notes[..], [Note::Silent { .. }]));
    assert_eq!(phone.reads.len(), 0);
}

/// It's another computer, also when it gets the same name.
#[test]
fn an_unpaired_computer_takes_everything_with_it() {
    let mut phone = Phone::read(
        &[listing(FLOW)],
        &[flow("1.0.0"), installed(&[held("@local/only", "1.0.0")])],
    );
    phone.wait(3 * SECOND);
    phone.notices(1, 1);
    phone.event(Event::Computers(vec![computer(0)]));
    assert_eq!(phone.names(), [FLOW]);
    assert_eq!((phone.reads.len(), phone.watches.len()), (0, 1));
    assert_eq!(phone.package(FLOW).computers.len(), 1);
    // With its key it's paired again, and has said nothing.
    phone.event(Event::Computers(vec![computer(0), computer(1)]));
    assert_eq!(phone.package(FLOW).computers[1].seen, Seen::Never);
    // Another name costs nothing of what is known.
    let renamed = Computer {
        name: "mbp".into(),
        ..computer(0)
    };
    phone.event(Event::Computers(vec![renamed, computer(1)]));
    let computers = phone.package(FLOW).computers;
    let names: Vec<_> = computers
        .iter()
        .map(|one| (&*one.computer.name, one.computer.mark.as_deref()))
        .collect();
    assert_eq!(
        names,
        [("mbp", Some("key-of-s")), ("mbp", Some("key-of-m"))]
    );
    assert_eq!(computers[0].seen, Seen::Now);
}

/// Rows would grow a line a second after each opening otherwise.
#[test]
fn the_last_word_is_there_after_a_start_and_offers_nothing() {
    let update = with(
        held(FLOW, "1.0.0"),
        json!({
            "update": {"version": "1.1.0"}, "approval_here": "needed", "used_by": {"agents": ["ada"], "projects": [], "computer": []},
        }),
    );
    let phone = Phone::read(&[listing(FLOW)], &[installed(&[update])]);
    assert_eq!(phone.kept, [Kept::Public, Kept::Computer(key(0))]);
    assert!(phone.row(FLOW).update && phone.package(FLOW).computers[0].approve.is_some());

    let mut next = Phone::new(1);
    for what in &phone.kept {
        let bytes = phone.catalog.to_keep(what).expect("it was to be kept");
        assert!(next.catalog.restore(what, &bytes), "{what:?}");
        assert_eq!(
            next.catalog.to_keep(what),
            Some(bytes),
            "nothing gets lost on the way"
        );
    }
    next.session(0);
    next.event(Event::Opens);
    let page = next.package(FLOW);
    assert_eq!(page.computers[0].seen, Seen::Earlier { at: REAL });
    assert_eq!(page.computers[0].state, State::NeedsApproval);
    assert_eq!(
        (page.computers[0].approve.clone(), page.button),
        (None, Button::None(NoButton::Checking))
    );
    let row = next.row(FLOW);
    assert!(!row.update);
    assert!(matches!(
        row.used,
        Used::By {
            fonsos: 1,
            is_all: false,
            ..
        }
    ));

    let bytes = phone
        .catalog
        .to_keep(&Kept::Computer(key(0)))
        .expect("it was to be kept");
    assert!(
        !next.catalog.restore(&Kept::Computer(key(3)), &bytes),
        "not paired"
    );
    assert!(!next.catalog.restore(&Kept::Computer(key(0)), b"{}"));
}

/// Only what has changed is written.
#[test]
fn the_same_word_once_more_is_not_written_again() {
    let mut phone = Phone::read(&[], &[flow("1.0.0")]);
    phone.kept.clear();
    phone.changes(0, 1, &flow("1.0.0"));
    assert_eq!(phone.kept, []);
    phone.changes(0, 2, &flow("1.0.1"));
    assert_eq!(phone.kept, [Kept::Computer(key(0))]);
}

/// Without a watch a computer is read once in a while. The watch comes back while such a reading is out, and says that nothing has
/// changed. When the reading fails after that, the computer is asked again all the same.
#[test]
fn a_reading_that_fails_beside_a_quiet_watch_is_tried_again() {
    let mut phone = Phone::open(1);
    let answer = installed(&[]);
    phone.says(0, &answer);
    phone.changes(0, 1, &answer);
    let watch = phone.watch(0).expect("a watch");
    phone.watches.clear();
    phone.event(Event::WatchEnded(watch));
    phone.wait(31 * SECOND);
    phone.notices(0, 1);
    phone.came(0, Came::NoAnswer);
    assert!(matches!(phone.list().notes[..], [Note::Silent { .. }]));
    phone.wait(6 * SECOND);
    assert!(phone.is_read(0));
    phone.says(0, &answer);
    assert_eq!(phone.list().notes, []);
}
