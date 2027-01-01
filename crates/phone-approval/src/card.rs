//! Reads a card out of the bytes that the computer sent.
//!
//! The reader is generous with showing and strict with allowing. Whatever can be read is shown. But as soon as anything in
//! the card is broken, unclear or of a sort that this version doesn't know, [`Card::only_decline`] has a reason, and
//! nobody can allow it here.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::Arc;

use phone_signed::{
    ChoiceGrant, Facts, OnlyNo, Place, Reading, RecoveryTransfer, SignedCard, TransferState,
    choice_grants,
};
use serde::de::IgnoredAny;
use serde_json::value::RawValue;
use serde_json::{Map, Value};
use service_answers::{ApprovalState, Json};

use crate::authors::NoDoes;
use crate::changes::{self, ChangeRow};
use crate::hidden::{is_blank, is_faithful};
use crate::lasting::ForGood;
use crate::media;
use crate::page::{
    CardText, Change, Command, Comparison, Difference, DryRun, Fact, Kind, Labeled, OnlyDecline,
    Source, Target, Tool, What,
};
use crate::picks::{self, Section};
use crate::programs::Always;
use crate::raw::{Object, whole};
use crate::seal::Definition;
use crate::served::Served;
use crate::signed::SaysItself;
use crate::text::Marker;

/// A card as this version understands it.
#[derive(Clone, Debug)]
pub(crate) struct Card {
    pub id: String,
    pub state: ApprovalState,
    /// Which filing of the card it is. Only a change of settings is filed again under the same id.
    pub round: u64,
    /// What the person agrees to with a yes. If it's another one, the card has changed.
    pub terms: Terms,
    /// What is signed, if a signature is the yes. Then almost nothing else on the card counts.
    pub signed: Option<Box<Signed>>,
    /// What else is needed of an ordinary card on which a choice can be signed.
    pub grants: Option<Grants>,
    /// The original envelope for drawing, never for deciding what an answer means.
    pub served: Option<Served>,
    /// Every yes needs a check of the person.
    pub require_presence: bool,
    /// The card says nothing about a check, although its kind always does. Its computer has an older version.
    pub says_nothing_of_a_check: bool,
    pub asker: Asker,
    /// The Fonso that wrote the automation, on a card that installs one. It only names the asker where nothing else does. It is no proof
    /// of who asked, so it isn't among the terms, and nothing about a yes looks at it.
    pub author: Option<String>,
    pub requester_name: Option<String>,
    pub requester_label: Option<String>,
    pub dedup_key: Option<String>,
    pub no_answer: Option<String>,
    pub default: Option<String>,
    pub times: Times,
    pub answer: Answer,
    /// The names of what is in the card and this version doesn't know.
    pub unknown: Vec<String>,
}

/// The part of a card whose yes is a signature.
#[derive(Clone)]
pub(crate) struct Signed {
    pub card: SignedCard,
    /// The id of the no, if there's one that can't mean anything else.
    pub no: Option<String>,
    /// On the card of an automation, what it says about itself.
    pub says_itself: Option<Arc<SaysItself>>,
    /// Something in that can't be read.
    pub words_are_broken: bool,
    /// On the card of changed settings, the changes as the page shows them.
    pub changes: Arc<[ChangeRow]>,
    /// What the no does on such a card.
    pub no_does: NoDoes,
    /// Whether its computer takes one signature for several things. `None` if this card came inside the reply to an answer,
    /// which never says it.
    pub takes_a_list: Option<bool>,
    /// The card as it came. The facts have names of computers in them, and those can change without the card.
    pub raw: Json,
}

/// An ordinary card on which an option or a tick can have a signed permission behind it.
#[derive(Clone)]
pub(crate) struct Grants {
    /// The same as in [`Signed`].
    pub takes_a_list: Option<bool>,
    /// The same as in [`Signed`].
    pub raw: Json,
}

impl fmt::Debug for Signed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Signed")
            .field("card", &self.card)
            .field("card_bytes", &self.raw.get().len())
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for Grants {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Grants")
            .field("takes_a_list", &self.takes_a_list)
            .field("card_bytes", &self.raw.get().len())
            .finish()
    }
}

/// Everything that a yes is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Terms {
    /// Who asks: the Fonso, whether it's one of its workers, and the program. Their names can change, they can't.
    pub from: (Option<String>, bool, Option<String>),
    pub what: Arc<What>,
    pub every_computer: bool,
    pub options: Vec<Choice>,
    pub sections: Vec<Section>,
    /// The text that has to be read first.
    pub to_read: Option<Marker>,
    pub field: Option<Definition>,
    /// The programs of a command that can be allowed for good.
    pub always: Option<Always>,
    pub digest: Option<String>,
    pub only_decline: Option<OnlyDecline>,
    /// The Spending Tracker marked this card as media, whether or not `what.media` could be read.
    pub media_marked: bool,
}

/// One of the card's own answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Choice {
    pub id: String,
    pub label: String,
    pub detail: Option<String>,
    pub effect: Effect,
    pub group: Group,
    /// A folder grouping is all or nothing, so keep an unreadable folder distinct from a missing one.
    pub folder: Option<Result<String, ()>>,
    pub require_presence: bool,
    /// It allows a single time what its text says.
    pub once: bool,
    /// The permission behind it, or why that can't be signed. **An option that has one is never answered without its signature,**
    /// and its words come from the permission.
    pub grant: Option<Result<Arc<ChoiceGrant>, OnlyNo>>,
    /// That permission as the page shows it, without the bytes to sign. `None` if it can't be read.
    pub for_good: Option<Arc<ForGood>>,
}

impl Choice {
    pub fn text(&self, member: &str, text: String) -> CardText {
        CardText::card(
            text,
            format!("options/{}/{member}", crate::page::segment(&self.id)),
        )
    }

    pub fn shown_label(&self) -> CardText {
        self.text("label", self.label.clone())
    }

    /// Whether the person would read the same on it. A card that has ended can leave out what was only about tapping it, such as `once`. The
    /// permission behind it isn't compared, because its signature is for that one alone.
    pub fn says_the_same(&self, other: &Self) -> bool {
        (&self.id, &self.label, &self.detail, &self.effect)
            == (&other.id, &other.label, &other.detail, &other.effect)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Effect {
    Grant,
    /// One of several ways on. Only a question about an automation has these.
    Choose,
    Decline,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Group {
    None,
    /// `danger`, and any group that this version doesn't know: whoever sets an option apart has a reason.
    Danger,
    Unreadable,
}

/// Who has asked, as the computer says.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Asker {
    pub fonso: Option<String>,
    pub label: Option<String>,
    pub by_worker: bool,
    pub worker_title: Option<String>,
}

/// The card's moments, all by the computer's clock, in Unix milliseconds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Times {
    pub created: Option<i64>,
    pub served: Option<i64>,
    pub expires: Option<i64>,
    pub block_until: Option<i64>,
    /// Until when a report of what became of the yes can still come. Most parts never report, and then it isn't there.
    pub awaits_execution_until: Option<i64>,
}

/// How the card was answered, if it was.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Answer {
    pub choice: Option<String>,
    pub at: Option<i64>,
    /// `user` for the person, or `head` for the Fonso that the asking worker works for. Only permission cards have it.
    pub by: Option<String>,
    pub device: Option<String>,
    pub surface: Option<String>,
    pub selections: Option<BTreeMap<String, Vec<String>>>,
    /// Whether programs were allowed in the project's other worktrees, too.
    pub with_worktrees: bool,
    pub execution: Option<String>,
    pub execution_reason: Option<String>,
    /// It was withdrawn because what it asked for is there now.
    pub access_was_added: bool,
    /// It was withdrawn because the person stopped the Fonso that had asked.
    pub person_stopped: bool,
}

/// The reason with which a card about a sign-in is withdrawn when somebody has signed in.
const ACCESS_ADDED: &str = "access_added";

/// The reason with which a card of any kind is withdrawn when the person has stopped the one who asked.
const PERSON_STOPPED: &str = "person_stopped";

/// The option with which a change of settings is allowed.
const SETTINGS_YES: &str = "approve";

/// Every member that is read here, or that is known and isn't shown. `scope`, `duration` and `argsDigest` are the asker's own
/// data: whatever a yes allows is in the title, the prompt, the facts and the texts of the options.
const KNOWN: [&str; 98] = [
    "answerSeq",
    "answerNote",
    "answeredAtMs",
    "answeredBy",
    "answeredChoiceId",
    "answeredDevice",
    "answeredSurface",
    "appliesTo",
    "argsDigest",
    "argsHash",
    "asker",
    "awaitsExecutionUntilMs",
    "blockUntilMs",
    "callKey",
    "capabilities",
    "cardPicks",
    "changedBy",
    "changes",
    "code",
    "command",
    "commandNote",
    "comparison",
    "configPlan",
    "createdAtMs",
    "declineDoes",
    "dedupKey",
    "default",
    "dryRunText",
    "duration",
    "elicitationId",
    "escalationNote",
    "execution",
    "executionReason",
    "expiresAtMs",
    "expiresInMs",
    "explanation",
    "facts",
    "fieldDirections",
    "fieldTexts",
    "flowInstall",
    "folder",
    "grant",
    "head",
    "headPolicy",
    "home",
    "includeWorktrees",
    "input_supplied",
    "inputs",
    "kind",
    "lateExecution",
    "materialDamage",
    "noAnswer",
    "note",
    "onExpiry",
    "operation",
    "options",
    "outcome",
    // The program of an automation as it's stored. The card has it for reading in `source`.
    "package",
    "parentSessionRef",
    "paths",
    "pattern",
    "picksDigest",
    "presence",
    "preview",
    "program",
    "prompt",
    "reason",
    "replaces",
    "requesterLabel",
    "requesterName",
    "requirePresence",
    "round",
    "sandboxEscape",
    "schemaPin",
    "scope",
    "secretUse",
    "secretUseAnswer",
    "selections",
    "servedAtMs",
    "sessionRef",
    "signIn",
    "signatureList",
    "signatureB64url",
    "source",
    "state",
    "statement",
    "steps",
    "subject",
    "suggestedIs",
    "target",
    "title",
    "transientPreview",
    "unverified",
    "urgency",
    "vaultAccess",
    "warnings",
    "withdrawnReason",
    // The facts of the texts, for `card-words`. An app asks that crate beside this one.
    "words",
];

/// The id of a card, also of one that can't be read otherwise.
pub(crate) fn id_of(raw: &Json) -> Option<String> {
    id_in(&Object::read(raw)?)
}

pub(crate) fn id_in(card: &Object<'_>) -> Option<String> {
    card.glance("elicitationId")
}

/// A card stands for at most so many others that were withdrawn before it.
const MOST_REPLACED: usize = 16;

/// The ids of the cards that this one stands for, the newest first. Only changed settings have them.
///
/// What can't be read of it is left out and noted. The rest of the card is as clear without it, so nobody loses a button for it.
fn replaces(card: &Object<'_>, kind: &Kind, unknown: &mut Vec<String>) -> Vec<String> {
    if *kind != Kind::Settings || !card.has("replaces") {
        return Vec::new();
    }
    let mut note = |what: &str| unknown.push(what.to_owned());
    let Some(entries) = card.glance::<Vec<Box<RawValue>>>("replaces") else {
        note("replaces");
        return Vec::new();
    };
    if entries.len() > MOST_REPLACED {
        note("replaces.more");
    }
    let first = entries.iter().take(MOST_REPLACED);
    let ids = first.filter_map(|entry| {
        let id = filled(serde_json::from_str(entry.get()).ok());
        if id.is_none() {
            note("replaces.entry");
        }
        id
    });
    ids.collect()
}

/// As much of a card of changed settings as is needed to see that it stands for others.
#[derive(Clone, Debug)]
pub(crate) struct Newer {
    pub id: String,
    /// The cards that it stands for.
    pub replaces: Vec<String>,
    pub state: ApprovalState,
    pub round: u64,
    pub created: Option<i64>,
}

impl Newer {
    /// `None` if it stands for none, or can't be read.
    pub fn read(card: &Object<'_>) -> Option<Self> {
        let kind = Kind::from(card.glance::<String>("kind")?);
        let replaces = replaces(card, &kind, &mut Vec::new());
        let state = ApprovalState::from(card.glance::<String>("state")?);
        let is_one = !replaces.is_empty() && !matches!(state, ApprovalState::Other(_));
        is_one.then_some(Self {
            id: filled(card.glance("elicitationId"))?,
            replaces,
            state,
            round: card.glance("round").unwrap_or(0),
            created: card.glance("createdAtMs"),
        })
    }
}

/// As much of a card as is needed to see that it takes the place of another one.
#[derive(Clone, Debug)]
pub(crate) struct Sibling {
    pub id: String,
    /// The two cards share it.
    pub key: String,
    pub requester: Option<String>,
    pub created: Option<i64>,
}

impl Sibling {
    /// `None` if it doesn't wait, or can't take the place of any.
    pub fn read(card: &Object<'_>) -> Option<Self> {
        let state = ApprovalState::from(card.glance::<String>("state")?);
        (state == ApprovalState::Pending).then_some(Self {
            id: card.glance("elicitationId")?,
            key: card.glance("dedupKey")?,
            requester: card.glance("requesterLabel"),
            created: card.glance("createdAtMs"),
        })
    }
}

impl Card {
    pub(crate) fn read_transfer(raw: &Json, place: &Place) -> Option<Self> {
        let Reading::Here(signed) = phone_signed::read(raw, place) else {
            return None;
        };
        let Some(Facts::RecoveryTransfer(transfer)) = signed.facts() else {
            return None;
        };
        let state = match transfer.state {
            TransferState::Pending => ApprovalState::Pending,
            TransferState::Answered => ApprovalState::Answered,
            TransferState::Withdrawn => ApprovalState::Withdrawn,
            TransferState::Expired => ApprovalState::Expired,
            TransferState::Unreadable => ApprovalState::Other(String::new()),
        };
        let no = signed.decline().map(|_| "decline".to_owned());
        let answer = if transfer.end == Some(phone_signed::TransferEnd::Declined) {
            let card = Object::read(raw)?;
            Answer {
                choice: Some("decline".into()),
                device: card.glance("answeredDevice"),
                surface: card.glance("answeredSurface"),
                ..Answer::default()
            }
        } else {
            Answer::default()
        };
        Some(Self {
            id: signed.id().to_owned(),
            state,
            round: 0,
            terms: Terms {
                what: Arc::new(What::only(Kind::RecoveryTransfer)),
                from: (None, false, None),
                every_computer: false,
                options: Vec::new(),
                sections: Vec::new(),
                to_read: None,
                field: None,
                always: None,
                digest: None,
                only_decline: None,
                media_marked: false,
            },
            signed: Some(Box::new(Signed {
                card: *signed,
                no,
                says_itself: None,
                words_are_broken: false,
                changes: Arc::from([]),
                no_does: NoDoes::default(),
                takes_a_list: None,
                raw: raw.clone(),
            })),
            grants: None,
            served: None,
            require_presence: false,
            says_nothing_of_a_check: false,
            asker: Asker::default(),
            author: None,
            requester_name: None,
            requester_label: None,
            dedup_key: None,
            no_answer: None,
            default: None,
            times: Times::default(),
            answer,
            unknown: Vec::new(),
        })
    }

    pub fn transfer(&self) -> Option<&RecoveryTransfer> {
        match self.signed.as_ref()?.card.facts()? {
            Facts::RecoveryTransfer(transfer) => Some(transfer),
            _ => None,
        }
    }

    /// `None` if it can't even be said which card it is or how it stands. `place` has the names of the computers that a
    /// signed permission can be about.
    pub fn read(raw: &Json, place: &Place) -> Option<Self> {
        if phone_signed::is_recovery_transfer(raw) {
            return Self::read_transfer(raw, place);
        }
        let card = &mut Object::read(raw)?;
        let id: String = card.need("elicitationId")?;
        let state = ApprovalState::from(card.need::<String>("state")?);
        if is_blank(&id) || matches!(state, ApprovalState::Other(_)) {
            return None;
        }
        let mut unknown: Vec<String> = (card.names().filter(|name| !is_known(name)))
            .map(|name| format!("card.{name}"))
            .collect();

        let kind_word: String = card.need("kind").unwrap_or_default();
        let mut what = what(card, Kind::from(kind_word.clone()));
        let media_marked = media::is_marked(&Object::read(raw)?);
        // `commandNote` belongs only to a command outside the sandbox. On another kind nobody reads it, so note its name.
        if what.kind != Kind::SandboxEscape && card.has("commandNote") {
            unknown.push("card.commandNote".to_owned());
        }
        // Who asks here is `Newer`. The card itself only notes what can't be read of it.
        replaces(card, &what.kind, &mut unknown);
        // Title, prompt and facts of an automation's card are other words for what is signed. What its author has written and what it
        // would do stands nowhere else.
        let words_are_broken = what.kind == Kind::Install && {
            let again = &mut Object::read(raw)?;
            own_parts(again);
            again.is_broken()
        };
        let always = (what.kind == Kind::SandboxEscape)
            .then(|| always(card, &mut unknown))
            .flatten();
        let mut options = options(card, &what.kind, &mut unknown);
        if let Some(tool) = &mut what.tool {
            tool.has_lasting_yes = options
                .iter()
                .any(|option| option.id == "allow_scope" && option.effect == Effect::Grant);
        }
        reads_what_is_behind(&mut options, raw, place);
        let sections = card.inner("cardPicks", picks::read).unwrap_or_default();
        let digest: Option<String> = card.take("picksDigest");
        let has_picks = card.has("cardPicks");
        let digest_fits = has_picks == digest.as_ref().is_some_and(|digest| !digest.is_empty())
            && has_picks == card.has("picksDigest");
        // A card that has ended has none: its text is gone. A media card never has one either.
        let to_read = if media_marked {
            None
        } else {
            card.inner("transientPreview", Marker::read)
        };
        let every_computer = match card.take::<String>("appliesTo").as_deref() {
            Some("every_computer") => true,
            Some(other) => {
                unknown.push(format!("appliesTo.{other}"));
                false
            }
            None => false,
        };
        let inputs = card.take_with("inputs", |raw| {
            serde_json::from_str::<Vec<&RawValue>>(raw.get()).ok()
        });
        let has_inputs = card.has("inputs") && !inputs.as_ref().is_some_and(Vec::is_empty);
        let has_signed_choice = options.iter().any(|option| option.grant.is_some())
            || sections.iter().any(|section| section.signs_grants);
        let field = match inputs.as_deref() {
            Some([one]) if what.kind == Kind::Consent && !has_signed_choice => {
                Definition::read(one)
            }
            _ => None,
        };
        let round = if field.is_some() {
            card.take::<u64>("round").unwrap_or(0)
        } else {
            card.glance("round").unwrap_or(0)
        };
        let says_nothing_of_a_check =
            what.kind == Kind::SandboxEscape && !card.has("requirePresence");
        let require_presence = card.take("requirePresence").unwrap_or(false);
        let asker = card.inner("subject", Asker::read).unwrap_or_default();
        let author = author_of_flow(card);
        let requester_name = filled(card.take::<String>("requesterName"));
        let requester_label: Option<String> = card.glance("requesterLabel");
        let times = Times {
            created: card.glance("createdAtMs"),
            served: card.glance("servedAtMs"),
            expires: card.take("expiresAtMs"),
            block_until: card.glance("blockUntilMs"),
            awaits_execution_until: card.glance("awaitsExecutionUntilMs"),
        };

        // It looks before all else. What it takes, it reads from what is signed, and nothing below is asked about it.
        let signed = match phone_signed::read(raw, place) {
            Reading::Here(signed) => {
                // Title, prompt and all other words of the card aren't signed. They could say something else than what is, so
                // they end here. An automation may say something about itself, in a place of its own.
                let all = std::mem::replace(&mut what, What::only(Kind::from(kind_word.clone())));
                let is_install = all.kind == Kind::Install;
                let (changes, no_does) = match signed.facts() {
                    Some(Facts::Settings(settings)) => {
                        let label = |id: &str| {
                            let mut its = options.iter().filter(|option| option.id == id);
                            its.next().map(|option| option.label.as_str())
                        };
                        (
                            changes::rows(card, &settings.changes, &mut unknown),
                            NoDoes::read(card, label, &mut unknown),
                        )
                    }
                    _ => {
                        // Only a card of settings has these. On another one nobody reads them, so note their names.
                        for name in ["changedBy", "answerNote", "declineDoes"] {
                            if card.has(name) {
                                unknown.push(format!("card.{name}"));
                            }
                        }
                        (Vec::new(), NoDoes::default())
                    }
                };
                Some(Box::new(Signed {
                    changes: changes.into(),
                    no_does,
                    no: no_of(&signed, &options),
                    takes_a_list: Some(signed.takes_a_list()),
                    card: *signed,
                    says_itself: is_install.then(|| Arc::new(says_itself(all))),
                    words_are_broken,
                    raw: raw.clone(),
                }))
            }
            Reading::NotHere(_) => None,
        };

        // A marked media card is read strictly by the one function the list also uses. When its typed facts fit, none of
        // the requester's title, prompt or facts stand beside them; when they don't, only its own decline remains.
        let media_facts: Option<std::sync::Arc<crate::Media>> = if media_marked {
            media::read(&Object::read(raw)?, &what.kind).map(std::sync::Arc::new)
        } else {
            None
        };
        if let Some(facts) = &media_facts {
            what.title = None;
            what.prompt = None;
            what.facts = Vec::new();
            what.media = Some(facts.clone());
        } else if !media_marked && signed.is_none() && what.kind == Kind::Consent {
            what.spending = media::spending_for(&Object::read(raw)?);
        }

        // The first reason that fits is the one that's told, so the most general stand first.
        let is_prompted = what
            .prompt
            .as_ref()
            .is_some_and(|text| !is_blank(&text.text));
        let is_signed_elsewhere = crate::glance::signed_candidate(card, &what.kind);
        let only_decline = if media_marked {
            if media_facts.is_some() {
                None
            } else {
                Some(OnlyDecline::NotReadable)
            }
        } else if has_inputs && (field.is_none() || signed.is_some()) {
            Some(OnlyDecline::Input)
        } else if signed.is_some() {
            // Its reasons are its own.
            None
        } else if is_signed_elsewhere {
            Some(OnlyDecline::NotBuilt)
        } else if let Kind::Other(_) = what.kind {
            Some(OnlyDecline::UnknownKind)
        } else if card.is_broken()
            || !is_prompted
            || !digest_fits
            // An empty list says that there's nothing to answer. No list says nothing.
            || !card.has("options")
            // Only an ordinary card can ask for a choice.
            || (has_picks && what.kind != Kind::Consent)
            // The same for a text to read first.
            || (to_read.is_some() && what.kind != Kind::Consent)
            || (what.kind == Kind::SandboxEscape
                && (what.command.is_none() || times.expires.is_none()))
            // Nobody can answer such a card, so one that wants an answer is something else.
            || (what.kind == Kind::MacosPermission && !options.is_empty())
        {
            Some(OnlyDecline::NotReadable)
        } else if options.iter().any(|one| one.effect == Effect::Unknown) {
            Some(OnlyDecline::UnknownChoice)
        } else if !what.is_faithful() {
            Some(OnlyDecline::HiddenCharacters)
        } else if !options.is_empty() && !options.iter().any(|one| one.effect == Effect::Decline) {
            Some(OnlyDecline::NoDecline)
        } else {
            None
        };

        let is_signed = signed.is_some();
        let grants = (!is_signed && has_signed_choice).then(|| Grants {
            takes_a_list: Some(card.glance("signatureList") == Some(true)),
            raw: raw.clone(),
        });
        Some(Self {
            grants,
            served: if is_signed || is_signed_elsewhere {
                None
            } else {
                Served::read(raw, card)
            },
            id,
            state,
            round,
            signed,
            terms: Terms {
                from: (
                    asker.fonso.clone(),
                    asker.by_worker,
                    requester_label.clone(),
                ),
                what: Arc::new(what),
                every_computer,
                options,
                sections: if media_marked { Vec::new() } else { sections },
                to_read,
                field,
                always,
                digest: if media_marked { None } else { digest },
                only_decline,
                media_marked,
            },
            require_presence,
            says_nothing_of_a_check,
            asker,
            author,
            requester_name,
            requester_label,
            dedup_key: card.glance("dedupKey"),
            no_answer: filled(card.glance::<String>("noAnswer")),
            default: card.glance("default"),
            times,
            answer: Answer {
                choice: card.glance("answeredChoiceId"),
                at: card.glance("answeredAtMs"),
                by: card.glance("answeredBy"),
                device: card.glance("answeredDevice"),
                surface: card.glance("answeredSurface"),
                selections: card.glance("selections"),
                with_worktrees: card.glance("includeWorktrees").unwrap_or(false),
                execution: card.glance("execution"),
                execution_reason: card.glance("executionReason"),
                // Nothing beside what is signed counts on a signed card.
                access_was_added: !is_signed
                    && card.glance::<String>("withdrawnReason").as_deref() == Some(ACCESS_ADDED),
                // On a signed card, too: it only says why the card is closed, and nothing can be allowed on it any more.
                person_stopped: card.glance::<String>("withdrawnReason").as_deref()
                    == Some(PERSON_STOPPED),
            },
            unknown,
        })
    }

    pub fn is_pending(&self) -> bool {
        self.state == ApprovalState::Pending
    }

    /// Whether its computer takes one signature for several things, if this reading says it.
    pub fn takes_a_list(&self) -> Option<bool> {
        let signed = self.signed.as_ref().and_then(|signed| signed.takes_a_list);
        signed.or_else(|| self.grants.as_ref()?.takes_a_list)
    }

    /// The card came inside the reply to an answer, which never says it.
    pub fn says_nothing_of_a_list(&mut self) {
        if let Some(signed) = &mut self.signed {
            signed.takes_a_list = None;
        }
        if let Some(grants) = &mut self.grants {
            grants.takes_a_list = None;
        }
    }

    /// The card as it came, if names of computers belong to what is signed on it.
    pub fn raw(&self) -> Option<&Json> {
        let signed = self.signed.as_ref().map(|signed| &signed.raw);
        signed.or_else(|| Some(&self.grants.as_ref()?.raw))
    }

    /// Whether it was answered with a yes, by whomever.
    pub fn was_allowed(&self) -> bool {
        self.state == ApprovalState::Answered && self.answered_with() == Some(Effect::Grant)
    }

    /// What the option does with which it was answered. `None` if the card doesn't have it.
    pub fn answered_with(&self) -> Option<Effect> {
        let choice = self.answer.choice.as_deref()?;
        let effect = &self.option(choice)?.effect;
        // The yes of a change of settings has an effect of its own word, because it needs more than the option.
        let is_settings = self.signed.is_some() && self.terms.what.kind == Kind::Settings;
        if is_settings && choice == SETTINGS_YES {
            return Some(Effect::Grant);
        }
        Some(effect.clone())
    }

    /// Whether another reading says the same, so that nothing on the page has to change.
    pub fn is_same(&self, other: &Self) -> bool {
        match (&self.signed, &other.signed) {
            (None, None) => {
                self.terms == other.terms
                    && self.same_words(other)
                    && (self.terms.field.is_none() || self.round == other.round)
            }
            // Only `phone-signed` knows the bytes that would be signed. The rest is what is shown beside them.
            (Some(one), Some(two)) => {
                one.card.is_same(&two.card)
                    && one.no == two.no
                    && one.says_itself == two.says_itself
                    && one.words_are_broken == two.words_are_broken
                    && one.changes == two.changes
                    && one.no_does == two.no_does
                    && self.terms.every_computer == other.terms.every_computer
                    && self.terms.only_decline == other.terms.only_decline
            }
            _ => false,
        }
    }

    /// Choices falling away get their own line only when everything else that a yes means is the same.
    pub fn is_same_beside_picks(&self, other: &Self) -> bool {
        let a = &self.terms;
        let b = &other.terms;
        self.signed.is_none()
            && other.signed.is_none()
            && self.round == other.round
            && a.from == b.from
            && a.what == b.what
            && a.every_computer == b.every_computer
            && a.options == b.options
            && a.to_read == b.to_read
            && a.field == b.field
            && a.always == b.always
            && a.only_decline == b.only_decline
            && a.media_marked == b.media_marked
            && self.same_words(other)
    }

    fn same_words(&self, other: &Self) -> bool {
        // A tap on an old translation must not count for a different text, even when the English didn't change.
        self.served.as_ref().and_then(Served::words)
            == other.served.as_ref().and_then(Served::words)
    }

    /// Whether the asker may change this card under its own id, and nobody has to review it again: it's about a sign-in, and
    /// each of its answers declines, so no tap can allow what somebody hasn't read.
    pub fn changes_in_place(&self) -> bool {
        let mut options = self.terms.options.iter();
        self.terms.what.has_sign_in && options.all(|option| option.effect == Effect::Decline)
    }

    /// The option with this id, if there is exactly one.
    pub fn option(&self, id: &str) -> Option<&Choice> {
        self.terms.option(id)
    }

    /// Whether a yes with this option needs a check of the person, by the card's own word.
    pub fn asks_for_presence(&self, option: &Choice) -> bool {
        self.require_presence || option.require_presence
    }
}

impl Terms {
    /// The option with this id, if there is exactly one. An answer names only the id. If two options shared it, a "no" could
    /// be a yes.
    pub fn option(&self, id: &str) -> Option<&Choice> {
        let mut found = self.options.iter().filter(|option| option.id == id);
        let option = found.next()?;
        found.next().is_none().then_some(option)
    }
}

fn is_known(name: &str) -> bool {
    KNOWN.contains(&name)
}

/// The no of a signed card. An answer names only the id, so it has to mean this one option.
fn no_of(signed: &SignedCard, options: &[Choice]) -> Option<String> {
    let no = signed.decline()?.get("choiceId")?.as_str()?.to_owned();
    let is_one = options.iter().filter(|option| option.id == no).count() == 1;
    is_one.then_some(no)
}

fn says_itself(all: What) -> SaysItself {
    SaysItself {
        title: all.title,
        explanation: all.explanation,
        changes: all.changes,
        warnings: all.warnings,
        comparison: all.comparison,
        capabilities: all.capabilities,
        preview: all.preview,
        source: all.source,
        dry_run: all.dry_run,
        facts: all.facts,
    }
}

/// A text of which at least something can be seen.
fn filled(text: Option<String>) -> Option<String> {
    text.filter(|text| !is_blank(text))
}

/// What somebody has written about the thing, and what it would do.
struct OwnParts {
    explanation: Option<Labeled>,
    changes: Option<Labeled>,
    warnings: Vec<CardText>,
    comparison: Option<Comparison>,
    capabilities: Vec<Fact>,
    preview: Option<Labeled>,
    source: Option<Source>,
    dry_run: Option<DryRun>,
}

fn own_parts(card: &mut Object<'_>) -> OwnParts {
    let labeled = |card: &mut Object<'_>, name: &str| {
        card.inner(name, |inner| {
            Some(Labeled {
                label: CardText::card(inner.need("label")?, format!("{name}/label")),
                text: CardText::as_written(inner.need("text")?),
            })
        })
    };
    let changes = labeled(card, "changes");
    let comparison = card.inner("comparison", comparison);
    OwnParts {
        explanation: labeled(card, "explanation"),
        // It's kept for apps that can't show the comparison, which says the same in its note and its rows.
        changes: changes.filter(|_| comparison.is_none()),
        warnings: (card
            .take::<Vec<String>>("warnings")
            .unwrap_or_default()
            .into_iter())
        .enumerate()
        .map(|(at, text)| CardText::card(text, format!("warnings/{at}")))
        .collect(),
        comparison,
        capabilities: card
            .inner("capabilities", |its| {
                its.list_at("rows", |at, raw| fact("capabilities/rows", at, raw))
            })
            .unwrap_or_default(),
        preview: labeled(card, "preview"),
        source: card.inner("source", |source| {
            Some(Source {
                language: source.need("language")?,
                text: CardText::as_written(source.need("text")?),
            })
        }),
        dry_run: card.inner("dryRunText", |run| {
            let lines = |run: &mut Object<'_>, name| {
                let lines: Vec<String> = run.need(name)?;
                Some(
                    lines
                        .into_iter()
                        .enumerate()
                        .map(|(at, text)| CardText::card(text, format!("dry_run_text/{name}/{at}")))
                        .collect(),
                )
            };
            Some(DryRun {
                summary: CardText::card(run.need("summary")?, "dry_run_text/summary"),
                would: lines(run, "would")?,
                problems: lines(run, "problems")?,
            })
        }),
    }
}

fn fact(list: &str, at: usize, raw: &RawValue) -> Option<Fact> {
    whole(raw, |fact| {
        Some(Fact {
            label: CardText::card(fact.need("label")?, format!("{list}/{at}/label")),
            value: CardText::card(fact.need("value")?, format!("{list}/{at}/value")),
        })
    })
}

/// A comparison counts only as a whole: what is missing in one could be the very thing that the person wouldn't have allowed.
fn comparison(from: &mut Object<'_>) -> Option<Comparison> {
    Some(Comparison {
        against: CardText::card(from.need("against")?, "comparison/against"),
        note: from
            .take("note")
            .map(|text| CardText::card(text, "comparison/note")),
        rows: from
            .has("rows")
            .then(|| from.list_at("rows", difference))??,
    })
}

fn difference(at: usize, raw: &RawValue) -> Option<Difference> {
    whole(raw, |row| {
        let word: String = row.need("change")?;
        let mut read = |member| {
            row.take(member)
                .map(|text| CardText::card(text, format!("comparison/rows/{at}/{member}")))
        };
        let before = read("before");
        let after = read("after");
        let change = match (&*word, before, after) {
            ("changed", before, Some(after)) => Change::Changed { before, after },
            ("added", None, Some(after)) => Change::Added(after),
            ("removed", Some(before), None) => Change::Removed(before),
            // A known word with texts that don't fit to it says something else than it means.
            ("changed" | "added" | "removed", ..) | (_, None, None) => return None,
            (_, before, after) => Change::Other([before, after].into_iter().flatten().collect()),
        };
        Some(Difference {
            label: CardText::card(row.need("label")?, format!("comparison/rows/{at}/label")),
            change,
        })
    })
}

/// Whether the text has the whole name in it, and not only a longer one: "shop.example.com" doesn't name "example.com", and "Editors" not
/// "Editor". The sign that ends a sentence isn't part of a name.
fn names_whole(text: &str, name: &str) -> bool {
    let name = name.trim();
    let goes_on = |one: char| one.is_alphanumeric() || matches!(one, '-' | '_' | '/' | '@' | ':');
    !name.is_empty()
        && text.match_indices(name).any(|(at, _)| {
            let before = text.get(..at).unwrap_or_default();
            let mut after = text.get(at + name.len()..).unwrap_or_default().chars();
            let is_begun = before
                .chars()
                .next_back()
                .is_some_and(|one| goes_on(one) || one == '.');
            let next = after.next();
            let is_going_on = next.is_some_and(goes_on)
                || next == Some('.') && after.next().is_some_and(char::is_alphanumeric);
            !is_begun && !is_going_on
        })
}

/// Everything of the card that is there to be read.
fn what(card: &mut Object<'_>, kind: Kind) -> What {
    let text = |card: &mut Object<'_>, name: &'static str| {
        card.take::<String>(name)
            .map(|text| CardText::card(text, name))
    };
    let own = own_parts(card);
    let command = (kind == Kind::SandboxEscape)
        .then(|| card.inner("sandboxEscape", command))
        .flatten()
        .and_then(|command| with_note(card, command));
    let tool = (kind == Kind::ToolPermission).then(|| Tool {
        command: card.take("command").map(CardText::as_written),
        paths: (card
            .glance::<Vec<String>>("paths")
            .unwrap_or_default()
            .into_iter())
        .map(CardText::as_written)
        .collect(),
        covers: card.glance("pattern").map(CardText::as_written),
        operation: card.glance("operation"),
        home: card.glance("home"),
        suggested_is: card.glance("suggestedIs"),
        has_lasting_yes: false,
    });
    let (title, prompt) = (text(card, "title"), text(card, "prompt"));
    // "Let Cedar use Editor?" and right below it "Editor" says one thing twice.
    let headline = title
        .as_ref()
        .filter(|_| crate::glance::title_asks(title.as_ref(), prompt.as_ref()))
        .map(|title| title.text.clone());
    let target = card.inner("target", |target| {
        let label: String = target.need("label")?;
        Some(Target {
            kind: target.need("kind")?,
            is_named: headline
                .as_ref()
                .is_some_and(|headline| names_whole(headline, &label)),
            label: CardText::card(label, "target/label"),
            // Without it only a picture is missing.
            id: filled(target.glance("id")),
        })
    });
    What {
        media: None,
        spending: None,
        title,
        prompt,
        target,
        command,
        tool,
        note: card.take("escalationNote").map(CardText::as_written),
        facts: card
            .list_at("facts", |at, raw| fact("facts", at, raw))
            .unwrap_or_default(),
        explanation: own.explanation,
        changes: own.changes,
        warnings: own.warnings,
        comparison: own.comparison,
        capabilities: own.capabilities,
        preview: own.preview,
        source: own.source,
        dry_run: own.dry_run,
        field: None,
        // Its content is for the computer that has the button. One that can't be read says nothing about the card.
        has_sign_in: card.glance::<Map<String, Value>>("signIn").is_some(),
        kind,
    }
}

/// If the programs can't be read, the card is as whole as before: they belong only to a yes of their own, which isn't offered then.
fn always(card: &Object<'_>, unknown: &mut Vec<String>) -> Option<Always> {
    let sandbox: Box<RawValue> = card.glance("sandboxEscape")?;
    let sandbox = &mut Object::read(&sandbox)?;
    if !sandbox.has("always_programs") {
        return None;
    }
    let always = sandbox.take_with("always_programs", |raw| {
        Always::read(&mut Object::read(raw)?)
    });
    if always.is_none() {
        unknown.push("sandboxEscape.always_programs".to_owned());
    }
    always
}

fn command(sandbox: &mut Object<'_>) -> Option<Command> {
    let text = filled(sandbox.need::<String>("command"))?;
    let folder = filled(sandbox.need::<String>("cwd"))?;
    let shell = filled(sandbox.need::<String>("shell"))?;
    let marked = crate::CommandParts {
        lines: text
            .split('\n')
            .map(|line| crate::lookalikes::marked(line, true))
            .collect(),
        folder: crate::lookalikes::marked(&folder, false),
        shell: crate::lookalikes::marked(&shell, false),
    };
    Some(Command {
        text: CardText::as_written(text),
        folder: CardText::as_written(folder),
        shell: CardText::as_written(shell),
        marked,
        level: sandbox.need("escapes_level")?,
        keeps_running: sandbox.need("background")?,
        reason: CardText::as_written(sandbox.need("reason")?),
        note: None,
    })
}

/// The sentence below the command says that something of it isn't shown. So a command whose sentence can't be shown as it is
/// counts as one that can't be read, and nobody can allow it.
fn with_note(card: &mut Object<'_>, command: Command) -> Option<Command> {
    if !card.has("commandNote") {
        return Some(command);
    }
    let note = card.take::<String>("commandNote")?;
    let is_fine = !is_blank(&note) && note.chars().count() <= 500 && is_faithful(&note, false);
    is_fine.then_some(Command {
        note: Some(CardText::card(note, "command_note")),
        ..command
    })
}

impl What {
    /// Whether what would run, and where, can be seen for what it is.
    fn is_faithful(&self) -> bool {
        let is_fine = |text: &CardText, may_break| is_faithful(&text.text, may_break);
        let command = self.command.as_ref().is_none_or(|command| {
            is_fine(&command.text, true)
                && is_fine(&command.folder, false)
                && is_fine(&command.shell, false)
                && is_fine(&command.reason, true)
        });
        let tool = self.tool.as_ref().is_none_or(|tool| {
            tool.command.iter().all(|text| is_fine(text, true))
                && tool.covers.iter().all(|text| is_fine(text, true))
                && tool.paths.iter().all(|path| is_fine(path, false))
        });
        command && tool
    }
}

/// The card's options in its order. If one of them can't be read so far that its id is sure, there are none: any of the
/// others could then share its id.
fn options(card: &mut Object<'_>, kind: &Kind, unknown: &mut Vec<String>) -> Vec<Choice> {
    let read = card.list("options", |raw| {
        let mut option = Object::read(raw)?;
        let id: String = filled(option.need::<String>("id"))?;
        let label = filled(option.need::<String>("label"));
        let detail = option.take("detail");
        let presence: Option<bool> = option.take("require_presence");
        let once: Option<bool> = option.take("once");
        let effect = match option.glance::<String>("effect").as_deref() {
            // Something is wrong with it, and a choice that can't be read as it is may not be taken for a harmless one.
            _ if label.is_none() || option.is_broken() => Effect::Unknown,
            Some("grant") => Effect::Grant,
            Some("choose") if *kind == Kind::FlowDecision => Effect::Choose,
            Some("decline") => Effect::Decline,
            _ => Effect::Unknown,
        };
        let group = match option.glance::<String>("group").as_deref() {
            None if !option.has("group") => Group::None,
            None => Group::Unreadable,
            Some(_) => Group::Danger,
        };
        let names: Vec<String> = option.names().map(str::to_owned).collect();
        let group_word = option.glance::<String>("group");
        Some((
            Choice {
                id,
                label: label.unwrap_or_default(),
                detail,
                effect,
                group,
                folder: option
                    .has("folder")
                    .then(|| option.glance("folder").ok_or(())),
                require_presence: presence.unwrap_or(false),
                once: once.unwrap_or(false),
                // Until it's read, nobody can say what it allows.
                grant: (option.has("grant")).then_some(Err(OnlyNo::Unreadable("grant"))),
                for_good: None,
            },
            names,
            group_word,
        ))
    });
    // Without a list, or with a hole in it, nobody knows what the ids mean.
    let Some(read) = read.filter(|read| Some(read.len()) == count(card)) else {
        return Vec::new();
    };
    // An answer names an option by its id. With one id for two of them nobody could say what it would allow.
    let mut ids = BTreeSet::new();
    if !read.iter().all(|(option, ..)| ids.insert(&*option.id)) {
        card.breaks();
        return Vec::new();
    }
    const OF_AN_OPTION: [&str; 9] = [
        "id",
        "label",
        "effect",
        "folder",
        "detail",
        "grant",
        "group",
        "once",
        "require_presence",
    ];
    let mut options = Vec::with_capacity(read.len());
    for (option, names, group) in read {
        let names = names.into_iter();
        unknown.extend(
            (names.filter(|name| !OF_AN_OPTION.contains(&name.as_str())))
                .map(|name| format!("option.{name}")),
        );
        unknown.extend(
            group
                .filter(|group| group != "danger")
                .map(|group| format!("group.{group}")),
        );
        options.push(option);
    }
    options
}

/// Reads the permissions behind the options that have one. Whoever reads them leaves out what can't be read at all.
fn reads_what_is_behind(options: &mut [Choice], raw: &Json, place: &Place) {
    if options.iter().all(|option| option.grant.is_none()) {
        return;
    }
    for (id, grant) in choice_grants(raw, place) {
        let mut its = options.iter_mut().filter(|option| option.id == id);
        if let Some(option) = its.find(|option| option.grant.is_some()) {
            option.for_good = (grant.as_ref().ok()).map(|its| Arc::new(ForGood::new(None, its)));
            option.grant = Some(grant.map(Arc::new));
        }
    }
}

fn count(card: &Object<'_>) -> Option<usize> {
    let entries: Vec<IgnoredAny> = card.glance("options")?;
    Some(entries.len())
}

fn author_of_flow(card: &Object<'_>) -> Option<String> {
    #[derive(serde::Deserialize)]
    struct Install {
        author: Author,
    }
    #[derive(serde::Deserialize)]
    struct Author {
        // The person or the computer has written it, or the computer is too old to say.
        agent_id: Option<String>,
    }
    let kind: String = card.glance("kind")?;
    let install: Install = (kind == "flow_install").then(|| card.glance("flowInstall"))??;
    filled(install.author.agent_id)
}

pub(crate) fn ordinary_who(card: &mut Object<'_>, names: &crate::Names) -> crate::Who {
    let asker = card.inner("subject", Asker::read).unwrap_or_default();
    let author = author_of_flow(card);
    let requester = filled(card.glance("requesterName"));
    crate::show::who(&asker, author.as_ref(), requester.as_ref(), names)
}

/// What the label of a session without a Fonso begins with.
pub(crate) const QUICK_SESSION: &str = "Quick session";

impl Asker {
    fn read(subject: &mut Object<'_>) -> Option<Self> {
        // For a chat without a Fonso both ids are there and empty.
        let agent = filled(subject.take::<String>("agentId"));
        let head = filled(subject.take::<String>("headAgentId"));
        let label = filled(subject.take::<String>("label"));
        let by_worker = subject.take("viaWorker").unwrap_or(false)
            || (agent.is_some() && head.is_some() && agent != head);
        Some(Self {
            // Without an agent the label can be a raw name such as `reserved:aft`, which nobody should read. That of a quick session is
            // for people.
            label: label.filter(|label| agent.is_some() || label.starts_with(QUICK_SESSION)),
            fonso: head.or(agent),
            by_worker,
            worker_title: filled(subject.take::<String>("workerTitle")),
        })
    }
}
