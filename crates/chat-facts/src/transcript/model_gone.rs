//! The model a Fonso is set to can't answer any more, as its runner says when
//! it refuses a message, ends one that waited, or ends a run.

use chat_words::{Filling, Language, ModelGoneForm, Of, facts, name, text};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::model_names::{self, Names};
use crate::provider_names;

/// The choice under a message that ended for this: it opens the list of models.
pub fn choose_model(language: Language) -> String {
    text(&facts::choose_model(language))
}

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
    pub fn why(self, language: Language) -> String {
        text(&unnamed(Whose::Fonso, self, ModelGoneForm::Part, language))
    }

    /// The same as a sentence of its own.
    pub fn sentence(self, language: Language) -> String {
        text(&unnamed(
            Whose::Fonso,
            self,
            ModelGoneForm::Sentence,
            language,
        ))
    }
}

/// Whose model it was, for the words that name neither it nor its provider.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Whose {
    #[default]
    Fonso,
    /// A quick session's, which no Fonso has.
    Session,
}

/// What an app knows beside the runner's reply for the words about such an end.
#[derive(Clone, Copy, Debug, Default)]
pub struct Naming<'a> {
    /// Whose chat it is.
    pub whose: Whose,
    /// What a sentence calls the computer that serves the chat
    /// ([`computer_within`](super::computer_within)). None where that can't be
    /// known, and then the words name no computer.
    pub computer: Option<&'a str>,
    /// The names of models that are held. A model without one is called by what its
    /// id makes ([`model_names::made_of_id`]).
    pub models: Option<&'a Names>,
}

impl Naming<'_> {
    /// What a sentence calls this model of this provider.
    pub(super) fn model_name(&self, provider: &str, model: &str) -> String {
        match self.models {
            Some(names) => model_names::shown(model, Some(provider), names),
            None => model_names::made_of_id(model),
        }
    }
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
    pub fn why(&self, whose: Whose, naming: Naming<'_>, language: Language) -> String {
        self.render(whose, naming, ModelGoneForm::Part, language)
    }

    /// The same as a sentence of its own.
    pub fn sentence(&self, whose: Whose, naming: Naming<'_>, language: Language) -> String {
        self.render(whose, naming, ModelGoneForm::Sentence, language)
    }

    pub(super) fn no_answer(&self, whose: Whose, naming: Naming<'_>, language: Language) -> String {
        self.render(whose, naming, ModelGoneForm::NoAnswer, language)
    }

    fn render(
        &self,
        whose: Whose,
        naming: Naming<'_>,
        form: ModelGoneForm,
        language: Language,
    ) -> String {
        text(
            &self
                .named(naming, form, language)
                .unwrap_or_else(|| unnamed(whose, self.end, form, language)),
        )
    }

    fn named(
        &self,
        naming: Naming<'_>,
        form: ModelGoneForm,
        language: Language,
    ) -> Option<chat_words::Sentence> {
        let (provider, model) = self.model.as_ref()?;
        let computer = naming
            .computer
            .and_then(|computer| Filling::name(computer, Of::Computer, None));
        match self.end {
            ModelEnd::NotSignedIn => {
                let provider = provider_names::known(provider)?;
                Some(facts::model_gone_sign_in_provider(
                    language,
                    computer,
                    form,
                    name(&provider, Of::Provider),
                ))
            }
            ModelEnd::Unknown => {
                let model = naming.model_name(provider, model);
                let model = Filling::name(&model, Of::Model, None)?;
                Some(facts::model_gone_unknown_model(
                    language, computer, model, form,
                ))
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

fn unnamed(
    whose: Whose,
    end: ModelEnd,
    form: ModelGoneForm,
    language: Language,
) -> chat_words::Sentence {
    let sentence = match (whose, end) {
        (Whose::Fonso, ModelEnd::NotSignedIn) => facts::model_gone_sign_in_fonso,
        (Whose::Fonso, ModelEnd::Unknown) => facts::model_gone_unknown_fonso,
        (Whose::Session, ModelEnd::NotSignedIn) => facts::model_gone_sign_in_session,
        (Whose::Session, ModelEnd::Unknown) => facts::model_gone_unknown_session,
    };
    sentence(language, form)
}

#[cfg(test)]
#[path = "../../tests/unit/transcript/model_gone/tests.rs"]
mod tests;
