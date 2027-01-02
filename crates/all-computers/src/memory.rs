//! What a run of updates remembers, and how that changes. Where it stands is in `run.rs`.
//!
//! The computers say most of it themselves. What they can't say is kept here: that a start is on its way to one of them, that one has refused, and
//! that the person went on without one.

use sentences::Millis;
use serde::{Deserialize, Serialize};

use crate::run::{RunLine, RunState};

/// The form of the text that an app stores.
const VERSION: u32 = 1;

/// What the person confirmed on this device: each computer with its plan, and what has become of its start.
///
/// The app keeps one as long as a run goes on, and stores [`Run::to_kept`] after every change, so that it goes on after the app was closed as if it
/// had been open. Each call gives the changed run and leaves the old one as it is. An id that isn't in the run changes nothing.
///
/// What an app does, in this order:
///
/// 1. After the person has confirmed: [`Run::new`] or [`Run::confirmed_again`]. Store it, and only then send `updates.accept` to each computer.
///    Report each refusal with [`Run::accept_refused`]. To a computer that says [`RunState::AllowThere`], send the same one again.
/// 2. Before every start: [`Run::starts`]. **Store it, and only then send the start. If it can't be stored, keep the old run and send nothing:**
///    after the app was closed, nobody would know that this computer may be at work.
/// 3. When the start has ended, however it did: [`Run::start_ended`].
/// 4. Then read that computer, and report the answer with [`Run::read_anew`]. Report every later answer of a computer of the run as well. Most of them
///    change nothing, and then nothing has to be stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    /// The device that signed. Only that one can start the updates.
    pub(crate) by: String,
    /// Each id once.
    pub(crate) computers: Vec<Confirmed>,
}

/// What is known about one computer of a run besides what it says itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Confirmed {
    pub(crate) id: String,
    pub(crate) digest: String,
    /// The moment in what was signed, by this device's clock. Every computer passes on the same number.
    pub(crate) at_ms: Millis,
    pub(crate) start: Start,
    /// How often its start came to nothing that the next answer showed, since it was confirmed.
    #[serde(default)]
    pub(crate) tries: u8,
    /// The how manieth start of the run its last one was. 0 if none went out with this yes.
    #[serde(default)]
    pub(crate) turn: u32,
    /// The newest code with which it refused the yes or the start.
    pub(crate) refused: Option<String>,
    pub(crate) gone_on: Option<GoneOn>,
    #[serde(default, skip_serializing_if = "Stopped::is_no")]
    pub(crate) stopped: Stopped,
}

/// What it means for one computer that the person has stopped the run ([`Run::stops`]). It's written as shortly as it can be, because an app may have only
/// so much room for a run of many computers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Stopped {
    /// Nobody has stopped it, or this one was confirmed after that.
    #[default]
    #[serde(rename = "no")]
    No,
    /// This one is still followed to its end.
    #[serde(rename = "last")]
    AfterThis,
    /// Nothing begins here any more.
    #[serde(rename = "yes")]
    BeforeThis,
}

impl Stopped {
    fn is_no(&self) -> bool {
        *self == Self::No
    }
}

/// What is known about a start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Start {
    /// None was sent with this yes.
    NotSent,
    /// It was sent, and nothing has come back.
    UnderWay,
    /// It has ended, and the computer wasn't read since. Until then, its last answer is from before the start and proves nothing.
    Unclear(Ended),
    /// The computer was read since, and nobody can say for certain whether the start has reached it.
    Again,
    /// It said no, and was read since.
    Refused,
}

impl Start {
    /// Whether an update can have come of it.
    pub(crate) fn may_have_begun(self) -> bool {
        !matches!(self, Self::NotSent | Self::Refused)
    }

    /// Whether the computer's last answer can be from before it.
    fn is_unread(self) -> bool {
        matches!(self, Self::UnderWay | Self::Unclear(_))
    }
}

/// How a start has ended, as far as it counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Ended {
    MayHaveBegun,
    /// The computer is at work with another update.
    OtherAtWork,
    Refused,
}

/// What the person has said "go on all the same" to. It counts as long as the computer's line says the same.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum GoneOn {
    Away,
    DoesntStart,
    NotFinished,
    /// The ids of the parts that weren't well then.
    Trouble(Vec<String>),
}

impl GoneOn {
    fn about(state: &RunState) -> Option<Self> {
        match state {
            RunState::Away { .. } => Some(Self::Away),
            RunState::DoesntStart => Some(Self::DoesntStart),
            RunState::NotFinished { .. } => Some(Self::NotFinished),
            RunState::Trouble { parts } => Some(Self::Trouble(
                parts.iter().map(|part| part.id.clone()).collect(),
            )),
            _ => None,
        }
    }

    /// Whether the person knew all of this when they said it. Somebody who goes on without a computer that's away wasn't asked about a part
    /// that is broken when it comes back.
    pub(crate) fn covers(&self, state: &RunState) -> bool {
        match (self, state) {
            (Self::Away, RunState::Away { .. })
            | (Self::DoesntStart, RunState::DoesntStart)
            | (Self::NotFinished, RunState::NotFinished { .. }) => true,
            (Self::Trouble(then), RunState::Trouble { parts }) => {
                parts.iter().all(|part| then.contains(&part.id))
            }
            _ => false,
        }
    }
}

/// How a start has ended, as the app saw it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartEnd<'a> {
    /// The computer has answered that the update begins.
    Accepted,
    /// It has refused, with this `code`. With `not_ready`, Connected Devices says that it got no answer from CortexKit there, so the update may have
    /// begun. The run knows that.
    Refused(&'a str),
    /// There was no answer, or the connection broke.
    Lost,
}

/// The text that is stored.
#[derive(Serialize, Deserialize)]
struct Kept<By, Computers> {
    version: u32,
    by: By,
    computers: Computers,
}

impl Run {
    /// Right after the person has confirmed. `me` is the fingerprint by which the other computers know this device, as they name it in `by`.
    /// `issued_at_ms` is the moment in what was signed. `computers` are the ids with their plans: all that were ticked.
    ///
    /// The computer that the app runs on is one of them, if it was ticked. The same rules hold for it, and it's always the last one. Only no call goes
    /// out for it, neither `updates.accept` nor the start: when it's its turn, the app calls [`Run::starts`] with its id, too, stores the run, and
    /// updates itself. That update restarts the app, which finds it again in the stored run and never begins it a second time.
    ///
    /// Take [`Run::confirmed_again`] of the run that the app has, if it has one. After [`Next::Over`](crate::Next::Over) it has none any more.
    ///
    /// Call [`where_it_stands`](crate::where_it_stands) with it once every computer has answered `updates.accept` and was read anew after that. Before,
    /// a computer doesn't show yet that it keeps the yes, and would count as [`RunState::NotStarted`].
    #[must_use]
    pub fn new(me: &str, issued_at_ms: Millis, computers: &[(&str, &str)]) -> Self {
        let run = Self {
            by: me.to_owned(),
            computers: Vec::new(),
        };
        run.confirmed_again(issued_at_ms, computers)
    }

    /// The same run after the person has confirmed once more: for some of its computers ([`Next::AskAgain`](crate::Next::AskAgain)), or for more of
    /// them. The others stay in it, so that one that hasn't come back still stands in the way.
    ///
    /// **Ask [`where_it_stands`](crate::where_it_stands) right before, and once more after the signature:** while the person was being checked, a
    /// computer can have come back and got its turn. Only while it says `Done`, `AskAgain` or `AskToGoOn` can something join this run. Otherwise drop what
    /// was signed and send nothing. The page shows the run as it stands, and the button comes back as soon as something can be confirmed again.
    ///
    /// What was known about the start of these computers, why they refused, and what the person had said about them belonged to the earlier yes, and
    /// is forgotten. Only a computer to which a start went out and that wasn't read since stays in the run as it was, because it may be at work. If the
    /// new yes has reached it all the same, it's asked for once more.
    #[must_use]
    pub fn confirmed_again(&self, issued_at_ms: Millis, computers: &[(&str, &str)]) -> Self {
        let mut run = self.clone();
        for &(id, digest) in computers {
            let confirmed = Confirmed {
                id: id.to_owned(),
                digest: digest.to_owned(),
                at_ms: issued_at_ms,
                start: Start::NotSent,
                tries: 0,
                turn: 0,
                refused: None,
                gone_on: None,
                stopped: Stopped::No,
            };
            match run.computers.iter_mut().find(|one| one.id == id) {
                Some(before) if before.start.is_unread() => {}
                Some(before) => *before = confirmed,
                None => run.computers.push(confirmed),
            }
        }
        run
    }

    /// This computer has refused `updates.accept`, with this `code`. Its line then says why ([`RunLine::refusal`]).
    #[must_use]
    pub fn accept_refused(&self, id: &str, code: &str) -> Self {
        self.changed(id, |one| one.refused = Some(code.to_owned()))
    }

    /// The start of this computer is about to go out. Store the result before it does.
    ///
    /// If the person had gone on without this computer, that was about its earlier start. Should it not come back from this one, they're asked anew.
    #[must_use]
    pub fn starts(&self, id: &str) -> Self {
        let newest = self.computers.iter().map(|one| one.turn).max();
        self.changed(id, |one| {
            one.start = Start::UnderWay;
            one.turn = newest.unwrap_or_default().saturating_add(1);
            one.refused = None;
            one.gone_on = None;
        })
    }

    /// The start of this computer has ended. Nothing else begins until the computer was read after that.
    #[must_use]
    pub fn start_ended(&self, id: &str, end: StartEnd<'_>) -> Self {
        self.changed(id, |one| {
            one.start = Start::Unclear(match end {
                StartEnd::Accepted | StartEnd::Lost | StartEnd::Refused("not_ready") => {
                    Ended::MayHaveBegun
                }
                StartEnd::Refused("update_running") => Ended::OtherAtWork,
                StartEnd::Refused(_) => Ended::Refused,
            });
            if let StartEnd::Refused(code) = end {
                one.refused = Some(code.to_owned());
            }
        })
    }

    /// An answer of this computer has come that the app had asked for **after** the last [`Run::starts`] or [`Run::start_ended`] of it. An answer that was
    /// asked for earlier and comes later doesn't count, because it can be from before the start.
    ///
    /// If the person had gone on without this computer because it was away, that's over now. Should it go away once more, they're asked anew.
    ///
    /// The same answer has to be in [`Seen::snapshot`](crate::Seen::snapshot) when the app asks the next time where the run stands.
    #[must_use]
    pub fn read_anew(&self, id: &str) -> Self {
        self.changed(id, |one| {
            if one.gone_on == Some(GoneOn::Away) {
                one.gone_on = None;
            }
            one.start = match one.start {
                Start::Unclear(Ended::MayHaveBegun) => {
                    one.tries = one.tries.saturating_add(1);
                    Start::Again
                }
                // Its answer shows that other update, or its end. No start of this run has reached it.
                Start::Unclear(Ended::OtherAtWork) => Start::NotSent,
                Start::Unclear(Ended::Refused) => Start::Refused,
                same => same,
            };
        })
    }

    /// The person says "go on all the same" about the computer `about` of [`Next::AskToGoOn`](crate::Next::AskToGoOn). `line` is its line, as it stood there
    /// when they were asked.
    ///
    /// That counts as long as its line says the same: still away, still not starting, still not finished, or trouble with no other part than then. Anything
    /// else asks anew.
    #[must_use]
    pub fn goes_on(&self, line: &RunLine) -> Self {
        let Some(gone_on) = GoneOn::about(&line.state) else {
            return self.clone();
        };
        self.changed(&line.id, |one| one.gone_on = Some(gone_on))
    }

    /// The person has pressed the button of [`Stop::Possible`](crate::Stop::Possible). `after` is the id of the computer in it. Store the result. Nothing
    /// has to be sent.
    ///
    /// That one is followed to its end, and its start can go out once more until then, if the last one was lost. Nothing begins on the others any more, also
    /// after the app was closed, and nobody is asked about them. Then the run is over. The yes that they keep ends by itself after two hours at the
    /// latest, and only this app could have begun something with it.
    #[must_use]
    pub fn stops(&self, after: &str) -> Self {
        let mut run = self.clone();
        if run.computers().any(|(id, _)| id == after) {
            for one in &mut run.computers {
                one.stopped = if one.id == after {
                    Stopped::AfterThis
                } else {
                    Stopped::BeforeThis
                };
            }
        }
        run
    }

    /// The ids and plans, in the order in which they were confirmed. In which order they're updated, [`where_it_stands`](crate::where_it_stands) says.
    pub fn computers(&self) -> impl Iterator<Item = (&str, &str)> {
        self.computers
            .iter()
            .map(|one| (one.id.as_str(), one.digest.as_str()))
    }

    /// What the app stores after every change, as a text. There's no name of a computer in it and nothing that was signed.
    #[must_use]
    pub fn to_kept(&self) -> String {
        let kept = Kept {
            version: VERSION,
            by: &self.by,
            computers: &self.computers,
        };
        // Texts, numbers and lists can always be written. An empty text would be read as no run.
        serde_json::to_string(&kept).unwrap_or_default()
    }

    /// The run from the stored text, after the app was opened. `None` if it can't be read, or if a newer version of the app has written it.
    ///
    /// A start that was under way then isn't any more, and nobody can say how it ended. So read that computer and call [`Run::read_anew`], as after every
    /// other start.
    #[must_use]
    pub fn from_kept(text: &str) -> Option<Self> {
        let kept: Kept<String, Vec<Confirmed>> = serde_json::from_str(text).ok()?;
        if kept.version != VERSION {
            return None;
        }
        let mut run = Self {
            by: kept.by,
            computers: kept.computers,
        };
        for one in &mut run.computers {
            if one.start == Start::UnderWay {
                one.start = Start::Unclear(Ended::MayHaveBegun);
            }
        }
        let mut ids: Vec<&str> = run.computers().map(|(id, _)| id).collect();
        ids.sort_unstable();
        let is_each_there_once = ids.windows(2).all(|two| two.first() != two.last());
        is_each_there_once.then_some(run)
    }

    fn changed(&self, id: &str, change: impl FnOnce(&mut Confirmed)) -> Self {
        let mut run = self.clone();
        if let Some(one) = run.computers.iter_mut().find(|one| one.id == id) {
            change(one);
        }
        run
    }
}
