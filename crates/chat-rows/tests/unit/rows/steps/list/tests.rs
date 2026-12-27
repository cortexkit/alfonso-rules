//! A [`List`] held to one made from the rows it should have, after every
//! change. The recorded and the made-up chats of the steps' own tests go
//! through [`Drawn`], too.

use super::*;
use crate::chat_levels::{Kind, KindView, Level, Stretches, View as Settings};
use crate::rows::items::{Call, Item, Reasoning, Said, Sign};
use crate::rows::steps::{Parts, ViewChange};
use crate::transcript::NoFacts;

/// All that a row's drawing takes from the list: the row, what is beside
/// it, and the notices that came with it.
type Inputs = (Row, Beside, Vec<Notice>);

/// A list, and what was last drawn of it.
#[derive(Default)]
pub(in crate::rows::steps) struct Drawn {
    list: List,
    /// By its name, the revision each row was drawn at, and from what.
    last: HashMap<Arc<str>, (u64, Inputs)>,
    names: Vec<Arc<str>>,
}

/// What a block of calls was drawn with while it was one row: a line over a
/// call right after another one, and the notices right after a call on its
/// row.
fn expected(rows: &[Row]) -> Vec<Beside> {
    let mut beside = vec![Beside::default(); rows.len()];
    let mut at = 0;
    while at < rows.len() {
        let mut end = at + 1;
        while end < rows.len() && rows[end].above == Above::SameBlock {
            end += 1;
        }
        let entries: Vec<Option<&Entry>> = rows[at..end]
            .iter()
            .map(|row| match &row.what {
                What::Entry(entry) => Some(&**entry),
                _ => None,
            })
            .collect();
        let mut after_call = false;
        let is_notice = |entry: &Option<&Entry>| matches!(entry, Some(Entry::Notice(_)));
        for (nth, entry) in entries.iter().enumerate() {
            let this = &mut beside[at + nth];
            if nth == 0 || !is_notice(entry) {
                this.first = entries[..nth].iter().all(is_notice);
                this.last = entries[nth + 1..].iter().all(is_notice);
            }
            this.goes_on = nth + 1 < entries.len();
            match entry {
                Some(Entry::Call(_)) => {
                    this.under_a_call = after_call;
                    after_call = true;
                    this.came = entries[nth + 1..]
                        .iter()
                        .take_while(|next| is_notice(next))
                        .count();
                }
                Some(Entry::Notice(_)) => {}
                _ => after_call = false,
            }
        }
        at = end;
    }
    beside
}

impl Drawn {
    pub fn apply(&mut self, changes: &ChangeSet, rows: &[Row]) -> Result<(), String> {
        let before = std::mem::take(&mut self.names);
        let order = self.list.order();
        let applied = self.list.apply(changes.clone());
        let held = self.list.rows();
        let error = |at: usize, what: &str| {
            Err(format!(
                "the list's row {at} {what}: {:?}, after {changes:?}",
                held.get(at)
            ))
        };
        if held.len() != rows.len() {
            return error(rows.len(), "is one too many or too few");
        }
        let begin = rows.iter().filter(|row| row.above != Above::SameBlock);
        if self.list.blocks() != begin.count() {
            return Err(format!("the list counts {} blocks", self.list.blocks()));
        }
        let mut names = HashSet::new();
        let mut last = HashMap::new();
        for (at, (one, (row, beside))) in
            held.iter().zip(rows.iter().zip(expected(rows))).enumerate()
        {
            if one.row != *row {
                return error(at, "is another one");
            }
            if one.beside != beside {
                return error(at, &format!("has other rows around it, {beside:?}"));
            }
            if self.list.place(&row.key) != Some(at) || self.list.named(&one.name) != Some(at) {
                return error(at, "isn't found there");
            }
            if !names.insert(one.name.clone()) {
                return error(at, "has another one's name");
            }
            let inputs: Inputs = (
                row.clone(),
                beside,
                self.list.came(at).cloned().collect::<Vec<_>>(),
            );
            let drawn = self.last.get(&one.name);
            let same = drawn.is_some_and(|(_, last)| *last == inputs);
            let again = drawn.is_none_or(|(revision, _)| *revision != one.revision);
            if !same && !again {
                return error(at, "changed and isn't drawn again");
            }
            if again != applied.redrawn.contains(&at) {
                return error(at, "is drawn again and that isn't said, or not");
            }
            last.insert(one.name.clone(), (one.revision, inputs));
        }
        self.names = held.iter().map(|held| held.name.clone()).collect();
        let moved = self.names != before;
        if applied.order != moved || (self.list.order() != order) != moved {
            return Err(format!(
                "the names moved: {moved}, and the list says otherwise"
            ));
        }
        // A row that stays keeps its name, and a line that goes on for
        // another one takes that one's.
        let name_of = |last: &HashMap<Arc<str>, (u64, Inputs)>, key: &str| {
            let mut held = last.iter();
            held.find(|(_, (_, (row, ..)))| *row.key == *key)
                .map(|(name, _)| name.clone())
        };
        for change in &changes.changes {
            let (row, was) = match change {
                Change::Put { row, was, .. } => (row, was.as_ref().unwrap_or(&row.key)),
                Change::Replace { row } => (row, &row.key),
                Change::Remove { .. } => continue,
            };
            let old = name_of(&self.last, was);
            if old.is_some() && old != name_of(&last, &row.key) {
                return Err(format!("{} lost its name {old:?}", row.key));
            }
        }
        self.last = last;
        Ok(())
    }
}

fn call(id: &str) -> Entry {
    Entry::Call(Call {
        id: id.into(),
        group: Kind::Shell,
        icon: Sign::Terminal,
        title: id.into(),
        subtitle: String::new(),
        mono: false,
        cut_middle: false,
        failed: false,
        stamped: false,
        dropped: false,
        not_sent: false,
        trailing: None,
        body: None,
        preview: None,
        took: String::new(),
        tokens: None,
        at: 1_000,
        end: 2_000,
        sum: None,
        doing: None,
        resumed: None,
        pinned: None,
    })
}

fn came(id: &str, text: &str) -> Entry {
    Entry::Notice(Notice {
        id: id.into(),
        from: "Magic Context".into(),
        text: text.into(),
        whole: text.into(),
        time: String::new(),
        woke: None,
    })
}

fn thought(id: &str) -> Entry {
    Entry::Reasoning(Reasoning {
        id: id.into(),
        text: id.into(),
        dropped: None,
    })
}

fn work(entries: Vec<Entry>) -> Item {
    Item::Work {
        id: "w".into(),
        entries,
    }
}

/// Everything shown, and the newest stretch open under its line.
fn settings() -> Settings {
    let mut settings = Level::Work.view();
    settings.stretches = Stretches::Older;
    for kind in Kind::ALL {
        *settings.kind_mut(kind) = KindView {
            show: true,
            group: true,
            collapse: false,
        };
    }
    settings
}

/// A chat, its view and the list, all kept up to date.
struct Block {
    parts: Parts,
    view: View,
    list: List,
}

impl Block {
    fn new(entries: Vec<Entry>) -> Self {
        let mut block = Self {
            parts: Parts::default(),
            view: View::new(settings(), crate::Language::English),
            list: List::default(),
        };
        block.take(entries);
        block
    }

    fn take(&mut self, entries: Vec<Entry>) -> Applied {
        self.take_items(&[work(entries)])
    }

    fn take_items(&mut self, items: &[Item]) -> Applied {
        let touched = self.parts.take(items, &|_| true, &NoFacts);
        self.list.apply(self.view.update(&self.parts, &touched))
    }

    fn revisions(&self) -> HashMap<String, u64> {
        let rows = self.list.rows().iter();
        rows.map(|held| (held.row.key.to_string(), held.revision))
            .collect()
    }

    /// The keys of the rows with another revision after `change`.
    fn redrawn(&mut self, change: impl FnOnce(&mut Self)) -> Vec<String> {
        let before = self.revisions();
        change(self);
        let rows = self.list.rows().iter();
        rows.filter(|held| before.get(&*held.row.key) != Some(&held.revision))
            .map(|held| held.row.key.to_string())
            .collect()
    }

    fn beside(&self, key: &str) -> Beside {
        self.list.row(key).unwrap().beside
    }
}

#[test]
fn a_change_draws_the_row_and_the_ones_that_draw_something_of_it() {
    let mut block = Block::new(vec![call("a"), call("b"), thought("t"), call("c")]);
    assert!(!block.beside("a").under_a_call);
    assert!(block.beside("b").under_a_call);
    assert!(!block.beside("c").under_a_call);

    // One more call: the line sums it up, and the one above goes on now.
    let redrawn = block.redrawn(|block| {
        block.take(vec![
            call("a"),
            call("b"),
            thought("t"),
            call("c"),
            call("d"),
        ]);
    });
    assert_eq!(redrawn, ["run:a", "c", "d"]);

    // A notice is drawn by the call it came with, too, and nobody else.
    let with = |text| {
        vec![
            call("a"),
            call("b"),
            came("n", text),
            thought("t"),
            call("c"),
        ]
    };
    block.take(with("one"));
    assert_eq!(block.beside("b").came, 1);
    let redrawn = block.redrawn(|block| {
        block.take(with("two"));
    });
    assert_eq!(redrawn, ["b", "n"]);
    let place = block.list.place("b").unwrap();
    let said: Vec<_> = block.list.came(place).map(|came| &*came.text).collect();
    assert_eq!(said, ["two"]);
}

// A call that follows the notices of another call has the line over it, as
// the notices stand under theirs.
#[test]
fn notices_dont_part_two_calls() {
    let mut block = Block::new(vec![call("a"), came("n", ""), came("m", ""), call("b")]);
    assert_eq!(block.beside("a").came, 2);
    assert!(block.beside("b").under_a_call);
    let redrawn = block.redrawn(|block| {
        block.take(vec![thought("a"), came("n", ""), came("m", ""), call("b")]);
    });
    assert!(!block.beside("b").under_a_call);
    assert_eq!(redrawn, ["run:a", "a", "b"]);
}

#[test]
fn a_line_that_goes_on_under_another_key_keeps_its_name() {
    let mut block = Block::new(vec![call("b"), call("c")]);
    assert_eq!(&*block.list.rows()[0].name, "run:b");
    let order = block.list.order();
    block.take(vec![call("a"), call("b"), call("c")]);
    let line = block.list.row("run:a").unwrap();
    assert_eq!(&*line.name, "run:b");
    assert_ne!(block.list.order(), order, "the call above it is new");

    // Another stretch has the old key now, while this one has its name.
    let reply = Item::Reply(Said {
        id: "r".into(),
        markdown: "Done.".into(),
        rich: None,
        quote: None,
        about: None,
        time: String::new(),
    });
    block.take_items(&[
        work(vec![call("a")]),
        reply,
        work(vec![call("b"), call("c")]),
    ]);
    assert_eq!(&*block.list.row("run:a").unwrap().name, "run:b");
    assert_eq!(&*block.list.row("run:b").unwrap().name, "run:b~2");
}

#[test]
fn a_row_is_drawn_again_when_it_is_asked_for() {
    let mut block = Block::new(vec![call("a"), thought("t")]);
    let redrawn = block.redrawn(|block| block.list.redraw("t"));
    assert_eq!(redrawn, ["t"]);
    block.list.redraw("gone");
}

#[test]
fn another_view_keeps_the_rows_that_are_the_same() {
    let mut block = Block::new(vec![call("a"), call("b")]);
    block.view = View::new(settings(), crate::Language::English);
    let open = |key: &str, open| ViewChange::Opened {
        key: key.into(),
        open,
    };
    block.view.set(&block.parts, open("run:a", true));
    let redrawn = block.redrawn(|block| {
        block.list.show(&block.view);
    });
    assert!(redrawn.is_empty(), "{redrawn:?}");
    block.view.set(&block.parts, open("run:a", false));
    block.list.show(&block.view);
    let keys: Vec<_> = block
        .list
        .rows()
        .iter()
        .map(|held| &*held.row.key)
        .collect();
    assert_eq!(keys, ["run:a", "end"]);
}
