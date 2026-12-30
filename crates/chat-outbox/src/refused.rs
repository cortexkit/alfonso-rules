//! A message that is refused for now: when it goes again, and when that has gone on for long enough.

use serde::{Deserialize, Serialize};

use crate::answer::{Again, Stop};
use crate::causes::Causes;
use crate::events::{Millis, Now};
use crate::limits::{AFTER_REFUSAL, REFUSALS};
use crate::names::Door;
use crate::shown::ForNow;
use crate::turn::Ending;

/// A refusal that can pass, as the computer has said it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Passing {
    pub by: ForNow,
    pub code: String,
    pub causes: Option<Causes>,
    pub account_reset_at_ms: Option<Millis>,
    /// How long the computer wants to be left alone.
    pub named: Option<Millis>,
}

impl Passing {
    pub fn new(by: ForNow, code: String, named: Option<Millis>) -> Self {
        Self {
            by,
            code,
            causes: None,
            account_reset_at_ms: None,
            named,
        }
    }
}

/// What is kept of the refusals of one message at one door.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Refused {
    pub by: ForNow,
    pub code: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub causes: Option<Causes>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_reset_at_ms: Option<Millis>,
    /// The computer that refuses is behind this door. Another one hasn't said anything yet.
    pub door: Door,
    /// The next try isn't before this.
    pub next: Ending,
    /// The computer has named that time, so not even the person can go before it.
    pub is_named: bool,
    /// Then the message has been refused for long enough. `None` when the app goes on until the reason is over.
    pub ends: Option<Ending>,
    /// What the Fonso answered with at that time, as the app has said it. For a refusal that is about the model's accounts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The refusal isn't the last that is known of the computer: it was away since, or something else went wrong, or the
    /// app has started. Then the message isn't stopped before the computer has refused it once more. So a message whose
    /// ten minutes were over while the app was closed gets one more try, and a clock that was set forward meanwhile
    /// stops nothing.
    #[serde(skip, default = "yes")]
    pub is_old: bool,
}

fn yes() -> bool {
    true
}

impl Refused {
    pub fn first(passing: Passing, door: Door, now: Now) -> Self {
        Self {
            next: Ending::after(wait(&passing), now),
            ends: first_end(&passing, now),
            model: None,
            is_named: is_named(&passing),
            by: passing.by,
            code: passing.code,
            causes: passing.causes,
            account_reset_at_ms: passing.account_reset_at_ms,
            door,
            is_old: false,
        }
    }

    /// Takes in another refusal. The end stays where the first one has put it, except when this one names a time that is
    /// further away than the ten minutes and past that end, such as a limit that ends in three hours.
    ///
    /// Otherwise a computer that says "in 30 seconds" each time would keep the message trying for ever: each answer
    /// comes a moment after its try, so the last one before the end always names a time just past it.
    ///
    /// Nothing counts while it's a reason without an end. When another one comes after it, that one is the first.
    pub fn again(&mut self, passing: Passing, now: Now) {
        let wait = wait(&passing);
        self.next = Ending::after(wait, now);
        self.is_named = is_named(&passing);
        self.ends = match self.ends {
            Some(ends) if !passing.by.has_no_end() => {
                let is_past_it = wait > REFUSALS && self.next.steady > ends.steady;
                Some(if self.is_named && is_past_it {
                    Ending::after(wait.saturating_add(REFUSALS), now)
                } else {
                    ends
                })
            }
            _ => first_end(&passing, now),
        };
        self.by = passing.by;
        self.code = passing.code;
        self.causes = passing.causes;
        self.account_reset_at_ms = passing.account_reset_at_ms;
        self.is_old = false;
    }

    /// How the message stops when the app has tried for long enough. `until` is the time that the computer has named, if it's still to
    /// come.
    pub fn stops(&self, until: Option<Millis>) -> Stop {
        Stop {
            why: self.by.clone().stopped(until),
            code: Some(self.code.clone()),
            causes: self.causes.clone(),
            account_reset_at_ms: self.account_reset_at_ms,
            again: Again::SameId,
            is_final: false,
        }
    }

    pub fn endings(&mut self) -> impl Iterator<Item = &mut Ending> {
        std::iter::once(&mut self.next).chain(&mut self.ends)
    }

    /// The reason may be over, so if it's one without an end, the next try is due now.
    pub fn may_be_over(&mut self, now: Now) {
        if self.by.has_no_end() {
            self.next.steady = now.steady;
        }
    }
}

/// Whether the next try has to respect the time that the computer has named. Nobody can say when a vault is opened or a chat
/// is back, so for such a reason that time is only a pace.
fn is_named(passing: &Passing) -> bool {
    passing.named.is_some() && !passing.by.has_no_end()
}

fn first_end(passing: &Passing, now: Now) -> Option<Ending> {
    let counts_from = passing.named.map_or(0, |_| wait(passing));
    let ends = Ending::after(counts_from.saturating_add(REFUSALS), now);
    (!passing.by.has_no_end()).then_some(ends)
}

fn wait(passing: &Passing) -> Millis {
    passing.named.unwrap_or(0).max(AFTER_REFUSAL)
}
