//! Why a request failed, what that means for the chat, and in which words the
//! person reads it.

use chat_words::{Language, Of, facts, name, text};

use crate::transcript::{NotReadable, archived_chat_id};
use subc_protocol::ErrorBody;

/// Why a request or a watch failed, as far as these rules tell failures
/// apart. The app makes it from its connection's own error.
#[derive(Clone, Debug)]
pub enum Refusal {
    /// The service's own answer.
    Module(ErrorBody),
    /// The way to the service went away. For a page, the person reads these
    /// words; for a watch, only the log gets them.
    RouteDead(String),
    /// Anything else, in words for the person, though some failures are only
    /// logged with them.
    Other(String),
}

/// A chat is no longer held by the service that ran it.
pub fn chat_no_longer_kept(language: Language) -> String {
    text(&facts::chat_not_kept(language))
}

/// What a failed read or watch says about a chat that no app may read. `op`
/// is what was asked, by its name on the wire.
pub fn not_readable(op: &'static str, refusal: &Refusal) -> Option<NotReadable> {
    let Refusal::Module(refusal) = refusal else {
        return None;
    };
    if let Some(archive) = archived_chat_id(refusal) {
        return Some(NotReadable {
            op,
            message: refusal.message.clone(),
            archive: Some(archive.into()),
        });
    }
    NotReadable::from_code(op, &refusal.code, &refusal.message)
}

/// Whether a read was refused because the chat's agent lives on another
/// computer now (`phone-reader-read-moved-v1`): the runner here let the chat
/// go, so reading it here fails the same way until the agent moves back.
pub fn moved_away(refusal: &Refusal) -> bool {
    matches!(refusal, Refusal::Module(refusal) if refusal.code == "session_held_elsewhere")
}

/// Whether a refusal `code` says that the module, or CortexKit's service,
/// doesn't offer the operation at all: an older version than the app's call
/// needs, rather than a refusal of what the call asked for. The modules have
/// no one code for it. These are the codes any of them uses, and
/// `unsupported_op` is the client library's own for a service that is too
/// old. Everything in the app that tells this apart asks here.
pub fn not_offered(code: &str) -> bool {
    matches!(
        code,
        "unknown_method"
            | "unknown_op"
            | "unknown_operation"
            | "unsupported_operation"
            | "unsupported_method"
            | "unsupported_request"
            | "method_not_found"
            | "unsupported_op"
    )
}

/// What a service was asked to read.
pub enum ReadSubject<'a> {
    /// The chat open in the app.
    Chat,
    /// An item whose display name comes from outside the sentence.
    Named(&'a str),
}

/// Words for a read of `what` that the module `module_id`, called `who` in
/// front of the person, answered with the refusal `code`. Only promise
/// another attempt if the caller will make one without a press: `retries`.
/// `gone` replaces the sentence for something the module no longer has.
///
/// `None` when the module is restarting, which an app may know more about.
pub fn read_refusal(
    module_id: &str,
    who: &str,
    what: ReadSubject<'_>,
    code: &str,
    retries: bool,
    gone: Option<&str>,
    language: Language,
) -> Option<String> {
    let subject = || match what {
        ReadSubject::Chat => None,
        ReadSubject::Named(what) => Some(name(what, Of::Other)),
    };
    let service = || name(who, Of::Module);
    Some(match code {
        // The daemon can also refuse an existing route while its module restarts.
        "module_reloading" | "module_warming" => return None,
        // These replies say the app lacks admission, permission or a required identity.
        _ if matches!(
            code,
            "forbidden"
                | "not_admitted"
                | "permission_denied"
                | "unauthorized"
                | "operator_carrier_required"
        ) || code.ends_with("_required")
            || code.ends_with("_not_admitted") =>
        {
            text(&facts::read_refused_permission(language, subject()))
        }
        // Check operation names before `unknown_`: the call isn't offered,
        // rather than the item it asks for being gone.
        _ if not_offered(code) => text(&facts::read_refused_unsupported(
            language,
            subject(),
            service(),
        )),
        // The module understood the read but no longer recognises the item.
        _ if matches!(
            code,
            "not_found" | "unknown_session" | "session_unknown" | "session_released"
        ) || code.starts_with("unknown_")
            || code.ends_with("_unknown")
            || code.ends_with("_not_found") =>
        {
            gone.map_or_else(
                || text(&facts::read_refused_gone(language, subject(), service())),
                str::to_owned,
            )
        }
        // A temporary refusal can clear. Prefrontal's store is already retried
        // within the call's deadline, before it hands back a refusal.
        "busy"
        | "transient"
        | "provider_unavailable"
        | "unavailable"
        | "rate_limited"
        | "store_busy"
            if retries
                && (code != "store_busy"
                    || !matches!(module_id, "prefrontal" | "prefrontal-core")) =>
        {
            text(&facts::read_refused_busy(language, service()))
        }
        _ => text(&facts::read_refused_other(language, subject(), service())),
    })
}
