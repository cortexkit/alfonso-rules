//! What the pages say, in the six languages of the apps.
//!
//! Each function gives a finished [`Sentence`], and the app draws its pieces. Names, versions and times are pieces of their own. What a
//! computer says itself is never in one of these sentences: it's a [`Served`], and an app draws it apart.

use sentences::{Filling, Language, Of, Sentence};

use crate::{
    Because, Below, Brief, Cell, ComputerName, Group, Line, Next, Notes, Offer, OnComputer, Opens,
    PartRow, Phase, Progress, Refusal, RunLine, RunState, Served, Shows, Stand, Tick, TroubledPart,
    Update, Which, Why,
};

mod generated {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

use generated::computers as w;

fn alone(language: Language, value: &Filling) -> Sentence {
    Sentence {
        language,
        pieces: value.pieces().to_vec(),
    }
}

/// A computer inside a sentence. For one without a name each sentence has a form of its own, and the empty words never stand anywhere.
fn computer_in(id: &str, name: &str) -> Filling {
    Filling::name(name, Of::Computer, Some(id)).unwrap_or_else(|| Filling::unnamed("", ""))
}

fn version(text: &str) -> Filling {
    Filling::name(text, Of::Address, None).unwrap_or_else(|| Filling::unnamed("…", "…"))
}

/// Below the name of a Fonso that rests on a computer, in a list.
#[must_use]
pub fn rests_on(language: Language, computer: &ComputerName) -> Sentence {
    w::rests_on(language, computer_in(&computer.id, &computer.name))
}

/// In the empty chat of a Fonso that rests: why, and below it how it can work again. `reason` is the word that the computer sent for it. For one
/// that this version doesn't know, the sentence gives no reason, and there is no second one.
#[must_use]
pub fn rests_because(
    language: Language,
    computer: &ComputerName,
    reason: &str,
) -> (Sentence, Option<Sentence>) {
    let on = computer_in(&computer.id, &computer.name);
    if reason == "removed_from_account" {
        (
            w::rests_removed(language, on),
            Some(w::rests_open_there(language)),
        )
    } else {
        (w::rests_for_now(language, on), None)
    }
}

/// The Fonsos that rest on the computer on which the app runs, because it was removed from the person's account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RestingHere {
    /// One, with its id and the name that the person gave it. The name can be empty.
    One {
        /// Its id.
        id: String,
        /// Its name.
        name: String,
    },
    /// This many, two or more.
    Several(u64),
}

/// The card on the page "Computers" of a computer that was removed from the account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestCard {
    /// Its heading.
    pub title: Sentence,
    /// What that means for the Fonsos, and the good way on.
    pub text: Sentence,
    /// The button for the good way.
    pub add: Sentence,
    /// The button that lets them work here without it.
    pub let_work: Sentence,
    /// What stands below the two buttons.
    pub only_if: Sentence,
}

/// The card on the computer itself.
#[must_use]
pub fn rest_card(language: Language, who: &RestingHere) -> RestCard {
    let (text, let_work, only_if) = match who {
        RestingHere::One { id, name } => (
            w::rest_here_one(language, fonso_in(id, name)),
            w::let_one_work(language),
            w::only_if_one(language),
        ),
        RestingHere::Several(count) => (
            w::rest_here_several(language, Filling::count(*count)),
            w::let_several_work(language),
            w::only_if_several(language),
        ),
    };
    RestCard {
        title: w::removed_here(language),
        text,
        add: w::add_again(language),
        let_work,
        only_if,
    }
}

/// In the list of Fonsos on that computer, and what the mouse shows over it.
#[must_use]
pub fn rests_here(language: Language) -> (Sentence, Sentence) {
    (w::rests_here(language), w::rests_here_because(language))
}

/// Above the field for a message, in the chat of a Fonso that rests on this computer, and the button to the page "Computers".
#[must_use]
pub fn rests_here_in_chat(language: Language, id: &str, name: &str) -> (Sentence, Sentence) {
    (
        w::rests_here_in_chat(language, fonso_in(id, name)),
        w::open_computers(language),
    )
}

/// Below a message that waits for such a Fonso.
#[must_use]
pub fn waits_while_resting(language: Language, id: &str, name: &str) -> Sentence {
    w::waits_while_resting(language, fonso_in(id, name))
}

fn fonso_in(id: &str, name: &str) -> Filling {
    Filling::name(name, Of::Fonso, Some(id)).unwrap_or_else(|| Filling::unnamed("", ""))
}

/// A computer's name by itself, or the words for one without a name.
#[must_use]
pub fn computer(language: Language, id: &str, name: &str) -> Sentence {
    Filling::name(name, Of::Computer, Some(id)).map_or_else(
        || w::unnamed_computer(language),
        |name| alone(language, &name),
    )
}

/// Below a computer's name. `None` if there's nothing to say: then only the version stands there.
#[must_use]
pub fn line(language: Language, line: &Line) -> Option<Sentence> {
    Some(match *line {
        Line::Healthy => w::healthy(language),
        Line::NeedAttention(count) => w::need_attention(language, count.into()),
        Line::Off { since_ms: Some(at) } => w::off_as_of(language, Filling::time(at)),
        Line::Off { since_ms: None } => w::off(language),
        Line::TooOld => w::too_old(language),
        Line::Refused => w::refused(language),
        Line::Unclear | Line::Unread => return None,
    })
}

/// What stands in a cell. `None` if it stays empty.
#[must_use]
pub fn cell(language: Language, cell: &Cell) -> Option<Sentence> {
    Some(match &cell.shows {
        Shows::Version(text) => alone(language, &version(text)),
        Shows::With(parts) => {
            let parts = parts.iter().map(String::as_str);
            match Filling::names(language, parts, Of::Module) {
                Some(parts) => w::with(language, parts),
                None => w::version_unknown(language),
            }
        }
        Shows::Missing => w::missing(language),
        Shows::Unknown => w::version_unknown(language),
        Shows::Nothing => return None,
    })
}

/// At the end of a computer's row in a phone's list, where there's little room.
#[must_use]
pub fn brief(language: Language, brief: &Brief) -> Sentence {
    match *brief {
        Brief::NeedAttention(count) => w::need_attention(language, count.into()),
        Brief::Updates(count) => w::updates(language, count.into()),
    }
}

/// Below the version in the row that opens a computer's parts.
#[must_use]
pub fn below(language: Language, below: &Below) -> Sentence {
    match below {
        Below::NeedAttention(count) => w::parts_need_attention(language, (*count).into()),
        Below::Older {
            count,
            than_on: Some(ComputerName { id, name }),
        } => w::older_than_on(language, computer_in(id, name), (*count).into()),
        Below::Older {
            count,
            than_on: None,
        } => w::older_than_on_others(language, (*count).into()),
    }
}

/// The version in a computer's list of parts, with the newest one if this one is older.
#[must_use]
pub fn part_version(language: Language, row: &PartRow) -> Option<Sentence> {
    match (&row.cell.shows, &row.newest) {
        (Shows::Version(text), Some(newest)) => Some(w::version_and_newest(
            language,
            version(newest),
            version(text),
        )),
        _ => cell(language, &row.cell),
    }
}

/// Small, below a part that is older here: which computer has the newest version. `None` if it isn't older.
#[must_use]
pub fn newest_on(language: Language, row: &PartRow) -> Option<Sentence> {
    let ComputerName { id, name } = row.newest_on.as_ref()?;
    let newest = version(row.newest.as_ref()?);
    Some(w::others_first(language, computer_in(id, name), newest))
}

/// What is wrong with a part, or how it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Says {
    /// The app's own sentence, in the person's language.
    Ours(Sentence),
    /// The computer's own sentence, in English. An app draws it as somebody else's words.
    Served(Served),
}

/// What is wrong with a part, for a cell of the table, and for a row on a phone with [`PartRow::cell`]: the first cause for which there's a
/// sentence, otherwise what the computer says itself. `None` if it says nothing, or if it's off.
///
/// A part that's well can have something to say, too. Whether it needs attention is in [`Cell::attention`] and never in this.
#[must_use]
pub fn says(language: Language, cell: &Cell) -> Option<Says> {
    let ours = cell.causes.sentence(language).map(Says::Ours);
    ours.or_else(|| cell.says.clone().map(Says::Served))
}

/// Below a part with [`Cell::not_running`], above what [`says`] gives.
#[must_use]
pub fn not_running(language: Language) -> Sentence {
    w::not_running(language)
}

/// From which version to which an update goes.
#[must_use]
pub fn versions(language: Language, update: &Update) -> Sentence {
    match &update.from {
        Some(from) => w::from_to(language, version(from), version(&update.to)),
        None => w::only_to(language, version(&update.to)),
    }
}

/// Which version each of the other computers has. `None` if all have the same.
#[must_use]
pub fn others(language: Language, others: &[OnComputer]) -> Option<Sentence> {
    let mut sentence: Option<Sentence> = None;
    for OnComputer {
        id,
        name,
        version: text,
    } in others
    {
        let (computer, version) = (computer_in(id, name), version(text));
        sentence = Some(match sentence {
            None => w::others_first(language, computer, version),
            Some(before) => w::others_next(language, Filling::words(before), computer, version),
        });
    }
    sentence.map(|all| w::others_end(language, Filling::words(all)))
}

/// Small, in a row with [`Update::notes_in`] or [`Notes::notes_in`]: where its notes stand. That row can be opened from here.
#[must_use]
pub fn notes_in(language: Language, which: &Which) -> Sentence {
    let name = part_name(which);
    let part = Filling::name(&name, Of::Module, None);
    w::comes_with(language, part.unwrap_or_else(|| Filling::unnamed("…", "…")))
}

/// As the last row below the notes, if older versions have some that aren't there. `None` if none are missing, and if there are no notes at all.
#[must_use]
pub fn older_notes(language: Language, notes: &Notes) -> Option<Sentence> {
    (notes.earlier_missing() && !notes.versions().is_empty())
        .then(|| w::older_notes_missing(language))
}

/// A computer's line on the page with the updates. `id` and `name` are those of the computer.
///
/// For [`Why::Other`] the computer's own words can stand below it.
#[must_use]
pub fn offer(language: Language, offer: &Offer, id: &str, name: &str) -> Sentence {
    match offer {
        Offer::Running(progress) => running(language, *progress),
        Offer::Off {
            updates: Some(count @ 1..),
        } => w::off_updates(language, (*count).into()),
        Offer::Off { .. } => w::off(language),
        Offer::TooOld => w::too_old(language),
        Offer::Refused => w::refused(language),
        Offer::SwitchedOff => w::switched_off(language, computer_in(id, name)),
        Offer::DoesntCount => w::doesnt_count(language, computer_in(id, name)),
        Offer::Not(why) => not_now(language, why),
        Offer::UpToDate => w::up_to_date(language),
        Offer::Updates { count, .. } => w::updates(language, (*count).into()),
        Offer::Unknown => w::updates_unknown(language),
    }
}

fn not_now(language: Language, why: &Why) -> Sentence {
    match why {
        Why::AsksThere => w::asks_there(language),
        Why::NoRoom => w::no_room(language),
        Why::Unfinished => w::unfinished(language),
        Why::NotChecked => w::not_checked(language),
        Why::ClocksDiffer => w::clocks_differ(language),
        Why::StartThere => w::start_there(language),
        Why::Other(_) => w::not_from_here(language),
    }
}

fn running(language: Language, progress: Progress) -> Sentence {
    match (progress.phase, progress.percent) {
        (Phase::Download, Some(percent)) => {
            w::downloading(language, Filling::count(percent.into()))
        }
        (Phase::Download, None) => w::downloading_some(language),
        (Phase::Backup, _) => w::backing_up(language),
        (Phase::Install, _) => w::installing(language),
        (Phase::Restart, _) => w::restarting(language),
        (Phase::Check, _) => w::checking(language),
        (Phase::Other, _) => w::updating(language),
    }
}

/// The headings of these pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heading {
    /// The page with the updates, and the row that leads to it.
    Updates,
    /// Above the computers.
    YourComputers,
    /// Above what the updates bring.
    WhatsNew,
    /// Above the parts that are older than on another computer.
    Older,
    /// Above the rest of the parts.
    OtherParts,
    /// Above the parts that need attention.
    NeedsAttention,
}

impl From<Group> for Heading {
    fn from(group: Group) -> Self {
        match group {
            Group::NeedsAttention => Self::NeedsAttention,
            Group::Older => Self::Older,
            Group::Other => Self::OtherParts,
        }
    }
}

/// What a part is called, for a place where no computer has said anything about it yet. It's the same in every language. Otherwise a row has its
/// name.
#[must_use]
pub fn part_name(which: &Which) -> String {
    crate::rules::name(&[], which)
}

/// A heading.
#[must_use]
pub fn heading(language: Language, heading: Heading) -> Sentence {
    match heading {
        Heading::Updates => w::updates_heading(language),
        Heading::YourComputers => w::your_computers(language),
        Heading::WhatsNew => w::whats_new(language),
        Heading::Older => w::older_heading(language),
        Heading::OtherParts => w::other_parts(language),
        Heading::NeedsAttention => w::needs_attention_heading(language),
    }
}

/// How many names a sentence has at most. More than that, and it says how many they are.
const NAMES: usize = 3;

/// The names of these computers as a list, if there are few enough and each has one.
fn listed(language: Language, computers: &[ComputerName]) -> Option<Filling> {
    if computers.len() > NAMES {
        return None;
    }
    let names: Option<Vec<Filling>> = computers
        .iter()
        .map(|one| Filling::name(&one.name, Of::Computer, Some(&one.id)))
        .collect();
    Filling::named_list(language, names?, 0)
}

fn many<T>(things: &[T]) -> u64 {
    crate::rules::number(things.len()).into()
}

/// In the row that leads to the updates: for which computers there are some. `None` if there are none.
#[must_use]
pub fn for_computers(language: Language, computers: &[ComputerName]) -> Option<Sentence> {
    if computers.is_empty() {
        return None;
    }
    Some(match listed(language, computers) {
        Some(names) => w::for_computers(language, names),
        None => w::for_count(language, many(computers)),
    })
}

/// Below the name CortexKit, on the page with a computer's parts.
#[must_use]
pub fn on_computer(language: Language, id: &str, name: &str) -> Sentence {
    w::on_computer(language, computer_in(id, name))
}

/// The button that opens the window in which several computers are updated.
#[must_use]
pub fn update_all(language: Language) -> Sentence {
    w::update_all(language)
}

/// The same for the button of [`opens`](crate::opens).
#[must_use]
pub fn open(language: Language, opens: &Opens) -> Sentence {
    match opens {
        Opens::All => update_all(language),
        Opens::One(ComputerName { id, name }) => w::open_one(language, computer_in(id, name)),
    }
}

/// The title of the window that this button opens.
#[must_use]
pub fn open_title(language: Language, opens: &Opens) -> Sentence {
    match opens {
        Opens::All => update_all_title(language),
        Opens::One(ComputerName { id, name }) => w::open_one_title(language, computer_in(id, name)),
    }
}

/// The title of that window.
#[must_use]
pub fn update_all_title(language: Language) -> Sentence {
    w::update_all_title(language)
}

/// Below the title: what happens then. `ticked` are the computers that are ticked now. `here` is the one that the app runs on, if it's ticked;
/// on a phone there's none.
#[must_use]
pub fn what_happens(
    language: Language,
    ticked: &[ComputerName],
    here: Option<&ComputerName>,
) -> Sentence {
    match here {
        _ if ticked.is_empty() => w::what_happens(language),
        _ if let [one] = ticked => {
            w::what_happens_on_one(language, computer_in(&one.id, &one.name))
        }
        Some(ComputerName { id, name }) => {
            w::what_happens_here_last(language, computer_in(id, name))
        }
        None => w::what_happens_in_turn(language),
    }
}

/// The button that begins the updates of the computers that are ticked. `None` if none is.
#[must_use]
pub fn update_ticked(language: Language, ticked: &[ComputerName]) -> Option<Sentence> {
    match ticked {
        [] => None,
        [one] => Some(update_one(language, one)),
        several => Some(w::update_some(language, many(several))),
    }
}

/// The button that updates this one, also below [`go_on`].
#[must_use]
pub fn update_one(language: Language, computer: &ComputerName) -> Sentence {
    w::update_one(language, computer_in(&computer.id, &computer.name))
}

/// Beside a computer in the window "Update all computers?": how many updates it has, or why it can't be ticked. For [`Why::Other`] the
/// computer's own words can stand below it.
#[must_use]
pub fn tick(language: Language, tick: &Tick) -> Sentence {
    match &tick.offer {
        Offer::Off { .. } => w::off_now(language),
        Offer::Updates { .. } if tick.plan_digest.is_none() => w::not_from_here(language),
        one => offer(language, one, &tick.id, &tick.name),
    }
}

/// Below the line of [`tick`], for a computer where somebody has to allow this device, too. `None` for all others.
#[must_use]
pub fn asks_first(language: Language, tick: &Tick) -> Option<Sentence> {
    tick.asks_first.then(|| w::asks_first(language))
}

/// The title of the window while the computers are updated.
#[must_use]
pub fn updating(language: Language) -> Sentence {
    w::updating_computers(language)
}

/// What the app runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    /// On a computer Alfonso goes on when its window is closed, and starts one computer after the other.
    Computer,
    /// On a phone nothing starts the next computer while the app is closed.
    Phone,
}

/// Below that title: what happens if the person closes it.
#[must_use]
pub fn may_close(language: Language, device: Device) -> Sentence {
    match device {
        Device::Computer => w::may_close_window(language),
        Device::Phone => w::may_close_app(language),
    }
}

/// The button of [`Stop::Possible`](crate::Stop::Possible).
#[must_use]
pub fn stop_after(language: Language, computer: &ComputerName) -> Sentence {
    w::stop_after(language, computer_in(&computer.id, &computer.name))
}

/// Below that title after the button was pressed, for [`Stop::After`](crate::Stop::After): this one is finished first, and `others` stay as they are.
#[must_use]
pub fn stops_after(language: Language, computer: &ComputerName, others: u32) -> Sentence {
    w::stops_after(
        language,
        computer_in(&computer.id, &computer.name),
        u64::from(others),
    )
}

/// How far a computer is. What it says about a failure itself can stand below.
#[must_use]
pub fn run_line(language: Language, line: &RunLine) -> Sentence {
    match &line.state {
        RunState::Waits(other) => w::waits_for(language, computer_in(&other.id, &other.name)),
        RunState::Starts => w::starting(language),
        RunState::Working(progress) => running(language, *progress),
        RunState::Restarting => w::restarting(language),
        RunState::Away { since_ms } => {
            let computer = computer_in(&line.id, &line.name);
            match since_ms {
                Some(at) => w::away_since(language, Filling::time(*at), computer),
                None => w::away(language, computer),
            }
        }
        RunState::Updated => w::updated(language),
        RunState::Trouble { parts } => match Troubled::of(language, parts) {
            None => w::updated(language),
            Some(Troubled {
                parts,
                count,
                not_running: true,
            }) => w::updated_not_running(language, count, parts),
            Some(Troubled { parts, count, .. }) => {
                w::updated_need_attention(language, count, parts)
            }
        },
        RunState::NothingChanged { .. } => w::nothing_changed(language),
        RunState::NotFinished {
            once_more: true, ..
        } => w::not_finished_yet(language),
        RunState::NotFinished { .. } => w::not_finished(language),
        RunState::AllowThere => w::allow_there(language, computer_in(&line.id, &line.name)),
        RunState::OffNow => w::off_now(language),
        RunState::Busy => w::busy(language),
        RunState::DoesntStart => w::doesnt_start(language, computer_in(&line.id, &line.name)),
        RunState::NotStarted => w::not_started(language),
    }
}

/// The parts that aren't well, for a sentence.
struct Troubled {
    parts: Filling,
    count: u64,
    /// Whether none of them runs. Otherwise the sentence says what is true for all of them.
    not_running: bool,
}

impl Troubled {
    fn of(language: Language, parts: &[TroubledPart]) -> Option<Self> {
        let names = parts.iter().map(|part| part.name.as_str());
        Some(Self {
            parts: Filling::names(language, names, Of::Module)?,
            count: many(parts),
            not_running: parts.iter().all(|part| part.not_running),
        })
    }
}

/// The question for [`Next::AskToGoOn`]. `None` for everything else. Its button is [`update_one`] with the computer `then`.
#[must_use]
pub fn go_on(language: Language, stand: &Stand) -> Option<Sentence> {
    let Next::AskToGoOn { about, then } = &stand.next else {
        return None;
    };
    let line = |id: &String| stand.lines.iter().find(|line| line.id == *id);
    let (about, then) = (line(about)?, line(then)?);
    let computer = || computer_in(&about.id, &about.name);
    let before = match &about.state {
        RunState::Trouble { parts } => match Troubled::of(language, parts)? {
            Troubled {
                parts,
                count,
                not_running: true,
            } => w::but_not_running(language, computer(), count, parts),
            Troubled { parts, count, .. } => {
                w::but_need_attention(language, computer(), count, parts)
            }
        },
        RunState::NotFinished { .. } => w::didnt_finish(language, computer()),
        RunState::DoesntStart => w::doesnt_start(language, computer()),
        _ => w::away(language, computer()),
    };
    Some(w::all_the_same(
        language,
        Filling::words(before),
        computer_in(&then.id, &then.name),
    ))
}

/// For [`Next::AskAgain`]: what has to be confirmed once more, and why. `None` for everything else.
#[must_use]
pub fn ask_again(language: Language, stand: &Stand) -> Option<Sentence> {
    let Next::AskAgain { ids, because } = &stand.next else {
        return None;
    };
    let computers: Vec<ComputerName> = stand
        .lines
        .iter()
        .filter(|line| ids.contains(&line.id))
        .map(|line| ComputerName {
            id: line.id.clone(),
            name: line.name.clone(),
        })
        .collect();
    let count = many(&computers);
    Some(match (because, listed(language, &computers)) {
        (Because::TooLate, Some(names)) => w::again_too_late(language, names),
        (Because::TooLate, None) => w::again_too_late_count(language, count),
        (Because::PlanChanged, Some(names)) => w::again_changed(language, names),
        (Because::PlanChanged, None) => w::again_changed_count(language, count),
        (Because::Other, Some(names)) => w::again(language, names),
        (Because::Other, None) => w::again_count(language, count),
    })
}

/// Why a computer has refused a yes or a start. `id` and `name` are those of the computer.
#[must_use]
pub fn refused(language: Language, refusal: &Refusal, id: &str, name: &str) -> Sentence {
    let computer = || computer_in(id, name);
    match refusal {
        Refusal::PlanChanged => w::refused_changed(language, computer()),
        Refusal::TooLate => w::refused_too_late(language),
        Refusal::ClocksDiffer => w::refused_clocks(language, computer()),
        Refusal::NotKept => w::refused_not_kept(language, computer()),
        Refusal::UpdateRunning => w::busy(language),
        Refusal::DoesntCount => w::doesnt_count(language, computer()),
        Refusal::AllowThere => w::allow_there(language, computer()),
        Refusal::NotValid => w::refused_not_valid(language, computer()),
        Refusal::NothingToUpdate => w::up_to_date(language),
        Refusal::Not(why) => not_now(language, why),
    }
}
