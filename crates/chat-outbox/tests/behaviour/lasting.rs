//! Refusals that last until somebody does something, those that end with another model, and messages that are listed as undelivered.
//!
//! The fixtures show Chat Views' current answers and entries. Cases not covered by the recordings are written by hand.

use chat_outbox::{
    Action, Command, Event, FilesSay, FonsoId, ForNow, NotBack, PausedBy, Place, Request, Shows,
    State, WaitsFor, Why,
};

use crate::support::{
    App, AsId, DAY, HOUR, MINUTE, OK, SECOND, busy, done, id_in, refused, replied, sent, studio,
};

impl App {
    fn runner_refuses(&mut self, request: &Request, detail: &str) {
        assert_eq!(self.refuses(request, "runner_refused", detail), []);
    }

    fn opens(&mut self) -> Vec<Action> {
        self.does(Event::Opened)
    }

    /// Mila's chat says what she answers with now.
    fn answers_with(&mut self, model: &str) -> Vec<Action> {
        self.does(Event::AnswersWith {
            fonso: FonsoId::new("mila"),
            model: model.to_owned(),
        })
    }

    /// The runner refuses each try like this, for a day. Says what the message waits for in the end, if it still does.
    fn is_refused_for_a_day(&mut self, detail: &str) -> Option<WaitsFor> {
        let request = self.sends("m1");
        self.runner_refuses(&request, detail);
        let start = self.now.steady;
        while self.now.steady - start < DAY {
            let actions = self.waits(MINUTE);
            if !actions.is_empty() {
                self.runner_refuses(&sent(&actions), detail);
            }
        }
        match self.state("m1") {
            State::Waiting { what, .. } => Some(what),
            _ => None,
        }
    }
}

fn lasts(by: ForNow) -> WaitsFor {
    WaitsFor::Refusal {
        by,
        next: None,
        until: None,
    }
}

const LOCKED: &str = r#"{"class":"transient","cause":"key_unavailable","retryAfterMs":300000}"#;

#[test]
fn a_message_waits_for_a_locked_vault_without_an_end_at_the_pace_that_is_named() {
    for detail in [
        LOCKED,
        r#"{"class":"transient","runnerCode":"key_unavailable"}"#,
    ] {
        let waits = App::at_studio().is_refused_for_a_day(detail);
        assert_eq!(waits, Some(lasts(ForNow::VaultNotOpen)), "{detail}");
    }
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.runner_refuses(&request, LOCKED);
    assert_eq!(app.waits(5 * MINUTE - 1), []);
    assert!(app.offers("m1").try_now, "that time holds nobody back");
    let request = sent(&app.waits(1));
    app.runner_refuses(&request, LOCKED);

    // It's still a message like any other, and none of those waits for longer than a week.
    app.is_away("studio");
    app.waits(7 * DAY);
    assert_eq!(app.why("m1"), Why::TooLong);
}

#[test]
fn what_lasts_is_tried_at_once_whenever_it_may_be_over() {
    let mut app = App::at_studio();
    let mut request = app.sends("m1");
    let refuse = |app: &mut App, request: &Request| {
        app.runner_refuses(request, LOCKED);
        assert_eq!(app.waits(7 * SECOND), []);
    };
    for _ in 0..2 {
        refuse(&mut app, &request);
        request = sent(&app.opens());
        refuse(&mut app, &request);
        request = sent(&app.is_here("studio"));
        refuse(&mut app, &request);
        let actions = app.does(Event::TryNow("m1".as_id()));
        assert_eq!(actions[0], replied("m1", Command::TryNow, done("m1")));
        request = sent(&actions[1..]);
    }
    refuse(&mut app, &request);
    app.starts_again(SECOND);
    app.mila(Place::At(studio()));
    let request = sent(&app.is_here("studio"));

    // Another refusal keeps its pause, and its ten minutes begin only now.
    let refused = app.now.real;
    app.runner_refuses(&request, &busy("later_code", 0));
    assert_eq!(app.opens(), []);
    assert_eq!(app.is_here("studio"), []);
    app.waits(7 * SECOND);
    let what = WaitsFor::Refusal {
        by: ForNow::Busy,
        next: None,
        until: Some(refused + 10 * MINUTE),
    };
    assert_eq!(app.waits_for("m1"), what);
}

/// Chat Views says what the chat waits for as `cause`. The words of the other apps have it as `reason`, as in an answer to a question
/// for the chat.
#[test]
fn a_message_waits_for_a_chat_that_comes_back_from_the_backup() {
    let restored = |raw: &str| {
        let reply: serde_json::Value = serde_json::from_str(raw).unwrap();
        reply["detail"].to_string()
    };
    let meadow = || Some("/home/mara/meadow".to_owned());
    for (raw, reason, path) in [
        (
            include_str!("../../fixtures/chat-list-restoring-v1/send-needs-folder.json"),
            NotBack::NeedsFolder,
            meadow(),
        ),
        (
            include_str!("../../fixtures/chat-list-restoring-v1/send-still-used.json"),
            NotBack::StillUsed,
            None,
        ),
        (
            include_str!("../../fixtures/chat-list-restoring-v1/send-failing.json"),
            NotBack::Failing,
            None,
        ),
        (
            include_str!("../../fixtures/chat-list-restoring-v1/send-restoring.json"),
            NotBack::Underway,
            None,
        ),
        (
            include_str!("../../fixtures/chat-list-restoring-v1/send-no-reason.json"),
            NotBack::Underway,
            None,
        ),
    ] {
        let waits = App::at_studio().is_refused_for_a_day(&restored(raw));
        assert_eq!(
            waits,
            Some(lasts(ForNow::Restoring { reason, path })),
            "{raw}"
        );
    }
    // Alternate spelling and a future cause have no recording.
    let cases = [
        (
            r#""reason":"needs_folder","path":"/home/mara/meadow""#,
            NotBack::NeedsFolder,
            meadow(),
        ),
        (r#""cause":"a_later_one""#, NotBack::Underway, None),
    ];
    for (more, reason, path) in cases {
        let detail = format!(r#"{{"class":"transient","runnerCode":"session_restoring",{more}}}"#);
        let waits = App::at_studio().is_refused_for_a_day(&detail);
        let by = ForNow::Restoring { reason, path };
        assert_eq!(waits, Some(lasts(by)), "{more}");
    }
    // A question for the chat is refused like this, and one about a file can be, too.
    let mut app = App::at_studio();
    let request = app.sends("m1");
    let read: serde_json::Value = serde_json::from_str(include_str!(
        "../../fixtures/chat-list-restoring-v1/read-still-used.json"
    ))
    .unwrap();
    app.refuses(
        &request,
        read["code"].as_str().unwrap(),
        &read["detail"].to_string(),
    );
    app.waits(7 * SECOND);
    let (reason, path) = (NotBack::StillUsed, None);
    let by = ForNow::Restoring { reason, path };
    assert_eq!(app.waits_for("m1"), lasts(by));
}

#[test]
fn a_chat_that_does_not_come_back_by_itself_stops_the_message() {
    let not_restored = |reason| Why::NotRestored { reason, path: None };
    let cases = [
        (
            r#"{"class":"final","runnerCode":"session_restoring","cause":"needs_owner"}"#,
            not_restored(NotBack::NeedsOwner),
            true,
        ),
        (
            r#"{"class":"transient","runnerCode":"session_restoring","reason":"needs_owner"}"#,
            not_restored(NotBack::NeedsOwner),
            true,
        ),
        (
            r#"{"class":"final","runnerCode":"session_restoring","cause":"failing"}"#,
            not_restored(NotBack::Failing),
            true,
        ),
        (
            r#"{"class":"final","runnerCode":"session_not_backed_up"}"#,
            Why::NotBackedUp,
            false,
        ),
    ];
    for (detail, why, can_go_again) in cases {
        let mut app = App::at_studio();
        let request = app.sends("m1");
        app.runner_refuses(&request, detail);
        assert_eq!(app.waits(HOUR), [], "{detail}");
        assert_eq!(app.why("m1"), why, "{detail}");
        let offers = app.offers("m1");
        assert!(offers.edit && offers.delete, "{detail}: {offers:?}");
        assert_eq!(offers.send_again, can_go_again, "{detail}");
        app.starts_again(MINUTE);
        assert_eq!(app.why("m1"), why, "{detail}");
    }
}

#[test]
fn a_paused_reply_is_waited_for_as_long_as_its_cause_needs() {
    let other = |word: &str| PausedBy::Other(Some(word.to_owned()));
    let detail = |cause: &str| {
        format!(r#"{{"class":"transient","runnerCode":"run_paused","cause":"{cause}"}}"#)
    };
    for (cause, by, has_an_end) in [
        ("auth_required", PausedBy::SignIn, false),
        ("account_limit", PausedBy::AccountLimit, false),
        ("spend_limit", PausedBy::SpendLimit, false),
        ("spend_check", PausedBy::SpendCheck, false),
        ("tool_held", PausedBy::HeldTool, false),
        ("restart", PausedBy::Restart, true),
        ("a_later_one", other("a_later_one"), true),
    ] {
        let mut app = App::at_studio();
        let waits = app.is_refused_for_a_day(&detail(cause));
        let by = ForNow::ReplyPaused(by);
        if has_an_end {
            assert_eq!(app.why("m1"), Why::Refused { by, until: None });
        } else {
            assert_eq!(waits, Some(lasts(by)));
        }
    }
    // A paused reply keeps its own model, so another one of the Fonso changes nothing.
    let mut app = App::at_studio();
    app.answers_with("luna");
    let request = app.sends("m1");
    app.runner_refuses(&request, &detail("account_limit"));
    assert_eq!(app.answers_with("sol"), []);
}

#[test]
fn another_model_ends_the_time_that_was_named_for_the_old_one() {
    for code in [
        "account_limit_exhausted",
        "account_selection_refused",
        "concurrency_full",
    ] {
        let mut app = App::at_studio();
        app.answers_with("luna");
        let request = app.sends("m1");
        app.runner_refuses(&request, &busy(code, 3 * HOUR));
        app.waits(MINUTE);
        assert_eq!(app.answers_with("luna"), [], "it's the same one");
        let request = sent(&app.answers_with("sol"));

        // If it's refused again, the new time counts, and nothing is left of the old one.
        let refused = app.now.real;
        app.runner_refuses(&request, &busy(code, 2 * MINUTE));
        app.waits(MINUTE);
        let WaitsFor::Refusal { next, until, .. } = app.waits_for("m1") else {
            panic!("{code}");
        };
        assert_eq!(next, Some(refused + 2 * MINUTE));
        assert_eq!(until, Some(refused + 12 * MINUTE));
        let request = sent(&app.waits(MINUTE));
        app.answers(&request, OK);
        assert_eq!(app.answers_with("luna"), []);
    }
    // Something else that names a time isn't about a model.
    let mut app = App::at_studio();
    app.answers_with("luna");
    let request = app.sends("m1");
    app.runner_refuses(&request, &busy("later_code", 3 * HOUR));
    assert_eq!(app.answers_with("sol"), []);
}

/// Nobody hears of the change while the chat is closed, and the app can have ended meanwhile.
#[test]
fn a_model_that_was_changed_unseen_counts_as_soon_as_the_chat_says_it() {
    let mut app = App::at_studio();
    app.answers_with("luna");
    let request = app.sends("m1");
    app.runner_refuses(&request, &busy("account_limit_exhausted", 3 * HOUR));
    app.starts_again(HOUR);
    app.mila(Place::At(studio()));
    assert_eq!(app.is_here("studio"), []);
    sent(&app.answers_with("sol"));

    // When nobody knew the model at first, the first one that is said is taken for that.
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.runner_refuses(&request, &busy("account_limit_exhausted", 3 * HOUR));
    assert_eq!(app.answers_with("luna"), []);
    sent(&app.answers_with("sol"));
}

/// How messages end that Chat Views had kept for a while.
#[test]
fn a_message_that_its_chat_lists_as_undelivered_says_why() {
    for (raw, why) in [
        (
            include_str!("../../fixtures/chat-list-kept-ends-v2/nobody-there.json"),
            Why::NotDelivered(Some("runner_unavailable".into())),
        ),
        (
            include_str!("../../fixtures/chat-list-kept-ends-v2/moving.json"),
            Why::WasMoving,
        ),
        (
            include_str!("../../fixtures/chat-list-kept-ends-v2/folder-gone.json"),
            Why::NoFolder {
                path: Some("/home/mara/meadow".into()),
            },
        ),
    ] {
        let mut app = App::at_studio();
        app.has_taken("m1");
        app.shows(&[("m1", recorded_entry(raw))]);
        assert_eq!(app.why("m1"), why);
        let again = sent(&app.wants_again("m1", "n1")[1..]);
        assert_eq!(id_in(&again), "n1".as_id());
    }
    // Older lists could end a message for a cause that now keeps it. There are no samples of those ends.
    let refused = |by| Why::Refused { by, until: None };
    let (needs_owner, needs_folder) = (NotBack::NeedsOwner, NotBack::NeedsFolder);
    let cases = [
        (
            r#"{"reason":"runner_refused","runnerCode":"run_paused","cause":"spend_limit"}"#,
            refused(ForNow::ReplyPaused(PausedBy::SpendLimit)),
            true,
        ),
        (
            r#"{"reason":"runner_refused","runnerCode":"session_unavailable","cause":"key_unavailable"}"#,
            refused(ForNow::VaultNotOpen),
            true,
        ),
        (
            r#"{"reason":"runner_refused","runnerCode":"session_restoring","cause":"needs_folder"}"#,
            refused(ForNow::Restoring {
                reason: needs_folder,
                path: None,
            }),
            true,
        ),
        (
            r#"{"reason":"runner_refused","runnerCode":"session_restoring","cause":"needs_owner"}"#,
            Why::NotRestored {
                reason: needs_owner,
                path: None,
            },
            true,
        ),
        (
            r#"{"reason":"runner_refused","runnerCode":"session_not_backed_up"}"#,
            Why::NotBackedUp,
            false,
        ),
    ];
    for (entry, why, can_go_again) in cases {
        let mut app = App::at_studio();
        app.has_taken("m1");
        let entry: serde_json::Value = serde_json::from_str(entry).expect("JSON");
        let shows = Shows::read("refused", entry.as_object().expect("an entry"));
        app.shows(&[("m1", shows)]);
        assert_eq!(app.why("m1"), why, "{entry}");
        assert_eq!(app.offers("m1").send_again, can_go_again, "{entry}");
        if can_go_again {
            // The computer keeps the end under the old id.
            let again = sent(&app.wants_again("m1", "n1")[1..]);
            assert_eq!(id_in(&again), "n1".as_id());
        }
    }
}

fn recorded_entry(raw: &str) -> Shows {
    let reply: serde_json::Value = serde_json::from_str(raw).unwrap();
    let entry = &reply["entries"][0];
    Shows::read(
        entry["state"].as_str().unwrap(),
        entry["content"].as_object().unwrap(),
    )
}

#[test]
fn recorded_holds_keep_no_countdown_and_leave_when_the_chat_takes_the_message() {
    use chat_outbox::WithoutEnd::{Asleep, Refusal};
    for (raw, what) in [
        (
            include_str!("../../fixtures/chat-list-asleep-v1/asleep.json"),
            Asleep,
        ),
        (
            include_str!("../../fixtures/chat-list-asleep-v1/an-hour-later.json"),
            Asleep,
        ),
        (
            include_str!("../../fixtures/chat-list-holds-v1/from-the-backup.json"),
            Refusal(ForNow::Restoring {
                reason: NotBack::NeedsFolder,
                path: Some("/home/mara/meadow".into()),
            }),
        ),
        (
            include_str!("../../fixtures/chat-list-holds-v1/paused-for-a-sign-in.json"),
            Refusal(ForNow::ReplyPaused(PausedBy::SignIn)),
        ),
        (
            include_str!("../../fixtures/chat-list-holds-v1/paused-at-a-limit.json"),
            Refusal(ForNow::ReplyPaused(PausedBy::AccountLimit)),
        ),
        (
            include_str!("../../fixtures/chat-list-holds-v1/locked-vault.json"),
            Refusal(ForNow::VaultNotOpen),
        ),
    ] {
        let mut app = App::at_studio();
        app.has_taken("m1");
        app.does(chat_outbox::Event::ChatTakesBack {
            chat: studio(),
            is_offered: true,
        });
        app.shows(&[("m1", recorded_entry(raw))]);
        let chat_outbox::State::Taken {
            awaits: Some(awaits),
        } = app.state("m1")
        else {
            panic!("{raw}")
        };
        assert_eq!(awaits.without_end, Some(what));
        assert_eq!((awaits.deadline, awaits.next), (None, None));
        let offers = app.offers("m1");
        assert!(offers.edit && offers.delete, "{raw}: {offers:?}");
        app.shows(&[(
            "m1",
            recorded_entry(include_str!(
                "../../fixtures/chat-list-asleep-v1/awake.json"
            )),
        )]);
        assert_eq!(app.state("m1"), chat_outbox::State::Taken { awaits: None });
    }
}

/// A later cause is not a known hold, even if the wait's main reason is already known.
#[test]
fn a_wait_the_phone_does_not_know_keeps_the_times_the_computer_names() {
    let mut app = App::at_studio();
    app.has_taken("m1");
    let raw = serde_json::json!({"awaits": {"party":"runner", "reason":"session_restoring",
        "cause":"future_cause", "deadlineMs":10000, "nextMs":5000}});
    app.shows(&[("m1", Shows::read("waiting", raw.as_object().unwrap()))]);
    let chat_outbox::State::Taken {
        awaits: Some(awaits),
    } = app.state("m1")
    else {
        panic!("a wait");
    };
    assert_eq!(awaits.without_end, None);
    assert_eq!((awaits.deadline, awaits.next), (Some(10000), Some(5000)));
}

/// Whoever brings the files hands the computer's word on.
#[test]
fn a_file_for_a_folder_that_is_gone_stops_the_message_like_a_send() {
    let mut app = App::at_studio();
    let mut letter = app.letter("m1", crate::support::to_mila());
    letter.files = vec![chat_outbox::FileId::new("f1")];
    app.does(Event::Send(letter));
    let detail = r#"{"cause":"project_folder_missing","path":"/home/ada/orchard"}"#;
    app.does(Event::Files {
        id: "m1".as_id(),
        to: studio(),
        says: FilesSay::Refused {
            operation: "upload.begin",
            outcome: refused("destination_unsafe", detail),
        },
    });
    let path = Some("/home/ada/orchard".to_owned());
    assert_eq!(app.why("m1"), Why::NoFolder { path });
    assert!(app.offers("m1").send_again);
}

/// An undelivered message stays on its chat's list until somebody takes it back, and only the old id says that this one has gone again.
#[test]
fn the_id_of_a_listed_message_stays_for_longer_than_two_days() {
    for is_deleted in [true, false] {
        let mut app = App::at_studio();
        app.has_taken("m1");
        let shows = Shows::Refused(chat_outbox::Unsent::default());
        app.shows(&[("m1", shows)]);
        if is_deleted {
            app.does(Event::Delete("m1".as_id()));
        } else {
            app.wants_again("m1", "n1");
        }
        app.starts_again(59 * DAY);
        assert!(app.outbox.settled_ids().contains(&"m1".as_id()));
        app.waits(DAY + HOUR);
        assert_eq!(app.outbox.settled_ids(), []);
    }
}
