//! Deadlines and retry intervals measured on the caller’s steady clock.

use crate::Millis;

pub(crate) const SECOND: Millis = 1_000;
pub(crate) const MINUTE: Millis = 60 * SECOND;
pub(crate) const DAY: Millis = 24 * 60 * MINUTE;

pub(crate) const FIRST_PAUSE: Millis = SECOND;

/// **Rule.** An owed thing gets so long for one send.
pub(crate) const OWED_SEND: Millis = 30 * SECOND;

/// **Rule.** After an owed thing whose answer was lost, the owed things of this computer rest for so long. It doubles
/// each time up to [`LONGEST_REST`], and a new session ends it.
pub(crate) const FIRST_REST: Millis = 5 * SECOND;

/// **Rule.** See [`FIRST_REST`].
pub(crate) const LONGEST_REST: Millis = 5 * MINUTE;

/// **Rule.** For so long after the moment that the envelope of a yes names, its vault surely takes it, and surely remembers
/// what it has said to it. The vault itself counts 120 seconds by its own clock. The rest is for a clock that isn't quite
/// right, and for the time that a call takes.
pub(crate) const WINDOW: Millis = 100 * SECOND;

/// **Rule.** What a vault does at the end of a request may already have happened so long before that end, because the phone's
/// idea of its clock isn't quite right.
pub(crate) const CLOCKS_DIFFER: Millis = 20 * SECOND;

/// **Rule.** A yes gets so long for one send to its vault.
pub(crate) const VAULT_SEND: Millis = 20 * SECOND;

/// **Rule.** The longest pause before the same bytes go to a vault once more, or to a card whose vault has granted them. The
/// first is [`FIRST_PAUSE`], and it doubles each time.
pub(crate) const LONGEST_VAULT_PAUSE: Millis = 15 * SECOND;

/// **Rule.** The pause when the [`WINDOW`] is over. The answer isn't going to be another one soon.
pub(crate) const PAUSE_AFTER_THE_WINDOW: Millis = 30 * SECOND;

/// **Guard.** A yes doesn't wait longer for the phone to register at a vault.
pub(crate) const REGISTERING: Millis = 30 * SECOND;

/// **Guard.** The storage has written or deleted the line of a yes after this time, or it never says so.
pub(crate) const STORING: Millis = MINUTE;

/// **Guard.** The lines of a last start are known after this time, or a yes doesn't wait for them any longer.
pub(crate) const FINDING: Millis = 30 * SECOND;

/// **Rule.** So long after the end of a request, its card still hears that the vault has granted it. The clocks may differ.
pub(crate) const CARD_LIFE: Millis = 60 * MINUTE;

/// **Guard.** A change of this crate counts as lost when its end isn't reported so long after its time was over. The
/// library reports it at the end of its time, and later only while an answer is still arriving, for example over a weak network.
pub(crate) const REPORT: Millis = 30 * SECOND;

/// The wait after so many tries that led to nothing: `first`, then twice as long each time, up to `longest`.
pub(crate) fn growing(first: Millis, longest: Millis, tries: u32) -> Millis {
    (first << tries.saturating_sub(1).min(16)).min(longest)
}
