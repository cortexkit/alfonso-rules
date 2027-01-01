//! A chat's items under its settings: what shows, and each stretch of work
//! gathered into one.
//!
//! A stretch is everything an Alfonso does between two things that stand in
//! the chat: its calls, its thinking, and whatever else the settings fold in
//! with them (its words to nobody, the messages it sends other Alfonsos,
//! what arrives meanwhile). The settings say, for each kind of thing,
//! whether it shows at all, whether it belongs to the stretch or stands in
//! the chat by itself, and whether it is kept short. A thing that doesn't
//! show ends nothing, so the stretches on either side of it are one.
//!
//! A stretch can be one line that says what was done, by kind and in the
//! order each kind first happened: "Read 3 files, Wrote to 2 channels, Sent
//! 2 PMs". A kind that names things counts each thing once, so reading one
//! file three times is one file. The line names four kinds at most and says
//! how many more there are, so it stays one line.
//!
//! The rules of the four levels (`fixtures/rune-chat/README.md` shows
//! every form). Nothing here draws.

use std::collections::HashMap;
use std::sync::Arc;

use chat_words::{Language, Sentence, decimal, digits, text, times};

use crate::transcript::CallFacts;

use super::items::{Entry, Item, Pinned};
use super::steps::{Counted, Tally};
use crate::chat_levels::{Kind, Stretches, View};

/// How many kinds a stretch's line names before it says "and N more".
pub(super) const NAMED: usize = 4;

/// A stretch this long, in milliseconds, holds several turns, and its line
/// says from when to when rather than for how long.
pub(super) const LONG: i64 = 10 * 60_000;

/// One thing folded into a stretch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Atom<'a> {
    Entry(&'a Entry),
    /// Commentary, a message sent, or arrivals.
    Item(&'a Item),
}

impl Atom<'_> {
    fn id(&self) -> &str {
        match self {
            Atom::Entry(entry) => entry.id(),
            Atom::Item(item) => item.id(),
        }
    }
}

/// Calls, thinking and what came with a result, drawn together as one block.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Block<'a> {
    pub id: String,
    pub entries: Vec<&'a Entry>,
}

/// One part of a stretch in full: a block of work, or something else folded
/// into the stretch, which stands between blocks.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Part<'a> {
    Block(Block<'a>),
    Item(&'a Item),
}

/// How a stretch stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum How {
    /// Shut to its line; a press opens it.
    Line,
    /// Open under its line; a press shuts it.
    Open,
    /// In full, with no line.
    Full,
}

/// What a stretch did, for its line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    /// "Read 3 files", "Ran 2 commands", then "and N more" past four.
    pub phrases: Vec<String>,
    /// How many of its calls failed.
    pub failed: usize,
    /// When its first call began and its last ended, in epoch milliseconds,
    /// for a stretch long enough to say from when to when.
    pub long: Option<(i64, i64)>,
    /// How long it took from its first call to its last, in words.
    pub took: String,
    /// What its results cost in the Alfonso's context, in tokens.
    pub tokens: Option<crate::context::TokenCount>,
    /// Its calls that name a view, so that while its line is in sight their
    /// views and records are read to word it.
    pub calls: Vec<Arc<Pinned>>,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Stretch<'a> {
    /// `run:` and the id of the first thing in the stretch. The stretches
    /// the person opened or shut are named by this.
    pub id: String,
    pub how: How,
    /// The chat's newest stretch.
    pub newest: bool,
    pub summary: Summary,
    pub folded: Vec<String>,
    pub parts: Vec<Part<'a>>,
}

/// What the Alfonso is doing now, at the chat's end, while it works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Now {
    /// The chat shows the stretch itself above, so the line only says that
    /// the Alfonso works.
    Working,
    /// The chat shows none of its work: one line says what the call the
    /// chat's reader says runs now does, or that the Alfonso thinks. The
    /// words are the chat's, not the rows': they change without the rows
    /// changing.
    Doing,
}

/// Whether the Fonso works in the chat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Live {
    /// It doesn't, and hasn't since the chat came into sight.
    Rests,
    /// It has, and has stopped. What it was doing last stays open.
    HasWorked,
    Works,
    /// Keep the first `folded` visible parts of the running stretch under a
    /// shut line. Only the parts after them stand open.
    Marked {
        working: bool,
        folded: usize,
    },
}

impl Live {
    pub(super) fn working(self) -> bool {
        matches!(self, Self::Works | Self::Marked { working: true, .. })
    }
}

impl From<bool> for Live {
    fn from(works: bool) -> Self {
        if works { Self::Works } else { Self::Rests }
    }
}

/// One thing the chat column draws, top to bottom.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Shown<'a> {
    Item(&'a Item),
    /// Calls that stand in the chat by themselves, outside any stretch.
    Block(Block<'a>),
    Stretch(Stretch<'a>),
    Now(Now),
}

/// `items` as the chat column draws them under `view`. `chosen` holds the
/// stretches the person opened or shut by a press on their line, by id,
/// true for open; any other stretch stands as the settings say. `live` is
/// whether the Alfonso works.
#[cfg(test)]
pub(super) fn shown<'a>(
    items: &'a [Item],
    view: &View,
    chosen: &HashMap<String, bool>,
    live: bool,
) -> Vec<Shown<'a>> {
    shown_with(
        items,
        view,
        chosen,
        live.into(),
        &crate::transcript::NoFacts,
        Language::English,
    )
}

/// What stands in the chat before its stretches are opened or folded away.
enum Stands<'a> {
    Item(&'a Item),
    Apart(Block<'a>),
    Stretch(Vec<Atom<'a>>),
}

fn gathered<'a>(items: &'a [Item], view: &View, facts: &dyn CallFacts) -> Vec<Stands<'a>> {
    let mut out: Vec<Stands> = Vec::new();
    // What is folded joins the stretch `out` ends on, or starts one. So a
    // stretch goes on until something else stands in the chat.
    fn fold<'a>(out: &mut Vec<Stands<'a>>, atom: Atom<'a>) {
        if let Some(Stands::Stretch(atoms)) = out.last_mut() {
            atoms.push(atom);
            return;
        }
        out.push(Stands::Stretch(vec![atom]));
    }
    // A call that stands apart joins the block of such calls `out` ends
    // on, or starts one.
    fn stand_in<'a>(out: &mut Vec<Stands<'a>>, entry: &'a Entry) {
        if let Some(Stands::Apart(block)) = out.last_mut() {
            block.entries.push(entry);
            return;
        }
        out.push(Stands::Apart(Block {
            id: format!("a:{}", entry.id()),
            entries: vec![entry],
        }));
    }
    for item in forms(items, view) {
        match item {
            Item::Work { entries, .. } => {
                let mut went = Goes::Nowhere;
                for entry in entries {
                    let kind = Counted::entry(entry, facts).kind;
                    match entry_goes(entry, kind, view, &mut went) {
                        Goes::Apart => stand_in(&mut out, entry),
                        Goes::Folded => fold(&mut out, Atom::Entry(entry)),
                        Goes::Alone | Goes::Nowhere => {}
                    }
                }
            }
            // `forms` gave the form of it that shows instead.
            Item::HandOff { .. } => {}
            _ => match item_goes(item, Counted::item(item).kind, view) {
                Goes::Alone => out.push(Stands::Item(item)),
                Goes::Folded => fold(&mut out, Atom::Item(item)),
                Goes::Apart | Goes::Nowhere => {}
            },
        }
    }

    out
}

fn running(out: &[Stands<'_>]) -> Option<usize> {
    let end = out
        .iter()
        .rposition(|one| !matches!(one, Stands::Item(item) if queued(item)))?;
    matches!(out.get(end), Some(Stands::Stretch(_))).then_some(end)
}

#[cfg(test)]
pub(super) fn running_keys(items: &[Item], view: &View, facts: &dyn CallFacts) -> Vec<String> {
    let out = gathered(items, view, facts);
    match running(&out).and_then(|at| out.get(at)) {
        Some(Stands::Stretch(atoms)) => keys(atoms),
        _ => Vec::new(),
    }
}

/// [`shown`], with each call whose view serves a `summary` that `facts`
/// hold sorted and worded by the shared chat library ([`tools::summarised`]).
pub(super) fn shown_with<'a>(
    items: &'a [Item],
    view: &View,
    chosen: &HashMap<String, bool>,
    live: Live,
    facts: &dyn CallFacts,
    language: Language,
) -> Vec<Shown<'a>> {
    let out = gathered(items, view, facts);
    let summaries: Vec<Option<Summary>> = out
        .iter()
        .map(|one| match one {
            Stands::Stretch(atoms) => Some(summed_with(atoms, facts, language)),
            _ => None,
        })
        .collect();
    // The newest stretch that has anything to say for itself.
    let newest = summaries
        .iter()
        .rposition(|sum| sum.as_ref().is_some_and(|sum| !sum.phrases.is_empty()));
    // The stretch the Alfonso is in, or was in last: the one the chat ends on.
    let running = if live == Live::Rests {
        None
    } else {
        running(&out)
    };

    let mut drawn = Vec::new();
    for (at, (one, summary)) in out.into_iter().zip(summaries).enumerate() {
        match one {
            Stands::Item(item) => drawn.push(Shown::Item(item)),
            Stands::Apart(block) => drawn.push(Shown::Block(block)),
            Stands::Stretch(atoms) => {
                let summary = summary.unwrap_or_default();
                let Some(first) = atoms.first() else { continue };
                let id = stretch_key(first.id());
                let choice = chosen.get(&id).copied();
                let marked = match live {
                    Live::Marked { folded, .. }
                        if view.stretches == Stretches::Collapsed
                            && running == Some(at)
                            && choice.is_none() =>
                    {
                        folded.min(atoms.len())
                    }
                    _ => 0,
                };
                // Where the folded parts have nothing to say, no line can stand for them.
                let folded = atoms
                    .get(..marked)
                    .filter(|before| !before.is_empty())
                    .map(|before| summed_with(before, facts, language))
                    .filter(|summary| !summary.phrases.is_empty());
                let marked = if folded.is_some() { marked } else { 0 };
                if marked == 0 && summary.phrases.is_empty() {
                    for atom in atoms {
                        if let Atom::Item(note) = atom
                            && shows_without_a_line(note)
                        {
                            drawn.push(Shown::Item(note));
                        }
                    }
                    continue;
                }
                let is_newest = newest == Some(at);
                let Some(how) = stands(
                    view.stretches,
                    is_newest,
                    running == Some(at) && marked == 0,
                    choice,
                ) else {
                    continue;
                };
                let (summary, folded, parts) = match (how, folded) {
                    (How::Line, Some(summary)) => {
                        let (before, after) = atoms.split_at(marked);
                        (summary, keys(before), parts(after))
                    }
                    (How::Line, None) => (summary, keys(&atoms), Vec::new()),
                    _ => (summary, Vec::new(), parts(&atoms)),
                };
                drawn.push(Shown::Stretch(Stretch {
                    id,
                    how,
                    newest: is_newest,
                    summary,
                    folded,
                    parts,
                }));
            }
        }
    }
    if live.working() {
        drawn.push(Shown::Now(now(view)));
    }
    drawn
}

fn keys(atoms: &[Atom<'_>]) -> Vec<String> {
    atoms.iter().map(|atom| atom.id().into()).collect()
}

/// Where one thing of a chat goes under the settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Goes {
    /// It stands in the chat as an item of its own.
    Alone,
    /// It stands in the chat in a block of calls outside any stretch.
    Apart,
    /// It is part of the stretch it happened in.
    Folded,
    /// It doesn't show, and ends nothing.
    #[default]
    Nowhere,
}

/// Where an entry of a block of work goes. `kind` is which of the settings'
/// kinds it is, and `went` where the newest call of the same block went, for
/// what came with its result: a notice goes wherever its call went, and
/// nowhere if its call doesn't show. It is Nowhere before the block's first
/// call, and each call sets it here.
pub(super) fn entry_goes(entry: &Entry, kind: Option<Kind>, view: &View, went: &mut Goes) -> Goes {
    let kind = view.displayed_kind(kind.unwrap_or(Kind::Other));
    let goes = match entry {
        _ if !kind.show => Goes::Nowhere,
        Entry::Notice(_) => *went,
        _ if kind.group => Goes::Folded,
        _ => Goes::Apart,
    };
    if matches!(entry, Entry::Call(_)) {
        *went = goes;
    }
    goes
}

/// Where an item that is no block of work goes. One of no `kind` stands in
/// the chat whatever the settings.
pub(super) fn item_goes(item: &Item, kind: Option<Kind>, view: &View) -> Goes {
    // A pane may still hold the full list while switching to Conversation.
    // A clarification belongs only in its question thread at that level.
    if matches!(item, Item::AskReply(_)) && view.shows_no_work() {
        return Goes::Nowhere;
    }
    let Some(kind) = kind else {
        return Goes::Alone;
    };
    let kind = view.displayed_kind(kind);
    if !kind.show {
        Goes::Nowhere
    } else if kind.group {
        Goes::Folded
    } else {
        Goes::Alone
    }
}

/// What the key of a stretch's line begins with.
pub(super) const STRETCH: &str = "run:";

/// What names a stretch whose first thing has the id `first`.
pub(super) fn stretch_key(first: &str) -> String {
    format!("{STRETCH}{first}")
}

/// A message the person wrote that waits for the Alfonso to finish is not in
/// the chat yet, so it ends neither a stretch nor a turn.
pub(super) fn queued(item: &Item) -> bool {
    matches!(item, Item::User(user) if user.sending.is_some())
}

/// Commentary contributes no phrase to a stretch's line. When nothing else
/// in the stretch does either, each visible note keeps its place with no
/// line above it, and the rest of the stretch isn't shown.
pub(super) fn shows_without_a_line(item: &Item) -> bool {
    matches!(item, Item::Commentary { .. })
}

/// How a stretch that has a line's words stands, or None where the settings
/// show no stretch. `running` is whether the Alfonso works in it now or did last, and
/// `chosen` what the person last did to it, true for open.
pub(super) fn stands(
    stretches: Stretches,
    newest: bool,
    running: bool,
    chosen: Option<bool>,
) -> Option<How> {
    let open = match stretches {
        Stretches::Hidden => return None,
        // One shown in full has no line to press.
        Stretches::Open => return Some(How::Full),
        Stretches::Collapsed => running,
        Stretches::Older => newest,
    };
    // A stretch with a line stands as the person last left it.
    Some(if chosen.unwrap_or(open) {
        How::Open
    } else {
        How::Line
    })
}

/// `items` with each voice call's hand-off as the form of it `view` shows.
/// The call module's message, as it sent it, is an arrival in full, so it
/// shows where arrivals show in full. Everywhere else the line with the
/// person's words from the call shows, even where arrivals are hidden: the
/// line is the person's own words, not an arrival.
fn forms<'a>(items: &'a [Item], view: &View) -> impl Iterator<Item = &'a Item> {
    let in_full = hand_offs_in_full(view);
    items.iter().flat_map(move |item| match item {
        Item::HandOff { sent, .. } if in_full => sent.iter(),
        Item::HandOff { line, .. } => std::slice::from_ref(line.as_ref()).iter(),
        _ => std::slice::from_ref(item).iter(),
    })
}

/// Whether a hand-off shows as the message its module sent.
pub(super) fn hand_offs_in_full(view: &View) -> bool {
    let arrivals = view.kind(Kind::Arrivals);
    arrivals.show && !arrivals.collapse
}

/// A stretch's atoms as it draws in full: calls, thinking and what came
/// with a result stand together in one block, and anything else folded into
/// the stretch stands between blocks.
fn parts<'a>(atoms: &[Atom<'a>]) -> Vec<Part<'a>> {
    let mut parts: Vec<Part> = Vec::new();
    let mut in_block = false;
    for atom in atoms {
        match atom {
            Atom::Entry(entry) => {
                if !in_block {
                    parts.push(Part::Block(Block {
                        id: format!("s:{}", entry.id()),
                        entries: Vec::new(),
                    }));
                    in_block = true;
                }
                if let Some(Part::Block(block)) = parts.last_mut() {
                    block.entries.push(entry);
                }
            }
            Atom::Item(item) => {
                in_block = false;
                parts.push(Part::Item(item));
            }
        }
    }
    parts
}

/// What the line at the chat's end says while the Alfonso works.
pub(super) fn now(view: &View) -> Now {
    if view.stretches != Stretches::Hidden {
        return Now::Working;
    }
    Now::Doing
}

/// What a stretch did: from each call's own words for it, each message it
/// sent and each thing that arrived in it.
#[cfg(test)]
pub(super) fn summed(atoms: &[Atom]) -> Summary {
    summed_with(atoms, &crate::transcript::NoFacts, Language::English)
}

/// [`summed`], with each call whose view serves a `summary` that `facts`
/// hold worded by the shared chat library ([`tools::summarised`]).
///
/// [`tools::summarised`]: super::tools::summarised
pub(super) fn summed_with(atoms: &[Atom], facts: &dyn CallFacts, language: Language) -> Summary {
    let mut tally = Tally::default();
    let mut calls = Vec::new();
    for atom in atoms {
        tally.add(&match atom {
            Atom::Entry(entry) => Counted::entry(entry, facts),
            Atom::Item(item) => Counted::item(item),
        });
        if let Atom::Entry(Entry::Call(call)) = atom {
            calls.extend(call.pinned.clone());
        }
    }
    let did = tally.summary(&Tally::default(), language);
    Summary {
        phrases: did.phrases,
        failed: did.failed,
        long: did.long,
        took: did.took,
        tokens: did.tokens,
        calls,
    }
}

/// How long a call or a command took, or may take, in words: "840 ms",
/// "3.2 s", "45 s", "2 m 05 s", "1 h 20 m". A line of the chat, the page
/// opened from it and the call's window all say it this way.
pub fn lasted(ms: i64, language: Language) -> String {
    text(&duration(ms, language))
}

pub(crate) fn duration(ms: i64, language: Language) -> Sentence {
    if ms < 1_000 {
        times::span_milliseconds(language, digits(ms))
    } else if ms < 10_000 {
        times::span_seconds(
            language,
            decimal(language, format_args!("{:.1}", ms as f64 / 1_000.)),
        )
    } else if ms < 60_000 {
        times::span_seconds(language, digits(format_args!("{:.0}", ms as f64 / 1_000.)))
    } else if ms < 3_600_000 {
        // Rounded to whole seconds before it is split, so the seconds
        // never read 60.
        let seconds = (ms + 500) / 1_000;
        times::span_minutes_seconds(
            language,
            u64::try_from(seconds / 60).unwrap_or_default(),
            digits(format_args!("{:02}", seconds % 60)),
        )
    } else {
        let minutes = ms.saturating_add(30_000) / 60_000;
        times::span_hours_minutes(
            language,
            u64::try_from(minutes / 60).unwrap_or_default(),
            digits(format_args!("{:02}", minutes % 60)),
        )
    }
}

/// A count with its thousands apart: "12,480", and "12.480" in German.
pub fn thousands(n: u64, language: Language) -> String {
    language.grouped(&n.to_string())
}

/// A replay has only entries, so it leaves the private mix of items and
/// entries here and uses the same summary as the live chat.
#[cfg(feature = "test-support")]
pub fn summary_of(entries: &[Entry], facts: &dyn CallFacts, language: Language) -> Summary {
    let atoms: Vec<_> = entries.iter().map(Atom::Entry).collect();
    summed_with(&atoms, facts, language)
}

#[cfg(test)]
#[path = "../../tests/unit/rows/fold/tests.rs"]
mod tests;
