//! The person takes back a message that waits at its computer.

use chat_outbox::{
    Action, Address, Answer, Awaits, Command, Event, NotRun, Offers, Outcome, Request, Shows,
    Standing, State, TakingBack, Unsent, Why,
};
use serde_json::{Value, json};

use crate::support::{
    App, AsId, DAY, HOUR, MINUTE, OK, SECOND, at, done, id_in, laptop, queued, refused, replied,
    sent, studio, words,
};

const EDIT_AND_DELETE: Offers = Offers {
    try_now: false,
    send_again: false,
    edit: true,
    delete: true,
    agree: false,
};

impl App {
    /// Mila works, and this message waits for her at studio, which can give it back.
    fn has_in_line(&mut self, id: &str) {
        self.has_taken(id);
        self.shows(&[(id, queued())]);
        self.gives_back(studio(), true);
        assert_eq!(self.offers(id), EDIT_AND_DELETE);
    }

    fn gives_back(&mut self, chat: Address, is_offered: bool) {
        let says = Event::ChatTakesBack { chat, is_offered };
        assert_eq!(self.does(says), []);
    }

    /// The person wants to edit it, and studio is asked.
    fn wants_back(&mut self, id: &str) -> Request {
        let request = sent(&self.does(Event::Edit(id.as_id())));
        assert_eq!(request.operation, "session.chat_take_back");
        assert_eq!(self.message(id).taking_back, Some(TakingBack::Edit));
        assert_eq!(self.offers(id), Offers::default());
        request
    }

    fn wants_gone(&mut self, id: &str) -> Request {
        let request = sent(&self.does(Event::Delete(id.as_id())));
        assert_eq!(self.message(id).taking_back, Some(TakingBack::Delete));
        request
    }

    /// The message waits as before, and it's offered once more.
    fn goes_on_waiting(&self, id: &str) {
        assert_eq!(self.state(id), State::Taken { awaits: None });
        assert_eq!(self.message(id).taking_back, None);
        assert_eq!(self.offers(id), EDIT_AND_DELETE);
    }

    /// It has stopped with its words. The page's own "Edit" puts them into the field, once.
    fn comes_into_the_field(&mut self, id: &str) {
        assert_eq!(self.field, None, "not before the page wants it");
        assert_eq!(self.wants(Event::Edit(id.as_id())), done(id));
        assert_eq!(self.field.take(), Some(words(id)));
        assert!(!self.is_there(id));
    }
}

fn gone(id: &str) -> String {
    json!({"result": {"gone": [id], "stays": {}}}).to_string()
}

fn stays(id: &str, why: &str) -> String {
    json!({"result": {"gone": [], "stays": {id: why}}}).to_string()
}

fn edited(id: &str, answer: Answer) -> Vec<Action> {
    vec![replied(id, Command::Edit, answer)]
}

fn deleted(id: &str, answer: Answer) -> Vec<Action> {
    vec![replied(id, Command::Delete, answer)]
}

fn sample(name: &str) -> Value {
    let folder = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/phone-chat-take-back-v1/"
    );
    let text = std::fs::read_to_string(format!("{folder}{name}.json")).expect("a sample");
    serde_json::from_str(&text).expect("JSON")
}

/// Every recorded answer, and the request byte for byte apart from the order of its members.
#[test]
fn each_recorded_answer_does_what_the_table_says() {
    let chat = at("studio", "broca", "alfonso:head");
    for (name, id) in [
        ("02-gone", "c-1"),
        ("03-asked-again", "c-1"),
        ("05-unavailable", "c-2"),
        ("06-unsupported", "c-2"),
        ("07-unknown", "c-2"),
        ("08-delivered", "c-2"),
    ] {
        let mut app = App::new();
        app.mila(chat_outbox::Place::At(chat.clone()));
        app.is_here("studio");
        app.has_taken(id);
        app.is_shown_by(chat.clone(), &[(id, queued())]);
        app.gives_back(chat.clone(), true);
        let request = app.wants_back(id);
        let recorded = sample(&format!("{name}.request"));
        let params: Value = serde_json::from_str(&request.params).expect("JSON");
        assert_eq!(request.operation, recorded["method"], "{name}");
        assert_eq!(params, recorded["params"], "{name}");
        let actions = app.answers(&request, &sample(name).to_string());
        match name {
            "02-gone" | "03-asked-again" => {
                assert_eq!(actions, edited(id, done(id)), "{name}");
                assert_eq!(app.why(id), Why::TakenBack, "{name}");
            }
            "05-unavailable" => {
                assert_eq!(actions, edited(id, Answer::NotTakenBack));
                app.goes_on_waiting(id);
            }
            "06-unsupported" => {
                assert_eq!(actions, edited(id, Answer::NotTakenBack));
                assert_eq!(app.state(id), State::Taken { awaits: None });
                assert_eq!(app.offers(id), Offers::default());
                app.gives_back(chat.clone(), true);
                app.goes_on_waiting(id);
            }
            "07-unknown" => {
                assert_eq!(actions, []);
                assert_eq!(app.message(id).taking_back, Some(TakingBack::Edit));
            }
            "08-delivered" => {
                assert_eq!(actions, edited(id, Answer::HasArrived));
                assert_eq!(app.message(id).taking_back, None);
                assert_eq!(app.offers(id), Offers::default());
            }
            _ => unreachable!(),
        }
        assert_eq!(app.field, None, "{name}");
    }
}

#[test]
fn it_is_offered_only_while_it_waits_there_and_can_be_given_back() {
    let mut app = App::at_studio();
    app.has_taken("m1");
    app.gives_back(studio(), true);
    assert_eq!(app.offers("m1"), Offers::default(), "nobody lists it yet");
    app.shows(&[("m1", queued())]);
    assert_eq!(app.offers("m1"), EDIT_AND_DELETE);
    app.is_away("studio");
    assert_eq!(app.offers("m1"), Offers::default());
    assert_eq!(app.wants(Event::Edit("m1".as_id())), Answer::NotNow);
    app.is_here("studio");
    app.gives_back(studio(), false);
    assert_eq!(app.wants(Event::Delete("m1".as_id())), Answer::NotNow);
    app.gives_back(laptop(), true);
    assert_eq!(app.offers("m1"), Offers::default(), "that's another chat");
    app.gives_back(studio(), true);
    app.shows(&[("m1", Shows::Other)]);
    assert_eq!(app.offers("m1"), Offers::default());
}

/// The messages have gone along with the Fonso, so the old chat could never give this one back.
#[test]
fn it_is_not_offered_where_the_fonso_no_longer_lives() {
    use chat_outbox::Place;
    for place in [Place::At(laptop()), Place::Moving, Place::Archived] {
        let mut app = App::at_studio();
        app.has_in_line("m1");
        app.mila(place);
        assert_eq!(app.offers("m1"), Offers::default());
        assert_eq!(app.wants(Event::Edit("m1".as_id())), Answer::NotNow);
        app.mila(Place::At(studio()));
        assert_eq!(app.offers("m1"), EDIT_AND_DELETE);
    }
}

#[test]
fn a_take_back_answer_that_ends_the_wait_clears_its_account_reset() {
    for (body, reply) in [
        (gone("m1"), done("m1")),
        (stays("m1", "delivered"), Answer::HasArrived),
    ] {
        let mut app = App::at_studio();
        app.has_in_line("m1");
        let reset = app.now.real + MINUTE;
        let queued = Shows::Waits {
            awaits: Some(Awaits {
                party: "runner".into(),
                reason: "account_limit".into(),
                account_reset_at_ms: Some(reset),
                ..Awaits::default()
            }),
        };
        app.shows(&[("m1", queued)]);
        assert_eq!(app.state("m1").account_reset_at_ms(), Some(reset));
        let request = app.wants_back("m1");
        assert_eq!(app.answers(&request, &body), edited("m1", reply));
        assert_eq!(app.state("m1").account_reset_at_ms(), None);
        if matches!(
            app.state("m1"),
            State::Stopped {
                why: Why::TakenBack,
                ..
            }
        ) {
            let stale = Shows::Refused(Unsent {
                runner_code: Some("account_limit_exhausted".into()),
                account_reset_at_ms: Some(reset),
                ..Unsent::default()
            });
            assert_eq!(app.shows(&[("m1", stale)]), []);
            assert_eq!(app.state("m1").account_reset_at_ms(), None);
        }
    }
}

#[test]
fn an_edited_message_keeps_its_words_until_the_page_wants_them() {
    let mut app = App::at_studio();
    app.has_in_line("m1");
    let writes = app.writes;
    let request = app.wants_back("m1");
    assert_eq!(
        app.writes,
        writes + 1,
        "it's stored before anybody is asked"
    );
    let actions = app.answers(&request, &gone("m1"));
    assert_eq!(actions, edited("m1", done("m1")));
    assert_eq!(app.why("m1"), Why::TakenBack);
    let offers = app.offers("m1");
    assert!(offers.edit && offers.delete && offers.send_again);

    // The list says it later, and at every start. That's no other device.
    app.shows(&[("m1", Shows::TakenBack)]);
    app.starts_again(DAY);
    app.shows(&[("m1", Shows::TakenBack)]);
    assert_eq!(app.why("m1"), Why::TakenBack);
    app.comes_into_the_field("m1");
}

#[test]
fn one_that_was_taken_back_goes_again_under_a_new_id() {
    let mut app = App::at_studio();
    app.has_in_line("m1");
    let request = app.wants_back("m1");
    app.answers(&request, &gone("m1"));
    let actions = app.wants_again("m1", "n1");
    let actions: Vec<_> = actions
        .into_iter()
        .filter(|action| matches!(action, Action::Send(_)))
        .collect();
    assert_eq!(id_in(&sent(&actions)), "n1".as_id());
}

#[test]
fn a_deleted_message_ends_when_it_is_gone_and_not_before() {
    let mut app = App::at_studio();
    app.has_in_line("m1");
    let request = app.wants_gone("m1");
    app.loses_the_answer(&request);
    assert!(app.is_there("m1"));
    let request = sent(&app.waits(5 * SECOND));
    let actions = app.answers(&request, &gone("m1"));
    assert_eq!(actions, deleted("m1", done("m1")));
    assert!(!app.is_there("m1"));
    assert_eq!(app.field, None);
}

/// The table of what the list can say, for both wishes. Whatever comes first settles it.
#[test]
fn the_list_settles_a_wish_too() {
    let refused = Shows::Refused(Unsent {
        reason: Some("runner_unavailable".to_owned()),
        ..Unsent::default()
    });
    let not_delivered = Why::NotDelivered(Some("runner_unavailable".to_owned()));
    let table = [
        (Shows::TakenBack, Some(Why::TakenBack), done("m1")),
        (refused, Some(not_delivered), done("m1")),
        (Shows::NeverSeen, Some(Why::NotDelivered(None)), done("m1")),
        (
            Shows::Unknown,
            Some(Why::MayHaveArrived),
            Answer::NotTakenBack,
        ),
        (Shows::Arrived, None, Answer::HasArrived),
    ];
    for (shows, why, answer) in table {
        let mut app = App::at_studio();
        app.has_in_line("m1");
        let request = app.wants_back("m1");
        app.loses_the_answer(&request);
        let actions = app.shows(&[("m1", shows.clone())]);
        assert_eq!(actions, edited("m1", answer.clone()), "{shows:?}");
        let Some(why) = why else {
            assert!(!app.is_there("m1"));
            continue;
        };
        assert_eq!(app.why("m1"), why);
        assert_eq!(app.offers("m1").edit, why != Why::MayHaveArrived);
        // The call that was lost can still have been the one that let go of the message, so the words stay. If nobody knew until now
        // whether the Fonso has it, it surely doesn't.
        app.shows(&[("m1", Shows::TakenBack)]);
        let settled = match why {
            Why::MayHaveArrived => Why::TakenBack,
            why => why,
        };
        assert_eq!(app.why("m1"), settled);
        app.comes_into_the_field("m1");

        let mut app = App::at_studio();
        app.has_in_line("m1");
        app.wants_gone("m1");
        let actions = app.shows(&[("m1", shows)]);
        assert_eq!(actions, deleted("m1", done("m1")));
        assert!(!app.is_there("m1"));
    }
}

#[test]
fn a_wish_ends_when_the_fonso_has_moved_and_nobody_can_be_asked() {
    let laptop = crate::support::laptop();
    let mut app = App::at_studio();
    app.has_in_line("m1");
    let request = app.wants_back("m1");
    app.loses_the_answer(&request);
    app.mila(chat_outbox::Place::At(laptop.clone()));
    let actions = app.is_shown_by(laptop.clone(), &[("m1", Shows::NeverSeen)]);
    assert_eq!(actions, edited("m1", Answer::NotTakenBack));
    assert_eq!(app.why("m1"), Why::MayHaveArrived);

    let mut app = App::at_studio();
    app.has_in_line("m1");
    let request = app.wants_gone("m1");
    app.loses_the_answer(&request);
    app.mila(chat_outbox::Place::At(laptop.clone()));
    let actions = app.is_shown_by(laptop, &[("m1", Shows::NeverSeen)]);
    assert_eq!(actions, deleted("m1", done("m1")));
    assert!(!app.is_there("m1"));
}

#[test]
fn without_a_wish_somebody_else_has_deleted_it() {
    let mut app = App::at_studio();
    app.has_in_line("m1");
    app.shows(&[("m1", Shows::TakenBack)]);
    assert!(!app.is_there("m1"));

    // The same after a wish that surely came to nothing.
    app.has_in_line("m2");
    let request = app.wants_back("m2");
    app.answers(&request, &stays("m2", "unavailable"));
    app.shows(&[("m2", Shows::TakenBack)]);
    assert!(!app.is_there("m2"));
}

#[test]
fn in_doubt_it_asks_after_five_seconds_for_a_minute_and_then_every_thirty() {
    let mut app = App::at_studio();
    app.has_in_line("m1");
    let mut request = app.wants_back("m1");
    let first = request.params.clone();
    for _ in 0..12 {
        assert_eq!(app.answers(&request, &stays("m1", "a_later_word")), []);
        assert_eq!(app.waits(5 * SECOND - 1), []);
        request = sent(&app.waits(1));
        assert_eq!(request.params, first);
    }
    app.loses_the_answer(&request);
    assert_eq!(app.waits(30 * SECOND - 1), []);
    let request = sent(&app.waits(1));
    // A new session doesn't wait for the pause.
    app.loses_the_answer(&request);
    app.is_away("studio");
    let request = sent(&app.is_here("studio"));
    app.answers(&request, &gone("m1"));
    app.comes_into_the_field("m1");
}

#[test]
fn when_surely_no_call_has_run_for_half_a_minute_the_person_hears_it() {
    let mut app = App::at_studio();
    app.has_in_line("m1");
    let mut request = app.wants_back("m1");
    for _ in 0..5 {
        assert_eq!(app.did_not_run(&request, NotRun::NotReady), []);
        request = sent(&app.waits(5 * SECOND));
    }
    app.refuses(&request, "store_busy", "");
    let actions = app.waits(5 * SECOND);
    assert_eq!(actions, edited("m1", Answer::NotTakenBack));
    app.goes_on_waiting("m1");
    // And nothing is left of it for the next start.
    app.starts_again(MINUTE);
    app.is_here("studio");
    assert_eq!(app.message("m1").taking_back, None);
}

#[test]
fn a_computer_that_does_not_know_the_call_offers_it_no_more() {
    let not_offered = Outcome::DidNotRun(NotRun::NotOffered);
    for outcome in [refused("unknown_method", ""), not_offered] {
        let mut app = App::at_studio();
        app.has_in_line("m1");
        let request = app.wants_back("m1");
        let actions = app.does(Event::Ended(request.number, outcome));
        assert_eq!(actions, edited("m1", Answer::NotTakenBack));
        assert_eq!(app.offers("m1"), Offers::default());
    }
}

#[test]
fn a_wish_outlives_the_app() {
    let mut app = App::at_studio();
    app.has_in_line("m1");
    app.wants_back("m1");
    // The answer never comes: Android has ended the app.
    assert_eq!(app.starts_again(HOUR), []);
    assert_eq!(app.message("m1").taking_back, Some(TakingBack::Edit));
    // Nobody has the page open, and no list says anything.
    let request = sent(&app.is_here("studio"));
    assert_eq!(app.answers(&request, &gone("m1")), []);
    assert_eq!(app.why("m1"), Why::TakenBack);
    app.starts_again(HOUR);
    app.comes_into_the_field("m1");
}

#[test]
fn a_command_that_comes_again_after_a_start_joins_the_wish() {
    let mut app = App::at_studio();
    app.has_in_line("m1");
    app.wants_back("m1");
    app.starts_again(SECOND);
    assert_eq!(app.does(Event::Edit("m1".as_id())), []);
    assert_eq!(app.wants(Event::Delete("m1".as_id())), Answer::NotNow);
    let request = sent(&app.is_here("studio"));
    assert_eq!(app.does(Event::Edit("m1".as_id())), []);
    let actions = app.answers(&request, &gone("m1"));
    let twice = [edited("m1", done("m1")), edited("m1", done("m1"))].concat();
    assert_eq!(actions, twice);
}

#[test]
fn after_47_hours_nobody_is_asked_and_only_the_list_settles_it() {
    let mut app = App::at_studio();
    app.has_in_line("m1");
    let request = app.wants_back("m1");
    app.loses_the_answer(&request);
    app.is_away("studio");
    let actions = app.waits(47 * HOUR);
    assert_eq!(actions, edited("m1", Answer::NotTakenBack));
    assert_eq!(app.message("m1").taking_back, None);
    assert_eq!(app.is_here("studio"), []);
    app.starts_again(HOUR);
    assert_eq!(app.is_here("studio"), []);
    assert_eq!(app.waits(HOUR), []);
    // That may have been the call whose answer was lost.
    app.shows(&[("m1", Shows::TakenBack)]);
    assert_eq!(app.why("m1"), Why::TakenBack);
    app.comes_into_the_field("m1");
}

#[test]
fn a_clock_that_was_set_back_ends_the_asking() {
    let mut app = App::at_studio();
    app.has_in_line("m1");
    let request = app.wants_back("m1");
    app.loses_the_answer(&request);
    // Nobody knows how much of the 47 hours is over.
    app.starts_again(-DAY);
    assert_eq!(app.message("m1").taking_back, None);
    assert_eq!(app.is_here("studio"), []);
    app.shows(&[("m1", Shows::TakenBack)]);
    assert_eq!(app.why("m1"), Why::TakenBack);
}

#[test]
fn a_wish_that_cannot_be_stored_is_none() {
    let mut app = App::at_studio();
    app.has_in_line("m1");
    app.disk_fails = true;
    let answer = app.wants(Event::Edit("m1".as_id()));
    assert_eq!(answer, Answer::NotStored);
    app.goes_on_waiting("m1");
    app.disk_fails = false;
    app.waits(MINUTE);
    // The next one isn't held up by it.
    let request = app.wants_back("m1");
    app.answers(&request, &gone("m1"));
    app.comes_into_the_field("m1");
}

#[test]
fn the_answer_waits_until_the_storage_has_the_end() {
    let mut app = App::at_studio();
    app.has_in_line("m1");
    let request = app.wants_back("m1");
    app.disk_fails = true;
    assert_eq!(app.answers(&request, &gone("m1")), []);
    app.disk_fails = false;
    assert_eq!(app.waits(5 * SECOND), edited("m1", done("m1")));
}

/// While the storage is busy, the message goes its way, and the person hears only what is true when they hear it.
#[test]
fn a_late_answer_says_how_it_is_by_then() {
    for (shows, answer) in [
        (Shows::Arrived, Answer::HasArrived),
        (Shows::TakenBack, Answer::Gone),
    ] {
        let mut app = App::at_studio();
        app.has_in_line("m1");
        let request = app.wants_back("m1");
        app.disk_fails = true;
        assert_eq!(app.answers(&request, &stays("m1", "unavailable")), []);
        app.disk_fails = false;
        let mut actions = app.shows(&[("m1", shows)]);
        actions.extend(app.waits(5 * SECOND));
        assert_eq!(actions, edited("m1", answer));
        assert!(!app.is_there("m1"));
    }
}

#[test]
fn a_wish_goes_along_when_the_waiting_message_moves() {
    let mut app = App::at_studio();
    app.has_in_line("m1");
    let old = app.wants_back("m1");
    app.is_here("laptop");
    let request = sent(&app.is_shown_by(laptop(), &[("m1", queued())]));
    assert_eq!(request.computer.as_str(), "laptop");
    // What the old computer still says about it doesn't count any more.
    assert_eq!(app.answers(&old, &stays("m1", "unavailable")), []);
    app.answers(&request, &gone("m1"));
    app.comes_into_the_field("m1");
}

#[test]
fn a_computer_that_is_unpaired_is_not_asked_any_more() {
    let mut app = App::at_studio();
    app.has_in_line("m1");
    let request = app.wants_back("m1");
    app.loses_the_answer(&request);
    let studio = chat_outbox::ComputerId::new("studio");
    let actions = app.does(Event::Computer(studio, Standing::NotPaired));
    assert_eq!(actions, edited("m1", Answer::NotTakenBack));
    assert!(app.is_there("m1"));
}

#[test]
fn others_go_on_while_one_is_being_taken_back() {
    let mut app = App::at_studio();
    app.has_in_line("m1");
    app.wants_back("m1");
    let request = app.sends("m2");
    app.answers(&request, OK);
    assert_eq!(app.state("m2"), State::Taken { awaits: None });
}

/// A message in doubt goes again, and meanwhile somebody has deleted it on another device.
#[test]
fn a_repeat_of_what_was_deleted_elsewhere_ends_without_a_word() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.loses_the_answer(&request);
    let request = sent(&app.waits(5 * SECOND));
    let late = sample("04-its-send-comes-late").to_string();
    assert_eq!(app.answers(&request, &late), []);
    assert!(!app.is_there("m1"));
    // The next one isn't held up by it.
    app.sends("m2");
}

/// The call has run, so nobody may say that the message surely goes on waiting. The list knows it.
#[test]
fn an_answer_that_is_too_long_counts_as_a_lost_one() {
    for outcome in [Outcome::LeftOut, refused("fed_body_too_large", "")] {
        let mut app = App::at_studio();
        app.has_in_line("m1");
        let request = app.wants_back("m1");
        assert_eq!(app.does(Event::Ended(request.number, outcome)), []);
        app.waits(4 * SECOND);
        assert_eq!(app.message("m1").taking_back, Some(TakingBack::Edit));
        let actions = app.shows(&[("m1", Shows::TakenBack)]);
        assert_eq!(actions, edited("m1", done("m1")));
        assert_eq!(app.why("m1"), Why::TakenBack);
    }
}

/// Its files are on the phone until its words are in the field, and then they belong to the field.
#[test]
fn the_files_stay_as_long_as_the_words() {
    use chat_outbox::{FileId, FileOrder, FilesSay, Part};
    let mut app = App::at_studio();
    let mut letter = app.letter("m1", crate::support::to_mila());
    letter.files = vec![FileId::new("photo")];
    app.does(Event::Send(letter));
    let actions = app.does(Event::Files {
        id: "m1".as_id(),
        to: studio(),
        says: FilesSay::Ready(vec![Part::Attachment {
            id: "up_1".to_owned(),
            name: "photo.jpg".to_owned(),
            mime: "image/jpeg".to_owned(),
        }]),
    });
    let request = actions.iter().find_map(|action| match action {
        Action::Send(request) => Some(request.clone()),
        _ => None,
    });
    app.answers(&request.expect("it leaves"), OK);
    app.shows(&[("m1", queued())]);
    app.gives_back(studio(), true);
    let request = app.wants_back("m1");
    let actions = app.answers(&request, &gone("m1"));
    assert_eq!(actions, edited("m1", done("m1")), "nothing frees its files");
    assert_eq!(app.message("m1").files, [FileId::new("photo")]);
    let actions = app.does(Event::Edit("m1".as_id()));
    let free = Action::Files(FileOrder::Free {
        id: "m1".as_id(),
        may_be_used: true,
    });
    assert!(actions.contains(&free), "{actions:?}");
}
