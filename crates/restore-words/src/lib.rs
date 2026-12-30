//! Typed words for Connected Devices and Automations. The facts crates own the actions.

mod computer;
mod review;
mod words {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

use cause_words::{Asked, Causes, Names, Reader, Step, on_computer, tell};
use phone_restore::Causes as Detail;
use sentences::{Language, Sentence, Where};

pub use computer::{
    ChecklistWords, ComputerWords, PartWords, PartsWords, ProgressWords, RunWords, TaskWords,
    computer,
};
pub use review::{
    AutomationRowWords, AutomationWords, ChoiceWords, CountedLink, ReminderWords, RemindersWords,
    ReviewButtons, ReviewCardWords, ReviewDetailWords, ReviewNoticeWords, automation_row,
    automations, some_not_listed,
};

/// A shared cause's sentences, without any service error prose or retry instruction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CauseWords {
    /// What the cause says in the app's words.
    pub text: Sentence,
    /// Advice, when the shared cause has any.
    pub advice: Option<Sentence>,
    /// A shared destination, not permission to change anything.
    pub step: Option<CauseStep>,
}

/// Where [`cause_words`] says the app can direct the person for help.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CauseStep {
    /// What the app can open or help with.
    pub step: Step,
    /// The part the step is about, not a display name.
    pub about: String,
}

/// A notice with the app's own sentence and any structured explanations beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoticeWords {
    /// The whole notice.
    pub text: Sentence,
    /// Causes in the order sent by the computer.
    pub causes: Vec<CauseWords>,
}

/// The label in the computer list. Use only when a held part's refusal identifies this restore.
pub fn list_label(language: Language) -> Sentence {
    words::computer::list_label(language)
}

struct On<'a> {
    language: Language,
    computer: &'a str,
    names: &'a dyn Names,
}

impl On<'_> {
    fn paired(&self) -> Where {
        on_computer(self.computer, None, self.language)
    }

    fn tell(&self, detail: Option<&Detail>, module: &str, changes: bool) -> Vec<cause_words::Told> {
        let Some(causes) = detail
            .and_then(|detail| serde_json::from_str::<serde_json::Value>(detail.json()).ok())
            .and_then(|list| Causes::from_detail(&serde_json::json!({ "causes": list })))
        else {
            return Vec::new();
        };
        let asked = Asked {
            module,
            changes,
            same_again: false,
            on: on_computer(self.computer, None, self.language),
        };
        let reader = Reader {
            language: self.language,
            names: self.names,
        };
        tell(causes.as_slice(), &asked, &reader)
    }

    fn causes(&self, detail: Option<&Detail>, module: &str, changes: bool) -> Vec<CauseWords> {
        self.tell(detail, module, changes)
            .into_iter()
            .map(CauseWords::from)
            .collect()
    }
}

impl From<cause_words::Told> for CauseWords {
    fn from(told: cause_words::Told) -> Self {
        Self {
            text: told.says,
            advice: told.help,
            step: told.step.map(|step| CauseStep {
                step,
                about: told.about,
            }),
        }
    }
}
