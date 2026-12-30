//! Every span of time in this crate.
//!
//! A **rule** decides what a person sees or what the services allow, and may be changed for that. A **guard** only ends
//! the wait for something that never answers. In a world that works it's never reached.

use crate::events::Millis;

pub(crate) const SECOND: Millis = 1_000;
pub(crate) const MINUTE: Millis = 60 * SECOND;
pub(crate) const HOUR: Millis = 60 * MINUTE;
pub(crate) const DAY: Millis = 24 * HOUR;

/// **Rule.** A message that waits looks like one on its way for so long, so that a short drop never shows.
pub(crate) const QUIET: Millis = 6 * SECOND;

/// **Rule.** With a session, the next try comes so long after one that surely didn't run or whose answer was lost. When
/// only the service on the computer starts anew, the session stays, and nothing else would ever say that it's back.
pub(crate) const NEXT_TRY: Millis = 5 * SECOND;

/// **Rule.** After so many of these in a row, which is about a minute, the pause becomes [`LATER_TRY`]. A service that
/// starts anew is back by then. For one that stays away, each try costs a write before it and one after.
pub(crate) const QUICK_TRIES: u32 = 12;

/// **Rule.** See [`QUICK_TRIES`]. A new session, another address and the person's "Try now" don't wait for it.
pub(crate) const LATER_TRY: Millis = 30 * SECOND;

/// **Rule.** The least pause after a refusal that passes, also when it names a shorter one.
pub(crate) const AFTER_REFUSAL: Millis = 30 * SECOND;

/// **Rule.** So long after its first refusal a message stops, if it's refused again and again.
pub(crate) const REFUSALS: Millis = 10 * MINUTE;

/// **Rule, given by the service.** A message that may have arrived is repeated for so long after the first such try. The
/// service remembers an id for 48 hours, and an hour is left for clocks that disagree.
pub(crate) const REPEATS: Millis = 47 * HOUR;

/// **Rule.** A message that surely never left its phone waits for so long. A computer that is switched off on Friday and
/// on again on Monday still gets it.
pub(crate) const UNSENT: Millis = 7 * DAY;

/// **Rule.** So often a waiting message brings its files anew when the computer doesn't have the uploads any more. A computer
/// that always loses them would otherwise get the same photo for days.
pub(crate) const FILES_ANEW: u32 = 3;

/// **Rule.** So long the messages for a Fonso wait when its move isn't confirmed and they still can't follow it.
pub(crate) const MOVE: Millis = 30 * MINUTE;

/// **Rule.** The words of a message that was taken stay for so long if no chat ever shows it.
pub(crate) const TAKEN: Millis = 30 * DAY;

/// **Rule.** The bare id stays for so long after its words, so that a command that comes twice does nothing the second
/// time.
pub(crate) const BARE_ID: Millis = 48 * HOUR;

/// **Rule.** The same for a message that its chat can list as undelivered. The computer never drops such an entry because of its
/// age: it stands there on all devices until somebody takes it back, and whoever shows the chat does that by this id. Without
/// the id, a message that was sent again long ago would be offered for sending once more. The chat is taken to be opened within
/// this time.
pub(crate) const LISTED_ID: Millis = LONGEST;

/// **Rule.** So long the app tries to ask for a message that waits at its computer, if no call has surely run. Then the person
/// hears that it didn't work, and can try again.
pub(crate) const TAKE_BACK: Millis = 30 * SECOND;

/// **Rule, given by the service.** So many messages can be named in one call that takes them back.
pub(crate) const MOST_IDS: usize = 100;

/// **Rule, given by the service.** So long after the first call the app goes on asking whether the computer has given a message
/// back. The computer remembers that for 48 hours, and an hour is left for clocks that disagree.
pub(crate) const WISH: Millis = 47 * HOUR;

/// **Rule, given by the service.** A room lists a refused post for 24 hours, and an hour is left for clocks that disagree. So
/// within this time, whatever has left the list has arrived.
pub(crate) const ROOM_LISTS_ENDED: Millis = 23 * HOUR;

/// **Rule.** A room that only shows what is newer than a taken post by more than this has that post in the part
/// that isn't shown. The computer writes its own time, so the clocks get a minute.
pub(crate) const CLOCKS_DIFFER: Millis = MINUTE;

/// **Rule.** Changes that nobody would miss, such as words that aren't needed any more, wait so long for another write to
/// join. A write costs a cheap phone up to 50 ms.
pub(crate) const TIDY: Millis = 5 * MINUTE;

/// **Rule.** When the time of day has moved by more than this against the clock that only runs forward, somebody has set
/// it, and what is kept gets the new times.
pub(crate) const CLOCK_WAS_SET: Millis = MINUTE;

/// **Guard.** The library ends every request by its own deadline of 30 seconds, but the request may have to wait for
/// others before it leaves.
pub(crate) const ANSWER: Millis = 5 * MINUTE;

/// So long after the press on "Send again" the request may still leave for the first time. If the app was closed in between and the
/// computer doesn't offer it again until then, the refused message is offered as it was before the press.
pub(crate) const RETRY_LEAVES: Millis = 5 * MINUTE;

/// So long a retry whose answer got lost holds back the later messages of its chat while the computer doesn't offer to
/// look for the receipt. It only does that while somebody has the chat open.
pub(crate) const RETRY_HOLDS: Millis = MINUTE;

/// **Guard.** No span in a record is longer than this, whatever its bytes say.
pub(crate) const LONGEST: Millis = 60 * DAY;
