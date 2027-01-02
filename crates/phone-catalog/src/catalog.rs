//! The object that holds everything: the public list, what each computer has said, the switch, and what the person looks at.

use std::sync::Arc;

use phone_merge::Millis;

use crate::{
    computers::{Changed, Computers},
    disk,
    events::{Event, Kept, Now, Order},
    link::Named,
    list::Rows,
    names::PackageId,
    package::{Around, Called, package},
    page::{List, Package},
    switch::Switching,
    turn::Turn,
    walk::Public,
    work::{Counter, Work},
};

/// The catalog. There's one for the whole life of the app. See the [crate](crate) for how it's used.
#[derive(Debug, Default)]
pub struct Catalog {
    public: Public,
    computers: Computers,
    switching: Switching,
    called: Called,
    rows: Rows,
    is_open: bool,
    /// The last number that was given to anything.
    number: u64,
    wake: Option<Millis>,
    work: Counter,
}

impl Catalog {
    /// One without computers and without a list.
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes what [`to_keep`](Self::to_keep) has made before the app ended. It's shown until something newer comes. Bytes
    /// that this version can't read are as good as none, and so are those for something that is known already, or for a
    /// computer that isn't paired. Returns whether it's there now.
    pub fn restore(&mut self, what: &Kept, bytes: &[u8]) -> bool {
        let is_taken = match what {
            Kept::Public => disk::read_public(bytes, &mut self.public),
            Kept::Computer(key) => {
                disk::read_installed(bytes).is_some_and(|(installed, read_at)| {
                    self.computers.restore(key, installed, read_at)
                })
            }
        };
        if is_taken {
            self.arrange(&Changed::All, true);
        }
        is_taken
    }

    /// What to write to the disk for the next start. It replaces what was written before. `None` if there is nothing yet.
    pub fn to_keep(&self, what: &Kept) -> Option<Vec<u8>> {
        match what {
            Kept::Public => disk::write_public(&self.public),
            Kept::Computer(key) => {
                let known = self.computers.lane(key)?.known.as_ref()?;
                Some(disk::write_installed(&known.installed, known.read_at))
            }
        }
    }

    /// Takes in what has happened, and says what to do, in this order.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Order> {
        let mut turn = Turn {
            now,
            wake: None,
            orders: Vec::new(),
            is_tick: event == Event::Tick,
            number: self.number,
        };
        let turn = &mut turn;
        let mut changed = Changed::Nothing;
        let mut is_other_list = false;
        match event {
            Event::Computers(computers) => {
                if self.computers.set(computers, turn) {
                    changed = Changed::All;
                }
            }
            Event::Names(names) => {
                let fonsos = names.fonsos.into_iter().collect();
                if self.called.fonsos != fonsos {
                    self.called.fonsos = fonsos;
                    self.rows.name_fonsos(&self.called);
                }
                self.called.projects = names.projects.into_iter().collect();
            }
            Event::SessionUp(key) => {
                self.computers.session(&key, true, turn);
                self.public.may_go_on();
            }
            Event::SessionDown(key) => self.computers.session(&key, false, turn),
            Event::Offers(key, offers) => self.computers.offers(&key, offers),
            Event::Opens => {
                if !self.is_open {
                    self.is_open = true;
                    self.computers.opens(turn);
                }
                self.public.opens(turn);
            }
            Event::Closes => {
                self.is_open = false;
                self.computers.closes(turn);
                self.public.closes(turn);
                self.switching.closes();
                is_other_list = true;
            }
            Event::TryAgain => {
                if self.is_open {
                    self.computers.all_read_now(turn);
                    self.public.tries_again(turn);
                }
            }
            Event::Looks(view) => self.rows.looks(view),
            Event::MustRead(key) => self.computers.reads_now(&key, turn),
            Event::Fetched(fetch, fetched) => {
                is_other_list = self.public.fetched(fetch, fetched, turn);
            }
            Event::Heard(ask, came) => changed = self.computers.heard(ask, came, turn),
            Event::Noticed(watch, body) => self.computers.noticed(watch, &body, turn),
            Event::WatchEnded(watch) => self.computers.watch_ended(watch, turn),
            Event::TapSwitch { seen, on } => {
                if self.is_open {
                    self.switching.tapped(seen, on, turn);
                }
            }
            Event::SwitchEnded(call, end) => {
                if self.switching.ended(call, &end, turn) {
                    self.computers.all_read_now(turn);
                }
            }
            Event::Tick => {}
        }
        is_other_list |= self.public.go_on(self.is_open, turn);
        if self.computers.go_on(self.is_open, turn) {
            // Whether what a computer has said is current is a part of each row: who uses it, and whether there's an update.
            changed.add(Changed::All);
        }
        self.switching.look(&self.computers, turn);
        self.number = turn.number;
        self.wake = turn.wake;
        self.arrange(&changed, is_other_list);
        std::mem::take(&mut turn.orders)
    }

    /// When to send [`Event::Tick`] at the latest, on the steady clock. `None` if nothing waits for the time.
    pub fn wake_at(&self) -> Option<Millis> {
        self.wake
    }

    /// The list, as the person wants to see it.
    pub fn list(&self) -> List {
        List {
            switch: self.switching.shown(&self.computers),
            ..self.rows.list(&self.public, &self.computers, &self.work)
        }
    }

    /// The page of a package. `None` if neither the public list nor a computer has it, or not any more.
    pub fn package(&self, id: &PackageId) -> Option<Package> {
        let row: &Arc<_> = self.rows.row(id)?;
        let around = Around {
            public: &self.public,
            computers: &self.computers,
            called: &self.called,
            rows: &self.rows,
        };
        Some(package(row, &around))
    }

    /// Which package this name stands for, for a link from the website ([`linked`](crate::linked)). Ask again after every event, as for the
    /// page itself. The catalog has to be open, or nothing is read.
    ///
    /// Only the public list counts, because that's where the link comes from. In it a name stands for one package only.
    pub fn named(&self, name: &str) -> Named {
        self.public.named(name)
    }

    fn arrange(&mut self, changed: &Changed, is_other_list: bool) {
        self.rows.take(
            changed,
            is_other_list,
            &self.public,
            &self.computers,
            &self.called,
            &self.work,
        );
    }

    #[doc(hidden)]
    pub fn work(&self) -> Work {
        self.work.total()
    }
}
