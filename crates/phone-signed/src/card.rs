//! One card: what it says, why it can't be allowed, and what can be chosen.

use std::collections::BTreeSet;

use cingulate_statements::{Duration, Statement, StatementSet};
use cortexkit_fleet_records::{Signer, signing_input};
use serde_json::{Map, value::RawValue};

use crate::{
    access::VaultAccess,
    checks::MAX_THINGS,
    entry::Entry,
    hour::Hour,
    install::Install,
    json::{Json, Members},
    permission::Permission,
    requests::{self, SecretUse, Usable},
    settings::Settings,
    statement::{Names, Way, Window, may_come_from, rules, vault},
    time::{Now, TimeState, Timing},
};

/// What a card turned out to be.
#[derive(Clone, Debug)]
pub enum Reading {
    /// One of the kinds of this crate. It may still be one that can only be declined.
    Here(Box<SignedCard>),
    /// Not for this crate.
    NotHere(NotHere),
}

/// Why a card isn't for this crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotHere {
    /// Another kind of approval.
    OtherKind,
    /// An installation that asks for nothing to sign.
    PlainInstall,
    /// It isn't even a card with an id and a kind. Nothing can be said about it, and nobody could answer it.
    Unreadable,
}

/// Why nothing but the no is offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnlyNo {
    /// This part can't be read. What the person would have to know may be in it.
    Unreadable(&'static str),
    /// Two parts of the card say different things about this.
    Contradiction(&'static str),
    /// It holds characters that can't be seen. In the facts each one is written out, such as `⟨U+202E⟩`.
    HiddenCharacters,
    /// The computer hides a value, and nobody can tell whether it changes.
    HiddenValue,
    /// A word that this version doesn't know, in this member.
    UnknownWord(&'static str),
    /// What would be signed is written in a version that came after this app. Another device may know it.
    NewerVersion,
    /// The computer itself says that this app isn't shown everything.
    MoreThanShown,
    /// The card's own choices don't fit what would be signed.
    Choices,
    /// A yes needs something besides a signature, for example choosing from a list.
    NeedsMore,
    /// So many things need a signature, more than one can be over: [`MAX_THINGS`] on a card, [`MAX_PICKED`](crate::MAX_PICKED) behind
    /// ticks.
    TooManyThings(usize),
    /// The automation runs on another computer than the one that asks.
    OtherComputer,
    /// The vault that a yes would be for isn't the one of the computer that has sent the card, and that computer isn't the one that
    /// has asked it either. Or the caller doesn't know that computer's vault. See [`Place::this_vault`].
    OtherVault,
    /// A new computer always knows which Fonso asks, and this request names none. So nobody can say who would be allowed.
    NoFonso,
}

/// Why there's no length to choose although the card can be allowed. See [`SignedCard::switched`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NothingOn {
    /// No request is switched on.
    NoneOn,
    /// Those that are on share no length. With another set of them there may be one.
    NoLengthInCommon,
    /// The caller has named a request that isn't on this card or can't be allowed. Its page is about another reading.
    NotUsable,
}

/// What the caller knows by itself of computers and Fonsos.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place {
    /// The computer that has sent the card.
    pub this_computer: ThisComputer,
    /// The vault of that computer: `fed-computer:` and 32 hex digits, the first half of the SHA-256 of its public key.
    ///
    /// **The caller works it out from the pairing and never takes it from the card.** A statement names the vault that a yes is for.
    /// Without this, a computer that somebody has taken over could send a card with a request of another computer's vault, and get the
    /// signature that opens that one. So a request has to be of this vault, or forwarded by another vault to this computer.
    ///
    /// `None` if the caller doesn't know it. Then a card that names any vault can only be declined.
    pub this_vault: Option<String>,
    /// This phone's own names for the computers it's paired with, **each with its line, also when two have the same id.** They win over those on
    /// the card. An id that two of them have names neither, and then no name from the card stands beside it either: one of the two may have
    /// taken the id of the other, and the person would decide by the wrong name.
    pub own_names: Vec<OwnName>,
    /// This phone's own names for all Fonsos that it knows, from all computers it's paired with. If two of them name one id
    /// differently, the one counts where the Fonso lives.
    ///
    /// They win over those on the card, and **a Fonso that isn't among them is never named without its id:** somebody who has taken
    /// over a computer could otherwise file a card for one Fonso and write the name of another beside it.
    pub own_fonsos: Vec<OwnFonso>,
}

impl Place {
    /// The id of the computer that has sent the card, if no other paired one has the same.
    pub(crate) fn this_machine(&self) -> Option<&str> {
        let ThisComputer::Known(id) = &self.this_computer else {
            return None;
        };
        (!self.is_shared(id)).then_some(id)
    }

    /// Whether two paired computers say that this is the id of their machine.
    pub(crate) fn is_shared(&self, id: &str) -> bool {
        let same = self.own_names.iter().filter(|own| own.machine_id == *id);
        same.count() > 1
    }

    /// How a page has to call the Fonso with this id, if a card calls it `name`: by this phone's own name for it, or else by the
    /// card's, and then [`Named::needs_id`](crate::Named::needs_id).
    pub fn fonso(&self, id: &str, name: Option<&str>) -> crate::Named {
        crate::entry::one_fonso(id, name, self)
    }
}

/// The machine id of the computer that has sent the card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ThisComputer {
    /// 32 hex digits.
    Known(String),
    /// The caller doesn't know it. The facts then say so, and the page can't say "on this computer".
    #[default]
    NotKnown,
}

/// This phone's own name for a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnName {
    /// Its machine id.
    pub machine_id: String,
    /// The name.
    pub name: String,
}

/// This phone's own name for a Fonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnFonso {
    /// Its id.
    pub agent_id: String,
    /// The name.
    pub name: String,
}

/// What a card says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Facts {
    /// A permission.
    Permission(Permission),
    /// Several permissions, 2 to [`MAX_THINGS`], that one yes allows together. All have the same
    /// [`issuer`](Permission::issuer) and the same [`decision`](Permission::decision), each has its own computers, and none may
    /// be left out on the page.
    Permissions(Vec<Permission>),
    /// A change of the computer's settings.
    Settings(Settings),
    /// An automation with what it may use.
    Install(Install),
    /// What a Fonso wants to use: saved secrets, `sudo` or SSH.
    SecretUse(SecretUse),
    /// A program that wants into the vault itself.
    VaultAccess(VaultAccess),
    /// A card reserved for giving a recovery key to another computer.
    RecoveryTransfer(crate::RecoveryTransfer),
}

/// One way to say yes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    /// What [`SignedCard::prepare`] takes. It's the id on the card, except for a Fonso's requests: they have one yes on the
    /// card, and this is the length.
    pub id: String,
    /// How long. `None` where nothing of that is signed for the whole: for settings, for access to the vault, for an
    /// installation with permissions, and for several permissions that don't all last equally long. There each part says it for
    /// itself.
    pub lasts: Option<Lasts>,
    /// On a card with a choice of how long: whether the Fonso's workers may, too. With several requests it's `true` as soon
    /// as one of those that are on covers them.
    pub workers: Option<bool>,
    /// Where it counts.
    pub reach: Reach,
    /// It reaches further than what the person sees in front of them, because it lasts until somebody revokes it or covers
    /// the Fonso's workers, too. The page asks for a second tap. An installation never does: what it allows ends with the
    /// version that is installed.
    pub reaches_far: bool,
    /// The permission that it signs, on a card with a choice of how long.
    pub grant_id: Option<String>,
}

/// How long a yes lasts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lasts {
    /// For one use. If it isn't used, it ends ten minutes after the signature.
    Once,
    /// A day from the signature on.
    Day,
    /// An hour from the request on, until this moment.
    Hour {
        /// In Unix milliseconds.
        ends_at_ms: i64,
    },
    /// Until this moment.
    Until {
        /// In Unix milliseconds.
        ends_at_ms: i64,
    },
    /// Until somebody revokes it.
    UntilRevoked,
    /// An hour from the signature on.
    HourFromNow,
    /// As long as this version of the automation is installed.
    WhileInstalled,
}

/// Where a yes counts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reach {
    /// On every computer of [`Permission::computers`], each of several permissions on its own.
    ListedComputers,
    /// Only at the vault that has filed the card. The list of computers says nothing about this choice, and must not stand
    /// next to it.
    OnlyVault {
        /// `fed-computer:` and 32 digits. This isn't a machine id.
        vault: String,
    },
    /// On the computer that has sent the card.
    ThisComputer,
    /// An automation with both: its permissions on their computers, its requests only at [`Install::vault`].
    EachPart,
}

/// What one choice signs.
#[derive(Clone, Debug)]
pub(crate) enum What {
    /// The only permission of the card.
    Single(Entry),
    /// One of several.
    Chosen(Entry),
    /// One that is made from another one at the yes.
    Hour(Hour),
    /// All of them.
    Each(Vec<Entry>),
    /// Statements of the vault, all of them in one envelope.
    Statements {
        set: StatementSet,
        duration: Duration,
        /// An automation's permissions beside them.
        permissions: Vec<Entry>,
    },
    /// One statement about access to the vault. It has an envelope of its own sort.
    Access(Statement),
    /// The one checked statement for a recovery transfer.
    RecoveryTransfer(crate::transfer::TransferStatement),
    /// "Once" or "for a day".
    Vault {
        /// The vault's request, alone in its set.
        set: StatementSet,
        duration: Duration,
        /// The youngest permission of the card. The request itself doesn't say when it was made.
        made_at_ms: i64,
    },
    Plan {
        round: u64,
        plan_digest: String,
        base_revision: String,
        /// When the card was made. It isn't signed.
        made_at_ms: Option<i64>,
    },
}

impl What {
    /// How many things it signs.
    fn count(&self) -> usize {
        match self {
            Self::Each(entries) => entries.len(),
            // The vault's statements are all in one envelope.
            Self::Statements { permissions, .. } => permissions.len() + 1,
            _ => 1,
        }
    }

    fn has_a_record_twice(&self) -> bool {
        let (Self::Each(entries)
        | Self::Statements {
            permissions: entries,
            ..
        }) = self
        else {
            return false;
        };
        let digests: BTreeSet<&str> = entries.iter().map(|entry| &*entry.digest).collect();
        digests.len() < entries.len()
    }

    /// The vault's statements in it.
    fn statements(&self) -> &[Statement] {
        match self {
            Self::Vault { set, .. } | Self::Statements { set, .. } => set.statements(),
            Self::Access(statement) => std::slice::from_ref(statement),
            _ => &[],
        }
    }

    /// Everything in it that goes into the signed bytes, without what the moment and the phone add.
    fn signs(&self) -> Vec<Vec<u8>> {
        let nobody = Signer::Device {
            fingerprint: String::new(),
        };
        let permission = |entry: &Entry| signing_input(&entry.record, &nobody);
        let statements = self.statements().iter().map(|one| one.bytes().to_vec());
        match self {
            Self::Single(entry) | Self::Chosen(entry) => vec![permission(entry)],
            Self::Hour(hour) => vec![permission(hour.from()), hour.grant_id().as_bytes().to_vec()],
            Self::Each(entries) => entries.iter().map(permission).collect(),
            Self::Vault { duration, .. } => statements
                .chain([duration.as_str().as_bytes().to_vec()])
                .collect(),
            Self::Statements {
                duration,
                permissions,
                ..
            } => statements
                .chain([duration.as_str().as_bytes().to_vec()])
                .chain(permissions.iter().map(permission))
                .collect(),
            Self::Access(_) => statements.collect(),
            Self::RecoveryTransfer(transfer) => vec![transfer.statement.bytes().to_vec()],
            Self::Plan {
                round,
                plan_digest,
                base_revision,
                made_at_ms: _,
            } => [&round.to_string(), plan_digest, base_revision]
                .map(|text| text.as_bytes().to_vec())
                .to_vec(),
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Offer {
    /// The id of the card's own option for it.
    pub option: String,
    pub choice: Choice,
    pub what: What,
}

/// A card whose yes is a signature.
///
/// What it says and what it signs come from the same reading of the same bytes, and nothing can be changed afterwards.
#[derive(Clone, Debug)]
pub struct SignedCard {
    pub(crate) id: String,
    pub(crate) decline: Option<String>,
    pub(crate) ends_at_ms: Option<i64>,
    /// When the card was made, if it says so in a form that can be read and by the same clock as the end of the request. It isn't signed.
    pub(crate) made_at_ms: Option<i64>,
    pub(crate) facts: Option<Facts>,
    pub(crate) offers: Vec<Offer>,
    pub(crate) only_no: Vec<OnlyNo>,
    /// The round that an answer names, for settings.
    pub(crate) round: Option<u64>,
    /// The requests that can be switched on, for a Fonso's.
    pub(crate) usable: Vec<Usable>,
    /// The ids of those that are.
    pub(crate) on: Vec<String>,
    pub(crate) nothing_on: Option<NothingOn>,
    pub(crate) takes_a_list: bool,
}

/// A yes that has to be at the vault before the card may hear of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VaultFirst {
    /// Which vault: `fed-computer:` and 32 digits. **It isn't always that of the card's computer.** `None` if the vault
    /// doesn't know its own id, and then it is.
    pub vault: Option<String>,
}

/// What a signature on a card has to name beside the approval key. See [`SignsAs`](crate::SignsAs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Needs {
    /// Nothing else.
    OnlyTheKey,
    /// The pairing with the computer whose vault it is.
    Pairing,
    /// The session with the card's computer.
    Session,
}

impl SignedCard {
    /// The card's id.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// What it says. `None` if that can't be read. Then the page says so and offers the no.
    ///
    /// If [`SignedCard::only_no`] isn't empty, something may be missing in it.
    pub fn facts(&self) -> Option<&Facts> {
        self.facts.as_ref()
    }

    /// Why no yes is offered. Empty if it can be allowed.
    pub fn only_no(&self) -> &[OnlyNo] {
        &self.only_no
    }

    /// The ways to say yes, in the order of the contract and not of the card. None at all if there's an
    /// [`SignedCard::only_no`].
    pub fn choices(&self) -> impl Iterator<Item = &Choice> {
        let open = self.only_no.is_empty();
        (self.offers.iter())
            .filter(move |_| open)
            .map(|offer| &offer.choice)
    }

    /// Whether a yes to this card is one signature for several things. Then the computer has to take that, see
    /// [`SignedCard::takes_a_list`].
    pub fn signs_a_list(&self) -> bool {
        self.only_no.is_empty() && self.offers.iter().any(|offer| offer.what.count() > 1)
    }

    /// Whether the card says that its computer takes one signature for several things, and the vault too if the yes goes there.
    ///
    /// An older computer says nothing, and one that can't tell just then says no. **It means something only on a card that
    /// waits and that was read by itself, in the list or in a notice.** The card inside the reply to an answer never says it.
    pub fn takes_a_list(&self) -> bool {
        self.takes_a_list
    }

    /// The ids of the requests that [`SignedCard::choices`] is about. A card that has just been read has all of them on that
    /// can be allowed. Empty for every other kind of card.
    pub fn on(&self) -> &[String] {
        &self.on
    }

    /// The same card with only these requests switched on, by their [`Request::id`](crate::Request::id). In which order they
    /// are named means nothing: they're signed in that of the card.
    ///
    /// What the card says stays as it is. What can be chosen, until when, and what would be signed is about these. A card
    /// of another kind has no switches and comes back unchanged.
    pub fn switched(&self, on: &[impl AsRef<str>]) -> Self {
        let mut card = self.clone();
        if self.usable.is_empty() {
            return card;
        }
        let is_on = |one: &&Usable| on.iter().any(|id| id.as_ref() == one.id);
        let usable = |id: &str| self.usable.iter().any(|one| one.id == id);
        let chosen: Vec<&Usable> = self.usable.iter().filter(is_on).collect();
        card.on = chosen.iter().map(|one| one.id.clone()).collect();
        (card.offers, card.nothing_on) = if !on.iter().all(|id| usable(id.as_ref())) {
            (Vec::new(), Some(NothingOn::NotUsable))
        } else if chosen.is_empty() {
            (Vec::new(), Some(NothingOn::NoneOn))
        } else {
            requests::offers(&chosen)
        };
        card
    }

    fn all_on(&self) -> Self {
        let all: Vec<&str> = self.usable.iter().map(|one| one.id.as_str()).collect();
        self.switched(&all)
    }

    /// Whether every statement that a yes could sign, whatever is switched on, may come from this computer.
    fn may_name_its_vaults(&self, place: &Place) -> bool {
        let of_requests = self.usable.iter().map(Usable::statement);
        let of_offers = (self.offers.iter()).flat_map(|offer| offer.what.statements());
        (of_requests.chain(of_offers))
            .all(|statement| may_come_from(statement, place.this_vault.as_deref()))
    }

    /// Why [`SignedCard::choices`] is empty although the card can be allowed.
    pub fn nothing_on(&self) -> Option<NothingOn> {
        self.nothing_on.filter(|_| self.only_no.is_empty())
    }

    /// When the card is over for what is switched on: its own end, or an earlier one of these requests. The computers'
    /// clocks say when that is. What each choice signs can end earlier still, and [`SignedCard::timing`] knows it.
    pub fn ends_at_ms(&self) -> Option<i64> {
        let on: Vec<&Usable> = (self.usable.iter())
            .filter(|one| self.on.contains(&one.id))
            .collect();
        let requests = requests::end(&on).or_else(|| {
            let whole = |offer: &Offer| match &offer.what {
                What::Vault { .. } => None,
                what => Window::of(what.statements(), None),
            };
            Some(self.offers.first().and_then(whole)?.until_ms)
        });
        self.ends_at_ms.into_iter().chain(requests).min()
    }

    /// Whether a yes to this card goes to a vault first, and to which. `None` if it goes only to the card, or if there's
    /// only the no. The caller knows by it whose clock counts, and whether this phone can answer here at all.
    pub fn vault_first(&self) -> Option<VaultFirst> {
        // On a card with a choice of how long, the first one may be the vault's own request. That goes to the card, like the
        // permissions beside it, and the rules below say so.
        let statement = self.first_statement()?;
        match rules(statement)?.1 {
            Way::Card => None,
            Way::VaultFirst { .. } => Some(VaultFirst {
                vault: vault(statement).map(str::to_owned),
            }),
        }
    }

    /// The first of the vault's statements that a yes can be about. All of them on one card follow the same rules.
    fn first_statement(&self) -> Option<&Statement> {
        match (self.usable.first(), self.offers.first()) {
            _ if !self.only_no.is_empty() => None,
            (Some(request), _) => Some(request.statement()),
            (None, Some(offer)) => offer.what.statements().first(),
            (None, None) => None,
        }
    }

    /// What a yes to this card names beside the approval key. The page knows by it before the first tap whether something
    /// is missing. [`SignedCard::prepare`] is what decides.
    pub fn needs(&self) -> Needs {
        if matches!(self.facts(), Some(Facts::RecoveryTransfer(_))) {
            return Needs::Pairing;
        }
        let is_plan = |offer: &Offer| matches!(offer.what, What::Plan { .. });
        if self.offers.iter().any(is_plan) {
            return Needs::Session;
        }
        match self.first_statement().and_then(rules) {
            Some((Names::Pairing, _)) => Needs::Pairing,
            _ => Needs::OnlyTheKey,
        }
    }

    /// Whether another reading says the same, so that nothing on the page has to change and a choice already made still
    /// holds: the facts, the choices, the reasons for only the no, the round and all that would be signed.
    ///
    /// Which requests are switched on is the person's doing and not the card's, so it doesn't count here. A new end of the
    /// card doesn't, either, nor does a member that nobody reads, nor what its computer can do, see
    /// [`SignedCard::takes_a_list`].
    pub fn is_same(&self, other: &Self) -> bool {
        let same_offers = |one: &Self, other: &Self| {
            one.offers.len() == other.offers.len()
                && one.offers.iter().zip(&other.offers).all(|(one, other)| {
                    one.option == other.option
                        && one.choice == other.choice
                        && one.what.signs() == other.what.signs()
                })
        };
        let bytes = |card: &Self| -> Vec<Vec<u8>> {
            card.usable.iter().map(|one| one.bytes().to_vec()).collect()
        };
        self.id == other.id
            && self.decline == other.decline
            && self.round == other.round
            && self.only_no == other.only_no
            && self.facts == other.facts
            && bytes(self) == bytes(other)
            && same_offers(&self.all_on(), &other.all_on())
    }

    pub(crate) fn offer(&self, choice: &str) -> Option<&Offer> {
        (self.offers.iter())
            .filter(|_| self.only_no.is_empty())
            .find(|offer| offer.choice.id == choice)
    }

    /// Whether this choice can be signed now. `None` if the card doesn't offer it.
    ///
    /// The end of the card itself isn't signed, and the computer can move it. The rest is.
    pub fn timing(&self, choice: &str, now: Now) -> Option<Timing> {
        let offer = self.offer(choice)?;
        let permissions = |entries: &[Entry]| {
            (entries.iter()).fold(TimeState::Open, |state, entry| {
                state.or(|| TimeState::of_record(&entry.facts, now.ms))
            })
        };
        let requests = |statements: &[Statement]| {
            Window::of(statements, self.made_at_ms)
                .map_or(TimeState::Open, |window| window.state(now.ms))
        };
        let state = match &offer.what {
            What::Single(entry) | What::Chosen(entry) => TimeState::of_record(&entry.facts, now.ms),
            // Its own times begin only at the yes. The end of the card comes below.
            What::Hour(hour) => TimeState::of_making(Some(hour.from().facts.issued_at_ms), now.ms),
            What::Each(entries) => permissions(entries),
            What::Vault {
                set, made_at_ms, ..
            } => TimeState::of_making(Some(*made_at_ms), now.ms).or(|| requests(set.statements())),
            What::Statements {
                set,
                permissions: beside,
                ..
            } => requests(set.statements()).or(|| permissions(beside)),
            What::Access(statement) => requests(std::slice::from_ref(statement)),
            What::RecoveryTransfer(transfer) => {
                let state = match (now.by, u64::try_from(now.ms)) {
                    (crate::Clock::Computer, Ok(ms))
                        if ms >= transfer.statement.expires_at_ms() =>
                    {
                        TimeState::RequestOver
                    }
                    (crate::Clock::Computer, Ok(ms)) if ms >= transfer.issued_at_ms => {
                        TimeState::Open
                    }
                    _ => TimeState::CheckClock,
                };
                return Some(Timing { state, by: now.by });
            }
            What::Plan { made_at_ms, .. } => TimeState::of_making(*made_at_ms, now.ms),
        };
        Some(Timing {
            state: state.or(|| TimeState::of_request(self.ends_at_ms, now.ms)),
            by: now.by,
        })
    }

    /// The members of `consent.answer` that decline the card, without `clientFeatures`. `None` if the card has no no that
    /// can be read.
    ///
    /// A no carries no signature, and it's always possible, whatever the card is like.
    pub fn decline(&self) -> Option<Map<String, serde_json::Value>> {
        Some(self.answer(self.decline.as_deref()?))
    }

    /// What each answer to this card begins with.
    pub(crate) fn answer(&self, choice: &str) -> Map<String, serde_json::Value> {
        let mut answer = Map::new();
        answer.insert("elicitationId".to_owned(), self.id.as_str().into());
        answer.insert("choiceId".to_owned(), choice.into());
        if let Some(round) = self.round {
            answer.insert("expectedRound".to_owned(), round.into());
        }
        answer
    }
}

/// What all kinds of cards have in common.
pub(crate) struct Frame<'a> {
    pub members: Members<'a>,
    pub id: String,
    pub kind: String,
    options: Option<Vec<Json>>,
    pub ends_at_ms: Option<i64>,
    pub only_no: Vec<OnlyNo>,
}

/// An option that the card has to have.
pub(crate) struct Expected {
    pub id: String,
    pub effect: &'static str,
    /// The members beyond id, effect and the words for the person.
    pub more: Vec<(&'static str, Json)>,
}

impl Expected {
    pub fn new(id: impl Into<String>, effect: &'static str) -> Self {
        Self {
            id: id.into(),
            effect,
            more: Vec::new(),
        }
    }

    pub(crate) fn is(&self, option: &Json) -> bool {
        let text = |name| option.member(name).and_then(Json::text);
        let more = |name| self.more.iter().find(|(there, _)| *there == name);
        !self.id.is_empty()
            && text("id") == Some(&self.id)
            && text("effect") == Some(self.effect)
            && ["grant_id", "duration", "workers"].iter().all(|name| {
                match (option.member(name), more(*name)) {
                    (None, None) => true,
                    (Some(there), Some((_, expected))) => there == expected,
                    _ => false,
                }
            })
    }
}

impl<'a> Frame<'a> {
    pub fn read(card: &'a RawValue) -> Option<Self> {
        let members = Members::of(card)?;
        let text = |name| members.json(name).ok()??.text().map(str::to_owned);
        let id = text("elicitationId").filter(|id| !id.is_empty())?;
        let kind = text("kind")?;
        let mut only_no = Vec::new();
        let options = match members.json("options") {
            Ok(Some(Json::List(options))) => Some(options),
            _ => None,
        };
        let ends_at_ms = moment(&members, "expiresAtMs").unwrap_or_else(|part| {
            only_no.push(part);
            None
        });
        // An answer without what they ask for is refused, and a signature can't replace it.
        let asks = |name| !matches!(members.json(name), Ok(None));
        let wants_check = |of: &Json, name| {
            of.member(name)
                .is_some_and(|flag| *flag != Json::Bool(false))
        };
        if ["cardPicks", "inputs", "transientPreview"]
            .into_iter()
            .any(asks)
            || !matches!(
                members.json("requirePresence"),
                Ok(None | Some(Json::Bool(false)))
            )
            || (options.iter().flatten()).any(|option| wants_check(option, "require_presence"))
        {
            only_no.push(OnlyNo::NeedsMore);
        }
        Some(Self {
            members,
            id,
            kind,
            options,
            ends_at_ms,
            only_no,
        })
    }

    /// When the card was made, by its computer's clock.
    pub fn made_at_ms(&mut self) -> Option<i64> {
        moment(&self.members, "createdAtMs").unwrap_or_else(|part| {
            self.only_no.push(part);
            None
        })
    }

    /// The ids of the options with this effect.
    pub fn ids(&self, effect: &str) -> Vec<&str> {
        let text =
            |option: &'_ Json, name| option.member(name).and_then(Json::text).map(str::to_owned);
        (self.options.iter().flatten())
            .filter(|option| text(option, "effect").as_deref() == Some(effect))
            .filter_map(|option| option.member("id")?.text())
            .filter(|id| !id.is_empty())
            .collect()
    }

    /// Whether the card's options are exactly these, in any order. What the person taps is an option of the card, and what
    /// is signed comes from another part of it.
    pub fn check_options(&mut self, expected: &[Expected]) {
        let fits = (self.options.as_ref()).is_some_and(|options| {
            options.len() == expected.len()
                && (expected.iter()).all(|expected| {
                    options.iter().filter(|option| expected.is(option)).count() == 1
                })
        });
        if !fits {
            self.only_no.push(OnlyNo::Choices);
        }
    }

    pub fn finish(self, facts: Option<Facts>, offers: Vec<Offer>, round: Option<u64>) -> Reading {
        self.finish_with(facts, offers, round, Vec::new())
    }

    /// The same for a card whose parts are allowed one by one. `offers` is about all that are `usable`.
    pub fn finish_with(
        mut self,
        facts: Option<Facts>,
        offers: Vec<Offer>,
        round: Option<u64>,
        usable: Vec<Usable>,
    ) -> Reading {
        if facts.is_none() && self.only_no.is_empty() {
            self.only_no.push(OnlyNo::Unreadable("card"));
        }
        let most = offers.iter().map(|offer| offer.what.count()).max();
        if let Some(most) = most.filter(|&most| most > MAX_THINGS) {
            self.only_no.push(OnlyNo::TooManyThings(most));
        }
        if offers.iter().any(|offer| offer.what.has_a_record_twice()) {
            self.only_no.push(OnlyNo::Contradiction("record"));
        }
        // With the same id as another option, nobody could say what an answer with it means.
        let is_one = |id: &str| {
            let ids =
                (self.options.iter().flatten()).filter_map(|option| option.member("id")?.text());
            ids.filter(|other| *other == id).count() == 1
        };
        let decline = (self.ids("decline").first())
            .filter(|id| is_one(id))
            .map(|id| (*id).to_owned());
        let takes_a_list = matches!(
            self.members.json("signatureList"),
            Ok(Some(Json::Bool(true)))
        );
        let nothing_on =
            (offers.is_empty() && !usable.is_empty()).then_some(NothingOn::NoLengthInCommon);
        Reading::Here(Box::new(SignedCard {
            made_at_ms: moment(&self.members, "createdAtMs").ok().flatten(),
            id: self.id,
            decline,
            ends_at_ms: self.ends_at_ms,
            facts,
            offers,
            only_no: self.only_no,
            round,
            on: usable.iter().map(|one| one.id.clone()).collect(),
            usable,
            nothing_on,
            takes_a_list,
        }))
    }
}

/// A moment outside of what is signed.
fn moment(members: &Members<'_>, name: &'static str) -> Result<Option<i64>, OnlyNo> {
    match members.json(name) {
        Ok(None) => Ok(None),
        Ok(Some(value)) => (value.integer())
            .and_then(|ms| i64::try_from(ms).ok())
            .map(Some)
            .ok_or(OnlyNo::Unreadable(name)),
        Err(_) => Err(OnlyNo::Unreadable(name)),
    }
}

/// Reads a card of any kind.
pub fn read(card: &RawValue, place: &Place) -> Reading {
    if let Some(transfer) = crate::transfer::read(card, place) {
        return transfer;
    }
    let Some(frame) = Frame::read(card) else {
        return Reading::NotHere(NotHere::Unreadable);
    };
    let mut reading = match frame.kind.as_str() {
        "grant" => crate::grant::read(frame, place),
        "config_plan" => crate::settings::read(frame),
        "flow_install" => crate::install::read(frame, place),
        "secret_use" => requests::read(frame, place),
        "vault_access" => crate::access::read(frame),
        _ => Reading::NotHere(NotHere::OtherKind),
    };
    // Here and not at each kind of card, so that none can forget it.
    if let Reading::Here(card) = &mut reading
        && card.only_no.is_empty()
        && !card.may_name_its_vaults(place)
    {
        card.only_no.push(OnlyNo::OtherVault);
    }
    // A forwarded request belongs to the vault of another computer, and ends by that one's clock. When the card was made is said by the
    // clock of the computer that has sent it. The two can be hours apart, so one says nothing about the other.
    if let Reading::Here(card) = &mut reading {
        let asked = card.first_statement().and_then(vault);
        if let (Some(asked), Some(own)) = (asked, &place.this_vault)
            && asked != own
        {
            card.made_at_ms = None;
        }
    }
    reading
}
