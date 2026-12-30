//! What the sheet shows: one value, always whole. The sentences for it are the screen's.

use std::sync::Arc;

use phone_approval::{NoCheck, Pale, Rows, SignedLine, TicksAllow};

use crate::differences::Difference;
use crate::events::{Asked, Here, Millis, TextId};
use crate::growth::More;
use crate::refusal::Refusal;
use crate::review::{Prose, Review};

/// The sheet of one installation, update or approval.
///
/// The caller compares it with the last one as a whole, and sends it on when it differs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// What the person tapped. It's there from the first moment.
    pub asked: Asked,
    /// The computer that has made the review and gets the yes.
    pub computer: Computer,
    /// Names what can be read and tapped here. It never comes twice, not even on different sheets.
    pub version: Version,
    /// Names what is chosen and what that allows. It goes up with every change of it.
    pub choices: ChoicesVersion,
    /// How it stands.
    pub state: State,
    /// The review. It stays on the page while its request is under way.
    pub review: Option<Arc<Review>>,
    /// What is different, if this review has taken the place of another one that was on the page: "The review changed".
    pub changed: Option<Changes>,
    /// What there is to choose, and what is chosen.
    pub choosing: Vec<Choosing>,
    /// What was chosen can't be changed, because the same request goes once more.
    pub choices_are_fixed: bool,
    /// What each automation can do after the update that it couldn't before. All boxes need a tick, even on a retry.
    pub access: Vec<AccessBox>,
    /// What the ticks allow for good, on all computers that it names. It stands below the lists as on an approval card. `None` if no tick
    /// allows such a thing.
    pub ticks_allow: Option<TicksAllow>,
    /// How many permissions the ticks lead to, and how many one yes can sign. It's there from the tick on, without the computer. `None` if
    /// no tick on this page can allow something for good.
    pub permissions: Option<Permissions>,
    /// The rows in [`ticks_allow`](Self::ticks_allow), as soon as they're there. **The yes waits until the last one was on the screen,** and
    /// whoever draws them says that with [`Event::RowsWereRead`](crate::Event::RowsWereRead). If they stand
    /// [on a sheet](Rows::on_a_sheet) of their own, the button of the yes opens it, and the yes itself stands at its end.
    pub rows: Option<Rows>,
    /// The person will be asked who they are two times, and the button says it before: once by this phone for what the ticks allow, and
    /// once by the computer, because something here isn't CortexKit's own. With other ticks it can be another word. The computer can
    /// still ask when this is `false`.
    pub asks_twice: bool,
    /// When the review runs out.
    pub end: Option<End>,
    /// Why there's no yes, if there isn't. The button then stays where it is and is gray.
    pub no_yes: Option<NoYes>,
    /// Somebody can say yes to it, from [`yes_ready_at`](Self::yes_ready_at) on.
    pub can_say_yes: bool,
    /// "Scroll to the end to see what you allow." Nothing speaks against a yes but that: the last one of the [`rows`](Self::rows) wasn't on
    /// the screen yet. The sentence stands above the button of the yes, on the page or on the sheet, wherever the rows are.
    pub waits_for_the_end: bool,
    /// On the steady clock: before this moment a yes does nothing. It's never before [`ready_at`](Self::ready_at), and later when what the
    /// ticks allow has only just appeared.
    pub yes_ready_at: Millis,
    /// On the steady clock: before this moment nothing that names the [`version`](Self::version) does anything, because it has only
    /// just appeared under the finger. So no button may look ready before.
    pub ready_at: Millis,
    /// A page of its own over the review: a program or a comparison.
    pub text: Option<TextPage>,
    /// The button that asks once more is there. What it does depends on the state, see
    /// [`Event::CheckAgain`](crate::Event::CheckAgain).
    pub can_check_again: bool,
    /// What just happened.
    pub line: Option<Line>,
}

/// Names one state of what can be read and tapped on a page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version(pub u64);

/// Names one state of what is chosen on a page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChoicesVersion(pub u64);

/// A computer on the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// Its id.
    pub id: String,
    /// What the person calls it. Empty if that isn't known.
    pub name: String,
    /// Another paired computer has the same name. Then something of the id has to stand beside it.
    pub shares_its_name: bool,
}

/// How the sheet stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// "Checking this package and what it needs…" Nothing is installed by that.
    Checking,
    /// The review is there.
    Reviewing,
    /// Android asks the person who they are, because their yes signs what the ticks allow. Nothing has been written or sent. The review
    /// stays on the page, and nothing on it can be tapped but closing.
    Signing,
    /// There's no review.
    Failed(Failure),
    /// "Saving your choice for your computers…" The sheet can be closed, and it goes on.
    Saving,
    /// "No reply yet."
    NoReply {
        /// The computer is being asked right now.
        is_asking: bool,
    },
    /// The computer has never heard of the request, so nothing was installed. [`Event::CheckAgain`](crate::Event::CheckAgain) brings
    /// the same review back, and a new yes sends the same request.
    NeverArrived,
    /// A computer has said that it's done. **Nothing else on any page says "installed".**
    Saved(Saved),
    /// "Nothing has been installed."
    Refused(Refusal),
    /// Nothing has been installed, because the request surely never left the phone.
    NotSent(NotSent),
}

/// Why a request never left the phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotSent {
    /// The phone's storage couldn't write it down.
    NotStored,
    /// The computer wasn't there in time.
    NoWay,
    /// The review had run out by then.
    Expired,
}

/// Why there's no review.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The computer didn't answer. It's asked again when it's there again.
    NoAnswer,
    /// The answer isn't a review that this version can read. "Update Alfonso to install this here."
    NotReadable,
    /// The computer has sent a review that is over already.
    OldReview,
    /// A program or a comparison doesn't fit to the review, so nothing of it can be trusted.
    FileMismatch {
        /// The package.
        package: String,
    },
    /// The computer has refused.
    Refused(Refusal),
}

/// What was installed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saved {
    /// The version that is selected now.
    pub version: String,
    /// Every paired computer, with what it has said since then.
    pub computers: Vec<(Computer, Here)>,
}

/// What is different in a new review.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Changes {
    /// The review that was on the page before.
    pub before: Arc<Review>,
    /// Each package with what is different about it. The values stand in the two reviews.
    pub packages: Vec<Difference>,
}

/// How many permissions the ticks lead to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Permissions {
    /// So many. Often it's one for each ticked Fonso, but one can be for several.
    pub ticked: usize,
    /// One yes signs at most so many. With more there's none: [`NoYes::CannotSign`].
    pub most: usize,
    /// So many bytes they take when they're signed. `None` until the computer has said what they are.
    pub size: Option<usize>,
    /// So many bytes there's room for now. It's less while other installations with permissions aren't over. With more there's no yes:
    /// [`NoYes::TooLarge`].
    pub room: usize,
}

/// One list of things to choose from, as it stands on the page. Its texts are in [`Review::choices`] at the same place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choosing {
    /// The key of the list.
    pub list: String,
    /// The ids of what is chosen, in the order of the list.
    pub chosen: Vec<String>,
    /// Those among them that count only on the [computer](Page::computer) of this page, "Only on studio". All others of a list for Fonsos
    /// count on the computers that stand in [`Page::ticks_allow`]. Always empty for a list of something else.
    pub only_here: Vec<String>,
}

/// An automation whose added access the person can allow for this review alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessBox {
    /// The flow's package.
    pub package: String,
    /// The flow's title.
    pub title: Prose,
    /// What the flow can do after the update that it couldn't before.
    pub more: Vec<More>,
    /// Whether the person has allowed the new access in this review.
    pub ticked: bool,
}

/// When a review runs out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// At this moment on the steady clock.
    At {
        /// The moment.
        at: Millis,
    },
    /// A clock is wrong, so no time is shown. The computer knows it.
    NotKnown,
}

/// Why nobody can say yes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoYes {
    /// The computer's name isn't known.
    NoComputerName,
    /// The review is about something else than what was tapped.
    NotWhatWasAsked,
    /// It belongs to a proposal. Only the page of that can answer it.
    ForAProposal,
    /// There is something in the review that this version doesn't know. "Update Alfonso to install this here."
    UpdateTheApp {
        /// At so many places, see [`Review::flaws`].
        places: usize,
    },
    /// Parts of the review can't be read, or say different things.
    NotClear {
        /// At so many places, see [`Review::flaws`].
        places: usize,
    },
    /// Something that gives access or names something holds characters that nobody can see.
    Hidden {
        /// At so many places, see [`Review::flaws`].
        places: usize,
    },
    /// So many packages couldn't be checked, see [`Review::not_checked`].
    Incomplete {
        /// How many.
        packages: usize,
    },
    /// A flow would be updated, and that can't be approved on a phone. "Review this update in Alfonso on the computer."
    FlowUpdate {
        /// The flow's package.
        package: String,
        /// Why.
        why: FlowUpdateWhy,
    },
    /// At least one box in [`Page::access`] isn't ticked. The boxes explain why the button is pale.
    AllowMoreAccess,
    /// The review has run out, or what the ticks allow can't be given any more.
    Expired,
    /// What the ticks allow is being read, or will be in a moment. [`Page::ticks_allow`] says it, so the button needs no reason.
    ReadingTicks,
    /// "Couldn't read what this allows. Try again." The latter is [`Event::ReadTicksAgain`](crate::Event::ReadTicksAgain).
    TicksNotRead,
    /// What the ticks allow can't be signed, or not here. Without these ticks the same package can be installed. The sentences are those
    /// of an approval card. [`Pale::NotReadYet`] never stands here.
    CannotSign(Pale),
    /// What the ticks allow takes more room than there is, see [`Page::permissions`]. With fewer ticks it works.
    TooLarge,
    /// Too few or too many things are chosen.
    Choose {
        /// The key of the list.
        list: String,
        /// At least so many.
        least: u64,
        /// At most so many.
        most: u64,
        /// So many are.
        chosen: u64,
    },
}

/// Why the update of a flow can't be approved on a phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FlowUpdateWhy {
    /// The computer couldn't compare what the two versions may do.
    NotCompared,
    /// What the flow has saved would be erased.
    ErasesValues,
}

/// A page of its own over the review.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextPage {
    /// Its number. The text itself has come with [`Action::ShowText`](crate::Action::ShowText).
    pub id: TextId,
    /// What it is.
    pub of: TextOf,
    /// How it stands.
    pub state: TextState,
}

/// What a text is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextOf {
    /// The program of this package's flow.
    Source {
        /// Its name.
        package: String,
    },
    /// The files of this package, before and after.
    Files {
        /// Its name.
        package: String,
    },
}

/// How a text stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextState {
    /// It's on its way.
    Loading {
        /// So many bytes are here.
        here: u64,
        /// Of so many. Zero if that isn't known.
        of: u64,
    },
    /// It's there, whole and checked.
    Ready,
    /// It didn't come. "Try again" reads only this one.
    Failed,
}

/// What just happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// The review changed before the yes counted. Nothing has been installed.
    ReviewChanged,
    /// The yes surely never left the phone, so nothing has been installed. It can be given again.
    NotSent(NotSent),
    /// The computer didn't answer.
    NoAnswer,
    /// "This has changed meanwhile." The computer has other permissions behind the ticks than those that were signed. Nothing has been
    /// installed. They are read again, and only a new yes with a new check goes.
    PermissionsChanged,
    /// The person has cancelled the check. Nothing has been installed.
    NothingApproved,
    /// The check can't be done on this phone. Nothing has been installed.
    NoCheck(NoCheck),
    /// Something about the signature, with the sentences of an approval card. Nothing has been installed.
    Signed(SignedLine),
}
