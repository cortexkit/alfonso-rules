//! What the screens that stand in one part of a chat draw from, with its last
//! few changes.

use std::collections::{BTreeSet, HashMap, VecDeque};
use std::time::{Duration, Instant};

use super::super::follow::Sees;
use super::super::making::{About, Making, OLDER_UNAVAILABLE, Seen};
use super::super::now::Now;
use super::super::shared::View;
use super::super::shown::{Edge, Look, Shown};
use super::{Heard, Part};
use crate::rows::steps::{self, Touched};

/// How many changes are kept for the screens that haven't taken them yet. A
/// screen takes them after every pass, so only one that wasn't drawn for a while
/// can miss more, and it then goes over the whole part once.
const KEPT: usize = 32;

/// What the screens that stand in one part of a chat draw from.
pub struct Drawn {
    /// Its number among all of them.
    pub(super) id: u64,
    pub(super) view: View,
    pub(super) part: Part,
    /// A screen here draws thinking in full.
    pub(super) thinking: bool,
    shown: Shown,
    /// The last changes. Each begins at the number where the one before it ends.
    pub(super) last: VecDeque<Touched>,
    works: bool,
    /// When more words are to be shown.
    pub(super) due: Option<Instant>,
    /// Nobody draws from it any more, and this is the number of that departure.
    pub(super) left: Option<u64>,
    heard: Waiting,
}

/// What the app has other answers about, until they are taken in.
#[derive(Default)]
struct Waiting {
    named: HashMap<About, BTreeSet<String>>,
    any: Vec<About>,
    views: BTreeSet<String>,
}

impl Waiting {
    fn is_empty(&self) -> bool {
        self.named.is_empty() && self.any.is_empty() && self.views.is_empty()
    }
}

impl Drawn {
    pub(super) fn new(id: u64, view: View, part: Part) -> Self {
        Self {
            id,
            view,
            part,
            thinking: false,
            shown: Shown::new(),
            last: VecDeque::new(),
            works: false,
            due: None,
            left: None,
            heard: Waiting::default(),
        }
    }

    pub fn shown(&self) -> &Shown {
        &self.shown
    }

    /// The number of the last change. It never goes back, and what another
    /// [`Drawn`] says of it is that it doesn't know it. Before the first change
    /// it is 0.
    pub fn number(&self) -> u64 {
        self.shown.making().parts().revision()
    }

    /// The changes after the one with `number` as one, for
    /// [`View::update`](steps::View::update), and whether they are all there.
    /// They aren't for a screen that missed too many of them, or that drew from
    /// another [`Drawn`] before. The update then compares all rows, and still
    /// names only those that differ. What is drawn beside them, such as the
    /// record of a call, has to be drawn again everywhere.
    pub fn since(&self, number: u64) -> (Touched, bool) {
        if number == self.number() {
            return (Touched::default(), true);
        }
        let next = self.last.iter().position(|change| change.follows(number));
        let changes = self.last.range(next.unwrap_or(0)..).cloned();
        let changes = changes.reduce(Touched::and).unwrap_or_default();
        (changes, next.is_some())
    }

    /// The Fonso works, or not everything shows yet that the list has. Never
    /// where the chat goes on below: what is done now isn't done there. And
    /// not while its run waits, which the last line says. The turn goes on
    /// then, so an app that counts its time counts the wait, too.
    pub fn works(&self) -> bool {
        self.works
    }

    /// What a screen has in sight, for [`Chats::show`](super::Chats::show) and
    /// [`Screens::sees`](super::Screens::sees).
    ///
    /// `rows` are the screen's rows, made from this. `in_sight` are the keys of
    /// the first and the last one in sight, `None` before it has drawn any.
    /// `at_end` says that it stands where its rows end, and goes along when more
    /// come. Where the chat goes on below ([`Shown::below`]) that is no end: a
    /// screen there keeps its first row in place, and more is read under it.
    ///
    /// A screen at the chat's end says both, that it stands there and what it has
    /// in sight: sixty entries can stand under two folds, with a gap right above
    /// them, and nothing but these names tells that the gap is in sight.
    /// A shut line counts only the entries it folds, not new work with rows
    /// of its own below it.
    pub fn sees(&self, rows: &steps::View, in_sight: Option<(&str, &str)>, at_end: bool) -> Sees {
        let making = self.shown.making();
        let between = in_sight.and_then(|(first, last)| {
            let span = |key| {
                if key == OLDER_UNAVAILABLE {
                    // It belongs to no entry, and the oldest one stands right
                    // under it.
                    return making.oldest().map(|oldest| (oldest, oldest));
                }
                let span = rows.span(making.parts(), key);
                span.filter(|(_, newest)| !making.is_unsent(newest))
            };
            // Whatever else belongs to no entry stands below everything that
            // does. So if the first row is such a one, all of them are.
            let (oldest, _) = span(first)?;
            let newest = span(last).map(|(_, newest)| newest);
            let newest = newest.or_else(|| making.newest())?;
            Some((oldest.to_owned(), newest.to_owned()))
        });
        Sees {
            view: self.view,
            at_end: at_end && self.shown.below() != Edge::More,
            between,
        }
    }

    /// Whether something has to be done here though nothing new came: the app
    /// answered something, more words are due, or thinking is drawn otherwise.
    pub(super) fn wants(&self, thinking: bool, now: Instant) -> bool {
        self.thinking != thinking
            || !self.heard.is_empty()
            || self.due.is_some_and(|due| due <= now)
    }

    /// Takes in how the chat looks, and what the app answered since. Says
    /// whether its screens can look different by it.
    pub(super) fn take(&mut self, look: Look, chat: &Now, now: Instant) -> bool {
        let looks = |drawn: &Self| {
            let edges = (drawn.shown.above(), drawn.shown.below());
            (drawn.number(), drawn.works, edges)
        };
        let before = looks(self);
        self.left = None;
        self.thinking = look.thinking;
        let took = self.shown.take(look, now);
        self.note(took.touched);
        self.due = took.due.and_then(|due| now.checked_add(due));
        self.hears(Seen {
            held: look.held,
            setting: look.setting,
            outside: look.outside,
        });
        let is_end = self.shown.below() != Edge::More;
        self.works = self.shown.is_writing() || (is_end && chat.works());
        looks(self) != before
    }

    fn hears(&mut self, seen: Seen) {
        let heard = std::mem::take(&mut self.heard);
        if heard.is_empty() {
            return;
        }
        let mut change = |by: &mut dyn FnMut(&mut Making) -> Touched| {
            let touched = by(self.shown.making_mut());
            self.note(touched);
        };
        for (about, of) in &heard.named {
            let of: Vec<&str> = of.iter().map(String::as_str).collect();
            change(&mut |making| making.heard(seen, *about, &of));
        }
        if !heard.any.is_empty() {
            change(&mut |making| making.ask_again(seen, &heard.any));
        }
        if !heard.views.is_empty() {
            let pins = || heard.views.iter().map(String::as_str);
            change(&mut |making| making.views(seen, pins()));
        }
    }

    /// The app has other answers. They are taken in when a screen draws from
    /// this, so what is here already isn't noted twice.
    pub(super) fn waits(&mut self, news: &Heard) {
        match news {
            Heard::Of(about, names) => {
                let named = self.heard.named.entry(*about).or_default();
                named.extend(names.iter().cloned());
            }
            Heard::Any(about) => {
                let new = about.iter().filter(|about| !self.heard.any.contains(about));
                let new: Vec<About> = new.copied().collect();
                self.heard.any.extend(new);
            }
            Heard::Views(pins) => self.heard.views.extend(pins.iter().cloned()),
        }
    }

    /// No screen draws from this any more.
    pub(super) fn leave(&mut self, number: u64) {
        self.shown.leave();
        self.left = Some(number);
        self.due = None;
    }

    /// Screens that stood elsewhere draw from this from now on, so everything
    /// they had has to show here, too.
    pub(super) fn shows_all(&mut self) {
        self.shown.leave();
    }

    /// How long until more words are due.
    pub(super) fn due_in(&self, now: Instant) -> Option<Duration> {
        Some(self.due?.saturating_duration_since(now))
    }

    fn note(&mut self, touched: Touched) {
        if touched.is_empty() {
            return;
        }
        if self.last.len() == KEPT {
            self.last.pop_front();
        }
        self.last.push_back(touched);
    }
}
