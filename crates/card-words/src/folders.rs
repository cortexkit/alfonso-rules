//! The choice of a folder on a card that asks whether a program may read or change a file.
//!
//! From Approvals 0.98.0 on, a card can offer several folders for which a lasting yes counts. The person sees the path once, chooses a folder
//! on it, and reads below it what a yes covers. [`read`] says what to draw, or `None`. **Then the app draws each option as an ordinary button
//! with the label of the card,** so that no answer is lost. This module never hides or changes one.
//!
//! What is answered is the id of the option, and nothing here is part of the answer.

mod emoji;
mod path;
mod shown;
mod words {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

use std::collections::BTreeSet;

use sentences::{Filling, Language, Of, Piece, Sentence};

use path::Path;
use shown::shown;
use words::folders as w;

/// The id of the answer that the asking service suggests. The others end in a number.
const SUGGESTED: &str = "allow_scope";

/// What the card says, in plain values, because not every app reads a card with the same code.
#[derive(Clone, Copy, Debug)]
pub struct Card<'a> {
    /// `operation` of the card: `read` or `write`. With another word there's nothing to choose.
    pub operation: &'a str,
    /// All options in the order of the card, also those without a folder.
    pub options: &'a [CardOption<'a>],
    /// `home` of the card: the home folder on the computer that asks, where it has one. Only macOS and Linux have it, and anything else
    /// counts as absent.
    pub home: Option<&'a str>,
    /// `suggestedIs` of the card. Any word but `project` counts as absent.
    pub suggested_is: Option<&'a str>,
    /// `paths` of the card: the files and folders that it's about.
    pub paths: &'a [&'a str],
}

/// One option of the card.
#[derive(Clone, Copy, Debug)]
pub struct CardOption<'a> {
    /// Its id, which is the answer.
    pub id: &'a str,
    /// `effect`, such as `grant`.
    pub effect: &'a str,
    /// `folder`, if a lasting yes with it counts for a folder that can be chosen.
    pub folder: Option<&'a str>,
}

/// What to draw in the place of all options that have a folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folders {
    /// The title above the path.
    pub title: Sentence,
    /// The path from left to right, down to the narrowest folder that is offered.
    pub parts: Vec<Part>,
    /// What is chosen when the card appears.
    pub chosen: Choice,
}

/// One folder on the path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    /// Its name as it can be drawn: `~` for the home folder, `/`, `C:\` or `\\server\share` where the path begins, and the name of the folder
    /// everywhere else. Draw it whole and with all its spaces.
    ///
    /// A line break and a sign that can't be seen are shown as `U+FFFD`, so read the real name in [`Self::folder`] and never here.
    pub name: String,
    /// The absolute folder, exactly as it is, also if it isn't offered. For what is said or shown about this part, such as by a screen reader.
    /// It can have signs that nobody sees.
    pub folder: String,
    /// What a yes for this folder says, if the card offers it.
    pub answer: Option<Answer>,
}

/// A folder that can be allowed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    /// What to keep while the person is choosing. Its id goes out as the answer.
    pub choice: Choice,
    /// What the yes covers: the line below the path.
    pub covers: Sentence,
    /// The words of the button that gives the yes.
    pub button: Sentence,
}

/// Which answer is chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    /// The id of the option.
    pub id: String,
    /// The absolute folder, exactly as the card has it.
    pub folder: String,
}

/// The folders that can be chosen on this card.
///
/// `None` unless the card offers at least two folders, each lying in the next one, with the suggested one among them and nothing in doubt.
pub fn read(card: &Card<'_>, language: Language) -> Option<Folders> {
    let title = match card.operation {
        "read" => w::title_reading(language),
        "write" => w::title_changes(language),
        _ => return None,
    };
    let offered = offered(card.options)?;
    let (narrowest, widest) = (offered.first()?, offered.last()?);
    let suggested = offered.iter().position(|one| one.id == SUGGESTED)?;
    let says = Says {
        language,
        suggested,
        is_project: card.suggested_is == Some("project"),
        is_folder_of_file: matches!(card.paths, [path]
            if Path::read(path).is_some_and(|path| path.parent() == Some(narrowest.path.text()))),
    };

    // The home folder is shown as `~` only where nothing above it is offered, or that answer would have no place.
    let home = card
        .home
        .and_then(Path::read)
        .filter(|home| !home.is_windows() && !home.is_root() && widest.path.is_in(home));
    let mut parts = Vec::new();
    for folder in narrowest.path.folders() {
        let path = Path::read(folder)?;
        let is_home = home.as_ref().is_some_and(|home| home.text() == folder);
        if home.as_ref().is_some_and(|home| !path.is_in(home)) {
            continue;
        }
        let at = offered.iter().position(|one| one.path.text() == folder);
        parts.push(Part {
            name: if is_home {
                "~".to_owned()
            } else {
                shown(path.name())
            },
            folder: folder.to_owned(),
            answer: at.and_then(|at| Some(says.answer(at, offered.get(at)?))),
        });
    }
    Some(Folders {
        title,
        parts,
        chosen: offered.get(suggested)?.choice(),
    })
}

/// What is chosen after the card was read again: the same as before if the same answer still counts for exactly the same folder, and what the
/// new card suggests otherwise. So a yes never goes to another folder than the one that the person has chosen, only because its id is the same.
pub fn renewed(old: &Choice, new: &Folders) -> Choice {
    let is_there = (new.parts.iter())
        .filter_map(|part| part.answer.as_ref())
        .any(|answer| answer.choice == *old);
    if is_there { old } else { &new.chosen }.clone()
}

struct Offered<'a> {
    id: &'a str,
    path: Path<'a>,
}

impl Offered<'_> {
    fn choice(&self) -> Choice {
        Choice {
            id: self.id.to_owned(),
            folder: self.path.text().to_owned(),
        }
    }
}

/// The options with a folder, from the narrowest to the widest, if nothing about them is in doubt.
fn offered<'a>(options: &[CardOption<'a>]) -> Option<Vec<Offered<'a>>> {
    let mut ids = BTreeSet::new();
    let mut offered: Vec<Offered<'a>> = Vec::new();
    for option in options {
        if !ids.insert(option.id) {
            return None;
        }
        let Some(folder) = option.folder else {
            continue;
        };
        let path = Path::read(folder)?;
        let lies_in_it =
            |narrower: &Offered<'_>| narrower.path.text() != folder && narrower.path.is_in(&path);
        if option.effect != "grant" || !offered.last().is_none_or(lies_in_it) {
            return None;
        }
        offered.push(Offered {
            id: option.id,
            path,
        });
    }
    (offered.len() >= 2).then_some(offered)
}

/// What all answers of a card have in common for their words.
struct Says {
    language: Language,
    /// The place of the suggested answer. The narrowest one stands first.
    suggested: usize,
    /// The suggested folder is a project.
    is_project: bool,
    /// The card is about a single file, and the narrowest folder is the one in which it lies.
    is_folder_of_file: bool,
}

impl Says {
    fn answer(&self, at: usize, one: &Offered<'_>) -> Answer {
        let l = self.language;
        // The name goes in as a finished piece. `Filling::name` would clean it once more and leave signs out.
        let folder = || {
            Filling::words(Sentence {
                language: l,
                pieces: vec![Piece::Name {
                    text: shown(one.path.name()),
                    of: Of::Other,
                    id: None,
                }],
            })
        };
        let is_suggested = at == self.suggested;
        let covers = if is_suggested && self.is_project {
            w::covers_project_suggested(l)
        } else if at == 0 && self.is_folder_of_file {
            if is_suggested {
                w::covers_file_folder_suggested(l)
            } else {
                w::covers_file_folder(l)
            }
        } else if at < self.suggested && self.is_project {
            w::covers_project_folder(l)
        } else if is_suggested {
            w::covers_everything_suggested(l, folder())
        } else {
            w::covers_everything(l, folder())
        };
        Answer {
            choice: one.choice(),
            covers,
            button: w::allow_in(l, folder()),
        }
    }
}
