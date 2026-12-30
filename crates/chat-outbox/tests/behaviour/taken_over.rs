//! A refused message that another device has sent: the person edits it here. `retry::listed` has what sends it again.

use chat_outbox::{
    Action, Answer, Command, Event, FileId, NotRun, Offers, Outcome, Place, Record, Request, Shows,
    Standing, TakingBack, Unsent, Why,
};
use serde_json::{Value, json};

use crate::support::{
    App, AsId, DAY, HOUR, MINUTE, Random, SECOND, cases, done, laptop, replied, sent, studio,
    to_mila, words,
};

impl App {
    /// The person taps "Edit" on the entry `m1` in studio's list.
    fn takes_over_an_entry(&mut self) -> Vec<Action> {
        let letter = self.letter("m1", to_mila());
        let chat = studio();
        self.does(Event::TakeOver { letter, chat })
    }

    /// The same, and studio is asked at once.
    fn asks_for_it(&mut self) -> Request {
        let request = sent(&self.takes_over_an_entry());
        assert_eq!(request.operation, "session.chat_take_back");
        let params: Value = serde_json::from_str(&request.params).expect("JSON");
        let expected = json!({"harness": "opencode2", "session": "ses_mila", "ids": ["m1"]});
        assert_eq!(params, expected);
        assert_eq!(self.message("m1").taking_back, Some(TakingBack::Edit));
        assert_eq!(self.offers("m1"), Offers::default());
        request
    }

    /// Nothing of the message is here, and its words went nowhere.
    fn has_let_go(&self) {
        assert!(self.outbox.all_messages().is_empty());
        assert!(self.disk.is_empty(), "nothing is kept of it");
        assert_eq!(self.field, None);
        assert_eq!(
            self.outbox.settled_ids(),
            [],
            "the person hasn't settled it"
        );
    }
}

fn edited(answer: Answer) -> Action {
    replied("m1", Command::Edit, answer)
}

fn gone() -> String {
    json!({"gone": ["m1"], "stays": {}}).to_string()
}

fn stays(why: &str) -> String {
    json!({"gone": [], "stays": {"m1": why}}).to_string()
}

fn is_refused() -> Shows {
    Shows::Refused(Unsent {
        reason: Some("runner_unavailable".to_owned()),
        ..Unsent::default()
    })
}

#[test]
fn its_words_come_into_the_field_after_its_computer_has_let_go_of_it() {
    let mut app = App::at_studio();
    let letter = app.letter("m1", to_mila());
    let taps = Event::TakeOver {
        letter,
        chat: studio(),
    };
    let asked = |actions: &[Action]| actions.iter().any(|its| matches!(its, Action::Send(_)));
    let actions = app.handles(taps);
    assert!(!asked(&actions), "first its words are stored: {actions:?}");
    let [Action::Write(write), ..] = &actions[..] else {
        panic!("{actions:?}");
    };
    let number = write.number;
    app.puts(write.clone());
    assert!(asked(&app.handles(Event::Stored(number))));

    let mut app = App::at_studio();
    let request = app.asks_for_it();
    // The list goes on saying what it said before.
    assert_eq!(app.shows(&[("m1", is_refused())]), []);
    assert_eq!(app.field, None);
    let actions = app.answers(&request, &gone());
    assert_eq!(actions, [edited(done("m1"))]);
    assert_eq!(app.why("m1"), Why::TakenBack);
    // Its entry can be there for another moment.
    app.shows(&[("m1", is_refused())]);
    assert_eq!(app.why("m1"), Why::TakenBack);
    assert_eq!(app.wants(Event::Edit("m1".as_id())), done("m1"));
    assert_eq!(app.field.take(), Some(words("m1")));
    assert!(!app.is_there("m1"));
}

/// Whatever comes first settles it, the answer or the list.
#[test]
fn the_list_settles_it_too() {
    for shows in [Shows::TakenBack, Shows::NeverSeen] {
        let mut app = App::at_studio();
        let request = app.asks_for_it();
        app.loses_the_answer(&request);
        assert_eq!(app.shows(&[("m1", shows.clone())]), [edited(done("m1"))]);
        assert_eq!(app.why("m1"), Why::TakenBack, "{shows:?}");
    }
    for (shows, answer) in [
        (Shows::Unknown, Answer::NotTakenBack),
        (Shows::Arrived, Answer::HasArrived),
    ] {
        let mut app = App::at_studio();
        app.asks_for_it();
        assert_eq!(app.shows(&[("m1", shows)]), [edited(answer)]);
        assert!(app.outbox.all_messages().is_empty());
        assert_eq!(app.field, None);
    }
}

#[test]
fn when_it_stays_there_nothing_of_it_is_left_here() {
    for (body, answer) in [
        (stays("delivered"), Answer::HasArrived),
        (stays("unavailable"), Answer::NotTakenBack),
        (stays("unsupported"), Answer::NotTakenBack),
    ] {
        let mut app = App::at_studio();
        let request = app.asks_for_it();
        assert_eq!(app.answers(&request, &body), [edited(answer.clone())]);
        app.has_let_go();
        // The person can try it once more.
        let request = app.asks_for_it();
        assert_eq!(app.answers(&request, &body), [edited(answer)]);
        app.has_let_go();
    }
    let mut app = App::at_studio();
    app.is_away("studio");
    assert_eq!(app.takes_over_an_entry(), []);
    assert_eq!(app.waits(29 * SECOND), []);
    let actions = app.waits(SECOND);
    assert_eq!(actions, [edited(Answer::NotTakenBack)]);
    app.has_let_go();
    assert_eq!(app.is_here("studio"), [], "and nobody is asked later");
}

#[test]
fn as_long_as_nobody_knows_it_the_same_is_asked_again() {
    let mut app = App::at_studio();
    let mut request = app.asks_for_it();
    for lost in [Outcome::Unknown, Outcome::LeftOut] {
        app.does(Event::Ended(request.number, lost));
        request = sent(&app.waits(5 * SECOND));
        assert_eq!(request.operation, "session.chat_take_back");
    }
    // The app ends, and the next one goes on. Nobody waits for the answer to the tap any more.
    app.starts_again(HOUR);
    let what = app.message("m1").taking_back;
    assert_eq!(what, Some(TakingBack::Edit));
    app.mila(Place::At(studio()));
    let request = sent(&app.is_here("studio"));
    assert_eq!(request.operation, "session.chat_take_back");
    assert_eq!(app.answers(&request, &gone()), []);
    assert_eq!(app.why("m1"), Why::TakenBack);
}

/// Its words may be only here by then, so they stay, but nobody sees them as long as the entry can still be there.
#[test]
fn after_47_hours_only_the_list_settles_it() {
    let given_up = || {
        let mut app = App::at_studio();
        let request = app.asks_for_it();
        app.loses_the_answer(&request);
        app.is_away("studio");
        assert_eq!(app.waits(47 * HOUR), [edited(Answer::NotTakenBack)]);
        assert!(app.outbox.all_messages().is_empty());
        app.starts_again(HOUR);
        app.mila(Place::At(studio()));
        assert_eq!(app.is_here("studio"), []);
        app
    };
    let mut app = given_up();
    assert_eq!(app.shows(&[("m1", Shows::TakenBack)]), []);
    assert_eq!(app.why("m1"), Why::TakenBack);

    let mut app = given_up();
    assert_eq!(app.shows(&[("m1", is_refused())]), []);
    app.has_let_go();

    // Before the list says anything, the person tries it once more.
    let mut app = given_up();
    let request = app.asks_for_it();
    assert_eq!(app.answers(&request, &gone()), [edited(done("m1"))]);
    assert_eq!(app.why("m1"), Why::TakenBack);

    let mut app = App::at_studio();
    let request = app.asks_for_it();
    app.loses_the_answer(&request);
    // Nobody knows how much of the time is over.
    app.starts_again(-DAY);
    assert!(app.outbox.all_messages().is_empty());
    app.shows(&[("m1", Shows::TakenBack)]);
    assert_eq!(app.why("m1"), Why::TakenBack);
}

/// What version 0.31 stored to withdraw an entry and send its words again. With `is_over` it had already given up asking.
fn kept_to_send_again(app: &App, is_over: bool) -> Record {
    let now = app.now.real;
    let mut wish = json!({
        "what": "send_again",
        "until": {"at": now + 47 * HOUR, "given": 47 * HOUR},
        "new_id": "n1",
    });
    if is_over {
        wish["is_over"] = true.into();
    }
    let chat = json!({"computer": "studio", "harness": "opencode2", "session": "ses_mila"});
    let record = json!({"message": {
        "to": {"fonso": {"fonso": "mila", "mode": "steer"}},
        "text": words("m1"),
        "written": now,
        "age": {"at": now, "ms": 0},
        "place": 0,
        "home": "studio",
        "step": {"taken": {
            "door": {"chat": chat},
            "at": now,
            "until": {"at": now + 30 * DAY, "given": 30 * DAY},
            "event": null,
            "listed": null,
            "wish": wish,
            "is_anothers": true,
        }},
    }});
    let mut bytes = vec![1];
    bytes.extend(record.to_string().bytes());
    Record::new(bytes)
}

/// The app was updated while such a record was there.
fn updated(is_over: bool) -> App {
    let mut app = App::at_studio();
    app.field = Some("a draft".into());
    let record = kept_to_send_again(&app, is_over);
    app.disk.insert("m1".as_id(), record);
    assert_eq!(app.starts_again(HOUR), [], "it can be read");
    assert_eq!(app.mila(Place::At(studio())), []);
    assert_eq!(
        app.is_here("studio"),
        [],
        "nothing is asked and nothing sent"
    );
    assert!(app.outbox.all_messages().is_empty());
    app
}

#[test]
fn an_earlier_versions_wish_to_send_again_only_waits_for_the_list() {
    for is_over in [false, true] {
        // The withdrawal had run, and only its answer was lost.
        for shows in [Shows::TakenBack, Shows::NeverSeen] {
            let mut app = updated(is_over);
            assert_eq!(app.shows(&[("m1", shows)]), []);
            assert_eq!(app.why("m1"), Why::TakenBack);
            assert_eq!(app.message("m1").text.as_ref(), words("m1"));
            assert_eq!(app.field.as_deref(), Some("a draft"));
            assert!(!app.is_there("n1"), "nothing goes by itself");
            assert_eq!(app.wants(Event::Edit("m1".as_id())), done("m1"));
            assert_eq!(app.field, Some(words("m1")));
        }

        // It had never run: the entry still stands there, so nothing is needed here.
        let mut app = updated(is_over);
        assert_eq!(app.shows(&[("m1", is_refused())]), []);
        assert!(app.disk.is_empty());
        assert!(app.outbox.all_messages().is_empty());
        assert_eq!(app.outbox.settled_ids(), [], "and nobody withdraws it now");
        assert_eq!(app.field.as_deref(), Some("a draft"));
    }
}

#[test]
fn an_earlier_versions_words_stay_until_the_list_settles_them() {
    for is_over in [false, true] {
        let mut app = updated(is_over);
        // No list comes for months, and what comes then doesn't say where the words are.
        for _ in 0..3 {
            assert_eq!(app.waits(40 * DAY), []);
            assert_eq!(app.shows(&[("m1", Shows::Unknown)]), []);
            // Setting the clock writes every record anew.
            app.now.real += HOUR;
            assert_eq!(app.does(Event::Opened), []);
            assert_eq!(app.starts_again(DAY), []);
            assert_eq!(app.mila(Place::At(studio())), []);
            assert_eq!(app.is_here("studio"), []);
            assert!(app.outbox.all_messages().is_empty());
        }
        let kept = std::str::from_utf8(&app.disk[&"m1".as_id()].bytes()[1..]).expect("UTF-8");
        assert!(kept.contains(&words("m1")) && kept.contains("n1"), "{kept}");
        // Neither command can make a send of it.
        let again = Event::SendAgain {
            id: "m1".as_id(),
            new_id: "n1".as_id(),
        };
        let listed = Event::RetryListed {
            to: to_mila(),
            chat: studio(),
            id: "m1".as_id(),
            new_id: "n1".as_id(),
            refusal: Unsent::default(),
        };
        for event in [again, listed] {
            let not_now = replied("m1", Command::SendAgain, Answer::NotNow);
            assert_eq!(app.does(event), [not_now]);
        }
        assert_eq!(app.shows(&[("m1", Shows::TakenBack)]), []);
        assert_eq!(app.why("m1"), Why::TakenBack);
        assert_eq!(app.message("m1").text.as_ref(), words("m1"));
    }
}

#[test]
fn a_new_wish_to_edit_an_earlier_versions_words_may_fail_without_losing_them() {
    let mut app = updated(false);
    let request = app.asks_for_it();
    app.loses_the_answer(&request);
    app.is_away("studio");
    assert_eq!(app.waits(47 * HOUR), [edited(Answer::NotTakenBack)]);
    assert_eq!(app.waits(40 * DAY), []);
    app.starts_again(DAY);
    app.shows(&[("m1", Shows::TakenBack)]);
    assert_eq!(app.message("m1").text.as_ref(), words("m1"));
}

#[test]
fn it_goes_along_when_the_entry_moves_with_its_fonso() {
    let mut app = App::at_studio();
    let old = app.asks_for_it();
    app.is_here("laptop");
    app.mila(Place::At(laptop()));
    let request = sent(&app.is_shown_by(laptop(), &[("m1", is_refused())]));
    assert_eq!(request.computer.as_str(), "laptop");
    assert_eq!(app.answers(&old, &stays("delivered")), []);
    assert_eq!(app.answers(&request, &gone()), [edited(done("m1"))]);
    assert_eq!(app.why("m1"), Why::TakenBack);

    // The new place has never had it. It was refused at the old one, so nobody has it.
    let mut app = App::at_studio();
    let request = app.asks_for_it();
    app.loses_the_answer(&request);
    app.mila(Place::At(laptop()));
    let actions = app.is_shown_by(laptop(), &[("m1", Shows::NeverSeen)]);
    assert_eq!(actions, [edited(done("m1"))]);
    assert_eq!(app.why("m1"), Why::TakenBack);
}

#[test]
fn a_computer_that_is_unpaired_ends_it() {
    let mut app = App::at_studio();
    app.is_away("studio");
    app.takes_over_an_entry();
    let studio = chat_outbox::ComputerId::new("studio");
    let actions = app.does(Event::Computer(studio, Standing::NotPaired));
    assert_eq!(actions, [edited(Answer::NotTakenBack)]);
    app.has_let_go();
}

#[test]
fn a_storage_that_fails_loses_nothing() {
    let mut app = App::at_studio();
    app.disk_fails = true;
    assert_eq!(app.takes_over_an_entry(), [edited(Answer::NotStored)]);
    assert!(app.outbox.all_messages().is_empty());
    app.disk_fails = false;
    let request = app.asks_for_it();
    app.disk_fails = true;
    assert_eq!(app.answers(&request, &gone()), []);
    assert_eq!(app.message("m1").text.as_ref(), words("m1"));
    app.disk_fails = false;
    assert_eq!(app.waits(5 * SECOND), [edited(done("m1"))]);
    assert_eq!(app.why("m1"), Why::TakenBack);
}

#[test]
fn what_makes_no_sense_changes_nothing() {
    let mut app = App::at_studio();
    let mut letter = app.letter("m1", to_mila());
    letter.files = vec![FileId::new("photo")];
    let with_files = Event::TakeOver {
        letter,
        chat: studio(),
    };
    assert_eq!(app.does(with_files), [edited(Answer::NoFilesHere)]);
    let mut letter = app.letter("m1", to_mila());
    letter.id = "".as_id();
    let without_an_id = Event::TakeOver {
        letter,
        chat: studio(),
    };
    let bad_id = replied("", Command::Edit, Answer::BadId);
    assert_eq!(app.does(without_an_id), [bad_id]);
    app.has_let_go();
    // Twice is once, and both taps are answered.
    let request = app.asks_for_it();
    assert_eq!(app.takes_over_an_entry(), []);
    let again = Event::SendAgain {
        id: "m1".as_id(),
        new_id: "n1".as_id(),
    };
    let not_now = replied("m1", Command::SendAgain, Answer::NotNow);
    assert_eq!(app.does(again), [not_now]);
    let actions = app.answers(&request, &gone());
    assert_eq!(actions, [edited(done("m1")), edited(done("m1"))]);
}

/// The computer may do what it was asked for and lose its answer, the app may end at any moment, and the storage may fail. In the
/// end the words stand in exactly one place.
#[test]
fn whatever_happens_the_words_are_in_one_place_in_the_end() {
    cases("whatever_happens_the_words_are", 3_000, |seed| {
        let mut random = Random::new(seed);
        let mut app = App::at_studio();
        let mut has_entry = true;
        let mut open = app.takes_over_an_entry();
        for step in 0..200 {
            let is_calm = step > 60;
            app.disk_fails = !is_calm && random.once_in(6);
            let next = open
                .iter()
                .position(|action| matches!(action, Action::Send(_)));
            if let Some(Action::Send(request)) = next.map(|at| open.remove(at)) {
                assert_eq!(request.operation, "session.chat_take_back");
                let runs = is_calm || !random.once_in(3);
                has_entry &= !runs;
                let outcome = match random.below(3) {
                    _ if !runs => Outcome::DidNotRun(NotRun::NotReady),
                    0 if !is_calm => Outcome::Unknown,
                    _ => Outcome::Answered(gone()),
                };
                open.extend(app.does(Event::Ended(request.number, outcome)));
                continue;
            }
            match random.below(if is_calm { 2 } else { 4 }) {
                0 => {
                    let shows = match has_entry {
                        true => is_refused(),
                        false => Shows::TakenBack,
                    };
                    open.extend(app.shows(&[("m1", shows)]));
                }
                1 => open.extend(app.waits(MINUTE)),
                2 => {
                    open = app.starts_again(SECOND);
                    open.extend(app.mila(Place::At(studio())));
                    open.extend(app.is_here("studio"));
                }
                _ => {
                    app.is_away("studio");
                    open.clear();
                    let hours = random.between(0, 60);
                    app.waits(hours * HOUR);
                    open.extend(app.is_here("studio"));
                }
            }
        }
        let words_here = app.outbox.all_messages().len();
        let places = usize::from(has_entry) + words_here;
        let messages = app.outbox.all_messages();
        assert_eq!(places, 1, "{has_entry} {messages:?}");
        assert_eq!(app.field, None, "nobody has asked for them there");
    });
}
