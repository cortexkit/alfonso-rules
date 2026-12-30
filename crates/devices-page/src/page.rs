use computer_devices::{
    Action, ActionKey, Blocked, Control, Device, DeviceClass, NotSent, Offer, Outcome, PageStatus,
    Peer, Refusal, View,
};
use sentences::{Filling, Language, Millis, Of, Sentence};

use crate::words::devices as w;

/// The names that this phone has for the person's computers.
#[derive(Clone, Copy)]
pub struct Naming<'a> {
    /// The person's language.
    pub language: Language,
    /// What the app calls the computer whose page this is.
    pub computer: &'a str,
    /// What the app calls another computer, by its pairing fingerprint. It's used for one that has no name in the answer.
    pub known: &'a dyn Fn(&str) -> Option<String>,
}

/// The section on the computer's page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    /// The heading.
    pub title: Sentence,
    /// The computer's own name, with its button. Missing until the list was read once.
    pub rename: Option<Rename>,
    /// The devices, in the computer's order.
    pub rows: Vec<Row>,
    /// Pairs of computers that can't reach each other yet.
    pub links: Vec<Link>,
    /// What holds for all of it: that the list is being read, why nothing can be done, and where permissions are set.
    pub lines: Vec<Sentence>,
}

/// The computer's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rename {
    /// A small label above it.
    pub label: Sentence,
    /// Marks this computer as the main one beside its name, never inside the editable text.
    pub main: Option<Sentence>,
    /// The name in the account, for the field, too. `None` leaves the field empty.
    pub name: Option<String>,
    /// What stands there without a name.
    pub no_name: Sentence,
    /// The button beside it.
    pub button: Option<Button>,
    /// Why it can't be pressed.
    pub why: Option<Sentence>,
    /// The title above the field.
    pub ask: Sentence,
    /// The line below the field.
    pub text: Sentence,
    /// Saves the name. The app keeps it gray while the field is empty.
    pub save: Sentence,
    /// Closes the field.
    pub cancel: Sentence,
}

/// The picture beside a device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    /// A computer.
    Computer,
    /// A phone or tablet, or a simulator of one.
    Phone,
    /// A kind that this version doesn't know.
    Unknown,
}

/// One device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// Its pairing fingerprint, by which an app keeps the row between two readings.
    pub id: String,
    /// The picture.
    pub icon: Icon,
    /// Its name.
    pub name: Sentence,
    /// What stands below the name, joined by the app with a dot between.
    pub details: Vec<Sentence>,
    /// Unpairs it. The phone itself has none.
    pub button: Option<Button>,
    /// Why it can't be pressed, when that holds for this device alone.
    pub why: Option<Sentence>,
}

/// Two computers without a pairing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// The two pairing fingerprints, by which an app keeps the row.
    pub id: (String, String),
    /// Which two.
    pub text: Sentence,
    /// Pairs them.
    pub button: Option<Button>,
    /// Why it can't be pressed.
    pub why: Option<Sentence>,
}

/// A button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Button {
    /// Its words.
    pub label: Sentence,
    /// What to hand back when it's pressed. `None`: it's gray.
    pub key: Option<ActionKey>,
}

/// The question before a device is unpaired.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    /// The title.
    pub title: Sentence,
    /// The paragraphs below it.
    pub texts: Vec<Sentence>,
    /// Says yes.
    pub yes: Sentence,
    /// Says no.
    pub no: Sentence,
}

impl Naming<'_> {
    fn here(&self) -> Filling {
        Filling::name(self.computer, Of::Computer, None)
            .unwrap_or_else(|| Filling::unnamed("?", "?"))
    }

    fn of(&self, peer: &Peer) -> Filling {
        let id = peer.fingerprint.as_str();
        let mark = if peer.duplicate_prefix { id } else { &id[..8] };
        let known = || (self.known)(id);
        let named = peer.name.clone().or_else(known).and_then(|name| {
            // A name supplied by this phone wasn't included in the remote duplicate check.
            if peer.duplicate_name || peer.name.is_none() {
                Filling::name_with_mark(&name, mark, Of::Computer, None)
            } else {
                Filling::name(&name, Of::Computer, None)
            }
        });
        named.unwrap_or_else(|| {
            Filling::name(mark, Of::Address, None)
                .map(|mark| Filling::words(w::unnamed(self.language, mark)))
                .unwrap_or_else(|| Filling::unnamed("?", "?"))
        })
    }

    /// Why a control can't be pressed, when that is about this control alone. What holds for the whole list is said once below it.
    fn why(&self, action: &Action, blocked: Blocked) -> Option<Sentence> {
        let (l, here) = (self.language, || self.here());
        match blocked {
            Blocked::Offer(Offer::NotSignedIn) => match action {
                Action::Rename => Some(w::why_rename_signed_out(l, here())),
                Action::Introduce { .. } => Some(w::why_pair_signed_out(l, here())),
                Action::Unpair { .. } => Some(w::why_not_now(l, here())),
            },
            Blocked::Offer(_) => Some(w::why_not_now(l, here())),
            Blocked::NoApprovalKey => Some(w::why_no_key(l, here())),
            Blocked::Unsettled => Some(w::why_unsettled(l)),
            Blocked::Offline
            | Blocked::NoPhoneProof
            | Blocked::Identity
            | Blocked::NoReading
            | Blocked::MissingOperation
            | Blocked::Busy
            | Blocked::RefreshNeedsCheck => None,
        }
    }

    fn button(
        &self,
        control: Option<&Control>,
        label: fn(Language) -> Sentence,
    ) -> (Option<Button>, Option<Sentence>) {
        // A computer that doesn't have the call gets no button for it.
        let Some(control) = control.filter(|c| c.key != Err(Blocked::MissingOperation)) else {
            return (None, None);
        };
        let button = Button {
            label: label(self.language),
            key: control.key.ok(),
        };
        let why = control
            .key
            .err()
            .and_then(|blocked| self.why(&control.action, blocked));
        (Some(button), why)
    }

    /// `is_known`: whether the computer can still say who is connected with it. An older answer isn't repeated as if it held now.
    fn row(&self, device: &Device, controls: &[Control], is_known: bool) -> Row {
        let l = self.language;
        let peer = &device.paired.peer;
        let icon = match device.paired.class {
            DeviceClass::Computer => Icon::Computer,
            DeviceClass::Phone | DeviceClass::Sim => Icon::Phone,
            DeviceClass::Unknown => Icon::Unknown,
        };
        let mut details = Vec::new();
        if device.main {
            details.push(w::main_computer(l));
        }
        if device.paired.class == DeviceClass::Sim {
            details.push(w::simulator(l));
        }
        let last_seen = device.last_seen_ms.and_then(|at| Millis::try_from(at).ok());
        if device.this_phone {
            details.push(w::this_phone(l));
        } else if device.connected && is_known {
            details.push(w::connected(l));
        } else if let Some(at) = last_seen {
            details.push(w::last_seen(l, Filling::time(at)));
        } else if is_known {
            details.push(w::not_connected(l));
        }
        let control = controls.iter().find(|control| {
            matches!(&control.action, Action::Unpair { target, .. } if target.peer.fingerprint == peer.fingerprint)
        });
        let (button, why) = self.button(control, w::unpair);
        Row {
            id: peer.fingerprint.as_str().to_owned(),
            icon,
            name: Sentence {
                language: l,
                pieces: self.of(peer).pieces().to_vec(),
            },
            details,
            button,
            why,
        }
    }
}

/// The section, or `None` for a computer that is too old to have it.
pub fn section(view: &View<'_>, naming: &Naming<'_>) -> Option<Section> {
    let l = naming.language;
    let mut lines = Vec::new();
    match view.status {
        PageStatus::Unsupported => return None,
        PageStatus::Current => {}
        PageStatus::Waiting(Blocked::Offline) => lines.push(w::why_offline(l, naming.here())),
        PageStatus::Waiting(Blocked::NoPhoneProof) => {
            lines.push(w::why_unproven(l, naming.here()));
        }
        PageStatus::Waiting(Blocked::Identity) => lines.push(w::why_unreadable(l, naming.here())),
        PageStatus::Waiting(_) if view.reading => lines.push(w::reading(l)),
        PageStatus::Waiting(_) => lines.push(w::why_unreadable(l, naming.here())),
    }
    let (rename, rows, links) = match view.page {
        None => (None, Vec::new(), Vec::new()),
        Some(page) => {
            let control = view.controls.iter().find(|c| c.action == Action::Rename);
            let (button, why) = naming.button(control, w::rename);
            let rename = Rename {
                label: w::name_label(l),
                // The computer whose page is open never appears among its own paired devices.
                main: page
                    .main
                    .as_ref()
                    .filter(|peer| peer.fingerprint == page.computer.fingerprint)
                    .map(|_| w::main_computer(l)),
                name: page.computer.name.clone(),
                no_name: w::no_name(l),
                button,
                why,
                ask: w::rename_title(l, naming.here()),
                text: w::rename_text(l),
                save: w::save(l),
                cancel: w::cancel(l),
            };
            let is_known = view.status == PageStatus::Current;
            let rows = page
                .devices
                .iter()
                .map(|device| naming.row(device, &view.controls, is_known))
                .collect();
            let links = page.missing_links.iter().map(|link| {
                let control = view.controls.iter().find(|control| {
                    matches!(&control.action, Action::Introduce { left, right } if *left == link.left && *right == link.right)
                });
                let (button, why) = naming.button(control, w::pair_them);
                let id = |peer: &Peer| peer.fingerprint.as_str().to_owned();
                Link {
                    id: (id(&link.left.peer), id(&link.right.peer)),
                    text: w::not_paired(l, naming.of(&link.left.peer), naming.of(&link.right.peer)),
                    button,
                    why,
                }
            });
            lines.push(w::permissions(l));
            (Some(rename), rows, links.collect())
        }
    };
    Some(Section {
        title: w::devices(l),
        rename,
        rows,
        links,
        lines,
    })
}

/// The question that the rules ask before an unpairing. The other actions need none.
pub fn question(action: &Action, naming: &Naming<'_>) -> Option<Question> {
    let l = naming.language;
    let Action::Unpair { target, check } = action else {
        return None;
    };
    let mut texts = vec![w::ask_unpair_text(l)];
    if *check {
        texts.push(w::ask_unpair_check(l));
    }
    Some(Question {
        title: w::ask_unpair(l, naming.here(), naming.of(&target.peer)),
        texts,
        yes: w::unpair(l),
        no: w::cancel(l),
    })
}

/// What came of an action, or `None` when the person took it back. `name` is the new one of a rename.
pub fn outcome(
    action: &Action,
    name: Option<&str>,
    outcome: Outcome,
    naming: &Naming<'_>,
) -> Option<Sentence> {
    let (l, here) = (naming.language, || naming.here());
    Some(match outcome {
        Outcome::Cancelled => return None,
        Outcome::Confirmed => match action {
            Action::Rename => w::did_rename(l, Filling::name(name?, Of::Computer, None)?),
            Action::Unpair { target, .. } => w::did_unpair(l, here(), naming.of(&target.peer)),
            Action::Introduce { left, right } => {
                w::did_pair(l, naming.of(&left.peer), naming.of(&right.peer))
            }
        },
        Outcome::Unknown => w::unknown(l),
        Outcome::NotSent(why) => match why {
            NotSent::Superseded => w::not_changed(l),
            NotSent::InvalidName => w::not_name(l),
            NotSent::Clock => w::not_in_time(l),
            NotSent::Signature | NotSent::SigningFailed => w::not_signed(l),
            NotSent::Transport => w::not_reached(l, here()),
            NotSent::Unsettled => w::why_unsettled(l),
        },
        Outcome::Refused(why) => match (why, action) {
            (Refusal::ApprovalRequired, Action::Unpair { target, .. }) => {
                w::needs_check(l, here(), naming.of(&target.peer))
            }
            (Refusal::InvalidApproval, _) => w::not_accepted(l, here()),
            (Refusal::PairingChanged, _) => w::not_changed(l),
            (Refusal::Unavailable, _) => w::why_not_now(l, here()),
            _ => w::refused(l, here()),
        },
    })
}
