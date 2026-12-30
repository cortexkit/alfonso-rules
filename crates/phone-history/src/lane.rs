//! One computer: what is held of its history, and how far down that reaches.

use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
    sync::Arc,
};

use phone_merge::{ComputerKey, Millis};
use phone_permissions::{ComputerName, Why};

use crate::{
    delete::Tap,
    entry::{Entry, Part},
    history::AskId,
    json::Unexpected,
    rows::{Computer, Row},
};

#[derive(Debug)]
pub(crate) struct Lane {
    pub computer: Computer,
    pub name: Arc<ComputerName>,
    /// The names of Fonsos that it has sent since the page was opened.
    pub names: HashMap<Arc<str>, Arc<str>>,
    /// How far its clock is ahead of the phone's at least, by its answers since the page was opened. It's less than the truth by the
    /// time that an answer was on its way. So a moment of the phone, turned into one of the computer, is never too late.
    pub ahead: Option<Millis>,
    pub reading: Reading,
    pub deletion: Option<Tap>,
}

/// What was read of one computer for the choices above the list. Other choices begin with a new one.
#[derive(Debug, Default)]
pub(crate) struct Reading {
    /// Newest first, without a hole from the newest to the oldest.
    pub items: Vec<Item>,
    ids: HashSet<Arc<str>>,
    /// Where the next part begins. `None` before the first one, and when there is no other.
    pub next: Option<Arc<str>>,
    /// The entries without a place, each by its number.
    pub unreadable: HashSet<u64>,
    /// At least one part has come.
    pub is_read: bool,
    /// The list ends where this computer's answers end, so that nothing of it is missing in between. A computer that doesn't
    /// answer, or that is further up than the list, doesn't hold it, and is named instead.
    pub holds: bool,
    pub trouble: Option<Trouble>,
    pub asked: Option<Asked>,
    /// It has to be asked as soon as it's known whether it keeps a history.
    pub waits: bool,
    /// It has answered until now, so the others wait for its first part.
    pub is_there: bool,
    /// Its first part, until those of the others are there, too.
    pub fresh: Option<Part>,
    /// How many parts it may still read by itself to catch up with the list.
    pub catches_up: u32,
    /// Parts one after the other that have brought nothing.
    pub empty_parts: u32,
}

#[derive(Debug)]
pub(crate) struct Item {
    pub entry: Arc<Entry>,
    /// Its row and what it reads like, once it was made.
    pub row: Option<(Arc<Row>, u64)>,
}

/// Why the last question to a computer has brought nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Trouble {
    NoAnswer,
    /// With its code and the reason beside it. The reason is only shown.
    Refused(Option<Arc<str>>, Option<Why>),
    Unreadable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Asked {
    pub id: AskId,
    pub is_first: bool,
    /// Until then it holds the list back.
    pub until: Millis,
}

/// Where a row stands: by time, and rows of the same millisecond by their computer. Which computer comes first there means
/// nothing, but it has to be the same one each time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Place {
    pub at: Millis,
    pub computer: ComputerKey,
    /// The entry that stands there. Several of one computer can have the same time.
    pub id: Arc<str>,
}

impl Place {
    /// In the order of the list, from the newest down.
    pub fn cmp_down(&self, other: &Self) -> Ordering {
        (other.at.cmp(&self.at)).then_with(|| self.computer.cmp(&other.computer))
    }
}

impl Lane {
    pub fn new(computer: Computer, name: Arc<ComputerName>) -> Self {
        Self {
            computer,
            name,
            names: HashMap::new(),
            ahead: None,
            reading: Reading::default(),
            deletion: None,
        }
    }

    pub fn keeps_history(&self) -> bool {
        self.computer.keeps_history == Some(true)
    }

    /// Whether everything of this computer that belongs above or at this place is here.
    pub fn covers(&self, place: &Place) -> bool {
        let reading = &self.reading;
        if !reading.is_read {
            return false;
        }
        reading.is_at_end()
            || reading.oldest().is_some_and(|oldest| {
                // What is still missing can have the same time as the oldest one. Then it stands below the place of another
                // computer that comes first, and below every entry of its own that is here.
                let is_above = match place.computer.cmp(&self.computer.key) {
                    Ordering::Less => true,
                    Ordering::Equal => reading.has(&place.id),
                    Ordering::Greater => false,
                };
                oldest < place.at || oldest == place.at && is_above
            })
    }

    /// Takes the names and the moment of an answer that has come now. Returns whether a name is another one than before.
    pub fn learn(&mut self, part: &mut Part, now: Millis) -> bool {
        let ahead = part.served.map(|served| served.saturating_sub(now));
        self.ahead = self.ahead.max(ahead);
        let mut has_changed = false;
        for (fonso, name) in part.names.drain(..) {
            has_changed |= self.names.get(&fonso) != Some(&name);
            self.names.insert(fonso, name);
        }
        has_changed
    }
}

impl Reading {
    pub fn oldest(&self) -> Option<Millis> {
        self.items.last().map(|item| item.entry.at)
    }

    pub fn is_at_end(&self) -> bool {
        self.is_read && self.next.is_none()
    }

    pub fn has(&self, id: &str) -> bool {
        self.ids.contains(id)
    }

    /// Whether an older part is on its way.
    pub fn is_loading(&self) -> bool {
        self.asked.is_some_and(|asked| !asked.is_first)
    }

    /// Whether the first part is still on its way.
    pub fn is_awaited(&self) -> bool {
        self.waits || self.asked.is_some_and(|asked| asked.is_first)
    }

    /// Takes the newest part. What was held below it stays if the two overlap: the history of a computer only grows at its top,
    /// and a delete takes everything. Without an overlap nobody knows what lies between, so only the new part counts.
    pub fn take_first(&mut self, part: Part) {
        let place = |id: &str| self.items.iter().position(|item| *item.entry.id == *id);
        let shared = (part.entries.iter().enumerate().rev())
            .filter(|(_, entry)| self.ids.contains(&entry.id))
            .find_map(|(at, entry)| Some((at, place(&entry.id)?)));
        let mut old = std::mem::take(&mut self.items);
        let mut below = Vec::new();
        let mut next = part.next;
        match shared {
            Some((at, held)) if at + 1 == part.entries.len() && next.is_some() => {
                below = old.split_off(held + 1);
                if !below.is_empty() {
                    next = self.next.take();
                }
                self.unreadable.extend(part.unreadable);
            }
            _ => self.unreadable = part.unreadable,
        }
        let mut made: HashMap<Arc<str>, Item> = (old.into_iter())
            .map(|item| (item.entry.id.clone(), item))
            .collect();
        self.items = (part.entries.into_iter())
            .map(|entry| match made.remove(&entry.id) {
                Some(item) if item.entry == entry => item,
                _ => Item { entry, row: None },
            })
            .chain(below)
            .collect();
        self.ids = (self.items.iter())
            .map(|item| item.entry.id.clone())
            .collect();
        self.next = next;
        self.is_read = true;
        self.trouble = None;
        self.empty_parts = 0;
    }

    /// Takes the part below everything that is held. Returns whether it has brought an entry.
    pub fn take_older(&mut self, part: Part) -> Result<bool, Unexpected> {
        let is_above = |oldest| part.entries.first().is_some_and(|one| one.at > oldest);
        if self.oldest().is_some_and(is_above) {
            return Err(Unexpected::new("an older part has newer entries"));
        }
        if part.next.is_some() && part.next == self.next {
            return Err(Unexpected::new("the cursor hasn't moved"));
        }
        let before = self.items.len();
        for entry in part.entries {
            if self.ids.insert(entry.id.clone()) {
                self.items.push(Item { entry, row: None });
            }
        }
        self.unreadable.extend(part.unreadable);
        self.next = part.next;
        Ok(self.items.len() > before)
    }

    /// Its rows have to be made anew.
    pub fn unmake(&mut self) {
        self.items.iter_mut().for_each(|item| item.row = None);
    }

    pub fn fails(&mut self, why: Trouble) {
        self.trouble = Some(why);
        self.holds = false;
        self.catches_up = 0;
    }
}
