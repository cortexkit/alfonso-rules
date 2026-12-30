//! What goes in and out while the device signs, and what is remembered of a yes until its signature is there.

use std::fmt;
use std::sync::Arc;

use phone_signed::{
    Choice, Facts, Introduction, Pairing, PublicKey, Session, SignsAs, ToSign, VaultCall,
    VaultFirst,
};

use crate::events::{AnswerId, Millis};
use crate::lasting::Tapped;
use crate::page::{NoCheck, Place, Version, Who};
use crate::signed::{NotHere, VaultPlace};

/// A tap on the yes of a card whose yes is a signature.
///
/// It names what the button said that was tapped. If the page has another length or other things by now, nothing is signed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Allow {
    /// The version of the page that was on the screen.
    pub version: Version,
    /// The id of the length: [`Yes::choice`](crate::Yes::choice).
    pub length: String,
    /// The requests: [`Yes::things`](crate::Yes::things). Their order means nothing.
    pub things: Vec<String>,
}

/// Whose word counts for a signature on the open card. The caller finds out whether this device may sign there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignsFor {
    /// The computer that has the card.
    pub computer: String,
    /// The vault that a yes goes to first, if it goes to one. **Then its computer checks the signature,** and its clock and the
    /// pairing with it count. Otherwise the card's computer does.
    pub vault: Option<VaultFirst>,
    /// The yes goes to a vault first, and the card's computer checks signatures of it, too: those of an automation's
    /// permissions. Then this device may sign only when both know its key. Otherwise the vault would allow its part and the
    /// card's computer refuse the rest, and the automation would be left half allowed.
    pub card_checks_too: bool,
    /// What is signed names the pairing with the vault's computer and not the approval key: an older statement, which the vault
    /// checks against the key that this pairing has registered with it. An app with one key for everything has registered that
    /// one. An app that keeps a key of its own for vaults signs with that key here, and with its approval key everywhere else.
    pub names_the_pairing: bool,
}

/// Whether this device may sign for the open card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signing {
    /// What it's about. If it isn't what the page needs, it isn't used: a session with another computer or its clock would
    /// make a signature that nobody takes.
    pub about: SignsFor,
    /// Whether it may.
    pub here: SigningHere,
    /// The time of day of the computer that checks the signature, less [`Now::steady`](crate::Now::steady) at the same
    /// moment. It's learned from the times that this computer sends, and never from another one. `None` if it hasn't said any
    /// yet. Then the device's own time stands in what is signed.
    pub clock: Option<Millis>,
    /// How it stands with the device's second key at the card's computer.
    pub second: SecondKey,
}

/// The phone's second key, which asks nobody. A single everyday permission is signed with it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum SecondKey {
    /// There's nothing with it here, so the first key signs everything: this computer doesn't take one or hasn't taken it yet, or the device
    /// couldn't make one.
    #[default]
    Not,
    /// the device has made this one, and the first key hasn't introduced it yet. This computer would take it. So the finger for the next
    /// everyday permission introduces it, and then it signs that permission.
    New(PublicKey),
    /// This computer knows it.
    Known(PublicKey),
}

/// Whether this device may sign.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SigningHere {
    /// It may, with this.
    Ready(Box<Signer>),
    /// It may not, or not yet.
    Not(NotHere),
}

/// With what the device signs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signer {
    /// The public half of the approval key.
    pub key: PublicKey,
    /// The pairing with the computer whose vault it is, for the older ones of the vault's statements. `None` if this device
    /// isn't paired with it.
    pub pairing: Option<Pairing>,
    /// The session with the card's computer, for a change of settings. `None` until that computer has said it in this
    /// session.
    pub session: Option<Session>,
}

impl Signer {
    pub(crate) fn signs_as(&self) -> SignsAs<'_> {
        SignsAs {
            key: self.key.fingerprint(),
            pairing: self.pairing.as_ref(),
            session: self.session.as_ref(),
        }
    }
}

/// One signature, from [`Action::Sign`](crate::Action::Sign) to its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SignId(pub(crate) u64);

/// Bytes to be signed, and what stands on the device’s prompt meanwhile.
#[derive(Clone, PartialEq, Eq)]
pub struct Sign {
    /// Its number.
    pub id: SignId,
    /// What the title and the second line are made of.
    pub words: SignWords,
    /// Exactly what is signed, with ECDSA on P-256 and SHA-256.
    pub bytes: Vec<u8>,
}

/// Without the bytes. With a signature they are a permission, and belong into no log.
impl fmt::Debug for Sign {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Sign")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

/// What the device’s prompt for a signature says, all of it from what is signed and from the device's own names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignWords {
    /// What the card says.
    pub facts: Option<Arc<Facts>>,
    /// Who asks.
    pub who: Option<Who>,
    /// Where the card is.
    pub place: Place,
    /// The vault that it goes to first.
    pub vault: Option<VaultPlace>,
    /// How long, and what else the yes means.
    pub choice: Choice,
}

/// A single everyday permission to be signed with the device's second key, without asking anybody.
#[derive(Clone, PartialEq, Eq)]
pub struct SignByTap {
    /// Its number.
    pub id: SignId,
    /// The public half of the key that has to sign.
    pub key: PublicKey,
    /// Exactly what is signed, with ECDSA on P-256 and SHA-256.
    pub bytes: Vec<u8>,
}

/// Without the bytes.
impl fmt::Debug for SignByTap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SignByTap")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

/// The first key has introduced the second one. It holds for every computer, whatever becomes of the card.
#[derive(Clone, PartialEq, Eq)]
pub struct Introduce {
    /// The number of the signature that it came from.
    pub id: SignId,
    /// The key that was introduced.
    pub key: PublicKey,
    /// The statement, byte for byte as it was signed.
    pub statement: Vec<u8>,
    /// Its signature by the first key, in DER.
    pub signature: Vec<u8>,
}

/// Without the signature.
impl fmt::Debug for Introduce {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Introduce")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

/// What the card's computer makes of the second key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Introduced {
    /// It has it now.
    Taken,
    /// It has refused it, or it couldn't be written down here or brought there.
    NotTaken,
}

/// The end of a signature. For an [`Action::SignByTap`](crate::Action::SignByTap) everything but a signature and
/// [`Cancelled`](Self::Cancelled) says that the second key couldn't sign, and nothing about the first one.
#[derive(Clone, PartialEq, Eq)]
pub enum SignEnd {
    /// The person confirmed. The device returns the signature as a DER-encoded byte sequence.
    Signature(Vec<u8>),
    /// The person has cancelled it, or it was closed.
    Cancelled,
    /// It can't be done on this device.
    NotPossible(NoCheck),
    /// The approval key is gone, for example after a change of the screen lock. The page forgets the key, and says "Preparing"
    /// until [`Event::Signing`](crate::Event::Signing) comes again. **It has to come after this, whatever it says.**
    KeyGone,
}

/// Without the signature.
impl fmt::Debug for SignEnd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Signature(_) => f.write_str("Signature"),
            Self::Cancelled => f.write_str("Cancelled"),
            Self::NotPossible(why) => f.debug_tuple("NotPossible").field(why).finish(),
            Self::KeyGone => f.write_str("KeyGone"),
        }
    }
}

/// A signed yes for the chain that brings it to a vault and then to its card.
#[derive(Clone, PartialEq, Eq)]
pub struct ToTheVault {
    /// Its number. [`Event::Handed`](crate::Event::Handed) names it.
    pub number: AnswerId,
    /// The computer that has the card.
    pub computer: String,
    /// The card's id there.
    pub id: String,
    /// The round that was answered.
    pub round: u64,
    /// The vault's id. `None` if it's the one of the card's computer.
    pub vault: Option<String>,
    /// Which call of the vault.
    pub call: VaultCall,
    /// The parameters of that call, as finished JSON.
    pub params: String,
    /// The ids of the requests that were signed, in their order.
    pub requests: Vec<String>,
    /// The card only hears of it when all of them are granted.
    pub all_or_nothing: bool,
    /// The parameters of the card's own answer, as finished JSON.
    pub answer: String,
    /// The moment on the steady clock whose time stands in what was signed.
    pub tapped: Millis,
    /// When the requests end, by this device's time of day.
    pub until: Millis,
}

/// Without the texts, which hold a signature.
impl fmt::Debug for ToTheVault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToTheVault")
            .field("number", &self.number)
            .field("computer", &self.computer)
            .field("id", &self.id)
            .field("round", &self.round)
            .field("vault", &self.vault)
            .field("call", &self.call)
            .field("requests", &self.requests.len())
            .field("tapped", &self.tapped)
            .field("until", &self.until)
            .finish_non_exhaustive()
    }
}

/// What became of the command that a yes for the vault was handed over with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handed {
    /// It's written down. From now on [`Event::Vault`](crate::Event::Vault) says how it stands.
    Kept,
    /// It surely hasn't gone out and never will.
    NotSent,
    /// Nobody knows whether it was written down. If the app ends now, the next start may find it and send it.
    NotKnown,
}

/// A yes from the tap to its signature.
pub(crate) struct Ceremony {
    pub sign: SignId,
    pub to_sign: ToSign,
    /// With what the person began. If any of it is another one by now, what was made doesn't fit any more.
    pub signer: Signer,
    pub choice: Choice,
    pub things: Vec<String>,
    /// On an ordinary card, the option that was tapped and what stood behind it.
    pub option: Option<Tapped>,
    /// The moment for which the bytes were made.
    pub tapped: Millis,
    /// The same moment by the clock of the computer that checks them, as far as it's known.
    pub made_at_ms: i64,
    /// When the present step ends by itself.
    pub until: Millis,
    pub step: Step,
}

/// How far a yes is.
pub(crate) enum Step {
    /// the device asks for the finger, and the first key signs what is allowed.
    Finger,
    /// The interactive check signed; the original envelope still needs a fresh read before it can leave.
    TransferRecheck {
        signature: Vec<u8>,
        verified: Millis,
    },
    /// the device asks for the finger, and the first key signs this. What is allowed is signed by the second key afterwards.
    Introducing(Introduction),
    /// The finger was given for the introduction. The second key signs as soon as the computer has taken it and the app is in front.
    Waiting { is_taken: bool },
    /// The second key signs. `has_a_finger` says whether the person has given one for this yes, to introduce it.
    ByTap { has_a_finger: bool },
}

/// Without the bytes.
impl fmt::Debug for Ceremony {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Ceremony")
            .field("sign", &self.sign)
            .field("tapped", &self.tapped)
            .field("until", &self.until)
            .finish_non_exhaustive()
    }
}
