//! In which part of a chat each of its screens stands.

use std::collections::HashMap;

use super::super::cost;
use super::super::follow::Screen;
use super::super::shared::{Held, Run, View};
use super::super::shown::{Shown, stretches};
use super::{At, Chat, Drawn, Draws, Part, Passed, Stands};

/// What is held of a chat in each view.
pub(super) struct Lists<'a> {
    full: Vec<Run<'a>>,
    /// Only made when a screen draws it or the whole list doesn't reach the
    /// chat's end.
    simple: Option<Vec<Run<'a>>>,
}

/// One of the parts of a view that have no hole in them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stretch {
    /// The one that reaches the chat's end.
    End,
    /// Another one, counted from the top.
    Above(usize),
}

/// The first entry of what a screen goes to or has in sight, and the stretch it
/// lies in. A screen without one stands at the chat's end.
struct Goal(Option<String>, Stretch);

impl Goal {
    fn is_the_end(&self) -> bool {
        self.1 == Stretch::End
    }
}

impl<'a> Lists<'a> {
    pub(super) fn of(held: &'a Held, simple: bool) -> Self {
        let full = held.runs(View::Full);
        let simple = simple || !reaches_the_end(&full);
        let simple = simple.then(|| held.runs(View::Simple));
        let lists = Self { full, simple };
        let entries = lists.all().map(|run| run.entries.len());
        cost::visits(entries.sum());
        lists
    }

    /// The runs of both views.
    pub(super) fn all(&self) -> impl Iterator<Item = &Run<'a>> + Clone {
        self.full.iter().chain(self.simple.iter().flatten())
    }

    /// The runs that say most about the chat's end.
    pub(super) fn at_the_end(&self) -> &[Run<'a>] {
        match reaches_the_end(&self.full) {
            true => &self.full,
            false => self.runs(View::Simple),
        }
    }

    fn has(&self, view: View) -> bool {
        view == View::Full || self.simple.is_some()
    }

    fn runs(&self, view: View) -> &[Run<'a>] {
        match view {
            View::Full => &self.full,
            View::Simple => self.simple.as_deref().unwrap_or_default(),
        }
    }

    /// The stretch that has the place of this entry.
    fn stretch(&self, held: &Held, view: View, id: &str) -> Option<Stretch> {
        let place = &held.entry(id)?.place;
        let covers = |runs: &[Run]| runs.iter().any(|run| run.stretch.covers(place));
        let mut all = stretches(self.runs(view)).enumerate();
        let (nth, runs) = all.find(|(_, runs)| covers(runs))?;
        Some(match reaches_the_end(runs) {
            true => Stretch::End,
            false => Stretch::Above(nth),
        })
    }

    /// This entry, or if it isn't held any more the first one below it that is,
    /// of those that `rows` showed at the last pass. Under another log entries
    /// can have other names, and are found by their stored messages.
    fn near(
        &self,
        held: &Held,
        view: View,
        id: &str,
        rows: Option<&Shown>,
    ) -> Option<(String, Stretch)> {
        let find = |id: &str| Some((id.to_owned(), self.stretch(held, view, id)?));
        if let Some(it) = find(id) {
            return Some(it);
        }
        let making = rows?.making();
        if let Some(below) = making.from(id).find_map(|(id, _)| find(id)) {
            return Some(below);
        }
        let mut messages: HashMap<&str, &str> = HashMap::new();
        for entry in self.runs(view).iter().flat_map(|run| &run.entries) {
            if let Some(message) = &entry.message {
                messages.entry(message).or_insert(&entry.id);
            }
        }
        let mut below = making.from(id).filter_map(|(_, message)| message);
        below.find_map(|message| find(messages.get(message)?))
    }
}

fn reaches_the_end(runs: &[Run]) -> bool {
    runs.last().is_some_and(|run| run.stretch.before.is_none())
}

impl Chat {
    /// Puts each screen in the part that has what it goes to or has in sight.
    pub(super) fn place(
        &mut self,
        held: &Held,
        lists: &Lists,
        screens: &mut [(Screen, &mut Stands)],
        number: &mut u64,
        out: &mut Passed,
    ) {
        let goes = screens
            .iter()
            .map(|(_, one)| self.goes_to(held, lists, one));
        let goes: Vec<Goal> = goes.collect();
        let all: Vec<(&Stands, &Goal)> = screens
            .iter()
            .zip(&goes)
            .map(|((_, one), to)| (&**one, to))
            .collect();
        self.follow_readers(held, lists, &all);
        for view in [View::Full, View::Simple] {
            let to_end = screens.iter().zip(&goes);
            let to_end = to_end.filter(|((_, one), to)| one.draws.view == view && to.is_the_end());
            let from: Vec<Option<u64>> = to_end.map(|((_, one), _)| one.stands_at()).collect();
            if !from.is_empty() {
                self.meet_at_the_end(held, lists, view, &from, number);
            }
        }
        for ((screen, one), to) in screens.iter_mut().zip(goes) {
            let view = one.draws.view;
            let was = one.stands_at();
            let drawn = match to {
                Goal(None, _) | Goal(_, Stretch::End) => {
                    self.drawn.iter().find(|it| it.is(view, &Part::End))
                }
                Goal(Some(id), Stretch::Above(_)) => {
                    let at = self.around(held, lists, view, id, was, number);
                    self.drawn.get(at)
                }
            };
            let Some(drawn) = drawn else {
                continue;
            };
            let is_other = was != Some(drawn.id);
            let changes_ends = (one.draws.part == Part::End) != (drawn.part == Part::End);
            if (is_other || changes_ends) && !one.turned {
                out.moved.push(*screen);
            }
            if is_other || changes_ends {
                out.changed.push(*screen);
                one.at = Some(At {
                    of: one.draws.of.clone(),
                    id: drawn.id,
                });
            }
            one.draws.part.clone_from(&drawn.part);
            (one.turned, one.goes) = (false, false);
        }
    }

    /// Where this screen stands from now on.
    fn goes_to(&self, held: &Held, lists: &Lists, one: &Stands) -> Goal {
        let Draws { view, part, .. } = &one.draws;
        let mut drawn = self.drawn.iter();
        // Who comes back to a part left it as it was.
        let drawn = match one.stands_at() {
            Some(id) => drawn.find(|it| it.id == id),
            None => drawn.find(|it| it.is(*view, part)),
        };
        let near = |id: &str| lists.near(held, *view, id, drawn.map(Drawn::shown));
        let in_sight = one.sees.as_ref().and_then(|(first, _)| near(first));
        let found = in_sight.or_else(|| match part {
            Part::End => None,
            Part::Around(id) => near(id),
        });
        match found {
            Some((id, stretch)) => Goal(Some(id), stretch),
            None => Goal(None, Stretch::End),
        }
    }

    /// A part goes along with the screens that read in it, so that nothing they
    /// have is made again. `all` are the chat's screens, and where each goes.
    ///
    /// It is named after an entry that it has. When that one is withdrawn, the
    /// part gets the name of another. When it has fallen in two, it is the half
    /// that somebody reads in, also when it was the end's part and nobody goes to
    /// the end. A part of which nothing is held any more goes, unless a screen
    /// still draws from it.
    fn follow_readers(&mut self, held: &Held, lists: &Lists, all: &[(&Stands, &Goal)]) {
        self.drawn.retain_mut(|drawn| {
            if !lists.has(drawn.view) {
                return true;
            }
            let here = all.iter().filter(|(one, _)| one.draws.view == drawn.view);
            let reads = |one: &Stands| !one.goes && one.stands_at() == Some(drawn.id);
            let reader = here.clone().find(|(one, _)| reads(one));
            let reader = reader.and_then(|(_, goal)| goal.0.clone());
            let Part::Around(id) = &drawn.part else {
                let to_end = here.clone().any(|(_, goal)| goal.is_the_end());
                if let Some(reader) = reader.filter(|_| !to_end) {
                    drawn.part = Part::Around(reader);
                }
                return true;
            };
            let near = lists.near(held, drawn.view, id, Some(drawn.shown()));
            let stretch = near.as_ref().map(|(_, stretch)| *stretch);
            let mut here = here.filter(|(one, _)| reads(one));
            let is_read = here.any(|(_, goal)| Some(goal.1) == stretch);
            let name = reader.filter(|_| !is_read);
            let name = name.or(near.map(|(near, _)| near));
            if let Some(name) = name.filter(|name| name != id) {
                drawn.part = Part::Around(name);
            }
            stretch.is_some() || drawn.left.is_none()
        });
    }

    /// Makes one [`Drawn`] for the end of `view`. `from` is what the screens draw
    /// from that go there.
    fn meet_at_the_end(
        &mut self,
        held: &Held,
        lists: &Lists,
        view: View,
        from: &[Option<u64>],
        number: &mut u64,
    ) {
        let is_from = |drawn: &Drawn| from.contains(&Some(drawn.id));
        let has_grown = |drawn: &Drawn| match &drawn.part {
            Part::Around(id) if drawn.view == view && is_from(drawn) => {
                lists.stretch(held, view, id) == Some(Stretch::End)
            }
            _ => false,
        };
        let grown = self.drawn.iter().position(has_grown);
        let mut all = self.drawn.iter_mut();
        let end = all.find(|drawn| drawn.is(view, &Part::End));
        if let Some(end) = end {
            let is_drawn = is_from(end);
            match grown {
                Some(_) if !is_drawn => {}
                // Its other screens can be in the middle of a word. Everything
                // shows for them at once, so that nothing waits here that the
                // screens which join them have shown.
                Some(_) => return end.shows_all(),
                None => return,
            }
        }
        // Nobody looks at the end that is there, or there is none. So the part
        // that has grown is the end now, and nothing of it is made again.
        self.drawn.retain(|drawn| !drawn.is(view, &Part::End));
        let grown = self.drawn.iter_mut().find(|drawn| has_grown(drawn));
        match grown {
            Some(drawn) => drawn.part = Part::End,
            None => self.make(view, Part::End, number),
        }
    }

    /// Which of [`Self::drawn`] shows what lies around this entry: the one
    /// numbered `was`, another one, or a new one.
    fn around(
        &mut self,
        held: &Held,
        lists: &Lists,
        view: View,
        id: String,
        was: Option<u64>,
        number: &mut u64,
    ) -> usize {
        let stretch = lists.stretch(held, view, &id);
        let has_it = |drawn: &Drawn| match &drawn.part {
            Part::Around(id) => drawn.view == view && lists.stretch(held, view, id) == stretch,
            Part::End => false,
        };
        let drawn = || self.drawn.iter();
        let same = drawn().position(|drawn| Some(drawn.id) == was && has_it(drawn));
        if let Some(at) = same.or_else(|| drawn().position(has_it)) {
            return at;
        }
        self.make(view, Part::Around(id), number);
        self.drawn.len() - 1
    }

    fn make(&mut self, view: View, part: Part, number: &mut u64) {
        *number += 1;
        self.drawn.push(Drawn::new(*number, view, part));
    }
}

impl Stands {
    /// The number of the [`Drawn`] it draws from.
    pub(super) fn stands_at(&self) -> Option<u64> {
        self.at.as_ref().map(|at| at.id)
    }
}

impl Drawn {
    fn is(&self, view: View, part: &Part) -> bool {
        self.view == view && self.part == *part
    }
}
