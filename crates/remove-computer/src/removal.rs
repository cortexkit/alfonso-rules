//! What comes next, from the question to its end.

use serde_json::json;

use crate::wire::{self, Came, Entry, Facts, Listed, Refusal, Removed, Reply, Roster};

mod managed;
pub use managed::{Decision, Managed, Operation, Preview};

/// How long a challenge is used, from the moment it was asked for. The service ends it after five minutes, by its own clock.
const HOLDS_MS: i64 = 270_000;
/// How long the service answers the same signature with what it did.
const KEPT_MS: i64 = 24 * 60 * 60 * 1000;

/// What the caller does next, once. Its end comes back with the same number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Do {
    /// Let the person prove who they are, make the phone's approval key and register it with the account, then [`Removal::key_made`].
    ///
    /// A key that the phone has by now, perhaps from another page, is the one: the end is [`Keyed::Made`] at once. One whose registration
    /// got no answer is registered again and never replaced. Keep the check of the person: a [`Do::Sign`] that comes without another press
    /// uses it, too.
    MakeKey {
        /// Return it with the end.
        number: u64,
    },
    /// Ask what would be removed: POST `body` to [`crate::ASK_PATH`], then [`Removal::came`].
    Ask {
        /// Return it with the end.
        number: u64,
        /// The request, as JSON.
        body: String,
    },
    /// Let the person prove who they are and sign this challenge with the phone's approval key, then [`Removal::signed`].
    Sign {
        /// Return it with the end.
        number: u64,
        /// The service's challenge, exactly as it came.
        challenge: String,
    },
    /// POST `body` to [`crate::SEND_PATH`], then [`Removal::came`].
    Send {
        /// Return it with the end.
        number: u64,
        /// The request, as JSON. After a lost answer the same bytes go again.
        body: String,
    },
}

/// What became of the approval key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keyed {
    /// The phone has it, and the account knows it.
    Made,
    /// The person stopped.
    Stopped,
    /// The account didn't answer, so it may know the key or not.
    Unreached,
    /// The phone has no lock, so it can't check who it is.
    NoLock(Lock),
    /// The account refused it. [`Refusal::NoKey`] also when the phone can't make or use one, and when the account has another key for it.
    Refused(Refusal),
}

/// What the phone's own settings call its lock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    /// On an iPhone or iPad.
    Passcode,
    /// On Android.
    ScreenLock,
}

/// What became of the signature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Signed {
    /// The request to send: `challenge_id` and `signature`, as JSON.
    Body(String),
    /// The person stopped, or the phone couldn't check who it is.
    Stopped,
    /// The phone has no approval key that the account knows.
    NoKey,
    /// The challenge wasn't one for this phone and its key.
    Refused,
}

/// What stands beside the question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Note {
    /// The service couldn't be asked what it would remove.
    Unreached,
    /// It would remove something else than the person was shown.
    Changed,
    /// The signature came too late, and nothing happened.
    TooLate,
    /// There's no approval key, because nobody can be checked on this phone.
    NoLock(Lock),
    /// There's no approval key for another reason, and a later press may bring one.
    NoKey(Refusal),
}

/// What the person has read and agreed to by pressing.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Agreed {
    /// Exactly these facts, whose challenge was too old.
    To(Box<Facts>),
    /// The question as it stands before the account has said anything.
    Unasked,
}

impl Agreed {
    /// Whether the person has read all that the question says with these facts.
    fn covers(&self, facts: &Facts) -> bool {
        match self {
            Self::To(read) => **read == *facts,
            Self::Unasked => warnings(Some(facts)) == warnings(None),
        }
    }
}

/// What the question says because of the account's facts. The page draws these, and nothing that differs is ever agreed to unread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Warning {
    /// Nobody could approve a new device afterwards.
    LastApprover,
}

pub(crate) fn warnings(facts: Option<&Facts>) -> Vec<Warning> {
    let mut warnings = Vec::new();
    if facts.is_some_and(|facts| facts.last_approver) {
        warnings.push(Warning::LastApprover);
    }
    warnings
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Question {
    raw: Option<RawChallenge>,
    facts: Facts,
    until: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RawChallenge {
    challenge: String,
    removal_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Proof {
    body: String,
    removal_id: String,
    /// When it was signed.
    at: i64,
    /// An answer to it was lost, so it may have counted.
    lost: bool,
    /// How often it went since the last press.
    tries: u8,
}

impl Proof {
    fn can_repeat(&self, now: i64) -> bool {
        now.saturating_sub(self.at) < KEPT_MS
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Stage {
    /// The question stands there, and the phone has no approval key. The account names what goes along only to a phone with one.
    NoKey,
    /// The person has pressed, and the key is being made.
    MakingKey,
    /// The challenge is asked for. With `agreed`, the person has pressed already.
    Asking {
        agreed: Option<Agreed>,
        since: i64,
    },
    Unasked,
    Ready(Question),
    Signing(Question),
    Sending(Proof),
    Unknown(Proof),
    // The client library retains the signed bytes. Only a new press may use its retry handle.
    ClientRetry,
    ClientUnknown,
    Removed(Removed),
    Refused(Refusal),
}

/// One computer that the person wants to remove, from the question to its end. Keep it in memory only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Removal {
    device: String,
    stage: Stage,
    /// The number of what is being done.
    number: u64,
    /// The caller has it.
    handed: bool,
    pub(crate) note: Option<Note>,
    /// What the last challenge said, while the next one is asked for.
    shown: Option<Facts>,
}

impl Removal {
    /// Begins with the question. `device` is the computer's id in the account's list: 64 lowercase hex digits. Anything else gives nothing.
    /// `now` as in [`Self::press`].
    pub fn new(device: &str, now: i64) -> Option<Self> {
        let is_id = device.len() == 64
            && device
                .bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
        is_id.then(|| Self {
            device: device.to_owned(),
            stage: Stage::Asking {
                agreed: None,
                since: now,
            },
            number: 1,
            handed: false,
            note: None,
            shown: None,
        })
    }

    /// The same on a phone that has no approval key yet. The question stands there at once and can be agreed to. That first makes the key,
    /// with [`Do::MakeKey`], and then asks the account. If its answer adds nothing to what the person has read, the signature follows.
    /// Otherwise the question stands there anew with it, and nothing is signed.
    pub fn without_key(device: &str, now: i64) -> Option<Self> {
        let mut removal = Self::new(device, now)?;
        removal.stage = Stage::NoKey;
        Some(removal)
    }

    /// What to do now. Each comes once; ask again after every other call.
    pub fn next_step(&mut self) -> Option<Do> {
        if self.handed {
            return None;
        }
        let number = self.number;
        let order = match &self.stage {
            Stage::MakingKey => Do::MakeKey { number },
            Stage::Asking { .. } => Do::Ask {
                number,
                body: json!({ "target_device_id": self.device }).to_string(),
            },
            Stage::Signing(question) => Do::Sign {
                number,
                challenge: question.raw.as_ref()?.challenge.clone(),
            },
            Stage::Sending(proof) => Do::Send {
                number,
                body: proof.body.clone(),
            },
            _ => return None,
        };
        self.handed = true;
        Some(order)
    }

    /// The person agrees, or tries again. `now` is a clock of the phone in milliseconds that also counts while it sleeps and that nobody
    /// can set. Whether anything follows from it.
    pub fn press(&mut self, now: i64) -> bool {
        match self.stage.clone() {
            Stage::NoKey => {
                self.note = None;
                self.go(Stage::MakingKey);
            }
            Stage::Ready(question) if now < question.until => {
                self.note = None;
                self.go(Stage::Signing(question));
            }
            Stage::Ready(question) => {
                self.note = None;
                self.ask(Some(Agreed::To(Box::new(question.facts))), now);
            }
            Stage::Unasked => {
                self.note = None;
                self.ask(None, now);
            }
            Stage::Unknown(mut proof) if proof.can_repeat(now) => {
                proof.tries = 0;
                self.go(Stage::Sending(proof));
            }
            // The service has forgotten the signature. Only the account's list tells now, and asking anew reads it.
            Stage::Unknown(_) => self.ask(None, now),
            _ => return false,
        }
        true
    }

    /// What became of the approval key with this number. `now` as in [`Self::press`].
    pub fn key_made(&mut self, number: u64, keyed: Keyed, now: i64) {
        if number != self.number || !self.handed || self.stage != Stage::MakingKey {
            return;
        }
        self.note = match keyed {
            Keyed::Made => return self.ask(Some(Agreed::Unasked), now),
            Keyed::Refused(refusal @ (Refusal::PhoneRemoved | Refusal::Gone)) => {
                return self.go(Stage::Refused(refusal));
            }
            Keyed::Stopped => None,
            Keyed::Unreached => Some(Note::Unreached),
            Keyed::NoLock(lock) => Some(Note::NoLock(lock)),
            Keyed::Refused(refusal) => Some(Note::NoKey(refusal)),
        };
        self.go(Stage::NoKey);
    }

    /// What became of the signature with this number.
    pub fn signed(&mut self, number: u64, signed: Signed, now: i64) {
        let Stage::Signing(question) = &self.stage else {
            return;
        };
        if number != self.number || !self.handed {
            return;
        }
        let next = match signed {
            // The phone may have slept while its identity prompt was open.
            Signed::Body(_) if now >= question.until => {
                self.note = Some(Note::TooLate);
                return self.ask(None, now);
            }
            Signed::Body(body) => {
                let Some(raw) = &question.raw else { return };
                Stage::Sending(Proof {
                    body,
                    removal_id: raw.removal_id.clone(),
                    at: now,
                    lost: false,
                    tries: 0,
                })
            }
            Signed::Stopped => Stage::Ready(question.clone()),
            Signed::NoKey => Stage::Refused(Refusal::NoKey),
            Signed::Refused => Stage::Refused(Refusal::Other),
        };
        self.go(next);
    }

    /// What became of the request with this number. `now` as in [`Self::press`].
    pub fn came(&mut self, number: u64, came: Came<'_>, now: i64) {
        if number != self.number || !self.handed {
            return;
        }
        match self.stage.clone() {
            Stage::Asking { agreed, since } => {
                self.asked(came, agreed.as_ref(), since, now);
            }
            Stage::Sending(proof) => self.sent(came, proof, now),
            _ => {}
        }
    }

    /// Asks what would be removed now. The question stays as it is until the answer comes.
    fn ask(&mut self, agreed: Option<Agreed>, now: i64) {
        self.go(Stage::Asking { agreed, since: now });
    }

    fn go(&mut self, stage: Stage) {
        // The receipt is held against these facts, also when the person has agreed before they came.
        if let Stage::Ready(question) | Stage::Signing(question) = &stage {
            self.shown = Some(question.facts.clone());
        }
        self.stage = stage;
        self.number += 1;
        self.handed = false;
    }

    fn asked(&mut self, came: Came<'_>, agreed: Option<&Agreed>, since: i64, now: i64) {
        let reply = match came {
            Came::Reply(reply) if reply.status < 500 => reply,
            // A challenge removes nothing, so there's nothing to be unsure about.
            _ => {
                self.note = Some(Note::Unreached);
                return self.go(Stage::Unasked);
            }
        };
        if reply.status != 200 {
            return self.refused_to_ask(wire::refusal(reply.status, reply.body), agreed.is_some());
        }
        let Some((challenge, removal_id, facts)) = wire::challenge(&reply, &self.device) else {
            return self.go(Stage::Refused(Refusal::Other));
        };
        let question = Question {
            raw: Some(RawChallenge {
                challenge,
                removal_id,
            }),
            until: since + HOLDS_MS,
            facts,
        };
        self.review(question, agreed, now);
    }

    /// The account doesn't say what would be removed. If it knows no approval key of this phone, the next press makes or registers one: the
    /// phone may have believed that it has one. `pressed` says that the person waits for more than the question.
    fn refused_to_ask(&mut self, refusal: Refusal, pressed: bool) {
        if refusal != Refusal::NoKey {
            return self.go(Stage::Refused(refusal));
        }
        self.note = pressed.then_some(Note::NoKey(refusal));
        self.go(Stage::NoKey);
    }

    fn review(&mut self, question: Question, agreed: Option<&Agreed>, now: i64) {
        if self
            .shown
            .as_ref()
            .is_some_and(|shown| *shown != question.facts)
        {
            self.note = Some(Note::Changed);
        }
        let agreed =
            agreed.is_some_and(|agreed| agreed.covers(&question.facts)) && now < question.until;
        self.go(if agreed {
            Stage::Signing(question)
        } else {
            Stage::Ready(question)
        });
    }

    fn sent(&mut self, came: Came<'_>, mut proof: Proof, now: i64) {
        proof.tries += 1;
        match came {
            Came::Reply(Reply {
                status: 200, body, ..
            }) => match self
                .shown
                .as_ref()
                .and_then(|facts| wire::removed(body, &proof.removal_id, facts))
            {
                Some(removed) => return self.go(Stage::Removed(removed)),
                None => proof.lost = true,
            },
            Came::Reply(reply) if reply.status < 500 => {
                if !proof.lost {
                    return match wire::refusal(reply.status, reply.body) {
                        Refusal::Changed => {
                            self.note = Some(Note::Changed);
                            self.ask(None, now);
                        }
                        Refusal::TooLate => {
                            self.note = Some(Note::TooLate);
                            self.ask(None, now);
                        }
                        refusal => self.go(Stage::Refused(refusal)),
                    };
                }
                proof.tries = 2;
            }
            Came::NotSent if !proof.lost => {
                self.note = Some(Note::Unreached);
                return self.go(Stage::Unasked);
            }
            Came::NotSent => proof.tries = 2,
            Came::Reply(_) | Came::Lost => proof.lost = true,
        }
        self.go(if proof.tries < 2 && proof.can_repeat(now) {
            Stage::Sending(proof)
        } else {
            Stage::Unknown(proof)
        });
    }

    /// Whether a request or the person's check is under way. The page can't be left then, except while it only asks what would be removed.
    pub fn is_busy(&self) -> bool {
        matches!(
            self.stage,
            Stage::MakingKey
                | Stage::Signing(_)
                | Stage::ClientRetry
                | Stage::Sending(_)
                | Stage::Asking {
                    agreed: Some(_),
                    ..
                }
        )
    }

    /// What the removal took along, the computer first, or nothing as long as no answer says that it was removed. Only then does the app
    /// let go of the computer on this phone.
    pub fn removed(&self) -> Option<&[Entry]> {
        match &self.stage {
            Stage::Removed(removed) => Some(&removed.entries),
            _ => None,
        }
    }

    /// Other entries of computers that are still in the account after this removal. Such a one may be Alfonso on a computer or an older
    /// CortexKit, and nothing says to which computer it belongs, so the app shows them all, each by its own name.
    pub fn others_left<'a>(&self, list: &'a [Listed<'a>]) -> Vec<&'a str> {
        let Some(removed) = self.removed() else {
            return Vec::new();
        };
        list.iter()
            .filter(|row| !row.serves && matches!(row.platform, "macos" | "windows" | "linux"))
            .map(|row| row.id)
            .filter(|id| {
                !removed
                    .iter()
                    .any(|entry| entry.roster == Roster::Devices && entry.id == *id)
            })
            .collect()
    }

    pub(crate) fn view(&self) -> View<'_> {
        match &self.stage {
            Stage::NoKey => View::Question {
                facts: None,
                ready: true,
            },
            Stage::Unasked | Stage::MakingKey | Stage::Asking { .. } => View::Question {
                facts: self.shown.as_ref(),
                ready: false,
            },
            Stage::Ready(question) => View::Question {
                facts: Some(&question.facts),
                ready: true,
            },
            Stage::Signing(question) => View::Question {
                facts: Some(&question.facts),
                ready: false,
            },
            Stage::Unknown(_) | Stage::ClientUnknown => View::Unknown { again: false },
            Stage::ClientRetry => View::Unknown { again: true },
            Stage::Sending(proof) if proof.lost => View::Unknown { again: true },
            Stage::Sending(_) => View::Question {
                facts: self.shown.as_ref(),
                ready: false,
            },
            Stage::Removed(removed) => View::Removed(removed),
            Stage::Refused(refusal) => View::Refused(*refusal),
        }
    }

    pub(crate) fn is_unasked(&self) -> bool {
        matches!(self.stage, Stage::Unasked)
    }
}

/// What stands on the page.
pub(crate) enum View<'a> {
    Question {
        facts: Option<&'a Facts>,
        /// The person can agree.
        ready: bool,
    },
    Unknown {
        /// The same request goes once more.
        again: bool,
    },
    Removed(&'a Removed),
    Refused(Refusal),
}
