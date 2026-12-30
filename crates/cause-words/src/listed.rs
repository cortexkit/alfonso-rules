//! What the build writes down for each code beside its words. The build and the crate both compile this file, so they agree.

use cortexkit_causes::{Group, ThingOf, ValueSpec, ValueType};
use sentences::{Kind, Of, Wanted};

macro_rules! steps {
    ($($(#[$doc:meta])* $step:ident $word:literal,)*) => {
        /// What a button beside a cause does. Each app opens its own page for it.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Step { $($(#[$doc])* $step,)* }

        impl Step {
            /// All of them. A build writes the place in this list, so the order is free to change with any version.
            pub const ALL: &'static [Self] = &[$(Self::$step,)*];

            /// Its word in the file `steps.json`.
            pub const fn word(self) -> &'static str {
                match self { $(Self::$step => $word,)* }
            }
        }
    };
}

steps! {
    /// Signing in once more to the provider that the cause names.
    SignInAgain "sign_in_again",
    /// The page with all sign-ins and keys, to add or remove one.
    OpenSignIns "open_sign_ins",
    /// Unlocking the saved keys.
    UnlockVault "unlock_vault",
    /// Saving another key in the place of this one.
    ReplaceKey "replace_key",
    /// Choosing which of two keys goes.
    RemoveOneKey "remove_one_key",
    /// The settings of the part of CortexKit in [`Told::about`](crate::Told::about).
    OpenSettings "open_settings",
    /// Its permissions.
    OpenPermissions "open_permissions",
    /// The approvals that wait for the person.
    OpenApprovals "open_approvals",
    /// Signing that computer in to the CortexKit account once more. [`Step::SignInAgain`] is for a provider.
    SignInToCortexkit "sign_in_to_cortexkit",
    /// The updates of CortexKit on that computer.
    OpenUpdates "open_updates",
    /// The update of the app itself: the store of a phone, or the computer app's own update.
    UpdateApp "update_app",
    /// Starting the part of CortexKit in [`Told::about`](crate::Told::about) anew. It isn't always the part whose cause it is.
    RestartModule "restart_module",
    /// Installing the program that the cause names.
    InstallProgram "install_program",
    /// Choosing another model.
    ChooseModel "choose_model",
    /// A page where a model that runs on that computer is downloaded.
    DownloadModel "download_model",
    /// The page with the limit that is used up.
    RaiseLimit "raise_limit",
    /// The provider's own page on the web, [`Told::page`](crate::Told::page).
    OpenProvider "open_provider",
    /// The person's Fonsos, to wake those that are asleep.
    OpenFonsos "open_fonsos",
    /// The person's automations.
    OpenAutomations "open_automations",
    /// Repairing the room that the refused request was about. No value names the room, because the app knows it from its request.
    RepairRoom "repair_room",
    /// The account's computer list. A restore can leave the person to identify the lost computer.
    OpenComputers "open_computers",
}

/// The name under which a sentence finds the computer that it's about. No list has to name it, because the app knows it.
pub const COMPUTER: &str = "computer";

/// The name under which a sentence finds the company behind its [`PROVIDER`], for where the company does something: "Anthropic
/// didn't answer", beside "the sign-in for Claude". No list names it, because it follows from the provider.
pub const COMPANY: &str = "company";
/// The name of the provider in a list.
pub const PROVIDER: &str = "provider";
/// Where `names.json` has the page of a provider on which a person sees their account and pays.
pub const PAGE: &str = "page";

/// The values of a code as a table of words has them: those of its list, and behind them the company and the computer, which no list
/// names. A cause always has a computer; a phrase has one on a notice and none on a card.
pub fn wants(values: &[ValueSpec]) -> Vec<Wanted<String>> {
    let mut wants: Vec<_> = values
        .iter()
        .map(|value| Wanted {
            name: value.name.clone(),
            kind: kind(value),
            is_optional: value.optional,
        })
        .collect();
    // A list may use these two names for something of its own, and then its sentences mean that.
    let provider = wants
        .iter()
        .find(|value| value.name == PROVIDER && value.kind == Kind::Thing(Of::Provider));
    if let Some(is_optional) = provider.map(|provider| provider.is_optional)
        && !wants.iter().any(|value| value.name == COMPANY)
    {
        wants.push(Wanted {
            name: COMPANY.to_owned(),
            kind: Kind::Thing(Of::Provider),
            is_optional,
        });
    }
    if !wants.iter().any(|value| value.name == COMPUTER) {
        wants.push(Wanted {
            name: COMPUTER.to_owned(),
            kind: Kind::Place,
            is_optional: false,
        });
    }
    wants
}

fn kind(value: &ValueSpec) -> Kind<String> {
    match value.value_type {
        ValueType::Thing => Kind::Thing(match value.of.as_ref().map(ThingOf::as_str) {
            Some(ThingOf::FONSO) => Of::Fonso,
            Some(ThingOf::COMPUTER) => Of::Computer,
            Some(ThingOf::PROJECT) => Of::Project,
            Some(ThingOf::PROVIDER) => Of::Provider,
            Some(ThingOf::PROGRAM) => Of::Program,
            Some(ThingOf::MODULE) => Of::Module,
            Some(ThingOf::MODEL) => Of::Model,
            _ => Of::Other,
        }),
        ValueType::Names => Kind::Names,
        ValueType::Quote => Kind::Quote,
        ValueType::Choice => Kind::Choice(value.options.clone().unwrap_or_default()),
        ValueType::Choices => Kind::Choices(value.options.clone().unwrap_or_default()),
        ValueType::Count => Kind::Count,
        ValueType::Size => Kind::Size,
        ValueType::Money => Kind::Money,
        ValueType::Time => Kind::Time,
        ValueType::Duration => Kind::Duration,
        // A type that is newer than this crate can't be parsed, so only names are left.
        _ => Kind::Name,
    }
}

/// What is known of a code beside its words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    /// The word of its group.
    pub group: &'static str,
    /// What its button does.
    pub step: Option<Step>,
    /// Whether nobody sends it any more.
    pub is_retired: bool,
    /// Whether another try can't help, although nothing was started.
    pub never_again: bool,
    /// Whether this entry is a phrase rather than a cause.
    pub is_phrase: bool,
    /// Whether the phrase belongs in the system's authentication prompt.
    pub system_reason: bool,
}

const NO_STEP: u32 = 0xff;

impl Note {
    /// As the number that the table has room for.
    pub fn to_number(self) -> u32 {
        let group = Group::KNOWN.iter().position(|one| *one == self.group);
        let step = Step::ALL.iter().position(|one| Some(*one) == self.step);
        let place = |place: Option<usize>| place.and_then(|place| u32::try_from(place).ok());
        place(group).unwrap_or_default()
            | place(step).unwrap_or(NO_STEP) << 8
            | u32::from(self.is_retired) << 16
            | u32::from(self.never_again) << 17
            | u32::from(self.is_phrase) << 18
            | u32::from(self.system_reason) << 19
    }

    /// From that number.
    pub fn from_number(number: u32) -> Self {
        let place = |bits: u32| usize::try_from(number >> bits & 0xff).unwrap_or(usize::MAX);
        Self {
            group: known_group(Group::KNOWN.get(place(0)).copied().unwrap_or_default()),
            step: Step::ALL.get(place(8)).copied(),
            is_retired: number >> 16 & 1 == 1,
            never_again: number >> 17 & 1 == 1,
            is_phrase: number >> 18 & 1 == 1,
            system_reason: number >> 19 & 1 == 1,
        }
    }
}

/// The word of a group that has a general sentence. Every other group is `other`.
pub fn known_group(group: &str) -> &'static str {
    let known = Group::KNOWN.iter().find(|known| **known == group);
    known.copied().unwrap_or(Group::OTHER)
}
