//! A refused message that another device has sent: the person edits it here, or sends it again.

use chat_outbox::{
    Action, Address, Answer, Command, Event, FileId, NotRun, Offers, Outcome, Place, Request,
    Shows, Standing, State, TakingBack, Unsent, Why,
};
use serde_json::{Value, json};

use crate::support::{
    App, AsId, DAY, HOUR, MINUTE, OK, Random, SECOND, cases, done, id_in, laptop, replied, sent,
    studio, to_mila, words,
};

impl App {
    /// The person taps "Edit", or "Send again" with this new id, on the entry `m1` in studio's list.
    fn takes_over_an_entry(&mut self, new_id: Option<&str>) -> Vec<Action> {
        self.takes_over_from(studio(), new_id)
    }

    fn takes_over_from(&mut self, chat: Address, new_id: Option<&str>) -> Vec<Action> {
        let letter = self.letter("m1", to_mila());
        self.does(Event::TakeOver {
            letter,
            chat,
            new_id: new_id.map(AsId::as_id),
        })
    }

    /// The same, and studio is asked at once.
    fn asks_for_it(&mut self, new_id: Option<&str>) -> Request {
        let request = sent(&self.takes_over_an_entry(new_id));
        assert_eq!(request.operation, "session.chat_take_back");
        let params: Value = serde_json::from_str(&request.params).expect("JSON");
        let expected = json!({"harness": "opencode2", "session": "ses_mila", "ids": ["m1"]});
        assert_eq!(params, expected);
        let what = match new_id {
            Some(_) => TakingBack::SendAgain,
            None => TakingBack::Edit,
        };
        assert_eq!(self.message("m1").taking_back, Some(what));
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

fn sent_again(answer: Answer) -> Action {
    replied("m1", Command::SendAgain, answer)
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
        new_id: None,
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
    let request = app.asks_for_it(None);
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

#[test]
fn it_goes_again_as_a_message_of_this_device_when_its_entry_is_gone() {
    let mut app = App::at_studio();
    let request = app.asks_for_it(Some("n1"));
    app.shows(&[("m1", is_refused())]);
    assert!(!app.is_there("n1"), "nothing is sent before that");
    let writes = app.writes;
    let actions = app.answers(&request, &gone());
    let [Action::Send(request), answer] = &actions[..] else {
        panic!("{actions:?}");
    };
    assert_eq!(*answer, sent_again(done("n1")));
    assert_eq!(
        app.writes,
        writes + 1,
        "the end of one and the begin of the other"
    );
    assert_eq!(request.operation, chat_outbox::ENQUEUE);
    assert_eq!(id_in(request), "n1".as_id());
    let params: Value = serde_json::from_str(&request.params).expect("JSON");
    assert_eq!(params["text"], words("m1"));
    assert!(!app.is_there("m1"));
    let first_id = &app.message("n1").first_id;
    assert_eq!(
        *first_id,
        "m1".as_id(),
        "the page goes on with the same row"
    );
    app.answers(request, OK);
    assert_eq!(app.state("n1"), State::Taken { awaits: None });
    // The same tap once more, for example in a new core.
    assert_eq!(
        app.takes_over_an_entry(Some("n1")),
        [sent_again(done("n1"))]
    );
}

#[test]
fn the_age_of_a_new_send_counts_the_wait_to_take_back_the_message() {
    let mut app = App::at_studio();
    app.does(Event::WakesSleeping(
        chat_outbox::ComputerId::new("studio"),
        true,
    ));
    let take_back = app.asks_for_it(Some("n1"));
    app.passes(3 * SECOND);
    let actions = app.answers(&take_back, &gone());
    let [Action::Send(request), reply] = &actions[..] else {
        panic!("{actions:?}");
    };
    assert_eq!(*reply, sent_again(done("n1")));
    let params: Value = serde_json::from_str(&request.params).unwrap();
    assert_eq!(params["clientMessageId"], "n1");
    assert_eq!(params["ageMs"], 3 * SECOND);
}

/// Whatever comes first settles it, the answer or the list.
#[test]
fn the_list_settles_it_too() {
    for shows in [Shows::TakenBack, Shows::NeverSeen] {
        let mut app = App::at_studio();
        let request = app.asks_for_it(None);
        app.loses_the_answer(&request);
        assert_eq!(app.shows(&[("m1", shows.clone())]), [edited(done("m1"))]);
        assert_eq!(app.why("m1"), Why::TakenBack, "{shows:?}");

        let mut app = App::at_studio();
        let request = app.asks_for_it(Some("n1"));
        app.loses_the_answer(&request);
        let actions = app.shows(&[("m1", shows)]);
        assert_eq!(actions[1], sent_again(done("n1")));
        assert_eq!(id_in(&sent(&actions[..1])), "n1".as_id());
    }
    for (shows, answer) in [
        (Shows::Unknown, Answer::NotTakenBack),
        (Shows::Arrived, Answer::HasArrived),
    ] {
        let mut app = App::at_studio();
        app.asks_for_it(Some("n1"));
        assert_eq!(app.shows(&[("m1", shows)]), [sent_again(answer)]);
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
        let request = app.asks_for_it(None);
        assert_eq!(app.answers(&request, &body), [edited(answer.clone())]);
        app.has_let_go();
        // The person can try it once more.
        let request = app.asks_for_it(Some("n1"));
        assert_eq!(app.answers(&request, &body), [sent_again(answer)]);
        app.has_let_go();
    }
    let mut app = App::at_studio();
    app.is_away("studio");
    assert_eq!(app.takes_over_an_entry(Some("n1")), []);
    assert_eq!(app.waits(29 * SECOND), []);
    let actions = app.waits(SECOND);
    assert_eq!(actions, [sent_again(Answer::NotTakenBack)]);
    app.has_let_go();
    assert_eq!(app.is_here("studio"), [], "and nothing goes later");
}

#[test]
fn as_long_as_nobody_knows_it_nothing_is_sent_and_it_is_asked_again() {
    let mut app = App::at_studio();
    let mut request = app.asks_for_it(Some("n1"));
    for lost in [Outcome::Unknown, Outcome::LeftOut] {
        app.does(Event::Ended(request.number, lost));
        request = sent(&app.waits(5 * SECOND));
        assert_eq!(request.operation, "session.chat_take_back");
    }
    // The app ends, and the next one goes on. Nobody waits for the answer to the tap any more.
    app.starts_again(HOUR);
    let what = app.message("m1").taking_back;
    assert_eq!(what, Some(TakingBack::SendAgain));
    app.mila(Place::At(studio()));
    let request = sent(&app.is_here("studio"));
    assert_eq!(request.operation, "session.chat_take_back");
    let actions = app.answers(&request, &gone());
    assert_eq!(id_in(&sent(&actions)), "n1".as_id());
}

/// Its words may be only here by then, so they stay, but nobody sees them as long as the entry can still be there.
#[test]
fn after_47_hours_only_the_list_settles_it() {
    let given_up = |new_id| {
        let mut app = App::at_studio();
        let request = app.asks_for_it(new_id);
        app.loses_the_answer(&request);
        app.is_away("studio");
        let actions = app.waits(47 * HOUR);
        let [Action::Reply { answer, .. }] = &actions[..] else {
            panic!("{actions:?}");
        };
        assert_eq!(*answer, Answer::NotTakenBack);
        assert!(app.outbox.all_messages().is_empty());
        app.starts_again(HOUR);
        app.mila(Place::At(studio()));
        assert_eq!(app.is_here("studio"), []);
        app
    };
    for new_id in [None, Some("n1")] {
        let mut app = given_up(new_id);
        assert_eq!(app.shows(&[("m1", Shows::TakenBack)]), []);
        assert_eq!(
            app.why("m1"),
            Why::TakenBack,
            "nothing goes by itself so late"
        );

        let mut app = given_up(new_id);
        assert_eq!(app.shows(&[("m1", is_refused())]), []);
        app.has_let_go();

        // Before the list says anything, the person tries it once more.
        let mut app = given_up(new_id);
        let request = app.asks_for_it(Some("n2"));
        let actions = app.answers(&request, &gone());
        assert_eq!(actions[1], sent_again(done("n2")));
    }
    let mut app = App::at_studio();
    let request = app.asks_for_it(Some("n1"));
    app.loses_the_answer(&request);
    // Nobody knows how much of the time is over.
    app.starts_again(-DAY);
    assert!(app.outbox.all_messages().is_empty());
    app.shows(&[("m1", Shows::TakenBack)]);
    assert_eq!(app.why("m1"), Why::TakenBack);
}

#[test]
fn it_goes_along_when_the_entry_moves_with_its_fonso() {
    let mut app = App::at_studio();
    let old = app.asks_for_it(Some("n1"));
    app.is_here("laptop");
    app.mila(Place::At(laptop()));
    let request = sent(&app.is_shown_by(laptop(), &[("m1", is_refused())]));
    assert_eq!(request.computer.as_str(), "laptop");
    assert_eq!(app.answers(&old, &stays("delivered")), []);
    let actions = app.answers(&request, &gone());
    assert_eq!(sent(&actions[..1]).computer.as_str(), "laptop");

    // The new place has never had it. It was refused at the old one, so nobody has it.
    let mut app = App::at_studio();
    let request = app.asks_for_it(None);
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
    app.takes_over_an_entry(None);
    let studio = chat_outbox::ComputerId::new("studio");
    let actions = app.does(Event::Computer(studio, Standing::NotPaired));
    assert_eq!(actions, [edited(Answer::NotTakenBack)]);
    app.has_let_go();
}

#[test]
fn a_storage_that_fails_loses_and_sends_nothing() {
    let mut app = App::at_studio();
    app.disk_fails = true;
    assert_eq!(
        app.takes_over_an_entry(Some("n1")),
        [sent_again(Answer::NotStored)]
    );
    assert!(app.outbox.all_messages().is_empty());
    app.disk_fails = false;
    let request = app.asks_for_it(Some("n1"));
    app.disk_fails = true;
    assert_eq!(app.answers(&request, &gone()), []);
    let what = app.message("m1").taking_back;
    assert_eq!(what, Some(TakingBack::SendAgain));
    app.disk_fails = false;
    let actions = app.waits(5 * SECOND);
    assert_eq!(actions[1], sent_again(done("n1")));
    assert_eq!(id_in(&sent(&actions[..1])), "n1".as_id());
}

#[test]
fn what_makes_no_sense_changes_nothing() {
    let mut app = App::at_studio();
    let mut letter = app.letter("m1", to_mila());
    letter.files = vec![FileId::new("photo")];
    let with_files = Event::TakeOver {
        letter,
        chat: studio(),
        new_id: None,
    };
    assert_eq!(app.does(with_files), [edited(Answer::NoFilesHere)]);
    assert_eq!(
        app.takes_over_an_entry(Some("")),
        [sent_again(Answer::BadId)]
    );
    app.has_let_go();
    // Twice is once, and both taps are answered.
    let request = app.asks_for_it(None);
    assert_eq!(app.takes_over_an_entry(None), []);
    assert_eq!(
        app.takes_over_an_entry(Some("n1")),
        [sent_again(Answer::NotNow)]
    );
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
        let (mut has_entry, mut arrived) = (true, 0);
        let new_id = random.once_in(2).then_some("n1");
        let mut open = app.takes_over_an_entry(new_id);
        for step in 0..200 {
            let is_calm = step > 60;
            app.disk_fails = !is_calm && random.once_in(6);
            let next = open
                .iter()
                .position(|action| matches!(action, Action::Send(_)));
            if let Some(Action::Send(request)) = next.map(|at| open.remove(at)) {
                let runs = is_calm || !random.once_in(3);
                let body = if request.operation == "session.chat_take_back" && runs {
                    has_entry = false;
                    gone()
                } else {
                    arrived += usize::from(runs && arrived == 0);
                    OK.to_owned()
                };
                let outcome = match random.below(3) {
                    _ if !runs => Outcome::DidNotRun(NotRun::NotReady),
                    0 if !is_calm => Outcome::Unknown,
                    _ => Outcome::Answered(body),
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
        let words_here = app
            .outbox
            .all_messages()
            .iter()
            .filter(|message| match &message.state {
                // After two days nobody knows it here. It says so once, whether or not the message is there.
                State::Stopped { why, .. } => *why != Why::MayHaveArrived || arrived == 0,
                _ => false,
            })
            .count();
        let places = usize::from(has_entry) + words_here + arrived;
        assert_eq!(
            places,
            1,
            "{has_entry} {arrived} {:?}",
            app.outbox.all_messages()
        );
        assert_eq!(app.field, None, "nobody has asked for them there");
    });
}
