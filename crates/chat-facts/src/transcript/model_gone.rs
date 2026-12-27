//! The model a Fonso is set to can't answer any more, as its runner says when
//! it refuses a message, ends one that waited, or ends a run.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::model_names::{self, Names};
use crate::phrases::capitalized;
use crate::provider_names;

/// The choice under a message that ended for this: it opens the list of models.
pub const CHOOSE_MODEL: &str = "Choose a model\u{2026}";

/// Which of the two ends it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelEnd {
    /// No key or sign-in is left that the model could run on.
    NotSignedIn,
    /// The model itself is gone, such as one its provider retired.
    Unknown,
}

impl ModelEnd {
    /// What the runner's `code` says of the model; none for every other code.
    pub fn of(code: &str) -> Option<Self> {
        match code {
            "provider_not_signed_in" => Some(Self::NotSignedIn),
            "model_unknown" => Some(Self::Unknown),
            _ => None,
        }
    }

    /// Why nothing was answered, to stand inside a sentence about a Fonso, where
    /// nothing more is known than this ([`ModelGone::why`]).
    pub fn why(self) -> &'static str {
        match self {
            Self::NotSignedIn => "no key or sign-in is left for this Fonso\u{2019}s model",
            Self::Unknown => "this Fonso\u{2019}s model isn\u{2019}t available any more",
        }
    }

    /// The same as a sentence of its own.
    pub fn sentence(self) -> &'static str {
        match self {
            Self::NotSignedIn => "No key or sign-in is left for this Fonso\u{2019}s model.",
            Self::Unknown => "This Fonso\u{2019}s model isn\u{2019}t available any more.",
        }
    }
}

/// Whose model it was, for the words that name neither it nor its provider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whose {
    Fonso,
    /// A quick session's, which no Fonso has.
    Session,
}

/// What an app knows beside the runner's reply for the words about such an end.
#[derive(Clone, Copy, Debug, Default)]
pub struct Naming<'a> {
    /// What a sentence calls the computer that serves the chat
    /// ([`computer_within`](super::computer_within)). None where that can't be
    /// known, and then the words name no computer.
    pub computer: Option<&'a str>,
    /// The names of models that are held. A model without one is called by what its
    /// id makes ([`model_names::made_of_id`]).
    pub models: Option<&'a Names>,
}

/// Such an end, with the model it was about.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelGone {
    pub end: ModelEnd,
    /// The provider's id and the model's, where the runner named both. The
    /// Fonso may be set to another model by now, so without them the end says
    /// nothing about the model it has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<(String, String)>,
}

impl ModelGone {
    /// What the runner's `code` says, with the model its `detail` names.
    pub fn of(code: Option<&str>, detail: Option<&Value>) -> Option<Self> {
        let named = |member: &str| {
            let id = detail?.get(member)?.as_str()?;
            (!id.is_empty()).then(|| id.to_owned())
        };
        Some(Self {
            end: ModelEnd::of(code?)?,
            model: named("provider").zip(named("model")),
        })
    }

    /// The model's id as names are held under it.
    pub fn id(&self) -> Option<String> {
        let (provider, model) = self.model.as_ref()?;
        Some(model_names::id(model, Some(provider)))
    }

    /// Why nothing was answered, to stand inside a sentence, with the provider's
    /// name or the model's. The end alone where the runner named neither, and
    /// for a provider that this app has no name for: its id says nothing to a
    /// person. The model that the chat has by now is never named in its place.
    pub fn why(&self, whose: Whose, naming: Naming<'_>) -> String {
        self.named(naming).unwrap_or_else(|| {
            match (whose, self.end) {
                (Whose::Fonso, end) => end.why(),
                (Whose::Session, ModelEnd::NotSignedIn) => {
                    "no key or sign-in is left for this session\u{2019}s model"
                }
                (Whose::Session, ModelEnd::Unknown) => {
                    "this session\u{2019}s model isn\u{2019}t available any more"
                }
            }
            .to_owned()
        })
    }

    /// The same as a sentence of its own.
    pub fn sentence(&self, whose: Whose, naming: Naming<'_>) -> String {
        let why = self.why(whose, naming);
        // A model's name keeps the letter it begins with.
        let begins_with_a_name = self.end == ModelEnd::Unknown && self.named(naming).is_some();
        if begins_with_a_name {
            format!("{why}.")
        } else {
            format!("{}.", capitalized(&why))
        }
    }

    fn named(&self, naming: Naming<'_>) -> Option<String> {
        let (provider, model) = self.model.as_ref()?;
        let on = naming.computer.map(|computer| format!(" on {computer}"));
        let on = on.unwrap_or_default();
        match self.end {
            ModelEnd::NotSignedIn => {
                let provider = provider_names::known(provider)?;
                Some(format!("no key or sign-in for {provider} is left{on}"))
            }
            ModelEnd::Unknown => {
                let model = match naming.models {
                    Some(names) => model_names::shown(model, Some(provider), names),
                    None => model_names::made_of_id(model),
                };
                (!model.trim().is_empty())
                    .then(|| format!("{model} isn\u{2019}t available{on} any more"))
            }
        }
    }

    /// Whether it was about exactly this model.
    pub fn is_about(&self, provider: &str, model: &str) -> bool {
        self.model
            .as_ref()
            .is_some_and(|(p, m)| p == provider && m == model)
    }
}

#[cfg(test)]
#[path = "../../tests/unit/transcript/model_gone/tests.rs"]
mod tests;
