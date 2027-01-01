//! Why a part isn't well, as facts for which the apps have sentences of their own in the person's language.

use std::fmt;

use cause_words::{Asked, Cause, Names, Reader, Value, Where, on_computer, tell};
use sentences::{Language, Of, Sentence};
use serde_json::value::RawValue;
use service_answers::answer::{Fields, plain};

use crate::phone::ComputerName;

/// The causes of one part. A computer sends at most so many.
const CAUSES: usize = 8;
/// One cause in bytes. The longest that can be sent has about so many.
const CAUSE: usize = 16 * 1024;
/// The values of one cause.
const VALUES: usize = 16;
/// The members of a cause that count here.
const MEMBERS: [&str; 4] = ["code", "group", "module", "values"];

/// Code that many parts are built with, and the CortexKit service, which starts them. None of them is a part with a row of its own, and a
/// part passes their causes on as its own trouble, such as a full disk.
const SHARED: [&str; 5] = [
    "cortexkit-store",
    "cortexkit-tls",
    "llm-runner",
    "subc",
    "daemon",
];
/// The value with which a cause of [`SHARED`] names the part that it's about.
const PART: &str = "module";

/// The causes that a computer has sent for a part, the most important first.
#[derive(Clone, Default, PartialEq)]
pub(crate) struct Listed(Vec<Cause>);

// No number in JSON is unequal to itself.
impl Eq for Listed {}

/// Only how many they are: a cause can have names and quotes in it, and they stay out of every log.
impl fmt::Debug for Listed {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "{} causes", self.0.len())
    }
}

impl Listed {
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Reads the causes of the part with this id. One that can't be read costs only itself.
    pub(crate) fn read(raw: &RawValue, part: &str) -> Self {
        let list: Vec<&RawValue> = serde_json::from_str(raw.get()).unwrap_or_default();
        let causes = list.into_iter().take(CAUSES).filter_map(read_cause);
        Self(causes.filter(|cause| is_about(cause, part)).collect())
    }
}

fn read_cause(raw: &RawValue) -> Option<Cause> {
    if raw.get().len() > CAUSE {
        return None;
    }
    let fields = Fields::of(raw);
    // Nobody can say which of two counts.
    let is_twice = |name: &&str| fields.all().filter(|(field, _)| field == name).count() > 1;
    if MEMBERS.iter().any(is_twice) {
        return None;
    }
    let cause: Cause = plain(raw).ok()?;
    // A module that isn't text would be read as none, and then the cause would count as one of this part.
    let has_clear_module = fields.one("module").is_none() || cause.module.is_some();
    (has_clear_module && cause.values.len() <= VALUES).then_some(cause)
}

/// Whether a cause is this part's own trouble. One that it has only heard from another part says nothing about this one.
fn is_about(cause: &Cause, part: &str) -> bool {
    let Some(module) = cause.module.as_deref().filter(|module| *module != part) else {
        return true;
    };
    let names_another =
        matches!(cause.values.get(PART), Some(Value::Thing { id, .. }) if id != part);
    SHARED.contains(&module) && !names_another
}

/// What a computer says is wrong with one of its parts, with everything that a sentence about it needs. An app only keeps it, and
/// [`words::says`](crate::words::says) makes the sentence.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Causes {
    listed: Listed,
    /// The part's id.
    part: String,
    /// The part's name as it stands in the row. `None` if it's only the id.
    name: Option<String>,
    /// The computer, or `None` if the app runs on it.
    computer: Option<ComputerName>,
}

/// Without what the causes say, like a [`Served`](crate::Served).
impl fmt::Debug for Causes {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "Causes({}: {:?})", self.part, self.listed)
    }
}

impl Causes {
    pub(crate) fn new(
        listed: &Listed,
        part: &str,
        name: String,
        computer: Option<ComputerName>,
    ) -> Self {
        Self {
            listed: listed.clone(),
            part: part.to_owned(),
            name: Some(name).filter(|name| name != part),
            computer,
        }
    }

    /// The first one for which there are words, in them.
    pub(crate) fn sentence(&self, language: Language) -> Option<Sentence> {
        let asked = Asked {
            module: &self.part,
            changes: false,
            same_again: false,
            on: match &self.computer {
                None => Where::Here,
                Some(ComputerName { id, name }) => on_computer(name, Some(id), language),
            },
        };
        let reader = Reader {
            language,
            names: self,
        };
        tell(&self.listed.0, &asked, &reader)
            .into_iter()
            .find(|told| told.is_known)
            .map(|told| told.says)
    }
}

/// The sentence calls the part as its row does.
impl Names for Causes {
    fn name(&self, of: Of, id: &str) -> Option<String> {
        self.name
            .clone()
            .filter(|_| of == Of::Module && id == self.part)
    }
}
