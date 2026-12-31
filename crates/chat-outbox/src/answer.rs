//! What the answer to a request means. Every code that this version knows has its line here.

use serde_json::{Map, Value, json};

use crate::causes::Causes;
use crate::events::{Millis, NotRun, Outcome};
use crate::files::is_for_the_project;
use crate::limits::AFTER_REFUSAL;
use crate::lists::{Unsent, model, number, object, refused_account_reset, text};
use crate::message::Last;
use crate::names::{Door, MessageId};
use crate::refused::Passing;
use crate::shown::{FileTrouble, ForNow, ModelEnd, ModelList, NotBack, PausedBy, Why};

/// What an answer means for the message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// The computer has it. A post gets the id of its event.
    Taken { event: Option<String> },
    /// Not now. Nothing was written.
    Refused(Passing),
    /// This try surely didn't run, and this is what the message waits for now.
    DidNotRun(Last),
    /// The Fonso is moving, and nothing was written.
    Moving,
    /// The chat isn't at this address any more.
    HeldElsewhere,
    /// Somebody has taken it back while it was in doubt here, so it never reaches the Fonso.
    TakenBack,
    /// Its files have to go in another way. Nothing was written.
    Files { must: FilesMust, code: String },
    /// It won't be taken like this.
    Stop(Stop),
    /// Nobody knows.
    Unknown,
    /// It has run, and its answer can't come, so nobody knows whether the message was taken or refused. The chat's own list of messages
    /// will show it.
    Ran,
}

/// What has to happen with the files of a refused message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FilesMust {
    /// The computer doesn't have the uploads any more, so they are brought once more. Whether two messages are the same is
    /// decided by the files' bytes, so the message keeps its id.
    ComeAnew,
    /// The same, but the message has named an upload that wasn't finished, or one that was never meant for a message. That
    /// can only be a mistake of ours.
    ComeAnewByOurMistake,
    /// They go into the project, and the text names them.
    GoIntoTheProject,
}

/// Why a message stops, and what can be done about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Stop {
    pub why: Why,
    pub code: Option<String>,
    pub causes: Option<Causes>,
    pub account_reset_at_ms: Option<Millis>,
    pub again: Again,
    /// The computer has said this about the message itself and keeps it under its id. So it also holds for an earlier
    /// try whose answer was lost. A refusal that comes as an error says nothing about earlier tries.
    pub is_final: bool,
}

/// Whether and how the person can send a stopped message again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Again {
    No,
    SameId,
    NewId { pause: Option<Pause> },
}

/// How long a message that has ended has to rest before it goes again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Pause {
    /// The end of it, by the computer's clock.
    pub until: Millis,
    /// Its length. The two clocks can differ, and nobody has to wait longer than this.
    pub length: Millis,
}

pub(crate) const NEW_ID: Again = Again::NewId { pause: None };

pub(crate) fn read(outcome: &Outcome, door: &Door) -> Verdict {
    match outcome {
        Outcome::Answered(body) => match (object(body), door) {
            (None, _) => Verdict::Unknown,
            (Some(receipt), door) => {
                let detail = receipt.get("detail").and_then(Value::as_object);
                let causes = detail.and_then(Causes::of);
                let verdict = match door {
                    Door::Chat(_) => chat_receipt(&receipt),
                    Door::Room(_) => room_receipt(&receipt),
                };
                verdict.because(causes)
            }
        },
        Outcome::Refused { code, detail } => {
            let detail = detail.as_deref().and_then(object).unwrap_or_default();
            refusal(code, &detail, door).because(Causes::of(&detail))
        }
        Outcome::DidNotRun(NotRun::NoConnection) => Verdict::DidNotRun(Last::NoConnection),
        Outcome::DidNotRun(NotRun::NotReady) => Verdict::DidNotRun(Last::NotReady(None)),
        Outcome::DidNotRun(NotRun::Restoring) => Verdict::DidNotRun(Last::Restoring),
        Outcome::DidNotRun(NotRun::TooLarge) => stop(Why::TooLarge, None, Again::No),
        Outcome::DidNotRun(NotRun::NotOffered) => stop(Why::NotAllowed, None, Again::No),
        Outcome::Unknown => Verdict::Unknown,
        Outcome::LeftOut => Verdict::Ran,
    }
}

impl Verdict {
    /// With what the computer has said for it. The other verdicts don't refuse anything.
    fn because(mut self, causes: Option<Causes>) -> Self {
        match &mut self {
            Self::Refused(passing) => passing.causes = causes,
            Self::DidNotRun(Last::NotReady(its)) => *its = causes,
            Self::Stop(stop) => stop.causes = causes,
            Self::DidNotRun(_)
            | Self::Taken { .. }
            | Self::Moving
            | Self::HeldElsewhere
            | Self::TakenBack
            | Self::Files { .. }
            | Self::Unknown
            | Self::Ran => {}
        }
        self
    }
}

fn stop(why: Why, code: Option<&str>, again: Again) -> Verdict {
    Verdict::Stop(Stop {
        why,
        code: code.map(str::to_owned),
        causes: None,
        account_reset_at_ms: None,
        again,
        is_final: false,
    })
}

fn chat_receipt(receipt: &Map<String, Value>) -> Verdict {
    match receipt.get("ok") {
        Some(Value::Bool(true)) => return Verdict::Taken { event: None },
        Some(Value::Bool(false)) => {}
        // It has run, and that's all that can be said.
        _ => return Verdict::Unknown,
    }
    let Some(code) = text(receipt, "code") else {
        return Verdict::Unknown;
    };
    let is_terminal = receipt.get("terminal") == Some(&Value::Bool(true));
    if code == "not_sent" && !is_terminal {
        return Verdict::DidNotRun(Last::NotReady(None));
    }
    if code == "taken_back" {
        return Verdict::TakenBack;
    }
    let reason = text(receipt, "reason");
    let runner = receipt.get("runnerCode").and_then(Value::as_str);
    let (why, again) = match (code.as_str(), reason.as_deref()) {
        // The Fonso's program says no to these very words, so they'd be refused under any id.
        ("not_delivered", Some("host_refused")) | ("host_refused", _) => {
            (Why::HostRefused(text(receipt, "cause")), Again::No)
        }
        // A finished run with no delivery record can produce the same terminal
        // receipt as a refused start. Neither the reason nor the id distinguishes them.
        ("not_delivered", reason) if [reason, runner].contains(&Some(NOT_CHECKED)) => {
            (Why::NotChecked, Again::No)
        }
        // A replay can repeat the original delay without its start time. Only
        // the matching chat entry can establish when a retry becomes possible.
        ("not_delivered", _)
            if let Some(by @ (ForNow::AccountLimit | ForNow::NoAccountNow)) =
                runner.and_then(account) =>
        {
            (Why::Refused { by, until: None }, Again::No)
        }
        ("not_delivered", reason)
            if service_answers::cost_was_declined([reason, runner], receipt.get("detail")) =>
        {
            (Why::CostDeclined, NEW_ID)
        }
        ("not_delivered", reason) if [reason, runner].into_iter().any(is_spending_unchecked) => {
            (Why::SpendCheckUnavailable, NEW_ID)
        }
        (code, _) if ModelEnd::of(code).is_some() => {
            let detail = receipt.get("detail").and_then(Value::as_object);
            let why = model_gone(code, model(detail.unwrap_or(receipt)));
            (why.unwrap_or(Why::Unknown), NEW_ID)
        }
        ("not_delivered" | "not_sent", _) if is_terminal => (Why::NotDelivered(reason), NEW_ID),
        ("not_delivered", _) => (Why::NotDelivered(reason), Again::SameId),
        _ => (Why::Unknown, Again::No),
    };
    let account_reset_at_ms = if code == "not_delivered" && is_terminal {
        refused_account_reset(receipt)
    } else {
        None
    };
    Verdict::Stop(Stop {
        why,
        code: Some(code),
        causes: None,
        account_reset_at_ms,
        again,
        is_final: true,
    })
}

/// What a computer says to the wish to have a message back (`session.chat_take_back`).
///
/// The outbox reads the answers to its own calls. This is for an app that asks for a message of another device itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TookBack {
    /// It has let go of it. The Fonso never gets it.
    Gone,
    /// The Fonso has it already.
    HasArrived,
    /// It surely goes on waiting.
    StillWaits,
    /// The same, and no message can be taken back in this chat.
    CannotBe,
    /// This call surely has done nothing.
    DidNotRun,
    /// Nobody knows.
    Unknown,
}

impl TookBack {
    /// Reads what the end of such a call says of one of its messages.
    pub fn read(outcome: &Outcome, id: &MessageId) -> Self {
        match outcome {
            Outcome::Answered(body) => {
                let Some(answer) = object(body) else {
                    return Self::Unknown;
                };
                let is_it = |gone: &Value| gone.as_str() == Some(id.as_str());
                let gone = answer.get("gone").and_then(Value::as_array);
                if gone.is_some_and(|gone| gone.iter().any(is_it)) {
                    return Self::Gone;
                }
                let stays = answer.get("stays").and_then(Value::as_object);
                match stays.and_then(|stays| stays.get(id.as_str())?.as_str()) {
                    Some("delivered") => Self::HasArrived,
                    Some("unavailable") => Self::StillWaits,
                    Some("unsupported") => Self::CannotBe,
                    // `unknown`, or a word that was added later. By then the call has run.
                    _ => Self::Unknown,
                }
            }
            Outcome::Refused { code, .. } => match code.as_str() {
                "unknown_method" | "unknown_operation" | "unknown_op" | "method_not_found"
                | "not_implemented" => Self::CannotBe,
                // The last one is about the answer and not about the call: that one has run.
                "internal_error" | "timeout" | "deadline_exceeded" | "fed_body_too_large" => {
                    Self::Unknown
                }
                // Whoever refuses it as a whole hasn't begun with it.
                _ => Self::DidNotRun,
            },
            Outcome::DidNotRun(NotRun::NotOffered) => Self::CannotBe,
            Outcome::DidNotRun(_) => Self::DidNotRun,
            Outcome::Unknown | Outcome::LeftOut => Self::Unknown,
        }
    }
}

fn room_receipt(receipt: &Map<String, Value>) -> Verdict {
    let Some(event) = text(receipt, "eventId") else {
        return Verdict::Unknown;
    };
    match text(receipt, "state").as_deref() {
        Some("rejected") => Verdict::Stop(rejected(text(receipt, "reason"))),
        // The room has the event, whatever this version makes of its state.
        Some(_) => Verdict::Taken { event: Some(event) },
        None => Verdict::Unknown,
    }
}

/// A post that the room has refused after it was taken. The same id gets the same answer for ever.
pub(crate) fn rejected(reason: Option<String>) -> Stop {
    let (why, again) = match reason.as_deref() {
        Some("terminal") => (Why::RoomEnded, Again::No),
        Some("unknown_member" | "forbidden") => (Why::NotInRoom, Again::No),
        _ => (Why::NotDelivered(reason.clone()), NEW_ID),
    };
    Stop {
        why,
        code: reason,
        causes: None,
        account_reset_at_ms: None,
        again,
        is_final: true,
    }
}

fn refusal(code: &str, detail: &Map<String, Value>, door: &Door) -> Verdict {
    let is_room = matches!(door, Door::Room(_));
    let class = text(detail, "class");
    let runner_code = text(detail, "runnerCode");
    let passes = class.as_deref() == Some("transient");
    let named = number(detail, "retryAfterMs").or_else(|| number(detail, "retry_after_ms"));

    if !is_room
        && let Some(code) = [
            Some(code),
            runner_code.as_deref().filter(|_| code == "runner_refused"),
        ]
        .into_iter()
        .flatten()
        .find(|code| is_spending_unchecked(Some(code)))
    {
        return Verdict::Refused(Passing::new(ForNow::SpendCheck, code.into(), named));
    }
    // Looked at before the class: whatever the runner calls it, the same request would ask the person again.
    let limit = json!({ "limit": detail.get("limit") });
    if !is_room
        && service_answers::cost_was_declined([Some(code), runner_code.as_deref()], Some(&limit))
    {
        return stop(
            Why::CostDeclined,
            Some(service_answers::SPEND_LIMIT_REACHED),
            NEW_ID,
        );
    }
    if !is_room && let Some(verdict) = chat_is_closed(code, detail, named) {
        return verdict;
    }
    if service_answers::held_for_restore(code, detail) {
        return Verdict::DidNotRun(Last::Restoring);
    }
    match code {
        "invalid_request" if !is_room => {
            if let Some(size) = crate::RequestTooLong::from_refusal(code, detail) {
                return stop(Why::RequestTooLong(size), Some(code), Again::No);
            }
        }
        "fed_target_unavailable" | "provider_unavailable" | "not_sent" => {
            return Verdict::DidNotRun(Last::NotReady(None));
        }
        "session_moving" if !is_room => return Verdict::Moving,
        // The first is what the operations for files call it.
        "session_on_other_machine" | "session_held_elsewhere" if !is_room => {
            return if detail.contains_key("archive") {
                stop(Why::Archived, Some(code), Again::No)
            } else {
                Verdict::HeldElsewhere
            };
        }
        "runner_refused" => {
            let runner_code = runner_code.unwrap_or_default();
            // Not a refusal: the Fonso may have had these words before its chat was replaced.
            if runner_code == OUTCOME_UNKNOWN {
                return stop(Why::MayHaveArrived, Some(OUTCOME_UNKNOWN), Again::No);
            }
            if let Some((why, again)) = final_account(
                &runner_code,
                detail.get("cause").and_then(Value::as_str),
                Again::SameId,
            ) {
                return stop(why, Some(&runner_code), again);
            }
            if matches!(&*runner_code, "harness_not_installed" | "harness_broken") {
                let why = if runner_code == "harness_broken"
                    && detail.get("cause").and_then(Value::as_str) == Some("switched_off")
                {
                    let harness = text(detail, "harness")
                        .or_else(|| text(detail.get("subject")?.as_object()?, "harness"));
                    Why::ProgramSwitchedOff { harness }
                } else {
                    Why::NoProgram {
                        harness: text(detail, "harness"),
                        is_broken: runner_code == "harness_broken",
                    }
                };
                return stop(why, Some(&runner_code), Again::SameId);
            }
            if let Some(why) = model_gone(&runner_code, model(detail)) {
                return stop(why, Some(&runner_code), NEW_ID);
            }
            if runner_code == NOT_CHECKED {
                let again = if class.as_deref() == Some("final") && !is_room {
                    Again::SameId
                } else {
                    Again::No
                };
                return stop(Why::NotChecked, Some(&runner_code), again);
            }
            let account = account(&runner_code);
            if passes || account.is_some() {
                let by = match &*runner_code {
                    "catalog_withdrawn" => ForNow::ModelList(model_list(detail.get("cause"))),
                    RUN_PAUSED => ForNow::ReplyPaused(PausedBy::of(text(detail, "cause"))),
                    _ => account.unwrap_or(ForNow::Busy),
                };
                let code = if runner_code.is_empty() {
                    code.to_owned()
                } else {
                    runner_code
                };
                let mut passing = Passing::new(by, code, named);
                if !is_room {
                    passing.account_reset_at_ms = refused_account_reset(detail);
                }
                return Verdict::Refused(passing);
            }
            let why = if class.is_some() {
                Why::RunnerRefused
            } else {
                Why::Unknown
            };
            let code = if runner_code.is_empty() {
                code
            } else {
                &runner_code
            };
            return stop(why, Some(code), Again::No);
        }
        _ => {}
    }
    if let Some(must) = files_must(code).filter(|_| !is_room) {
        let code = code.to_owned();
        return Verdict::Files { must, code };
    }
    if passes || is_room && (named.is_some() || code == "store_busy") {
        return Verdict::Refused(Passing::new(ForNow::Busy, code.to_owned(), named));
    }
    let (why, again) = if is_room {
        room_refusal(code, detail)
    } else {
        chat_refusal(code, detail)
    };
    stop(why, Some(code), again)
}

/// What is said when a chat can't be opened, whoever says it: its key, its messages or its folder isn't there. `None` when this
/// refusal is about something else.
fn chat_is_closed(
    code: &str,
    detail: &Map<String, Value>,
    named: Option<Millis>,
) -> Option<Verdict> {
    let (runner_code, cause) = (text(detail, "runnerCode"), text(detail, "cause"));
    let says = |word| {
        [&runner_code, &cause]
            .iter()
            .any(|its| its.as_deref() == Some(word))
    };
    let path = || text(detail, "path").filter(|path| !path.trim().is_empty());
    let refused = |by, code: &str| Verdict::Refused(Passing::new(by, code.to_owned(), named));
    if says(KEY_UNAVAILABLE) {
        return Some(refused(ForNow::VaultNotOpen, KEY_UNAVAILABLE));
    }
    if code == NOT_BACKED_UP || says(NOT_BACKED_UP) {
        return Some(stop(Why::NotBackedUp, Some(NOT_BACKED_UP), Again::No));
    }
    if says(RESTORING) {
        let reason = why_not_back(text(detail, "reason"), cause.clone());
        let path = path();
        // An answer without a class is one to a question for the chat, and says with its code that it passes.
        let passes = match text(detail, "class") {
            Some(class) => class == "transient",
            None => code == "provider_unavailable",
        };
        return Some(if passes && reason != NotBack::NeedsOwner {
            refused(ForNow::Restoring { reason, path }, RESTORING)
        } else {
            let why = Why::NotRestored { reason, path };
            stop(why, Some(RESTORING), Again::SameId)
        });
    }
    let folder = cause.filter(|cause| is_folder_gone(cause));
    folder.map(|cause| stop(Why::NoFolder { path: path() }, Some(&cause), Again::SameId))
}

/// The chat can't be opened without its key, and the Credential Vault has that one.
const KEY_UNAVAILABLE: &str = "key_unavailable";
const RESTORING: &str = "session_restoring";
const NOT_BACKED_UP: &str = "session_not_backed_up";
const RUN_PAUSED: &str = "run_paused";
/// A module that has to see each message before the Fonso gets it wasn't there, took too long or gave no usable answer.
pub(crate) const NOT_CHECKED: &str = "pre_user_unavailable";
/// The runner itself can't say whether a message has run, for example after its chat was replaced by the one of a backup.
pub(crate) const OUTCOME_UNKNOWN: &str = "outcome_unknown";

/// Whether spending couldn't be checked, or earlier spending wasn't added up in time to do it. For the message it's the same: it waits and
/// goes again, and no limit was reached.
fn is_spending_unchecked(code: Option<&str>) -> bool {
    matches!(code, Some("spend_check_unavailable" | "spending_unsettled"))
}

/// Whether this cause says that the folder of the chat isn't there. The runner calls it like the first one, and Chat Views, when
/// a file should go there, like the second one.
fn is_folder_gone(cause: &str) -> bool {
    matches!(cause, "workdir_missing" | "project_folder_missing")
}

/// What a chat waits for that isn't back from the backup. The answer to a question for the chat says it as `reason`, and the
/// refusal of a message as `cause`.
fn why_not_back(reason: Option<String>, cause: Option<String>) -> NotBack {
    let cause = cause.filter(|cause| cause != RESTORING);
    NotBack::of(reason.or(cause).as_deref())
}

/// What this code of a runner says when the Fonso's model can't answer any more. `None` for every other code.
fn model_gone(code: &str, named: Option<(String, String)>) -> Option<Why> {
    let end = ModelEnd::of(code)?;
    let (provider, model) = named.unzip();
    Some(Why::ModelGone {
        end,
        provider,
        model,
    })
}

fn files_must(code: &str) -> Option<FilesMust> {
    Some(match code {
        "upload_gone" | "upload_unknown" | "upload_expired" | "upload_not_yours"
        | "upload_sent" => FilesMust::ComeAnew,
        "upload_not_finished" | "upload_not_for_prompt" => FilesMust::ComeAnewByOurMistake,
        code if is_for_the_project(code) => FilesMust::GoIntoTheProject,
        _ => return None,
    })
}

fn chat_refusal(code: &str, detail: &Map<String, Value>) -> (Why, Again) {
    if let Some(why) = model_gone(code, model(detail)) {
        return (why, NEW_ID);
    }
    let why = match code {
        "not_found" => return (Why::ChatNotRunning, Again::SameId),
        "task_paused" => return (Why::Paused, Again::SameId),
        "session_released" => Why::Released {
            deleted_at: number(detail, "deleteAfterMs"),
        },
        "enqueue_not_authorized" | "not_authorized" | "carrier_op_not_permitted" => Why::NotAllowed,
        "host_refused" => Why::HostRefused(text(detail, "cause")),
        "invalid_request" => Why::Invalid,
        "client_message_id_conflict" => Why::IdConflict,
        "too_many_files" => Why::File(FileTrouble::TooMany),
        "files_too_large" => Why::File(FileTrouble::TooLargeTogether {
            limit: detail.get("filesBytes").and_then(Value::as_u64),
        }),
        "upload_too_large" => Why::Files,
        code if code.starts_with("attachment_") => Why::Files,
        _ => Why::Unknown,
    };
    (why, Again::No)
}

fn room_refusal(code: &str, detail: &Map<String, Value>) -> (Why, Again) {
    let why = match code {
        "terminal" | "not_found" => Why::RoomEnded,
        // The person is in the room, but nobody may post there because of who else is in it.
        "forbidden" if text(detail, "reason").as_deref() == Some("probe_room_mix") => {
            Why::NotAllowed
        }
        "forbidden" | "unknown_member" => Why::NotInRoom,
        "invalid_request" | "invalid_params" | "validation" => Why::Invalid,
        "payload_too_large" => Why::TooLarge,
        _ => Why::Unknown,
    };
    (why, Again::No)
}

impl Unsent {
    pub(crate) fn selection_unconfirmed(&self) -> bool {
        self.runner_code.as_deref() == Some("account_selection_refused")
            && self.reason.as_deref() != Some("routing_refused")
    }

    pub(crate) fn check_was_missed(&self) -> bool {
        [self.runner_code.as_deref(), self.reason.as_deref()].contains(&Some(NOT_CHECKED))
    }

    /// Why the chat says this message ended, in the same form as an outbox message that stopped.
    pub fn why(&self) -> Why {
        unsent(self).why
    }
}

/// A message that the chat lists as ended without having reached the Fonso. The computer keeps that under its id, so it
/// can only go again as a new one.
pub(crate) fn unsent(unsent: &Unsent) -> Stop {
    let runner_code = unsent.runner_code.as_deref();
    let account = runner_code.and_then(account);
    let says = |word| [runner_code, unsent.cause.as_deref()].contains(&Some(word));
    let passing = |by| (Why::Refused { by, until: None }, NEW_ID);
    let (why, again) = if unsent.reason.as_deref() == Some("host_refused") {
        (Why::HostRefused(unsent.cause.clone()), Again::No)
    } else if unsent.check_was_missed() {
        // A chat entry or repeated receipt can describe a turn that started and failed.
        // Only the direct refusal of the original request proves it never started.
        (Why::NotChecked, Again::No)
    } else if unsent.cost_declined {
        (Why::CostDeclined, NEW_ID)
    } else if [runner_code, unsent.reason.as_deref()]
        .into_iter()
        .any(is_spending_unchecked)
    {
        (Why::SpendCheckUnavailable, NEW_ID)
    } else if let Some(by) = account {
        // The pause counts from the end of the message, not from the moment at which somebody reads it.
        let length = unsent.retry_after.unwrap_or(0).max(AFTER_REFUSAL);
        let until = unsent.ended_at.map(|ended| ended.saturating_add(length));
        let pause = until.map(|until| Pause { until, length });
        let again = if unsent.selection_unconfirmed() {
            Again::No
        } else {
            Again::NewId { pause }
        };
        (Why::Refused { by, until }, again)
    } else if runner_code == Some("catalog_withdrawn") {
        let cause = unsent.cause.as_deref().map(Value::from);
        passing(ForNow::ModelList(model_list(cause.as_ref())))
    } else if says(KEY_UNAVAILABLE) {
        passing(ForNow::VaultNotOpen)
    } else if says(NOT_BACKED_UP) || unsent.reason.as_deref() == Some(NOT_BACKED_UP) {
        (Why::NotBackedUp, Again::No)
    } else if says(RESTORING) {
        match why_not_back(None, unsent.cause.clone()) {
            reason @ NotBack::NeedsOwner => (Why::NotRestored { reason, path: None }, NEW_ID),
            reason => passing(ForNow::Restoring { reason, path: None }),
        }
    } else if runner_code == Some(RUN_PAUSED) {
        let by = PausedBy::of(unsent.cause.clone());
        passing(ForNow::ReplyPaused(by))
    } else if unsent.reason.as_deref() == Some("session_moving") {
        (Why::WasMoving, NEW_ID)
    } else if unsent.cause.as_deref().is_some_and(is_folder_gone) {
        let path = (unsent.path.clone()).filter(|path| !path.trim().is_empty());
        (Why::NoFolder { path }, NEW_ID)
    } else if unsent.cause.as_deref() == Some("switched_off") {
        // The code beside it is another one when the message was already accepted (`provider_error`) than when it's refused at once.
        (Why::ProgramSwitchedOff { harness: None }, NEW_ID)
    } else if let Some(why) = runner_code.and_then(|code| model_gone(code, unsent.model.clone())) {
        (why, NEW_ID)
    } else if let Some(answer) =
        runner_code.and_then(|code| final_account(code, unsent.cause.as_deref(), NEW_ID))
    {
        answer
    } else {
        (Why::NotDelivered(unsent.reason.clone()), NEW_ID)
    };
    Stop {
        why,
        code: unsent.runner_code.clone().or_else(|| unsent.reason.clone()),
        causes: unsent.causes.clone(),
        account_reset_at_ms: unsent.account_reset_at_ms,
        again,
        is_final: true,
    }
}

fn final_account(code: &str, cause: Option<&str>, otherwise: Again) -> Option<(Why, Again)> {
    if code != "account_selection_final" {
        return None;
    }
    Some(if cause == Some("spending_placement_changed") {
        (Why::SpendingPlacementChanged, NEW_ID)
    } else {
        (Why::NoAccount, otherwise)
    })
}

fn account(runner_code: &str) -> Option<ForNow> {
    Some(match runner_code {
        "account_limit_exhausted" => ForNow::AccountLimit,
        "account_selection_refused" => ForNow::NoAccountNow,
        "concurrency_full" => ForNow::AccountBusy,
        _ => return None,
    })
}

/// A missing cause means that the list was withdrawn. One that can't be read is still a cause, and mustn't say so.
fn model_list(cause: Option<&Value>) -> ModelList {
    match cause {
        None | Some(Value::Null) => ModelList::Withdrawn,
        Some(cause) => match cause.as_str() {
            Some("trust_record_unreadable" | "model_list_refresh_failed") => ModelList::Unchecked,
            Some("model_list_replaced") => ModelList::Replaced,
            _ => ModelList::Other,
        },
    }
}
