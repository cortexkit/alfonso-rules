//! The files of a message: what the outbox says to whoever brings them to the computer, and what it hears.
//!
//! The outbox knows only their ids. When a message is the first in its line and nothing else holds it back, it asks for
//! its files with [`FileOrder::Bring`] and waits. The answer is a [`Part`] for each of them, or why not.

use serde::{Deserialize, Serialize};

use crate::answer::{self, Stop};
use crate::events::Outcome;
use crate::names::{Address, FileId, MessageId};
use crate::shown::{FileTrouble, Why};

/// How one file goes with a message.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    /// The model gets it.
    Attachment {
        /// The finished upload, as the computer has named it.
        id: String,
        /// The file's name.
        name: String,
        /// Its type.
        mime: String,
    },
    /// It lies in the chat's project, and the text of the message names this path.
    Path(String),
}

/// How the files of a message are wanted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wanted {
    /// The chat. An upload is worth nothing in any other.
    pub to: Address,
    /// Exactly these, in this order.
    pub files: Vec<FileId>,
    /// The message has words, too. Some computers take no message of files alone, and then these go into the project.
    pub has_words: bool,
    /// They go into the chat's project, because the computer has refused them as a part of the message.
    pub into_project: bool,
    /// An earlier try may have arrived. The computer recognizes the next one by the same bytes, so no photo may be made
    /// smaller now.
    pub same_bytes: bool,
    /// The uploads that the computer doesn't have any more, or has given to another message. A file that was brought by
    /// one of them has to be brought anew.
    pub spent: Vec<String>,
}

/// What whoever brings the files has to know.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileOrder {
    /// Bring all files of this message to a chat, and answer with [`Event::Files`](crate::Event::Files) when they are
    /// there or can't be brought. It takes the place of an earlier order for the same message.
    Bring {
        /// The message.
        id: MessageId,
        /// Where to and how.
        wanted: Wanted,
    },
    /// The message waits for something else now. Whatever is there of its files stays, and nobody waits for an answer.
    Rest {
        /// The message.
        id: MessageId,
    },
    /// The message goes on under a new id, and its files are those of the new one. On the storage that is so already.
    ///
    /// When nobody has asked for "Send again", the computer has refused the files as a part of the message, and they go
    /// into the project. The page shows the same message under its new id in the same place.
    Renamed {
        /// The id until now.
        old: MessageId,
        /// The id from now on.
        new: MessageId,
    },
    /// The message doesn't need its files any more. Their lines on the storage are gone, or belong to the field again.
    Free {
        /// The message.
        id: MessageId,
        /// The computer may have given the finished uploads to the message, so they must stay as they are.
        may_be_used: bool,
    },
}

/// What becomes of the files of a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FilesSay {
    /// All of them are there, one [`Part`] for each in their order.
    Ready(Vec<Part>),
    /// One of them can't be brought.
    Stopped {
        /// Why.
        why: FileTrouble,
        /// The computer's code for it, for the details.
        code: Option<String>,
    },
    /// The computer has refused an operation for a reason that isn't about the file, for example because the Fonso moves.
    /// It means the same as if it had been said to the message itself.
    Refused {
        /// The operation.
        operation: &'static str,
        /// The computer's answer.
        outcome: Outcome,
    },
}

/// What is known of the files of one message.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Files {
    pub ids: Vec<FileId>,
    /// What the last try carried. While that one may have arrived, only the same may go again.
    pub given: Vec<Part>,
    /// See [`Wanted::spent`].
    pub spent: Vec<String>,
    /// The chat that has refused them as a part of the message.
    pub into_project: Option<Address>,
    /// The next try needs a new id, because it has another text than the one that was refused.
    pub needs_new_id: bool,
    /// How often the computer didn't have the uploads any more.
    pub lost: u32,
    /// What was brought, and to which chat.
    #[serde(skip)]
    pub ready: Option<(Address, Vec<Part>)>,
    /// The order that has no answer yet.
    #[serde(skip)]
    pub asked: Option<Wanted>,
    /// What is found to be missing while the outbox looks at what is due.
    #[serde(skip)]
    pub wanted: Option<Wanted>,
}

/// What a message can take along now.
pub(crate) enum Carries {
    /// These.
    Parts(Vec<Part>),
    /// They have to be brought first.
    Wants(Wanted),
    /// An earlier try may have arrived, and what is there now would make it another message.
    Another,
}

impl Files {
    pub fn new(ids: Vec<FileId>) -> Self {
        Self {
            ids,
            ..Self::default()
        }
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    /// What can go with a message to this chat.
    pub fn carries(&self, to: &Address, text: &str, in_doubt: bool) -> Carries {
        if self.is_empty() {
            return Carries::Parts(Vec::new());
        }
        if let Some((chat, parts)) = &self.ready
            && chat == to
        {
            // Of a message from another store, nobody may know what the first try carried. Then the computer decides
            // whether it's the same one.
            if in_doubt && !self.given.is_empty() && !is_the_same(&self.given, parts) {
                return Carries::Another;
            }
            return Carries::Parts(parts.clone());
        }
        let is_spent =
            |part: &Part| matches!(part, Part::Attachment { id, .. } if self.spent.contains(id));
        if in_doubt && !self.given.is_empty() && !self.given.iter().any(is_spent) {
            return Carries::Parts(self.given.clone());
        }
        Carries::Wants(Wanted {
            to: to.clone(),
            files: self.ids.clone(),
            has_words: has_words(text),
            into_project: self.into_project.as_ref() == Some(to),
            same_bytes: in_doubt,
            spent: self.spent.clone(),
        })
    }

    /// The computer has no use any more for the uploads that the last try carried.
    pub fn given_is_spent(&mut self) {
        for part in &self.given {
            if let Part::Attachment { id, .. } = part
                && !self.spent.contains(id)
            {
                self.spent.push(id.clone());
            }
        }
        self.ready = None;
    }

    /// Whether the last try had a file for the model with it.
    pub fn has_given_attachments(&self) -> bool {
        let is_attachment = |part: &Part| matches!(part, Part::Attachment { .. });
        self.given.iter().any(is_attachment)
    }

    /// Everything is there.
    pub fn are_ready(&mut self, to: Address, parts: Vec<Part>) {
        self.ready = Some((to, parts));
        // The answer has taken them into account.
        self.spent.clear();
    }

    /// The person sends the message again. What was brought for it stays good, unless the message has a new id.
    pub fn go_again(&mut self) {
        *self = Self {
            ids: std::mem::take(&mut self.ids),
            spent: std::mem::take(&mut self.spent),
            into_project: self.into_project.take(),
            needs_new_id: self.needs_new_id,
            ..Self::default()
        };
    }
}

/// Whether the computer sees the same message with either of them. It compares the files by their bytes and not by their
/// uploads, so another upload of the same file changes nothing.
fn is_the_same(given: &[Part], parts: &[Part]) -> bool {
    let is_same = |(one, other): (&Part, &Part)| match (one, other) {
        (
            Part::Attachment { name, mime, .. },
            Part::Attachment {
                name: its,
                mime: other,
                ..
            },
        ) => name == its && mime == other,
        (Part::Path(one), Part::Path(other)) => one == other,
        _ => false,
    };
    given.len() == parts.len() && given.iter().zip(parts).all(is_same)
}

/// White space alone is nothing that a computer takes for words.
pub(crate) fn has_words(text: &str) -> bool {
    !text.trim().is_empty()
}

/// The words of the message, and a line for each file in the project. The Fonso finds the file by it.
pub(crate) fn text_with_paths(text: &str, parts: &[Part]) -> String {
    let lines: Vec<String> = parts
        .iter()
        .filter_map(|part| match part {
            Part::Path(path) => Some(format!("Uploaded file: {path}")),
            Part::Attachment { .. } => None,
        })
        .collect();
    let lines = lines.join("\n");
    match (has_words(text), lines.is_empty()) {
        (_, true) => text.to_owned(),
        (true, false) => format!("{text}\n\n{lines}"),
        (false, false) => lines,
    }
}

/// Whether this reason, with which a computer has given a message up, says that the files have to go into the project.
pub(crate) fn is_for_the_project(reason: &str) -> bool {
    matches!(
        reason,
        "media_unsupported" | "media_too_large" | "files_need_text"
    )
}

/// Why a message stops when one of its files can't be brought.
pub(crate) fn stop(why: FileTrouble, code: Option<String>) -> Stop {
    let again = match why {
        FileTrouble::NoSpace
        | FileTrouble::Damaged
        | FileTrouble::Lost
        | FileTrouble::NotPermitted => answer::Again::SameId,
        FileTrouble::TooLarge { .. }
        | FileTrouble::NotTaken
        | FileTrouble::FolderChanged
        | FileTrouble::FolderUnsafe
        | FileTrouble::NotOnThisDevice
        | FileTrouble::TooMany
        | FileTrouble::TooLargeTogether { .. } => answer::Again::No,
    };
    Stop {
        why: Why::File(why),
        code,
        causes: None,
        account_reset_at_ms: None,
        again,
        is_final: false,
    }
}
