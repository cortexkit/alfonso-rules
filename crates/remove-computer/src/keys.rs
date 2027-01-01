//! The keys and passwords that the computer had, and the list of them that stays until each one is changed.
//!
//! The vault of the person's main computer knows which ones it gave to the computer that goes. It is asked twice: when the page of the
//! removal opens, because it forgets the computer once that is out of the account, and after the removal for the names.

use sentences::{Filling, Language, Of, Sentence};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::words::remove as w;

/// How many names the card shows before it only counts.
const ON_THE_CARD: usize = 3;

/// The vault's call to remember what a computer has. It takes [`Copies::check`].
pub const CHECK: &str = "secret.copies_check";
/// The vault's call for the names. It takes [`Copies::names`].
pub const NAMES: &str = "secret.copies";

/// Whether the same question can bring another answer later: after a passing error, and while the vault can't tell yet what the computer
/// has. The caller still checks the original home, pairing, deadline and whether a reply was already accepted.
pub fn copies_again(result: &Value) -> bool {
    let error = &result["error"];
    // Right after a computer has joined the account again, the vault doesn't know its list yet. It learns it once the two are connected.
    if error.is_null() && result["check_id"].is_null() {
        return matches!(result["reason"].as_str(), Some("no_list" | "unknown"));
    }
    error["class"] == "transient"
        && error["code"]
            .as_str()
            .is_some_and(|code| !code.trim().is_empty() && code != "check_unknown")
        && ["items", "check_id", "expires_at_ms", "reason", "more"]
            .iter()
            .all(|key| result.get(key).is_none())
}

/// The two questions to the vault. Nothing waits for them: a removal goes on without an answer, and then the page doesn't name any key.
///
/// This lives in memory only, because the vault's `check_id` ends after an hour.
#[derive(Clone, Debug, Default)]
pub struct Copies {
    check: Option<String>,
}

impl Copies {
    /// What [`CHECK`] takes. `fingerprint` is how the vault names the computer that goes.
    pub fn check(fingerprint: &str) -> Value {
        json!({ "fingerprint": fingerprint })
    }

    /// The vault's answer to [`CHECK`]. Give it anew each time that the page opens. When its time is over the vault says so itself, to
    /// [`NAMES`].
    pub fn checked(&mut self, result: &Value) {
        let is_id = |id: &&str| {
            id.len() == 32 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        };
        // A refusal never carries a check. Verify the shape of the expiry, but leave the
        // decision about whether it has passed to the vault, not the phone's clock.
        self.check = result["check_id"]
            .as_str()
            .filter(is_id)
            .filter(|_| result.get("reason").is_none() && result.get("error").is_none())
            .filter(|_| result["expires_at_ms"].as_i64().is_some_and(|end| end > 0))
            .map(str::to_owned);
    }

    /// What [`NAMES`] takes, once the account has said that the computer is out. Nil when the vault can't tell.
    pub fn names(&self) -> Option<Value> {
        self.check
            .as_ref()
            .map(|check| json!({ "check_id": check }))
    }
}

/// What a row of the list is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    SignIn,
    ApiKey,
    FonsoKey,
    Login,
    Password { computer: Option<String> },
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Item {
    name: String,
    kind: Kind,
    changed: bool,
}

/// The keys and passwords that one computer had. The app keeps it as JSON, only on this phone, and nothing in it opens anything: it holds
/// names, never a key, a password or an id of one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyList {
    computer: String,
    items: Vec<Item>,
}

#[derive(Deserialize)]
struct Names {
    items: Vec<Named>,
}

#[derive(Deserialize)]
struct Named {
    name: String,
    domain: String,
    #[serde(default)]
    kind: String,
    computer: Option<String>,
}

impl KeyList {
    /// The list from the vault's answer to [`NAMES`], or nil when it names none. That never means that there is nothing to change, so
    /// the page then says what it says without a list. `computer` is what the app called the computer.
    pub fn new(computer: &str, result: &Value) -> Option<Self> {
        // Deserializing just the items would hide a refusal in the same reply.
        if result.get("error").is_some() || result.get("reason").is_some() {
            return None;
        }
        let names = Names::deserialize(result).ok()?;
        let items: Vec<Item> = names
            .items
            .into_iter()
            .filter(|named| !named.name.trim().is_empty())
            .map(|named| Item {
                kind: match (named.domain.as_str(), named.kind.as_str()) {
                    ("credential", "account") => Kind::SignIn,
                    ("credential", "api_key") => Kind::ApiKey,
                    ("secret", "agent_api_key") => Kind::FonsoKey,
                    ("secret", "site_login") => Kind::Login,
                    ("secret", "local_program") => Kind::Password {
                        computer: named.computer,
                    },
                    _ => Kind::Other,
                },
                name: named.name,
                changed: false,
            })
            .collect();
        (!items.is_empty()).then(|| Self {
            computer: computer.to_owned(),
            items,
        })
    }

    /// Ticks a row off, or takes the tick back.
    pub fn press(&mut self, row: usize) {
        if let Some(item) = self.items.get_mut(row) {
            item.changed = !item.changed;
        }
    }

    /// Whether each one is ticked off. The app then deletes the list once the person leaves its page, so that a wrong tick can be taken
    /// back until then.
    pub fn is_done(&self) -> bool {
        self.items.iter().all(|item| item.changed)
    }

    /// The computer came back into the account and was removed again. It may have got the changed keys, too, so everything in the new list is
    /// open. What was still open in the old one stays.
    pub fn renew(&mut self, newer: Self) {
        let old = std::mem::replace(self, newer);
        let mut named: Vec<Item> = self.items.clone();
        for item in old.items.into_iter().filter(|item| !item.changed) {
            match named.iter().position(|new| *new == item) {
                Some(at) => {
                    named.swap_remove(at);
                }
                None => self.items.push(item),
            }
        }
    }

    /// The page with the whole list.
    pub fn page(&self, language: Language) -> KeyPage {
        KeyPage {
            title: w::list_title(language),
            text: w::list_text(language, crate::page::named(&self.computer)),
            rows: self.rows(language).collect(),
            incomplete: w::keys_incomplete(language),
            delete: w::list_delete(language),
        }
    }

    /// The card on the page of sign-ins and keys, which opens the list. Nil when nothing is left.
    pub fn left(&self, language: Language) -> Option<KeysLeft> {
        let left = self.items.iter().filter(|item| !item.changed).count() as u64;
        (left > 0).then(|| KeysLeft {
            title: w::left(language, left),
            text: w::left_from(language, left, crate::page::named(&self.computer)),
        })
    }

    /// The part of the list that the page shows after the removal.
    pub(crate) fn on_the_card(&self, language: Language) -> KeyNames {
        // One more name takes no more room than the line that says there is one more.
        let shown = if self.items.len() <= ON_THE_CARD + 1 {
            self.items.len()
        } else {
            ON_THE_CARD
        };
        let rest = (self.items.len() - shown) as u64;
        KeyNames {
            rows: self.rows(language).take(shown).collect(),
            more: (rest > 0).then(|| w::keys_more(language, rest)),
            incomplete: w::keys_incomplete(language),
            open: w::list_open(language),
        }
    }

    fn rows(&self, l: Language) -> impl Iterator<Item = KeyRow> {
        self.items.iter().map(move |item| KeyRow {
            name: item.name.clone(),
            kind: match &item.kind {
                Kind::SignIn => Some(w::kind_sign_in(l)),
                Kind::ApiKey => Some(w::kind_api_key(l)),
                Kind::FonsoKey => Some(w::kind_fonso_key(l)),
                Kind::Login => Some(w::kind_login(l)),
                Kind::Password { computer } => Some(
                    computer
                        .as_deref()
                        .and_then(|name| Filling::name(name, Of::Computer, None))
                        .map_or_else(|| w::kind_password(l), |name| w::kind_password_on(l, name)),
                ),
                Kind::Other => None,
            },
            changed: item.changed,
            state: if item.changed {
                w::row_changed(l)
            } else {
                w::row_open(l)
            },
        })
    }
}

/// One key or password. [`KeyList::press`] takes its place in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyRow {
    /// Its name, as the person or a service wrote it. The app draws it as plain text.
    pub name: String,
    /// What it is, where this version knows it.
    pub kind: Option<Sentence>,
    /// Whether it is ticked off.
    pub changed: bool,
    /// What a screen reader says about the tick.
    pub state: Sentence,
}

/// The names on the card after a removal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyNames {
    /// The first ones.
    pub rows: Vec<KeyRow>,
    /// How many more there are.
    pub more: Option<Sentence>,
    /// That others may be missing.
    pub incomplete: Sentence,
    /// The button that opens the list. It takes the place of [`Card::Keys`](crate::Card::Keys)'s own button.
    pub open: Sentence,
}

/// The page with the whole list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyPage {
    /// The title.
    pub title: Sentence,
    /// The text above the rows.
    pub text: Sentence,
    /// All of them.
    pub rows: Vec<KeyRow>,
    /// The line below the rows: others may be missing.
    pub incomplete: Sentence,
    /// The button that deletes the list. It deletes no key.
    pub delete: Sentence,
}

/// The card on the page of sign-ins and keys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeysLeft {
    /// How many are left.
    pub title: Sentence,
    /// Which computer had them.
    pub text: Sentence,
}
