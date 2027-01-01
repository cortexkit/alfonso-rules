//! What the page shows: one value, always whole. The sentences for it are each app's, except where the card has its own.

use std::sync::Arc;

use approval_standing::Note as KeyNote;
use phone_signed::{Named, PermissionLine};

use crate::events::Millis;
use crate::folders::FolderChoice;
use crate::lasting::{Pale, Signs, TicksAllow};
use crate::media::Media;
use crate::picks::{Section, Ticked};
use crate::programs::Programs;
use crate::signed::{Signed, SignedLine};
use crate::text::ToRead;

/// Words that somebody wrote into the card: the program that asks, or a Fonso.
///
/// They are data. Without a translation the screen draws `text` in a look of its own, never as Markdown or links, because the
/// one who asks may write anything.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CardText {
    /// What the page shows without a translation.
    pub text: String,
    /// Where these words came from.
    pub at: At,
}

/// How the page obtained a text from the card.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum At {
    /// A whole text, at the same path as in `card_words::Words::all`.
    Card(Arc<str>),
    /// A cut or joined text, or a sentence of the filing program without a translation path.
    Piece,
    /// A name, data (such as a command or path), or somebody's own words. Show it as it stands, set apart, without claiming a language.
    AsWritten,
}

impl CardText {
    pub(crate) fn card(text: String, path: impl Into<Arc<str>>) -> Self {
        Self {
            text,
            at: At::Card(path.into()),
        }
    }

    pub(crate) fn piece(text: String) -> Self {
        Self {
            text,
            at: At::Piece,
        }
    }

    pub(crate) fn as_written(text: String) -> Self {
        Self {
            text,
            at: At::AsWritten,
        }
    }
}

/// One keyed segment in a card-words path.
pub(crate) fn segment(id: &str) -> String {
    id.replace('~', "~0").replace('/', "~1")
}

/// The page of one approval.
///
/// The caller compares it with the last one as a whole, and sends it on when it differs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// The card's id. Two computers can have different cards with the same one.
    ///
    /// **It can become another one while the page is open.** See "A newer card takes over" at the top of the crate.
    pub id: String,
    /// Names what can be read and tapped here. It goes up when the card, its options or the state change, and never when
    /// only a time, a name, a choice, [`Offer::needs_check`] or [`Offer::then_a_tap_is_enough`] does. It never comes twice, not even on the pages of different cards.
    pub version: Version,
    /// Names what is chosen in the [`sections`](Self::sections) and what stands below them in
    /// [`ticks_allow`](Self::ticks_allow), and which [folder](Self::folder_choice) is chosen.
    pub choices: ChoicesVersion,
    /// How the request stands. Only in [`State::Open`] can an answer be tapped.
    pub state: State,
    /// Where it counts. It's always there and always has to be shown.
    pub place: Place,
    /// Who asks. `None` until the card is there, and on a card whose yes is a signature when nothing that is signed names
    /// somebody. For a change of settings it's the computer itself, and for access to the vault the facts say it.
    pub who: Option<Who>,
    /// “From Browser and Computer Use.” The part of CortexKit that has filed the request, when [`who`](Self::who) is a Fonso, a worker or a
    /// quick session and so doesn't say it. `None` on a command, which only one part files, and on a card whose yes is a signature, because nobody signed it.
    pub filed_by: Option<CardText>,
    /// What a yes would allow. `None` until the card is there.
    pub what: Option<Arc<What>>,
    /// When the request is over.
    pub end: End,
    /// Until this moment on the steady clock the one who asks waits for the answer, and can go on at once with it.
    pub continue_until: Option<Millis>,
    /// What happens without an answer.
    pub silence: Silence,
    /// What there is to choose before a yes, in the card's order.
    pub sections: Vec<Choosing>,
    /// What the ticks in the [`sections`](Self::sections) allow for good, to stand below the list. `None` if nothing that is ticked
    /// does, and while too few or too many are.
    pub ticks_allow: Option<TicksAllow>,
    /// The text that the person has to read before a yes. It's there while the card waits, and only on such a card.
    pub text: Option<ToRead>,
    /// The programs that a yes can allow for good, on the card of a command.
    pub programs: Option<Programs>,
    /// “Underlined characters can look like other characters. Check them before you tap Run once.” This hint does not limit the yes.
    pub has_lookalikes: bool,
    /// The answers that are offered here, in the card's order, except that the yes for programs always stands behind "Run once".
    /// They are there while the request is open, and they stand still while an answer
    /// is on its way and in [`State::GivesWay`].
    ///
    /// For a card whose yes is a signature that's only the no. The yes is in [`signed`](Self::signed).
    pub options: Vec<Offer>,
    /// The folder group and its current selection, if the host draws it. The confirmation still uses an entry in `options`.
    pub folder_choice: Option<FolderChoice>,
    /// Why this version offers no yes, if it doesn't. For a card whose yes is a signature see
    /// [`Signed::no_yes`](crate::Signed::no_yes).
    pub only_decline: Option<OnlyDecline>,
    /// What a card says and offers whose yes is a signature. `None` for every other card.
    ///
    /// If it's there, nothing else on this page is from the card's own words: they aren't signed, and could say something
    /// else than what is.
    pub signed: Option<Signed>,
    /// What the person has to know about this phone before they answer, on a card of changed settings. It stands above the buttons and is
    /// there only while they are.
    ///
    /// With [`Waits`](KeyNote::Waits) the buttons are as ever. With [`NotListed`](KeyNote::NotListed) no answer from this phone counts on that
    /// computer. Then the page offers none, neither here nor in [`signed`](Self::signed), and the app draws "Close" and the way to the
    /// computer's page.
    pub key_note: Option<KeyNote>,
    /// What just happened.
    pub line: Option<Line>,
}

/// Names one state of what can be read and tapped on a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version(pub u64);

/// Names one state of what is chosen on a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChoicesVersion(pub u64);

/// How the request stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// The card is being read. Nothing can be said yet.
    Looking,
    /// The card couldn't be read, nearly always because the computer doesn't answer. It's read again as soon as that is back.
    /// With [`Line::PhoneNotAccepted`] the computer has answered, and doesn't let this device read it.
    Away,
    /// It waits for an answer. Without [`options`](Page::options) see [`Without`].
    Open {
        /// Why there's nothing to tap, if there isn't.
        without: Option<Without>,
    },
    /// the device checks that it's the person.
    Checking {
        /// The option that it's for.
        option: String,
    },
    /// An answer is on its way.
    Sending {
        /// The option that was sent.
        option: String,
    },
    /// The device signs and checks the person once, whatever the card asks for. For a yes that takes only a tap, the device asks
    /// nothing, and this passes at once.
    Signing {
        /// The length that was tapped: the id of a [`Choice`](phone_signed::Choice). On an ordinary card it's the id of the
        /// option.
        length: String,
    },
    /// The computer has withdrawn this change of settings, and a newer one may come right behind it. For at most a second the page
    /// stands as it was, with its buttons. None of them does anything, and nothing is said.
    GivesWay,
    /// A signed yes is with the Credential Vault, or the vault's last word is known and isn't an end that the card has, too.
    AtTheVault(AtVault),
    /// Nobody knows whether the answer has arrived, and the card is being read.
    Unsure,
    /// Nobody knows whether the answer has arrived, and the card couldn't be read or didn't settle it. "It isn't known whether
    /// this was allowed. Look on studio."
    NotKnown,
    /// Its time is over, and the card is being read for how it has ended.
    Over,
    /// It has ended.
    Settled(Settled),
    /// The computer has sent something that isn't a card, or not one of which this version can say how it stands. "Answer
    /// this on another device."
    Unreadable,
    /// The request isn't here any more, and nothing is known about how it ended.
    Gone(Gone),
    /// A card of this kind has a page of its own, which reads it again: [`Kind::RecoveryFile`]. There's nothing to do here, however the
    /// card stands, and it isn't read here any more.
    HasItsOwnPage,
}

/// How a yes stands with the vault. While one of these is there, nothing can be tapped, not even the no: a no to the card
/// beside a permission in the vault would be a lie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtVault {
    /// "Asking the vault on home…"
    Asking,
    /// Nobody knows what the vault has made of it, and it's asked again. "Checking what happened"
    Unsure,
    /// The vault has allowed it, and the one who asked is being told.
    Telling,
    /// The vault has allowed it, and the one who asked couldn't be told. "This is allowed, but Ada hasn't been told. See
    /// Permissions."
    NotHeard,
    /// Nobody can find out any more. "This may already be allowed. If Ada still needs it, she asks again. See Permissions."
    MayBeAllowed,
}

/// Why an open request offers nothing to tap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Without {
    /// The card only informs. "Nothing to answer here. The details below say what to do."
    OnlyInforms,
    /// This version can't even decline it. "Answer this on another device."
    Elsewhere,
    /// The computer takes no answer from this phone to a change of its settings. [`Page::key_note`] says so, and the app draws only "Close".
    KeyNotListed,
}

/// Why a request isn't here any more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gone {
    /// The computer doesn't have it, or not any more.
    NotThere,
    /// It isn't the person's turn. A Fonso decides.
    FonsoDecides,
}

/// How a request has ended, by the word of the computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settled {
    /// What it ended with.
    pub how: Ending,
    /// Who did it.
    pub by: By,
    /// When, as the time of day in Unix milliseconds by the computer's clock.
    pub at: Option<Millis>,
    /// What was allowed for good: "Always allowed: …" with these sentences, made from what was signed. Empty if the option had no
    /// permission behind it. **It names no computer,** because where it counts only the Permissions page says: an older app can
    /// have answered with the same option for its own computer alone.
    pub lasting: Vec<PermissionLine>,
    /// What became of the thing that was allowed. `None` if the computer says nothing about it, and for many requests nothing ever comes.
    pub outcome: Option<Outcome>,
    /// Another card that has taken the place of this one and waits on the same computer. The page offers to open it, and
    /// never does it by itself. A change of settings that names the cards it stands for isn't here: the page goes over to it.
    pub replaced_by: Option<String>,
}

/// What a request has ended with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ending {
    /// It was allowed, with this option.
    Allowed(Option<CardText>),
    /// The giving computer recorded this device's signed recovery approval. This does not attest delivery.
    ApprovalRecorded,
    /// It was declined, with this option if the card names one.
    Declined(Option<CardText>),
    /// It was answered with something that is neither a plain yes nor a plain no, or nobody here can say with what. It must not be
    /// shown as allowed. With the words
    /// of the option, if the card has it.
    Unclear(Option<CardText>),
    /// Its time ran out.
    Expired,
    /// The one who asked has taken it back.
    Withdrawn,
    /// The one who asked has taken it back, because somebody has signed in at the service and it has what it needs.
    AccessAdded,
    /// It was taken back, because the person has stopped the Fonso that asked.
    PersonStopped,
}

/// Who has ended a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    /// The person, on this device. The only one that may be shown as "you".
    ThisPhone,
    /// The person, on another device.
    AnotherDevice,
    /// The person, and nobody can say on which device.
    Somebody,
    /// A Fonso.
    Fonso,
    /// Nobody. It ran out or was taken back.
    Nobody,
}

/// What became of something that was allowed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The one who asked can still say it. This ends by itself after a while, because the report can be lost.
    Awaited,
    /// It was done.
    Done,
    /// It wasn't done and won't be, with the computer's word for the reason, such as `session_ended`. New words can come.
    NotDone(Option<String>),
    /// The one who asked doesn't know it.
    NotKnown,
    /// Something this version doesn't know. It must not be shown as done.
    Other(String),
}

/// Where a yes counts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// On the computer with this name.
    On(String),
    /// On every computer of the person. The name is the one of the computer that asks.
    EveryComputer {
        /// The computer that has the card.
        asked_on: String,
    },
}

/// Who asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Who {
    /// A Fonso.
    Fonso(Fonso),
    /// A worker of a Fonso.
    Worker {
        /// The Fonso it works for.
        of: Fonso,
        /// What it is working on.
        title: Option<CardText>,
    },
    /// A quick session, which has no Fonso.
    QuickSession {
        /// The name of the project that it works in, if there is one.
        project: Option<CardText>,
    },
    /// A program of the computer that the computer knows by name.
    Program(CardText),
    /// A program without a name. The page says just that, never a raw name.
    NotNamed,
}

/// A Fonso, as far as it's needed here. Its picture is found by its id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fonso {
    /// Its id.
    pub id: String,
    /// This phone's own name for it, or else the card's. `None` if nobody knows it.
    pub name: Option<String>,
    /// **The page has to show the id,** because this device doesn't know this Fonso by itself, or knows two that are called so. The name
    /// is then no more than the word of the computer that has sent the card.
    pub needs_id: bool,
}

impl From<&Named> for Fonso {
    fn from(named: &Named) -> Self {
        Self {
            id: named.id.clone(),
            name: named.name.clone(),
            needs_id: named.needs_id,
        }
    }
}

/// When a request is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// Never by itself.
    Never,
    /// At this moment on the steady clock.
    At(Millis),
    /// At a moment that can't be told: by the device's clock it's over, and the computer says that it isn't.
    NotKnown,
}

/// What happens without an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Silence {
    /// Exactly these words, in place of any other line.
    Words(CardText),
    /// The same as with this option, which declines.
    Option(CardText),
    /// The card doesn't say it, or a media spending card's choice label is the app's own word rather than the card's.
    NotSaid,
}

/// A section, and what is chosen in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choosing {
    /// The section.
    pub section: Section,
    /// The ids of the things chosen, in the section's order. What is allowed only through the thing that it lies in isn't among
    /// them: draw the ticks from [`rows`](Self::rows).
    pub chosen: Vec<String>,
    /// How each of the section's things stands, in its order.
    pub rows: Vec<Ticked>,
    /// Neither too few nor too many are chosen.
    pub fits: bool,
}

/// One answer that can be given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// Names it in a tap.
    pub id: String,
    /// What stands on it. Empty for the no of a card whose yes is a signature: nobody has signed the card's word for it, and
    /// the screen has one of its own. **Empty, too, when a permission stands behind it:** the words are then those of
    /// [`Signs::choice`]. Only if that can't be read, the card's own word stands here, so that the person sees which choice it is
    /// that can't be given. **Also empty on both options of a readable media card ([`What::media`]):** the app names its own
    /// `allow_once` grant and `deny` decline. On a marked media card that doesn't fit, the one safe `deny` keeps its served label.
    pub label: CardText,
    /// What stands below it.
    pub detail: Option<CardText>,
    /// It allows. Otherwise it declines.
    pub allows: bool,
    /// It allows much more than was asked for. It stands apart, under "Danger zone", and is never drawn as the main one.
    pub is_dangerous: bool,
    /// The first tap only arms it, and the second one counts. That's so for every dangerous one, unless it allows a single time
    /// what the person has just read as a whole.
    pub takes_two_taps: bool,
    /// The first of the two taps was made. The button says "Tap again to allow".
    pub is_armed: bool,
    /// the device asks for the person before it goes out. The button's words can say it. It can change while the button stands there,
    /// because the person has a setting for the check. The button is no new one then: a tap on it still means the same.
    pub needs_check: bool,
    /// "From then on a tap is enough for everyday permissions like this one." It stands below an option that asks for the finger, and says that this
    /// finger is the last one for everyday permissions here. It changes as [`needs_check`](Self::needs_check) does.
    pub then_a_tap_is_enough: bool,
    /// What a yes with it signs: what stands behind the option and behind the ticks. `None` if it takes no signature.
    pub signs: Option<Signs>,
    /// Why it stands there pale: it can't be signed, or not now. The other answers can be given.
    pub pale: Option<Pale>,
    /// It can be tapped. If not, it's [`pale`](Self::pale), something in [`Page::sections`] is missing, [`Page::ticks_allow`]
    /// isn't read yet, [`Page::text`] isn't there or wasn't read, or it [waits for the end](Self::waits_for_the_end) of its rows.
    pub is_ready: bool,
    /// "Scroll to the end to see what you allow." Nothing else keeps it from being tapped: the last one of its [`Rows`](crate::Rows) wasn't
    /// on the screen yet. The sentence stands above the button of the yes, on the page or on the sheet, wherever the rows are.
    pub waits_for_the_end: bool,
}

/// Why this version offers no yes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnlyDecline {
    /// It's answered with a signature, and this version can't give that one.
    NotBuilt,
    /// A sort of request that this version doesn't know.
    UnknownKind,
    /// An option that this version doesn't know.
    UnknownChoice,
    /// Something in the card can't be read.
    NotReadable,
    /// There are characters in it that can't be seen, so it may be something else than it looks like.
    HiddenCharacters,
    /// The card asks for a form this version doesn't understand.
    Input,
    /// The card has no way to say no, so it isn't what it should be.
    NoDecline,
    /// The caller hasn't given the computer's name, so nobody could see where a yes would count.
    NoComputerName,
    /// “This device can’t prove that it runs the official Alfonso app, so it can’t approve running this command. You can still decline.”
    AppNotProven,
}

/// What just happened. The newest one wins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// "The request changed. Review it again."
    Changed,
    /// “This request changed while you were choosing. ‹Mail› is gone; your other choices are kept.”
    ChoicesGone {
        /// Names of up to three previously chosen items, in the order they were offered.
        names: Vec<CardText>,
        /// How many more choices disappeared.
        more: usize,
    },
    /// "This request changed while you had it open. Please look again." The page is about another card now, see
    /// [`Page::id`].
    Replaced,
    /// "The text has changed. Read it again." Nothing was allowed.
    TextChanged,
    /// The choices in this section aren't accepted.
    WrongChoices {
        /// Its key.
        section: String,
    },
    /// "Nothing was approved.": the check was cancelled, or the computer wants one.
    NothingApproved,
    /// “Nothing was approved. This request now needs your confirmation.”
    ConfirmationNowNeeded,
    /// The check can't be done on this device.
    NoCheck(NoCheck),
    /// The computer doesn't offer this option any more. Nothing was allowed.
    NotOffered,
    /// "This phone can't answer approvals on studio", with the way to its proof.
    PhoneNotAccepted,
    /// "This phone isn't set up to approve on studio yet. You can still decline.", with the way to its proof. The computer has refused a yes.
    YesNotAccepted,
    /// "The request wasn't answered. Try again."
    NotAnswered,
    /// The answer surely wasn't sent, because the computer couldn't be reached in time.
    NotSent,
    /// Something about a yes that is a signature.
    Signed(SignedLine),
}

/// Why the check can't be done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoCheck {
    /// The phone has no screen lock.
    NoScreenLock,
    /// It has one, but this system takes only a fingerprint or a face for the check, and none of them is set up. Android 10 is like
    /// that for a key that has to be unlocked each time.
    NoFinger,
    /// The same, and the phone has no sensor for either. So nothing in its settings helps.
    NoSensor,
    /// The key for approvals is gone, for example after a change of the screen lock.
    KeyGone,
    /// Any other reason.
    Other,
}

/// Everything in the card that says what is asked for. Of a card whose yes is a signature it has only the
/// [`kind`](Self::kind). Of a readable media card it has `kind`, `target` and [`media`](Self::media); `title`, `prompt` and
/// `facts` are empty because what the page says comes from `media`, never the requester's words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct What {
    /// The sort of request.
    pub kind: Kind,
    /// The typed facts of a media spending card, or `None` on every other card and on a media card that can't be read exactly.
    /// When `Some`, the app draws its own sentences from these facts and its display names, not the card's words.
    pub media: Option<Arc<Media>>,
    /// For whom an ordinary spending limit would be crossed. The card's own words say only "This Alfonso", so the page has to name
    /// it. `None` on every other card, also on a media card.
    pub spending: Option<SpendingFor>,
    /// A short title.
    pub title: Option<CardText>,
    /// The question in full.
    pub prompt: Option<CardText>,
    /// What it's about.
    pub target: Option<Target>,
    /// The command that would run outside the sandbox. All of it has to be shown, in letters of one width.
    pub command: Option<Command>,
    /// What a tool wants to do, as filed. The words of the page decide which of it needs to be drawn separately.
    pub tool: Option<Tool>,
    /// What a Fonso has written to a request that it passed on. The facts can have it, too.
    pub note: Option<CardText>,
    /// The facts, for "Details".
    pub facts: Vec<Fact>,
    /// The author's account of what it does.
    pub explanation: Option<Labeled>,
    /// The author's account of what is new. It isn't here beside a [`comparison`](Self::comparison), which says the same more exactly.
    pub changes: Option<Labeled>,
    /// What is odd about it, each in a sentence of the service. They stand right below the question.
    pub warnings: Vec<CardText>,
    /// "What changed": what an automation could do until now, and what it can do with its new version.
    pub comparison: Option<Comparison>,
    /// "What it can do": when it runs, what it reads, whom it writes to.
    pub capabilities: Vec<Fact>,
    /// For example the page that would be read.
    pub preview: Option<Labeled>,
    /// The program that would be installed.
    pub source: Option<Source>,
    /// What a trial has shown.
    pub dry_run: Option<DryRun>,
    /// The sealed field of an open card. It never contains what the person typed.
    pub field: Option<Field>,
    /// The computer has a button beside this card with which somebody signs in at a service again. "Sign in on studio". It's no
    /// answer to the card, and this page has no such button.
    pub has_sign_in: bool,
}

/// Whose limit an ordinary card of the Spending Tracker is about. Each id only finds a name and is never shown, and what a yes
/// allows doesn't depend on any of them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpendingFor {
    /// The Fonso that wants to spend.
    pub agent_id: Option<String>,
    /// The project, if it's the limit of a project.
    pub project_id: Option<String>,
    /// The saved key or sign-in, if it's the limit of one, such as `apikey:openrouter:work`.
    pub credential_id: Option<String>,
}

impl What {
    /// Whether the person would read the same. A field to type in and a button on the computer are there only while a card waits.
    pub(crate) fn says_the_same(&self, other: &Self) -> bool {
        let said = |what: &Self| {
            let mut shown = Self {
                field: None,
                has_sign_in: false,
                ..what.clone()
            };
            if let Some(tool) = &mut shown.tool {
                // The settled card no longer needs to list the alternatives or recommend one of them.
                tool.has_lasting_yes = false;
                tool.suggested_is = None;
            }
            shown
        };
        said(self) == said(other)
    }

    /// Nothing but the sort of the request.
    pub(crate) fn only(kind: Kind) -> Self {
        Self {
            kind,
            media: None,
            spending: None,
            title: None,
            prompt: None,
            target: None,
            command: None,
            tool: None,
            note: None,
            facts: Vec::new(),
            explanation: None,
            changes: None,
            warnings: Vec::new(),
            comparison: None,
            capabilities: Vec::new(),
            preview: None,
            source: None,
            dry_run: None,
            field: None,
            has_sign_in: false,
        }
    }
}

/// What the page can say about a field for a secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    /// Which text belongs to this editor. A different version means the old text must be emptied.
    pub version: Version,
    /// The card's label.
    pub label: CardText,
    /// The service that filed the card and holds the key, not the Fonso on whose behalf it asks.
    pub requester: Option<CardText>,
    /// The maximum UTF-8 byte count.
    pub max_bytes: usize,
    /// Whether a value would fit.
    pub state: FieldState,
    /// The editor must empty its text if it still has any. When open again, ask the person to type it anew.
    pub cleared: bool,
}

/// The only information about the editor's value that the page needs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldState {
    /// Nothing has been typed.
    #[default]
    Empty,
    /// The value fits in the field.
    Ready,
    /// The value has more UTF-8 bytes than the field takes.
    TooLong,
}

/// The sort of a request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// An ordinary request.
    Consent,
    /// A tool wants to read, write or run something.
    ToolPermission,
    /// macOS doesn't allow something, and the person has to change it there.
    MacosPermission,
    /// A command wants to run outside the sandbox. "Runs outside the sandbox, with full access to your logins and files."
    SandboxEscape,
    /// An automation is to be installed, or a form of one from which Fonsos then make their own. It can be an ordinary card or a signed
    /// one.
    Install,
    /// Automations asks how an automation goes on: one that was stopped, that lost a permission, that the person removed, or whose
    /// last run may not have finished. The card says all of it, and each answer is a button.
    FlowDecision,
    /// A permission is to be given, with a signature.
    Permission,
    /// The computer's settings are to be changed, with a signature.
    Settings,
    /// Saved keys, `sudo` or SSH are to be used, with a signature.
    SecretUse,
    /// A program wants into the Credential Vault, with a signature.
    VaultAccess,
    /// The giving vault asks whether to give its recovery key to another computer.
    RecoveryTransfer,
    /// A file that brings the Credential Vault of a computer back is to be made with a passkey. It has a
    /// [page of its own](State::HasItsOwnPage).
    RecoveryFile,
    /// One that this page has no yes for.
    Other(String),
}

impl Kind {
    /// The word of Approvals for this kind, if it has a page of its own.
    pub fn own_page(&self) -> Option<&'static str> {
        matches!(self, Self::RecoveryFile).then_some(RECOVERY_FILE)
    }
}

/// The word for [`Kind::RecoveryFile`].
const RECOVERY_FILE: &str = "vault_recovery_passkey";

impl From<String> for Kind {
    fn from(word: String) -> Self {
        match word.as_str() {
            "consent" => Self::Consent,
            "tool_permission" => Self::ToolPermission,
            "macos_permission" => Self::MacosPermission,
            "sandbox_escape" => Self::SandboxEscape,
            // An automation, or a form of one that several Fonsos then use.
            "flow_install" | "package" => Self::Install,
            "flow_decision" => Self::FlowDecision,
            "grant" => Self::Permission,
            "config_plan" => Self::Settings,
            "secret_use" => Self::SecretUse,
            "vault_access" => Self::VaultAccess,
            RECOVERY_FILE => Self::RecoveryFile,
            "vault_recovery_transfer" => Self::RecoveryTransfer,
            _ => Self::Other(word),
        }
    }
}

/// What a request is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    /// Its sort, such as `app` or `site`, for a symbol. New words can come.
    pub kind: String,
    /// Its name.
    pub label: CardText,
    /// What finds its picture: the name of the package in the catalog. Only a plugin's service has one.
    pub id: Option<String>,
    /// The headline asks about it by its whole name, as in "Let Cedar use Editor?". Then don't draw it once more below.
    pub is_named: bool,
}

/// A command that would run outside the sandbox.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    /// The command, with every space and line break.
    pub text: CardText,
    /// The folder it runs in.
    pub folder: CardText,
    /// The shell it runs in.
    pub shell: CardText,
    /// The same command, folder and shell, with lookalikes marked for display only.
    pub marked: CommandParts,
    /// The sandbox that it leaves: `credentials`, `standard` or `strict`. New words can come.
    pub level: String,
    /// "Keeps running after you answer."
    pub keeps_running: bool,
    /// "Fonso's words": why it's needed.
    pub reason: CardText,
    /// The service's own sentence right below the command, for one of which it couldn't read every part.
    pub note: Option<CardText>,
}

/// The pieces of a sandbox command and its paths, with lookalikes distinguished from characters that cannot be drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandParts {
    /// One paragraph per command line, including empty lines.
    pub lines: Vec<crate::Paragraph>,
    /// The folder it runs in.
    pub folder: crate::Paragraph,
    /// The shell it runs in.
    pub shell: crate::Paragraph,
}

impl CommandParts {
    pub(crate) fn has_lookalikes(&self) -> bool {
        self.lines
            .iter()
            .chain([&self.folder, &self.shell])
            .any(crate::lookalikes::has_marks)
    }
}

/// What a tool wants to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tool {
    /// The command.
    pub command: Option<CardText>,
    /// The files and folders.
    pub paths: Vec<CardText>,
    /// The pattern of what a lasting yes covers.
    pub covers: Option<CardText>,
    /// The filed operation, such as `read` or `write`.
    pub operation: Option<String>,
    /// The home folder on the computer that asks, as filed.
    pub home: Option<String>,
    /// What the suggested folder is, if the card says.
    pub suggested_is: Option<String>,
    /// The card includes a lasting yes for this pattern.
    pub has_lasting_yes: bool,
}

/// One fact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    /// Its name.
    pub label: CardText,
    /// What it says.
    pub value: CardText,
}

/// A text with a heading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Labeled {
    /// The heading.
    pub label: CardText,
    /// The text.
    pub text: CardText,
}

/// An automation beside the version that the person has allowed. All words in it are the service's own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comparison {
    /// With what it's compared, for "Everything else is the same as version 2, which you approved."
    pub against: CardText,
    /// The author's account of what is new.
    pub note: Option<CardText>,
    /// What is different, one thing each.
    pub rows: Vec<Difference>,
}

/// One thing that is different in a new version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    /// What it's about, such as "Runs".
    pub label: CardText,
    /// What was, and what is.
    pub change: Change,
}

/// What was, and what is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// It's another one now.
    Changed {
        /// What it was, if the service says it.
        before: Option<CardText>,
        /// What it is.
        after: CardText,
    },
    /// It's new.
    Added(CardText),
    /// It's gone.
    Removed(CardText),
    /// A word for a change that this version doesn't know. The texts stand there as they are, one after the other.
    Other(Vec<CardText>),
}

/// The text of a program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// Its language, such as `typescript`.
    pub language: String,
    /// The program.
    pub text: CardText,
}

/// What a trial has shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DryRun {
    /// All in one sentence.
    pub summary: CardText,
    /// What would happen.
    pub would: Vec<CardText>,
    /// What went wrong.
    pub problems: Vec<CardText>,
}
