//! The line under the last message: why the run stopped or what it waits for.

use super::{
    Awaits, LastRun, Naming, PersonAction, RunSpendLimit, SPEND_CHECK_UNAVAILABLE, Said, Whose,
    Zone,
};

/// What a chat says of a reply that the person stopped.
pub const WAS_STOPPED: &str = "The reply was stopped before it finished.";

/// How a run's ending reads under a chat's last message ([`LastRun::ending`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ending {
    pub tone: Tone,
    pub words: String,
    /// Words the runner, a plugin, the host or the provider wrote about a
    /// wait, which open under the line.
    pub said: Option<Said>,
}

/// What kind of ending a chat shows, which sets how it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// The run failed or was cut off.
    Failed,
    /// The run stopped before it finished: at a limit, or stopped by hand.
    Stopped,
    /// The run goes on, but waits for something or is paused.
    Waiting,
}

impl LastRun {
    /// What a chat says about this run under its last message, in words for
    /// the person, at `now`: why it ended, failed or waits. A run that says
    /// what it waits on ([`Awaits`]) is worded from that, with any words its
    /// runner, a plugin, its host or the provider wrote kept to open under
    /// the line ([`Ending::said`]); one that doesn't is
    /// worded from its state and reason. None for a run that finished as it
    /// should, one that simply goes on, and a state this app doesn't know,
    /// which it can't put in words. A line that names the computer the chat
    /// is served from calls it this computer; [`Self::ending_on`] names it.
    pub fn ending(&self, now: i64, zone: Zone) -> Option<Ending> {
        self.ending_on(now, zone, super::computer_label(None, false))
    }

    /// [`Self::ending`] for a chat that `computer` serves, by the name the
    /// person knows it by.
    pub fn ending_on(&self, now: i64, zone: Zone, computer: &str) -> Option<Ending> {
        self.ending_named(now, zone, computer, Naming::default())
    }

    /// [`Self::ending_on`] with what the app knows for the end of a run whose model
    /// can't answer any more.
    pub fn ending_named(
        &self,
        now: i64,
        zone: Zone,
        computer: &str,
        naming: Naming<'_>,
    ) -> Option<Ending> {
        if self.state == "error"
            && self
                .error
                .as_ref()
                .and_then(|error| error.provider_code.as_deref())
                == Some(SPEND_CHECK_UNAVAILABLE)
        {
            return Some(Ending {
                tone: Tone::Stopped,
                words: "Stopped: your spending couldn’t be checked.".into(),
                said: None,
            });
        }
        if let Some(ending) = self.spend_check_ending(now, zone) {
            return Some(ending);
        }
        if let Some(words) = self.model_list_stop(computer) {
            return Some(Ending {
                tone: Tone::Stopped,
                words,
                said: self
                    .awaits
                    .as_ref()
                    .and_then(|awaits| awaits.message.clone()),
            });
        }
        if let Some(ending) = self.spend_limit_ending(now, zone) {
            return Some(ending);
        }
        let Some(awaits) = &self.awaits else {
            return self.by_state(now, zone, naming);
        };
        let mut ending = self.awaiting(awaits, now, zone, naming)?;
        ending.said = awaits.message.clone();
        Some(ending)
    }

    /// Whether the run waits because it reached a spending limit, by the
    /// run's own reason or its wait's.
    fn at_spend_limit(&self) -> bool {
        self.is_open()
            && !self.at_spend_check()
            && (self.spend_limit.is_some()
                || self.reason.as_deref() == Some("spend_limit")
                || self
                    .awaits
                    .as_ref()
                    .is_some_and(|awaits| awaits.reason.as_deref() == Some("spend_limit")))
    }

    /// The limit a waiting run's line counts down to, when it names one.
    pub fn spend_limit_paused(&self) -> Option<crate::spend_pause::SpendLimit> {
        self.spend_limit
            .as_ref()
            .filter(|_| self.at_spend_limit())
            .map(RunSpendLimit::limit)
    }

    /// A spending limit pauses the run, so the line shows a wait rather
    /// than a failure.
    fn spend_limit_ending(&self, now: i64, zone: Zone) -> Option<Ending> {
        if !self.at_spend_limit() {
            return None;
        }
        let words = match &self.spend_limit {
            Some(limit) => {
                crate::spend_pause::paused(&limit.limit(), limit.card_id.is_some(), now, zone)
            }
            None => "Paused: a spending limit was reached.".into(),
        };
        Some(Ending {
            tone: Tone::Waiting,
            words,
            said: self
                .awaits
                .as_ref()
                .and_then(|awaits| awaits.message.clone()),
        })
    }

    /// The line for a run that says what it waits on. A wait the runner ends
    /// says why, when it goes on, and which try a retry is on. One the person
    /// ends says what they must do. A run that ended and that the sender may
    /// send again says when; one that ended for good reads as its state
    /// does. A wait on someone this app doesn't know says only since when,
    /// and never reads as a failure.
    fn awaiting(
        &self,
        awaits: &Awaits,
        now: i64,
        zone: Zone,
        naming: Naming<'_>,
    ) -> Option<Ending> {
        if self.retry_wait().is_some() {
            return self.retry_at(now, now).map(|(ending, _)| ending);
        }
        let waiting = |words: String| {
            Some(Ending {
                tone: Tone::Waiting,
                words,
                said: None,
            })
        };
        let next = awaits.next_ms.filter(|at| *at > now);
        let goes_on = matches!(self.state.as_str(), "active" | "paused");
        match awaits.party.as_str() {
            "nobody" => self.by_state(now, zone, naming),
            "caller" if !goes_on => {
                let ended = self.by_state(now, zone, naming);
                match (ended, next) {
                    // A line that already says what the run waits for, such
                    // as an account wait's, is kept.
                    (Some(ended), _) if ended.tone == Tone::Waiting => Some(ended),
                    (_, Some(at)) => waiting(format!(
                        "No answer yet. Sending again works from {}.",
                        moment(at, now, zone)
                    )),
                    (Some(mut ended), None) => {
                        if !ended.words.contains("Sending again") {
                            ended.words.push_str(" Sending again may work.");
                        }
                        Some(ended)
                    }
                    (None, None) => None,
                }
            }
            // What the person is asked to do, in the Alfonso phone app's
            // words.
            "person" if goes_on => waiting(match &awaits.person {
                Some(person) if person.action == "sign_in" => person.sign_in_words(),
                Some(person) if person.action == "approve" => "Waiting for your approval.".into(),
                Some(person) if person.action == "answer" => "Waiting for your answer.".into(),
                _ => "Waiting for you.".into(),
            }),
            // A tool that kept running through a restart answers later, and
            // nothing tells it from a lost one. Its own row already shows it
            // running and Stop stays offered, so no line: the Alfonso phone
            // app shows none either.
            "runner" if goes_on && awaits.reason.as_deref() == Some("tool_held") => None,
            // Waits while the runner looks for an account to use. The runner
            // asks again every few seconds, so a time would keep moving; the
            // Alfonso phone app shows the same line.
            "runner"
                if goes_on
                    && awaits.attempt.is_none()
                    && awaits
                        .reason
                        .as_deref()
                        .is_some_and(|reason| ACCOUNT_SEARCH.contains(&reason)) =>
            {
                waiting(ACCOUNT_SEARCH_LINE.into())
            }
            // Every other runner wait reads in the Alfonso phone app's words,
            // with the time the runner tries again when one is ahead. That
            // time can come well before an account's limit resets, so it is
            // never worded as the end of the wait.
            "runner" if goes_on => {
                let reason = awaits.reason.as_deref().unwrap_or_default();
                let mut words = runner_wait_words(reason, next, now, zone);
                if let Some(at) = awaits.deadline_ms.filter(|at| *at > now) {
                    words.push_str(&format!(" It gives up at {}.", moment(at, now, zone)));
                }
                waiting(words)
            }
            // A wait nobody known ends says only when it is due, as the
            // phone does: when it began tells the person nothing to do.
            _ if goes_on => waiting(match next {
                Some(at) => format!("Waiting until {}.", moment(at, now, zone)),
                None => "Waiting.".into(),
            }),
            _ => self.by_state(now, zone, naming),
        }
    }

    /// The line for a run worded from its state and reason alone.
    fn by_state(&self, now: i64, zone: Zone, naming: Naming<'_>) -> Option<Ending> {
        let reason = self.reason.as_deref();
        let (tone, words) = match self.state.as_str() {
            "active" => match reason? {
                "compaction_wait" => (Tone::Waiting, "Waiting while its context is summarized."),
                "context_ceiling_wait" => (Tone::Waiting, "Waiting for room in its context."),
                _ => return None,
            },
            // A pause the app has no words for, a held tool's included, shows
            // no line, as on the phone: a bare "Paused." says nothing the Stop
            // control beside it doesn't.
            "paused" => {
                let until = self.resume_not_before_ms.filter(|at| *at > now);
                return Some(Ending {
                    tone: Tone::Waiting,
                    said: None,
                    words: pause_words(reason?, until, now, zone)?,
                });
            }
            "max_steps" => (
                Tone::Stopped,
                "The Fonso reached its step limit, so the reply ended here.",
            ),
            "context_ceiling" => (
                Tone::Stopped,
                "The Fonso\u{2019}s context is full, so the reply ended here.",
            ),
            "cancelled" => (Tone::Stopped, WAS_STOPPED),
            "interrupted" => match reason {
                Some("runner_crash") => (
                    Tone::Failed,
                    "The Fonso\u{2019}s runner restarted during this reply, so it didn\u{2019}t \
                     finish.",
                ),
                // How stored chats of an older Model Runner name the end that
                // is the error `scope_ended` today.
                Some("scope_ended" | "scope_not_live" | "scope_parent_ended") => {
                    (Tone::Stopped, SCOPE_ENDED)
                }
                // Any other interruption, such as the host interrupting its
                // own turn (`host_interrupted`) or its process exiting
                // (`host_exited`), is not a failure of the run. It reads
                // quietly, in the phone's words.
                _ => (
                    Tone::Stopped,
                    "The reply was interrupted before it finished.",
                ),
            },
            "error" => {
                let error = self.error.as_ref();
                // A run that ended on a wait for the model's accounts didn't
                // fail: the agent's side goes on with it once they free up.
                if let Some(error) = error.filter(|error| error.is_account_limit()) {
                    return Some(error.account_limit_ending(now, zone));
                }
                if let Some(gone) = error.and_then(|error| error.model_gone()) {
                    return Some(Ending {
                        tone: Tone::Failed,
                        said: None,
                        words: format!("No answer: {}.", gone.why(Whose::Fonso, naming)),
                    });
                }
                match error.and_then(|error| error.provider_code.as_deref()) {
                    Some("account_selection_refused") => {
                        return Some(Ending {
                            tone: Tone::Waiting,
                            said: None,
                            words: "No answer yet: no account could take this turn.".into(),
                        });
                    }
                    // The account already ran as many replies as it may at
                    // once. Routing names when it has room again.
                    Some("concurrency_full") => {
                        let until = error
                            .and_then(|error| error.resets_at_ms)
                            .filter(|at| *at > now);
                        return Some(Ending {
                            tone: Tone::Waiting,
                            said: None,
                            words: match until {
                                Some(at) => format!(
                                    "No answer yet: this Fonso\u{2019}s model account is busy \
                                     with other replies. It\u{2019}s checked again at {}.",
                                    moment(at, now, zone)
                                ),
                                None => "No answer yet: this Fonso\u{2019}s model account is \
                                         busy with other replies."
                                    .into(),
                            },
                        });
                    }
                    Some(VAULT_UNAVAILABLE) => {
                        return Some(Ending {
                            tone: Tone::Failed,
                            said: None,
                            words: "No answer: the Credential Vault on the Fonso\u{2019}s \
                                    computer couldn\u{2019}t be reached."
                                .into(),
                        });
                    }
                    Some("account_selection_final") => {
                        return Some(Ending {
                            tone: Tone::Failed,
                            said: None,
                            words: match error.and_then(|e| e.cause.as_deref()) {
                                Some(crate::spend_pause::PLACEMENT_CHANGED) => crate::spend_pause::DIFFERENT_COST_END,
                                _ => "No answer: none of the Fonso\u{2019}s accounts can take this turn.",
                            }.into(),
                        });
                    }
                    // The provider refused before any work, so nothing was
                    // billed; sending again fails the same way until the
                    // account has credit or the Alfonso uses another key.
                    // `insufficient_quota` is the same cause under its older
                    // name, in errors recorded before the contract renamed it.
                    Some("billing_exhausted" | "insufficient_quota") => {
                        return Some(Ending {
                            tone: Tone::Failed,
                            said: None,
                            words: "No answer: the Fonso\u{2019}s account is out of credit.".into(),
                        });
                    }
                    // An attached picture or file was bigger than the
                    // model takes. The runner has the limit, but neither it
                    // nor the provider's message reaches the app, so the
                    // line says only what happened.
                    Some("media_limit_exceeded") => {
                        return Some(Ending {
                            tone: Tone::Failed,
                            said: None,
                            words: MEDIA_LIMIT.into(),
                        });
                    }
                    // The runner reached something, but its certificate didn't
                    // hold, so nothing was sent. The runner may be on another
                    // computer than the person, so each names the Fonso's.
                    Some(code @ ("tls_untrusted" | "tls_expired" | "tls_wrong_host")) => {
                        return Some(Ending {
                            tone: Tone::Failed,
                            said: None,
                            words: match code {
                                "tls_untrusted" => UNTRUSTED,
                                "tls_expired" => EXPIRED,
                                _ => WRONG_HOST,
                            }
                            .into(),
                        });
                    }
                    // The proxy set on the runner's computer stood in the way,
                    // so the request never reached the provider.
                    Some(
                        code @ ("proxy_unreachable" | "proxy_refused" | "proxy_wants_sign_in"),
                    ) => {
                        return Some(Ending {
                            tone: Tone::Failed,
                            said: None,
                            words: match code {
                                "proxy_unreachable" => PROXY_UNREACHABLE,
                                "proxy_refused" => PROXY_REFUSED,
                                _ => PROXY_WANTS_SIGN_IN,
                            }
                            .into(),
                        });
                    }
                    // This is a limit on work already under way, not a
                    // refused request. The reply carries no duration.
                    Some("reasoning_deadline") => {
                        return Some(Ending {
                            tone: Tone::Stopped,
                            said: None,
                            words: "The reply stopped: the model reached its time limit.".into(),
                        });
                    }
                    // A part of CortexKit has to check each message before
                    // the model gets it, and couldn't. The runner doesn't
                    // say which part it is or why.
                    Some(NOT_CHECKED) => {
                        return Some(Ending {
                            tone: Tone::Failed,
                            said: None,
                            words:
                                "No answer: a part of CortexKit couldn\u{2019}t check your message."
                                    .into(),
                        });
                    }
                    // The chat's link to the service that says what its tools
                    // may do ended, and didn't come back within a minute:
                    // a move that was called off, a project whose folders
                    // changed, a chat that was closed. No provider is at
                    // fault, and a new message starts a new turn.
                    Some("scope_ended") => {
                        return Some(Ending {
                            tone: Tone::Stopped,
                            said: None,
                            words: SCOPE_ENDED.into(),
                        });
                    }
                    // The runner stopped these two itself, so they read
                    // quietly like a run that stopped at its step limit.
                    Some("output_limit") => {
                        return Some(Ending {
                            tone: Tone::Stopped,
                            said: None,
                            words: "The reply stopped: the model hit its output limit three times \
                                    in a row."
                                .into(),
                        });
                    }
                    Some("tool_loop") => {
                        return Some(Ending {
                            tone: Tone::Stopped,
                            said: None,
                            words: "The reply stopped: the Fonso kept repeating the same action \
                                    with the same result."
                                .into(),
                        });
                    }
                    _ => {}
                }
                let code = error.and_then(|error| error.provider_code.as_deref());
                // A sign-in error names no computer because the agent may be
                // running on a computer whose name isn't known here.
                let words = match error.map(|error| error.class.as_str()) {
                    // `permanent` says only that trying again won't help. The
                    // line names the provider just where the provider did
                    // stop the request: one of the codes for a provider's
                    // own refusal. Any other code is a stop on our side (the
                    // host's policy, routing, a hook, a changed account) or a
                    // cause newer than this app, and an error with no code
                    // doesn't say who stopped it: a runner that ends a run
                    // itself, such as after a restart, may send none.
                    // Blaming the provider for those would be untrue, so they
                    // read plainly, as on the phone.
                    Some("permanent") => match code {
                        Some(code) if PROVIDER_STOPPED.contains(&code) => {
                            "The model\u{2019}s provider refused the request."
                        }
                        _ => PLAIN_FAILURE,
                    },
                    Some("transient") => TEMPORARY_FAILURE,
                    Some("auth_required") => {
                        "The model\u{2019}s provider needs you to sign in again."
                    }
                    Some("provider_unavailable") => {
                        let until = error
                            .and_then(|error| error.resets_at_ms)
                            .filter(|at| *at > now);
                        return Some(Ending {
                            tone: Tone::Failed,
                            said: None,
                            words: match until {
                                Some(at) => format!(
                                    "The model\u{2019}s provider isn\u{2019}t available until {}.",
                                    moment(at, now, zone)
                                ),
                                None => "The model\u{2019}s provider isn\u{2019}t available right \
                                         now."
                                    .into(),
                            },
                        });
                    }
                    Some("context_overflow") => {
                        "The reply didn\u{2019}t fit in the Fonso\u{2019}s context."
                    }
                    Some("compaction") => {
                        "The Fonso couldn\u{2019}t make room in its context, so the reply never \
                         started."
                    }
                    _ => PLAIN_FAILURE,
                };
                (Tone::Failed, words)
            }
            _ => return None,
        };
        Some(Ending {
            tone,
            words: words.into(),
            said: None,
        })
    }
}

/// The line for a failed reply when nothing more exact can truthfully be
/// said: a stop on our side, a cause newer than this app, or a kind of error
/// it doesn't know.
pub(super) const PLAIN_FAILURE: &str = "The reply stopped because of an error.";

/// The line for a reply stopped by an error that can pass by itself, when
/// nothing more exact is known.
pub(super) const TEMPORARY_FAILURE: &str = "A temporary error stopped the reply.";

/// The line for a reply stopped by an attachment the model can't take, the
/// same on the phone.
pub const MEDIA_LIMIT: &str = "The reply stopped: an attachment is more than this model can take.";

/// The lines for a connection to the model's provider whose certificate
/// nobody known had signed, had run out, or belonged to another name. Each
/// says what usually causes it, the same on the phones.
const UNTRUSTED: &str = "No answer: the connection to the model\u{2019}s provider isn\u{2019}t \
                         trusted. A company network or an antivirus program may be inspecting it.";
const EXPIRED: &str = "No answer: the certificate on the connection to the model\u{2019}s \
                       provider has expired. Check the date and time of the Fonso\u{2019}s \
                       computer.";
const WRONG_HOST: &str = "No answer: something else answered in place of the model\u{2019}s \
                          provider. Check the network of the Fonso\u{2019}s computer, for \
                          example for a sign-in page.";

/// A turn that couldn't go on because its chat's link to CortexKit ended, the
/// same on the phones.
const SCOPE_ENDED: &str = "The reply stopped because this chat\u{2019}s connection to CortexKit \
                           ended. Send a message to go on.";

/// The lines for a request that the proxy of the runner's computer didn't
/// answer, didn't let through, or wants a sign-in for (runner contract
/// 0.10.72). Each says who can change it, the same on the phones.
const PROXY_UNREACHABLE: &str = "No answer: the proxy of the Fonso\u{2019}s computer \
                                 doesn\u{2019}t answer. Check the network of that computer, or \
                                 its proxy settings.";
const PROXY_REFUSED: &str = "No answer: the proxy of the Fonso\u{2019}s computer doesn\u{2019}t \
                             let it reach the model\u{2019}s provider. Whoever runs that network \
                             can allow it.";
const PROXY_WANTS_SIGN_IN: &str = "No answer: the proxy of the Fonso\u{2019}s computer wants a \
                                   sign-in. Add it to the proxy settings of that computer.";

/// The error codes of runner contract 0.10.2 under which the model's provider
/// itself stopped the request: it refused or failed, its content policy
/// ended the reply, it ended the account's access, or one of its own limits
/// (output ceiling, response deadline, context window) did.
const PROVIDER_STOPPED: [&str; 9] = [
    "provider_error",
    "cyber_policy",
    "bio_policy",
    "misalignment_policy_violation",
    "content_filter",
    "access_terminated_error",
    "output_ceiling",
    "response_deadline",
    "context_overflow",
];

/// Runner wait reasons that mean it is still finding an account the run can
/// use: every allowed account is at its limit, it is reading how much is
/// left, the choice is on hold, or routing has none to give yet.
pub(super) const ACCOUNT_SEARCH: [&str; 4] = [
    "account_free",
    "quota_reading",
    "routing_hold",
    "account_selection_unavailable",
];

impl PersonAction {
    /// A run and a queued message can both be waiting for this action.
    /// Signing in again cannot fix a key that the provider rejected.
    pub(super) fn sign_in_words(&self) -> String {
        if self.cause.as_deref() == Some("key_refused") {
            "The provider refused the key. Check it in Sign-ins & keys.".into()
        } else {
            sign_in_words(self.on.as_deref())
        }
    }
}

pub(super) fn sign_in_words(on: Option<&str>) -> String {
    match on.filter(|label| !label.trim().is_empty()) {
        Some(on) => format!("Waiting for you to sign in to \u{201c}{on}\u{201d}."),
        None => "Waiting for you to sign in to the model\u{2019}s provider.".into(),
    }
}

/// A runner can check the account before its limit resets. The check is
/// not a promise that a queued message or paused reply will start then.
pub(super) fn account_words(next: Option<i64>, now: i64, zone: Zone) -> String {
    match next.filter(|at| *at > now) {
        Some(at) => format!(
            "Waiting for the Fonso\u{2019}s account. Trying again at {}.",
            moment(at, now, zone)
        ),
        None => "Waiting for the Fonso\u{2019}s account.".into(),
    }
}

/// The line for a run paused for one of the reasons the Alfonso phone app
/// words on its own, in its words: on its account's limit (with the time the
/// runner tries again, when one is ahead), on the person signing in, or on
/// its runner restarting. None for any other reason.
fn pause_words(reason: &str, next: Option<i64>, now: i64, zone: Zone) -> Option<String> {
    Some(match reason {
        "account_limit" => account_words(next, now, zone),
        "auth_required" => sign_in_words(None),
        "restart" => "Waiting for the Fonso\u{2019}s runner to restart.".into(),
        _ => return None,
    })
}

/// The line for those waits, the same on the phone.
pub const ACCOUNT_SEARCH_LINE: &str = "Waiting for one of the Fonso\u{2019}s accounts\u{2026}";

/// The runner's code for a message that a part of CortexKit has to check
/// first, and couldn't.
pub const NOT_CHECKED: &str = "pre_user_unavailable";

/// The runner's code while the Credential Vault of the Fonso's computer can't
/// be reached: for the wait, and for the end when it stayed away.
pub const VAULT_UNAVAILABLE: &str = "credential_vault_unavailable";

/// The line for a run the runner holds, by its reason, in the Alfonso phone
/// app's words, with `next` (when ahead) as the time it tries again.
fn runner_wait_words(reason: &str, next: Option<i64>, now: i64, zone: Zone) -> String {
    if let Some(words) = pause_words(reason, next, now, zone) {
        return words;
    }
    let at = next.map(|at| moment(at, now, zone));
    match (reason, at) {
        ("concurrency_full", Some(at)) => format!(
            "Waiting for the Fonso\u{2019}s account, which is busy with other replies. Trying \
             again at {at}."
        ),
        ("concurrency_full", None) => {
            "Waiting for the Fonso\u{2019}s account, which is busy with other replies.".into()
        }
        ("provider_retry" | "server_busy" | "rate_limited", Some(at)) => {
            format!("Waiting to try again at {at}.")
        }
        ("provider_retry" | "server_busy" | "rate_limited", None) => "Waiting to try again.".into(),
        // Names the computer, because a person who reads this on a phone would
        // take "the network" for the phone's own. Nobody knows when it ends.
        ("no_network", _) => {
            "The Fonso\u{2019}s computer has no internet right now. It continues by itself.".into()
        }
        (VAULT_UNAVAILABLE, _) => {
            "The Credential Vault on the Fonso\u{2019}s computer can\u{2019}t be reached right \
             now. It continues by itself."
                .into()
        }
        ("compaction_wait", _) => "Making room in the Fonso\u{2019}s context\u{2026}".into(),
        ("context_ceiling_wait", _) => {
            "Waiting for room in the Fonso\u{2019}s context\u{2026}".into()
        }
        (_, Some(at)) => format!("The Fonso is waiting and continues by itself at {at}."),
        (_, None) => "The Fonso is waiting and continues by itself.".into(),
    }
}

/// A time later than `now`: its time of day when it falls on the same day,
/// otherwise its day and time of day, such as "6 Nov 14:00".
pub(super) fn moment(at: i64, now: i64, zone: Zone) -> String {
    let day = |ms| crate::clock::day(ms, zone);
    let clock = |ms| crate::clock::clock(ms, zone);
    if day(at) == day(now) {
        clock(at)
    } else {
        format!("{} {}", day(at), clock(at))
    }
}

#[cfg(test)]
#[path = "../../tests/unit/transcript/ending/tests.rs"]
mod tests;
