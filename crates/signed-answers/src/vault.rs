//! The answers that go to a vault first: a yes to a card, when the permission is given by the Credential Vault and not by the
//! card.
//!
//! The person says yes once, and two computers have to hear it, one after the other. The vault gives the permission, and only
//! then does the card wake the Fonso. If the card were first, the Fonso would find no permission and ask again.
//!
//! Between the two, answers get lost. **There's one rule for that: the same bytes again.** A vault counts an envelope only
//! once and answers a repeat with what it said the first time. So nothing here makes, changes or signs an envelope. The
//! [`VaultYes`] brings its parameters as a finished text, and that text is what goes out, each time.
//!
//! **And no [`VaultEnd`] says more than is known.** "Allowed" only after the vault has said so. "Nothing was allowed" only
//! when nothing can have arrived. Once a send has ended without anybody knowing how, that doubt stays, whatever comes later.
//!
//! This isn't a tap, because its end can come much later than any tap may take. It isn't an owed thing either, because what
//! the vault answers decides what happens next. The second half, telling the card, is one:
//! [`Owed::CardAllowed`](crate::Owed::CardAllowed).

use std::fmt;

use crate::CLAUSTRUM;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use service_answers::{
    ACCESS_APPROVE, RefusalClass, RequestResult, SECRET_APPROVE, VaultCode, VaultRefusal,
    VaultReply, read_access_approval, read_secret_approval,
};

use crate::limits::{
    CLOCKS_DIFFER, DAY, FIRST_PAUSE, LONGEST_REST, LONGEST_VAULT_PAUSE, PAUSE_AFTER_THE_WINDOW,
    REGISTERING, REPORT, STORING, VAULT_SEND, WINDOW, growing,
};
use crate::turn::Turn;
use crate::{
    Action, Answer, Call, ChangeId, ComputerId, Key, Line as StoredLine, Millis, Now, Outcome,
    Receipt, StorageTrouble, YesKey,
};

/// Names a card. A card that is asked again is another one, because its round is higher.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Card {
    /// The computer that shows it.
    pub computer: ComputerId,
    /// Its id there.
    pub id: String,
    /// Which filing of it the person has answered.
    pub round: u64,
}

/// Which call brings the yes to the vault.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VaultCall {
    /// For the use of saved keys: `secret.approve`.
    Secret,
    /// For a plugin or a module that wants into the vault: `access.approve`. It has one request.
    Access,
}

/// A yes with its signature, on its way to a vault and then to its card.
#[derive(Clone, PartialEq, Eq)]
pub struct VaultYes {
    /// The card.
    pub card: Card,
    /// The computer whose vault it is. Often it's the card's own.
    pub vault: ComputerId,
    /// The call.
    pub call: VaultCall,
    /// The parameters of that call with the envelope and its signature, as a finished text.
    pub params: String,
    /// The ids of the requests that were signed, in their order.
    pub requests: Vec<String>,
    /// The card only hears of the yes when all of them are granted. For an install, which needs all it asks for.
    pub all_or_nothing: bool,
    /// The parameters of the card's own answer, finished, too.
    pub answer: String,
    /// The moment on the steady clock for which the envelope names its time. The person's finger on the sensor may come a
    /// good while later, and the vault counts its two minutes from the time in the envelope.
    pub tapped: Millis,
    /// When the requests end, by the phone's time of day.
    pub until: Millis,
}

/// Without the texts, which hold a signature.
impl fmt::Debug for VaultYes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "VaultYes({:?}, {:?} at {:?}, {} requests, tapped {}, until {})",
            self.card,
            self.call,
            self.vault,
            self.requests.len(),
            self.tapped,
            self.until,
        )
    }
}

impl VaultYes {
    /// Its request is over, or its vault wouldn't take it any more.
    pub(crate) fn is_too_old(&self, now: Now) -> bool {
        now.real >= self.until || now.steady >= self.tapped.saturating_add(WINDOW)
    }
}

/// The line of a yes in the store.
#[derive(Clone, PartialEq, Eq)]
pub struct VaultLine {
    /// The card. There's only one line for each.
    pub card: Card,
    /// The computer whose vault it is.
    pub vault: ComputerId,
    /// Everything else, as JSON. It holds a signature, so it has to be sealed. When the store can't open the seal of a line
    /// any more, this is empty.
    pub content: String,
    /// Which submission was stored, if the caller could read it.
    pub key: Option<YesKey>,
}

/// Without the content, which holds a signature.
impl fmt::Debug for VaultLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "VaultLine({:?}, vault of {:?}, {} bytes)",
            self.card,
            self.vault,
            self.content.len()
        )
    }
}

/// How far a yes is. The page of the card shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VaultState {
    /// The vault is being asked, or will be as soon as its computer is there.
    Asking,
    /// A send may have arrived, and nobody knows what the vault has made of it. The same bytes are sent again to find out.
    Unsure,
    /// The vault has granted it, and the card's computer has to hear it now.
    Telling,
    /// It's over. Nothing more is said about this yes.
    Over(VaultEnd),
}

/// How a yes has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VaultEnd {
    /// The vault has granted it.
    Allowed {
        /// The requests that it has refused.
        left_out: Vec<NotGranted>,
        /// The card knows of it, or doesn't need to any more. If not, the Fonso may still wait although the permission is
        /// there. [`crate::CardEnd`] says why the card is no longer being told.
        heard: bool,
    },
    /// The vault has granted nothing, or not all of a yes that needs all. The card doesn't hear of it.
    NotAllowed {
        /// The requests that it has granted.
        granted: Vec<String>,
        /// The others.
        refused: Vec<NotGranted>,
    },
    /// The vault has refused the whole yes. Nothing was allowed.
    Refused(VaultCode),
    /// Nobody can say whether the vault has granted it.
    ///
    /// For a day after the request, another yes to this card isn't taken. The vault would refuse it if the first one had
    /// counted, and then "nothing was allowed" would be wrong.
    MayBeAllowed {
        /// What the vault said last, for the app's record.
        said: Option<Said>,
    },
    /// It surely never counted, and it can't count any more: it's too old, or the phone was locked before anything of it had
    /// left. The person can say yes once more, with a new envelope. The line of the old one is gone by then.
    NeedsAnotherYes,
    /// It surely never counted, and the request is over.
    TooLate,
}

/// What a vault has said that doesn't settle anything.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    /// It has refused with this code, which says nothing about an earlier send.
    Code(VaultCode),
    /// Its answer can't be read, or doesn't name each request once.
    Unreadable,
}

/// A request that a vault hasn't granted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotGranted {
    /// The request.
    pub request: String,
    /// The vault's code for it.
    #[serde(serialize_with = "write_code", deserialize_with = "read_code")]
    pub code: VaultCode,
}

fn write_code<S: Serializer>(code: &VaultCode, to: S) -> Result<S::Ok, S::Error> {
    to.serialize_str(code.as_str())
}

fn read_code<'de, D: Deserializer<'de>>(from: D) -> Result<VaultCode, D::Error> {
    String::deserialize(from).map(VaultCode::from)
}

/// What stands in the line of a yes.
#[derive(Serialize, Deserialize)]
struct Kept {
    call: VaultCall,
    params: String,
    requests: Vec<String>,
    all_or_nothing: bool,
    answer: String,
    until: Millis,
    /// When it was written, in Unix milliseconds.
    since: Millis,
}

/// A yes that the vault has granted. Now the card has to hear of it.
#[derive(Debug)]
pub(crate) struct Granted {
    pub command: Option<YesKey>,
    pub card: Card,
    pub answer: String,
    pub until: Millis,
    pub left_out: Vec<NotGranted>,
    /// The card's computer isn't paired any more, so there's nobody to tell.
    pub card_is_gone: bool,
}

/// Every yes on its way to the vault of one computer.
#[derive(Debug, Default)]
pub(crate) struct Asks {
    /// The oldest first.
    list: Vec<Ask>,
}

#[derive(Debug)]
struct Ask {
    command: Option<YesKey>,
    /// Never changed and never made anew.
    yes: VaultYes,
    /// When the first of the requests ends, on the steady clock. Nothing is sent after it.
    until: Millis,
    /// Until when no other yes is taken for the same requests, if this one may have counted. Much later than `until`: the
    /// card can wait longer than its first request, and it may be only this phone's clock that says that one is over.
    forgets: Millis,
    /// The end of the time in which a first arrival surely still counts, and a repeat surely gets the first answer. `None`
    /// for one from before the start: nobody knows how long it lay there.
    window: Option<Millis>,
    stage: Stage,
    line: Line,
    /// The end of one of the sends isn't known. No later one can unsay that.
    doubt: bool,
    /// How often in a row it was sent for nothing.
    vain: u32,
    /// The phone has registered anew because of this one.
    registered: bool,
    /// The computer that shows the card isn't paired any more.
    card_is_gone: bool,
    /// The phone was locked while it was out. If nothing of it has arrived, nothing of it goes any more.
    is_void: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Stage {
    /// Its line is being written. The storage has to say so before this moment.
    Storing(Millis),
    /// It waits for a session, and for this moment if there's one.
    Waits(Option<Millis>),
    /// It's out. After this moment it counts as lost, whatever is reported.
    Out(ChangeId, Millis),
    /// The vault doesn't know the phone. It goes once more when the phone has registered, or at this moment.
    Registers(Millis),
    /// It's over, and the person hears that when its line is gone.
    Deleting(VaultEnd),
    /// The phone was locked while its line was being written. Its command hears that nothing was sent when the line is gone:
    /// before that, the next start could still find it and send it.
    TakenBack,
    /// The person has heard that it may be allowed. The line stays until this can be forgotten.
    Closed,
    /// The vault has granted it, and the rest isn't done here. It's only remembered for a while, so that no other envelope
    /// goes to the vault for something that is granted already.
    Granted,
    /// Nothing more is done here but to get its line away.
    Done,
}

/// Whether anything of a yes is on the storage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line {
    /// It is, or is about to be.
    Kept,
    /// It's being deleted. If the storage says nothing, or that it couldn't, that's asked for again at this moment.
    Going(Millis),
    Gone,
}

/// What an end of a send says about the yes.
enum Heard {
    /// One for each request, in the order in which they were signed.
    Results(Vec<RequestResult>),
    /// Surely nothing has happened, and it may work in a moment.
    NotNow,
    /// Nobody knows.
    Lost,
    Refused(VaultCode),
    Unreadable,
}

/// Codes with which a computer says that it couldn't pass the call on to the vault at the moment.
const NOT_PASSED_ON: [&str; 4] = [
    "provider_unavailable",
    "module_warming",
    "module_reloading",
    "target_unavailable",
];

/// The computer has passed the call on, and the vault didn't answer in time.
const NO_ANSWER: &str = "module_timeout";

impl VaultCall {
    fn operation(self) -> &'static str {
        match self {
            Self::Secret => SECRET_APPROVE,
            Self::Access => ACCESS_APPROVE,
        }
    }

    /// Whether the vault says this only after it has looked for an earlier send with the same bytes. Then it's about that
    /// one, too: if it had counted, its own answer would have come back.
    fn settles(self, code: &VaultCode) -> bool {
        match code {
            VaultCode::ApprovalInvalid => true,
            VaultCode::AlreadyDecided | VaultCode::Expired | VaultCode::StatementChanged => {
                self == Self::Access
            }
            _ => false,
        }
    }
}

impl Heard {
    fn of(yes: &VaultYes, outcome: &Outcome) -> Self {
        let answer = match outcome {
            Outcome::DidNotRun { .. } => return Self::NotNow,
            // The same bytes go once more in both cases. A vault that has counted them says so then, and does nothing a second time.
            Outcome::Unknown | Outcome::LeftOut => return Self::Lost,
            Outcome::Ran(answer) => answer,
        };
        let bytes = match answer {
            Answer::Body(bytes) => bytes,
            Answer::Refused { code, .. } => {
                return match code.as_str() {
                    NO_ANSWER => Self::Lost,
                    code if NOT_PASSED_ON.contains(&code) => Self::NotNow,
                    code => Self::refused(VaultCode::from(code.to_owned()), None),
                };
            }
        };
        let reply = match yes.call {
            VaultCall::Secret => read_secret_approval(bytes),
            VaultCall::Access => read_access_approval(bytes).map(|reply| match reply {
                VaultReply::Done(request) => VaultReply::Done(vec![RequestResult {
                    request,
                    refused: None,
                }]),
                VaultReply::Refused(refusal) => VaultReply::Refused(refusal),
            }),
        };
        match reply {
            Ok(VaultReply::Done(results)) => {
                Self::one_for_each(&yes.requests, results).map_or(Self::Unreadable, Self::Results)
            }
            Ok(VaultReply::Refused(VaultRefusal { code, class, .. })) => Self::refused(code, class),
            Err(_) => Self::Unreadable,
        }
    }

    fn refused(code: VaultCode, class: Option<RefusalClass>) -> Self {
        let passes = matches!(code, VaultCode::StoreError | VaultCode::PairingUnavailable)
            || class == Some(RefusalClass::Transient);
        if passes {
            Self::NotNow
        } else {
            Self::Refused(code)
        }
    }

    fn one_for_each(
        requests: &[String],
        mut results: Vec<RequestResult>,
    ) -> Option<Vec<RequestResult>> {
        let mut sorted = Vec::with_capacity(requests.len());
        for request in requests {
            let place = results.iter().position(|it| it.request == *request)?;
            sorted.push(results.remove(place));
        }
        results.is_empty().then_some(sorted)
    }
}

impl Asks {
    pub fn owns(&self, change: ChangeId) -> bool {
        self.list
            .iter()
            .any(|ask| matches!(ask.stage, Stage::Out(id, _) if id == change))
    }

    /// Takes a yes of the person. It goes out when its line is on the storage.
    pub fn begin(&mut self, command: YesKey, yes: VaultYes, turn: &mut Turn) {
        let kept = Kept {
            call: yes.call,
            params: yes.params.clone(),
            requests: yes.requests.clone(),
            all_or_nothing: yes.all_or_nothing,
            answer: yes.answer.clone(),
            until: yes.until,
            since: turn.now.real,
        };
        let line = VaultLine {
            card: yes.card.clone(),
            vault: yes.vault,
            key: Some(command),
            // It has only texts and numbers, so it can always be written.
            content: serde_json::to_string(&kept).unwrap_or_default(),
        };
        turn.act(Action::Store(Key::Yes(command), StoredLine::Yes(line)));
        self.list.push(Ask {
            command: Some(command),
            until: turn.after(yes.until.saturating_sub(turn.now.real)),
            forgets: turn.after(yes.until.saturating_add(DAY).saturating_sub(turn.now.real)),
            window: Some(yes.tapped.saturating_add(WINDOW)),
            yes,
            stage: Stage::Storing(turn.after(STORING)),
            line: Line::Kept,
            doubt: false,
            vain: 0,
            registered: false,
            card_is_gone: false,
            is_void: false,
        });
    }

    /// Takes over a line from before the start, and says which command it was. It may have gone out, and how long ago that
    /// was is anybody's guess.
    ///
    /// With `is_granted` the vault has granted it already, and only its line is still there.
    pub fn found(&mut self, line: VaultLine, is_granted: bool, turn: &mut Turn) -> Option<YesKey> {
        let kept: Option<Kept> = serde_json::from_str(&line.content).ok();
        let command = kept.as_ref().and(line.key);
        let (stage, state) = match &kept {
            _ if is_granted => (Stage::Granted, None),
            Some(_) => (Stage::Waits(None), Some(VaultState::Unsure)),
            None => {
                // Without its bytes nobody can ask.
                let said = Some(Said::Unreadable);
                let end = VaultEnd::MayBeAllowed { said };
                (Stage::Closed, Some(VaultState::Over(end)))
            }
        };
        let kept = kept.unwrap_or_else(|| Kept {
            call: VaultCall::Secret,
            params: String::new(),
            requests: Vec::new(),
            all_or_nothing: false,
            answer: String::new(),
            // When its requests end is lost with the rest, and nothing of it can be sent any more.
            until: turn.now.real,
            since: turn.now.real,
        });
        // Somebody may have set the clock back meanwhile. So what is left is never more than there was at first.
        let now = turn.now.real.max(kept.since);
        let mut ask = Ask {
            command,
            yes: VaultYes {
                card: line.card,
                vault: line.vault,
                call: kept.call,
                params: kept.params,
                requests: kept.requests,
                all_or_nothing: kept.all_or_nothing,
                answer: kept.answer,
                tapped: turn.now.steady,
                until: kept.until,
            },
            until: turn.after(kept.until.saturating_sub(now)),
            forgets: turn.after(kept.until.saturating_add(DAY).saturating_sub(now)),
            window: None,
            stage,
            line: Line::Kept,
            doubt: true,
            vain: 0,
            registered: false,
            card_is_gone: false,
            is_void: false,
        };
        if let Some(state) = state {
            ask.says(state, turn);
        }
        if !matches!(ask.stage, Stage::Waits(_)) {
            // Nothing of it goes to the vault any more.
            ask.deletes_its_line(turn);
        }
        self.list.push(ask);
        command
    }

    fn of_command(&mut self, command: YesKey) -> Option<&mut Ask> {
        let is_storing = |ask: &&mut Ask| matches!(ask.stage, Stage::Storing(_));
        (self.list.iter_mut().filter(is_storing)).find(|ask| ask.command == Some(command))
    }

    fn of_card(&mut self, card: &Card) -> Option<&mut Ask> {
        self.list.iter_mut().find(|ask| ask.yes.card == *card)
    }

    /// The line of this command is being written.
    pub fn stores(&self, command: YesKey) -> bool {
        let mut asks = self.list.iter();
        asks.any(|ask| ask.command == Some(command) && matches!(ask.stage, Stage::Storing(_)))
    }

    /// Whether an envelope is under way here for one of the requests, or may have counted. A second one must not go beside
    /// it.
    pub fn is_about(&self, yes: &VaultYes) -> bool {
        self.list.iter().any(|ask| {
            let mut requests = ask.yes.requests.iter();
            ask.yes.card == yes.card || requests.any(|request| yes.requests.contains(request))
        })
    }

    // What has happened

    /// The line is on the storage. The command ends here, and from now on the page lives from the [`VaultState`].
    pub fn stored(&mut self, command: YesKey, turn: &mut Turn) {
        if let Some(ask) = self.of_command(command) {
            ask.stage = Stage::Waits(None);
            ask.says(VaultState::Asking, turn);
            turn.act(Action::Receipt(command, Receipt::Kept));
        }
    }

    pub fn not_stored(&mut self, command: YesKey, trouble: StorageTrouble, turn: &mut Turn) {
        if let Some(ask) = self.of_command(command) {
            ask.stage = Stage::Done;
            ask.line = Line::Gone;
            turn.act(Action::Receipt(command, Receipt::NotStored(trouble)));
        }
    }

    /// The line is gone, so nothing of it can ever go out again. Only now does the person hear the end, because it may ask
    /// for another yes.
    pub fn deleted(&mut self, card: &Card, turn: &mut Turn) {
        if let Some(ask) = self.of_card(card)
            && matches!(ask.line, Line::Going(_))
        {
            ask.line = Line::Gone;
            ask.says_its_end(turn);
        }
    }

    pub fn not_deleted(&mut self, card: &Card, turn: &Turn) {
        if let Some(ask) = self.of_card(card)
            && matches!(ask.line, Line::Going(_))
        {
            ask.vain += 1;
            let pause = growing(FIRST_PAUSE, LONGEST_REST, ask.vain);
            ask.line = Line::Going(turn.after(pause));
        }
    }

    pub fn session_up(&mut self) {
        for ask in &mut self.list {
            if let Stage::Waits(pause) = &mut ask.stage {
                *pause = None;
                ask.vain = 0;
            }
        }
    }

    /// A registration is over with its session.
    pub fn session_down(&mut self) {
        for ask in &mut self.list {
            if matches!(ask.stage, Stage::Registers(_)) {
                ask.stage = Stage::Waits(None);
            }
        }
    }

    /// The vault may know the phone now.
    pub fn registered(&mut self) {
        for ask in &mut self.list {
            if matches!(ask.stage, Stage::Registers(_)) {
                ask.registered = true;
                ask.stage = Stage::Waits(None);
            }
        }
    }

    /// This computer isn't paired any more, so nobody can ask its vault.
    pub fn unpaired(&mut self, turn: &mut Turn) {
        for mut ask in std::mem::take(&mut self.list) {
            let card = ask.yes.card.clone();
            if ask.line != Line::Gone {
                turn.act(Action::Delete(Key::Vault(card.clone())));
            }
            match ask.stage {
                Stage::Storing(_) => ask.receipt(Receipt::NotSent, turn),
                Stage::Deleting(_) | Stage::TakenBack => ask.says_its_end(turn),
                Stage::Closed | Stage::Granted | Stage::Done => {}
                Stage::Waits(_) | Stage::Out(..) | Stage::Registers(_) => {
                    let end = VaultEnd::MayBeAllowed { said: None };
                    turn.act(Action::Vault(card, VaultState::Over(end)));
                }
            }
        }
    }

    /// This computer isn't paired any more, and it has shown some of the cards. What hasn't begun yet doesn't begin. The rest
    /// goes on at the vault, and nobody is told in the end.
    pub fn cards_are_gone(&mut self, computer: ComputerId, turn: &mut Turn) {
        let its = |ask: &&mut Ask| ask.yes.card.computer == computer;
        for ask in self.list.iter_mut().filter(its) {
            ask.card_is_gone = true;
            if matches!(ask.stage, Stage::Storing(_)) {
                ask.stage = Stage::Done;
                ask.deletes_its_line(turn);
                ask.receipt(Receipt::NotSent, turn);
            }
        }
    }

    /// The phone was locked. Whoever unlocks it may be somebody else, and doesn't have the card in front of them. So a yes of
    /// which surely nothing has left stays here for good, and its line goes before the next start could find it.
    ///
    /// One in doubt goes on: it may have counted, and the same bytes only find out whether it has.
    pub fn locked(&mut self, turn: &mut Turn) {
        for ask in self.list.iter_mut().filter(|ask| !ask.doubt) {
            match ask.stage {
                Stage::Storing(_) => {
                    ask.deletes_its_line(turn);
                    ask.stage = Stage::TakenBack;
                }
                Stage::Waits(_) | Stage::Registers(_) => {
                    ask.over(VaultEnd::NeedsAnotherYes, turn);
                }
                Stage::Out(..) => ask.is_void = true,
                Stage::Deleting(_)
                | Stage::TakenBack
                | Stage::Closed
                | Stage::Granted
                | Stage::Done => {}
            }
        }
    }

    // On its way

    /// A send has ended. Nothing happens if it wasn't one of these.
    pub fn ended(&mut self, change: ChangeId, outcome: &Outcome, turn: &mut Turn) -> bool {
        let is_registering = (self.list.iter()).any(|ask| matches!(ask.stage, Stage::Registers(_)));
        let is_it = |ask: &&mut Ask| matches!(ask.stage, Stage::Out(number, _) if number == change);
        if let Some(ask) = self.list.iter_mut().find(is_it) {
            ask.ended(outcome, is_registering, turn);
            true
        } else {
            false
        }
    }

    /// Does everything that can be done now. A second call at the same moment finds nothing.
    pub fn go_on(&mut self, is_here: bool, turn: &mut Turn) {
        for place in 0..self.list.len() {
            if let Some(&Stage::Out(change, until)) = self.list.get(place).map(|ask| &ask.stage)
                && turn.is_overdue(until)
            {
                self.ended(change, &Outcome::Unknown, turn);
            }
            if let Some(ask) = self.list.get_mut(place) {
                ask.go_on(is_here, turn);
            }
        }
        (self.list).retain(|ask| ask.stage != Stage::Done || ask.line != Line::Gone);
    }
}

impl Ask {
    fn receipt(&self, receipt: Receipt, turn: &mut Turn) {
        if let Some(key) = self.command {
            turn.act(Action::Receipt(key, receipt));
        }
    }

    /// The answer has come while the vault surely still remembers what it has said about this envelope. The answer may have
    /// waited here for a while, but then the vault has given it even earlier.
    ///
    /// A vault may forget it with the end of the requests, and nobody promises that it doesn't.
    fn is_in_the_window(&self, turn: &Turn) -> bool {
        let ends = self.until.saturating_sub(CLOCKS_DIFFER);
        self.window
            .is_some_and(|end| turn.now.steady < end.min(ends))
    }

    fn ended(&mut self, outcome: &Outcome, is_registering: bool, turn: &mut Turn) {
        match Heard::of(&self.yes, outcome) {
            Heard::Results(results) => self.has_results(results, turn),
            Heard::NotNow => self.again(turn),
            Heard::Lost => {
                if !self.doubt {
                    self.doubt = true;
                    self.says(VaultState::Unsure, turn);
                }
                self.again(turn);
            }
            Heard::Refused(VaultCode::PhoneNotRegistered)
                if !self.registered && self.is_in_the_window(turn) =>
            {
                if !is_registering {
                    turn.act(Action::Register(self.yes.vault));
                }
                if self.is_void && !self.doubt {
                    return self.over(VaultEnd::NeedsAnotherYes, turn);
                }
                self.stage = Stage::Registers(turn.after(REGISTERING));
            }
            Heard::Refused(code) => {
                let settles = self.is_in_the_window(turn) && self.yes.call.settles(&code);
                let end = if self.doubt && !settles {
                    VaultEnd::MayBeAllowed {
                        said: Some(Said::Code(code)),
                    }
                } else {
                    VaultEnd::Refused(code)
                };
                self.over(end, turn);
            }
            Heard::Unreadable => {
                // The vault has taken it, and nobody can read what it has made of it.
                self.doubt = true;
                let said = Some(Said::Unreadable);
                self.over(VaultEnd::MayBeAllowed { said }, turn);
            }
        }
    }

    fn has_results(&mut self, results: Vec<RequestResult>, turn: &mut Turn) {
        let mut granted = Vec::new();
        let mut refused = Vec::new();
        for RequestResult {
            request,
            refused: code,
        } in results
        {
            match code {
                None => granted.push(request),
                Some(code) => refused.push(NotGranted { request, code }),
            }
        }
        if granted.is_empty() && self.doubt && !self.is_in_the_window(turn) {
            // When a vault has forgotten its first answer, it refuses each request of the same envelope, just as if it had
            // never granted one. So this says nothing about the first time.
            let said = refused.into_iter().next().map(|it| Said::Code(it.code));
            return self.over(VaultEnd::MayBeAllowed { said }, turn);
        }
        if granted.is_empty() || self.yes.all_or_nothing && !refused.is_empty() {
            return self.over(VaultEnd::NotAllowed { granted, refused }, turn);
        }
        self.stage = Stage::Granted;
        // Whoever writes down that the card is told now asks for it right after that.
        self.line = Line::Going(turn.after(STORING));
        self.vain = 0;
        turn.granted.push(Granted {
            command: self.command,
            card: self.yes.card.clone(),
            answer: self.yes.answer.clone(),
            until: self.yes.until,
            left_out: refused,
            card_is_gone: self.card_is_gone,
        });
    }

    /// The same bytes once more. Whether there's still a point in it is looked at before they go.
    fn again(&mut self, turn: &mut Turn) {
        if self.is_void && !self.doubt {
            return self.over(VaultEnd::NeedsAnotherYes, turn);
        }
        self.vain += 1;
        let pause = if self.is_in_the_window(turn) {
            growing(FIRST_PAUSE, LONGEST_VAULT_PAUSE, self.vain)
        } else {
            PAUSE_AFTER_THE_WINDOW
        };
        self.stage = Stage::Waits(Some(turn.after(pause)));
    }

    fn says(&self, state: VaultState, turn: &mut Turn) {
        turn.act(Action::Vault(self.yes.card.clone(), state));
    }

    /// Nothing more is sent.
    fn over(&mut self, end: VaultEnd, turn: &mut Turn) {
        if matches!(end, VaultEnd::MayBeAllowed { .. }) {
            // While the line is there, a start asks the vault once more, and no other yes is taken for the same requests.
            self.says(VaultState::Over(end), turn);
            self.stage = Stage::Closed;
        } else {
            self.deletes_its_line(turn);
            self.stage = Stage::Deleting(end);
        }
    }

    fn deletes_its_line(&mut self, turn: &mut Turn) {
        turn.act(Action::Delete(Key::Vault(self.yes.card.clone())));
        self.vain = 0;
        self.line = Line::Going(turn.after(STORING));
    }

    fn says_its_end(&mut self, turn: &mut Turn) {
        match std::mem::replace(&mut self.stage, Stage::Done) {
            Stage::Deleting(end) => self.says(VaultState::Over(end), turn),
            Stage::TakenBack => self.receipt(Receipt::NotSent, turn),
            stage => self.stage = stage,
        }
    }

    fn go_on(&mut self, is_here: bool, turn: &mut Turn) {
        if matches!(self.stage, Stage::Registers(until) if turn.has_come(until)) {
            self.stage = Stage::Waits(None);
        }
        if matches!(self.stage, Stage::Waits(_) | Stage::Registers(_)) {
            self.waits(is_here, turn);
        }
        match self.stage {
            Stage::Storing(until) => {
                if turn.is_overdue(until) {
                    // It may still be written. The storage does one thing after the other, so it's deleted after that. If the
                    // app ends in between, the next start finds the line and sends it.
                    self.deletes_its_line(turn);
                    self.receipt(Receipt::MaybeSent, turn);
                    self.stage = Stage::Done;
                }
            }
            Stage::Deleting(_) | Stage::TakenBack => {
                if turn.has_come(self.until) {
                    // The request is over, so the old bytes can't do anything any more, and nobody signs new ones for it.
                    self.says_its_end(turn);
                }
            }
            Stage::Closed | Stage::Granted => {
                // A quiet app must still clear old signature lines and release the duplicate guard.
                if turn.has_come(self.forgets) {
                    if self.line == Line::Kept {
                        self.deletes_its_line(turn);
                    }
                    self.stage = Stage::Done;
                }
            }
            // The end of a send is waited for, also when the request is over meanwhile. It counts.
            Stage::Out(..) | Stage::Waits(_) | Stage::Registers(_) | Stage::Done => {}
        }
        if let Line::Going(again) = &mut self.line {
            if turn.has_come(*again) {
                turn.act(Action::Delete(Key::Vault(self.yes.card.clone())));
                *again = turn.after(STORING);
            }
            turn.has_come(*again);
        }
    }

    /// It isn't out. Either nothing more is to be done about it, or it goes when it can.
    fn waits(&mut self, is_here: bool, turn: &mut Turn) {
        // This doesn't wait for a tick: nothing that comes together with it could make a late send right.
        if turn.has_come(self.until) {
            if self.doubt {
                self.over(VaultEnd::MayBeAllowed { said: None }, turn);
            } else {
                self.deletes_its_line(turn);
                self.says(VaultState::Over(VaultEnd::TooLate), turn);
                self.stage = Stage::Done;
            }
        } else if !self.doubt && self.window.is_none_or(|end| turn.has_come(end)) {
            self.over(VaultEnd::NeedsAnotherYes, turn);
        } else if let Stage::Waits(pause) = self.stage
            && is_here
            && pause.is_none_or(|at| turn.has_come(at))
        {
            self.send(turn);
        }
    }

    /// Gives it to the library, which sends it when there's a free place.
    fn send(&mut self, turn: &mut Turn) {
        let Some(change) = turn.change_number() else {
            return;
        };
        self.stage = Stage::Out(change, turn.after(VAULT_SEND + REPORT));
        turn.act(Action::Send {
            change,
            computer: self.yes.vault,
            call: Call {
                service: CLAUSTRUM,
                operation: self.yes.call.operation(),
                params: self.yes.params.clone(),
            },
            time: VAULT_SEND,
        });
    }
}

/// Every yes that was given before the lines from before the start were known. Nothing can be said about it until then:
/// there may be another one for the same card.
#[derive(Debug)]
pub(crate) struct Early {
    pub command: YesKey,
    /// The caller may have submitted it before the app restarted.
    pub again: bool,
    pub yes: VaultYes,
    /// The lines have to be there before this moment.
    pub until: Millis,
}
