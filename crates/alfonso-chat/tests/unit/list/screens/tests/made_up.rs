//! What chance makes four people do in one chat while it is written, with answers
//! that come late and parts that are let go. [`Desk::passes`] holds after every
//! pass what must never happen on a screen.

use super::*;
use crate::list::making::OLDER_UNAVAILABLE;
use crate::list::making::tests::recorded::Dice;

struct World {
    dice: Dice,
    desk: Desk,
    /// The place of the next entry.
    next: u32,
    levels: [Level; 4],
    moved: usize,
    apart: usize,
    /// How many times a screen had the line about older messages in sight.
    older: usize,
}

impl World {
    fn new(case: u64) -> Self {
        let mut dice = Dice::new(case);
        let mut room = ROOM;
        room.chat.held = [30, 60, 10_000][dice.below(3)];
        let mut desk = Desk::new(room);
        desk.has("a", Computer::new(history(120)));
        let levels = [0; 4].map(|_| Level::ALL[dice.below(4)]);
        for (screen, level) in (1..).zip(levels) {
            desk.shows(screen, "a", level, Part::End);
        }
        desk.polls();
        Self {
            dice,
            desk,
            next: 1,
            levels,
            moved: 0,
            apart: 0,
            older: 0,
        }
    }

    fn begins(&mut self) -> Entry {
        let at = self.next;
        self.next += 1;
        let id = format!("n{at}");
        let new = match self.dice.below(5) {
            0 => person(&id, at, "And then?"),
            1 => call(&id, at, "read", json!({"filePath": "/a.rs"})),
            2 => reply(&id, at, "It came in one piece."),
            _ => writes(&id, at, "Some "),
        };
        match new.kind {
            Kind::Call => new,
            _ => simple(new),
        }
    }

    /// A text gets more words, mostly alone. It can also be told whole, with
    /// other words or with something else that is different in it.
    fn writes_on(&mut self, mut entry: Entry) {
        if self.dice.once_in(2) {
            return self.desk.grows(&entry.id, "words and more ");
        }
        let text = entry.text().unwrap_or_default();
        let text = match self.dice.once_in(4) {
            true => "Begun anew with ".to_owned(),
            false => format!("{text}words and some more "),
        };
        entry.content.insert("text".into(), text.into());
        match self.dice.below(12) {
            0 => entry.state = State::Stopped,
            1 => entry.state = State::Other,
            2 => entry.turn = Some(format!("t{}", self.next)),
            3 => entry.message = Some(format!("m{}", self.next)),
            4 => {
                entry.content.insert("final".into(), false.into());
            }
            5 => entry.simple = !entry.simple,
            _ => {}
        }
        self.desk.changes(vec![entry]);
    }

    fn turns(&mut self) {
        let screen = 1 + self.dice.below(4) as u64;
        let level = self.levels[screen as usize - 1];
        let is_there = self.desk.screens.draws(Screen(screen)).is_some();
        match self.dice.below(21) {
            0..=2 => {
                let new = self.begins();
                self.desk.changes(vec![new]);
            }
            3..=6 => {
                let all = self.desk.a().entries(View::Full);
                let is_open = |entry: &&Entry| entry.state == State::Writing;
                let open: Vec<&Entry> = all.iter().filter(is_open).collect();
                if let Some(entry) = open.get(self.dice.below(open.len())) {
                    match self.dice.once_in(3) {
                        true => {
                            let ends = in_state((*entry).clone(), State::Settled);
                            self.desk.changes(vec![ends]);
                        }
                        false => self.writes_on((*entry).clone()),
                    }
                }
            }
            7 => {
                let all = self.desk.a().entries(View::Full);
                let near = self.dice.below(all.len().min(60));
                let gone = &all[all.len() - 1 - near];
                self.desk.changes(vec![withdrawn(&gone.id)]);
            }
            8..=14 if is_there => {
                let up = self.dice.once_in(2);
                let by = 1 + self.dice.below(6) as isize;
                for _ in 0..4 {
                    self.desk.pane(screen).scrolls(if up { -by } else { by });
                    self.polls();
                }
            }
            15 if is_there => {
                let view = self.desk.screens.draws(Screen(screen)).unwrap().view;
                let all = self.desk.a().entries(view);
                let to = all[self.dice.below(all.len())].id.clone();
                self.desk.answers = true;
                self.desk.does(Vec::new());
                self.desk.goes(screen, "a", level, &to);
            }
            16 if is_there => self.desk.shows(screen, "a", level, Part::End),
            17 if is_there => {
                let draws = self.desk.screens.draws(Screen(screen)).unwrap().clone();
                let before = self.desk.before(Screen(screen));
                self.desk.leaves(screen);
                if self.dice.once_in(2) {
                    self.polls();
                }
                self.desk.returns(screen, draws);
                self.desk.panes.get_mut(&Screen(screen)).unwrap().height = 4;
                let passed = self.desk.passes();
                if let Some(before) = before {
                    self.desk.keeps(Screen(screen), &before, &passed);
                }
            }
            18 => {
                self.desk.answers = !self.desk.answers;
                self.desk.does(Vec::new());
            }
            19 => {
                let mut chat = stands("done");
                if !self.dice.once_in(4) {
                    let cause = ["sealed_history_not_requested", "other"][self.dice.below(2)];
                    let member = json!({"cause": cause, "sealedThrough": 20});
                    chat.content.insert("olderUnavailable".into(), member);
                }
                self.desk.changes(vec![chat]);
            }
            _ => {
                let id = format!("u{}", self.next);
                let unsent = unsent(&id, "On its way");
                let known = self.desk.known();
                known.unsent.truncate(2);
                known.unsent.push(unsent);
            }
        }
    }

    fn polls(&mut self) {
        let passed = self.desk.polls();
        self.moved += passed.moved.len();
        let is_at_it = |pane: &&Pane| {
            let first = pane.in_sight().map(|(first, _)| &pane.list[first]);
            first.is_some_and(|row| *row.key == *OLDER_UNAVAILABLE)
        };
        self.older += self.desk.panes.values().filter(is_at_it).count();
        for screen in passed.moved {
            let below = self.desk.drawn(screen.0).shown().below();
            self.apart += usize::from(below == Edge::More);
        }
    }
}

#[test]
fn whatever_happens_in_a_chat_no_screen_loses_what_it_shows() {
    let (mut moved, mut apart, mut older) = (0, 0, 0);
    for case in 0..40 {
        let mut world = World::new(case);
        for _ in 0..60 {
            world.turns();
            world.polls();
        }
        world.desk.answers = true;
        world.desk.does(Vec::new());
        let open = world.desk.a().entries(View::Full).into_iter();
        let open = open.filter(|entry| entry.state == State::Writing);
        let ends = open.map(|entry| in_state(entry, State::Settled)).collect();
        world.desk.changes(ends);
        world.desk.rests();
        for screen in 1..=4 {
            world.desk.is_whole(screen);
        }
        moved += world.moved;
        apart += world.apart;
        older += world.older;
    }
    assert!(apart > 10 && moved > apart + 10, "{moved} {apart}");
    assert!(older > 100, "the line was in sight only {older} times");
}
