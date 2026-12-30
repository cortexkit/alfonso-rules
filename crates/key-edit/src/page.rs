//! The parts a phone draws, with the matching words in the person's language.

use std::fmt;

use sentences::{Filling, Language, Of, Sentence};
use serde_json::json;

use crate::{
    AddressTrouble, Blocked, KeyEdit, Kind, Looked, NoChanges, Part,
    row::{self, Website},
    state::{Note, Refusal},
};

mod words {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}
use words::{Kind as Saved, edit as w};

/// What a website field needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldTrouble {
    /// There is no address in the field.
    Empty,
    /// This address is a duplicate or cannot be used.
    Address(AddressTrouble),
}

/// One plain website field.
#[derive(Clone, PartialEq, Eq)]
pub struct Field {
    /// The text in the field, including the path if there is one.
    pub text: String,
    /// The problem below this field, if any.
    pub trouble: Option<FieldTrouble>,
}

impl fmt::Debug for Field {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Field")
            .field("trouble", &self.trouble)
            .finish_non_exhaustive()
    }
}

impl Field {
    /// The sentence below this field, if it needs one.
    pub fn problem(&self, language: Language) -> Option<Sentence> {
        let l = language;
        Some(match self.trouble? {
            FieldTrouble::Empty => w::website_empty(l),
            FieldTrouble::Address(why) => match why {
                AddressTrouble::Space => w::address_space(l),
                AddressTrouble::NotSecure | AddressTrouble::OtherScheme => w::address_https(l),
                AddressTrouble::UserName => w::address_user(l),
                AddressTrouble::Question => w::address_question(l),
                AddressTrouble::Fragment => w::address_fragment(l),
                AddressTrouble::NotAName => w::address_form(l),
                AddressTrouble::TooLong => w::address_long(l),
                AddressTrouble::Star => w::address_star(l),
                AddressTrouble::PublicDomain => w::address_public(l),
                AddressTrouble::Port => w::address_port(l),
                AddressTrouble::NoPortHere => w::address_login_port(l),
                // A login’s address never has a port, so this is about an API key.
                AddressTrouble::NoPortsYet => w::ports_off(l, Saved::Key),
                AddressTrouble::UseTheName => w::address_use_name(l),
                AddressTrouble::NumberForm => w::address_number(l),
                AddressTrouble::NumberRefused => w::address_number_refused(l),
                AddressTrouble::Twice => w::address_twice(l),
            },
        })
    }
}

/// The live permissions and automations that keep using the new key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kept {
    /// Permissions kept on this computer.
    pub permissions: u64,
    /// Automations kept on this computer.
    pub automations: u64,
    /// These are lower bounds; other computers are not counted.
    pub at_least: bool,
}

/// A permission that allows less than this key does.
#[derive(Clone, PartialEq, Eq)]
pub struct Coverage {
    /// The permission id from the list.
    pub permission: String,
    /// The websites that are still covered; empty means none.
    pub websites: Vec<String>,
}

impl fmt::Debug for Coverage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Coverage(..)")
    }
}

impl Coverage {
    /// The line beside this permission. Unconfirmed websites are never in this line.
    pub fn line(&self, language: Language) -> Option<Sentence> {
        if self.websites.is_empty() {
            return Some(w::no_coverage(language));
        }
        Filling::names(
            language,
            self.websites.iter().map(String::as_str),
            Of::Address,
        )
        .map(|sites| w::only_on(language, sites))
    }
}

/// The last attempt at saving this part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Said {
    /// Nothing attempted yet.
    None,
    /// It was saved. No notice is needed.
    Done,
    /// The vault reports a change; the draft stayed if there was one.
    Changed,
    /// The list no longer shows this key.
    Missing,
    /// The person said no; no red line is needed.
    Declined,
    /// The question was not answered.
    NotAnswered,
    /// The vault refused; this attempt made no change.
    Refused,
    /// It did not reach the vault.
    NotReached,
    /// It might have been saved.
    Unclear,
    /// The page closed without knowing whether a save succeeded.
    LeftUnclear,
}

/// The state and words of a save button, kept separately for each part.
#[derive(Clone, PartialEq, Eq)]
pub struct Button {
    /// Why the button cannot be pressed now, or `None` when it can.
    pub blocked: Option<Blocked>,
    /// It has been pressed, and the request or the reading that follows a refusal is still out.
    pub under_way: bool,
    /// What came of the last attempt.
    pub last_try: Said,
    /// A sentence about the disabled button, when one is useful.
    pub why: Option<Sentence>,
    /// One or more lines about the last attempt. No line for success or a decline.
    pub lines: Vec<Sentence>,
}

impl fmt::Debug for Button {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Button")
            .field("blocked", &self.blocked)
            .field("under_way", &self.under_way)
            .field("last_try", &self.last_try)
            .finish_non_exhaustive()
    }
}

/// Shared labels for the list card and the edit page.
#[derive(Clone, PartialEq, Eq)]
pub struct Labels {
    /// The button on the saved key card that opens this page.
    pub edit: Sentence,
    /// The websites heading.
    pub websites: Sentence,
    /// The heading above the saved value: “Key”, or “Password” for a login.
    pub key: Sentence,
    /// Add a website field.
    pub add: Sentence,
    /// Remove one website field.
    pub remove: Sentence,
    /// Leave without changing this part.
    pub cancel: Sentence,
    /// Save the websites.
    pub save_websites: Sentence,
    /// Open the replacement field.
    pub replace: Sentence,
    /// Save the replacement value: “Replace key”, or “Replace password” for a login.
    pub replace_key: Sentence,
    /// The old value is already saved.
    pub saved: Sentence,
    /// The old value is never shown.
    pub never_shown: Sentence,
    /// The title of the list beside a draft when the saved sites moved underneath it.
    pub current_websites: Sentence,
}

/// The page and the information the app can also show on the list card.
#[derive(Clone, PartialEq, Eq)]
pub struct Page {
    /// The kind of the saved key, if readable.
    pub kind: Option<Kind>,
    /// The edit-page title, including the saved key's name.
    pub title: Sentence,
    /// Labels that do not depend on the current draft.
    pub labels: Labels,
    /// Whether to offer Edit on the list card.
    pub offer_edit: bool,
    /// Whether to offer Replace on this page.
    pub offer_replace: bool,
    /// The website fields, in display order.
    pub websites: Vec<Field>,
    /// Whether Add a website is enabled.
    pub can_add: bool,
    /// Whether to show Remove by the fields. Never for the last field.
    pub can_remove: bool,
    /// Whether the editable fields and cancel buttons can be used.
    pub can_type: bool,
    /// The current saved websites to show beside a draft when they differ from its starting point.
    pub current_websites: Option<Vec<String>>,
    /// Effects of adding or removing sites, and the warning for a long question.
    pub website_hints: Vec<Sentence>,
    /// How to draw and enable Save websites.
    pub save_websites: Button,
    /// Whether the replacement field is open.
    pub replace_open: bool,
    /// The heading of that field, “New key” or “New password”.
    pub new_value: Sentence,
    /// The title of the replacement sheet, with the saved key's name.
    pub replace_title: Sentence,
    /// Where the new value will be used.
    pub replacement_goes: Sentence,
    /// Which permissions and automations stay, if any.
    pub replacement_keeps: Option<Sentence>,
    /// What is wrong with the new key, if anything.
    pub key_problem: Option<Sentence>,
    /// How to draw and enable `labels.replace_key`.
    pub replace_key: Button,
    /// The list line for a key waiting for a replacement.
    pub awaits: Option<Sentence>,
    /// The list line for computers that still have the older key.
    pub behind: Option<Sentence>,
    /// Permission lines when a permission only covers part of the key's websites.
    pub coverage: Vec<Coverage>,
    /// This key no longer appears in the list, if the vault's list proved it.
    pub missing: Option<Sentence>,
    /// The whole page has ended.
    pub closed: bool,
}

impl fmt::Debug for Page {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Page")
            .field("kind", &self.kind)
            .field("closed", &self.closed)
            .field("save_websites", &self.save_websites)
            .field("replace_key", &self.replace_key)
            .finish_non_exhaustive()
    }
}

impl KeyEdit {
    /// What to draw now, without reading or changing the vault.
    pub fn page(&self, language: Language) -> Page {
        let l = language;
        let kind = self.row.as_ref().map(|row| row.kind);
        let is = self.saved();
        let busy = self.under_way().is_some();
        let can_type = !busy && !self.closed && kind.is_some();
        let (websites, wanted) = self
            .row
            .as_ref()
            .map(|row| self.draft.check(row.kind, self.ports, &row.basis.websites))
            .unwrap_or_default();
        let saved = self
            .row
            .as_ref()
            .map(|row| row.basis.websites.as_slice())
            .unwrap_or_default();
        let current_websites = ((self.draft.touched
            && !row::same_websites(saved, &self.draft_began))
            || (self.replace_open && !row::same_websites(saved, &self.key_began)))
        .then(|| saved.iter().map(Website::shown).collect());
        let shared = self
            .row
            .as_ref()
            .is_some_and(|row| row.items.is_some() && !row.local);
        let website_hints = wanted
            .as_deref()
            .map(|sites| hints(l, is, saved, sites, shared))
            .unwrap_or_default();
        let awaits = self
            .row
            .as_ref()
            .and_then(|row| row.awaits.as_ref())
            .map(|name| w::awaits(l, computer(l, name.as_deref())));
        let behind = self
            .row
            .as_ref()
            .and_then(|row| match row.behind.as_slice() {
                [] => None,
                [one] => Some(w::behind_one(l, computer_start(l, one.as_deref()))),
                [one, two] => Some(w::behind_two(
                    l,
                    computer_start(l, one.as_deref()),
                    computer(l, two.as_deref()),
                )),
                many => Some(w::behind_many(l, many.len() as u64)),
            });
        let kept = self.row.as_ref().and_then(|row| kept(l, is, row.kept));
        let new_value = match is {
            Saved::Login => w::new_password(l),
            Saved::Key => w::new_key(l),
        };
        let name = || Filling::name(&self.name, Of::Other, None);
        Page {
            kind,
            title: name().map_or_else(|| w::edit_unnamed(l, is), |name| w::edit_named(l, name)),
            labels: labels(l, is),
            offer_edit: self.base_block().is_none(),
            offer_replace: !busy && !self.replace_open && self.base_block().is_none(),
            can_add: can_type && kind.is_some_and(|kind| websites.len() < row::max_websites(kind)),
            can_remove: websites.len() > 1,
            can_type,
            websites,
            current_websites,
            website_hints,
            save_websites: self.button(l, Part::Websites, wanted.as_deref(), awaits.as_ref()),
            replace_open: self.replace_open,
            replace_title: match (is, name()) {
                (Saved::Login, Some(name)) => w::new_password_for(l, name),
                (Saved::Key, Some(name)) => w::new_key_for(l, name),
                (_, None) => new_value.clone(),
            },
            new_value,
            replacement_goes: if self.row.as_ref().is_some_and(|row| row.local) {
                self.computer
                    .as_deref()
                    .and_then(|name| Filling::name(name, Of::Computer, None))
                    .map_or_else(|| w::goes_here(l), |name| w::goes_named(l, name))
            } else {
                w::goes_everywhere(l)
            },
            replacement_keeps: kept,
            key_problem: match self.key_judgment() {
                Looked::TooShort => self.known(l, "secret_key_too_short").into_iter().next(),
                Looked::Placeholder => self.known(l, "secret_key_placeholder").into_iter().next(),
                Looked::CantBeSent if is == Saved::Login => Some(w::password_unsendable(l)),
                Looked::CantBeSent => self.known(l, "secret_key_unsendable").into_iter().next(),
                Looked::TooLong => Some(w::value_long(l)),
                _ => None,
            },
            replace_key: self.button(l, Part::Key, None, awaits.as_ref()),
            awaits,
            behind,
            coverage: self
                .row
                .as_ref()
                .map(|row| row.coverage.clone())
                .unwrap_or_default(),
            missing: self.missing.then(|| w::missing(l, is)),
            closed: self.closed,
        }
    }

    /// Which words fit what is saved. A page whose row is gone goes on with the kind it had.
    fn saved(&self) -> Saved {
        match self.last_kind {
            Some(Kind::Login) => Saved::Login,
            Some(Kind::ApiKey) | None => Saved::Key,
        }
    }

    fn button(
        &self,
        l: Language,
        part: Part,
        wanted: Option<&[Website]>,
        awaits: Option<&Sentence>,
    ) -> Button {
        let is = self.saved();
        let blocked = self.blocked(part, wanted);
        let why = match blocked {
            Some(Blocked::NoConnection) => Some(w::no_connection(l)),
            Some(Blocked::NoChangesHere(NoChanges::Unsupported)) => {
                self.known(l, "vault_update_needed").into_iter().next()
            }
            Some(Blocked::NoChangesHere(NoChanges::ReadOnly)) => Some(w::read_only(l, is)),
            Some(Blocked::NoChangesHere(NoChanges::Elsewhere)) => Some(w::home_elsewhere(l, is)),
            Some(Blocked::NoChangesHere(NoChanges::MissingSetup)) => Some(w::home_incomplete(
                l,
                computer(l, self.computer.as_deref()),
                is,
            )),
            Some(Blocked::WaitsForAnotherComputer) => awaits.cloned(),
            Some(Blocked::DifferentVersions) => Some(w::different_versions(l, is)),
            _ => None,
        };
        let note = self.notes[if part == Part::Websites { 0 } else { 1 }];
        let (last_try, lines) = match note {
            Note::None => (Said::None, Vec::new()),
            Note::Done => (Said::Done, Vec::new()),
            Note::Changed => {
                let mut lines = vec![w::changed(l, is)];
                if part == Part::Websites && self.draft.touched {
                    lines.push(w::websites_stay(l));
                }
                if part == Part::Key && self.replace_open && self.key_judgment() != Looked::Empty {
                    lines.push(w::value_stays(l));
                }
                (Said::Changed, lines)
            }
            Note::Missing => (Said::Missing, Vec::new()),
            Note::Declined => (Said::Declined, Vec::new()),
            Note::NotAnswered => (
                Said::NotAnswered,
                self.known(l, "approval_unavailable")
                    .into_iter()
                    .take(1)
                    .collect(),
            ),
            Note::Refused(cause) => (Said::Refused, self.refusal_lines(l, cause)),
            Note::NotReached => (Said::NotReached, vec![w::not_reached(l)]),
            Note::Unclear(detail) => {
                let mut lines = vec![w::unclear(l)];
                if let Some(cause) = detail {
                    lines.extend(self.refusal_lines(l, cause));
                }
                (Said::Unclear, lines)
            }
            Note::LeftUnclear => (Said::LeftUnclear, vec![w::left_unclear(l)]),
        };
        Button {
            blocked,
            under_way: self.under_way() == Some(part),
            last_try,
            why,
            lines,
        }
    }

    fn refusal_lines(&self, l: Language, refusal: Refusal) -> Vec<Sentence> {
        let is = self.saved();
        vec![match refusal {
            // These rules are about the form of an API key, and their words say so. The vault has none for a password.
            Refusal::Known(code) if is == Saved::Login && code.starts_with("secret_key_") => {
                w::refused(l)
            }
            Refusal::Known(code) => return self.known(l, code),
            Refusal::Waiting | Refusal::DifferentVersions => return Vec::new(),
            Refusal::Other => w::refused(l),
            Refusal::QuestionTooLong => w::question_too_long(l),
            Refusal::LastWebsite => w::last_website(l, is),
            Refusal::TooMany => w::limits(l),
            Refusal::MultiHostOff => w::multi_host_off(l, is),
            Refusal::BasicSignInOff => w::basic_off(l),
            Refusal::PortsOff => w::ports_off(l, is),
            Refusal::HomeElsewhere => w::home_elsewhere(l, is),
            Refusal::HomeIncomplete => {
                w::home_incomplete(l, computer(l, self.computer.as_deref()), is)
            }
            Refusal::UpdatePhone => w::update_phone(l),
            Refusal::NotPaired => w::not_paired(l),
            Refusal::PairingUnavailable => w::pairing_unavailable(l),
            Refusal::NotAttested => w::not_attested(l, is),
            Refusal::SyncOff => w::sync_off(l, computer(l, self.computer.as_deref()), is),
        }]
    }

    fn known(&self, l: Language, code: &'static str) -> Vec<Sentence> {
        use cause_words::{Asked, Causes, Reader, on_computer, tell};
        let detail = json!({"causes": [{"code": code, "group": "other"}]});
        let Some(causes) = Causes::from_detail(&detail) else {
            return Vec::new();
        };
        let asked = Asked {
            module: "claustrum",
            changes: true,
            same_again: false,
            on: on_computer(self.computer.as_deref().unwrap_or_default(), None, l),
        };
        tell(
            &causes,
            &asked,
            &Reader {
                language: l,
                names: &(),
            },
        )
        .into_iter()
        .find(|told| told.is_known)
        .into_iter()
        .flat_map(|told| std::iter::once(told.says).chain(told.help))
        .collect()
    }
}

fn hints(
    l: Language,
    is: Saved,
    saved: &[Website],
    wanted: &[Website],
    shared: bool,
) -> Vec<Sentence> {
    let mut hints = Vec::new();
    let added: Vec<_> = wanted
        .iter()
        .filter(|site| !saved.iter().any(|old| old.same(site)))
        .collect();
    if !added.is_empty() {
        hints.push(w::sites_added(l, is));
    }
    if saved
        .iter()
        .any(|old| !wanted.iter().any(|site| old.same(site)))
    {
        hints.push(if shared {
            w::sites_removed_shared(l, is)
        } else {
            w::sites_removed(l, is)
        });
    }
    if added
        .iter()
        .map(|site| match site {
            Website::Api(_) => site.shown().chars().count(),
            Website::Login(origin) => origin.chars().count(),
        })
        .sum::<usize>()
        >= 120
    {
        hints.push(w::question_too_long(l));
    }
    hints
}

fn labels(l: Language, is: Saved) -> Labels {
    let (saved, never_shown) = match is {
        Saved::Login => (w::saved_password(l), w::password_never_shown(l)),
        Saved::Key => (w::saved(l), w::never_shown(l)),
    };
    Labels {
        edit: w::edit(l),
        websites: w::websites(l),
        key: w::key(l, is),
        add: w::add(l),
        remove: w::remove(l),
        cancel: w::cancel(l),
        save_websites: w::save_websites(l),
        replace: w::replace(l),
        replace_key: w::replace_key(l, is),
        saved,
        never_shown,
        current_websites: w::current_websites(l),
    }
}

fn computer(l: Language, name: Option<&str>) -> Filling {
    name.and_then(|name| Filling::name(name, Of::Computer, None))
        .unwrap_or_else(|| {
            Filling::unnamed(
                &sentences::text(&w::another_computer(l)),
                &sentences::text(&w::another_computer_start(l)),
            )
        })
}

fn computer_start(l: Language, name: Option<&str>) -> Filling {
    name.and_then(|name| Filling::name(name, Of::Computer, None))
        .unwrap_or_else(|| {
            let line = sentences::text(&w::another_computer_start(l));
            Filling::unnamed(&line, &line)
        })
}

fn kept(l: Language, is: Saved, counts: Kept) -> Option<Sentence> {
    let Kept {
        permissions,
        automations,
        at_least,
    } = counts;
    Some(match (permissions, automations, at_least) {
        (0, 0, _) => return None,
        (p, 0, false) => w::keeps_permissions(l, p, is),
        (p, 0, true) => w::keeps_at_least_permissions(l, p, is),
        (0, a, false) => w::keeps_automations(l, a, is),
        (0, a, true) => w::keeps_at_least_automations(l, a, is),
        (p, a, false) => w::keeps_both(l, p, is, a),
        (p, a, true) => w::keeps_at_least_both(l, p, is, a),
    })
}
