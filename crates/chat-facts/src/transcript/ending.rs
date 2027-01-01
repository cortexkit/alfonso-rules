//! The line under the last message: why the run stopped or what it waits for.

use chat_words::{Filling, Language, Of, facts, text, times};

use super::{
    Awaits, LastRun, Naming, PersonAction, RunError, RunSpendLimit, Said, Zone,
    is_spending_unchecked,
};

/// What a chat says of a reply that the person stopped.
pub fn was_stopped(language: Language) -> String {
    text(&facts::reply_was_stopped(language))
}

/// How a run's ending reads under a chat's last message ([`LastRun::ending`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ending {
    /// True only when the line tells of a cancellation, not for other kinds of stop.
    pub cancelled: bool,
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
    pub fn ending(&self, now: i64, zone: Zone, language: Language) -> Option<Ending> {
        self.ending_on(
            now,
            zone,
            &super::computer_label(None, false, language),
            language,
        )
    }

    /// [`Self::ending`] for a chat that `computer` serves, by the name the
    /// person knows it by.
    pub fn ending_on(
        &self,
        now: i64,
        zone: Zone,
        computer: &str,
        language: Language,
    ) -> Option<Ending> {
        self.ending_named(now, zone, computer, Naming::default(), language)
    }

    /// [`Self::ending_on`] with what the app knows for the end of a run whose model
    /// can't answer any more, or not with the chosen effort.
    pub fn ending_named(
        &self,
        now: i64,
        zone: Zone,
        computer: &str,
        naming: Naming<'_>,
        language: Language,
    ) -> Option<Ending> {
        self.ending_saved(now, zone, computer, naming, &|_| None, language)
    }

    /// [`Self::ending_named`] with `saved`, which gives what the person calls a
    /// saved key or account, by its id. A run paused at the limit of one names it
    /// then. Nothing else is looked up.
    pub fn ending_saved(
        &self,
        now: i64,
        zone: Zone,
        computer: &str,
        naming: Naming<'_>,
        saved: &dyn Fn(&str) -> Option<String>,
        language: Language,
    ) -> Option<Ending> {
        // Looked at before what the run awaits: the same effort is refused again,
        // so the line never says that the message is sent once more.
        if let Some(words) = self.effort_unavailable_words(naming, language) {
            return Some(Ending {
                cancelled: false,
                tone: Tone::Failed,
                words,
                said: self
                    .awaits
                    .as_ref()
                    .and_then(|awaits| awaits.message.clone()),
            });
        }
        if self.state == "error"
            && is_spending_unchecked(
                self.error
                    .as_ref()
                    .and_then(|error| error.provider_code.as_deref()),
            )
        {
            return Some(Ending {
                cancelled: false,
                tone: Tone::Stopped,
                words: text(&facts::run_spending_unchecked(language)),
                said: None,
            });
        }
        if let Some(ending) = self
            .spend_check_ending(now, zone, language)
            .or_else(|| self.unsettled_ending(language))
        {
            return Some(ending);
        }
        if let Some(words) = self.model_list_stop(computer, language) {
            return Some(Ending {
                cancelled: false,
                tone: Tone::Stopped,
                words,
                said: self
                    .awaits
                    .as_ref()
                    .and_then(|awaits| awaits.message.clone()),
            });
        }
        if let Some(ending) = self.spend_limit_ending(now, zone, saved, language) {
            return Some(ending);
        }
        let Some(awaits) = &self.awaits else {
            return self.by_state(now, zone, naming, language);
        };
        let mut ending = self.awaiting(awaits, now, zone, naming, language)?;
        ending.said = awaits.message.clone();
        Some(ending)
    }

    /// Whether the run waits because it reached a spending limit, by the
    /// run's own reason or its wait's.
    pub(super) fn at_spend_limit(&self) -> bool {
        self.is_open()
            && !self.at_spend_check()
            && !self.at_unsettled_spending()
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
    fn spend_limit_ending(
        &self,
        now: i64,
        zone: Zone,
        saved: &dyn Fn(&str) -> Option<String>,
        language: Language,
    ) -> Option<Ending> {
        if !self.at_spend_limit() {
            return None;
        }
        let words = match &self.spend_limit {
            Some(limit) => {
                let is_sign_in = limit.scope == crate::spend_pause::SIGN_IN;
                let id = limit.id.as_deref().filter(|_| is_sign_in);
                crate::spend_pause::paused_named(
                    &limit.limit(),
                    limit.card_id.is_some(),
                    now,
                    zone,
                    id.and_then(saved).as_deref(),
                    language,
                )
            }
            None => text(&facts::run_spending_paused(language)),
        };
        Some(Ending {
            cancelled: false,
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
        language: Language,
    ) -> Option<Ending> {
        if self.retry_wait().is_some() {
            return self.retry_at(now, now, language).map(|(ending, _)| ending);
        }
        let waiting = |words: String| {
            Some(Ending {
                cancelled: false,
                tone: Tone::Waiting,
                words,
                said: None,
            })
        };
        let next = awaits.next_ms.filter(|at| *at > now);
        let goes_on = matches!(self.state.as_str(), "active" | "paused");
        match awaits.party.as_str() {
            "nobody" => self.by_state(now, zone, naming, language),
            "caller" if !goes_on => {
                let ended = self.by_state(now, zone, naming, language);
                match (ended, next) {
                    // A line that already says what the run waits for, such
                    // as an account wait's, is kept.
                    (Some(ended), _) if ended.tone == Tone::Waiting => Some(ended),
                    (_, Some(at)) => waiting(text(&facts::run_sending_again_after(
                        language,
                        at_time(at, now, zone, language),
                    ))),
                    (Some(mut ended), None) => {
                        ended.words.push(' ');
                        ended
                            .words
                            .push_str(&text(&facts::run_sending_again(language)));
                        Some(ended)
                    }
                    (None, None) => None,
                }
            }
            // What the person is asked to do, in the Alfonso phone app's
            // words.
            "person" if goes_on => waiting(match &awaits.person {
                Some(person) if person.action == "sign_in" => person.sign_in_words(language),
                Some(person) if person.action == "approve" => {
                    text(&facts::run_wait_approval(language))
                }
                Some(person) if person.action == "answer" => {
                    text(&facts::run_wait_answer(language))
                }
                _ => text(&facts::run_wait_person(language)),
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
                let mut words = account_search_line(language);
                if let Some(reset) = self.account_limit_reset() {
                    reset.append_to(&mut words, now, zone, language);
                }
                waiting(words)
            }
            // Every other runner wait reads in the Alfonso phone app's words,
            // with the time the runner tries again when one is ahead. That
            // time can come well before an account's limit resets, so it is
            // never worded as the end of the wait.
            "runner" if goes_on => {
                let reason = awaits.reason.as_deref().unwrap_or_default();
                let mut words = runner_wait_words(reason, next, now, zone, language);
                if let Some(reset) = self.account_limit_reset() {
                    reset.append_to(&mut words, now, zone, language);
                }
                if let Some(at) = awaits.deadline_ms.filter(|at| *at > now) {
                    words.push(' ');
                    words.push_str(&text(&facts::run_gives_up(
                        language,
                        at_time(at, now, zone, language),
                    )));
                }
                waiting(words)
            }
            // A wait nobody known ends says only when it is due, as the
            // phone does: when it began tells the person nothing to do.
            _ if goes_on => waiting(match next {
                Some(at) => text(&facts::run_wait_until(
                    language,
                    at_time(at, now, zone, language),
                )),
                None => text(&facts::run_wait_unknown(language)),
            }),
            _ => self.by_state(now, zone, naming, language),
        }
    }

    /// The line for a run worded from its state and reason alone.
    fn by_state(
        &self,
        now: i64,
        zone: Zone,
        naming: Naming<'_>,
        language: Language,
    ) -> Option<Ending> {
        let reason = self.reason.as_deref();
        let show = |f: fn(Language) -> chat_words::Sentence| text(&f(language));
        let (tone, words) = match self.state.as_str() {
            "active" => match reason? {
                "compaction_wait" => (Tone::Waiting, show(facts::run_wait_summary)),
                "context_ceiling_wait" => (Tone::Waiting, show(facts::run_wait_context_room)),
                _ => return None,
            },
            // A pause the app has no words for, a held tool's included, shows
            // no line, as on the phone: a bare "Paused." says nothing the Stop
            // control beside it doesn't.
            "paused" => {
                let until = self.resume_not_before_ms.filter(|at| *at > now);
                return Some(Ending {
                    cancelled: false,
                    tone: Tone::Waiting,
                    said: None,
                    words: pause_words(reason?, until, now, zone, language)?,
                });
            }
            "max_steps" => (Tone::Stopped, show(facts::run_step_limit)),
            "context_ceiling" => (Tone::Stopped, show(facts::run_context_full)),
            "cancelled" => (Tone::Stopped, was_stopped(language)),
            "interrupted" => match reason {
                Some("runner_crash") => (Tone::Failed, show(facts::run_runner_crash)),
                // How stored chats of an older Model Runner name the end that
                // is the error `scope_ended` today.
                Some("scope_ended" | "scope_not_live" | "scope_parent_ended") => {
                    (Tone::Stopped, show(facts::run_scope_ended))
                }
                // Any other interruption, such as the host interrupting its
                // own turn (`host_interrupted`) or its process exiting
                // (`host_exited`), is not a failure of the run. It reads
                // quietly, in the phone's words.
                _ => (Tone::Stopped, show(facts::run_interrupted)),
            },
            "error" => {
                let error = self.error.as_ref();
                // This is a wait on account quota; a reset does not say
                // whether the runner will be able to use that account again.
                if let Some(error) = error.filter(|error| error.is_account_limit()) {
                    let mut words = error.account_limit_words(language);
                    if let Some(reset) = self.account_limit_reset() {
                        reset.append_to(&mut words, now, zone, language);
                    }
                    return Some(Ending {
                        cancelled: false,
                        words,
                        tone: Tone::Waiting,
                        said: None,
                    });
                }
                if let Some(gone) = error.and_then(|error| error.model_gone()) {
                    return Some(Ending {
                        cancelled: false,
                        tone: Tone::Failed,
                        said: None,
                        words: gone.no_answer(naming.whose, naming, language),
                    });
                }
                match error.and_then(|error| error.provider_code.as_deref()) {
                    Some("account_selection_refused") => {
                        let mut words = show(facts::run_no_account_yet);
                        if let Some(reset) = self.account_limit_reset() {
                            reset.append_to(&mut words, now, zone, language);
                        }
                        return Some(Ending {
                            cancelled: false,
                            tone: Tone::Waiting,
                            said: None,
                            words,
                        });
                    }
                    // The account already ran as many replies as it may at
                    // once. Routing names when it has room again.
                    Some("concurrency_full") => {
                        let until = error
                            .and_then(|error| error.resets_at_ms)
                            .filter(|at| *at > now);
                        return Some(Ending {
                            cancelled: false,
                            tone: Tone::Waiting,
                            said: None,
                            words: text(&facts::run_concurrency_full(
                                language,
                                until.map(|at| at_time(at, now, zone, language)),
                            )),
                        });
                    }
                    Some(VAULT_UNAVAILABLE) => {
                        return Some(Ending {
                            cancelled: false,
                            tone: Tone::Failed,
                            said: None,
                            words: show(facts::run_no_vault),
                        });
                    }
                    Some(service_answers::SPEND_LIMIT_REACHED)
                        if error.is_some_and(RunError::cost_was_declined) =>
                    {
                        let nothing_ran = error.is_some_and(|error| error.nothing_ran);
                        return Some(Ending {
                            cancelled: false,
                            tone: Tone::Stopped,
                            said: None,
                            words: if nothing_ran {
                                crate::spend_pause::declined_before_sending(language)
                            } else {
                                crate::spend_pause::declined_on_the_way(language)
                            },
                        });
                    }
                    Some(service_answers::SPEND_LIMIT_REACHED)
                        if let Some(words) = error.and_then(|error| error.at_limit(language)) =>
                    {
                        return Some(Ending {
                            cancelled: false,
                            tone: Tone::Failed,
                            said: None,
                            words,
                        });
                    }
                    Some("account_selection_final") => {
                        return Some(Ending {
                            cancelled: false,
                            tone: Tone::Failed,
                            said: None,
                            words: match error.and_then(|e| e.cause.as_deref()) {
                                Some(crate::spend_pause::PLACEMENT_CHANGED) => {
                                    show(facts::spend_run_changed)
                                }
                                _ => show(facts::run_no_account),
                            },
                        });
                    }
                    // The provider refused before any work, so nothing was
                    // billed; sending again fails the same way until the
                    // account has credit or the Alfonso uses another key.
                    // `insufficient_quota` is the same cause under its older
                    // name, in errors recorded before the contract renamed it.
                    Some("billing_exhausted" | "insufficient_quota") => {
                        return Some(Ending {
                            cancelled: false,
                            tone: Tone::Failed,
                            said: None,
                            words: show(facts::run_out_of_credit),
                        });
                    }
                    // An attached picture or file was bigger than the
                    // model takes. The runner has the limit, but neither it
                    // nor the provider's message reaches the app, so the
                    // line says only what happened.
                    Some("media_limit_exceeded") => {
                        return Some(Ending {
                            cancelled: false,
                            tone: Tone::Failed,
                            said: None,
                            words: media_limit(language),
                        });
                    }
                    // The runner reached something, but its certificate didn't
                    // hold, so nothing was sent. The runner may be on another
                    // computer than the person, so each names the Fonso's.
                    Some(code @ ("tls_untrusted" | "tls_expired" | "tls_wrong_host")) => {
                        return Some(Ending {
                            cancelled: false,
                            tone: Tone::Failed,
                            said: None,
                            words: show(match code {
                                "tls_untrusted" => facts::run_tls_untrusted,
                                "tls_expired" => facts::run_tls_expired,
                                _ => facts::run_tls_wrong_host,
                            }),
                        });
                    }
                    // The proxy set on the runner's computer stood in the way,
                    // so the request never reached the provider.
                    Some(
                        code @ ("proxy_unreachable" | "proxy_refused" | "proxy_wants_sign_in"),
                    ) => {
                        return Some(Ending {
                            cancelled: false,
                            tone: Tone::Failed,
                            said: None,
                            words: show(match code {
                                "proxy_unreachable" => facts::run_proxy_unreachable,
                                "proxy_refused" => facts::run_proxy_refused,
                                _ => facts::run_proxy_sign_in,
                            }),
                        });
                    }
                    // This is a limit on work already under way, not a
                    // refused request. The reply carries no duration.
                    Some("reasoning_deadline") => {
                        return Some(Ending {
                            cancelled: false,
                            tone: Tone::Stopped,
                            said: None,
                            words: show(facts::run_reasoning_deadline),
                        });
                    }
                    // A part of CortexKit has to check each message before
                    // the model gets it, and couldn't. The runner doesn't
                    // say which part it is or why.
                    Some(NOT_CHECKED) => {
                        return Some(Ending {
                            cancelled: false,
                            tone: Tone::Failed,
                            said: None,
                            words: show(facts::run_not_checked),
                        });
                    }
                    // The chat's link to the service that says what its tools
                    // may do ended, and didn't come back within a minute:
                    // a move that was called off, a project whose folders
                    // changed, a chat that was closed. No provider is at
                    // fault, and a new message starts a new turn.
                    Some("scope_ended") => {
                        return Some(Ending {
                            cancelled: false,
                            tone: Tone::Stopped,
                            said: None,
                            words: show(facts::run_scope_ended),
                        });
                    }
                    // The runner stopped these two itself, so they read
                    // quietly like a run that stopped at its step limit.
                    Some("output_limit") => {
                        return Some(Ending {
                            cancelled: false,
                            tone: Tone::Stopped,
                            said: None,
                            words: show(facts::run_output_limit),
                        });
                    }
                    Some("tool_loop") => {
                        return Some(Ending {
                            cancelled: false,
                            tone: Tone::Stopped,
                            said: None,
                            words: show(facts::run_tool_loop),
                        });
                    }
                    _ => {}
                }
                let code = error.and_then(|error| error.provider_code.as_deref());
                // A sign-in error names no computer because the agent may be
                // running on a computer whose name isn't known here.
                let words = show(match error.map(|error| error.class.as_str()) {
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
                            facts::run_provider_refused
                        }
                        _ => facts::run_plain_failure,
                    },
                    Some("transient") => facts::run_temporary_failure,
                    Some("auth_required") => facts::run_provider_auth,
                    Some("provider_unavailable") => {
                        let until = error
                            .and_then(|error| error.resets_at_ms)
                            .filter(|at| *at > now);
                        return Some(Ending {
                            cancelled: false,
                            tone: Tone::Failed,
                            said: None,
                            words: text(&facts::run_provider_unavailable(
                                language,
                                until.map(|at| at_time(at, now, zone, language)),
                            )),
                        });
                    }
                    Some("context_overflow") => facts::run_context_overflow,
                    Some("compaction") => facts::run_compaction_failed,
                    _ => facts::run_plain_failure,
                });
                (Tone::Failed, words)
            }
            _ => return None,
        };
        Some(Ending {
            cancelled: self.state == "cancelled",
            tone,
            words,
            said: None,
        })
    }
}

/// A reply stopped by an attachment the model cannot take.
pub fn media_limit(language: Language) -> String {
    text(&facts::run_attachment_limit(language))
}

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
    pub(super) fn sign_in_words(&self, language: Language) -> String {
        if self.cause.as_deref() == Some("key_refused") {
            text(&facts::wait_key_refused(language))
        } else {
            sign_in_words(self.on.as_deref(), language)
        }
    }
}

pub(super) fn sign_in_words(on: Option<&str>, language: Language) -> String {
    let account = on.and_then(|on| Filling::name(on, Of::Provider, None));
    text(&facts::wait_sign_in(language, account))
}

/// What a queued message waits for. A runner can check the account before its limit resets. The check is
/// not a promise that a queued message or paused reply will start then.
pub(super) fn account_words(next: Option<i64>, now: i64, zone: Zone, language: Language) -> String {
    text(&facts::wait_account(
        language,
        next_check(next, now, zone, language),
    ))
}

fn next_check(next: Option<i64>, now: i64, zone: Zone, language: Language) -> Option<Filling> {
    next.filter(|at| *at > now)
        .map(|at| at_time(at, now, zone, language))
}

/// The line for a run paused for one of the reasons the Alfonso phone app
/// words on its own: on its account's limit (with the time the
/// runner tries again, when one is ahead), on the person signing in, or on
/// its runner restarting. None for any other reason.
pub(super) fn pause_words(
    reason: &str,
    next: Option<i64>,
    now: i64,
    zone: Zone,
    language: Language,
) -> Option<String> {
    Some(match reason {
        // The reply has begun, and stands still until then.
        "account_limit" => text(&facts::run_account_limit(
            language,
            next_check(next, now, zone, language),
        )),
        "auth_required" => sign_in_words(None, language),
        "restart" => text(&facts::wait_restart(language)),
        _ => return None,
    })
}

/// The line for those waits, the same on the phone.
pub fn account_search_line(language: Language) -> String {
    text(&facts::wait_account_search(language))
}

/// The runner's code for a message that a part of CortexKit has to check
/// first, and couldn't.
pub const NOT_CHECKED: &str = "pre_user_unavailable";

/// The runner's code while the Credential Vault of the Fonso's computer can't
/// be reached: for the wait, and for the end when it stayed away.
pub const VAULT_UNAVAILABLE: &str = "credential_vault_unavailable";

/// The line for a run the runner holds, by its reason, in the Alfonso phone
/// app's words, with `next` (when ahead) as the time it tries again.
fn runner_wait_words(
    reason: &str,
    next: Option<i64>,
    now: i64,
    zone: Zone,
    language: Language,
) -> String {
    if let Some(words) = pause_words(reason, next, now, zone, language) {
        return words;
    }
    let at = next.map(|at| at_time(at, now, zone, language));
    text(&match reason {
        "concurrency_full" => facts::wait_concurrency(language, at),
        "provider_retry" | "server_busy" | "rate_limited" => facts::wait_retry(language, at),
        // Names the computer, because a person who reads this on a phone would
        // take "the network" for the phone's own. Nobody knows when it ends.
        "no_network" => facts::wait_network(language),
        VAULT_UNAVAILABLE => facts::wait_vault(language),
        "compaction_wait" => facts::wait_compaction(language),
        "context_ceiling_wait" => facts::wait_context_room(language),
        _ => facts::wait_automatic(language, at),
    })
}

/// A time later than `now`: its time of day when it falls on the same day,
/// otherwise its day and time of day, such as "6 Nov 14:00".
pub(super) fn at_time(at: i64, now: i64, zone: Zone, language: Language) -> Filling {
    Filling::words(moment_sentence(at, now, zone, language))
}

#[cfg(test)]
pub(super) fn moment(at: i64, now: i64, zone: Zone, language: Language) -> String {
    text(&moment_sentence(at, now, zone, language))
}

fn moment_sentence(at: i64, now: i64, zone: Zone, language: Language) -> chat_words::Sentence {
    let (at, now) = (zone.at(at), zone.at(now));
    let Some(at) = at else {
        return chat_words::Sentence {
            language,
            pieces: Vec::new(),
        };
    };
    let clock = crate::clock::time(&at, false, language);
    // The limit line uses a month and day without a year, even in a later year.
    use chrono::Datelike as _;
    if now.is_some_and(|now| now.month() == at.month() && now.day() == at.day()) {
        clock
    } else {
        let day = crate::clock::date(at.date_naive(), None, language);
        times::dated_clock(language, Filling::words(clock), Filling::words(day))
    }
}

#[cfg(test)]
#[path = "../../tests/unit/transcript/ending/tests.rs"]
mod tests;
