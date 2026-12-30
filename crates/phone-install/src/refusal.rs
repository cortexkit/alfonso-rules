//! What a computer means when it says no.

use serde_json::value::RawValue;

use phone_approval::raw::Object;
use phone_approval::unseen::line;

use crate::review::{NotChecked, read_rows_not_checked};

/// Why a computer has refused something. After each of these, nothing was installed by the request that got it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// What would be installed is another thing than what was reviewed.
    Changed,
    /// A newer review has taken its place.
    Replaced,
    /// The review has run out.
    Expired,
    /// The computer doesn't have the review.
    NotThere,
    /// Not every package could be checked.
    Incomplete {
        /// Each with its reason.
        packages: Vec<NotChecked>,
    },
    /// The review belongs to a proposal, and only that page can answer it.
    ForAProposal,
    /// The person said no when they were asked who they are, or didn't answer in time.
    Declined,
    /// The computer had nobody to ask who is there.
    NobodyToAsk {
        /// The computer's word for why, such as `no_key`.
        reason: Option<String>,
    },
    /// It's approved already, or nothing of that name and version is chosen there.
    NotNeeded,
    /// What was chosen isn't what the computer offers.
    WrongChoice {
        /// The key of the list.
        list: Option<String>,
    },
    /// The signed permissions aren't those that the computer has behind the ticks any more.
    OtherPermissions,
    /// Another request for this review is under way.
    Applying,
    /// The same name was used for another request.
    KeyWasUsed,
    /// The review is too large to be made.
    TooLarge {
        /// The packages that make it so, by name and version.
        packages: Vec<(String, String)>,
    },
    /// A module that has to check a package didn't answer, or can't do it.
    ModuleSilent {
        /// The module.
        module: Option<String>,
    },
    /// A module doesn't take the packages.
    ModuleRefused {
        /// The module.
        module: Option<String>,
        /// The packages that it refuses.
        packages: Vec<String>,
    },
    /// A module has said something that can't be right.
    ModuleBroken {
        /// The module.
        module: Option<String>,
        /// The package.
        package: Option<String>,
    },
    /// Another package that is installed holds this one at its version.
    HeldByAnother {
        /// The package that is held.
        package: Option<String>,
        /// The packages that hold it.
        by: Vec<String>,
    },
    /// The review has something in it that needs a newer version of this app. "Update Alfonso to install this here."
    NeedsNewerApp {
        /// The computer's word for it.
        feature: Option<String>,
    },
    /// This phone may not do that on this computer.
    NotAllowed,
    /// Something else. The code is for the record, and the screen has a general sentence.
    Other(String),
}

/// What stands beside a code. Nothing here decides anything, so what can't be read is left out.
struct Detail<'a>(Option<Object<'a>>);

impl Detail<'_> {
    fn word(&self, name: &str) -> Option<String> {
        let word: String = self.0.as_ref()?.glance(name)?;
        Some(line(&word))
    }

    /// One member of each entry of a list.
    fn words(&mut self, list: &str, name: &str) -> Vec<String> {
        let read = |raw| Object::read(raw)?.glance::<String>(name);
        let words = self.0.as_mut().and_then(|detail| detail.list(list, read));
        let words = words.unwrap_or_default();
        words.iter().map(|word| line(word)).collect()
    }
}

impl Refusal {
    /// Reads a code with what belongs to it.
    pub(crate) fn read(code: &str, detail: Option<&[u8]>) -> Self {
        let raw: Option<&RawValue> = detail.and_then(|detail| serde_json::from_slice(detail).ok());
        let mut detail = Detail(raw.and_then(Object::read));
        match code {
            "review_changed" => Self::Changed,
            "review_replaced" | "replace_mismatch" => Self::Replaced,
            "review_expired" => Self::Expired,
            "review_unknown" => Self::NotThere,
            "review_incomplete" => Self::Incomplete {
                packages: raw.map(read_rows_not_checked).unwrap_or_default(),
            },
            "review_bound_to_proposal" => Self::ForAProposal,
            "operator_declined" => Self::Declined,
            "operator_presence_unavailable" => Self::NobodyToAsk {
                reason: detail.word("reason"),
            },
            "approval_not_needed" => Self::NotNeeded,
            "pick_invalid" => Self::WrongChoice {
                list: detail.word("section"),
            },
            "grant_containers_mismatch" => Self::OtherPermissions,
            "review_applying" => Self::Applying,
            "request_key_conflict" => Self::KeyWasUsed,
            "review_too_large" => Self::TooLarge {
                packages: (detail.words("packages", "package").into_iter())
                    .zip(detail.words("packages", "version"))
                    .collect(),
            },
            "consumer_unavailable" => Self::ModuleSilent {
                module: detail.word("module_id"),
            },
            "consumer_refused" => Self::ModuleRefused {
                module: detail.word("module_id"),
                packages: detail.words("refusals", "package"),
            },
            "consumer_contract_violation" => Self::ModuleBroken {
                module: detail.word("module_id"),
                package: detail.word("package"),
            },
            "pin_conflict" => Self::HeldByAnother {
                package: detail.word("package"),
                by: detail.word("requested_by").into_iter().collect(),
            },
            "no_matching_version" => Self::HeldByAnother {
                package: detail.word("package"),
                by: (detail.words("ranges", "requested_by").into_iter())
                    // That is the person's own wish.
                    .filter(|by| by != "(root)")
                    .collect(),
            },
            "review_requires_newer_app" => Self::NeedsNewerApp {
                feature: detail.word("feature"),
            },
            "caller_forbidden" | "use_review_apply_checked" | "invalid_params" => Self::NotAllowed,
            other => Self::Other(line(other)),
        }
    }

    /// Whether another review can lead to something else. If not, only closing is left.
    pub(crate) fn can_be_checked_again(&self) -> bool {
        !matches!(
            self,
            Self::ForAProposal | Self::NotNeeded | Self::NotAllowed
        )
    }

    /// Whether a request that got this code surely installs nothing. The others can come after the computer has written the request
    /// down, so then it's asked what became of it.
    pub(crate) fn settles_a_request(&self) -> bool {
        !matches!(self, Self::Applying | Self::Other(_))
    }
}

/// The review that has taken the place of another one.
pub(crate) fn successor(detail: Option<&[u8]>) -> Option<String> {
    let raw: &RawValue = serde_json::from_slice(detail?).ok()?;
    Object::read(raw)?.glance("review_id")
}
