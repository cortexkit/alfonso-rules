//! Every recorded answer that this crate can get: what it does to the message, and what the person can do then.
//!
//! The table has one line for each file. A second test compares it with the folder, so that a new sample without a line
//! is found.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use chat_outbox::{
    ChatShows, Event, ForNow, MessageId, Mode, ModelEnd, ModelList, NotBack, Offers, Outcome,
    PostState, Room, RoomShows, Shows, State, To, WaitingPosts, WaitsFor, Why,
};
use serde_json::{Value, json};

use crate::support::{
    App, AsId, MINUTE, OK, SECOND, at, guarded, id_in, room, sent, studio, to_a_post_of_the_room,
    to_mila, to_the_room, words,
};

/// What the page shows a few seconds after the answer.
#[derive(Clone, Debug, PartialEq)]
enum Then {
    /// The computer has it.
    Taken,
    /// The computer has it, and says that it waits there for this.
    TakenAwaits(&'static str),
    /// The chat has it.
    Arrived,
    /// It goes again by itself.
    Waits(On),
    /// It has stopped.
    Stops(Why, Again),
}

#[derive(Clone, Debug, PartialEq)]
enum On {
    Move,
    /// Until the time that was named, if one was.
    Refusal(ForNow, Option<i64>),
}

/// How "Send again" would go. "Edit" and "Delete" are offered in every case.
#[derive(Clone, Debug, PartialEq)]
enum Again {
    No,
    SameId,
    NewId,
    Guarded,
}

use Again::{Guarded, NewId, No, SameId};
use Then::{Arrived, Stops, Taken, TakenAwaits, Waits};

fn refusal(by: ForNow, named: Option<i64>) -> Then {
    Waits(On::Refusal(by, named))
}

fn not_delivered(reason: &str) -> Why {
    Why::NotDelivered(Some(reason.to_owned()))
}

fn refused(by: ForNow, until: Option<i64>) -> Why {
    Why::Refused { by, until }
}

fn no_program(harness: &str, is_broken: bool) -> Why {
    Why::NoProgram {
        harness: Some(harness.into()),
        is_broken,
    }
}

fn model_gone(end: ModelEnd, named: Option<(&str, &str)>) -> Why {
    let (provider, model) = named.unzip();
    Why::ModelGone {
        end,
        provider: provider.map(str::to_owned),
        model: model.map(str::to_owned),
    }
}

fn no_folder(path: Option<&str>) -> Why {
    Why::NoFolder {
        path: path.map(str::to_owned),
    }
}

/// The answers to a message or a post.
#[rustfmt::skip]
fn answers() -> Vec<(&'static str, Then)> {
    let model_list = |list| refusal(ForNow::ModelList(list), None);
    let restoring = |reason, path: Option<&str>| {
        let path = path.map(str::to_owned);
        // It waits without an end. The time that comes with it is only a pace, and nobody is told it.
        refusal(ForNow::Restoring { reason, path }, None)
    };
    vec![
        ("chat-list-folder-gone-v1/send-folder-gone.json", Stops(no_folder(Some("/tmp/project")), SameId)),
        ("chat-list-restoring-v1/send-failing.json", restoring(NotBack::Failing, None)),
        ("chat-list-restoring-v1/send-needs-folder.json", restoring(NotBack::NeedsFolder, Some("/home/mara/meadow"))),
        ("chat-list-restoring-v1/send-needs-owner.json", Stops(Why::NotRestored { reason: NotBack::NeedsOwner, path: None }, SameId)),
        ("chat-list-restoring-v1/send-no-reason.json", restoring(NotBack::Underway, None)),
        ("chat-list-restoring-v1/send-not-backed-up.json", Stops(Why::NotBackedUp, No)),
        ("chat-list-restoring-v1/send-restoring.json", restoring(NotBack::Underway, None)),
        ("chat-list-restoring-v1/send-still-used.json", restoring(NotBack::StillUsed, None)),
        ("chat-list-spending-placement-v1/direct.json", Stops(Why::SpendingPlacementChanged, NewId)),
        // It never arrives, but it has ended for good, too: somebody has deleted it on another device.
        ("phone-chat-take-back-v1/04-its-send-comes-late.json", Arrived),
        ("phone-message-idempotency-v1/attachment-conflict.json", Stops(Why::IdConflict, No)),
        ("phone-message-idempotency-v1/attachment-first-enqueue.json", Taken),
        ("phone-message-idempotency-v1/attachment-repeat.json", Taken),
        ("phone-message-idempotency-v1/conflict.json", Stops(Why::IdConflict, No)),
        ("phone-message-idempotency-v1/first-enqueue.json", Taken),
        ("phone-message-idempotency-v1/repeat.json", Taken),
        ("phone-reader-account-wait-v2/01-limit-retry-and-reset.json", refusal(ForNow::AccountLimit, Some(120))),
        ("phone-reader-account-wait-v2/02-limit-reset-only.json", refusal(ForNow::AccountLimit, Some(90))),
        ("phone-reader-account-wait-v2/03-selection-retry.json", refusal(ForNow::NoAccountNow, Some(30))),
        ("phone-reader-account-wait-v2/04-selection-final.json", Stops(Why::NoAccount, SameId)),
        ("phone-reader-account-wait-v2/08-unknown-routing-code-final.json", Stops(Why::NoAccount, SameId)),
        ("phone-reader-archived-v1/03-send-archived.json", Stops(Why::Archived, No)),
        ("phone-reader-capacity-wait-v1/05-send-refused.json", refusal(ForNow::AccountBusy, Some(30))),
        ("phone-reader-catalog-withdrawn-v1/01-send-refused-withdrawn.json", model_list(ModelList::Withdrawn)),
        ("phone-reader-catalog-withdrawn-v1/02-send-refused-unreadable.json", model_list(ModelList::Unchecked)),
        ("phone-reader-catalog-withdrawn-v1/03-send-refused-refresh-failed.json", model_list(ModelList::Unchecked)),
        ("phone-reader-harness-not-installed-v1/01-send-not-installed.json", Stops(no_program("claude-code", false), SameId)),
        ("phone-reader-harness-not-installed-v1/02-send-broken.json", Stops(no_program("claude-code", true), SameId)),
        ("phone-reader-harness-not-installed-v1/03-send-again-after-install.json", Taken),
        ("phone-reader-recovery-v3/01-finished-without-delivery.json", Stops(not_delivered("error"), No)),
        ("phone-reader-recovery-v3/03-prompt-description-unavailable.json", Taken),
        ("phone-reader-recovery-v3/07-send-without-key.json", Stops(Why::Invalid, No)),
        ("phone-reader-send-awaits-v2/01-send-restarting.json", Taken),
        ("phone-reader-send-awaits-v2/04-send-updating-thalamus.json", Taken),
        ("phone-reader-send-held-v1/01-send-held.json", Taken),
        ("phone-reader-send-held-v1/03-send-behind.json", Taken),
        ("phone-reader-send-held-v1/07-send-steer-held.json", Taken),
        ("phone-reader-send-host-refused-v1/01-send-refused.json", Stops(Why::HostRefused(None), No)),
        ("phone-reader-send-modes-v1/01-steer.json", Taken),
        ("phone-reader-send-modes-v1/02-steer-repeat.json", Taken),
        ("phone-reader-send-modes-v1/03-repeat-without-mode.json", Stops(Why::IdConflict, No)),
        ("phone-reader-send-modes-v1/04-queue.json", Taken),
        ("phone-reader-send-modes-v1/05-interrupt.json", Taken),
        ("phone-reader-send-modes-v1/06-worker-steer.json", Taken),
        ("phone-reader-send-modes-v1/07-worker-interrupt.json", Stops(Why::NotAllowed, No)),
        ("phone-reader-send-moved-v2/01-send-moving.json", Waits(On::Move)),
        ("phone-reader-send-moved-v2/02-send-moved-here.json", Waits(On::Move)),
        ("phone-reader-send-moved-v2/03-send-runner-moved.json", Waits(On::Move)),
        ("phone-reader-send-moved-v2/04-send-runner-moved-no-holder.json", Waits(On::Move)),
        ("phone-reader-send-not-delivered-v1/01-send-refused.json", Stops(not_delivered("handover_failed"), No)),
        ("phone-reader-send-released-v1/01-send-released.json", Stops(Why::Released { deleted_at: Some(1_795_394_242_735) }, No)),
        ("phone-reader-send-released-v1/02-send-released-no-time.json", Stops(Why::Released { deleted_at: None }, No)),
        ("phone-reader-send-runner-moving-v2/01-send-runner-moving.json", Waits(On::Move)),
        ("phone-reader-send-runner-moving-v2/02-send-runner-moving-host-started.json", Waits(On::Move)),
        ("phone-reader-send-runner-moving-v2/03-send-session-left.json", Waits(On::Move)),
        ("phone-uploads-prompt-v4/04-send.json", Taken),
        ("phone-uploads-prompt-v4/05-send-repeat.json", Taken),
        ("phone-uploads-prompt-v4/06-send-media_unsupported.json", Stops(Why::Files, No)),
        ("phone-uploads-prompt-v4/08-resend-with-path.json", Taken),
        ("phone-uploads-prompt-v4/09-send-media_too_large.json", Stops(Why::Files, No)),
        ("phone-uploads-prompt-v4/11-send-photo-alone.json", Taken),
        ("phone-uploads-prompt-v4/refusal-files_need_text-files-alone.json", Stops(Why::Files, No)),
        ("phone-uploads-prompt-v4/refusal-upload_expired.json", Stops(Why::Files, No)),
        ("phone-uploads-prompt-v4/refusal-upload_not_finished.json", Stops(Why::Files, No)),
        // The posts.
        ("desktop-operator-v1/refused-module-principal-rooms-post.json", Stops(Why::Unknown, No)),
        ("desktop-operator-v1/rooms-post-as-person-stored-name.json", Taken),
        ("desktop-operator-v1/rooms-post-as-person.json", Taken),
        ("desktop-operator-v1/rooms-post-shared-resend-committed.json", Taken),
        ("desktop-operator-v1/rooms-post-shared-sending.json", Taken),
        ("rooms-operator-v1/lifecycle/committed-post.json", Taken),
        ("rooms-operator-v1/lifecycle/post-probe-room-mix.json", Stops(Why::NotAllowed, No)),
        ("rooms-operator-v1/post-stored-name.json", Taken),
        ("rooms-operator-v1/post-urgent.json", Taken),
    ]
}

type Lines = Vec<(&'static str, Vec<(&'static str, Then)>)>;

/// The pages, watches and details that name messages of the person, and what they say about each of them if it was taken
/// before.
#[rustfmt::skip]
fn lists() -> Lines {
    // The moment at which the recorded messages with an account's reason have ended.
    const ENDED: i64 = 1_767_225_605_000;
    let account = |by, pause: i64| Stops(refused(by, Some(ENDED + pause * 1_000)), Guarded);
    let model_list = |list| Stops(refused(ForNow::ModelList(list), None), Guarded);
    let unsent = |reason| Stops(not_delivered(reason), Guarded);
    let unreadable = Some("attachment_unreadable".to_owned());
    vec![
        ("chat-list-queued-refusals-v1/model-unknown.json", vec![("q1", Stops(model_gone(ModelEnd::Unknown, None), Guarded))]),
        ("chat-list-queued-refusals-v1/off.json", vec![("q1", Stops(Why::ProgramSwitchedOff { harness: None }, Guarded))]),
        ("chat-list-queued-refusals-v1/provider-not-signed-in.json", vec![("q1", Stops(model_gone(ModelEnd::NotSignedIn, None), Guarded))]),
        ("chat-list-spending-placement-v1/queued.json", vec![("q1", Stops(Why::SpendingPlacementChanged, Guarded))]),
        ("phone-message-idempotency-v1/transcript-page.json", vec![("81da9e96-3e61-4e48-92d4-fbf1d7075710", Arrived)]),
        ("phone-reader-account-wait-v2/05-queued-limit.json", vec![("q1", account(ForNow::AccountLimit, 120))]),
        // A finished run can also produce this account-selection refusal. Its delay is known, but a second send isn't safe.
        ("phone-reader-account-wait-v2/06-queued-selection.json", vec![("q1", Stops(refused(ForNow::NoAccountNow, Some(ENDED + 30_000)), No))]),
        ("phone-reader-account-wait-v2/07-queued-final.json", vec![("q1", Stops(Why::NoAccount, Guarded))]),
        ("phone-reader-capacity-wait-v1/04-queued-unsent.json", vec![("q1", account(ForNow::AccountBusy, 60))]),
        ("phone-reader-catalog-withdrawn-v1/04-page-unsent-withdrawn.json", vec![("04-page-unsent-withdrawn", model_list(ModelList::Withdrawn))]),
        ("phone-reader-catalog-withdrawn-v1/05-page-unsent-refresh-failed.json", vec![("05-page-unsent-refresh-failed", model_list(ModelList::Unchecked))]),
        ("phone-reader-send-awaits-v2/02-page-restarting.json", vec![("c-first", TakenAwaits("runner_restart"))]),
        ("phone-reader-send-awaits-v2/03-page-started.json", vec![("c-first", Taken)]),
        ("phone-reader-send-awaits-v2/05-page-updating-thalamus.json", vec![("c-first", TakenAwaits("runner_restart"))]),
        ("phone-reader-send-held-v1/02-page-held.json", vec![("c-first", Taken)]),
        ("phone-reader-send-held-v1/04-page-two-held.json", vec![("c-first", Taken), ("c-second", Taken)]),
        ("phone-reader-send-held-v1/06-page-taken.json", vec![("c-first", Taken), ("c-second", Taken)]),
        ("phone-reader-send-held-v1/08-page-steer-held.json", vec![("c-first", Taken), ("c-second", Taken), ("c-steer", Taken)]),
        ("phone-reader-send-held-v1/09-page-given-up.json", vec![("c-first", Taken), ("c-second", Taken), ("c-steer", unsent("runner_unavailable"))]),
        ("phone-reader-send-host-refused-v1/02-newest-page.json", vec![("c-unsent", Stops(Why::HostRefused(unreadable), No))]),
        ("phone-reader-send-not-delivered-v1/02-newest-page.json", vec![("c-unsent", unsent("handover_failed"))]),
        // The rooms.
        ("desktop-operator-v1-33d0b7c7/rooms-posts-watch-pending.json", vec![("refused-post", Stops(not_delivered("rate_limited"), NewId))]),
        ("desktop-operator-v1/rooms-posts-watch-pending.json", vec![("refused-post", Stops(not_delivered("invalid_request"), NewId))]),
        ("rooms-operator-hub-v1/healthy-read.json", vec![("hub-state-post", Taken)]),
        ("rooms-operator-hub-v1/moving-read-watch.json", vec![("hub-state-post", TakenAwaits("moving"))]),
        ("rooms-operator-hub-v1/moving-read.json", vec![("hub-state-post", TakenAwaits("moving"))]),
        ("rooms-operator-hub-v1/not_set_up-read-watch.json", vec![("hub-state-post", TakenAwaits("not_set_up"))]),
        ("rooms-operator-hub-v1/not_set_up-read.json", vec![("hub-state-post", TakenAwaits("not_set_up"))]),
        ("rooms-operator-hub-v1/unknown-state-fixture.json", vec![("hub-state-post", TakenAwaits("fictional"))]),
        ("rooms-operator-hub-v1/unreachable-read-watch.json", vec![("hub-state-post", TakenAwaits("unreachable"))]),
        ("rooms-operator-hub-v1/unreachable-read.json", vec![("hub-state-post", TakenAwaits("unreachable"))]),
    ]
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn read(name: &str) -> Value {
    let text = std::fs::read_to_string(fixtures().join(name)).unwrap_or_else(|_| panic!("{name}"));
    serde_json::from_str(&text).unwrap_or_else(|_| panic!("{name} is JSON"))
}

/// What a recorded file is.
#[derive(Debug, PartialEq)]
enum Kind {
    /// An answer to a message, with the parameters of its request if they were recorded.
    Message(Option<Value>),
    /// An answer to a post.
    Post(Value),
    /// Something that names messages in a chat.
    Chat,
    /// Something that names posts in a room.
    Room,
    /// An answer that this crate never gets.
    Other,
}

/// The answer in a file, without what was recorded around it.
fn answer(file: &Value) -> &Value {
    let parts = ["reply", "refusal", "error", "notice"];
    parts.iter().find_map(|part| file.get(part)).unwrap_or(file)
}

fn inside(answer: &Value) -> &Value {
    answer.get("result").unwrap_or(answer)
}

fn kind(name: &str, file: &Value) -> Kind {
    let request = file.get("request").cloned().or_else(|| {
        // The notices of a watch share its request.
        let stem = name.trim_end_matches(".json");
        let stem = stem.split(".notice-").next().unwrap_or(stem);
        let name = format!("{stem}.request.json");
        fixtures().join(&name).exists().then(|| read(&name))
    });
    let method = [Some(file), request.as_ref()]
        .into_iter()
        .flatten()
        .find_map(|it| it.get("method").or(it.get("op"))?.as_str());
    let params = request.as_ref().map(|it| it.get("params").unwrap_or(it));
    let answer = answer(file);
    match method {
        Some("session.enqueue_user_message") => return Kind::Message(params.cloned()),
        Some("rooms.post") => return Kind::Post(params.expect("a request").clone()),
        Some("rooms.read_for_user" | "rooms.posts_watch") => {
            let posts = WaitingPosts::read(&answer.to_string());
            return if posts.entries.is_empty() {
                Kind::Other
            } else {
                Kind::Room
            };
        }
        Some("session.transcript_page" | "session.details") | None => {}
        Some(_) => return Kind::Other,
    }
    // Some files were recorded without the name of the operation, or without any request.
    if !shows(answer).is_empty() {
        return Kind::Chat;
    }
    let is_message = params.is_some_and(|params| params.get("text").is_some());
    let is_refusal = params.is_none() && answer.get("code").is_some();
    if is_message || is_refusal {
        return Kind::Message(params.cloned());
    }
    Kind::Other
}

/// What an answer shows of messages. These were recorded when the messages that wait still were a list of their own. Their
/// entries in the one list of a chat have the same members, and other words for how they stand. The later says more: a message
/// can stand in both lists.
fn shows(answer: &Value) -> Vec<(MessageId, Shows)> {
    if answer.get("kind").and_then(Value::as_str) == Some("person")
        && let (Some(id), Some(state), Some(content)) = (
            answer.get("id").and_then(Value::as_str),
            answer.get("state").and_then(Value::as_str),
            answer.get("content").and_then(Value::as_object),
        )
    {
        return vec![(id.as_id(), Shows::read(state, content))];
    }
    let list = |name| inside(answer).get(name).and_then(Value::as_array);
    let named = |one: &Value| Some(one.get("clientMessageId")?.as_str()?.as_id());
    let waiting = list("queuedSends").into_iter().flatten().filter_map(|one| {
        let state = match one.get("state")?.as_str()? {
            "queued" => "waiting",
            "unsent" => "refused",
            other => other,
        };
        Some((named(one)?, Shows::read(state, one.as_object()?)))
    });
    let messages = ["messages", "newTurns"].into_iter().filter_map(list);
    let arrived = messages.flatten().filter_map(named);
    let arrived = arrived.map(|id| (id, Shows::Arrived));
    waiting.chain(arrived).collect()
}

/// Every recorded answer in the folder.
fn files() -> BTreeMap<String, Kind> {
    fn walk(folder: &Path, files: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(folder).expect("the samples") {
            let path = entry.expect("the samples").path();
            if path.is_dir() {
                walk(&path, files);
            } else {
                files.push(path);
            }
        }
    }
    let mut paths = Vec::new();
    walk(&fixtures(), &mut paths);
    let name = |path: PathBuf| {
        let name = path.strip_prefix(fixtures()).expect("in the folder");
        name.to_string_lossy().replace('\\', "/")
    };
    paths
        .into_iter()
        .map(name)
        // What the computer asks its own runner, and the requests of the apps, are no answers.
        .filter(|name| name.ends_with(".json"))
        .filter(|name| !name.ends_with(".request.json") && !name.contains(".runner"))
        .map(|name| {
            let kind = kind(&name, &read(&name));
            (name, kind)
        })
        .collect()
}

fn outcome(answer: &Value) -> Outcome {
    match answer.get("code").and_then(Value::as_str) {
        Some(code) if answer.get("ok").is_none() => Outcome::Refused {
            code: code.to_owned(),
            detail: answer.get("detail").map(Value::to_string),
        },
        _ => Outcome::Answered(answer.to_string()),
    }
}

/// What the page shows of this message, some seconds later.
fn then(app: &mut App, id: &str) -> Then {
    let now = app.now.real;
    app.waits(7 * SECOND);
    if !app.is_there(id) {
        return Arrived;
    }
    match app.state(id) {
        State::OnItsWay => panic!("{id} neither waits nor was taken"),
        State::Taken { awaits: None } => Taken,
        State::Taken {
            awaits: Some(awaits),
        } => TakenAwaits(awaits.reason.leak()),
        State::Waiting { what, .. } => Waits(match what {
            WaitsFor::Move => On::Move,
            WaitsFor::Refusal { by, next, .. } => {
                On::Refusal(by, next.map(|next| (next - now) / SECOND))
            }
            other => panic!("{id} waits for {other:?}"),
        }),
        State::Stopped { why, .. } => {
            let Offers {
                send_again,
                edit,
                delete,
                try_now,
                agree,
            } = app.offers(id);
            assert!(edit && delete && !try_now && !agree, "{id}");
            if !send_again {
                return Stops(why, No);
            }
            let actions = app.wants_again(id, "a-new-id");
            if matches!(&actions[..], [chat_outbox::Action::Send(_)]) {
                guarded(&actions, id, "a-new-id");
                return Stops(why, Guarded);
            }
            let again = if id_in(&sent(&actions[1..])) == id.as_id() {
                SameId
            } else {
                NewId
            };
            Stops(why, again)
        }
    }
}

#[test]
fn each_recorded_answer_has_its_meaning() {
    for (name, expected) in answers() {
        let mut app = App::at_studio();
        let is_post = matches!(kind(name, &read(name)), Kind::Post(_));
        let to = if is_post { to_the_room() } else { to_mila() };
        let letter = app.letter("m1", to);
        let request = sent(&app.does(Event::Send(letter))[1..]);
        app.does(Event::Ended(request.number, outcome(answer(&read(name)))));
        assert_eq!(then(&mut app, "m1"), expected, "{name}");
    }
}

#[test]
fn a_final_runner_refusal_ends_a_passing_refusal() {
    let mut app = App::at_studio();
    let first = app.sends("m1");
    let passing = read("phone-reader-capacity-wait-v1/05-send-refused.json");
    assert_eq!(
        app.does(Event::Ended(first.number, outcome(answer(&passing)))),
        []
    );
    assert_eq!(app.waits(30 * SECOND - 1), []);
    let repeat = sent(&app.waits(1));
    assert_eq!(id_in(&repeat), id_in(&first));

    // A final answer to the same letter must end the earlier automatic wait.
    let last = read("phone-reader-account-wait-v2/04-selection-final.json");
    assert_eq!(
        app.does(Event::Ended(repeat.number, outcome(answer(&last)))),
        []
    );
    assert_eq!(app.why("m1"), Why::NoAccount);
    assert_eq!(app.waits(30 * MINUTE), []);
    assert_eq!(app.is_here("studio"), []);
    assert_eq!(app.waits(MINUTE), []);
    assert_eq!(app.why("m1"), Why::NoAccount);
    assert!(app.offers("m1").edit);
    assert_eq!(app.message("m1").text.as_ref(), words("m1"));
}

#[test]
fn each_recorded_list_has_its_meaning() {
    for (name, expected) in lists() {
        let file = read(name);
        let answer = answer(&file).to_string();
        let is_room = kind(name, &file) == Kind::Room;
        for (id, expected) in expected {
            let mut app = App::at_studio();
            let to = if is_room { to_the_room() } else { to_mila() };
            let letter = app.letter(id, to);
            let request = sent(&app.does(Event::Send(letter))[1..]);
            let event = if is_room {
                app.answers(&request, r#"{"eventId":"ev:1","state":"sending"}"#);
                Event::RoomShows(RoomShows {
                    room: room(),
                    events: Vec::new(),
                    posts: Vec::new(),
                    oldest: None,
                    waiting: Some(WaitingPosts::read(&answer)),
                })
            } else {
                app.answers(&request, OK);
                app.offers_retry_at(studio());
                Event::ChatShows(ChatShows {
                    chat: studio(),
                    messages: shows(crate::answers::answer(&file)),
                })
            };
            app.does(event);
            assert_eq!(then(&mut app, id), expected, "{name}: {id}");
        }
    }
}

/// A new file without a line, and a line without its file.
#[test]
fn the_table_has_a_line_for_each_file() {
    let files = files();
    let of = |is_meant: fn(&Kind) -> bool| -> BTreeSet<&str> {
        let meant = files.iter().filter(|(_, kind)| is_meant(kind));
        meant.map(|(name, _)| name.as_str()).collect()
    };
    let answers: BTreeSet<_> = answers().into_iter().map(|(name, _)| name).collect();
    let is_answer = |kind: &Kind| matches!(kind, Kind::Message(_) | Kind::Post(_));
    assert_eq!(answers, of(is_answer));

    let lines = lists();
    let lists: BTreeSet<_> = lines.iter().map(|(name, _)| *name).collect();
    assert_eq!(lists, of(|kind| matches!(kind, Kind::Chat | Kind::Room)));
    // Each list also has a line for each message that it names.
    for (name, line) in lines {
        let file = read(name);
        let answer = answer(&file);
        let posts = WaitingPosts::read(&answer.to_string());
        assert!(posts.is_whole, "{name}");
        let shows = shows(answer).into_iter().map(|(id, shows)| {
            assert_ne!(shows, Shows::Other, "{name}");
            id
        });
        let mut ids: BTreeSet<_> = shows.collect();
        ids.extend(posts.entries.into_iter().map(|entry| {
            assert_ne!(entry.state, PostState::Other, "{name}");
            entry.id
        }));
        let lines: BTreeSet<_> = line.iter().map(|(id, _)| id.as_id()).collect();
        assert_eq!(lines, ids, "{name}");
    }
}

/// What this crate asks is what the other apps have asked when the samples were recorded.
#[test]
fn a_request_looks_like_the_recorded_ones() {
    let mut compared = 0;
    for (name, kind) in files() {
        let (Kind::Message(Some(mut recorded)) | Kind::Post(mut recorded)) = kind else {
            continue;
        };
        let recorded = recorded.as_object_mut().expect("parameters");
        // The computer's own additions, and the clock of its tests.
        recorded.retain(|name, _| !name.starts_with("caller") && name != "now");
        let text = |name: &str| recorded.get(name).and_then(Value::as_str);
        let mode = match text("mode") {
            None => None,
            Some("steer") => Some(Mode::Steer),
            Some("queue") => Some(Mode::Queue),
            // Interrupting is nothing that this crate does.
            Some("interrupt") => continue,
            Some(other) => panic!("{name}: {other}"),
        };
        let Some(id) = text("clientMessageId").or(text("sendId")) else {
            continue;
        };
        if recorded.contains_key("parts") {
            continue;
        }
        let harness = text("harness").unwrap_or_default();
        let to = match text("roomId") {
            Some(id) => To::Room {
                room: Room {
                    room: id.to_owned(),
                    ..room()
                },
                urgent: recorded.contains_key("urgent"),
                answers: recorded.get("replyToSeq").and_then(Value::as_u64),
            },
            None => To::Chat {
                chat: at("studio", harness, text("session").expect("a chat")),
                mode,
            },
        };
        let mut app = App::at_studio();
        let mut letter = app.letter(id, to);
        letter.text = text("text").expect("words").into();
        let request = sent(&app.does(Event::Send(letter))[1..]);
        let mut params: Value = serde_json::from_str(&request.params).expect("JSON");
        if harness.is_empty()
            && let Some(params) = params.as_object_mut()
        {
            // Without one, the computer finds the harness itself. This crate always knows it.
            params.remove("harness");
        }
        assert_eq!(params, Value::Object(recorded.clone()), "{name}");
        compared += 1;
    }
    assert!(compared > 30, "{compared}");
}

/// Answers that no service has given yet, but that can come.
#[test]
fn an_answer_that_cannot_be_read_is_no_answer() {
    for body in [
        "",
        "nonsense",
        "[]",
        "{}",
        r#"{"result":null}"#,
        r#"{"ok":"yes"}"#,
        r#"{"ok":false}"#,
    ] {
        let mut app = App::at_studio();
        let request = app.sends("m1");
        app.answers(&request, body);
        let again = sent(&app.waits(5 * SECOND));
        assert_eq!(again.params, request.params, "{body}");
        app.waits(2 * SECOND);
        let State::Waiting {
            may_have_arrived, ..
        } = app.state("m1")
        else {
            panic!("it waits: {body}");
        };
        assert!(may_have_arrived, "{body}");
    }
    for body in ["{}", r#"{"ok":true}"#, r#"{"eventId":"ev:1"}"#] {
        let mut app = App::at_studio();
        let letter = app.letter("p1", to_the_room());
        let request = sent(&app.does(Event::Send(letter))[1..]);
        app.answers(&request, body);
        sent(&app.waits(5 * SECOND));
    }
}

/// The rules of the table that no sample shows.
#[rustfmt::skip]
#[test]
fn answers_without_a_sample() {
    let chat: [(&str, &str, Then); 16] = [
        ("account_limit_exhausted", "", Stops(Why::Unknown, No)),
        ("later_code", r#"{"class":"transient"}"#, refusal(ForNow::Busy, None)),
        ("later_code", r#"{"class":"final"}"#, Stops(Why::Unknown, No)),
        ("runner_refused", "", Stops(Why::Unknown, No)),
        ("runner_refused", r#"{"class":"final"}"#, Stops(Why::RunnerRefused, No)),
        ("runner_refused", r#"{"class":"final","runnerCode":"pre_user_unavailable"}"#, Stops(Why::NotChecked, SameId)),
        ("runner_refused", r#"{"class":"transient","runnerCode":"pre_user_unavailable"}"#, Stops(Why::NotChecked, No)),
        ("runner_refused", r#"{"class":"unknown","runnerCode":"pre_user_unavailable"}"#, Stops(Why::NotChecked, No)),
        ("runner_refused", r#"{"runnerCode":"pre_user_unavailable"}"#, Stops(Why::NotChecked, No)),
        ("runner_refused", r#"{"runnerCode":"concurrency_full"}"#, refusal(ForNow::AccountBusy, None)),
        ("runner_refused", r#"{"class":"final","runnerCode":"catalog_withdrawn"}"#, Stops(Why::RunnerRefused, No)),
        ("runner_refused", r#"{"class":"transient","runnerCode":"catalog_withdrawn","cause":7}"#, refusal(ForNow::ModelList(ModelList::Other), None)),
        ("not_found", "", Stops(Why::ChatNotRunning, SameId)),
        ("task_paused", "", Stops(Why::Paused, SameId)),
        ("store_busy", r#"{"retry_after_ms":2000}"#, Stops(Why::Unknown, No)),
        ("host_refused", "", Stops(Why::HostRefused(None), No)),
    ];
    for (code, detail, expected) in chat {
        let mut app = App::at_studio();
        let request = app.sends("m1");
        app.refuses(&request, code, detail);
        assert_eq!(then(&mut app, "m1"), expected, "{code} {detail}");
    }
    let room: [(&str, &str, Then); 6] = [
        ("terminal", "", Stops(Why::RoomEnded, No)),
        ("forbidden", "", Stops(Why::NotInRoom, No)),
        ("unknown_member", "", Stops(Why::NotInRoom, No)),
        ("store_busy", "", refusal(ForNow::Busy, None)),
        ("room_create_pending", r#"{"retry_after_ms":250}"#, refusal(ForNow::Busy, Some(30))),
        ("later_code", r#"{"class":"transient"}"#, refusal(ForNow::Busy, None)),
    ];
    for (code, detail, expected) in room {
        let mut app = App::at_studio();
        let letter = app.letter("m1", to_the_room());
        let request = sent(&app.does(Event::Send(letter))[1..]);
        app.refuses(&request, code, detail);
        assert_eq!(then(&mut app, "m1"), expected, "{code} {detail}");
    }
    for (body, expected) in [
        (r#"{"ok":false,"code":"not_delivered"}"#, Stops(Why::NotDelivered(None), No)),
        (r#"{"ok":false,"code":"not_delivered","reason":"host_refused"}"#, Stops(Why::HostRefused(None), No)),
        (r#"{"ok":false,"code":"later_code","terminal":true}"#, Stops(Why::Unknown, No)),
    ] {
        let mut app = App::at_studio();
        let request = app.sends("m1");
        app.answers(&request, body);
        assert_eq!(then(&mut app, "m1"), expected, "{body}");
    }
}

/// The refusals here have the form in which the runners describe them, and so do the entries of messages that the computer had kept
/// for a while.
#[rustfmt::skip]
#[test]
fn a_folder_or_a_model_that_is_gone_is_said_by_its_own_name() {
    use ModelEnd::{NotSignedIn, Unknown};
    const LUNA: &str = r#""provider":"openai-platform","model":"gpt-6-luna""#;
    let luna = Some(("openai-platform", "gpt-6-luna"));
    let folder = |path: &str| format!(r#"{{"class":"final","runnerCode":"invalid_params","cause":"workdir_missing","path":{path}}}"#);
    let refusals = [
        ("runner_refused", folder(r#""/home/ada/orchard""#), Stops(no_folder(Some("/home/ada/orchard")), SameId)),
        ("runner_refused", folder("null"), Stops(no_folder(None), SameId)),
        ("runner_refused", r#"{"class":"final","runnerCode":"invalid_params"}"#.to_owned(), Stops(Why::RunnerRefused, No)),
        ("runner_refused", format!(r#"{{"class":"permanent","runnerCode":"provider_not_signed_in",{LUNA}}}"#), Stops(model_gone(NotSignedIn, luna), NewId)),
        ("runner_refused", format!(r#"{{"class":"permanent","runnerCode":"model_unknown",{LUNA}}}"#), Stops(model_gone(Unknown, luna), NewId)),
        ("runner_refused", r#"{"runnerCode":"model_unknown","model":"gpt-6-luna"}"#.to_owned(), Stops(model_gone(Unknown, None), NewId)),
        ("provider_not_signed_in", format!("{{{LUNA}}}"), Stops(model_gone(NotSignedIn, luna), NewId)),
        ("model_unknown", String::new(), Stops(model_gone(Unknown, None), NewId)),
    ];
    for (code, detail, expected) in refusals {
        let mut app = App::at_studio();
        let request = app.sends("m1");
        assert_eq!(app.refuses(&request, code, &detail), [], "nobody's log has to hear of it");
        assert_eq!(app.waits(MINUTE), [], "it isn't sent again by itself: {code} {detail}");
        assert_eq!(then(&mut app, "m1"), expected, "{code} {detail}");
        // The record says the same in the next app.
        let why = |app: &App| match &expected {
            Stops(why, _) if app.is_there("m2") => assert_eq!(app.why("m2"), *why),
            _ => panic!("{code} {detail}"),
        };
        let mut app = App::at_studio();
        let request = app.sends("m2");
        app.refuses(&request, code, &detail);
        why(&app);
        app.starts_again(MINUTE);
        why(&app);
    }
    let entries = [
        (r#"{"reason":"runner_refused","runnerCode":"invalid_params","cause":"workdir_missing","endedAtMs":5}"#, no_folder(None)),
        (r#"{"reason":"error","runnerCode":"provider_not_signed_in","detail":{"provider":"openai-platform","model":"gpt-6-luna"}}"#, model_gone(NotSignedIn, luna)),
        (r#"{"reason":"error","runnerCode":"model_unknown"}"#, model_gone(Unknown, None)),
    ];
    for (entry, why) in entries {
        let mut app = App::at_studio();
        app.has_taken("m1");
        let mut entry: Value = serde_json::from_str(entry).expect("JSON");
        entry["state"] = json!("unsent");
        app.shows(&[("m1", Shows::read("refused", entry.as_object().expect("an entry")))]);
        // The computer keeps this end under the message's id.
        app.offers_retry_at(studio());
        assert_eq!(then(&mut app, "m1"), Stops(why, Guarded), "{entry}");
    }
}

#[test]
fn a_saved_offer_is_not_proof_of_a_final_refusal_at_admission() {
    let mut app = App::at_studio();
    let request = app.sends("first");
    app.refuses(
        &request,
        "runner_refused",
        r#"{"class":"final","runnerCode":"pre_user_unavailable"}"#,
    );
    app.starts_again(SECOND);
    assert!(app.offers("first").send_again);

    // Earlier versions stored the same offer even if the refusal had no class.
    let id = "first".as_id();
    let record = std::str::from_utf8(app.disk[&id].bytes()).unwrap();
    let old = record.replace(r#","refused_before_turn":true"#, "");
    assert_ne!(old, record);
    app.disk
        .insert(id, chat_outbox::Record::new(old.into_bytes()));
    app.starts_again(SECOND);
    assert_eq!(app.why("first"), Why::NotChecked);
    assert!(!app.offers("first").send_again);
}

#[test]
fn a_missing_check_allows_a_retry_only_when_non_delivery_is_proved() {
    for body in [
        r#"{"ok":false,"code":"not_delivered","runnerCode":"pre_user_unavailable","terminal":true}"#,
        r#"{"ok":false,"code":"not_delivered","runnerCode":"pre_user_unavailable","terminal":true,"reason":"error"}"#,
        r#"{"ok":false,"code":"not_delivered","reason":"pre_user_unavailable"}"#,
    ] {
        let mut app = App::at_studio();
        let request = app.sends("first");
        app.answers(&request, body);
        assert_eq!(then(&mut app, "first"), Stops(Why::NotChecked, No));
        app.starts_again(SECOND);
        assert!(!app.offers("first").send_again);
    }

    let mut app = App::at_studio();
    let request = app.sends("lost");
    app.answers(&request, "{}");
    let repeated = sent(&app.waits(5 * SECOND));
    app.refuses(
        &repeated,
        "runner_refused",
        r#"{"runnerCode":"pre_user_unavailable","class":"final"}"#,
    );
    assert_eq!(app.why("lost"), Why::MayHaveArrived);
    assert!(!app.offers("lost").send_again);

    for reason in [
        "runner_refused",
        "routing_refused",
        "start_refused",
        "error",
    ] {
        let mut app = App::at_studio();
        app.has_taken("m1");
        let entry = json!({"state":"unsent", "reason":reason, "runnerCode":"pre_user_unavailable"});
        app.shows(&[("m1", Shows::read("refused", entry.as_object().unwrap()))]);
        assert_eq!(then(&mut app, "m1"), Stops(Why::NotChecked, No));
        app.starts_again(SECOND);
        assert!(!app.offers("m1").send_again);
    }
    let mut app = App::at_studio();
    let request = app.sends("started");
    app.answers(
        &request,
        r#"{"ok":true,"runId":"r1","error":{"providerCode":"pre_user_unavailable"}}"#,
    );
    assert_eq!(then(&mut app, "started"), Taken);
    assert!(!app.offers("started").send_again);
}

#[test]
fn a_switched_off_program_is_not_a_broken_copy() {
    let mut app = App::at_studio();
    let request = app.sends("m1");
    app.refuses(&request, "runner_refused", r#"{"runnerCode":"harness_broken","cause":"switched_off","subject":{"harness":"claude-code"}}"#);
    let why = Why::ProgramSwitchedOff {
        harness: Some("claude-code".into()),
    };
    assert_eq!(app.why("m1"), why);
    app.starts_again(MINUTE);
    assert_eq!(app.why("m1"), why);
    app.mila(chat_outbox::Place::At(studio()));
    app.is_here("studio");
    assert_eq!(then(&mut app, "m1"), Stops(why, SameId));
    let legacy: Why =
        serde_json::from_str(r#"{"no_program":{"harness":"claude-code","is_broken":true}}"#)
            .unwrap();
    assert_eq!(
        legacy,
        Why::NoProgram {
            harness: Some("claude-code".into()),
            is_broken: true
        }
    );
}

/// These say that this try surely didn't run, whatever way they come.
#[test]
fn what_surely_did_not_run_goes_again_after_five_seconds() {
    let not_sent = r#"{"ok":false,"code":"not_sent"}"#.to_owned();
    let mut outcomes = vec![Outcome::Answered(not_sent)];
    for code in ["fed_target_unavailable", "provider_unavailable", "not_sent"] {
        outcomes.push(crate::support::refused(code, ""));
    }
    for outcome in outcomes {
        let mut app = App::at_studio();
        let request = app.sends("m1");
        app.does(Event::Ended(request.number, outcome.clone()));
        let again = sent(&app.waits(5 * SECOND));
        assert_eq!(again.params, request.params);
        app.does(Event::Ended(again.number, outcome));
        app.is_away("studio");
        app.waits(MINUTE);
        let offers = app.offers("m1");
        assert!(offers.edit, "it surely hasn't left");
        assert_eq!(app.message("m1").text.as_ref(), words("m1"));
    }
}

/// What a post answers is part of it, like its words: after a lost answer, after an end of the app, and also when the room has refused it
/// and it goes under another id.
#[test]
fn a_post_answers_the_same_one_however_often_it_goes() {
    let params = |request: &chat_outbox::Request| {
        serde_json::from_str::<Value>(&request.params).expect("JSON")
    };
    let mut app = App::at_studio();
    let letter = app.letter("p1", to_a_post_of_the_room());
    let text = letter.text.to_string();
    let first = sent(&app.does(Event::Send(letter))[1..]);
    let expected = json!({
        "sendId": "p1", "roomId": room().room, "text": text, "urgent": true, "replyToSeq": 41,
    });
    assert_eq!(params(&first), expected);

    app.does(Event::Ended(first.number, chat_outbox::Outcome::Unknown));
    app.starts_again(MINUTE);
    let again = sent(&app.is_here("studio"));
    assert_eq!(
        again.params, first.params,
        "the room would take it for another post"
    );

    app.answers(
        &again,
        r#"{"eventId":"ev:1","roomId":"rm_release","state":"rejected","reason":"rate_limited"}"#,
    );
    let sends_again = Event::SendAgain {
        id: "p1".as_id(),
        new_id: "p2".as_id(),
    };
    let actions = app.does(sends_again);
    let requests = actions.iter().filter_map(|action| match action {
        chat_outbox::Action::Send(request) => Some(params(request)),
        _ => None,
    });
    let expected = json!({
        "sendId": "p2", "roomId": room().room, "text": text, "urgent": true, "replyToSeq": 41,
    });
    assert_eq!(requests.collect::<Vec<_>>(), [expected]);
}
