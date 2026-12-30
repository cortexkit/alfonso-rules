//! The folder group in the language of the page.

use card_words::folders::{self, CardOption};
use phone_approval::Page;
use sentences::{Language, Sentence};

/// Words and parts to draw in place of the ordinary folder buttons.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderWords {
    /// The title above the path.
    pub title: Sentence,
    /// From the start of the path down to the narrowest folder.
    pub parts: Vec<FolderPart>,
    /// What a yes for the chosen folder covers.
    pub covers: Sentence,
    /// The confirmation button's label.
    pub button: Sentence,
    /// The ordinary option id for the confirmation button. Take readiness and hints from that option.
    pub option: String,
}

/// One part of the path shown in the folder group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderPart {
    /// The name to draw, whole, with all its spaces.
    pub name: String,
    /// The absolute folder as filed, including any characters that are not drawn in `name`.
    pub folder: String,
    /// The option id, if this folder can be selected.
    pub option: Option<String>,
    /// This is the chosen folder.
    pub is_chosen: bool,
    /// This part lies on the path through the chosen folder, including that folder itself.
    pub is_on_path: bool,
}

pub(crate) fn words(page: &Page, language: Language) -> Option<FolderWords> {
    let group = page.folder_choice.as_ref()?;
    let tool = page.what.as_ref()?.tool.as_ref()?;
    let options: Vec<_> = group
        .offered
        .iter()
        .map(|one| CardOption {
            id: &one.id,
            effect: "grant",
            folder: Some(&one.folder),
        })
        .collect();
    let paths: Vec<_> = tool.paths.iter().map(|one| one.text.as_str()).collect();
    let read = folders::read(
        &folders::Card {
            operation: tool.operation.as_deref()?,
            options: &options,
            home: tool.home.as_deref(),
            suggested_is: tool.suggested_is.as_deref(),
            paths: &paths,
        },
        language,
    )?;
    let at = read.parts.iter().position(|part| {
        part.answer
            .as_ref()
            .is_some_and(|answer| answer.choice == group.chosen)
    })?;
    let answer = read.parts.get(at)?.answer.as_ref()?;
    let (covers, button) = (answer.covers.clone(), answer.button.clone());
    Some(FolderWords {
        title: read.title,
        parts: read
            .parts
            .into_iter()
            .enumerate()
            .map(|(index, part)| FolderPart {
                name: part.name,
                folder: part.folder,
                option: part.answer.map(|answer| answer.choice.id),
                is_chosen: index == at,
                is_on_path: index <= at,
            })
            .collect(),
        covers,
        button,
        option: group.chosen.id.clone(),
    })
}
