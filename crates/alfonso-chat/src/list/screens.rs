//! What all screens of an app draw of its chats.
//!
//! [`Chats`] says which chats are held, and [`Shown`] what one part of a chat
//! shows. [`Screens`] stands between them and an app's windows: it knows which
//! screen draws what, makes that once for all screens that draw the same, and
//! says after each pass which of them changed. A screen is a pane, a dialog, or
//! anything else that shows a chat.
//!
//! # The rules
//!
//! 1. **Screens with the same chat, view and part share one [`Drawn`].** It
//!    paces thinking when one of them draws thinking in full.
//! 2. **[`Now`] is one for each chat, and is taken before its rows,** in the same
//!    pass. So the line at the chat's end and the rows come from one state.
//! 3. **A chat nothing was said of costs a pass next to nothing:** what the app
//!    knows beside it ([`Beside`]) is compared with what it was, and nothing of
//!    the list is looked at. A chat that no screen shows costs nothing. What came
//!    for it in the meantime is taken in when a screen shows it again.
//!
//!    **More words cost the same in every chat.** While nothing else happened in
//!    it and on its screens, a pass looks at the texts that got them and at
//!    nothing else ([`Saw`]).
//! 4. **Who comes back finds everything as it was,** and what came since, all
//!    there at once. What nobody draws stays for a while
//!    ([`Screens::forget_unseen`]) unless [`Chats`] forgets the chat: the end of
//!    each view, and the two parts around an entry that were left last.
//! 5. **A screen's rows don't go because the chat's parts are others now.** When
//!    the part around an entry has grown together with the chat's end, its
//!    screens stand in the end's part. When something between the end and what a
//!    screen has in sight was let go, that screen stands in a part around the
//!    first entry in sight that is still held. Either happens in the pass that
//!    takes the change in, and the rows in sight keep their keys and their order.
//!    Where one [`Drawn`] can go along with all its screens, it does, and nothing
//!    is made again.
//!    [`Passed::moved`] names these screens. One that stands at the chat's end
//!    ([`Sees::at_end`]) stays there, whatever it has in sight, and goes along
//!    with what comes.
//! 6. **A change's number never goes back,** and no two [`Drawn`] have the same. The
//!    last 32 are kept.
//! 7. **A chat can be read by more than one** ([`Reading`]): a Fonso's own pane
//!    stands beside the transcript of a run that wrote in the very same chat. Each
//!    names its speakers in its own way, so each has its own rows and its own
//!    [`Beside`]. They share what is held.
//! 8. **What a row covers** is what [`steps::View::span`] says. [`Drawn::sees`]
//!    makes [`Sees`] from it, for [`Chats`] and for rule 5.
//!
//! [`Saw`]: super::grown::Saw
//! [`Shown`]: super::shown::Shown
//! [`steps::View::span`]: crate::rows::steps::View::span

mod drawn;
mod places;

#[cfg(test)]
#[path = "../../tests/unit/list/screens/tests/mod.rs"]
mod tests;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub use self::drawn::Drawn;
use self::places::Lists;
use super::chats::{Chats, Step};
use super::follow::{Screen, Sees};
use super::grown::Saw;
use super::making::{About, same};
use super::now::Now;
use super::shared::{Entry, Held, View};
use super::shown::{Edge, Look, Place, Unsent};
use super::thing::{Outside, Setting};
use crate::rows::items::Item;
use crate::rows::steps::{self, Thing};
use crate::transcript::Key;

/// How many parts around an entry stay for each chat after their last screen
/// left.
const AWAY: usize = 2;

/// How long anything stays that was drawn of a chat no screen shows.
const UNSEEN: Duration = Duration::from_secs(5 * 60);

/// Which part of a chat a screen stands in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    End,
    /// What lies around this entry, by its name. If that reaches the chat's end,
    /// or if the entry isn't held, it is the end's part.
    Around(String),
}

/// A chat as somebody reads it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Reading {
    pub chat: Key,
    /// Who reads it, by any name the app gives. `None` for the chat's own panes,
    /// which are the only ones that have the person's unsent messages.
    pub by: Option<Arc<str>>,
}

impl Reading {
    /// The chat as its own panes read it.
    pub fn own(chat: &Key) -> Self {
        Self {
            chat: chat.clone(),
            by: None,
        }
    }
}

/// What one screen draws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draws {
    pub of: Reading,
    /// The Simple view for a screen that shows the conversation alone.
    pub view: View,
    /// It draws thinking in full.
    pub thinking: bool,
    pub part: Part,
}

/// What the app knows of a chat beside its list, for one [`Reading`] of it. A pass
/// asks for all of it for each one on a screen, so the answers should be at hand.
pub trait Beside {
    fn setting(&self) -> &Setting;
    fn outside(&self) -> &dyn Outside;
    /// The person's messages that are only on this device.
    fn unsent(&self) -> &[Unsent];
    /// The line that says how the last turn ended, from [`Now::ending_run`]. A
    /// retry countdown isn't among its words: those would change every second.
    fn ending(&self, now: &Now) -> Option<Arc<Item>>;
}

/// What the app has another answer about than when a chat asked
/// ([`Outside`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    /// About each of these, by its name or id.
    Of(About, Vec<String>),
    /// Some answers of these kinds, and the app doesn't know which.
    Any(Vec<About>),
    /// The views with these pins arrived or changed.
    Views(Vec<String>),
}

/// What a pass came to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Passed {
    /// The screens whose rows, line at the end or [`Edge`](super::shown::Edge)s
    /// can be different now. Those in `moved` are among them.
    pub changed: Vec<Screen>,
    /// The screens that draw from another part of the chat now without having
    /// asked for it (rule 5). [`Screens::draws`] says which.
    pub moved: Vec<Screen>,
    /// When the next pass is due though nothing comes in. `None` when nothing
    /// waits on the clock.
    pub due: Option<Duration>,
}

/// What all screens of an app draw. See the module's rules.
#[derive(Default)]
pub struct Screens {
    screens: BTreeMap<Screen, Stands>,
    chats: HashMap<Reading, Chat>,
    /// The last number given to a [`Drawn`] or to a departure from one.
    number: u64,
    /// A screen came, went or turned to something else since the last pass.
    turned: bool,
    /// Every pass goes over the whole list, to compare that with what is done
    /// for words.
    #[cfg(test)]
    always_whole: bool,
}

/// One screen.
struct Stands {
    /// What it draws. After a pass, `part` is the one it really stands in.
    draws: Draws,
    /// The first and the last entry in sight, of a screen that these hold in
    /// place. `None` for one that stands at the chat's end.
    sees: Option<(String, String)>,
    /// `draws` is another than at the last pass, so `at` isn't right yet.
    turned: bool,
    /// It goes to another place, so what it had in sight doesn't count.
    goes: bool,
    at: Option<At>,
}

/// Names a [`Drawn`].
struct At {
    of: Reading,
    id: u64,
}

/// One reading of a chat that a screen shows or has shown, or is about to show.
#[derive(Default)]
struct Chat {
    now: Now,
    /// Rises with everything that is taken in.
    revision: u64,
    /// Something may have come in since the last pass.
    news: bool,
    /// When the last answer came, until it is taken in.
    heard_at: Option<i64>,
    told: Option<Told>,
    beside: Option<Kept>,
    drawn: Vec<Drawn>,
    /// Since when no screen shows it, as far as [`Screens::forget_unseen`] has
    /// seen.
    unseen: Option<Instant>,
    /// What the last pass over the whole list saw. `None` while the next one has
    /// to go over it again, whatever came.
    saw: Option<Saw>,
    /// The number of that pass ([`Screens::last_whole`]).
    whole: u64,
    /// How many passes compared it, and how many of those took something in.
    #[cfg(test)]
    looks: (usize, usize),
    /// How many passes looked at nothing but the texts that grew.
    #[cfg(test)]
    short: usize,
}

/// How far a chat's watch had come: how often it was opened, and up to which
/// number it has told everything.
#[derive(PartialEq, Eq)]
struct Told {
    openings: u32,
    as_of: Option<u64>,
}

impl Told {
    fn of(held: &Held) -> Self {
        Self {
            openings: held.openings(),
            // The Simple view reaches the chat's end whenever anything does.
            as_of: held.resume(View::Simple).map(|(_, as_of)| as_of),
        }
    }
}

/// What the app knew beside the chat at the last pass.
struct Kept {
    setting: Setting,
    unsent: Vec<Unsent>,
    ending: Option<Arc<Item>>,
}

impl Kept {
    fn is(&self, beside: &dyn Beside, ending: Option<&Arc<Item>>) -> bool {
        let is_same_line = match (&self.ending, ending) {
            (Some(held), Some(ending)) => same(held, ending),
            (held, ending) => held.is_none() && ending.is_none(),
        };
        is_same_line && self.unsent == beside.unsent() && self.setting.is_same(beside.setting())
    }
}

impl Screens {
    pub fn new() -> Self {
        Self::default()
    }

    /// `screen` draws this from the next pass on. Until then it draws from what
    /// it had.
    ///
    /// An app calls it when a screen opens, goes to another place or draws in
    /// another way, and not again and again: after [`Passed::moved`] it would
    /// send the screen back. To change only how it draws, begin with what
    /// [`Self::draws`] says.
    pub fn shows(&mut self, screen: Screen, draws: Draws) {
        let Some(held) = self.screens.get_mut(&screen) else {
            let new = Stands {
                draws,
                sees: None,
                turned: true,
                goes: true,
                at: None,
            };
            self.screens.insert(screen, new);
            self.turned = true;
            return;
        };
        if held.draws == draws {
            return;
        }
        if held.draws.of != draws.of || held.draws.part != draws.part {
            held.goes = true;
            held.sees = None;
        }
        held.draws = draws;
        held.turned = true;
        self.turned = true;
    }

    /// What `screen` has in sight, the same that [`Chats::show`] is told, before
    /// each pass ([`Drawn::sees`]). It counts for a screen that has drawn since it
    /// last went somewhere.
    pub fn sees(&mut self, screen: Screen, sees: &Sees) {
        let between = sees.between.as_ref().filter(|_| !sees.at_end);
        if let Some(held) = self.screens.get_mut(&screen)
            && !held.goes
            && held.sees.as_ref() != between
        {
            held.sees = between.cloned();
        }
    }

    pub fn leaves(&mut self, screen: Screen) {
        if self.screens.remove(&screen).is_some() {
            self.turned = true;
            self.let_go();
        }
    }

    /// What [`Chats`] said after an event: which chats have to be drawn again.
    /// `at` is when that event came, in Unix milliseconds by the app's clock.
    pub fn answered(&mut self, steps: &[Step], at: i64) {
        for step in steps.iter().filter(|step| step.output.draw) {
            // The first answer can come before a screen is said to show the chat.
            if self.readings(&step.chat).next().is_none() {
                self.chats.insert(Reading::own(&step.chat), Chat::default());
            }
            for (of, chat) in &mut self.chats {
                if of.chat == step.chat {
                    chat.news = true;
                    chat.heard_at = Some(at);
                }
            }
        }
    }

    /// The app has other answers for this reading of a chat, on a screen or not.
    /// One that wasn't shown yet needs none of them: it asks when it is.
    pub fn heard(&mut self, of: &Reading, news: &Heard) {
        let drawn = self.chats.get_mut(of).map(|chat| &mut chat.drawn);
        drawn
            .into_iter()
            .flatten()
            .for_each(|drawn| drawn.waits(news));
    }

    /// Takes in everything that came, for all screens. An app calls it once
    /// after that, and when [`Passed::due`] is over, but never from a draw.
    /// Supply both clocks on each pass: `now` is the monotonic instant for
    /// scheduling, and `beside` supplies current Unix milliseconds for the
    /// countdowns. A chat unknown to `beside` or `chats` stays as it is.
    pub fn pass<'a>(
        &mut self,
        chats: &Chats,
        beside: impl Fn(&Reading) -> Option<&'a dyn Beside>,
        now: Instant,
    ) -> Passed {
        let mut passed = Passed::default();
        let turned = std::mem::take(&mut self.turned);
        if turned {
            self.chats.retain(|of, _| chats.of(&of.chat).is_some());
        }
        let mut screens: Vec<(Screen, &mut Stands)> = self
            .screens
            .iter_mut()
            .map(|(at, one)| (*at, one))
            .collect();
        screens.sort_by(|(_, a), (_, b)| a.draws.of.cmp(&b.draws.of));
        for screens in screens.chunk_by_mut(|(_, a), (_, b)| a.draws.of == b.draws.of) {
            let Some((_, first)) = screens.first() else {
                continue;
            };
            let of = &first.draws.of;
            let (Some(follow), Some(beside)) = (chats.of(&of.chat), beside(of)) else {
                // It can't go on with what it drew of another chat.
                for (screen, one) in screens {
                    if one.at.take_if(|at| at.of != one.draws.of).is_some() {
                        passed.changed.push(*screen);
                    }
                }
                // The next pass tries again.
                self.turned |= turned;
                continue;
            };
            if !self.chats.contains_key(of) {
                // Whoever comes to a chat that is read already knows how it
                // stands, and when it said so: a wait counts from then.
                let new = Chat {
                    now: now_of(&self.chats, &of.chat).cloned().unwrap_or_default(),
                    ..Chat::default()
                };
                self.chats.insert(of.clone(), new);
            }
            let Some(chat) = self.chats.get_mut(of) else {
                continue;
            };
            #[cfg(test)]
            if self.always_whole {
                chat.saw = None;
            }
            chat.pass(
                follow.held(),
                beside,
                screens,
                now,
                &mut self.number,
                &mut passed,
            );
        }
        if turned || !passed.moved.is_empty() {
            self.let_go();
        }
        passed.changed.sort_unstable();
        passed.changed.dedup();
        passed.moved.sort_unstable();
        passed
    }

    /// What `screen` draws from. `None` before its first pass, and while the
    /// app or [`Chats`] doesn't know its chat.
    pub fn of(&self, screen: Screen) -> Option<&Drawn> {
        let at = self.screens.get(&screen)?.at.as_ref()?;
        let mut drawn = self.chats.get(&at.of)?.drawn.iter();
        drawn.find(|drawn| drawn.id == at.id)
    }

    /// What `screen` was last asked to draw, with the part it really stands in
    /// since the last pass.
    pub fn draws(&self, screen: Screen) -> Option<&Draws> {
        self.screens.get(&screen).map(|one| &one.draws)
    }

    /// How the chat stands, as of the last pass that had it on a screen.
    pub fn now(&self, chat: &Key) -> Option<&Now> {
        now_of(&self.chats, chat)
    }

    /// What shows of this reading on any screen, part by part, for whoever has to
    /// know what its rows name. The same thing can come more than once.
    pub fn things(&self, of: &Reading) -> impl Iterator<Item = &Thing> {
        let on_screen = self.on_screen(of);
        on_screen.flat_map(|drawn| drawn.shown().making().things())
    }

    /// The parts that the rows of this reading are made from, in the order of the
    /// chat for each screen.
    pub fn parts(&self, of: &Reading) -> impl Iterator<Item = &steps::Part> {
        let on_screen = self.on_screen(of);
        on_screen.flat_map(|drawn| drawn.shown().making().parts().iter())
    }

    /// Whether the part of the chat that a screen shows begins where the chat
    /// does, or where its older messages can't be read any more. None for a
    /// reading on no screen.
    pub fn edge_above(&self, of: &Reading) -> Option<Edge> {
        self.on_screen(of).next().map(|drawn| drawn.shown().above())
    }

    /// Whether some screen draws this chat, so that [`Self::now`] is how it
    /// stands and not how it once stood.
    pub fn is_on_screen(&self, chat: &Key) -> bool {
        self.readings(chat).any(Chat::is_on_screen)
    }

    /// The number of the last change of what [`Self::things`] gives, 0 for a
    /// reading on no screen. Another one never has the same.
    pub fn newest_number(&self, of: &Reading) -> u64 {
        self.on_screen(of).map(Drawn::number).max().unwrap_or(0)
    }

    /// The number of the last pass that went over this chat's whole list, 0
    /// before the first. While it stays the same, the list has got nothing but
    /// more words in texts that are being written, so whatever else was found in
    /// it still holds. Another reading never has the same.
    pub fn last_whole(&self, of: &Reading) -> u64 {
        self.chats.get(of).map_or(0, |chat| chat.whole)
    }

    fn on_screen(&self, of: &Reading) -> impl Iterator<Item = &Drawn> {
        self.chats.get(of).into_iter().flat_map(Chat::on_screen)
    }

    fn readings(&self, chat: &Key) -> impl Iterator<Item = &Chat> {
        readings(&self.chats, chat)
    }

    /// Whether a screen draws the person's message `id` of this chat as one that
    /// isn't in the list, so that it would go if it were no longer handed in.
    pub fn draws_unsent(&self, chat: &Key, id: &str) -> bool {
        let own = Reading::own(chat);
        let mut on_screen = self.on_screen(&own);
        on_screen.any(|drawn| drawn.shown().making().is_unsent(id))
    }

    /// Lets go of what was drawn of the chats that no screen has shown for five
    /// minutes, and gives those readings. [`Chats`] still holds their entries, and
    /// such a chat is drawn from them anew when a screen shows it. How it stands
    /// stays known, so that a wait isn't counted anew. An app calls it in each
    /// poll, and lets go of the rows that it keeps of these chats itself.
    pub fn forget_unseen(&mut self, now: Instant) -> Vec<Reading> {
        let screens = self.screens.values();
        let shown: HashSet<&Reading> = screens
            .flat_map(|one| {
                let at = one.at.as_ref().map(|at| &at.of);
                at.into_iter().chain([&one.draws.of])
            })
            .collect();
        let mut gone = Vec::new();
        for (key, chat) in &mut self.chats {
            if shown.contains(key) {
                chat.unseen = None;
                continue;
            }
            let since = *chat.unseen.get_or_insert(now);
            if !chat.drawn.is_empty() && now.saturating_duration_since(since) >= UNSEEN {
                chat.drawn = Vec::new();
                chat.saw = None;
                gone.push(key.clone());
            }
        }
        gone
    }

    /// Notes what no screen draws from any more, and forgets what there is no
    /// room for.
    fn let_go(&mut self) {
        let screens = self.screens.values();
        let drawn_from: HashSet<u64> = screens.filter_map(Stands::stands_at).collect();
        for chat in self.chats.values_mut() {
            for drawn in &mut chat.drawn {
                if drawn.left.is_none() && !drawn_from.contains(&drawn.id) {
                    self.number += 1;
                    drawn.leave(self.number);
                    // A part that nobody reads in can go in the next pass, and
                    // whether it does is only seen in the whole list.
                    chat.saw = None;
                }
            }
            chat.forgets();
        }
    }
}

fn readings<'a>(chats: &'a HashMap<Reading, Chat>, chat: &Key) -> impl Iterator<Item = &'a Chat> {
    let own = chats.iter().filter(move |(of, _)| of.chat == *chat);
    own.map(|(_, chat)| chat)
}

/// How a chat stands, by one that is on a screen where there is one: the others
/// say how it once stood.
fn now_of<'a>(chats: &'a HashMap<Reading, Chat>, chat: &Key) -> Option<&'a Now> {
    let on_screen = readings(chats, chat).find(|chat| chat.is_on_screen());
    let any = || readings(chats, chat).next();
    on_screen.or_else(any).map(|chat| &chat.now)
}

impl Chat {
    fn on_screen(&self) -> impl Iterator<Item = &Drawn> {
        self.drawn.iter().filter(|drawn| drawn.left.is_none())
    }

    fn is_on_screen(&self) -> bool {
        self.on_screen().next().is_some()
    }

    /// Keeps the parts around an entry that were left last.
    fn forgets(&mut self) {
        let away = |drawn: &Drawn| drawn.left.filter(|_| drawn.part != Part::End);
        let mut left: Vec<u64> = self.drawn.iter().filter_map(away).collect();
        left.sort_unstable();
        if let Some(last) = left.len().checked_sub(AWAY)
            && let Some(oldest) = left.get(last)
        {
            let oldest = *oldest;
            self.drawn
                .retain(|drawn| away(drawn).is_none_or(|left| left >= oldest));
        }
    }

    /// One pass over a chat that `screens` show.
    fn pass(
        &mut self,
        held: &Held,
        beside: &dyn Beside,
        screens: &mut [(Screen, &mut Stands)],
        now: Instant,
        number: &mut u64,
        out: &mut Passed,
    ) {
        // Between two passes a chat that nobody shows can be forgotten and held
        // anew, so it is gone over for each screen that comes to it.
        let comes = screens.iter().any(|(_, one)| one.goes);
        let news = std::mem::take(&mut self.news) || comes;
        let turned = screens.iter().any(|(_, one)| one.turned);
        let mut stands_otherwise = false;
        let received = if news { self.received(held) } else { None };
        let is_quiet = news && !comes && !turned;
        let grown = is_quiet.then(|| self.grown(held, screens)).flatten();
        let grown = grown.filter(|_| {
            self.now.hears(received);
            self.knows(beside, beside.ending(&self.now).as_ref())
        });
        self.revision += u64::from(news);
        if grown.is_none() && (news || turned) {
            let simple = screens
                .iter()
                .any(|(_, one)| one.draws.view == View::Simple);
            let lists = Lists::of(held, simple);
            if news {
                stands_otherwise = self.now.take(held, lists.at_the_end(), received);
                self.saw = Some(Saw::of(held, lists.all()));
                *number += 1;
                self.whole = *number;
            }
            self.place(held, &lists, screens, number, out);
        }
        let ending = beside.ending(&self.now);
        let setting = beside.setting();
        if ending.is_some()
            && let Some(wake) = self
                .now
                .ending_run()
                .and_then(|run| run.account_limit_reset())
                .and_then(|reset| reset.next_wake(setting.now, setting.zone))
            && let Ok(wait) = u64::try_from(wake.saturating_sub(setting.now))
        {
            out.due = out
                .due
                .into_iter()
                .chain(Some(Duration::from_millis(wait)))
                .min();
        }
        let is_other = grown.is_none() && !self.knows(beside, ending.as_ref());
        if is_other {
            self.beside = Some(Kept {
                setting: beside.setting().clone(),
                unsent: beside.unsent().to_vec(),
                ending: ending.clone(),
            });
        }
        let all = news || turned || is_other;
        #[cfg(test)]
        {
            self.looks.0 += 1;
            self.looks.1 += usize::from(all);
            self.short += usize::from(grown.is_some());
        }
        for drawn in &mut self.drawn {
            let id = Some(drawn.id);
            let here = || screens.iter().filter(|(_, one)| one.stands_at() == id);
            if here().next().is_none() {
                continue;
            }
            let thinking = here().any(|(_, one)| one.draws.thinking);
            let mut changed = stands_otherwise;
            if all || drawn.wants(thinking, now) {
                let part = drawn.part.clone();
                let look = Look {
                    held,
                    revision: self.revision,
                    grown: grown.as_deref(),
                    view: drawn.view,
                    thinking,
                    place: match &part {
                        Part::End => Place::End,
                        Part::Around(id) => Place::Around(id),
                    },
                    unsent: beside.unsent(),
                    ending: ending.as_ref(),
                    setting: beside.setting(),
                    outside: beside.outside(),
                };
                changed |= drawn.take(look, &self.now, now);
            }
            if changed {
                out.changed.extend(here().map(|(screen, _)| *screen));
            }
            out.due = out.due.into_iter().chain(drawn.due_in(now)).min();
        }
    }

    /// The entries that got more words since the last pass, if nothing else is
    /// different in the list, and if everybody still reads where they stand.
    /// `None` when the whole list has to be gone over.
    fn grown<'h>(
        &mut self,
        held: &'h Held,
        screens: &[(Screen, &mut Stands)],
    ) -> Option<Vec<&'h Entry>> {
        let grown = self.saw.as_mut()?.grown(held)?;
        // The list has the parts it had. So a screen stands in the same one as
        // long as that has what it reads.
        let stays = |one: &Stands| {
            let Some((first, _)) = &one.sees else {
                return true;
            };
            let mut drawn = self.drawn.iter();
            let drawn = drawn.find(|drawn| Some(drawn.id) == one.stands_at());
            let making = drawn.map(|drawn| drawn.shown().making());
            let has_it = |entry| making.is_some_and(|making| making.has(entry));
            held.entry(first).is_some_and(has_it)
        };
        let all_stay = screens.iter().all(|(_, one)| stays(one));
        all_stay.then_some(grown)
    }

    /// Whether the app knows nothing else beside the chat than at the last pass.
    fn knows(&self, beside: &dyn Beside, ending: Option<&Arc<Item>>) -> bool {
        let kept = self.beside.as_ref();
        kept.is_some_and(|kept| kept.is(beside, ending))
    }

    /// When the chat last told something, if it did since this was asked. What
    /// is drawn again for another reason, such as a watch that fails, tells
    /// nothing, and neither does the copy on the app's disk.
    fn received(&mut self, held: &Held) -> Option<i64> {
        let told = Told::of(held);
        let is_new = told.openings > 0 && self.told.as_ref() != Some(&told);
        self.told = Some(told);
        self.heard_at.take().filter(|_| is_new)
    }
}
