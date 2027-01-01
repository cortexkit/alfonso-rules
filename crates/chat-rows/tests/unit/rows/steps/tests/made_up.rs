//! Made-up chats: short ones by the thousand, each from a seed, with every
//! kind of thing in them, changed in every way an app can hand a change in.

use std::panic::{AssertUnwindSafe, catch_unwind};

use serde_json::json;

use super::*;
use crate::context::TokenCount;
use crate::rows::items::{
    Action, Arrival, Arrivals, AskCard, AskReplyCard, Call, Changes, Does, Line, LineTone, Notice,
    Party, Pinned, Prompt, PromptFrom, Reasoning, Said, Sending, SendingKind, Sign, Sum,
    ThreadPlace, User,
};

/// Numbers that look random and are the same for the same seed (the
/// splitmix64 generator).
pub(in crate::rows) struct Numbers(pub(in crate::rows) u64);

impl Numbers {
    pub(in crate::rows) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut n = self.0;
        n = (n ^ (n >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        n = (n ^ (n >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        n ^ (n >> 31)
    }

    /// One of `0..end`, or 0 when there is none.
    pub(in crate::rows) fn below(&mut self, end: usize) -> usize {
        (self.next() % end.max(1) as u64) as usize
    }

    pub(in crate::rows) fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }

    pub(in crate::rows) fn pick<'a, T>(&mut self, of: &'a [T]) -> &'a T {
        &of[self.below(of.len())]
    }
}

/// What one change does. Which part it is done to comes from its own seed, so
/// a change means the same when the ones before it are left out.
#[derive(Clone, Copy, Debug)]
enum Doing {
    Append,
    PutIn,
    OlderPage,
    Change,
    /// Another thing under the same id.
    Swap,
    Remove,
    LetGo,
    Move,
    /// Parts one block of work into two, or joins two.
    Break,
    Records,
    View,
    Open,
    Work,
    Level,
    /// An older page brings more of a stretch the person opened.
    Longer,
    /// The first part of a stretch the person opened is let go, with
    /// everything before it.
    Shorter,
    /// Two changes of the chat in one update.
    Both,
    /// A change of the chat that the views are never told of.
    Missed,
}

const DOES: [Doing; 31] = [
    Doing::Longer,
    Doing::Longer,
    Doing::Shorter,
    Doing::Shorter,
    Doing::Append,
    Doing::Append,
    Doing::Append,
    Doing::Append,
    Doing::PutIn,
    Doing::PutIn,
    Doing::OlderPage,
    Doing::OlderPage,
    Doing::Change,
    Doing::Change,
    Doing::Change,
    Doing::Change,
    Doing::Swap,
    Doing::Remove,
    Doing::Remove,
    Doing::LetGo,
    Doing::Move,
    Doing::Break,
    Doing::Break,
    Doing::Records,
    Doing::Records,
    Doing::View,
    Doing::Open,
    Doing::Open,
    Doing::Work,
    Doing::Level,
    Doing::Both,
];

type Op = (Doing, u64);

enum New {
    Item(Item),
    Entry(Entry),
}

const PINS: [&str; 3] = ["read-view", "flow-view", "send-view"];

fn call(id: String, of: &mut Numbers) -> Entry {
    let at = [0, 1_000, 5_000, 900_000][of.below(4)];
    use crate::rows::tools::Did;
    let sum = |key: &str, did: Did, thing: Option<&str>| Sum {
        key: key.into(),
        did,
        once: key == "board",
        thing: thing.map(str::to_string),
    };
    let sum = match of.below(8) {
        0 | 1 => Some(sum("read", Did::ReadFiles, Some("a.rs"))),
        2 => Some(sum("read", Did::ReadFiles, Some("b.rs"))),
        3 => Some(sum("read", Did::ReadFiles, Some(""))),
        4 => Some(sum("bash", Did::RunCommands, None)),
        5 => Some(sum("board", Did::BoardUpdate, None)),
        6 => Some(sum("web", Did::SearchWeb, None)),
        _ => None,
    };
    Entry::Call(Call {
        group: *of.pick(&[
            Kind::Shell,
            Kind::Shell,
            Kind::Reads,
            Kind::Reads,
            Kind::Edits,
            Kind::Workers,
            Kind::Housekeeping,
            Kind::Other,
        ]),
        icon: Sign::Terminal,
        title: of.below(1000).to_string(),
        subtitle: String::new(),
        mono: false,
        cut_middle: false,
        failed: of.chance(20),
        stamped: false,
        dropped: of.chance(15),
        not_sent: false,
        trailing: None,
        body: None,
        preview: None,
        took: String::new(),
        tokens: of.chance(40).then(|| TokenCount {
            tokens: of.below(500) as u64,
            estimated: of.chance(30),
        }),
        at,
        end: if of.chance(70) { at + 2_500 } else { 0 },
        sum,
        doing: None,
        resumed: None,
        pinned: of.chance(50).then(|| {
            Arc::new(Pinned {
                tool: "tool".into(),
                // A few keys only, so that records come for calls the chat
                // holds, holds twice, and doesn't hold yet.
                key: format!("call-{}", of.below(12)),
                pin: of.pick(&PINS).to_string(),
            })
        }),
        id,
    })
}

fn arrival(id: String) -> Arrival {
    Arrival {
        reading: Default::default(),
        from: Party::Alfonso {
            name: "Clio".into(),
            id: None,
        },
        to: None,
        subject: None,
        lead: None,
        text: "…".into(),
        time: String::new(),
        urgent: false,
        ended: None,
        status: None,
        id,
    }
}

fn arrivals(id: String, of: &mut Numbers) -> Item {
    Item::Arrivals(Arrivals {
        delivery: None,
        rows: (0..of.below(4))
            .map(|n| arrival(format!("{id}-{n}")))
            .collect(),
        id,
    })
}

fn sending(of: &mut Numbers) -> Sending {
    Sending {
        kind: *of.pick(&[SendingKind::Floating, SendingKind::Unconfirmed]),
        text: of.pick(&["Sending…", "Queued"]).to_string(),
        reason: None,
        actions: if of.chance(20) {
            vec![Action {
                label: "Edit".into(),
                does: Some(Does::Edit),
            }]
        } else {
            Vec::new()
        },
        press: None,
        tip: None,
    }
}

fn thing(id: String, of: &mut Numbers) -> New {
    let text = of.below(1000).to_string();
    let said = |id| Said {
        id,
        markdown: text.clone(),
        rich: None,
        quote: None,
        about: None,
        time: String::new(),
    };
    let line = |id| {
        Item::Line(Line {
            id,
            tone: LineTone::Quiet,
            icon: None,
            text: text.clone(),
            cancelled: false,
            countdown: false,
            more: None,
            actions: Vec::new(),
            said: None,
            models: None,
        })
    };
    New::Item(match of.below(100) {
        0..40 => return New::Entry(call(id, of)),
        40..47 => {
            return New::Entry(Entry::Reasoning(Reasoning {
                id,
                text,
                dropped: None,
            }));
        }
        47..56 => {
            return New::Entry(Entry::Notice(Notice {
                id,
                from: "Magic Context".into(),
                text,
                whole: "".into(),
                time: String::new(),
                woke: None,
            }));
        }
        56..66 => Item::User(User {
            id,
            text,
            quote: None,
            changed_by: Vec::new(),
            about: None,
            photos: 0,
            files: Vec::new(),
            sending: of.chance(60).then(|| sending(of)),
            time: String::new(),
        }),
        66..70 => Item::Said(said(id)),
        70..73 => Item::Reply(said(id)),
        73..80 => Item::Commentary { id, text },
        80..84 => Item::Message(arrival(id)),
        84..88 => arrivals(id, of),
        88..92 => Item::Prompt(Prompt {
            message: id.clone(),
            id,
            from: PromptFrom::System,
            time: String::new(),
            excerpt: text,
            more: false,
            whole: "".into(),
        }),
        92..95 => Item::HandOff {
            sent: match of.below(3) {
                0 => vec![arrivals(format!("{id}:sent"), of)],
                1 => vec![Item::Work {
                    id: format!("{id}:work"),
                    entries: vec![call(format!("{id}:sent"), of)],
                }],
                _ => Vec::new(),
            },
            line: Box::new(line(id)),
        },
        95 => Item::Ask(AskCard {
            id,
            opens: None,
            wake_words: None,
            recipient: None,
            question: text,
            stub: false,
            count: None,
            answers: Vec::new(),
            open: None,
            stands: String::new(),
        }),
        96 => Item::AskReply(AskReplyCard {
            id,
            ask: None,
            place: ThreadPlace::default(),
            earlier: None,
        }),
        97 => Item::Changes(Changes {
            id,
            ..Changes::default()
        }),
        98 => {
            if of.chance(50) {
                Item::Media {
                    id,
                    items: Vec::new(),
                }
            } else {
                Item::Caption { id, text }
            }
        }
        _ => line(id),
    })
}

/// Every place in the chat: an item, and one of its entries.
fn places(items: &[Item]) -> Vec<(usize, Option<usize>)> {
    items
        .iter()
        .enumerate()
        .flat_map(|(at, item)| match item {
            Item::Work { entries, .. } => {
                (0..entries.len()).map(|entry| (at, Some(entry))).collect()
            }
            _ => vec![(at, None)],
        })
        .collect()
}

fn id_at(items: &[Item], (at, entry): (usize, Option<usize>)) -> &str {
    match (&items[at], entry) {
        (Item::Work { entries, .. }, Some(entry)) => entries[entry].id(),
        (item, _) => item.id(),
    }
}

fn take_out(items: &mut Vec<Item>, (at, entry): (usize, Option<usize>)) -> New {
    if let (Some(entry), Item::Work { entries, .. }) = (entry, &mut items[at]) {
        let taken = entries.remove(entry);
        // An app can hand in a block with nothing in it, too.
        if entries.is_empty() && taken.id().len() % 2 == 0 {
            items.remove(at);
        }
        return New::Entry(taken);
    }
    New::Item(items.remove(at))
}

/// Puts `thing` before the place `at`, where an entry joins the block of work
/// there or right before it most of the time.
fn put_in(items: &mut Vec<Item>, at: usize, thing: New, of: &mut Numbers) {
    let at = at.min(items.len());
    let entry = match thing {
        New::Item(item) => return items.insert(at, item),
        New::Entry(entry) => entry,
    };
    if of.chance(80) {
        if let Some(Item::Work { entries, .. }) = items.get_mut(at) {
            let place = of.below(entries.len() + 1);
            return entries.insert(place, entry);
        }
        if let Some(Item::Work { entries, .. }) = at.checked_sub(1).map(|at| &mut items[at]) {
            return entries.push(entry);
        }
    }
    items.insert(
        at,
        Item::Work {
            id: format!("w:{}", entry.id()),
            entries: vec![entry],
        },
    );
}

fn some_settings(of: &mut Numbers) -> Settings {
    let mut settings = of.pick(&Level::ALL).view();
    if of.chance(80) {
        settings.stretches = *of.pick(&Stretches::ALL);
        for kind in Kind::ALL {
            *settings.kind_mut(kind) = KindView {
                show: of.chance(75),
                group: of.chance(65),
                collapse: of.chance(50),
            };
        }
    }
    settings
}

/// Changes the chat's items, or None for a change of something else.
fn changed(does: Doing, items: &[Item], of: &mut Numbers) -> Option<Vec<Item>> {
    let mut items = items.to_vec();
    let id = format!("{:x}", of.next());
    let places = places(&items);
    let place = places.get(of.below(places.len())).copied();
    match does {
        Doing::Append => {
            let end = items.len();
            put_in(&mut items, end, thing(id, of), of);
        }
        Doing::PutIn => {
            let at = of.below(items.len() + 1);
            put_in(&mut items, at, thing(id, of), of);
        }
        Doing::OlderPage => {
            for n in 0..=of.below(5) {
                put_in(&mut items, 0, thing(format!("{id}-{n}"), of), of);
            }
        }
        Doing::Change | Doing::Swap => {
            let (at, entry) = place?;
            let kind_of = |thing: &New| match thing {
                New::Item(item) => Ok(std::mem::discriminant(item)),
                New::Entry(entry) => Err(std::mem::discriminant(entry)),
            };
            let old = take_out(&mut items, (at, entry));
            let old_id = match &old {
                New::Item(item) => item.id().to_string(),
                New::Entry(entry) => entry.id().to_string(),
            };
            let mut new = thing(old_id.clone(), of);
            // Tries until the new thing is one of the same kind.
            while matches!(does, Doing::Change) && kind_of(&new) != kind_of(&old) {
                new = thing(old_id.clone(), of);
            }
            match (new, entry, items.get_mut(at)) {
                (New::Entry(new), Some(place), Some(Item::Work { entries, .. }))
                    if place <= entries.len() =>
                {
                    entries.insert(place, new);
                }
                (new, ..) => put_in(&mut items, at, new, of),
            }
        }
        Doing::Remove => {
            take_out(&mut items, place?);
        }
        Doing::LetGo => {
            items.drain(..of.below(items.len() + 1));
        }
        Doing::Move => {
            let thing = take_out(&mut items, place?);
            let at = of.below(items.len() + 1);
            put_in(&mut items, at, thing, of);
        }
        Doing::Break => {
            let works: Vec<usize> = (0..items.len())
                .filter(|at| matches!(items[*at], Item::Work { .. }))
                .collect();
            let at = *works.get(of.below(works.len()))?;
            let (before, after) = items.split_at_mut(at + 1);
            let Item::Work { entries, .. } = &mut before[at] else {
                return None;
            };
            if let Some(Item::Work { entries: more, .. }) = after.first_mut() {
                entries.append(more);
                items.remove(at + 1);
            } else {
                let more = entries.split_off(of.below(entries.len() + 1));
                items.insert(
                    at + 1,
                    Item::Work {
                        id: format!("w:{id}"),
                        entries: more,
                    },
                );
            }
        }
        _ => return None,
    }
    Some(items)
}

fn summary(pin: &str) -> serde_json::Value {
    match pin {
        "read-view" => json!([{"kind": "read", "verb": "Read", "now": "Reading",
            "one": "file", "many": "files", "same": "path"}]),
        "flow-view" => json!([
            {"kind": "housekeeping", "verb": "Checked flows", "now": "Checking flows",
             "when": {"field": "action", "is": ["list"]}},
            {"kind": "edit", "verb": "Changed", "now": "Changing", "one": "flow",
             "many": "flows", "same": "flow", "when": {"field": "action", "is": "enable"}}]),
        _ => json!([{"kind": "message", "verb": "Sent", "now": "Sending"}]),
    }
}

/// Facts of some calls or of one view arrive, together or alone.
fn learn(bench: &mut Bench, does: Doing, of: &mut Numbers) -> Touched {
    if let Doing::View = does {
        let pin = *of.pick(&PINS);
        if of.chance(80) {
            bench.facts.summaries.insert(pin.into(), summary(pin));
        } else {
            bench.facts.summaries.remove(pin);
        }
        return bench.parts.views([pin], &bench.facts);
    }
    let calls: Vec<String> = (0..1 + of.below(6))
        .map(|_| format!("call-{}", of.below(12)))
        .collect();
    for call in &calls {
        let record = json!({
            "path": of.pick(&["a.rs", "b.rs", "c.rs"]),
            "action": of.pick(&["list", "enable"]),
            "flow": of.pick(&["one", "two"]),
        });
        let held = if of.chance(70) {
            &mut bench.facts.records
        } else {
            &mut bench.facts.starts
        };
        held.insert(call.clone(), record);
    }
    let calls = calls.iter().map(String::as_str);
    bench.parts.records(calls, &bench.facts)
}

fn change(bench: &mut Bench, (does, seed): Op) -> Result<(), String> {
    let of = &mut Numbers(seed);
    // Whether a part is said to be open is a guess an app can get wrong, so
    // it must decide nothing but how much is gone over.
    let (salt, percent) = (of.next(), *of.pick(&[0, 10, 50, 100]));
    let open_by = move |key: &str| {
        let sum = key
            .bytes()
            .fold(salt, |sum, byte| sum.wrapping_mul(31) ^ u64::from(byte));
        Numbers(sum).chance(percent)
    };
    match does {
        Doing::Records | Doing::View => {
            let touched = learn(bench, does, of);
            bench.update(&touched)?;
        }
        Doing::Open => {
            let nth = of.below(bench.views.len());
            let rows = bench.views[nth].view.rows();
            let mut keys: Vec<Arc<str>> = rows
                .filter(|row| matches!(row.what, What::Line { .. }))
                .map(|row| row.key.clone())
                .collect();
            let places = places(&bench.items);
            if let Some(place) = places.get(of.below(places.len())) {
                let id = id_at(&bench.items, *place);
                keys.push(fold::stretch_key(id).into());
            }
            if !keys.is_empty() {
                let key = of.pick(&keys).clone();
                let open = of.chance(50);
                bench.set(nth, ViewChange::Opened { key, open })?;
                if of.chance(30) {
                    let chosen = bench.views[nth].view.chosen().keys().cloned();
                    let mut some: Vec<Arc<str>> = chosen.collect();
                    some.sort();
                    some.retain(|_| of.chance(50));
                    bench.set(nth, ViewChange::Forgotten(some))?;
                }
            }
        }
        Doing::Work => {
            let working = of.chance(60);
            if of.chance(30)
                && let Some(items) = changed(Doing::Append, &bench.items, of)
            {
                bench.works_from_now(working);
                let touched = bench.take(items, &open_by);
                bench.update(&touched)?;
            } else if of.chance(50) {
                bench.set_all(&ViewChange::Working(working))?;
            } else {
                bench.set(of.below(bench.views.len()), ViewChange::Working(working))?;
            }
        }
        Doing::Level => {
            let nth = of.below(bench.views.len());
            let settings = some_settings(of);
            bench.set(nth, ViewChange::Level(settings))?;
        }
        Doing::Both => {
            let mut touched = bench.parts.records([], &bench.facts);
            for does in [
                *of.pick(&[Doing::Change, Doing::PutIn, Doing::LetGo, Doing::Move]),
                *of.pick(&[
                    Doing::Append,
                    Doing::Remove,
                    Doing::OlderPage,
                    Doing::Records,
                ]),
                Doing::Records,
            ] {
                let later = match changed(does, &bench.items, of) {
                    Some(items) => bench.take(items, &open_by),
                    None => learn(bench, Doing::Records, of),
                };
                touched = touched.and(later);
            }
            bench.update(&touched)?;
        }
        Doing::Longer | Doing::Shorter => {
            let nth = of.below(bench.views.len());
            let lines = bench.views[nth].view.lines();
            let Some((line, parts)) = lines.get(of.below(lines.len())) else {
                return Ok(());
            };
            let (key, open) = (line.clone(), of.chance(70));
            bench.set(nth, ViewChange::Opened { key, open: true })?;
            if !open {
                let key = line.clone();
                bench.set(nth, ViewChange::Opened { key, open })?;
            }
            // A part of a hand-off is in no place of its own.
            let first = places(&bench.items)
                .into_iter()
                .find(|place| *id_at(&bench.items, *place) == *parts[0]);
            let Some((at, entry)) = first else {
                return Ok(());
            };
            let mut items = bench.items.clone();
            let id = format!("{:x}", of.next());
            if matches!(does, Doing::Longer) {
                // Another one of the first part goes where that one went.
                let mut twin = items[at].clone();
                match (&mut twin, entry, &mut items[at]) {
                    (Item::Work { entries, .. }, Some(entry), Item::Work { entries: held, .. }) => {
                        let mut twin = entries.swap_remove(entry);
                        match &mut twin {
                            Entry::Call(call) => call.id = id,
                            Entry::Reasoning(reasoning) => reasoning.id = id,
                            Entry::Notice(notice) => notice.id = id,
                        }
                        held.insert(entry, twin);
                    }
                    (
                        Item::Commentary { id: own, .. }
                        | Item::Message(Arrival { id: own, .. })
                        | Item::Arrivals(Arrivals { id: own, .. }),
                        ..,
                    ) => {
                        *own = id;
                        items.insert(at, twin);
                    }
                    _ => return Ok(()),
                }
            } else {
                if let (Some(entry), Item::Work { entries, .. }) = (entry, &mut items[at]) {
                    entries.drain(..=entry);
                }
                items.drain(..at + usize::from(entry.is_none()));
            }
            let touched = bench.take(items, &open_by);
            let own = bench.views[nth].view.chosen().clone();
            let changes = bench.changes(&touched)?;
            let on = goes_on(&changes[nth]);
            let longer = matches!(does, Doing::Longer);
            if longer && (on.len() != 1 || on[0].1 != *line) {
                return Err(format!("{line} should go on, alone: {on:?}"));
            }
            for (key, was) in on.iter().filter(|(_, was)| was == line) {
                let open = own.get(key).unwrap_or(&open);
                if bench.views[nth].view.chosen().get(key) != Some(open) {
                    return Err(format!("{was} went on as {key} and stands otherwise"));
                }
            }
        }
        Doing::Missed => {
            for (does, told) in [(Doing::PutIn, false), (Doing::Append, true)] {
                if let Some(items) = changed(does, &bench.items, of) {
                    let touched = bench.take(items, &open_by);
                    if told {
                        bench.update(&touched)?;
                    }
                }
            }
        }
        _ => {
            if let Some(items) = changed(does, &bench.items, of) {
                let touched = bench.take(items, &open_by);
                bench.update(&touched)?;
            }
        }
    }
    Ok(())
}

fn ops(seed: u64, of: &mut Numbers) -> Vec<Op> {
    let mut ops: Vec<Op> = (0..12 + of.below(16))
        .map(|_| (*of.pick(&DOES), of.next()))
        .collect();
    if seed.is_multiple_of(16) {
        let at = of.below(ops.len());
        ops[at].0 = Doing::Missed;
    }
    ops
}

/// Plays a chat and says what went wrong, a panic too.
fn play(seed: u64, ops: &[Op]) -> Result<(), String> {
    let mut bench = {
        let of = &mut Numbers(seed);
        let hand_made = (0..3).map(|_| some_settings(of)).collect::<Vec<_>>();
        Bench::new(Level::ALL.into_iter().map(Level::view).chain(hand_made))
    };
    let mut at = 0;
    catch_unwind(AssertUnwindSafe(|| {
        bench.set_all(&ViewChange::Working(false))?;
        for op in ops {
            change(&mut bench, *op).map_err(|error| format!("change {at}: {error}"))?;
            at += 1;
        }
        Ok(())
    }))
    .unwrap_or_else(|panic| {
        let words = panic
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied());
        Err(format!("change {at} panicked: {}", words.unwrap_or("?")))
    })
}

/// Leaves out changes for as long as the chat still goes wrong.
fn shortest(seed: u64, mut ops: Vec<Op>) -> Vec<Op> {
    let mut at = 0;
    while at < ops.len() {
        let mut fewer = ops.clone();
        fewer.remove(at);
        if play(seed, &fewer).is_err() {
            ops = fewer;
            at = 0;
        } else {
            at += 1;
        }
    }
    ops
}

const CHATS: u64 = 10_000;

#[test]
fn made_up_chats_have_the_rows_made_from_the_top_after_every_change() {
    let threads = 6;
    std::thread::scope(|scope| {
        for first in 0..threads {
            scope.spawn(move || {
                for seed in (first..CHATS).step_by(threads as usize) {
                    let ops = ops(seed, &mut Numbers(!seed));
                    if play(seed, &ops).is_err() {
                        let ops = shortest(seed, ops);
                        let error = play(seed, &ops).unwrap_err();
                        panic!("seed {seed}, a shortest list that fails: {ops:x?}\n{error}");
                    }
                }
            });
        }
    });
}

// Ids are made to be unique. Should two parts have one anyway, both show, as
// they do in the rows made from the top.
#[test]
fn two_parts_with_one_id_both_show() {
    let of = &mut Numbers(7);
    let mut bench = Bench::new(all_settings());
    let twice = |id: &str, of: &mut Numbers| Item::Work {
        id: "w".into(),
        entries: vec![call(id.into(), of), call(id.into(), of)],
    };
    let user = |of: &mut Numbers| loop {
        if let New::Item(item @ Item::User(_)) = thing("same".into(), of) {
            return item;
        }
    };
    for items in [
        vec![twice("same", of)],
        vec![user(of), twice("same", of), user(of)],
        vec![twice("other", of), user(of), twice("same", of)],
        vec![twice("same", of), twice("same", of)],
        vec![],
    ] {
        let touched = bench.take(items, &|_| false);
        bench.update(&touched).unwrap();
    }
}

// Parts can come at the same place more often than the numbers between two
// others last.
#[test]
fn a_place_that_runs_out_of_numbers_is_numbered_anew() {
    let of = &mut Numbers(3);
    let mut bench = Bench::new(all_settings());
    let mut items = vec![limits::work(vec![
        limits::call("first", true),
        limits::call("mark", true),
    ])];
    bench.set_all(&ViewChange::Working(false)).unwrap();
    let touched = bench.take(items.clone(), &|_| false);
    bench.update(&touched).unwrap();
    bench.set_all(&ViewChange::Working(true)).unwrap();
    items.push(limits::work(vec![limits::call("after", true)]));
    let mut anew = 0;
    for n in 0..60 {
        let entry = Item::Work {
            id: format!("w{n}"),
            entries: vec![call(format!("c{n}"), of)],
        };
        items.insert(items.len().min(1), entry);
        let touched = bench.take(items.clone(), &|_| false);
        anew += usize::from(touched.all);
        bench.update(&touched).unwrap();
    }
    assert!((1..=4).contains(&anew), "{anew}");
    let view = &bench.views[Level::ALL
        .iter()
        .position(|level| *level == Level::Activity)
        .unwrap()]
    .view;
    assert_eq!(
        &*view.row_of(&bench.parts, "mark").unwrap().key,
        "run:first"
    );
    assert_eq!(&*view.row_of(&bench.parts, "after").unwrap().key, "after");
}
