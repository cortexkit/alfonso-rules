//! Who changed a setting, as far as its computer knows, and what a "no" does to the file.
//!
//! **Nobody signs any of this.** It stands beside the plan and tells the person whom to ask, so it never decides whether the card can be
//! allowed. All of it is left out if a single part doesn't fit the plan, because a name could then stand at another setting than its own.

use phone_signed::{Change, Place};
use serde::Deserialize;

use crate::hidden::is_blank;
use crate::page::{CardText, Fonso, Who};
use crate::raw::Object;

/// The service cuts what a Fonso wrote about its command here. A longer one isn't from it.
const LONGEST: usize = 300;

/// Who changed the file that a setting stands in. That is all the computer knows: it's told about files, not about single settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedBy {
    /// Everybody whose change was noted, in the computer's order. Empty if it knows only that somebody did.
    pub authors: Vec<Author>,
    /// **A person, another program or somebody unknown had a part in it, too.** The names alone aren't the whole story then, and a page
    /// has to say so.
    pub others: bool,
}

/// One of those who changed a settings file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Author {
    /// A Fonso, a worker of one, or a quick session.
    pub who: Who,
    /// The file changed **while a command of theirs ran**, and nobody knows more than that. Never say that they changed it.
    pub by_command: bool,
    /// What they wrote about that command. It can say anything, so it's a quotation.
    pub wrote: Option<CardText>,
}

/// What a "no" does to the settings file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NoDoes {
    /// The computer puts the approved settings back.
    PutsBack,
    /// The file belongs to a project, and the computer never writes there: it stays as it is, and its new values have no effect.
    LeavesTheFile,
    /// The computer hasn't said it. The services of CortexKit up to 0.25.60 don't, and most of theirs put the approved settings back. But a
    /// program that applies its change only after the answer hasn't written anything yet, and then nothing is put back.
    #[default]
    NotSaid,
    /// Something else, which this version doesn't know. Only that it isn't "put back" is certain.
    NotKnown,
}

/// What an older computer says about a project's file. It has no code for it, only these three texts, always in English. The app says the
/// same in its own words, so that nobody can write another meaning onto a button.
const ANSWERS: [(&str, &str); 2] = [
    ("approve", "Use the new settings"),
    ("decline", "Keep the approved ones"),
];
const NOTE: &str =
    "If you keep the approved ones, the file stays as it is and its new values have no effect.";

impl NoDoes {
    pub(crate) fn read<'a>(
        card: &Object<'_>,
        label: impl Fn(&str) -> Option<&'a str>,
        unknown: &mut Vec<String>,
    ) -> Self {
        // A newer one says it by a code, and its English beside it can then change.
        if card.has("declineDoes") {
            return match card.glance::<String>("declineDoes").as_deref() {
                Some("restores_the_file") => Self::PutsBack,
                Some("leaves_the_file") => Self::LeavesTheFile,
                _ => {
                    unknown.push("declineDoes beside the plan".to_owned());
                    Self::NotKnown
                }
            };
        }
        if !card.has("answerNote") {
            return Self::NotSaid;
        }
        let fits = card.glance::<String>("answerNote").as_deref() == Some(NOTE)
            && ANSWERS.iter().all(|(id, words)| label(id) == Some(*words));
        if fits {
            return Self::LeavesTheFile;
        }
        unknown.push("answerNote beside the plan".to_owned());
        Self::NotKnown
    }
}

#[derive(Deserialize)]
struct Row {
    module_id: String,
    path: String,
    project_id: Option<String>,
    #[serde(default)]
    authors: Vec<Noted>,
    #[serde(default)]
    others: bool,
}

#[derive(Deserialize)]
struct Noted {
    /// Absent for a quick session.
    agent_id: Option<String>,
    by: String,
    #[serde(default)]
    worker: bool,
    description: Option<String>,
}

/// Who changed each of these, in the order of the plan. `None` for a change about which nothing is known. The names are left open,
/// because the device's own ones can come or change while the card is open.
pub(crate) fn read(
    card: &Object<'_>,
    changes: &[Change],
    unknown: &mut Vec<String>,
) -> Vec<Option<ChangedBy>> {
    let rows: Option<Vec<Row>> = card.glance("changedBy");
    if let Some(all) = rows.and_then(|rows| placed(rows, changes)) {
        return all;
    }
    if card.has("changedBy") {
        unknown.push("changedBy beside the plan".to_owned());
    }
    vec![None; changes.len()]
}

fn placed(rows: Vec<Row>, changes: &[Change]) -> Option<Vec<Option<ChangedBy>>> {
    let mut all: Vec<Option<ChangedBy>> = vec![None; changes.len()];
    for row in rows {
        let mut its = changes.iter().enumerate().filter(|(_, change)| {
            row.module_id == change.module_id
                && row.path == change.path
                && row.project_id == change.project_id
        });
        let (at, _) = its.next()?;
        let place = all.get_mut(at)?;
        if its.next().is_some() || place.is_some() || (row.authors.is_empty() && !row.others) {
            return None;
        }
        *place = Some(ChangedBy {
            authors: row
                .authors
                .into_iter()
                .map(Noted::author)
                .collect::<Option<_>>()?,
            others: row.others,
        });
    }
    Some(all)
}

impl Noted {
    fn author(self) -> Option<Author> {
        let by_command = match self.by.as_str() {
            "tool" => false,
            "command" => true,
            _ => return None,
        };
        let who = match self.agent_id {
            Some(id) if is_blank(&id) => return None,
            Some(id) => {
                let fonso = Fonso {
                    id,
                    name: None,
                    needs_id: true,
                };
                if self.worker {
                    Who::Worker {
                        of: fonso,
                        title: None,
                    }
                } else {
                    Who::Fonso(fonso)
                }
            }
            None => Who::QuickSession { project: None },
        };
        let wrote = match self.description {
            Some(text) if text.chars().count() > LONGEST => return None,
            text => text.filter(|text| !is_blank(text)),
        };
        Some(Author {
            who,
            by_command,
            wrote: wrote.map(|text| CardText::as_written(crate::unseen::line(&text))),
        })
    }
}

impl ChangedBy {
    /// The same with the names that this device has for the Fonsos.
    pub(crate) fn named(&self, known: &Place) -> Self {
        let mut all = self.clone();
        for author in &mut all.authors {
            if let Who::Fonso(fonso) | Who::Worker { of: fonso, .. } = &mut author.who {
                *fonso = Fonso::from(&known.fonso(&fonso.id, None));
            }
        }
        all
    }
}
