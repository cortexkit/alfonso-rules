//! Says what went wrong in a part of CortexKit, in the person's language.
//!
//! A part of CortexKit doesn't know that language. So it sends [`Causes`]: a code for the exact cause, a group, and the values that a
//! sentence needs. [`tell`] turns them into sentences. A code that these words don't know, because the program is newer than the app,
//! gets the general sentence of its group.
//!
//! An approval or a notice never shows a cause or a general fallback. Its own texts are [`Phrase`]s, read by `card-words` all together or not at all.
//!
//! ```
//! use cause_words::{Asked, Causes, Reader, Where, tell};
//! use sentences::{Language, text};
//!
//! let detail = serde_json::json!({"causes": [
//!     {"code": "sign_in_ended", "group": "sign_in", "values": {"provider": {"id": "zai"}}},
//!     {"code": "from_next_year", "group": "limit"},
//! ]});
//! let causes = Causes::from_detail(&detail).unwrap();
//! let asked = Asked { module: "insula", changes: false, same_again: false, on: Where::Here };
//! let reader = Reader { language: Language::choose(["de-AT"]), names: &() };
//! let told = tell(&causes, &asked, &reader);
//!
//! assert_eq!(text(&told[0].says), "Die Anmeldung für Z.AI gilt nicht mehr.");
//! assert_eq!(told[0].step, Some(cause_words::Step::SignInAgain));
//! assert_eq!(text(&told[1].says), "„Nutzungslimits“ hat ein Limit erreicht.");
//! assert!(!told[1].is_known);
//! ```
//!
//! # What the app does
//!
//! - **An error:** show the first entry. If the next one is known, it can stand below as the reason. **The health of a part:** each
//!   entry is a line of its own. Two entries are never joined into one sentence.
//! - Draw the pieces of a sentence as [`sentences`] says, and [`Told::quotes`] below the sentence, each as a quote.
//! - Where a [`Told::command`] is there, show it with a button that copies it, below [`command_title`] for [`Told::command_on`]. The app
//!   never runs it.
//! - Where a [`Told::link`] is there, show [`link_title`] below the sentence as a button that opens the page in the person's browser.
//! - Offer [`Told::can_try_again`] as a harmless button, and only then. Where a [`Told::doubt`] is there, show it.
//! - Where [`Told::is_known`] is false, show the code small, with a button that copies [`details`].

// A panic in this crate would end the whole app on a phone. What doesn't fit gives a general sentence instead.
#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

mod fill;
mod known;
mod phrase;
// The build uses the rest of it.
#[allow(dead_code)]
mod listed;
#[cfg(feature = "lists")]
mod lists;

use std::borrow::Cow;

use sentences::{Filling, Language, Of, Piece, Said, Sentence, outside, outside_up_to};

pub use cortexkit_causes::{Cause, Causes, Group, Phrase, Started, Value};
#[cfg(feature = "lists")]
pub use known::lists;
pub use known::{known_name, provider_company, provider_page, table};
pub use listed::Step;
#[cfg(feature = "lists")]
pub use lists::{line_of, line_of_error};
pub use phrase::{PhraseProblem, phrase, system_question, system_reason};
pub use sentences::Where;

use listed::{Note, known_group};

/// The ids of the CortexKit service itself, which starts all the other parts, and of the program `ck`, which installs and checks them. The
/// causes of `ck` are about other parts, so one that names no part leaves nothing that a button could restart.
const SERVICE: [&str; 3] = ["subc", "daemon", "ck"];

/// What the app asked for when it got the causes.
#[derive(Clone, Debug)]
pub struct Asked<'a> {
    /// The id of the part of CortexKit that answered.
    pub module: &'a str,
    /// Whether the request could cost or change something. A question changes nothing and can be asked again.
    pub changes: bool,
    /// Whether exactly this request can go out once more and is never done twice, because it has an id that the part still knows.
    ///
    /// **Only for as long as the part's own contract says,** counted from the first sending; Usage Limits says 24 hours for a saved
    /// reset. If a part says nothing about it, this is `false`.
    pub same_again: bool,
    /// The computer that this is about.
    pub on: Where,
}

/// Who reads it.
#[derive(Clone, Copy)]
pub struct Reader<'a> {
    /// The person's language.
    pub language: Language,
    /// What the app itself calls things.
    pub names: &'a dyn Names,
}

/// The app's own names, for example what the person has called a computer. They win over every other name.
pub trait Names {
    /// The name of the thing with this id, or `None` if the app doesn't know it.
    fn name(&self, of: Of, id: &str) -> Option<String>;
}

/// No names at all.
impl Names for () {
    fn name(&self, _: Of, _: &str) -> Option<String> {
        None
    }
}

/// One cause in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Told {
    /// Whose code it is.
    pub module: String,
    /// The code, as it came.
    pub code: String,
    /// What kind of trouble it is. A group that this crate doesn't know is `other`.
    pub group: &'static str,
    /// Whether the words are for this very code. If not, they're the general ones of its group.
    pub is_known: bool,
    /// What happened.
    pub says: Sentence,
    /// The same for a small place.
    pub short: Option<Sentence>,
    /// What the person can do.
    pub help: Option<Sentence>,
    /// A command for a terminal that does what [`Told::help`] says. It's the same in every language. A few end in a value of the cause, and
    /// then that's one word of ASCII letters, digits, `.`, `_` and `-`. A cause with any other value there gets the general sentence.
    pub command: Option<Cow<'static, str>>,
    /// Where the command has to be typed, for [`command_title`]. That's [`Asked::on`], and for a few codes a computer that only the
    /// person can choose.
    pub command_on: Where,
    /// The address of a web page that helps with it, with `https://`. It stands in this crate for the code, is the same in every
    /// language, and never comes from the cause. The app shows it below [`link_title`].
    pub link: Option<&'static str>,
    /// What somebody else said about it and none of the sentences has.
    pub quotes: Vec<Quote>,
    /// What a button can do about it.
    pub step: Option<Step>,
    /// Where [`Step::OpenProvider`] leads: the page on which the person sees their account at the provider and pays, with `https://`. It
    /// stands in this crate and never comes from the cause. Every such step has one, because without a page there's no step.
    pub page: Option<&'static str>,
    /// The id of the part of CortexKit that [`step`](Self::step) is about. Mostly it's [`module`](Self::module), but the CortexKit
    /// service, for one, also says that another part has stopped, and then only that part may be restarted.
    pub about: String,
    /// Whether the same request can go out again without any harm.
    pub can_try_again: bool,
    /// That it may have happened all the same. As [`can_try_again`](Self::can_try_again), only the first cause has it.
    pub doubt: Option<Sentence>,
}

/// Words from outside that stand by themselves. The app puts them apart from its own words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quote {
    /// The words.
    pub text: String,
    /// Who said them, if that is known.
    pub from: Option<String>,
}

/// The codes whose command belongs on a computer that only the person can choose. Their help says so, and with the name of the computer that
/// the cause is from above it, the command would say something else.
const COMMAND_ON_A_CHOSEN_ONE: [(&str, &str); 1] = [("plexus", "not_watching")];

/// Puts words to causes, each by itself and in their order.
///
/// Only the first one can say [`Told::can_try_again`] or a [`Told::doubt`]. Each cause speaks of what its own sender knows, and
/// whoever sends the first one knows how it stands with the whole.
pub fn tell(causes: &[Cause], asked: &Asked<'_>, reader: &Reader<'_>) -> Vec<Told> {
    let mut all: Vec<Told> = causes
        .iter()
        .map(|cause| tell_one(cause, asked, reader))
        .collect();
    for later in all.iter_mut().skip(1) {
        later.can_try_again = false;
        later.doubt = None;
    }
    all
}

fn tell_one(cause: &Cause, asked: &Asked<'_>, reader: &Reader<'_>) -> Told {
    // Something that can't be the id of a module names nobody. Then the sentence names the one that answered and passed this on.
    let module = match cause.module.as_deref() {
        None => Some(asked.module),
        named => named.filter(|module| is_module(module)),
    };
    let known = module.and_then(|module| known::words(module, cause, &asked.on, reader));
    let module = module.unwrap_or(asked.module);
    let is_known = known.is_some();
    let started = cause.started.as_ref().map(Started::as_str);
    let known::Words {
        note,
        said,
        command,
        link,
        quotes,
        about,
    } = known.unwrap_or_else(|| {
        let note = Note {
            group: known_group(cause.group.as_str()),
            step: None,
            is_retired: false,
            never_again: false,
            is_phrase: false,
            system_reason: false,
        };
        let said = general(note.group, module, reader);
        known::Words {
            note,
            said,
            command: None,
            link: None,
            quotes: Vec::new(),
            about: None,
        }
    });
    let about = about.unwrap_or_else(|| module.to_owned());
    // No button of a cause restarts the service itself, because that would stop every part of CortexKit.
    let restarts_all = note.step == Some(Step::RestartModule) && SERVICE.contains(&about.as_str());
    let page = (note.step == Some(Step::OpenProvider))
        .then(|| known::page_of(cause))
        .flatten();
    let leads_nowhere = note.step == Some(Step::OpenProvider) && page.is_none();
    Told {
        module: module.to_owned(),
        code: cause.code.clone(),
        group: note.group,
        is_known,
        says: said.says,
        short: said.short,
        help: said.help,
        command,
        command_on: if COMMAND_ON_A_CHOSEN_ONE.contains(&(module, &cause.code)) {
            on_computer("", None, reader.language)
        } else {
            asked.on.clone()
        },
        link,
        quotes,
        step: note.step.filter(|_| !restarts_all && !leads_nowhere),
        page,
        about,
        // `started` stands only on work that costs money or changes something. So a program that says it knows more than the app,
        // also when the app thinks that it has only asked a question.
        can_try_again: !note.never_again
            && match started {
                Some(Started::NO) => true,
                Some(Started::YES) => false,
                Some(_) => asked.same_again,
                None => !asked.changes,
            },
        doubt: match started {
            None | Some(Started::NO | Started::YES) => None,
            // "unknown", or a word that is newer than this crate and must not read as if nothing had happened.
            Some(_) => {
                let doubt = if asked.same_again && !note.never_again {
                    "doubt_same_again"
                } else {
                    "doubt"
                };
                known::general(doubt, reader.language, &[]).map(|said| said.says)
            }
        },
    }
}

/// The sentence of a group. It's true for each of its causes.
fn general(group: &str, module: &str, reader: &Reader<'_>) -> Said {
    let module = fill::thing(Of::Module, module, None, reader.language, reader.names);
    let words = module.and_then(|module| known::general(group, reader.language, &[Some(module)]));
    // The build has checked that each group has a sentence, so this is for a module whose id nobody could read.
    words.unwrap_or_else(|| Said {
        says: Sentence {
            language: Language::English,
            pieces: vec![Piece::Words("Something went wrong.".to_owned())],
        },
        short: None,
        help: None,
        command: None,
        link: None,
        shows: Vec::new(),
    })
}

/// Everything about a cause for whoever repairs it, in English, to be copied. `message` is the program's own message, if there is one.
///
/// It isn't for the page: the person reads the sentence there.
pub fn details(told: &Told, cause: &Cause, message: Option<&str>) -> String {
    let mut lines = vec![format!(
        "{}: {} ({})",
        told.module,
        told.code,
        outside(cause.group.as_str()).unwrap_or_default()
    )];
    // Each on one line and cleaned, so that nothing from outside looks like another line of this.
    const LONGEST: usize = 4_000;
    if let Some(started) = cause
        .started
        .as_ref()
        .and_then(|started| outside(started.as_str()))
    {
        lines.push(format!("Started: {started}"));
    }
    for (name, value) in &cause.values {
        if let (Some(name), Some(value)) = (
            outside(name),
            outside_up_to(&value.to_json().to_string(), LONGEST),
        ) {
            lines.push(format!("{name}: {value}"));
        }
    }
    if let Some(message) = message.and_then(|message| outside_up_to(message, LONGEST)) {
        lines.push(format!("Message: {message}"));
    }
    lines.join("\n")
}

/// What stands above a [`Told::command`]: "In a terminal on this computer:", or the same with the name of the other one.
///
/// ```
/// use cause_words::{command_title, on_computer};
/// use sentences::{Language, text};
///
/// let studio = on_computer("studio", None, Language::English);
/// assert_eq!(text(&command_title(Language::English, &studio)), "In a terminal on studio:");
/// ```
pub fn command_title(language: Language, on: &Where) -> Sentence {
    // It's empty only for a filling that shows nothing, and no computer from [`on_computer`] is one.
    title(
        "command_title",
        language,
        &[Some(Filling::place(on.clone()))],
    )
}

/// What stands on the button that opens a [`Told::link`]: "Open the page".
///
/// ```
/// use cause_words::link_title;
/// use sentences::{Language, text};
///
/// assert_eq!(text(&link_title(Language::English)), "Open the page");
/// ```
pub fn link_title(language: Language) -> Sentence {
    title("link_title", language, &[])
}

/// A pending task's next attempt, not a promise that it will start. Compare the
/// scheduled time and the current time on the same clock, in Unix milliseconds.
pub fn next_try(language: Language, at: Option<i64>, now: i64) -> Option<Sentence> {
    let at = at.filter(|at| *at > now)?;
    Some(title("next_try", language, &[Some(Filling::time(at))]))
}

/// Above the reason a signed answer to “Verify it’s you” did not count.
pub fn answer_not_accepted(language: Language, on: &Where) -> Sentence {
    title(
        "answer_not_accepted",
        language,
        &[Some(Filling::place(on.clone()))],
    )
}

/// Why CortexKit’s GitHub app no longer sends notices for one account. Pass `account` and
/// `reason` from `connections.overview.github_app.ended`, or `account` and `disconnected`
/// from a `github_account_disconnected` reply. Other accounts may still be connected.
/// A new reason must not suggest an action that may be wrong for it.
pub fn github_ended(language: Language, account: &str, reason: Option<&str>) -> Option<Sentence> {
    let id = match reason {
        Some("admin_left") => "github_admin_left",
        Some("app_removed") => "github_app_removed",
        Some("moved") => "github_moved",
        Some("disconnected") => "github_disconnected",
        _ => "github_ended",
    };
    let name = Filling::name(account, Of::Other, None)?;
    known::general(id, language, &[Some(name)]).map(|said| said.says)
}

/// The name of one device in `pair_again`, the list in the answer of `callosum.shared_permissions_use`, for a line of its own. The service
/// writes "Unnamed device" for one that has no name, and only that isn't a name.
///
/// ```
/// use cause_words::device_to_pair_again;
/// use sentences::Language;
///
/// assert_eq!(device_to_pair_again("Pocket", Language::German), "Pocket");
/// assert_eq!(device_to_pair_again("Unnamed device", Language::German), "Gerät ohne Namen");
/// ```
pub fn device_to_pair_again(name: &str, language: Language) -> String {
    outside(name)
        .filter(|name| name != "Unnamed device")
        .unwrap_or_else(|| sentences::text(&title("unnamed_device", language, &[])))
}

/// One of the general sentences by itself. The build has checked that it's there.
fn title(id: &str, language: Language, values: &[Option<Filling>]) -> Sentence {
    known::general(id, language, values).map_or(
        Sentence {
            language,
            pieces: Vec::new(),
        },
        |said| said.says,
    )
}

/// Another computer than the one that the person sits at, for [`Asked::on`]. Without a name that can be shown it's "a computer".
pub fn on_computer(name: &str, id: Option<&str>, language: Language) -> Where {
    Where::On(
        Filling::name(name, Of::Computer, id)
            .unwrap_or_else(|| fill::unnamed(Of::Computer, language)),
    )
}

/// Whether it can be the id of a module.
fn is_module(text: &str) -> bool {
    (1..=cortexkit_causes::MAX_MODULE_CHARS).contains(&text.len())
        && text
            .bytes()
            .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-'))
}
