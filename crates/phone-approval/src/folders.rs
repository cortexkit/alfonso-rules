//! The choice of a folder is local to the page. A yes still goes through the ordinary option.

use card_words::folders::{self, CardOption};
use sentences::Language;

use crate::card::{Card, Effect, Group};

pub use card_words::folders::Choice as ChosenFolder;

/// The folder answers of one card. The same id on another reading need not name the same folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderChoice {
    /// What the confirmation button would allow.
    pub chosen: ChosenFolder,
    /// The folders that can be chosen, from the narrowest to the widest.
    pub offered: Vec<ChosenFolder>,
}

impl FolderChoice {
    pub(crate) fn for_card(card: &Card, previous: Option<&Self>) -> Option<Self> {
        let tool = card.terms.what.tool.as_ref()?;
        if !card.is_pending() || tool.paths.is_empty() {
            return None;
        }
        let options: Vec<_> = (card.terms.options.iter())
            .map(|option| {
                let folder = match &option.folder {
                    None => None,
                    // The group cannot show these terms of an ordinary option, nor replace a permission's own words.
                    Some(Ok(folder))
                        if option.grant.is_none()
                            && option.group == Group::None
                            && !option.once
                            && option.detail.is_none() =>
                    {
                        Some(folder.as_str())
                    }
                    Some(_) => return None,
                };
                Some(CardOption {
                    id: &option.id,
                    effect: if option.effect == Effect::Grant {
                        "grant"
                    } else {
                        ""
                    },
                    folder,
                })
            })
            .collect::<Option<_>>()?;
        let paths: Vec<_> = tool.paths.iter().map(|one| one.text.as_str()).collect();
        // The language has no bearing on the choices. The words of the page read the same folders in the app's language.
        let group = folders::read(
            &folders::Card {
                operation: tool.operation.as_deref()?,
                options: &options,
                home: tool.home.as_deref(),
                suggested_is: tool.suggested_is.as_deref(),
                paths: &paths,
            },
            Language::English,
        )?;
        let chosen = previous.map_or_else(
            || group.chosen.clone(),
            |old| folders::renewed(&old.chosen, &group),
        );
        let offered = options
            .into_iter()
            .filter_map(|option| {
                Some(ChosenFolder {
                    id: option.id.to_owned(),
                    folder: option.folder?.to_owned(),
                })
            })
            .collect();
        Some(Self { chosen, offered })
    }
}
