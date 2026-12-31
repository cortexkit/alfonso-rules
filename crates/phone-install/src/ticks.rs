//! What the ticks of a review allow for good, on all computers of the person: "Which Fonsos may use Mail?"
//!
//! It's the same as on an approval card, in `phone-approval/src/lasting.rs`, and the page has the same types for it. A section of the
//! review only promises that its ticks can allow something. What that is, only the computer can say, so it's asked after each tick.
//!
//! - **Every word comes from the bytes that the yes signs.**
//! - **The yes belongs to the ticks that its rows were read for.** From a tick to the answer for it there's no yes.
//! - **All rows were on the screen to their end before a yes counts,** however few they are. They stand below the lists, and the button at
//!   the foot of the screen, so somebody could press it without ever having seen them.
//! - Without a tick that promises something nothing is asked, and the yes needs no signature.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use phone_approval::phone_signed::{
    ChoiceGrant, Clock, MAX_THINGS, Now as Moment, OnlyNo, Place, PublicKey, RecordsToSign,
    ReviewGrants, ReviewTicks, containers_size, review_grants,
};
use phone_approval::{
    ForGood, NotHere, Pale, ROWS_ON_THE_CARD, Rows, RowsId, SigningHere, TicksAllow,
};

use crate::events::{AskId, Millis, SignId};
use crate::limits::LONGEST_ANSWER;
use crate::page::NoYes;
use crate::request::{Containers, SignedGrant};
use crate::review::Review;
use crate::texts::body;
use crate::turn::Turn;

/// What is chosen in each list.
pub(crate) type Selections = BTreeMap<String, Vec<String>>;

/// What this phone knows for signatures at one computer.
#[derive(Clone, Debug)]
pub(crate) struct Signs {
    pub place: Place,
    pub signing: SigningHere,
}

impl Signs {
    /// With what it signs, or why it can't. Before anybody has said it, it's being set up.
    pub fn key(signs: Option<&Self>) -> Result<&PublicKey, NotHere> {
        match signs.map(|signs| &signs.signing) {
            Some(SigningHere::Ready(signer)) => Ok(&signer.key),
            Some(SigningHere::Not(why)) => Err(why.clone()),
            None => Err(NotHere::Preparing),
        }
    }
}

/// The clock of a computer, against the steady one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TheirClock {
    /// What has to be added to the steady time.
    pub ahead: Millis,
    /// Whose it is. The phone's own is taken when the computer hasn't said its time.
    pub by: Clock,
}

impl TheirClock {
    pub fn at(&self, steady: Millis) -> Moment {
        Moment {
            ms: steady.saturating_add(self.ahead),
            by: self.by,
        }
    }
}

/// What stands behind the ticks of the review on the page.
#[derive(Debug, Default)]
pub(crate) struct Ticks {
    /// The ticks that all of this is about. `None` if none of them promises anything.
    of: Option<Selections>,
    is: Behind,
    /// When the person has ticked last.
    ticked: Option<Millis>,
    /// Whether the rows were read. `None` as long as there are none.
    rows: Option<Rows>,
    /// From this moment on no computer takes these permissions any more. `None` if a clock is wrong, and then the signing says it.
    last: Option<Millis>,
    pub is_over: bool,
}

#[derive(Debug, Default)]
enum Behind {
    #[default]
    Nothing,
    /// The computer is asked at this moment.
    Waits(Millis),
    Asked(AskId),
    Here(Here),
    CannotBeSigned(OnlyNo),
    Failed,
}

struct Here {
    /// The answer. The names in the sentences come from this phone, too, and those can change.
    reply: Vec<u8>,
    read: ReviewGrants,
    /// These permissions as the page shows them, without the bytes to sign.
    shown: Arc<[ForGood]>,
    /// So many bytes the request with all of it takes, once it's signed.
    size: usize,
}

/// Without what the person allows.
impl fmt::Debug for Here {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Here({})", self.read.grants.len())
    }
}

/// What the page has of it, and what decides whether there's a yes. When it's another one, the yes has to be read anew.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TicksFace {
    shown: TicksAllow,
    no_yes: Option<NoYes>,
    rows: Option<Rows>,
}

impl Ticks {
    pub fn are_ticked(&mut self, now: Millis) {
        self.ticked = Some(now);
    }

    /// The ticks to ask for, if they are others than those here, and to how many permissions they lead.
    pub fn are_about(&mut self, of: Option<Selections>, count: usize, now: Millis) {
        if of == self.of {
            return;
        }
        // Without a tick of the person, the review itself has ticked something in advance.
        let at = (self.ticked).map_or(now, |at| at.saturating_add(phone_approval::TICKS_REST_FOR));
        self.is = match of {
            // One signature isn't over so many, whatever the computer says.
            Some(_) if count > MAX_THINGS => Behind::CannotBeSigned(OnlyNo::TooManyThings(count)),
            Some(_) => Behind::Waits(at),
            None => Behind::Nothing,
        };
        self.of = of;
        self.starts_over();
    }

    /// Nothing that was read counts any more, and the same ticks are asked for once more.
    pub fn are_read_again(&mut self, now: Millis) {
        if self.of.is_some() {
            self.is = Behind::Waits(now);
            self.starts_over();
        }
    }

    /// The review is over, so nobody asks any more. What was read stays on the page, and nothing there waits for an answer.
    pub fn are_not_asked_for(&mut self) {
        if matches!(self.is, Behind::Waits(_) | Behind::Failed) {
            (self.of, self.is) = (None, Behind::Nothing);
            self.starts_over();
        }
    }

    fn starts_over(&mut self) {
        (self.rows, self.last, self.is_over) = (None, None, false);
    }

    /// The ticks to ask for now.
    pub fn are_due(&self, turn: &mut Turn) -> Option<Selections> {
        match self.is {
            Behind::Waits(at) if turn.has_come(at) => self.of.clone(),
            _ => None,
        }
    }

    pub fn are_asked(&mut self, id: AskId) {
        self.is = Behind::Asked(id);
    }

    /// Whether this question is the newest one.
    pub fn have_asked(&self, id: AskId) -> bool {
        matches!(self.is, Behind::Asked(asked) if asked == id)
    }

    pub fn have_failed(&self) -> bool {
        matches!(self.is, Behind::Failed)
    }

    pub fn fail(&mut self) {
        self.is = Behind::Failed;
    }

    /// The answer to the newest question.
    pub fn were_answered(
        &mut self,
        reply: Vec<u8>,
        review: &Review,
        place: &Place,
        clock: TheirClock,
        turn: &mut Turn,
    ) {
        self.reads(reply, review, place);
        let Behind::Here(here) = &self.is else {
            return;
        };
        let grants = &here.read.grants;
        let ends = grants.iter().flat_map(|its| {
            let records = its.grant.permission().records.iter();
            records.flat_map(|record| {
                // The deadline itself is still in time.
                let delivery = record.deliver_until_ms.saturating_add(1);
                [Some(delivery), record.ends_at_ms]
            })
        });
        let last = ends.flatten().min();
        let last = last.map(|last| last.saturating_sub(clock.ahead));
        self.last = last.filter(|last| *last > turn.now.steady);
        self.rows = Some(unread(here, turn));
    }

    fn reads(&mut self, reply: Vec<u8>, review: &Review, place: &Place) {
        let Some(of) = &self.of else { return };
        let asked = ReviewTicks {
            review_id: &review.id,
            review_digest: &review.digest,
            selections: of,
            promises: &review.promises,
        };
        let read = match body(&reply).filter(|_| reply.len() <= LONGEST_ANSWER) {
            Some(raw) => review_grants(raw, asked, place),
            None => Err(OnlyNo::Unreadable("grants")),
        };
        self.is = match read {
            Ok(read) => Behind::Here(Here {
                size: size(&read, of),
                reply,
                shown: (read.grants.iter())
                    .map(|its| ForGood::new(Some(&its.section), &its.grant))
                    .collect(),
                read,
            }),
            Err(why) => Behind::CannotBeSigned(why),
        };
    }

    /// The phone's own names have changed, and those are among the words that are signed.
    pub fn are_named_anew(&mut self, review: &Review, place: &Place, turn: &mut Turn) {
        let before = self.shown();
        if let Behind::Here(here) = &mut self.is {
            let reply = std::mem::take(&mut here.reply);
            self.reads(reply, review, place);
        }
        self.rows = match &self.is {
            Behind::Here(_) if self.shown() == before => self.rows,
            Behind::Here(here) => Some(unread(here, turn)),
            _ => None,
        };
    }

    pub fn rows(&self) -> Option<Rows> {
        self.rows
    }

    pub fn have_unread_rows(&self) -> bool {
        self.rows.is_some_and(|rows| !rows.was_read)
    }

    pub fn rows_were_read(&mut self, id: RowsId) {
        if let Some(rows) = self.rows.as_mut().filter(|rows| rows.id == id) {
            rows.was_read = true;
        }
    }

    /// The last moment for a yes with these ticks.
    pub fn last(&self) -> Option<Millis> {
        self.last
    }

    /// Looks whether the permissions have run out.
    pub fn are_over(&mut self, turn: &mut Turn) {
        if let Some(last) = self.last.filter(|_| !self.is_over) {
            self.is_over = turn.has_come(last);
        }
    }

    /// Whether these ticks need a signature.
    pub fn sign(&self) -> bool {
        self.of.is_some()
    }

    pub fn shown(&self) -> Option<TicksAllow> {
        match &self.is {
            Behind::Nothing => None,
            Behind::Waits(_) | Behind::Asked(_) => Some(TicksAllow::Reading),
            Behind::Here(here) => Some(TicksAllow::These(here.shown.clone())),
            Behind::CannotBeSigned(why) => Some(TicksAllow::CannotBeSigned(*why)),
            Behind::Failed => Some(TicksAllow::NotRead),
        }
    }

    /// Why there's no yes with these ticks. `signed` are the signatures of the request that goes once more, if it's one: then no key is
    /// needed any more, and they are written down already. `room` is what others have left.
    pub fn no_yes(
        &self,
        signs: Option<&Signs>,
        signed: Option<&Containers>,
        room: usize,
    ) -> Option<NoYes> {
        let here = match &self.is {
            Behind::Nothing => return None,
            Behind::Waits(_) | Behind::Asked(_) => return Some(NoYes::ReadingTicks),
            Behind::Failed => return Some(NoYes::TicksNotRead),
            Behind::CannotBeSigned(why) => {
                return Some(NoYes::CannotSign(Pale::CannotBeSigned(*why)));
            }
            Behind::Here(here) => here,
        };
        if self.is_over {
            Some(NoYes::Expired)
        } else if let Some(signed) = signed {
            // A moment after a start they can still be on their way from the storage.
            (*signed == Containers::NotYet).then_some(NoYes::ReadingTicks)
        } else if here.size > room {
            // The person has to know it before Android asks them who they are.
            Some(NoYes::TooLarge)
        } else if here.read.grants.len() > 1 && !here.read.takes_a_list {
            Some(NoYes::CannotSign(Pale::ComputerTooOld))
        } else {
            let why = Signs::key(signs).err()?;
            Some(NoYes::CannotSign(Pale::NotHere(why)))
        }
    }

    /// So many bytes the signed permissions take. `None` as long as nobody knows them.
    pub fn size(&self) -> Option<usize> {
        match &self.is {
            Behind::Here(here) => Some(here.size),
            _ => None,
        }
    }

    pub fn face(&self, no_yes: Option<NoYes>) -> Option<TicksFace> {
        Some(TicksFace {
            shown: self.shown()?,
            no_yes,
            rows: self.rows,
        })
    }

    /// What a yes with these ticks signs. Empty if it needs no signature, and `None` as long as nobody knows it.
    pub fn grants(&self) -> Option<Vec<ChoiceGrant>> {
        match &self.is {
            Behind::Nothing => Some(Vec::new()),
            Behind::Here(here) => {
                let grants = here.read.grants.iter();
                Some(grants.map(|its| its.grant.clone()).collect())
            }
            _ => None,
        }
    }

    /// The section of each of them, in their order.
    pub fn sections(&self) -> Vec<String> {
        match &self.is {
            Behind::Here(here) => {
                let grants = here.read.grants.iter();
                grants.map(|its| its.section.clone()).collect()
            }
            _ => Vec::new(),
        }
    }

    /// Whether these are the very permissions that were signed for an earlier try. `None` as long as nobody knows it.
    pub fn were_signed_as(&self, signed: &[SignedGrant]) -> Option<bool> {
        let grants = self.grants()?;
        let digests = grants.iter().map(ChoiceGrant::digest);
        Some(digests.eq(signed.iter().map(|its| its.digest.as_str())))
    }
}

/// The rows of an answer that has only just come.
fn unread(here: &Here, turn: &mut Turn) -> Rows {
    let grants = here.read.grants.iter();
    let count: usize = grants.map(|its| its.grant.permission().rows.len()).sum();
    Rows {
        id: RowsId(turn.number()),
        on_a_sheet: count > ROWS_ON_THE_CARD,
        was_read: false,
    }
}

/// How many bytes the signed permissions and the ticks take together.
fn size(read: &ReviewGrants, of: &Selections) -> usize {
    let grants: Vec<ChoiceGrant> = read.grants.iter().map(|its| its.grant.clone()).collect();
    let chosen = of.iter();
    let chosen =
        chosen.map(|(key, ids)| key.len() + ids.iter().map(|id| id.len() + 8).sum::<usize>());
    containers_size(&grants) + chosen.sum::<usize>()
}

/// A yes for which the person is asked who they are.
#[derive(Debug)]
pub(crate) struct Ceremony {
    pub id: SignId,
    pub records: RecordsToSign,
    pub key: PublicKey,
    /// The section of each record, in their order.
    pub sections: Vec<String>,
    /// The name that the request will have.
    pub request: String,
    /// What was on the page. If it's something else now, the signature is for nothing.
    pub shown: Option<TicksAllow>,
    /// After this moment nobody waits for it any more.
    pub until: Millis,
}
