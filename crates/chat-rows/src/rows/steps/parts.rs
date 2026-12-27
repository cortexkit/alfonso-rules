//! A chat laid out as the parts its rows are made from, in their order.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::Bound;
use std::slice;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use super::changes::rising;
use super::same;
use super::tally::Counted;
use crate::rows::items::{Entry, Item, Pinned};
use crate::transcript::CallFacts;

/// The room left between two parts, so that more can come between them.
const STEP: i64 = 1 << 36;
/// How far behind the part before it a new part between two others stands, if
/// there is room. A reply often grows above a message that waits to be sent:
/// placed in the middle, each new part would halve the room, and after a few
/// dozen the whole chat would need new numbers.
const NEAR: i64 = 1 << 20;

/// A place between other places. The numbers have gaps, so that a part can
/// come between two others without moving them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Order(i64);

impl Order {
    /// Before every part.
    pub(super) const TOP: Order = Order(i64::MIN);
}

/// What a part is. A block of work isn't one: each of its entries is.
#[derive(Clone, Debug)]
pub enum Thing {
    Item(Arc<Item>),
    Entry(Arc<Entry>),
}

impl Thing {
    pub fn id(&self) -> &str {
        match self {
            Thing::Item(item) => item.id(),
            Thing::Entry(entry) => entry.id(),
        }
    }

    pub(super) fn pinned(&self) -> Option<&Arc<Pinned>> {
        match self {
            Thing::Entry(entry) => pinned(entry),
            Thing::Item(_) => None,
        }
    }
}

fn pinned(entry: &Entry) -> Option<&Arc<Pinned>> {
    match entry {
        Entry::Call(call) => call.pinned.as_ref(),
        _ => None,
    }
}

/// Which form of a voice call's hand-off a part is. The chat holds both, and
/// the settings say which one shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandOff {
    /// The quiet line with the person's words.
    Line,
    /// The message as the call module sent it.
    Sent,
}

/// One thing in a chat: a message, a passage, a call, a notice.
#[derive(Clone, Debug)]
pub struct Part {
    pub at: Order,
    /// The id of its item or entry. Should two parts of a chat have one id,
    /// the later one has a number after it here.
    pub key: Arc<str>,
    pub what: Thing,
    /// It is the first entry of its block of work. What came with a result
    /// doesn't look for its call before this one.
    pub begins_work: bool,
    /// It is likely to change soon: a passage being written, a call that
    /// runs. A part that changes without having been open costs its whole
    /// stretch once more, and nothing else.
    pub open: bool,
    /// The person stopped the Fonso at these words, and no model gets them. A
    /// row draws them grey, and they can only be copied. They go when the chat goes
    /// on, so nothing of them is kept, quoted or searched.
    pub stopped: bool,
    pub hand_off: Option<HandOff>,
    /// The id of the message it comes from, where who handed it in says so.
    /// No row draws it, so another message for the same thing changes none.
    pub origin: Option<Arc<str>>,
    /// The name of the entry it comes from, in a chat that is a list of
    /// entries (`alfonso_chat::list`). No row draws it either.
    pub entry: Option<Arc<str>>,
    pub(super) counted: Counted,
}

/// A chat's parts in their order. The views of the chat share them, and each
/// change says which parts it touched.
#[derive(Clone, Debug, Default)]
pub struct Parts {
    list: BTreeMap<Order, Part>,
    places: HashMap<Arc<str>, Order>,
    /// Where the calls with a record or a view stand, by the call's key in
    /// its chat and by the pin of its view.
    calls: HashMap<String, BTreeSet<Order>>,
    pins: HashMap<String, BTreeSet<Order>>,
    /// Another number after every change, so that a view knows when it missed
    /// one ([`next_revision`]). None yet is 0, and there is nothing then.
    revision: u64,
}

/// A number that no change of any chat's parts has had. It is only there to
/// tell changes apart, and says nothing else: a view that is given other parts
/// than before sees that it knows none of their changes, and makes its rows
/// again.
fn next_revision() -> u64 {
    static LAST: AtomicU64 = AtomicU64::new(0);
    LAST.fetch_add(1, Ordering::Relaxed) + 1
}

/// Which parts a change touched: the places of the ones that are new, changed
/// or gone. Several changes joined ([`Touched::and`]) cost a view one update.
#[derive(Clone, Debug, Default)]
pub struct Touched {
    pub(super) from: u64,
    pub(super) to: u64,
    pub(super) places: BTreeSet<Order>,
    /// All places have new numbers, so none that a view holds is right.
    pub(super) all: bool,
    /// The keys of calls whose record or view changed. Their rows may draw
    /// it, though the calls themselves are what they were.
    pub(super) redrawn: BTreeSet<Arc<str>>,
    /// How many messages, and how many blocks of a reply being written, were
    /// made into items for it. The tests hold these, and never the time it
    /// took, to their limits.
    #[cfg(any(test, feature = "test-support"))]
    pub messages: usize,
    #[cfg(any(test, feature = "test-support"))]
    pub blocks: usize,
}

impl Touched {
    pub fn is_empty(&self) -> bool {
        self.from == self.to
    }

    /// Whether it is the change made right after the one with this number
    /// ([`Parts::revision`]).
    pub fn follows(&self, revision: u64) -> bool {
        self.from == revision
    }

    /// How many places it names.
    #[cfg(any(test, feature = "test-support"))]
    pub fn parts(&self) -> usize {
        self.places.len()
    }

    /// All that it says but its numbers, which no two chats have in common.
    #[cfg(feature = "test-support")]
    pub fn says(&self) -> String {
        format!("{:?} {} {:?}", self.places, self.all, self.redrawn)
    }

    /// This change and the `later` one, which was made right after it.
    pub fn and(mut self, later: Touched) -> Touched {
        self.all |= later.all || self.to != later.from;
        self.to = later.to;
        self.places.extend(later.places);
        self.redrawn.extend(later.redrawn);
        #[cfg(any(test, feature = "test-support"))]
        {
            self.messages += later.messages;
            self.blocks += later.blocks;
        }
        self
    }
}

/// An item or entry as the chat gives it, before it is known to be new.
pub struct Laid<'a> {
    pub what: LaidThing<'a>,
    /// Whether it begins a block of work. None for an entry that goes on in
    /// the block of the part before it, whichever that is, or else begins
    /// one.
    pub begins_work: Option<bool>,
    pub open: bool,
    pub stopped: bool,
    pub hand_off: Option<HandOff>,
    pub origin: Option<Arc<str>>,
    pub entry: Option<Arc<str>>,
}

pub enum LaidThing<'a> {
    Item(&'a Item),
    Entry(&'a Entry),
    /// One that is kept elsewhere, too. The same pointer is the same thing,
    /// so to compare it costs nothing.
    Kept(&'a Thing),
}

impl LaidThing<'_> {
    fn id(&self) -> &str {
        match self {
            LaidThing::Item(item) => item.id(),
            LaidThing::Entry(entry) => entry.id(),
            LaidThing::Kept(thing) => thing.id(),
        }
    }

    fn is_entry(&self) -> bool {
        matches!(self, LaidThing::Entry(_) | LaidThing::Kept(Thing::Entry(_)))
    }

    fn is(&self, held: &Thing) -> bool {
        match (self, held) {
            (LaidThing::Item(new), Thing::Item(held)) => **new == **held,
            (LaidThing::Entry(new), Thing::Entry(held)) => **new == **held,
            (LaidThing::Kept(Thing::Item(new)), Thing::Item(held)) => same(new, held),
            (LaidThing::Kept(Thing::Entry(new)), Thing::Entry(held)) => same(new, held),
            _ => false,
        }
    }

    fn thing(&self) -> Thing {
        match self {
            LaidThing::Item(item) => Thing::Item(Arc::new((*item).clone())),
            LaidThing::Entry(entry) => Thing::Entry(Arc::new((*entry).clone())),
            LaidThing::Kept(thing) => (*thing).clone(),
        }
    }
}

/// The things to stand between two parts that stay, in place of all that
/// stands there now. The two are named by their keys, and None is the chat's
/// start or its end.
#[derive(Default)]
pub struct Gap<'a> {
    pub above: Option<Arc<str>>,
    pub below: Option<Arc<str>>,
    pub laid: Vec<Laid<'a>>,
}

/// `items` as parts. `open` is asked for each by the id it has.
fn lay_out<'a>(
    items: &'a [Item],
    hand_off: Option<HandOff>,
    open: &dyn Fn(&str) -> bool,
    out: &mut Vec<Laid<'a>>,
) {
    let laid = |what: LaidThing<'a>, begins_work: bool| Laid {
        open: open(what.id()),
        what,
        begins_work: Some(begins_work),
        stopped: false,
        hand_off,
        origin: None,
        entry: None,
    };
    for item in items {
        match item {
            Item::Work { entries, .. } => {
                let entries = entries.iter().enumerate();
                out.extend(entries.map(|(at, entry)| laid(LaidThing::Entry(entry), at == 0)));
            }
            Item::HandOff { line, sent } if hand_off.is_none() => {
                lay_out(slice::from_ref(line), Some(HandOff::Line), open, out);
                lay_out(sent, Some(HandOff::Sent), open, out);
            }
            // No hand-off is part of another one.
            Item::HandOff { .. } => {}
            _ => out.push(laid(LaidThing::Item(item), false)),
        }
    }
}

/// `count` places between two held ones, near the first of them, or None when
/// they leave too little room.
pub(in crate::rows) fn between(
    before: Option<Order>,
    after: Option<Order>,
    count: usize,
) -> Option<Vec<Order>> {
    let count = i64::try_from(count).ok()?;
    let (start, step) = match (before, after) {
        (None, None) => (0, STEP),
        (Some(before), None) => (before.0, STEP),
        (None, Some(after)) => {
            let room = STEP.checked_mul(count.checked_add(1)?)?;
            (after.0.checked_sub(room)?, STEP)
        }
        (Some(before), Some(after)) => {
            let room = after.0.checked_sub(before.0)?;
            (before.0, NEAR.min(room / count.checked_add(1)?))
        }
    };
    if step == 0 {
        return None;
    }
    (1..=count)
        .map(|at| start.checked_add(step.checked_mul(at)?).map(Order))
        .collect()
}

impl Parts {
    /// Takes a chat's items as they are now, whole, and says what changed.
    /// `open` says of a part, by the id of its item or entry, whether it can
    /// still change ([`Part::open`]).
    ///
    /// It compares every item with the held one, so its own cost grows with
    /// the chat. A call that didn't change keeps its words: what `facts`
    /// learned since goes through [`Self::records`] and [`Self::views`].
    pub fn take(
        &mut self,
        items: &[Item],
        open: &dyn Fn(&str) -> bool,
        facts: &dyn CallFacts,
    ) -> Touched {
        let mut whole = Gap::default();
        lay_out(items, None, open, &mut whole.laid);
        self.fit(&[whole], facts).0
    }

    /// Puts what each of `gaps` holds where it says, and says what changed.
    /// Nothing outside the gaps is looked at, except the two parts beside
    /// each. No two gaps may share a part, and they come in their order.
    ///
    /// A part whose key was in the same gap before keeps its place there as
    /// far as the order allows. A call that didn't change keeps its words,
    /// as in [`Self::take`]. Also gives the keys the parts of each gap have.
    pub fn fit(&mut self, gaps: &[Gap], facts: &dyn CallFacts) -> (Touched, Vec<Vec<Arc<str>>>) {
        let held: Vec<Vec<Order>> = gaps.iter().map(|gap| self.held_in(gap)).collect();
        let keys = self.keys(gaps, &held);

        // The parts that keep their place. The others go before any comes:
        // one can move from a gap to another.
        let mut places = BTreeSet::new();
        let mut staying: HashSet<Arc<str>> = HashSet::new();
        for (held, keys) in held.iter().zip(&keys) {
            let here = |at: &Order| held.binary_search(at).is_ok();
            let found: Vec<(Order, &Arc<str>)> = keys
                .iter()
                .filter_map(|key| Some((self.places.get(key).copied().filter(here)?, key)))
                .collect();
            let orders: Vec<Order> = found.iter().map(|(at, _)| *at).collect();
            let mut going: BTreeSet<Order> = held.iter().copied().collect();
            for ((at, key), stays) in found.iter().zip(rising(&orders)) {
                if stays {
                    going.remove(at);
                    staying.insert((*key).clone());
                }
            }
            places.extend(going);
        }
        for at in &places {
            self.remove(*at);
        }

        let mut all = false;
        let orders = self.orders(gaps, &keys, &staying).or_else(|| {
            all = true;
            self.number_anew();
            self.orders(gaps, &keys, &staying)
        });
        let Some(orders) = orders else {
            // Renumbering invalidates the old places. Redraw what is still held
            // and don't give the caller keys for parts that weren't put in.
            let unplaced: BTreeSet<Order> = gaps.iter().flat_map(|gap| self.held_in(gap)).collect();
            for at in unplaced {
                self.remove(at);
            }
            return (
                self.touched(places, true, BTreeSet::new()),
                vec![Vec::new(); gaps.len()],
            );
        };
        for ((gap, keys), orders) in gaps.iter().zip(&keys).zip(orders) {
            let above = gap.above.as_ref().and_then(|above| self.get(above));
            let mut in_block = above.is_some_and(goes_on);
            for ((laid, key), at) in gap.laid.iter().zip(keys).zip(orders) {
                let entry = laid.what.is_entry();
                let begins_work = laid.begins_work.unwrap_or(entry && !in_block);
                in_block = entry && laid.hand_off.is_none();
                if let Some(held) = self.list.get_mut(&at)
                    && laid.what.is(&held.what)
                    && begins_work == held.begins_work
                    && laid.stopped == held.stopped
                    && laid.hand_off == held.hand_off
                {
                    // Nothing drawn depends on these, so they touch nothing.
                    held.open = laid.open;
                    held.origin.clone_from(&laid.origin);
                    held.entry.clone_from(&laid.entry);
                    continue;
                }
                let what = laid.what.thing();
                self.remove(at);
                self.put(Part {
                    at,
                    key: key.clone(),
                    counted: match &what {
                        Thing::Item(item) => Counted::item(item),
                        Thing::Entry(entry) => Counted::entry(entry, facts),
                    },
                    what,
                    begins_work,
                    open: laid.open,
                    stopped: laid.stopped,
                    hand_off: laid.hand_off,
                    origin: laid.origin.clone(),
                    entry: laid.entry.clone(),
                });
                places.insert(at);
            }
            // The part after the gap goes on in a block, or begins one now.
            if let Some(below) = &gap.below
                && let Some(at) = self.places.get(below).copied()
                && let Some(part) = self.list.get_mut(&at)
                && goes_on(part)
                && part.begins_work == in_block
            {
                part.begins_work = !in_block;
                places.insert(at);
            }
        }
        (self.touched(places, all, BTreeSet::new()), keys)
    }

    /// The places taken in a gap, in their order.
    fn held_in(&self, gap: &Gap) -> Vec<Order> {
        let place = |key: &Option<Arc<str>>| {
            let at = key.as_ref().and_then(|key| self.places.get(key));
            at.map_or(Bound::Unbounded, |at| Bound::Excluded(*at))
        };
        let range = (place(&gap.above), place(&gap.below));
        if matches!(range, (Bound::Excluded(above), Bound::Excluded(below)) if above >= below) {
            return Vec::new();
        }
        self.list.range(range).map(|(at, _)| *at).collect()
    }

    /// The places of what the gaps hold: the ones of the parts in `staying`,
    /// and new ones between them. None when somewhere no room is left.
    fn orders(
        &self,
        gaps: &[Gap],
        keys: &[Vec<Arc<str>>],
        staying: &HashSet<Arc<str>>,
    ) -> Option<Vec<Vec<Order>>> {
        let place = |key: &Arc<str>| self.places.get(key).copied();
        let kept = |key: &Arc<str>| place(key).filter(|_| staying.contains(key));
        gaps.iter()
            .zip(keys)
            .map(|(gap, keys)| {
                let kept: Vec<Option<Order>> = keys.iter().map(kept).collect();
                let beside = |key: &Option<Arc<str>>| key.as_ref().and_then(place);
                let (above, below) = (beside(&gap.above), beside(&gap.below));
                if above
                    .zip(below)
                    .is_some_and(|(above, below)| above >= below)
                {
                    return None;
                }
                numbered(above, &kept, below)
            })
            .collect()
    }

    /// The records of the calls with these keys arrived or changed. A key
    /// the chat holds no call of yet is passed over: the call finds its
    /// record in `facts` when it comes.
    pub fn records<'a>(
        &mut self,
        calls: impl IntoIterator<Item = &'a str>,
        facts: &dyn CallFacts,
    ) -> Touched {
        let places = calls
            .into_iter()
            .filter_map(|call| self.calls.get(call))
            .flatten()
            .copied()
            .collect();
        self.reword(places, facts)
    }

    /// The views with these pins arrived or changed, as [`Self::records`].
    pub fn views<'a>(
        &mut self,
        pins: impl IntoIterator<Item = &'a str>,
        facts: &dyn CallFacts,
    ) -> Touched {
        let places = pins
            .into_iter()
            .filter_map(|pin| self.pins.get(pin))
            .flatten()
            .copied()
            .collect();
        self.reword(places, facts)
    }

    /// The rows of these parts draw something beside them that changed,
    /// though the parts themselves are what they were.
    pub fn redraw(&mut self, keys: impl IntoIterator<Item = Arc<str>>) -> Touched {
        let keys = keys.into_iter();
        let redrawn: BTreeSet<Arc<str>> =
            keys.filter(|key| self.places.contains_key(key)).collect();
        let places = redrawn
            .iter()
            .filter_map(|key| self.places.get(key).copied())
            .collect();
        self.touched(places, false, redrawn)
    }

    /// The part with this key.
    pub fn get(&self, key: &str) -> Option<&Part> {
        self.list.get(self.places.get(key)?)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Part> {
        self.list.values()
    }

    pub(super) fn at(&self, at: Order) -> Option<&Part> {
        self.list.get(&at)
    }

    pub(super) fn from(&self, start: Bound<Order>) -> impl Iterator<Item = &Part> {
        self.list
            .range((start, Bound::Unbounded))
            .map(|(_, part)| part)
    }

    /// The parts in these places, in their order.
    pub(super) fn within(
        &self,
        places: (Bound<Order>, Bound<Order>),
    ) -> impl DoubleEndedIterator<Item = &Part> {
        self.list.range(places).map(|(_, part)| part)
    }

    /// The number of the last change.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// A key for each part of the gaps, none twice, nor one that a part
    /// outside them has. `held` are the places taken in each gap.
    fn keys(&self, gaps: &[Gap], held: &[Vec<Order>]) -> Vec<Vec<Arc<str>>> {
        let inside: HashSet<Order> = held.iter().flatten().copied().collect();
        let outside = |key: &str| self.places.get(key).is_some_and(|at| !inside.contains(at));
        let mut taken: HashSet<Arc<str>> = HashSet::new();
        let mut key = |laid: &Laid| {
            let id = laid.what.id();
            let mut key: Arc<str> = match self.places.get_key_value(id) {
                Some((key, _)) => key.clone(),
                None => id.into(),
            };
            let mut number = 2;
            while outside(&key) || !taken.insert(key.clone()) {
                key = format!("{id}#{number}").into();
                number += 1;
            }
            key
        };
        gaps.iter()
            .map(|gap| gap.laid.iter().map(&mut key).collect())
            .collect()
    }

    /// Gives all parts new numbers, with wide gaps.
    fn number_anew(&mut self) {
        let list = std::mem::take(&mut self.list);
        self.places.clear();
        self.calls.clear();
        self.pins.clear();
        for (part, at) in list.into_values().zip(1..) {
            self.put(Part {
                at: Order(at * STEP),
                ..part
            });
        }
    }

    fn put(&mut self, part: Part) {
        self.places.insert(part.key.clone(), part.at);
        if let Some(pinned) = part.what.pinned() {
            for (index, name) in [
                (&mut self.calls, &pinned.key),
                (&mut self.pins, &pinned.pin),
            ] {
                index.entry(name.clone()).or_default().insert(part.at);
            }
        }
        self.list.insert(part.at, part);
    }

    fn remove(&mut self, at: Order) {
        let Some(part) = self.list.remove(&at) else {
            return;
        };
        self.places.remove(&part.key);
        if let Some(pinned) = part.what.pinned() {
            for (index, name) in [
                (&mut self.calls, &pinned.key),
                (&mut self.pins, &pinned.pin),
            ] {
                if let Some(places) = index.get_mut(name) {
                    places.remove(&at);
                    if places.is_empty() {
                        index.remove(name);
                    }
                }
            }
        }
    }

    fn reword(&mut self, places: BTreeSet<Order>, facts: &dyn CallFacts) -> Touched {
        let mut redrawn = BTreeSet::new();
        for at in &places {
            if let Some(part) = self.list.get_mut(at)
                && let Thing::Entry(entry) = &part.what
            {
                part.counted = Counted::entry(entry, facts);
                redrawn.insert(part.key.clone());
            }
        }
        self.touched(places, false, redrawn)
    }

    fn touched(
        &mut self,
        places: BTreeSet<Order>,
        all: bool,
        redrawn: BTreeSet<Arc<str>>,
    ) -> Touched {
        let from = self.revision;
        if all || !places.is_empty() {
            self.revision = next_revision();
        }
        Touched {
            from,
            to: self.revision,
            places,
            all,
            redrawn,
            #[cfg(any(test, feature = "test-support"))]
            messages: 0,
            #[cfg(any(test, feature = "test-support"))]
            blocks: 0,
        }
    }
}

/// Whether the entries of the next message can go on in the same block of
/// work: a voice hand-off never shares one with what is around it.
fn goes_on(part: &Part) -> bool {
    matches!(part.what, Thing::Entry(_)) && part.hand_off.is_none()
}

/// A place for everything between the places `above` and `below`: the one it
/// keeps, or a new one between its neighbors'. None when somewhere no room is
/// left.
pub(super) fn numbered(
    above: Option<Order>,
    kept: &[Option<Order>],
    below: Option<Order>,
) -> Option<Vec<Order>> {
    let mut orders: Vec<Order> = Vec::with_capacity(kept.len());
    let mut rest = kept;
    while !rest.is_empty() {
        let new = rest.iter().take_while(|at| at.is_none()).count();
        let next = rest.get(new).copied().flatten();
        if new > 0 {
            let before = orders.last().copied().or(above);
            orders.extend(between(before, next.or(below), new)?);
        }
        orders.extend(next);
        rest = rest.get(new + 1..).unwrap_or_default();
    }
    Some(orders)
}
