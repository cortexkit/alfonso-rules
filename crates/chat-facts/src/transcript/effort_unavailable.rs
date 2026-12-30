//! A run that ended because its program couldn't use the effort chosen for its
//! model, as the runner confirms it with the run's error.

use cause_words::{Asked, Causes, Names, Reader, Where, tell};
use chat_words::{Language, Of, text};
use serde_json::{Value, json};

use super::{LastRun, Naming};
use crate::model_names;
use crate::provider_names;

const EFFORT_UNAVAILABLE: &str = "effort_unavailable";

/// Such an end, with all that the runner names of it. The chat may be set to
/// another model or effort by now, so what the runner doesn't name is never
/// taken from there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffortUnavailable {
    /// The id of the program that ran the chat, such as `opencode2`.
    pub program: String,
    /// The effort as the runner names it, such as `xhigh`.
    pub effort: String,
    pub model: String,
    pub provider: String,
}

impl EffortUnavailable {
    /// What an error's `cause` says, with what its `detail` names. None unless
    /// all four ids came: the sentence needs each of them.
    pub(super) fn of(cause: Option<&str>, detail: Option<&Value>) -> Option<Self> {
        if cause != Some(EFFORT_UNAVAILABLE) {
            return None;
        }
        let named = |member: &str| {
            let id = detail?.get(member)?.as_str()?;
            (!id.is_empty() && id.trim() == id).then(|| id.to_owned())
        };
        Some(Self {
            program: named("program")?,
            effort: named("effort")?,
            model: named("model")?,
            provider: named("provider")?,
        })
    }

    /// The model's id as names are held under it.
    pub fn id(&self) -> String {
        model_names::id(&self.model, Some(&self.provider))
    }

    /// What happened and what the person can do about it. None where an id
    /// can't stand in a sentence, or where these words don't have the sentence
    /// in this language: a general one would say less than the run's own ending.
    fn sentence(&self, naming: Naming<'_>, language: Language) -> Option<String> {
        let causes = Causes::from_object(&json!({"causes": [{
            "code": EFFORT_UNAVAILABLE,
            "group": "settings",
            "started": "unknown",
            "values": {
                "program": {"id": self.program},
                "effort": self.effort,
                "model": {"id": self.model},
                "provider": {"id": self.provider},
            },
        }]}))?;
        causes.check().ok()?;
        let asked = Asked {
            module: "thalamus-harness",
            changes: true,
            same_again: false,
            on: Where::Here,
        };
        let names = Known {
            provider: &self.provider,
            naming,
        };
        let reader = Reader {
            language,
            names: &names,
        };
        let told = tell(causes.as_slice(), &asked, &reader)
            .into_iter()
            .next()?;
        if !told.is_known || told.says.language != language {
            return None;
        }
        let mut words = text(&told.says);
        if let Some(help) = &told.help {
            if language != Language::SimplifiedChinese {
                words.push(' ');
            }
            words.push_str(&text(help));
        }
        Some(words)
    }
}

impl LastRun {
    /// The words for a run that ended this way.
    pub(super) fn effort_unavailable_words(
        &self,
        naming: Naming<'_>,
        language: Language,
    ) -> Option<String> {
        let error = self.error.as_ref().filter(|_| self.state == "error")?;
        error.effort_unavailable()?.sentence(naming, language)
    }
}

/// The names that a chat uses in its other lines, too. A program has none of
/// its own there.
struct Known<'a> {
    provider: &'a str,
    naming: Naming<'a>,
}

impl Names for Known<'_> {
    fn name(&self, of: Of, id: &str) -> Option<String> {
        match of {
            Of::Model => Some(self.naming.model_name(self.provider, id)),
            Of::Provider => provider_names::known(id),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "../../tests/unit/transcript/effort_unavailable/tests.rs"]
mod tests;
