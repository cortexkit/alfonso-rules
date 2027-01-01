//! What stands on the page, in the person's language.

use sentences::{Filling, Language, Of, Sentence};

use crate::{
    keys::{KeyList, KeyNames},
    removal::{Lock, Note, Removal, View, Warning, warnings},
    wire::{Refusal, Removed},
    words::remove as w,
};

/// For whom and about what the page speaks.
#[derive(Clone, Copy, Debug)]
pub struct Say<'a> {
    /// The person's language.
    pub language: Language,
    /// What the app calls it.
    pub name: &'a str,
    /// What brought the person here.
    pub why: Why<'a>,
    /// The Fonsos whose home is this computer, as far as this phone knows.
    pub fonsos: &'a [&'a str],
    /// This phone keeps messages or answers that only this computer could take.
    pub loses: bool,
    /// The keys and passwords that it had, once the vault has named them.
    pub keys: Option<&'a KeyList>,
}

/// What brought the person to this page. Its first sentence speaks to them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why<'a> {
    /// They have opened it themselves, for a computer that they don't have any more.
    Gone,
    /// They have pressed “That wasn’t me: remove it” on the notice about a new computer, and it has joined the account already.
    NotMine {
        /// The name of the device on which somebody said yes, as the notice has it.
        by: Option<&'a str>,
    },
}

/// The page, which stands in a sheet. The app draws the cards in their order, then the lines, then the buttons.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// The title.
    pub title: Sentence,
    /// The text below it.
    pub text: Option<Sentence>,
    /// The cards.
    pub cards: Vec<Card>,
    /// What the person has to read before they press, each as a line that stands out.
    pub lines: Vec<Sentence>,
    /// The button that does something.
    pub button: Option<Button>,
    /// The button that closes the page. It doesn't work while [`Removal::is_busy`].
    pub close: Sentence,
}

/// One card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Card {
    /// A title with a list.
    List {
        /// The title, in bold.
        title: Sentence,
        /// The points.
        points: Vec<Sentence>,
    },
    /// The messages and answers that get lost. The app lists them itself.
    Lost(Sentence),
    /// Other entries of computers that are still in the account. Leave the card out when [`Removal::others_left`] names none.
    Others {
        /// The title, in bold.
        title: Sentence,
        /// The text.
        text: Sentence,
        /// The button beside each of them. It opens this page for that entry.
        remove: Sentence,
    },
    /// The keys and passwords that the computer had.
    Keys {
        /// The title, in bold.
        title: Sentence,
        /// The text.
        text: Sentence,
        /// The names, where they are known. Their button opens the list.
        names: Option<KeyNames>,
        /// The button that opens the page of sign-ins and keys, for a card without names.
        open: Sentence,
    },
}

/// What the button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// Remove it. The person proves who they are for it.
    Remove,
    /// The same again.
    TryAgain,
}

/// The button that does something, with [`Removal::press`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Button {
    /// What it does.
    pub press: Press,
    /// What it says.
    pub label: Sentence,
    /// Whether it works now. When it doesn't, it shows that something is under way.
    pub works: bool,
}

/// What the app says where the removal begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    /// The text above the button on the computer's own page.
    Text,
    /// That button.
    Button,
    /// At the foot of the page for pairing a computer that this phone never paired.
    Unpaired,
    /// The link beside it.
    UnpairedLink,
}

/// One of the sentences outside the page.
pub fn offer(offer: Offer, language: Language) -> Sentence {
    match offer {
        Offer::Text => w::offer(language),
        Offer::Button => w::offer_button(language),
        Offer::Unpaired => w::offer_unpaired(language),
        Offer::UnpairedLink => w::offer_unpaired_link(language),
    }
}

/// The account's list can hold an empty name.
pub(crate) fn named(name: &str) -> Filling {
    Filling::name(name, Of::Computer, None).unwrap_or_else(|| Filling::unnamed("?", "?"))
}

impl Removal {
    /// The page as it stands now.
    pub fn page(&self, say: &Say<'_>) -> Page {
        On { say }.page(self)
    }
}

/// Why the account did nothing.
fn why(refusal: Refusal, l: Language) -> Sentence {
    match refusal {
        Refusal::TooMany => w::too_many(l),
        Refusal::NoKey => w::no_key(l),
        Refusal::PhoneRemoved => w::phone_removed(l),
        _ => w::refused(l),
    }
}

struct On<'a> {
    say: &'a Say<'a>,
}

impl On<'_> {
    fn name(&self) -> Filling {
        named(self.say.name)
    }

    fn page(&self, removal: &Removal) -> Page {
        let l = self.say.language;
        match removal.view() {
            View::Question { facts, ready } => {
                let mut lines = Vec::new();
                match removal.note {
                    Some(Note::Unreached) => lines.push(w::unreached(l)),
                    Some(Note::Changed) => lines.push(w::changed(l)),
                    Some(Note::TooLate) => lines.push(w::too_late(l)),
                    Some(Note::NoLock(Lock::Passcode)) => lines.push(w::no_passcode(l)),
                    Some(Note::NoLock(Lock::ScreenLock)) => lines.push(w::no_screen_lock(l)),
                    Some(Note::NoKey(refusal)) => lines.push(why(refusal, l)),
                    None => {}
                }
                lines.extend(
                    warnings(facts)
                        .into_iter()
                        .map(|Warning::LastApprover| w::last_approver(l)),
                );
                let button = if removal.is_unasked() {
                    Button {
                        press: Press::TryAgain,
                        label: w::try_again(l),
                        works: true,
                    }
                } else {
                    Button {
                        press: Press::Remove,
                        label: w::remove(l),
                        works: ready,
                    }
                };
                self.question(lines, button)
            }
            View::Unknown { again } => Page {
                title: w::unknown_title(l, self.name()),
                text: Some(w::unknown_text(l)),
                cards: Vec::new(),
                lines: Vec::new(),
                button: Some(Button {
                    press: Press::TryAgain,
                    label: w::try_again(l),
                    works: !again,
                }),
                close: w::close(l),
            },
            View::Removed(removed) => self.removed(removed),
            View::Refused(refusal) => self.refused(refusal),
        }
    }

    fn question(&self, lines: Vec<Sentence>, button: Button) -> Page {
        let l = self.say.language;
        let mut stays = vec![w::stays_files(l), w::stays_backup(l)];
        stays.extend(self.fonsos());
        let mut cards = vec![
            Card::List {
                title: w::loses(l),
                points: vec![w::loses_place(l), w::loses_connection(l)],
            },
            Card::List {
                title: w::stays(l),
                points: stays,
            },
        ];
        if self.say.loses {
            cards.push(Card::Lost(w::lost(l)));
        }
        Page {
            title: w::question(l, self.name()),
            text: Some(match self.say.why {
                Why::Gone => w::for_whom(l),
                Why::NotMine { by } => by
                    .and_then(|by| Filling::name(by, Of::Other, None))
                    .map_or_else(|| w::added_elsewhere(l), |by| w::added_on(l, by)),
            }),
            cards,
            lines,
            button: Some(button),
            close: w::keep(l),
        }
    }

    /// Up to three by name. Of more, the first two.
    fn fonsos(&self) -> Option<Sentence> {
        let l = self.say.language;
        let names: Vec<Filling> = self
            .say
            .fonsos
            .iter()
            .filter_map(|name| Filling::name(name, Of::Fonso, None))
            .collect();
        match names.as_slice() {
            [] => None,
            [one] => Some(w::fonsos_one(l, one.clone())),
            [one, two] => Some(w::fonsos_two(l, one.clone(), two.clone())),
            [one, two, three] => Some(w::fonsos_three(l, one.clone(), two.clone(), three.clone())),
            [one, two, rest @ ..] => Some(w::fonsos_more(
                l,
                rest.len() as u64,
                one.clone(),
                two.clone(),
            )),
        }
    }

    fn removed(&self, removed: &Removed) -> Page {
        let l = self.say.language;
        let (title, text) = if !removed.whole {
            (w::entry_title(l, self.name()), w::entry_text(l))
        } else if removed.finished {
            (w::removed_title(l, self.name()), w::removed_text(l))
        } else {
            (w::removed_title(l, self.name()), w::removed_text_later(l))
        };
        Page {
            title,
            text: Some(text),
            cards: vec![
                Card::Others {
                    title: w::others(l),
                    text: w::others_text(l, self.name()),
                    remove: w::others_remove(l),
                },
                Card::Keys {
                    title: w::keys(l),
                    text: w::keys_text(l),
                    names: self.say.keys.map(|keys| keys.on_the_card(l)),
                    open: w::keys_open(l),
                },
            ],
            lines: Vec::new(),
            button: None,
            close: w::done(l),
        }
    }

    fn refused(&self, refusal: Refusal) -> Page {
        let l = self.say.language;
        let not_removed = || w::refused_title(l, self.name());
        let (title, text) = match refusal {
            Refusal::Gone => (w::gone_title(l, self.name()), w::entry_text(l)),
            Refusal::NotAllowed => (w::not_allowed_title(l), w::not_allowed_text(l)),
            _ => (not_removed(), why(refusal, l)),
        };
        self.ended(title, text)
    }

    fn ended(&self, title: Sentence, text: Sentence) -> Page {
        Page {
            title,
            text: Some(text),
            cards: Vec::new(),
            lines: Vec::new(),
            button: None,
            close: w::close(self.say.language),
        }
    }
}
