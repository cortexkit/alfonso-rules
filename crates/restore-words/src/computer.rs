use cause_words::{Names, known_name};
use phone_restore::{Bytes, Card, Causes, Notice, Part, PartState, Phase, Run, State, TaskKey};
use sentences::{Filling, Language, Of, Piece, Sentence};

use crate::{CauseWords, NoticeWords, On, words::computer as w};

/// Everything about the restore on an open computer page. The connection and programs are separate.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComputerWords {
    /// What this computer reports about the restore itself.
    pub run: Option<RunWords>,
    /// Tasks independent of the run shown above them.
    pub checklist: Option<ChecklistWords>,
    /// What became of the last tick, if the machine reports a problem.
    pub notice: Option<NoticeWords>,
}

/// The current run or its outcome, never populated from checklist data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunWords {
    /// The run's own id, for the app, not for display.
    pub id: Option<String>,
    /// The heading for the known state, or a neutral heading for unknown status.
    pub heading: Sentence,
    /// What the run is doing, when there are words for that phase.
    pub phase: Option<Sentence>,
    /// Combined preparation progress, when known and still running.
    pub progress: Option<ProgressWords>,
    /// What happens next, or where the person can go on. This is not a restore action.
    pub continuation: Option<Sentence>,
    /// Present only when the outcome explicitly changed nothing.
    pub unchanged: Option<Sentence>,
    /// Present only when removal of the named lost computer is confirmed.
    pub lost_removed: Option<Sentence>,
    /// Reasons beside this run.
    pub causes: Vec<CauseWords>,
    /// The sheet for the parts in this run, when it lists any.
    pub parts: Option<PartsWords>,
}

/// A byte label and the original facts for the progress bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgressWords {
    /// Both byte counts, to be drawn in the sentence's language.
    pub text: Sentence,
    /// Numeric counts for the app, separate from the label.
    pub bytes: Bytes,
}

/// The parts sheet reached from the run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartsWords {
    /// The same heading as on the run.
    pub heading: Sentence,
    /// The restriction on writing in chats during the restore.
    pub chats: Option<Sentence>,
    /// Parts in the order sent by the computer.
    pub rows: Vec<PartWords>,
}

/// One part of the backup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartWords {
    /// The part's id, never a fallback display name.
    pub id: Option<String>,
    /// The shared name of the part or a neutral label.
    pub title: Sentence,
    /// The part's state, omitted when it is unknown.
    pub state: Option<Sentence>,
    /// This part's prepared and total bytes, when known.
    pub progress: Option<ProgressWords>,
    /// Reasons beside this part.
    pub causes: Vec<CauseWords>,
}

/// The checklist and its own identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChecklistWords {
    /// The checklist's run id, not the displayed run's id.
    pub run: Option<String>,
    /// The checklist heading.
    pub heading: Sentence,
    /// The tasks supplied by the computer, including completed tasks that are still visible.
    pub rows: Vec<TaskWords>,
}

/// One supplied task. [`phone_restore::Restore`] decides whether it can be ticked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskWords {
    /// Pass an offered key back to the facts machine when the person ticks the task.
    pub key: Option<TaskKey>,
    /// Whether the box should look ticked, when known.
    pub done: Option<bool>,
    /// Whether the tick still awaits confirmation.
    pub pending: bool,
    /// The task's words and any shared destination, separate from the tick.
    pub causes: Vec<CauseWords>,
}

/// Word a computer's current card and tick notice. `paired_name` is the current destination's
/// display name; it never substitutes for the name of the lost computer.
pub fn computer(
    card: Option<&Card>,
    notice: (Option<Notice>, Option<&Causes>),
    language: Language,
    paired_name: &str,
    names: &dyn Names,
) -> ComputerWords {
    let on = On {
        language,
        computer: paired_name,
        names,
    };
    ComputerWords {
        run: card
            .and_then(|card| card.run.as_ref())
            .map(|run| on.run(run)),
        checklist: card
            .filter(|card| !card.todo.is_empty())
            .map(|card| ChecklistWords {
                run: card.todo_run.clone(),
                heading: w::checklist(language),
                rows: card
                    .todo
                    .iter()
                    .map(|task| TaskWords {
                        key: task.key.clone(),
                        done: task.done,
                        pending: task.pending,
                        causes: on.causes(task.cause.as_ref(), "callosum", false),
                    })
                    .collect(),
            }),
        notice: notice.0.map(|kind| NoticeWords {
            text: match kind {
                Notice::NotSent => w::tick_not_sent(language),
                Notice::Refused => w::tick_refused(language),
                Notice::MayHaveRun => w::tick_uncertain(language),
            },
            causes: on.causes(notice.1, "callosum", true),
        }),
    }
}

impl On<'_> {
    fn run(&self, run: &Run) -> RunWords {
        let l = self.language;
        let lost = run
            .lost_name
            .as_deref()
            .and_then(|name| Filling::name(name, Of::Computer, None));
        let running = run.state == Some(State::Running);
        let undoing = run.undoing == Some(true) || run.phase == Some(Phase::Undo);
        let interrupted = running && run.alive == Some(false);
        let downloading = running && !interrupted && !undoing && run.phase == Some(Phase::Prepare);
        let mut spending = false;
        let causes = self
            .tell(run.causes.as_ref(), "callosum", false)
            .into_iter()
            .map(|told| {
                if run.state == Some(State::Stopped) && told.code == "spending_history_here" {
                    spending = true;
                    CauseWords {
                        advice: Some(w::spending_advice(l)),
                        ..CauseWords::from(told)
                    }
                } else {
                    CauseWords::from(told)
                }
            })
            .collect();
        let heading = self.heading(run, lost.clone(), interrupted, undoing, spending);
        let continuation = match run.state {
            Some(State::Running) if interrupted => Some(w::starts_again(l, self.paired())),
            Some(State::Running) => Some(w::goes_on(l)),
            Some(State::Stopped | State::Partial | State::Expired | State::Undone) => {
                Some(w::go_on_in_alfonso(l, self.paired()))
            }
            _ => None,
        };
        let unchanged = matches!(
            run.state,
            Some(State::Stopped | State::Partial | State::Expired)
        ) && run.changed == Some(false)
            && run.lost_removed == Some(false);
        let lost_removed = if run.lost_removed == Some(true) && run.lost_this_computer != Some(true)
        {
            lost.map(|name| w::lost_removed(l, name))
        } else {
            None
        };
        RunWords {
            id: run.id.clone(),
            phase: downloading.then(|| w::downloading(l)),
            progress: run
                .bytes
                .filter(|_| downloading)
                .and_then(|bytes| progress(l, bytes)),
            continuation,
            unchanged: unchanged.then(|| w::unchanged(l)),
            lost_removed,
            causes,
            parts: (!run.parts.is_empty()).then(|| PartsWords {
                heading: heading.clone(),
                chats: running.then(|| w::chats(l, self.paired())),
                rows: run.parts.iter().map(|part| self.part(part)).collect(),
            }),
            heading,
        }
    }

    fn heading(
        &self,
        run: &Run,
        lost: Option<Filling>,
        interrupted: bool,
        undoing: bool,
        spending: bool,
    ) -> Sentence {
        let l = self.language;
        match run.state {
            Some(State::Running) if interrupted && undoing => w::undo_interrupted(l),
            Some(State::Running) if interrupted => w::interrupted(l),
            Some(State::Running) if undoing => w::undoing(l),
            Some(State::Running) => match (lost, run.backup_made_at_ms) {
                (Some(name), _) => w::running_named(l, name),
                (_, Some(at)) => w::running_day(l, at),
                _ => w::running(l),
            },
            Some(State::Stopped) if spending => w::spending_stopped(l),
            Some(State::Stopped) if run.phase == Some(Phase::Prepare) => w::download_stopped(l),
            Some(State::Stopped) => w::stopped(l),
            Some(State::Partial) => w::partial(l),
            Some(State::Expired) => w::expired(l),
            Some(State::Undone) => w::undone(l),
            Some(State::Done) => match (lost, run.backup_made_at_ms) {
                (Some(name), _) => w::done_named(l, name),
                (_, Some(at)) => w::done_day(l, at),
                _ => w::done(l),
            },
            Some(State::Other) | None => w::unknown(l),
        }
    }

    fn part(&self, part: &Part) -> PartWords {
        let l = self.language;
        let title = part
            .id
            .as_deref()
            .and_then(|id| known_name(Of::Module, id, l))
            .map_or_else(
                || w::unknown_part(l),
                |name| Sentence {
                    language: l,
                    pieces: vec![Piece::Words(name)],
                },
            );
        let state = match part.state {
            Some(PartState::Waiting | PartState::Held) => Some(w::waiting(l)),
            Some(PartState::Preparing) => Some(w::downloading(l)),
            Some(PartState::Prepared) => Some(w::ready(l)),
            Some(PartState::Placing) => Some(w::placing(l)),
            Some(PartState::Back) => Some(w::back(l)),
            Some(PartState::LeftOut) => Some(w::left_out(l)),
            Some(PartState::AsBefore) => Some(w::as_before(l)),
            Some(PartState::Other) | None => None,
        };
        PartWords {
            id: part.id.clone(),
            title,
            state,
            progress: part.bytes.and_then(|bytes| progress(l, bytes)),
            causes: self.causes(
                part.causes.as_ref(),
                part.id.as_deref().unwrap_or("callosum"),
                false,
            ),
        }
    }
}

fn progress(language: Language, bytes: Bytes) -> Option<ProgressWords> {
    let done = Filling::size(u64::try_from(bytes.done).ok()?);
    let total = Filling::size(u64::try_from(bytes.total).ok()?);
    Some(ProgressWords {
        text: w::bytes(language, done, total),
        bytes,
    })
}
