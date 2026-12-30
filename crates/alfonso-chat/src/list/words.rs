//! What the person reads when a chat's list can't be read.
//!
//! The follower knows only the [`Failure`]. The sentences are the ones every
//! read of a chat had before chats came as one list, and one of its own: what
//! to do when the computer's Chat Views is too old to serve a chat this way.

use super::follow::Failure;
use crate::module_names::{made_of_id, plain};
use crate::refusal::{
    ReadSubject, Refusal, chat_no_longer_kept, moved_away, not_offered, read_refusal,
};
use crate::transcript::{
    NOT_BACKED_UP, NotReadable, Restoring, Unlocking, archived_chat_id, archived_words,
    chat_needs_update, chat_needs_update_words, computer_where, not_backed_up_words,
};
use alfonso_chat_facts::Language;
use chat_words::{Of, list, name, text};
use occipital_chat_list::Entry;
use subc_protocol::ErrorBody;

/// What the sentences call those they speak about.
#[derive(Clone, Copy, Debug)]
pub struct Names<'a> {
    /// The Fonso whose chat it is.
    pub fonso: &'a str,
    /// The computer that serves the chat, as it stands inside a sentence
    /// ([`computer_within`](crate::transcript::computer_within)).
    pub computer: &'a str,
}

/// Stands over a chat whose rows are there while nothing new comes to it.
pub fn stands_still(language: Language) -> String {
    text(&list::stands_still(language))
}

/// The sentence for `failure`. Its code and the service's own words are for
/// the log, and the app writes them there.
pub fn words(failure: &Failure, names: Names<'_>, language: Language) -> String {
    let Failure::Refused {
        code,
        message,
        detail,
    } = failure
    else {
        return text(&list::cannot_reach_views(language));
    };
    let refusal = ErrorBody {
        code: code.clone(),
        message: message.clone(),
        detail: detail.clone(),
    };
    // An archived chat is refused with the code of one that moved away.
    if archived_chat_id(&refusal).is_some() {
        return archived_words(names.fonso, language);
    }
    if code == NotReadable::CODE {
        return NotReadable::words(language);
    }
    if code == NOT_BACKED_UP {
        return not_backed_up_words(language);
    }
    if let Some(unlocking) = Unlocking::from_refusal(&refusal) {
        return unlocking.words(language);
    }
    if chat_needs_update(&refusal) {
        let computer = computer_where(Some(names.computer), language);
        return chat_needs_update_words(computer, language);
    }
    if computer_restore(&refusal) {
        return text(&list::computer_restoring(
            language,
            name(names.computer, Of::Computer),
        ));
    }
    if let Some(restoring) = Restoring::from_refusal(&refusal) {
        return restoring.words(language);
    }
    if let Some(program) = away(&refusal) {
        return not_running(program, language);
    }
    if moved_away(&Refusal::Module(refusal)) {
        return text(&list::moved(language));
    }
    if not_offered(code) {
        return text(&list::update_computer(
            language,
            name(names.computer, Of::Computer),
        ));
    }
    read_refusal(
        "occipital",
        &crate::module_names::label("occipital", language),
        ReadSubject::Chat,
        code,
        true,
        Some(&chat_no_longer_kept(language)),
        language,
    )
    .unwrap_or_else(|| text(&list::views_not_running(language)))
}

/// The program that runs the chat, where Chat Views says that it isn't running
/// or isn't ready yet. Chat Views itself is fine then.
fn away(refusal: &ErrorBody) -> Option<&str> {
    let detail = refusal.detail.as_ref()?;
    let is_away = detail.get("cause")?.as_str()? == "runner_away";
    detail.get("runner")?.as_str().filter(|_| is_away)
}

/// Whether the computer explicitly said it is restoring from a backup.
pub fn held_for_restore(failure: &Failure) -> bool {
    matches!(failure, Failure::Refused { code, detail: Some(serde_json::Value::Object(detail)), .. }
        if service_answers::held_for_restore(code, detail))
}

fn computer_restore(refusal: &ErrorBody) -> bool {
    matches!(&refusal.detail, Some(serde_json::Value::Object(detail))
        if service_answers::held_for_restore(&refusal.code, detail))
}

/// What stands over the rows of a chat to which nothing new comes: which
/// program isn't running, where the chat's own entry or the `failure` of its
/// watch says so, and otherwise [`stands_still`].
pub fn over_rows(chat: Option<&Entry>, failure: Option<&Failure>, language: Language) -> String {
    let said = |refusal: ErrorBody| {
        if computer_restore(&refusal) {
            return Some(text(&list::backup_restoring(language)));
        }
        let unlocking = Unlocking::from_refusal(&refusal).map(|it| it.words(language));
        unlocking
            .or_else(|| Restoring::from_refusal(&refusal).map(|it| it.words(language)))
            .or_else(|| away(&refusal).map(|program| not_running(program, language)))
    };
    chat.and_then(trouble)
        .and_then(said)
        .or_else(|| failure.and_then(refusal).and_then(said))
        .unwrap_or_else(|| stands_still(language))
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

fn not_running(program: &str, language: Language) -> String {
    let program = plain(program, language).unwrap_or_else(|| made_of_id(program));
    text(&list::program_not_running(
        language,
        name(&program, Of::Module),
    ))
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
