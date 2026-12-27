//! What the person reads when a chat's list can't be read.
//!
//! The follower knows only the [`Failure`]. The sentences are the ones every
//! read of a chat had before chats came as one list, and one of its own: what
//! to do when the computer's Chat Views is too old to serve a chat this way.

use super::follow::Failure;
use crate::module_names::{made_of_id, plain};
use crate::refusal::{CHAT_NO_LONGER_KEPT, Refusal, moved_away, not_offered, read_refusal};
use crate::transcript::{
    NOT_BACKED_UP, NOT_BACKED_UP_WORDS, NotReadable, Restoring, Unlocking, archived_chat_id,
    archived_words,
};
use occipital_chat_list::Entry;
use subc_protocol::ErrorBody;

/// What the sentences call those they speak about.
#[derive(Clone, Copy, Debug)]
pub struct Names<'a> {
    /// The Fonso whose chat it is.
    pub fonso: &'a str,
    /// The computer that serves the chat, as it stands inside a sentence.
    pub computer: &'a str,
}

/// Stands over a chat whose rows are there while nothing new comes to it.
pub const STANDS_STILL: &str =
    "New messages aren\u{2019}t coming in right now. The app tries again.";

/// The sentence for `failure`. Its code and the service's own words are for
/// the log, and the app writes them there.
pub fn words(failure: &Failure, names: Names<'_>) -> String {
    let Failure::Refused {
        code,
        message,
        detail,
    } = failure
    else {
        return "Chat Views can’t be reached right now.".into();
    };
    let refusal = ErrorBody {
        code: code.clone(),
        message: message.clone(),
        detail: detail.clone(),
    };
    // An archived chat is refused with the code of one that moved away.
    if archived_chat_id(&refusal).is_some() {
        return archived_words(names.fonso);
    }
    if code == NotReadable::CODE {
        return NotReadable::WORDS.into();
    }
    if code == NOT_BACKED_UP {
        return NOT_BACKED_UP_WORDS.into();
    }
    if let Some(unlocking) = Unlocking::from_refusal(&refusal) {
        return unlocking.words().into();
    }
    if computer_restore(&refusal) {
        return format!(
            "{} is being brought back. You can go on writing when it’s done.",
            names.computer
        );
    }
    if let Some(restoring) = Restoring::from_refusal(&refusal) {
        return restoring.words();
    }
    if let Some(program) = away(&refusal) {
        return not_running(program);
    }
    if moved_away(&Refusal::Module(refusal)) {
        return "This Fonso now lives on another computer, and this app can’t read its chat \
                there yet."
            .into();
    }
    if not_offered(code) {
        return format!("Update CortexKit on {} to read this chat.", names.computer);
    }
    read_refusal(
        "occipital",
        "Chat Views",
        "this chat",
        code,
        true,
        Some(CHAT_NO_LONGER_KEPT),
    )
    .unwrap_or_else(|| "Chat Views isn’t running right now.".into())
}

/// The program that runs the chat, where Chat Views says that it isn't running
/// or isn't ready yet. Chat Views itself is fine then.
fn away(refusal: &ErrorBody) -> Option<&str> {
    let detail = refusal.detail.as_ref()?;
    let is_away = detail.get("cause")?.as_str()? == "runner_away";
    detail.get("runner")?.as_str().filter(|_| is_away)
}

/// A lost connection alone doesn't say a restore is running. The local
/// service names the reason directly; a paired computer labels it as its own.
fn computer_restore(refusal: &ErrorBody) -> bool {
    let field = match refusal.code.as_str() {
        "target_unavailable" => "reason",
        "fed_target_unavailable" => "host_reason",
        _ => return false,
    };
    refusal
        .detail
        .as_ref()
        .and_then(|d| d.get(field))
        .and_then(|v| v.as_str())
        == Some("restoring")
}

/// What stands over the rows of a chat to which nothing new comes: which
/// program isn't running, where the chat's own entry or the `failure` of its
/// watch says so, and otherwise [`STANDS_STILL`].
pub fn over_rows(chat: Option<&Entry>, failure: Option<&Failure>) -> String {
    let said = |refusal: ErrorBody| {
        if computer_restore(&refusal) {
            return Some("This chat is being brought back from the backup.".to_owned());
        }
        let unlocking = Unlocking::from_refusal(&refusal).map(|it| it.words().to_owned());
        unlocking
            .or_else(|| Restoring::from_refusal(&refusal).map(|it| it.words()))
            .or_else(|| away(&refusal).map(not_running))
    };
    chat.and_then(trouble)
        .and_then(said)
        .or_else(|| failure.and_then(refusal).and_then(said))
        .unwrap_or_else(|| STANDS_STILL.into())
}

fn refusal(failure: &Failure) -> Option<ErrorBody> {
    let Failure::Refused {
        code,
        message,
        detail,
    } = failure
    else {
        return None;
    };
    Some(ErrorBody {
        code: code.clone(),
        message: message.clone(),
        detail: detail.clone(),
    })
}

/// Why nothing comes from the program that runs the chat, as the chat's own
/// entry says it. The detail has the content that a refusal's would have, and
/// is there once Chat Views knows more than that it hears nothing.
pub fn trouble(chat: &Entry) -> Option<ErrorBody> {
    Some(ErrorBody {
        code: chat.content.get("trouble")?.as_str()?.into(),
        message: String::new(),
        detail: chat.content.get("troubleDetail").cloned(),
    })
}

fn not_running(program: &str) -> String {
    let program = plain(program).map_or_else(|| made_of_id(program), str::to_owned);
    format!("{program} isn’t running right now. The chat goes on when it’s back.")
}

/// Whether the service said that the chat itself is gone, so that a copy an
/// app kept of it is of no use any more.
pub fn is_gone(failure: &Failure) -> bool {
    matches!(failure, Failure::Refused { code, .. } if matches!(
        code.as_str(),
        "not_found" | "unknown_session" | "session_unknown" | "session_released"
    ))
}

/// Whether the chat is still being unlocked, after its computer or its runner has
/// started again. It is read as soon as that is done.
pub fn is_unlocking(failure: &Failure) -> bool {
    let Failure::Refused {
        code,
        message,
        detail,
    } = failure
    else {
        return false;
    };
    let refusal = ErrorBody {
        code: code.clone(),
        message: message.clone(),
        detail: detail.clone(),
    };
    Unlocking::from_refusal(&refusal).is_some()
}

/// Whether the service doesn't know this way of reading a chat: it is an older
/// one.
pub fn is_too_old(failure: &Failure) -> bool {
    matches!(failure, Failure::Refused { code, .. } if not_offered(code))
}

/// Whether the chat's owner lets no app read it. A copy an app kept of it has
/// to go as well.
pub fn is_forbidden(failure: &Failure) -> bool {
    matches!(failure, Failure::Refused { code, .. } if code == NotReadable::CODE)
}

#[cfg(test)]
#[path = "../../tests/unit/list/words/tests.rs"]
mod tests;
