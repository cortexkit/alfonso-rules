//! A computer's own reason, where it says more than the app's sentence.

use cause_words::{Asked, Reader, Told, tell};
use chat_outbox::{Causes, ComputerId, FonsoId, ForNow, ModelList, PausedBy, To, Why};
use sentences::{JoinMark, Of, Piece, Sentence};

use crate::{Help, Names, Page, Says, Step, stopped::RESTARTED, waiting::VAULT_IS_AWAY};

/// Whether a computer's reason may stand in the place of the app's sentence.
///
/// **A new reason to wait or to stop has to be put in one of the three.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Room {
    /// The app's sentence names exactly what is missing, or what this device knows better than the computer.
    No,
    /// The app's sentence names the kind of trouble. A cause that these words know says more, and the general sentence for one that
    /// they don't know says less.
    ForAKnownOne,
    /// The app's sentence says hardly more than that it was refused.
    ForAny,
}

impl Room {
    pub fn in_a_wait(by: &ForNow) -> Self {
        match by {
            ForNow::Busy
            | ForNow::ModelList(ModelList::Other)
            | ForNow::ReplyPaused(PausedBy::Other(_)) => Self::ForAny,
            ForNow::AccountLimit
            | ForNow::NoAccountNow
            | ForNow::AccountBusy
            | ForNow::SpendCheck
            | ForNow::ModelList(ModelList::Unchecked)
            | ForNow::ReplyPaused(
                PausedBy::SignIn
                | PausedBy::AccountLimit
                | PausedBy::SpendLimit
                | PausedBy::SpendCheck,
            ) => Self::ForAKnownOne,
            ForNow::ModelList(ModelList::Withdrawn | ModelList::Replaced)
            | ForNow::VaultNotOpen
            | ForNow::Restoring { .. }
            | ForNow::ReplyPaused(PausedBy::HeldTool | PausedBy::Restart) => Self::No,
        }
    }

    pub fn after(why: &Why) -> Self {
        match why {
            Why::Refused { by, .. } => Self::in_a_wait(by),
            Why::NotDelivered(Some(reason)) if reason == VAULT_IS_AWAY => Self::No,
            Why::NotDelivered(Some(reason)) if reason == RESTARTED => Self::ForAKnownOne,
            Why::NotDelivered(_)
            | Why::HostRefused(None)
            | Why::RunnerRefused
            | Why::Invalid
            | Why::Unknown => Self::ForAny,
            Why::HostRefused(Some(cause)) => match cause.as_str() {
                "attachment_unreadable"
                | "host_configuration_invalid"
                | "host_version_unsupported"
                | "host_policy_refused" => Self::No,
                _ => Self::ForAny,
            },
            Why::ChatNotRunning
            | Why::Files
            | Why::NoAccount
            | Why::NotAllowed
            | Why::SpendCheckUnavailable => Self::ForAKnownOne,
            Why::MayHaveArrived
            | Why::TakenBack
            | Why::TooLong
            | Why::Moved
            | Why::NotPaired
            | Why::Paused
            | Why::SpendingPlacementChanged
            | Why::CostDeclined
            | Why::NoProgram { .. }
            | Why::ProgramSwitchedOff { .. }
            | Why::NoFolder { .. }
            | Why::NotRestored { .. }
            | Why::NotBackedUp
            | Why::WasMoving
            | Why::ModelGone { .. }
            | Why::Archived
            | Why::Released { .. }
            | Why::NotChecked
            | Why::TooLarge
            | Why::RequestTooLong(_)
            | Why::IdConflict
            | Why::File(_)
            | Why::RoomEnded
            | Why::NotInRoom => Self::No,
        }
    }
}

/// A computer's reason in words.
pub(crate) struct Reason {
    first: Told,
    /// What is behind the first one, if these words know it.
    behind: Option<Sentence>,
    details: Option<String>,
}

/// The app's own names, for the causes.
struct Known<'a>(&'a dyn Names);

impl cause_words::Names for Known<'_> {
    fn name(&self, of: Of, id: &str) -> Option<String> {
        match of {
            Of::Fonso => self.0.fonso(&FonsoId::new(id)),
            Of::Computer => self.0.computer(&ComputerId::new(id)),
            _ => None,
        }
    }
}

impl Page<'_> {
    /// `None` when the app's own sentence stays.
    pub(crate) fn told(&self, causes: Option<&Causes>, room: Room) -> Option<Reason> {
        let causes = causes.filter(|_| room != Room::No)?;
        let list: serde_json::Value = serde_json::from_str(causes.json()).ok()?;
        let causes = cause_words::Causes::from_detail(&serde_json::json!({ "causes": list }))?;
        let asked = Asked {
            // Whoever answers a message, and whoever answers a post.
            module: match self.to {
                To::Fonso { .. } | To::Chat { .. } => "occipital",
                To::Room { .. } => "prefrontal",
            },
            changes: true,
            // The outbox knows whether and when a message goes again, so nothing that a cause says about it is used.
            same_again: true,
            on: self.computer(),
        };
        let reader = Reader {
            language: self.around.language,
            names: &Known(self.around.names),
        };
        let mut told = tell(causes.as_slice(), &asked, &reader).into_iter();
        let first = told.next()?;
        let language = self.around.language;
        if first.says.language != language || !first.is_known && room != Room::ForAny {
            return None;
        }
        let behind = told
            .next()
            .filter(|told| told.is_known && told.says.language == language)
            .map(|told| told.says);
        let details = (!first.is_known || !first.quotes.is_empty())
            .then(|| cause_words::details(&first, causes.first(), None));
        Some(Reason {
            first,
            behind,
            details,
        })
    }
}

impl Reason {
    /// For a message that goes by itself, before the sentence that says when. "Try again later" beside that one would name two ways, but
    /// what only the person can do has to stand here.
    pub fn before_a_promise(&self) -> Sentence {
        let is_up_to_the_person = self.first.step.is_some_and(is_up_to_the_person);
        let help = self.first.help.iter().filter(|_| is_up_to_the_person);
        joined(&self.first.says, help)
    }

    /// For a message that has stopped.
    pub fn whole(&self) -> Sentence {
        joined(&self.first.says, self.behind.iter().chain(&self.first.help))
    }

    /// What the page can do about it, and what somebody needs who looks into it.
    pub fn completes(&self, says: &mut Says) {
        if let Some(help) = self.first.step.and_then(help) {
            says.helps = Some(help);
        }
        says.details.clone_from(&self.details);
    }
}

fn joined<'a>(first: &Sentence, others: impl Iterator<Item = &'a Sentence>) -> Sentence {
    let mut whole = first.clone();
    for one in others {
        let between = whole.language.join_mark(JoinMark::Sentences);
        whole.pieces.push(Piece::Words(between.to_owned()));
        whole.pieces.extend(one.pieces.iter().cloned());
    }
    whole
}

/// Whether the message can only go on once the person has done this. The others are ways that the person can take instead of waiting.
fn is_up_to_the_person(step: Step) -> bool {
    match step {
        Step::SignInAgain
        | Step::OpenSignIns
        | Step::UnlockVault
        | Step::ReplaceKey
        | Step::RemoveOneKey
        | Step::OpenPermissions
        | Step::OpenApprovals
        | Step::SignInToCortexkit => true,
        Step::OpenSettings
        | Step::OpenUpdates
        | Step::UpdateApp
        | Step::RestartModule
        | Step::InstallProgram
        | Step::ChooseModel
        | Step::DownloadModel
        | Step::RaiseLimit
        | Step::OpenProvider
        | Step::OpenFonsos
        | Step::OpenAutomations
        | Step::OpenComputers
        | Step::RepairRoom => false,
    }
}

/// `None` for a page that can't be opened without something that only the cause names.
fn help(step: Step) -> Option<Help> {
    match step {
        Step::SignInAgain | Step::OpenSignIns | Step::ReplaceKey | Step::RemoveOneKey => {
            Some(Help::Step(Step::OpenSignIns))
        }
        Step::ChooseModel => Some(Help::Models),
        Step::UnlockVault
        | Step::OpenPermissions
        | Step::OpenApprovals
        | Step::SignInToCortexkit
        | Step::OpenUpdates
        | Step::UpdateApp
        | Step::RaiseLimit
        | Step::OpenFonsos
        | Step::OpenComputers
        | Step::OpenAutomations => Some(Help::Step(step)),
        Step::OpenSettings
        | Step::RestartModule
        | Step::InstallProgram
        | Step::DownloadModel
        | Step::OpenProvider
        | Step::RepairRoom => None,
    }
}
