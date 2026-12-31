//! What an app says about each automation.

use std::{fmt, sync::Arc};

use sentences::Millis;

use crate::days::is_writable;

/// By what an app finds an automation again: any text of its own, and another one for each automation on all computers. It's shown in
/// a log, so it has no name in it.
pub type Key = Arc<str>;

/// Words that a person or a Fonso has written. An app draws them, and nothing of them is ever in a log.
#[derive(Clone, Default, PartialEq, Eq, Hash)]
pub struct TheirWords(pub Arc<str>);

impl TheirWords {
    /// The text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether there's something in it that can be seen.
    pub(crate) fn is_seen(&self) -> bool {
        (self.0.chars()).any(|one| !one.is_whitespace() && sentences::is_visible(one))
    }
}

impl fmt::Debug for TheirWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TheirWords(…)")
    }
}

impl From<&str> for TheirWords {
    fn from(text: &str) -> Self {
        Self(text.into())
    }
}

impl From<String> for TheirWords {
    fn from(text: String) -> Self {
        Self(text.into())
    }
}

/// An automation on one computer, as an app has read it. One that was removed isn't handed over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Automation {
    /// By what the app finds it again.
    pub key: Key,
    /// What its row is called.
    pub name: TheirWords,
    /// Its short line, if it has one.
    pub line: Option<TheirWords>,
    /// The whole purpose.
    pub purpose: Option<TheirWords>,
    /// Its kind. For a computer that is too old to send one it's the package of the persona that keeps the automation, and else
    /// its template. An id without anything to see counts as no kind.
    pub kind: Option<Kind>,
    /// The Fonso that it belongs to.
    pub fonso: Option<Fonso>,
    /// Whether it reaches all Fonsos and not only its own. Then it concerns each of them, so no filter hides it.
    pub reaches_everyone: bool,
    /// The name of its computer.
    pub computer: TheirWords,
    /// What it was set up with. A search finds it by them.
    pub values: Vec<TheirWords>,
    /// Whether it runs.
    pub stands: Stands,
    /// What it needs from the person although it's on. For one that is off, [`Stands::Off`] says it. A last run that failed needn't
    /// be said here again: see [`LastRun::failed`].
    pub needs: Option<Need>,
    /// Whether it waits in the review after a restore. The card of that review says so above the list, so it doesn't stand under
    /// NEEDS YOU as well.
    pub held_by_review: bool,
    /// Its last run, if it ever ran.
    pub last_run: Option<LastRun>,
    /// When it runs next, or was to run if that time is over. A time before the year 1 or after the year 9999 counts as none, because
    /// no calendar writes it.
    pub next_run_at: Option<Millis>,
    /// Whether it runs a single time, as a reminder does.
    pub runs_once: bool,
}

impl Automation {
    /// One of which nothing more is known, to add the rest to.
    pub fn new(
        key: impl Into<Key>,
        name: impl Into<TheirWords>,
        computer: impl Into<TheirWords>,
        stands: Stands,
    ) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            line: None,
            purpose: None,
            kind: None,
            fonso: None,
            reaches_everyone: false,
            computer: computer.into(),
            values: Vec::new(),
            stands,
            needs: None,
            held_by_review: false,
            last_run: None,
            next_run_at: None,
            runs_once: false,
        }
    }

    /// Its short line, or the purpose that stands in for it.
    pub(crate) fn short_line(&self) -> Option<&TheirWords> {
        let line = self.line.as_ref().filter(|line| line.is_seen());
        line.or_else(|| self.purpose.as_ref().filter(|purpose| purpose.is_seen()))
    }

    /// Why it stands under NEEDS YOU. A paused one never does: somebody wanted it to rest.
    pub(crate) fn need(&self) -> Option<Need> {
        let has_failed = || self.last_run.is_some_and(|run| run.failed);
        match self.stands {
            _ if self.held_by_review => None,
            Stands::Paused => None,
            Stands::Off(need) => Some(need),
            Stands::On | Stands::Unknown => self
                .needs
                .or_else(|| has_failed().then_some(Need::RunFailed)),
        }
    }

    /// When it runs, if it does so a single time.
    pub(crate) fn once(&self) -> Option<Millis> {
        self.next_run_at
            .filter(|at| self.runs_once && is_writable(*at))
    }
}

/// What several automations have in common, such as “Reminders”.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kind {
    /// Its id. It's the same on all computers.
    pub id: Arc<str>,
    /// Its name, if the computer or the title of the template says one.
    pub title: Option<TheirWords>,
    /// Its short line.
    pub line: Option<TheirWords>,
}

/// Whom an automation belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fonso {
    /// The Fonso's id, for the filter.
    pub id: Arc<str>,
    /// Its name, for the search.
    pub name: Option<TheirWords>,
    /// The id of the workspace that it's in, for the filter.
    pub workspace: Option<Arc<str>>,
}

/// Whether an automation runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands {
    /// It's on.
    On,
    /// A person or its Fonso has turned it off.
    Paused,
    /// It's off, and nobody chose that.
    Off(Need),
    /// It has a state that the app doesn't know. It may be running.
    Unknown,
}

/// What holds an automation up until the person does something.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Need {
    /// It waits for the person's approval.
    Approval,
    /// It runs, and an update of it waits for the approval.
    UpdateApproval,
    /// It waits for a key.
    Key,
    /// It waits for a sign-in.
    SignIn,
    /// Its last run failed.
    RunFailed,
    /// Nobody knows how a run ended, and the person decides how it goes on.
    Decision,
    /// The computer has turned it off.
    StoppedByComputer,
    /// It's off since its Fonso moved to another computer.
    StoppedByMove,
}

impl Need {
    /// All of them, in the order in which one kind has its rows.
    pub const ALL: [Self; 8] = [
        Self::Approval,
        Self::UpdateApproval,
        Self::Key,
        Self::SignIn,
        Self::RunFailed,
        Self::Decision,
        Self::StoppedByComputer,
        Self::StoppedByMove,
    ];

    /// What only waits for the person comes first, then what went wrong, then what stands still.
    pub(crate) const fn urgency(self) -> u8 {
        match self {
            Self::Approval | Self::UpdateApproval | Self::Key | Self::SignIn => 0,
            Self::RunFailed | Self::Decision => 1,
            Self::StoppedByComputer | Self::StoppedByMove => 2,
        }
    }
}

/// How the last run went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LastRun {
    /// When it was.
    pub at: Millis,
    /// Whether it failed. Then the automation needs the person while it's on, unless [`Automation::needs`] has something else.
    pub failed: bool,
}
