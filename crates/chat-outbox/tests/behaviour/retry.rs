//! The manual guarded replacement, from storage through receipt and watch reconciliation.

use chat_outbox::{
    Action, Address, Answer, Change, Command, ComputerId, ENQUEUE, Event, FileId, FileOrder,
    FilesSay, FonsoId, NotRun, Offers, Outcome, Part, Place, RETRY_UNSENT, Record, Request,
    RetryModel, Shows, Standing, State, Unsent, Why, Write,
};
use serde_json::{Value, json};

use crate::support::{
    App, AsId, DAY, MINUTE, OK, SECOND, at, busy, done, laptop, replied, sent, studio, to_mila,
    words,
};

mod listed;

const DESKTOP_REPLY: &str = include_str!("../../fixtures/retry-unsent/08-desktop.json");
const FILE_REPLY: &str = include_str!("../../fixtures/retry-unsent/05-file-only.json");
const DUPLICATE_REPLY: &str = include_str!("../../fixtures/retry-unsent/07-lost-receipt.json");
const CLAIMED: &str = include_str!("../../fixtures/retry-unsent/06-claimed.json");
const STALE: &str = include_str!("../../fixtures/retry-unsent/04-stale.json");
const INVALID: &str = include_str!("../../fixtures/retry-unsent/03-invalid-model.json");
const INCOMPLETE: &str = include_str!("../../fixtures/retry-unsent/02-missing.json");

fn chat() -> Address {
    at("studio", "broca", "s")
}

fn connected() -> App {
    let mut app = App::at_studio();
    app.mila(Place::At(chat()));
    app
}

fn offer(model: Option<RetryModel>) -> Event {
    Event::RetryOffer {
        chat: chat(),
        model,
    }
}

fn selected() -> RetryModel {
    RetryModel {
        provider: "sample".into(),
        model: "green".into(),
        variant: Some("high".into()),
        service_tier: Some("fast".into()),
    }
}

fn green() -> RetryModel {
    RetryModel {
        variant: None,
        service_tier: None,
        ..selected()
    }
}

fn quota() -> Unsent {
    Unsent {
        reason: Some("error".into()),
        runner_code: Some("account_limit_exhausted".into()),
        ..Unsent::default()
    }
}

fn missing_model() -> Unsent {
    Unsent {
        reason: Some("start_refused".into()),
        runner_code: Some("model_unknown".into()),
        ..Unsent::default()
    }
}

fn shown(app: &mut App, id: &str, refusal: Unsent) {
    assert_eq!(
        app.is_shown_by(chat(), &[(id, Shows::Refused(refusal))]),
        []
    );
}

fn own(app: &mut App, id: &str, text: &str) {
    let mut letter = app.letter(id, to_mila());
    letter.text = text.into();
    let actions = app.does(Event::Send(letter));
    assert_eq!(app.answers(&sent(&actions[1..]), OK), []);
    shown(app, id, quota());
}

fn press(id: &str, new_id: &str) -> Event {
    Event::SendAgain {
        id: id.as_id(),
        new_id: new_id.as_id(),
    }
}

/// The person sends the entry of another device again.
fn listed(id: &str, new_id: &str, refusal: Unsent) -> Event {
    Event::RetryListed {
        to: to_mila(),
        chat: chat(),
        id: id.as_id(),
        new_id: new_id.as_id(),
        refusal,
    }
}

fn reply(id: &str, answer: Answer) -> Action {
    replied(id, Command::SendAgain, answer)
}

fn read_both(id: &str, new_id: &str) -> Action {
    Action::ReadRetry {
        chat: chat(),
        previous_id: id.as_id(),
        new_id: new_id.as_id(),
    }
}

fn fixture(body: &str) -> Value {
    serde_json::from_str(body).expect("wire recording")
}

fn params(request: &Request) -> Value {
    serde_json::from_str(&request.params).expect("request params")
}

/// Everything that a retry may say. An extra key makes the request another one.
fn only_ids(id: &str, new_id: &str) -> Value {
    json!({
        "harness": "broca",
        "session": "s",
        "previousClientMessageId": id,
        "clientMessageId": new_id,
    })
}

#[test]
fn a_manual_retry_identifies_the_messages_without_supplying_their_contents() {
    let expected = only_ids("first", "retry");
    for request in [
        include_str!("../../fixtures/retry-unsent/02-missing.request.json"),
        include_str!("../../fixtures/retry-unsent/05-file-only.request.json"),
        include_str!("../../fixtures/retry-unsent/07-lost-receipt.request.json"),
    ] {
        let recorded = fixture(request);
        assert_eq!(recorded["method"], RETRY_UNSENT);
        assert_eq!(recorded["params"], expected);
    }
    let automatic = fixture(include_str!(
        "../../fixtures/retry-unsent/08-desktop.request.json"
    ));
    let mut bound = only_ids("first", "replacement");
    bound["model"] = json!(selected());
    assert_eq!(automatic["params"], bound);
    let invalid = fixture(include_str!(
        "../../fixtures/retry-unsent/01-reordered.request.json"
    ));
    assert!(invalid["params"]["parts"].is_array());
    assert_eq!(
        fixture(include_str!(
            "../../fixtures/retry-unsent/01-reordered.json"
        ))["code"],
        "invalid_request"
    );
}

fn write(actions: &[Action]) -> Write {
    let Some(Action::Write(write)) = actions.first() else {
        panic!("expected write: {actions:?}");
    };
    assert!(
        !actions
            .iter()
            .any(|action| matches!(action, Action::Send(_) | Action::Reply { .. }))
    );
    write.clone()
}

fn persist(app: &mut App, write: Write) -> Vec<Action> {
    let number = write.number;
    app.puts(write);
    app.handles(Event::Stored(number))
}

fn wire_refusal(body: &str) -> Outcome {
    Outcome::Refused {
        code: fixture(body)["code"].as_str().expect("code").into(),
        detail: None,
    }
}

#[test]
fn guarded_retry_keeps_the_predecessors_pool_date_until_replacement() {
    let mut app = connected();
    let mut letter = app.letter("first", to_mila());
    letter.text = "hello".into();
    let actions = app.does(Event::Send(letter));
    assert_eq!(app.answers(&sent(&actions[1..]), OK), []);
    let reset = app.now.real + MINUTE;
    let end = app.now.real;
    shown(
        &mut app,
        "first",
        Unsent {
            account_reset_at_ms: Some(reset),
            ended_at: Some(end),
            retry_after: Some(2 * MINUTE),
            ..quota()
        },
    );
    assert_eq!(app.state("first").account_reset_at_ms(), Some(reset));
    app.does(offer(Some(selected())));
    assert_eq!(app.waits(2 * MINUTE - 1), []);
    assert_eq!(
        app.does(press("first", "replacement")),
        [reply("first", Answer::NotNow)]
    );
    assert_eq!(app.waits(1), []);
    let journal = write(&app.handles(press("first", "replacement")));
    assert_eq!(app.state("first").account_reset_at_ms(), Some(reset));
    app.puts(journal);
    assert_eq!(app.starts_again(SECOND), []);
    assert_eq!(app.state("first").account_reset_at_ms(), Some(reset));
    assert_eq!(app.is_here("studio"), []);
    app.does(offer(Some(selected())));
    let request = sent(&app.mila(Place::At(chat())));
    assert_eq!(request.operation, RETRY_UNSENT);
    assert_eq!(app.state("first").account_reset_at_ms(), Some(reset));
    app.answers(&request, DESKTOP_REPLY);
    assert!(!app.is_there("first"));
    assert_eq!(app.state("replacement").account_reset_at_ms(), None);
}

#[test]
fn own_retry_sends_only_ids_and_moves_only_after_the_receipt_write() {
    let mut app = connected();
    own(&mut app, "first", "hello");
    assert_eq!(app.does(offer(Some(selected()))), []);
    let first = write(&app.handles(press("first", "replacement")));
    assert!(matches!(&first.changes[..], [Change::Keep { id, record }]
        if *id == "first".as_id() && std::str::from_utf8(record.bytes()).expect("UTF-8").contains("retrying")));
    assert_eq!(app.offers("first"), Offers::default());
    let dispatchable = write(&persist(&mut app, first));
    assert!(
        matches!(&dispatchable.changes[..], [Change::Keep { id, .. }] if *id == "first".as_id())
    );
    let request = sent(&persist(&mut app, dispatchable));
    assert_eq!(request.operation, RETRY_UNSENT);
    assert_eq!(params(&request), only_ids("first", "replacement"));
    assert!(app.outbox.may_dispatch_retry(&request, app.now));
    assert!(app.outbox.is_unsure(&"first".as_id()));
    assert_eq!(app.outbox.settled_ids(), []);
    assert!(!app.outbox.is_settled(&"first".as_id()));
    let end = write(&app.handles(Event::Ended(
        request.number,
        Outcome::Answered(DESKTOP_REPLY.into()),
    )));
    assert_eq!(app.message("first").text.as_ref(), "hello");
    assert!(!app.is_there("replacement"));
    assert!(
        matches!(&end.changes[..], [Change::Keep { id, .. }, Change::Begin { id: new, from: Some(from), .. }]
        if *id == "first".as_id() && *from == *id && *new == "replacement".as_id())
    );
    assert_eq!(
        app.is_shown_by(
            chat(),
            &[("first", Shows::TakenBack), ("replacement", Shows::Arrived)]
        ),
        []
    );
    let actions = persist(&mut app, end);
    assert!(actions.starts_with(&[
        reply("first", done("replacement")),
        read_both("first", "replacement")
    ]));
    assert!(!app.is_there("first"));
    assert_eq!(app.state("replacement"), State::Taken { awaits: None });
    assert_eq!(app.outbox.settled_ids(), []);
    assert!(app.starts_again(SECOND).is_empty());
    assert_eq!(app.outbox.settled_ids(), []);
    assert!(!app.outbox.is_settled(&"first".as_id()));
}

#[test]
fn a_listed_model_refusal_requires_a_fresh_offer_even_after_restart() {
    let mut app = connected();
    app.has_taken("first");
    shown(&mut app, "first", missing_model());
    for restart in [false, true] {
        if restart {
            assert_eq!(app.starts_again(SECOND), []);
            app.mila(Place::At(chat()));
            app.is_here("studio");
        }
        assert!(!app.offers("first").send_again);
        assert_eq!(
            app.does(press("first", "replacement")),
            [reply("first", Answer::NotNow)]
        );
        assert_eq!(app.message("first").text.as_ref(), words("first"));
        assert!(app.outbox.settled_ids().is_empty());
    }
    app.does(offer(Some(selected())));
    assert!(app.offers("first").send_again);
    let request = sent(&app.does(press("first", "replacement")));
    assert_eq!(request.operation, RETRY_UNSENT);
    assert_eq!(params(&request), only_ids("first", "replacement"));
    assert_eq!(
        app.outbox.retry_pairs().collect::<Vec<_>>(),
        [(&chat(), &"first".as_id(), &"replacement".as_id())]
    );
    assert!(app.outbox.may_dispatch_retry(&request, app.now));
}

#[test]
fn only_the_exact_chats_list_can_authorize_retry_of_a_receipted_model_refusal() {
    let mut app = connected();
    let request = app.sends("first");
    app.answers(
        &request,
        r#"{"ok":false,"terminal":true,"code":"model_unknown"}"#,
    );
    assert_eq!(app.starts_again(SECOND), []);
    app.mila(Place::At(chat()));
    app.is_here("studio");
    app.does(offer(Some(selected())));
    assert_eq!(
        app.is_shown_by(studio(), &[("first", Shows::Refused(missing_model()))]),
        []
    );
    assert!(!app.offers("first").send_again);
    assert_eq!(
        app.does(press("first", "replacement")),
        [reply("first", Answer::NotNow)]
    );
    shown(&mut app, "first", missing_model());
    assert!(app.offers("first").send_again);
    let request = sent(&app.does(press("first", "replacement")));
    assert_eq!(request.operation, RETRY_UNSENT);
    assert_eq!(params(&request), only_ids("first", "replacement"));
}

#[test]
fn only_a_listed_unsent_state_can_keep_a_new_retry_offered() {
    for contrary in [
        Shows::NeverSeen,
        Shows::Unknown,
        Shows::Refused(Unsent::default()),
        Shows::Refused(Unsent {
            reason: Some("error".into()),
            runner_code: Some("send_id_reuse".into()),
            ..Unsent::default()
        }),
        Shows::Refused(Unsent {
            reason: Some("host_refused".into()),
            ..Unsent::default()
        }),
        Shows::Refused(Unsent {
            runner_code: Some("pre_user_unavailable".into()),
            ..Unsent::default()
        }),
        Shows::read(
            "refused",
            json!({"reason":"start_refused","runnerCode":"model_unknown"})
                .as_object()
                .unwrap(),
        ),
        Shows::read(
            "refused",
            json!({"state":"unknown","reason":"start_refused","runnerCode":"model_unknown"})
                .as_object()
                .unwrap(),
        ),
    ] {
        let mut app = connected();
        app.has_taken("first");
        app.does(offer(Some(selected())));
        shown(&mut app, "first", missing_model());
        assert!(app.offers("first").send_again);
        assert_eq!(app.is_shown_by(chat(), &[("first", contrary)]), []);
        shown(&mut app, "first", missing_model());
        assert!(!app.offers("first").send_again);
        assert_eq!(
            app.does(press("first", "replacement")),
            [reply("first", Answer::NotNow)]
        );
        assert!(app.outbox.settled_ids().is_empty());
    }
}

#[test]
fn a_press_cannot_use_listed_proof_that_failed_to_write() {
    let mut app = connected();
    app.has_taken("first");
    app.does(offer(Some(selected())));
    app.disk_fails = true;
    shown(&mut app, "first", missing_model());
    assert!(!app.offers("first").send_again);
    assert_eq!(
        app.does(press("first", "replacement")),
        [reply("first", Answer::NotNow)]
    );
    assert!(app.is_there("first"));
    assert!(app.outbox.settled_ids().is_empty());
    app.disk_fails = false;
    assert_eq!(app.waits(5 * SECOND), []);
    assert!(app.offers("first").send_again);
    let request = sent(&app.does(press("first", "replacement")));
    assert_eq!(request.operation, RETRY_UNSENT);
    assert_eq!(params(&request), only_ids("first", "replacement"));
}

#[test]
fn failed_edit_does_not_restore_revoked_retry_proof() {
    let mut app = connected();
    app.has_taken("first");
    shown(&mut app, "first", missing_model());
    app.does(offer(Some(selected())));
    let edit = write(&app.handles(Event::Edit("first".as_id())));
    assert_eq!(app.is_shown_by(chat(), &[("first", Shows::NeverSeen)]), []);
    assert_eq!(
        app.does(Event::NotStored(edit.number)),
        [replied("first", Command::Edit, Answer::NotStored)]
    );
    assert_eq!(app.waits(5 * SECOND), []);
    assert!(app.field.is_none());
    assert!(app.outbox.settled_ids().is_empty());
    assert!(!app.offers("first").send_again);
    assert_eq!(
        app.does(press("first", "replacement")),
        [reply("first", Answer::NotNow)]
    );
}

#[test]
fn explicit_unknown_blocks_dispatch_even_during_the_dispatchable_write() {
    for already_queued in [false, true] {
        let mut app = connected();
        app.has_taken("first");
        shown(&mut app, "first", missing_model());
        app.does(offer(Some(selected())));
        let journal = write(&app.handles(press("first", "replacement")));
        let ready = write(&persist(&mut app, journal));
        let request = already_queued.then(|| sent(&persist(&mut app, ready.clone())));
        assert_eq!(app.is_shown_by(chat(), &[("first", Shows::Unknown)]), []);
        shown(&mut app, "first", missing_model());
        let actions = if let Some(request) = request {
            assert!(!app.outbox.may_dispatch_retry(&request, app.now));
            app.does(Event::Ended(
                request.number,
                Outcome::DidNotRun(NotRun::NotOffered),
            ))
        } else {
            let number = ready.number;
            app.puts(ready);
            app.does(Event::Stored(number))
        };
        assert_eq!(actions, [reply("first", Answer::NotNow)]);
        assert!(app.outbox.settled_ids().is_empty());
        assert_eq!(app.message("first").text.as_ref(), words("first"));
        assert!(!app.offers("first").send_again);
    }
}

#[test]
fn explicit_delete_still_settles_the_original_without_trying_to_send() {
    let mut app = connected();
    app.has_taken("first");
    shown(&mut app, "first", missing_model());
    app.does(offer(Some(selected())));
    let delete = write(&app.handles(Event::Delete("first".as_id())));
    assert!(app.outbox.settled_ids().is_empty());
    assert_eq!(
        persist(&mut app, delete),
        [
            replied("first", Command::Delete, done("first")),
            Action::Changed("first".as_id())
        ]
    );
    assert_eq!(app.outbox.settled_ids(), ["first".as_id()]);
}

fn files(app: &mut App, parts: Vec<Part>) -> Vec<Action> {
    app.does(Event::Files {
        id: "first".as_id(),
        to: chat(),
        says: FilesSay::Ready(parts),
    })
}

fn attachment(id: &str) -> Part {
    Part::Attachment {
        id: id.into(),
        name: String::new(),
        mime: "image/png".into(),
    }
}

/// A message with two files that the chat has refused.
fn files_with_refusal(app: &mut App, text: &str, refusal: Unsent) -> Vec<FileId> {
    let ids = vec![FileId::new("b"), FileId::new("a")];
    let mut letter = app.letter("first", to_mila());
    letter.text = text.into();
    letter.files.clone_from(&ids);
    assert!(matches!(
        &app.does(Event::Send(letter))[..],
        [Action::Reply { .. }, Action::Files(FileOrder::Bring { .. })]
    ));
    let request = sent(&files(app, vec![attachment("old-1"), attachment("old-2")]));
    app.answers(&request, OK);
    shown(app, "first", refusal);
    ids
}

fn refused_with_files(app: &mut App, text: &str) -> Vec<FileId> {
    files_with_refusal(app, text, quota())
}

fn renamed(id: &str, new_id: &str) -> Action {
    Action::Files(FileOrder::Renamed {
        old: id.as_id(),
        new: new_id.as_id(),
    })
}

#[test]
fn file_only_and_mixed_retries_send_only_ids_and_never_ask_for_an_upload() {
    for text in ["", "look at these"] {
        let mut app = connected();
        let refusal = if text.is_empty() {
            quota()
        } else {
            missing_model()
        };
        let ids = files_with_refusal(&mut app, text, refusal);
        app.does(offer(Some(green())));
        // `sent` fails on any other action, so no file is ordered on the way.
        let request = sent(&app.does(press("first", "retry")));
        assert_eq!(request.operation, RETRY_UNSENT);
        assert_eq!(params(&request), only_ids("first", "retry"));
        assert_eq!(app.message("first").files, ids);
        // Whatever comes from an earlier order is no part of a retry.
        assert_eq!(
            files(&mut app, vec![attachment("new-1"), attachment("new-2")]),
            []
        );
        assert_eq!(
            app.answers(&request, FILE_REPLY),
            [
                reply("first", done("retry")),
                read_both("first", "retry"),
                renamed("first", "retry"),
            ]
        );
        assert!(!app.is_there("first"));
        assert_eq!(app.message("retry").files, ids);
        assert_eq!(app.message("retry").text.as_ref(), text);
    }
}

#[test]
fn an_accepted_retry_keeps_its_files_here_but_retires_the_uploads_of_the_refused_try() {
    let mut app = connected();
    let ids = refused_with_files(&mut app, "look at these");
    app.does(offer(Some(green())));
    let request = sent(&app.does(press("first", "retry")));
    app.answers(&request, FILE_REPLY);
    app.starts_again(SECOND);
    assert_eq!(app.message("retry").files, ids);
    let files = &stored(&app, "retry")["message"]["files"];
    assert_eq!(files["spent"], json!(["old-1", "old-2"]));
    assert_eq!(files["given"], json!([]));
    app.is_here("studio");
    app.mila(Place::At(chat()));
    let withdrawn = Unsent {
        reason: Some("error".into()),
        runner_code: Some("catalog_withdrawn".into()),
        ..Unsent::default()
    };
    shown(&mut app, "retry", withdrawn);
    app.does(offer(Some(green())));
    let request = sent(&app.does(press("retry", "third")));
    assert_eq!(request.operation, RETRY_UNSENT);
    assert_eq!(params(&request), only_ids("retry", "third"));
}

#[test]
fn a_file_retry_that_is_stored_but_cannot_leave_yet_resumes_after_a_restart() {
    let mut app = connected();
    let ids = refused_with_files(&mut app, "");
    app.does(offer(Some(green())));
    let journal = write(&app.handles(press("first", "retry")));
    // The app ends after the press is saved, but before the storage says that a request may leave.
    app.puts(journal);
    assert_eq!(app.starts_again(SECOND), []);
    assert!(!app.outbox.is_unsure(&"first".as_id()));
    assert!(app.outbox.fonsos().contains(&FonsoId::new("mila")));
    assert_eq!(app.is_here("studio"), []);
    assert_eq!(app.does(offer(Some(green()))), []);
    let request = sent(&app.mila(Place::At(chat())));
    assert_eq!(params(&request), only_ids("first", "retry"));
    assert_eq!(
        app.answers(&request, FILE_REPLY),
        [read_both("first", "retry"), renamed("first", "retry")]
    );
    assert_eq!(app.message("retry").files, ids);
    assert_eq!(app.message("retry").text.as_ref(), "");
}

/// The offer counts only while the Fonso is still in the chat that refused the message, so the app has to say where it is. Once the
/// words are back with the person, nobody has to look.
#[test]
fn a_refused_message_asks_where_its_fonso_is_after_a_restart_and_can_go_again() {
    let mut app = connected();
    own(&mut app, "first", "look at this");
    app.starts_again(SECOND);
    assert!(app.outbox.fonsos().contains(&FonsoId::new("mila")));
    assert!(
        app.outbox.left_to_send().is_none(),
        "nothing goes by itself"
    );
    app.is_here("studio");
    app.does(offer(Some(green())));
    assert!(!app.offers("first").send_again);
    app.mila(Place::At(chat()));
    assert!(app.offers("first").send_again);
    let request = sent(&app.does(press("first", "retry")));
    assert_eq!(params(&request), only_ids("first", "retry"));

    let mut app = connected();
    own(&mut app, "first", "look at this");
    app.does(Event::Delete("first".as_id()));
    app.starts_again(SECOND);
    assert!(app.outbox.fonsos().is_empty());
}

#[test]
fn a_changed_selection_after_a_restart_restores_a_retry_that_could_not_leave_yet() {
    let mut app = connected();
    let ids = refused_with_files(&mut app, "");
    app.does(offer(Some(green())));
    let journal = write(&app.handles(press("first", "retry")));
    app.puts(journal);
    app.starts_again(SECOND);
    app.is_here("studio");
    app.mila(Place::At(chat()));
    assert_eq!(app.does(offer(Some(selected()))), []);
    assert_eq!(app.message("first").files, ids);
    assert!(app.offers("first").send_again);
    assert_eq!(app.outbox.settled_ids(), []);
    let request = sent(&app.does(press("first", "another")));
    assert_eq!(params(&request), only_ids("first", "another"));
}

#[test]
fn an_incomplete_original_is_restored_with_its_files_and_without_withdrawal() {
    for text in ["", "look at these"] {
        let mut app = connected();
        let ids = refused_with_files(&mut app, text);
        let before = app.state("first");
        app.does(offer(Some(green())));
        let request = sent(&app.does(press("first", "retry")));
        // Only the answer to the press: no withdrawal, no upload, and no words without their files.
        assert_eq!(
            app.does(Event::Ended(request.number, wire_refusal(INCOMPLETE))),
            [reply("first", Answer::RetryIncomplete)]
        );
        assert_eq!(app.state("first"), before);
        assert_eq!(app.message("first").files, ids);
        assert_eq!(app.message("first").text.as_ref(), text);
        assert_eq!(app.outbox.settled_ids(), []);
        assert!(!app.outbox.is_unsure(&"first".as_id()));
        assert!(!app.is_there("retry"));
        assert_eq!(app.waits(DAY), []);
        assert_eq!(app.starts_again(SECOND), []);
        assert_eq!(app.message("first").files, ids);
    }
}

#[test]
fn a_lost_file_retry_receipt_survives_a_downgrade_and_readback_repeats_identical_bytes() {
    let mut app = connected();
    let ids = refused_with_files(&mut app, "");
    app.does(offer(Some(green())));
    let request = sent(&app.does(press("first", "retry")));
    assert!(app.outbox.may_dispatch_retry(&request, app.now));
    assert_eq!(app.loses_the_answer(&request), []);
    assert_eq!(app.starts_again(50 * DAY), []);
    assert!(app.outbox.is_unsure(&"first".as_id()));
    assert_eq!(app.is_here("studio"), []);
    assert_eq!(app.mila(Place::At(chat())), []);
    assert_eq!(app.does(offer(None)), []);
    assert_eq!(
        app.is_shown_by(
            chat(),
            &[("first", Shows::NeverSeen), ("retry", Shows::Arrived)]
        ),
        []
    );
    assert_eq!(app.message("first").files, ids);
    assert_eq!(app.outbox.settled_ids(), []);
    let mut other = green();
    other.model = "changed-after-send".into();
    let readback = sent(&app.does(offer(Some(other))));
    assert_eq!(readback.params, request.params);
    assert_eq!(params(&readback), only_ids("first", "retry"));
    assert!(app.outbox.may_dispatch_retry(&readback, app.now));
    assert_eq!(
        app.does(Event::Ended(readback.number, wire_refusal(INCOMPLETE))),
        []
    );
    assert!(app.outbox.is_unsure(&"first".as_id()));
    let again = sent(&app.waits(5 * SECOND));
    assert_eq!(again.params, request.params);
    assert_eq!(
        app.answers(&again, DUPLICATE_REPLY),
        [read_both("first", "retry"), renamed("first", "retry")]
    );
    assert_eq!(app.state("retry"), State::Taken { awaits: None });
    assert_eq!(app.message("retry").files, ids);
    assert_eq!(app.answers(&again, DUPLICATE_REPLY), []);
    assert_eq!(app.waits(30 * SECOND), []);
}

/// What the storage has of a message, without the byte for the version.
fn stored(app: &App, id: &str) -> Value {
    serde_json::from_slice(&app.disk[&id.as_id()].bytes()[1..]).expect("a record")
}

fn put_stored(app: &mut App, id: &str, record: &Value) {
    let mut bytes = vec![1];
    bytes.extend(record.to_string().bytes());
    app.disk.insert(id.as_id(), Record::new(bytes));
}

#[test]
fn an_unproved_prepared_retry_on_disk_cannot_send_or_authorize_cleanup() {
    let mut app = connected();
    own(&mut app, "first", "hello");
    app.does(offer(Some(selected())));
    let journal = write(&app.handles(press("first", "replacement")));
    app.puts(journal);
    let mut record = stored(&app, "first");
    record["message"]["step"]["retrying"]["original"]
        .as_object_mut()
        .expect("a stopped message")
        .remove("listed_retry");
    put_stored(&mut app, "first", &record);
    assert_eq!(app.starts_again(SECOND), []);
    app.mila(Place::At(chat()));
    app.is_here("studio");
    assert_eq!(app.does(offer(Some(selected()))), []);
    assert_eq!(
        app.does(press("first", "replacement")),
        [reply("first", Answer::NotNow)]
    );
    assert!(!app.outbox.is_settled(&"first".as_id()));
    // Only the explicit Edit below authorizes cleanup, not the failed retry.
    assert_eq!(app.wants(Event::Edit("first".as_id())), done("first"));
    assert_eq!(app.field.as_deref(), Some("hello"));
    assert!(app.outbox.is_settled(&"first".as_id()));
    assert_eq!(app.starts_again(SECOND), []);
    assert!(app.outbox.is_settled(&"first".as_id()));
}

#[test]
fn the_storage_tells_a_retry_that_cannot_leave_yet_from_one_that_may_have_left() {
    let mut app = connected();
    own(&mut app, "first", "hello");
    app.does(offer(Some(selected())));
    let journal = write(&app.handles(press("first", "replacement")));
    let ready = write(&persist(&mut app, journal));
    let retry = stored(&app, "first")["message"]["step"]["retrying"].clone();
    assert_eq!(retry["dispatch"], "not_yet");
    assert_eq!(retry["new_id"], "replacement");
    persist(&mut app, ready);
    let mut later = stored(&app, "first")["message"]["step"]["retrying"].clone();
    assert_eq!(later["dispatch"], "may_have_left");
    later["dispatch"] = "not_yet".into();
    assert_eq!(later, retry);
}

#[test]
fn a_pending_retry_that_kept_its_request_is_unreadable_and_never_leaves() {
    let old_request = json!({"harness":"broca", "session":"s", "previousClientMessageId":"first",
        "clientMessageId":"replacement", "model":{"provider":"sample", "model":"green"}, "text":"hello"})
    .to_string();
    // The earlier format before its request was made, then with it, and then a request put into a record of today.
    for (params, dispatch) in [
        (None, None),
        (Some(&old_request), None),
        (Some(&old_request), Some("may_have_left")),
    ] {
        let mut app = connected();
        own(&mut app, "first", "hello");
        app.does(offer(Some(selected())));
        app.does(press("first", "replacement"));
        let mut record = stored(&app, "first");
        let retry = record["message"]["step"]["retrying"]
            .as_object_mut()
            .expect("a retry");
        retry.remove("dispatch");
        if let Some(params) = params {
            retry.insert("params".into(), params.as_str().into());
        }
        if let Some(dispatch) = dispatch {
            retry.insert("dispatch".into(), dispatch.into());
        }
        put_stored(&mut app, "first", &record);
        let kept = app.disk.clone();
        assert_eq!(
            app.starts_again(SECOND),
            [Action::Unreadable("first".as_id())]
        );
        assert_eq!(app.is_here("studio"), []);
        assert_eq!(app.mila(Place::At(chat())), []);
        assert_eq!(app.does(offer(Some(selected()))), []);
        assert_eq!(app.waits(DAY), []);
        // It holds somebody's words, so it stays until they delete it.
        assert_eq!(app.disk, kept);
    }
}

#[test]
fn a_later_refusal_cannot_disprove_an_earlier_acceptance() {
    for refusal in [STALE, CLAIMED, INVALID, INCOMPLETE] {
        let mut app = connected();
        own(&mut app, "first", "hello");
        app.does(offer(Some(selected())));
        let request = sent(&app.does(press("first", "replacement")));
        app.loses_the_answer(&request);
        let repeat = sent(&app.waits(5 * SECOND));
        assert_eq!(repeat.params, request.params);
        assert!(
            app.does(Event::Ended(repeat.number, wire_refusal(refusal)))
                .is_empty()
        );
        assert!(app.outbox.settled_ids().is_empty());
        assert_eq!(app.message("first").text.as_ref(), "hello");
        assert_eq!(sent(&app.waits(10 * SECOND)).params, request.params);
    }
}

#[test]
fn rejection_restores_words_but_lost_claim_does_not_authorize_another_post_or_withdrawal() {
    for (response, answer) in [
        (CLAIMED, Answer::NotTakenBack),
        (STALE, Answer::NotTakenBack),
        (INVALID, Answer::NotNow),
        (INCOMPLETE, Answer::RetryIncomplete),
        (r#"{"code":"invalid_client_message_id"}"#, Answer::NotNow),
        (r#"{"code":"invalid_send_id"}"#, Answer::NotNow),
        (r#"{"code":"operator_carrier_required"}"#, Answer::NotNow),
        (r#"{"code":"carrier_op_not_permitted"}"#, Answer::NotNow),
        (r#"{"code":"enqueue_not_authorized"}"#, Answer::NotNow),
        (r#"{"code":"unsupported"}"#, Answer::NotNow),
        (r#"{"code":"client_message_id_conflict"}"#, Answer::NotNow),
    ] {
        let mut app = connected();
        own(&mut app, "first", "hello");
        app.does(offer(Some(selected())));
        let request = sent(&app.does(press("first", "replacement")));
        let mut expected = vec![reply("first", answer.clone())];
        if answer == Answer::NotTakenBack {
            expected.push(read_both("first", "replacement"));
        }
        assert_eq!(
            app.does(Event::Ended(request.number, wire_refusal(response))),
            expected
        );
        assert!(!app.disk.contains_key(&"replacement".as_id()));
        assert_eq!(app.message("first").text.as_ref(), "hello");
        assert_eq!(app.outbox.settled_ids(), []);
        if answer == Answer::NotTakenBack {
            app.starts_again(SECOND);
            app.is_here("studio");
            app.mila(Place::At(chat()));
            app.does(offer(Some(selected())));
            assert_eq!(
                app.is_shown_by(
                    chat(),
                    &[
                        ("first", Shows::TakenBack),
                        ("replacement", Shows::NeverSeen)
                    ]
                ),
                []
            );
            shown(&mut app, "first", quota());
            assert_eq!(
                app.does(press("first", "another")),
                [reply("first", Answer::NotNow)]
            );
            assert_eq!(app.wants(Event::Edit("first".as_id())), done("first"));
            assert_eq!(app.field.as_deref(), Some("hello"));
            assert_eq!(app.outbox.settled_ids(), []);
        }
    }
}

#[test]
fn stale_watch_and_new_here_cancel_an_unissued_request_without_withdrawal() {
    let mut app = connected();
    own(&mut app, "first", "hello");
    app.does(offer(Some(selected())));
    let initial = write(&app.handles(press("first", "replacement")));
    let ready = write(&persist(&mut app, initial));
    assert_eq!(app.does(offer(None)), []);
    let rollback = write(&persist(&mut app, ready));
    assert!(matches!(&rollback.changes[..], [Change::Keep { id, .. }] if *id == "first".as_id()));
    let actions = persist(&mut app, rollback);
    assert!(actions.contains(&reply("first", Answer::NotNow)));
    assert!(
        !actions
            .iter()
            .any(|action| matches!(action, Action::Send(_)))
    );
    assert_eq!(
        app.does(press("first", "replacement")),
        [reply("first", Answer::NotNow)]
    );
    app.does(offer(Some(selected())));
    let queued = sent(&app.does(press("first", "replacement")));
    assert!(app.outbox.may_dispatch_retry(&queued, app.now));
    assert_eq!(app.is_here("studio"), []);
    assert!(!app.outbox.may_dispatch_retry(&queued, app.now));
    let mut different = selected();
    different.model = "other".into();
    assert_eq!(app.does(offer(Some(different))), []);
    assert!(!app.outbox.may_dispatch_retry(&queued, app.now));
    assert_eq!(
        app.did_not_run(&queued, NotRun::NotOffered),
        [reply("first", Answer::NotNow)]
    );
    assert_eq!(app.message("first").text.as_ref(), "hello");
}

#[test]
fn the_retry_button_follows_the_live_offer_and_place_without_other_events() {
    let mut app = connected();
    own(&mut app, "first", "hello");
    let changed = [Action::Changed("first".as_id())];
    let at = |chat| Event::Fonso(FonsoId::new("mila"), Place::At(chat));

    assert!(!app.offers("first").send_again);
    assert!(app.offers("first").edit);
    assert_eq!(
        app.handles(Event::RetryOffer {
            chat: studio(),
            model: Some(selected())
        }),
        []
    );
    assert!(!app.offers("first").send_again);
    assert_eq!(app.handles(offer(Some(selected()))), changed);
    assert!(app.offers("first").send_again);
    assert_eq!(app.handles(at(chat())), []);
    assert!(app.offers("first").send_again);

    assert_eq!(app.handles(offer(None)), changed);
    assert!(!app.offers("first").send_again);
    assert_eq!(app.handles(offer(Some(selected()))), changed);
    assert_eq!(
        app.handles(Event::Computer(
            chat().computer,
            chat_outbox::Standing::Here
        )),
        changed
    );
    assert!(!app.offers("first").send_again);

    assert_eq!(app.handles(offer(Some(selected()))), changed);
    assert_eq!(app.handles(at(studio())), changed);
    assert!(!app.offers("first").send_again);
    assert_eq!(app.handles(at(chat())), []);
    assert!(!app.offers("first").send_again);
    assert_eq!(app.handles(offer(Some(selected()))), changed);
    assert!(app.offers("first").send_again);
}

#[test]
fn losing_the_offer_before_the_request_may_leave_keeps_both_files() {
    let mut app = connected();
    let ids = files_with_refusal(&mut app, "", missing_model());
    app.does(offer(Some(green())));
    let journal = write(&app.handles(press("first", "retry")));
    assert_eq!(app.does(offer(None)), []);
    let rollback = write(&persist(&mut app, journal));
    let actions = persist(&mut app, rollback);
    assert!(actions.contains(&reply("first", Answer::NotNow)));
    assert!(
        !actions
            .iter()
            .any(|action| matches!(action, Action::Send(_) | Action::Files(_)))
    );
    assert_eq!(app.message("first").files, ids);
    assert_eq!(app.outbox.settled_ids(), []);
}

#[test]
fn failed_first_write_preserves_own_words_and_keeps_nothing_of_another_devices_message() {
    for another in [false, true] {
        let mut app = connected();
        let event = if another {
            listed("first", "replacement", quota())
        } else {
            own(&mut app, "first", &words("first"));
            press("first", "replacement")
        };
        app.field = Some("still the draft".into());
        app.does(offer(Some(selected())));
        let before = app.disk.clone();
        app.disk_fails = true;
        assert_eq!(app.does(event), [reply("first", Answer::NotStored)]);
        assert_eq!(app.disk, before);
        assert_eq!(app.field.as_deref(), Some("still the draft"));
        assert_eq!(app.is_there("first"), !another);
    }
}

/// The person hears at once whether the second press works. Without that, it would wait for the next try of the storage.
#[test]
fn a_press_after_a_failed_write_is_stored_at_once() {
    let mut app = connected();
    own(&mut app, "first", &words("first"));
    app.does(offer(Some(selected())));
    app.disk_fails = true;
    let failed = app.does(press("first", "replacement"));
    assert_eq!(failed, [reply("first", Answer::NotStored)]);
    app.disk_fails = false;
    let actions = app.does(press("first", "another"));
    assert!(
        actions
            .iter()
            .any(|action| matches!(action, Action::Send(_))),
        "{actions:?}"
    );
}

#[test]
fn crash_before_storing_the_receipt_neither_answers_the_press_nor_releases_the_chat() {
    let mut app = connected();
    own(&mut app, "first", "hello");
    app.does(offer(Some(selected())));
    let request = sent(&app.does(press("first", "replacement")));
    app.has_waiting("behind");
    assert_eq!(
        app.does(Event::Send(app.letter("replacement", to_mila()))),
        [replied("replacement", Command::Send, Answer::IdInUse)]
    );
    let receipt_write = write(&app.handles(Event::Ended(
        request.number,
        Outcome::Answered(DESKTOP_REPLY.into()),
    )));
    assert_eq!(
        app.handles(Event::NotStored(receipt_write.number))
            .into_iter()
            .filter(|action| !matches!(action, Action::Changed(_)))
            .collect::<Vec<_>>(),
        []
    );
    assert_eq!(app.outbox.settled_ids(), []);
    assert_eq!(app.starts_again(SECOND), []);
    assert_eq!(app.mila(Place::At(chat())), []);
    assert_eq!(app.is_here("studio"), []);
    let again = sent(&app.does(offer(Some(selected()))));
    assert_eq!(again.params, request.params);
    let actions = app.answers(
        &again,
        r#"{"clientMessageId":"replacement","duplicate":true,"ok":true}"#,
    );
    assert!(actions.contains(&read_both("first", "replacement")));
    let requests: Vec<_> = actions
        .iter()
        .filter_map(|action| match action {
            Action::Send(request) => Some(request),
            _ => None,
        })
        .collect();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].operation, ENQUEUE);
    assert_eq!(params(requests[0])["clientMessageId"], "behind");
    assert!(
        !actions
            .iter()
            .any(|action| matches!(action, Action::Reply { .. }))
    );
}

#[test]
fn same_clock_presses_cannot_overtake_a_request_or_change_its_selection() {
    let mut app = connected();
    own(&mut app, "older", "one");
    own(&mut app, "first", "hello");
    app.does(offer(Some(selected())));
    let later_row = sent(&app.does(press("first", "replacement")));
    assert_eq!(app.does(press("older", "older-new")), []);
    assert_eq!(app.does(press("first", "replacement")), []);
    assert_eq!(
        app.does(press("first", "another")),
        [reply("first", Answer::NotNow)]
    );
    for malformed in [
        r#"{"ok":true,"held":true,"clientMessageId":"replacement"}"#,
        r#"{"ok":true,"duplicate":false,"clientMessageId":"replacement"}"#,
        r#"{"ok":false,"duplicate":true,"clientMessageId":"replacement"}"#,
        r#"{"ok":true,"duplicate":true,"clientMessageId":"other"}"#,
        "not JSON",
    ] {
        let requests = if app.outbox.may_dispatch_retry(&later_row, app.now) {
            vec![Action::Send(later_row.clone())]
        } else {
            app.waits(5 * SECOND)
        };
        let attempt = sent(&requests);
        assert_eq!(attempt.params, later_row.params);
        assert_eq!(app.answers(&attempt, malformed), []);
        assert!(app.is_there("first") && app.is_there("older"));
    }
    let attempt = sent(&app.waits(5 * SECOND));
    let actions = app.answers(&attempt, DESKTOP_REPLY);
    assert_eq!(
        &actions[..3],
        &[
            reply("first", done("replacement")),
            reply("first", done("replacement")),
            read_both("first", "replacement")
        ]
    );
    let other = sent(&actions[3..]);
    assert_eq!(params(&other)["previousClientMessageId"], "older");
    assert_eq!(params(&other)["clientMessageId"], "older-new");
}

#[test]
fn only_routing_refused_proves_an_account_selection_failed_before_the_turn() {
    for reason in ["routing_refused", "error", "start_refused", "unknown"] {
        let mut app = connected();
        app.has_taken("local");
        let refused = Unsent {
            reason: Some(reason.into()),
            runner_code: Some("account_selection_refused".into()),
            ..Unsent::default()
        };
        shown(&mut app, "local", refused.clone());
        assert!(!app.offers("local").send_again);
        app.starts_again(SECOND);
        app.mila(Place::At(chat()));
        app.is_here("studio");
        app.does(offer(Some(selected())));
        assert_eq!(app.offers("local").send_again, reason == "routing_refused");
        if reason == "routing_refused" {
            let request = sent(&app.does(press("local", "replacement")));
            assert_eq!(request.operation, RETRY_UNSENT);
            assert_eq!(params(&request), only_ids("local", "replacement"));
        } else {
            assert_eq!(
                app.does(press("local", "replacement")),
                [reply("local", Answer::NotNow)]
            );
        }
        if reason != "routing_refused" {
            // The offer is there, so it's the refusal that forbids it.
            app.does(offer(Some(selected())));
            assert_eq!(
                app.does(listed("foreign", "new", refused)),
                [reply("foreign", Answer::NotNow)]
            );
        }
    }
}

#[test]
fn a_cached_account_receipt_neither_authorizes_a_send_nor_restarts_the_delay() {
    for code in ["account_limit_exhausted", "account_selection_refused"] {
        for reason in ["routing_refused", "error"] {
            let mut app = connected();
            let request = app.sends("first");
            let ended = app.now.real;
            app.passes(MINUTE);
            let result = serde_json::json!({"ok":false, "terminal":true, "code":"not_delivered",
                "reason":reason, "runnerCode":code, "retryAfterMs":120_000,
                "poolReset":{"accounts":3,"resetsAtMs":ended + 5 * MINUTE,"limitWindow":"seven_day"}});
            app.answers(&request, &result.to_string());
            app.does(offer(Some(selected())));
            assert!(!app.offers("first").send_again, "{result}");
            assert_eq!(
                app.does(press("first", "replacement")),
                [reply("first", Answer::NotNow)]
            );
            let entry = Unsent {
                reason: Some("routing_refused".into()),
                runner_code: Some(code.into()),
                retry_after: Some(2 * MINUTE),
                ended_at: Some(ended),
                ..Unsent::default()
            };
            shown(&mut app, "first", entry.clone());
            app.waits(MINUTE - 1);
            assert!(!app.offers("first").send_again);
            shown(&mut app, "first", entry);
            app.waits(1);
            assert!(app.offers("first").send_again);
            assert_eq!(
                sent(&app.does(press("first", "replacement"))).operation,
                RETRY_UNSENT
            );
        }
    }
}

#[test]
fn exact_chat_and_the_manually_named_deadline_are_required_but_local_waits_are_not_guarded() {
    let mut app = connected();
    app.has_taken("first");
    let delayed = Unsent {
        ended_at: Some(app.now.real),
        retry_after: Some(2 * MINUTE),
        ..quota()
    };
    shown(&mut app, "first", delayed.clone());
    assert_eq!(app.does(offer(Some(selected()))), []);
    assert_eq!(
        app.does(Event::AnswersWith {
            fonso: FonsoId::new("mila"),
            model: "different".into()
        }),
        []
    );
    app.passes(2 * MINUTE - 1);
    assert_eq!(
        app.does(press("first", "replacement")),
        [reply("first", Answer::NotNow)]
    );
    let event = listed("external", "external-new", delayed);
    assert_eq!(app.does(event.clone()), [reply("external", Answer::NotNow)]);
    app.passes(1);
    assert_eq!(sent(&app.does(event)).operation, RETRY_UNSENT);

    let mut app = connected();
    own(&mut app, "first", "hello");
    app.is_here("laptop");
    assert_eq!(
        app.does(Event::RetryOffer {
            chat: laptop(),
            model: Some(selected())
        }),
        []
    );
    assert_eq!(
        app.does(press("first", "replacement")),
        [reply("first", Answer::NotNow)]
    );
    app.does(offer(Some(selected())));
    app.mila(Place::At(studio()));
    assert_eq!(
        app.does(press("first", "replacement")),
        [reply("first", Answer::NotNow)]
    );

    let mut app = connected();
    let enqueue = app.sends("local");
    app.refuses(
        &enqueue,
        "runner_refused",
        &busy("account_limit_exhausted", 2 * MINUTE),
    );
    app.does(offer(Some(selected())));
    assert_eq!(
        app.does(Event::AnswersWith {
            fonso: FonsoId::new("mila"),
            model: "before".into()
        }),
        []
    );
    let stays_local = sent(&app.does(Event::AnswersWith {
        fonso: FonsoId::new("mila"),
        model: "after".into(),
    }));
    assert_eq!(stays_local.operation, ENQUEUE);
    assert_eq!(params(&stays_local)["clientMessageId"], "local");
}

#[test]
fn a_foreign_chat_cannot_supply_a_refusal_and_edit_does_not_use_the_guard() {
    let mut app = connected();
    app.has_taken("first");
    assert_eq!(
        app.is_shown_by(studio(), &[("first", Shows::Refused(quota()))]),
        []
    );
    assert_eq!(app.state("first"), State::Taken { awaits: None });
    app.does(offer(Some(selected())));
    shown(&mut app, "first", quota());
    assert_eq!(app.wants(Event::Edit("first".as_id())), done("first"));
    assert_eq!(app.field.as_deref(), Some(words("first").as_str()));
    assert!(app.outbox.is_settled(&"first".as_id()));
    let letter = app.letter("foreign", to_mila());
    let edit = sent(&app.does(Event::TakeOver {
        letter,
        chat: chat(),
    }));
    assert_eq!(edit.operation, "session.chat_take_back");
}

#[test]
fn timing_out_repeats_only_the_same_guard_and_a_delayed_answer_cannot_act_twice() {
    let mut app = connected();
    own(&mut app, "first", "hello");
    app.does(offer(Some(selected())));
    let original = sent(&app.does(press("first", "replacement")));
    assert_eq!(app.waits(5 * MINUTE), []);
    assert!(!app.outbox.may_dispatch_retry(&original, app.now));
    let readback = sent(&app.waits(5 * SECOND));
    assert_eq!(readback.params, original.params);
    assert_eq!(app.answers(&original, DESKTOP_REPLY), []);
    assert_eq!(
        app.answers(&readback, DESKTOP_REPLY),
        [
            reply("first", done("replacement")),
            read_both("first", "replacement")
        ]
    );
    assert_eq!(app.answers(&readback, DESKTOP_REPLY), []);
    assert_eq!(app.waits(MINUTE), []);
}

#[test]
fn dispatch_checks_the_current_deadline_without_an_outbox_event() {
    let mut app = connected();
    own(&mut app, "first", "hello");
    app.does(offer(Some(selected())));
    let request = sent(&app.does(press("first", "replacement")));
    let deadline = app.outbox.wake_at().expect("answer deadline");

    app.passes(deadline - app.now.steady - 1);
    assert!(app.outbox.may_dispatch_retry(&request, app.now));
    app.passes(1);
    assert!(!app.outbox.may_dispatch_retry(&request, app.now));
}

/// The answer got lost, and the person has left the chat, so its computer doesn't offer to look for the receipt.
#[test]
fn a_lost_answer_holds_the_chat_back_for_a_minute_only_and_the_person_can_delete_it() {
    let mut app = connected();
    own(&mut app, "first", "hello");
    app.does(offer(Some(selected())));
    let request = sent(&app.does(press("first", "replacement")));
    app.has_waiting("behind");
    assert_eq!(app.loses_the_answer(&request), []);
    assert_eq!(app.does(offer(None)), []);
    assert_eq!(app.waits(59 * SECOND), []);
    assert!(!app.offers("first").delete);

    let next = sent(&app.waits(2 * SECOND));
    assert_eq!(params(&next)["clientMessageId"], "behind");
    assert_eq!(app.why("first"), Why::MayHaveArrived);
    let offers = app.offers("first");
    assert!(offers.delete && !offers.edit && !offers.send_again);
    // Back in the chat, the receipt still settles it.
    let readback = sent(&app.does(offer(Some(selected()))));
    assert_eq!(readback.params, request.params);
    app.loses_the_answer(&readback);
    app.does(offer(None));
    app.waits(MINUTE);
    // The press is still waited for.
    assert_eq!(
        app.does(Event::Delete("first".as_id())),
        [
            reply("first", Answer::NotNow),
            replied("first", Command::Delete, done("first"))
        ]
    );
    assert!(!app.is_there("first"));
    assert!(!app.outbox.is_settled(&"first".as_id()));
}

/// Nothing has left yet when the app ends, and later nobody offers it any more.
#[test]
fn a_press_that_could_not_leave_in_time_gives_the_message_back_as_it_was() {
    for (away, is_over) in [(SECOND, false), (DAY, true)] {
        let mut app = connected();
        own(&mut app, "first", "hello");
        app.does(offer(Some(selected())));
        let journal = write(&app.handles(press("first", "replacement")));
        app.puts(journal);
        assert_eq!(app.starts_again(away), []);
        app.mila(Place::At(chat()));
        assert_eq!(app.is_here("studio"), []);
        let sent_now = app.writes_to_mila("behind");
        let waits = sent_now == [replied("behind", Command::Send, done("behind"))];
        assert_eq!(waits, !is_over, "{sent_now:?}");
        if !is_over {
            let next = sent(&app.waits(5 * MINUTE));
            assert_eq!(params(&next)["clientMessageId"], "behind");
        }
        let offers = app.offers("first");
        assert!(offers.edit && offers.delete, "{offers:?}");
    }
}

#[test]
fn a_retry_ends_with_the_pairing_and_says_what_is_known() {
    for may_have_left in [false, true] {
        let mut app = connected();
        own(&mut app, "first", "hello");
        app.does(offer(Some(selected())));
        if may_have_left {
            let request = sent(&app.does(press("first", "replacement")));
            app.loses_the_answer(&request);
        } else {
            let journal = write(&app.handles(press("first", "replacement")));
            app.puts(journal);
            app.starts_again(SECOND);
        }
        app.does(Event::Computer(
            ComputerId::new("studio"),
            Standing::NotPaired,
        ));
        let offers = app.offers("first");
        assert!(offers.delete);
        assert_eq!(offers.edit, !may_have_left);
        assert_eq!(app.why("first") == Why::MayHaveArrived, may_have_left);
    }
}
