//! The table that the build has made of `words/`.

use std::borrow::Cow;

use cortexkit_causes::{Cause, Value};
use sentences::{Filling, Kind, Language, Of, Said, Table, Where};

use crate::{
    Quote, Reader, fill,
    listed::{COMPANY, Note, PAGE, PROVIDER},
};

/// The name under which a cause of one part of CortexKit says that it's about another part.
const MODULE: &str = "module";

/// The commands that end in a value of their cause: the part of CortexKit, the code and the name of the value. The words have only the part
/// before it, because a command there is one line without values.
const COMMAND_ENDS_IN: [(&str, &str, &str); 1] = [("callosum", "identity_put_aside", "name")];
/// The longest value that a command can end in, in characters.
const LONGEST_IN_A_COMMAND: usize = 128;

mod words {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}
/// The names that are the same in every language, as `build/words.rs` writes them.
const NAMES: &str = include_str!(concat!(env!("OUT_DIR"), "/names.txt"));

/// The table itself, for whoever wants to know how large it is.
pub fn table() -> &'static Table<'static> {
    &words::TABLE
}

/// The list of causes of each part of CortexKit that has words, as text.
#[cfg(feature = "lists")]
pub fn lists() -> &'static [&'static str] {
    include!(concat!(env!("OUT_DIR"), "/lists.rs"))
}

/// Everything that this crate has for a cause.
pub(crate) struct Words {
    pub(crate) note: Note,
    pub(crate) said: Said,
    pub(crate) command: Option<Cow<'static, str>>,
    pub(crate) link: Option<&'static str>,
    /// What came with the cause from outside and stands in none of the sentences.
    pub(crate) quotes: Vec<Quote>,
    /// The id of the other part of CortexKit that the cause is about, if it names one.
    pub(crate) about: Option<String>,
}

/// The command of a cause, with its value if it ends in one. `Err` if that value can't stand in a command.
fn command(
    module: &str,
    cause: &Cause,
    fixed: Option<&'static str>,
) -> Result<Option<Cow<'static, str>>, ()> {
    let ends_in = (COMMAND_ENDS_IN.iter())
        .find(|(whose, code, _)| *whose == module && *code == cause.code)
        .map(|(_, _, name)| *name);
    let (Some(fixed), Some(name)) = (fixed, ends_in) else {
        return Ok(fixed.map(Cow::Borrowed));
    };
    match cause.values.get(name) {
        Some(Value::String(value)) if is_plain(value) => {
            Ok(Some(Cow::Owned(format!("{fixed} {value}"))))
        }
        _ => Err(()),
    }
}

/// Whether a value from outside is one plain word in every terminal. A person copies the command and runs it, so nothing in the value may
/// begin another command, be read as an option (`-`) or stand for a hidden file or a folder (`.`).
fn is_plain(value: &str) -> bool {
    value.len() <= LONGEST_IN_A_COMMAND
        && value.starts_with(|first: char| first.is_ascii_alphanumeric() || first == '_')
        && (value.bytes())
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

/// The words for a cause, if this crate has them and all values fit.
pub(crate) fn words(module: &str, cause: &Cause, on: &Where, reader: &Reader<'_>) -> Option<Words> {
    let entry = words::TABLE.find(&format!("{module}/{}", cause.code))?;
    let note = Note::from_number(entry.note());
    if note.is_phrase {
        return None;
    }
    // A sentence that sends the person to a command is of no use without it.
    let command = command(module, cause, entry.command()).ok()?;
    let message = entry.message(reader.language)?;
    let language = message.language;
    let wants = entry.wants();
    let mut values = Vec::with_capacity(wants.len());
    for wanted in &wants {
        values.push(match (&wanted.kind, cause.values.get(wanted.name)) {
            (Kind::Place, _) => Some(Filling::place(on.clone())),
            // Only a list without a value of this name gives it to its sentences.
            (Kind::Thing(Of::Provider), None)
                if wanted.name == COMPANY && cause.values.contains_key(PROVIDER) =>
            {
                Some(fill::company(
                    cause.values.get(PROVIDER)?,
                    language,
                    reader.names,
                )?)
            }
            (_, None) if wanted.is_optional => None,
            // A value that is missing, or that has another form than the list says, makes it a code that nobody knows here.
            (_, None) => return None,
            // Whatever a newer version waits for, this work is still waiting for a model.
            (Kind::Choice(options), Some(Value::String(awaited)))
                if module == "prefrontal"
                    && cause.code == "task_waits_for_model"
                    && wanted.name == "waits_for"
                    && !options.contains(&awaited.as_str()) =>
            {
                Some(Filling::choice("other"))
            }
            (Kind::Choices(options), Some(Value::Choices { choices, total })) => {
                let filling = fill::choices_value(options, choices, *total, false)?;
                if filling.is_none() && !wanted.is_optional {
                    return None;
                }
                filling
            }
            (kind, Some(value)) => Some(fill::value(kind, value, language, reader.names)?),
        });
    }
    let said = message.say(&values)?;
    let quotes = wants
        .iter()
        .zip(&said.shows)
        .filter(|(wanted, is_shown)| wanted.kind == Kind::Quote && !**is_shown)
        .filter_map(|(wanted, _)| fill::quote(cause.values.get(wanted.name)?))
        .collect();
    let about = wants
        .iter()
        .find(|wanted| wanted.name == MODULE && wanted.kind == Kind::Thing(Of::Module))
        .and_then(|_| match cause.values.get(MODULE)? {
            Value::Thing { id, .. } => Some(id.clone()),
            _ => None,
        });
    Some(Words {
        note,
        said,
        command,
        link: entry.link(),
        quotes,
        about,
    })
}

/// One of the general sentences.
pub(crate) fn general(id: &str, language: Language, values: &[Option<Filling>]) -> Option<Said> {
    let entry = words::TABLE.find(&format!("@general/{id}"))?;
    entry.message(language)?.say(values)
}

/// What a provider, a program or a part of CortexKit is called, for a sentence that isn't about a cause. `None` for an id that this
/// crate doesn't know, and for everything that only the app can name. Then the app says a word such as "a provider" and never the id.
///
/// ```
/// use cause_words::known_name;
/// use sentences::{Language, Of};
///
/// assert_eq!(known_name(Of::Provider, "openai", Language::French).as_deref(), Some("OpenAI"));
/// assert_eq!(known_name(Of::Module, "insula", Language::German).as_deref(), Some("Nutzungslimits"));
/// assert_eq!(known_name(Of::Provider, "nobody-knows-it", Language::English), None);
/// ```
pub fn known_name(of: Of, id: &str, language: Language) -> Option<String> {
    match of {
        Of::Provider => same_everywhere("provider", id).map(str::to_owned),
        Of::Program => same_everywhere("program", id).map(str::to_owned),
        Of::Module => part(id, language),
        Of::Fonso
        | Of::Computer
        | Of::Project
        | Of::Model
        | Of::Other
        | Of::Workspace
        | Of::Plugin
        | Of::Address => None,
    }
}

/// The page on which a person sees their account at this provider and pays, for a button that isn't about a cause. `None` if this crate
/// doesn't know one, and then there's no such button.
///
/// ```
/// use cause_words::provider_page;
///
/// assert_eq!(provider_page("elevenlabs"), Some("https://elevenlabs.io/app/subscription"));
/// assert_eq!(provider_page("nobody-knows-it"), None);
/// ```
pub fn provider_page(id: &str) -> Option<&'static str> {
    same_everywhere(PAGE, id)
}

/// The company behind this provider, for the button that opens [`provider_page`]: "Open Anthropic". Where the company is called like its
/// service, it's that name. It's the same in every language. `None` for a provider that this crate doesn't know.
///
/// ```
/// use cause_words::provider_company;
///
/// assert_eq!(provider_company("elevenlabs"), Some("ElevenLabs"));
/// assert_eq!(provider_company("nobody-knows-it"), None);
/// ```
pub fn provider_company(id: &str) -> Option<&'static str> {
    same_everywhere("company", id).or_else(|| same_everywhere("provider", id))
}

/// The page of the provider that this cause names.
pub(crate) fn page_of(cause: &Cause) -> Option<&'static str> {
    match cause.values.get(PROVIDER)? {
        Value::Thing { id, .. } => provider_page(id),
        _ => None,
    }
}

/// The name of a part of CortexKit in this language.
pub(crate) fn part(id: &str, language: Language) -> Option<String> {
    let entry = words::TABLE.find(&format!("@part/{id}"))?;
    let said = entry.message(language)?.say(&[])?;
    Some(sentences::text(&said.says))
}

/// The name of something that is called the same everywhere, such as a provider.
pub(crate) fn same_everywhere(kind: &str, id: &str) -> Option<&'static str> {
    NAMES.lines().find_map(|line| {
        let name = line.strip_prefix(kind)?.strip_prefix('\t')?;
        name.strip_prefix(id)?.strip_prefix('\t')
    })
}
