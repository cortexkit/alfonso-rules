//! How much one change costs: how many parts are gone over and how many rows
//! are named, never how long it takes. The numbers must be the same however
//! long the chat is.

use serde_json::json;

use super::*;
use crate::rows::items::{Call, Pinned, Reasoning, Said, Sign, Trailing, User};

/// How many messages the chats have.
const SIZES: [usize; 2] = [100, 10_000];

/// Parts gone over, and rows named.
type Count = (usize, usize);

pub(super) fn call(id: &str, done: bool) -> Entry {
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
        trailing: (!done).then_some(Trailing::Running { elapsed: None }),
        body: None,
        preview: None,
        took: String::new(),
        tokens: None,
        at: 1_000,
        end: if done { 9_000 } else { 0 },
        sum: None,
        doing: None,
        resumed: None,
        pinned: Some(Arc::new(Pinned {
            tool: "read".into(),
            key: id.into(),
            pin: "view".into(),
        })),
    })
}

fn thought(id: &str, text: &str) -> Entry {
    Entry::Reasoning(Reasoning {
        id: id.into(),
        text: text.into(),
        dropped: None,
    })
}

pub(super) fn work(entries: Vec<Entry>) -> Item {
    Item::Work {
        id: format!("w:{}", entries[0].id()),
        entries,
    }
}

pub(super) fn user(id: &str) -> Item {
    Item::User(User {
        id: id.into(),
        text: id.into(),
        quote: None,
        changed_by: Vec::new(),
        about: None,
        photos: 0,
        files: Vec::new(),
        sending: None,
        time: String::new(),
    })
}

pub(super) fn reply(id: &str, text: &str) -> Item {
    Item::Reply(Said {
        id: id.into(),
        markdown: text.into(),
        rich: None,
        quote: None,
        about: None,
        time: String::new(),
    })
}

/// `count` messages: the person's, the Fonso's four calls, its answer, and
/// the next. `name` keeps the ids of two pages apart.
pub(super) fn messages(name: &str, count: usize) -> Vec<Item> {
    (0..count)
        .map(|n| match n % 3 {
            0 => user(&format!("{name}-u{n}")),
            1 => work(
                (0..4)
                    .map(|c| call(&format!("{name}-c{n}-{c}"), true))
                    .collect(),
            ),
            _ => reply(&format!("{name}-r{n}"), "Done."),
        })
        .collect()
}

/// A chat of `size` messages under the settings of a level, and in it the
/// reply being written: `calls` calls, the last one still running.
struct Case {
    bench: Bench,
    before: Vec<Item>,
    reply: Vec<Entry>,
}

impl Case {
    fn new(level: Level, size: usize, calls: usize) -> Self {
        let mut bench = Bench::new([level.view()]);
        // The short chat is changed in the same ways and checked.
        bench.checks = size <= 1_000;
        bench.facts.summaries.insert(
            "view".into(),
            json!([{"kind": "command", "verb": "Read", "now": "Reading",
                "one": "file", "many": "files", "same": "path",
                "when": {"field": "done", "is": true}}]),
        );
        bench.set_all(&ViewChange::Working(true)).unwrap();
        let mut before = messages("m", size - size % 3);
        before.push(user("asks"));
        let reply = (1..=calls)
            .map(|n| call(&format!("call-{n}"), n < calls))
            .collect();
        let mut case = Self {
            bench,
            before,
            reply,
        };
        case.take(Vec::new());
        case
    }

    /// Hands the chat in with `after` behind the reply. What runs is open,
    /// and so is the part with the id "written".
    fn take(&mut self, after: Vec<Item>) -> Count {
        let mut items = self.before.clone();
        items.extend((!self.reply.is_empty()).then(|| work(self.reply.clone())));
        items.extend(after);
        let running = self.reply.iter().find_map(|entry| match entry {
            Entry::Call(call) if call.trailing.is_some() => Some(call.id.clone()),
            _ => None,
        });
        let open = |key: &str| key == "written" || running.as_deref() == Some(key);
        let touched = self.bench.take(items, &open);
        self.bench.update(&touched).unwrap()[0]
    }

    fn end_calls(&mut self) {
        for entry in &mut self.reply {
            if let Entry::Call(call) = entry
                && call.trailing.take().is_some()
            {
                call.end = 20_000;
            }
        }
    }

    fn learn(&mut self, calls: &[String]) -> Count {
        for call in calls {
            let record = json!({"path": format!("{call}.rs"), "done": true});
            self.bench.facts.records.insert(call.clone(), record);
        }
        let calls = calls.iter().map(String::as_str);
        let touched = self.bench.parts.records(calls, &self.bench.facts);
        self.bench.update(&touched).unwrap()[0]
    }

    fn open(&mut self, line: &str, open: bool) -> Count {
        let key = line.into();
        self.bench.set(0, ViewChange::Opened { key, open }).unwrap()
    }
}

/// Holds what `change` costs in a chat of either size to `limit`.
fn holds(
    name: &str,
    level: Level,
    calls: usize,
    limit: Count,
    change: impl Fn(&mut Case) -> Count,
) {
    for size in SIZES {
        let mut case = Case::new(level, size, calls);
        let count = change(&mut case);
        assert_eq!(
            count, limit,
            "{name} in a chat of {size} messages, a reply of {calls} calls: (parts, rows)"
        );
    }
}

/// How many calls the reply has: a few, and very many.
const REPLIES: [usize; 2] = [5, 400];

#[test]
fn new_work_below_a_marked_line_costs_only_the_new_part() {
    for calls in REPLIES {
        let mut bench = Bench::new([Level::Activity.view()]);
        bench.set(0, ViewChange::Working(false)).unwrap();
        let mut entries: Vec<_> = (0..calls).map(|n| call(&format!("c{n}"), true)).collect();
        // Even a part expected to change needn't be read for work below the mark.
        let touched = bench.take(vec![work(entries.clone())], &|key| key == "c0");
        bench.update(&touched).unwrap();
        bench.set(0, ViewChange::Working(true)).unwrap();
        let summary = |bench: &Bench| {
            let What::Line {
                summary,
                open: false,
            } = &bench.views[0].view.rows().next().unwrap().what
            else {
                panic!("the line stays shut")
            };
            summary.clone()
        };
        let before = summary(&bench);
        entries.push(call("new", true));
        let touched = bench.take(vec![work(entries)], &|key| key == "c0");
        assert_eq!(bench.update(&touched).unwrap(), [(1, 1)]);
        assert!(Arc::ptr_eq(&before, &summary(&bench)));
    }
}

#[test]
fn one_more_word_costs_its_own_row() {
    for calls in REPLIES {
        for level in [Level::Work, Level::Everything] {
            holds("a word of thinking", level, calls, (1, 1), |case| {
                case.end_calls();
                case.reply.push(thought("written", "One"));
                case.take(Vec::new());
                case.reply.pop();
                case.reply.push(thought("written", "One more"));
                case.take(Vec::new())
            });
        }
        for level in Level::ALL {
            holds("a word of the answer", level, calls, (1, 1), |case| {
                case.end_calls();
                case.take(vec![reply("written", "One")]);
                case.take(vec![reply("written", "One more")])
            });
        }
    }
}

// The answer stands, and work that this level hides goes on behind it.
#[test]
fn a_part_that_is_hidden_costs_itself_and_no_row() {
    for calls in REPLIES {
        holds(
            "a hidden call",
            Level::Conversation,
            calls,
            (2, 0),
            |case| {
                case.end_calls();
                case.reply.push(call("next", false));
                // The one that ran, which is settled now, and the new one.
                case.take(Vec::new())
            },
        );
        // Nor does what is hidden behind a message count when it changes.
        holds(
            "a message before hidden calls",
            Level::Conversation,
            calls,
            (1, 1),
            |case| {
                let last = case.before.len() - 1;
                let Item::User(asks) = &mut case.before[last] else {
                    unreachable!()
                };
                asks.text = "Another question".into();
                case.take(Vec::new())
            },
        );
    }
}

#[test]
fn a_new_message_costs_its_parts() {
    for calls in REPLIES {
        holds("a new message", Level::Work, calls, (1, 1), |case| {
            case.end_calls();
            case.take(Vec::new());
            case.take(vec![user("new")])
        });
    }
}

#[test]
fn a_call_that_ends_costs_what_follows_the_first_open_part() {
    for calls in REPLIES {
        holds("the last call ends", Level::Work, calls, (1, 2), |case| {
            case.end_calls();
            case.take(Vec::new())
        });
        holds(
            "a call before two others ends",
            Level::Work,
            calls,
            (3, 2),
            |case| {
                case.reply.push(thought("t1", "While it runs"));
                case.reply.push(call("next", true));
                case.take(Vec::new());
                case.end_calls();
                case.take(Vec::new())
            },
        );
    }
}

#[test]
fn a_record_of_an_old_call_costs_its_stretch() {
    // The call's own row is named where it shows, since it draws its record.
    for (level, opened, rows) in [
        (Level::Work, false, 1),
        (Level::Work, true, 2),
        (Level::Everything, false, 1),
    ] {
        holds("a record", level, 400, (4, rows), |case| {
            if opened {
                case.open("run:m-c1-0", true);
            }
            case.learn(&["m-c1-2".into()])
        });
    }
}

#[test]
fn the_records_of_a_whole_reply_cost_one_run_over_it() {
    for calls in REPLIES {
        let rows = calls + 1;
        holds("all records", Level::Work, calls, (calls, rows), |case| {
            let keys: Vec<String> = (1..=calls).map(|n| format!("call-{n}")).collect();
            case.learn(&keys)
        });
    }
    // Records of calls far apart cost their stretches, and nothing between.
    holds("records far apart", Level::Activity, 400, (8, 2), |case| {
        let last = case.before.len() - 3;
        case.learn(&["m-c1-0".into(), format!("m-c{last}-3")])
    });
}

#[test]
fn an_older_page_costs_its_parts() {
    // 50 messages, 17 of them four calls each.
    for (level, rows) in [
        (Level::Activity, 50),
        (Level::Everything, 33 + 17 * 4),
        (Level::Conversation, 33),
    ] {
        holds("an older page", level, 400, (33 + 17 * 4, rows), |case| {
            let mut before = messages("older", 50);
            before.append(&mut case.before);
            case.before = before;
            case.take(Vec::new())
        });
    }
}

#[test]
fn an_older_page_that_ends_in_the_first_stretch_costs_that_stretch_too() {
    holds(
        "part of a stretch",
        Level::Activity,
        400,
        (2 + 4 + 4, 3),
        |case| {
            case.before.remove(0);
            case.take(Vec::new());
            // The stretch has another first call, and so another key: its line
            // goes on under it, after two new messages.
            let page = [
                user("older"),
                reply("answer", "Yes."),
                work(calls_of("older")),
            ];
            case.before.splice(0..0, page);
            case.take(Vec::new())
        },
    );
}

fn calls_of(name: &str) -> Vec<Entry> {
    (0..4).map(|n| call(&format!("{name}-{n}"), true)).collect()
}

#[test]
fn letting_old_messages_go_costs_the_stretch_after_the_cut() {
    // One call of the first stretch goes with the message before it: the
    // line goes on for the other three.
    holds("a cut", Level::Activity, 400, (3, 2), |case| {
        case.before.remove(0);
        let Item::Work { entries, .. } = &mut case.before[0] else {
            unreachable!()
        };
        entries.remove(0);
        case.take(Vec::new())
    });
    holds(
        "a cut between messages",
        Level::Activity,
        400,
        (0, 3),
        |case| {
            case.before.drain(..3);
            case.take(Vec::new())
        },
    );
}

#[test]
fn a_new_stretch_costs_itself_and_shuts_the_one_before() {
    for calls in REPLIES {
        // The rows of the calls go and their line changes; the new stretch
        // has a line and a call.
        let rows = calls + 1 + 2;
        holds("a new stretch", Level::Work, calls, (1, rows), |case| {
            case.end_calls();
            let said = reply("said", "Now the tests.");
            case.take(vec![said.clone()]);
            case.take(vec![said, work(vec![call("new", false)])])
        });
        holds("a new stretch", Level::Everything, calls, (1, 1), |case| {
            case.end_calls();
            let said = reply("said", "Now the tests.");
            case.take(vec![said.clone()]);
            case.take(vec![said, work(vec![call("new", false)])])
        });
    }
}

#[test]
fn opening_a_fold_and_a_turns_end_go_over_no_part() {
    for calls in REPLIES {
        let rows = calls + 1;
        holds("the reply shut", Level::Work, calls, (0, rows), |case| {
            case.open("run:call-1", false)
        });
        holds("the reply opened", Level::Work, calls, (0, rows), |case| {
            case.open("run:call-1", false);
            case.open("run:call-1", true)
        });
        // The line that says the Fonso works goes, and the room under the last
        // row takes its place. The stretch it worked in stays as it is.
        holds("a turn's end", Level::Activity, calls, (0, 2), |case| {
            case.bench.set(0, ViewChange::Working(false)).unwrap()
        });
    }
    holds("an old fold", Level::Activity, 400, (0, 5), |case| {
        case.open("run:m-c1-0", true)
    });
}

#[test]
fn an_open_stretch_that_goes_on_costs_that_stretch() {
    // The line under its new key, and the rows under it, which name it.
    holds(
        "made longer",
        Level::Activity,
        400,
        (1 + 4, 1 + 5),
        |case| {
            case.before.remove(0);
            case.take(Vec::new());
            case.open("run:m-c1-0", true);
            case.before.insert(0, work(vec![call("older", true)]));
            case.take(Vec::new())
        },
    );
    // The message before it goes, and its first call.
    holds(
        "made shorter",
        Level::Activity,
        400,
        (3, 2 + 1 + 3),
        |case| {
            case.open("run:m-c1-0", true);
            case.before.remove(0);
            let Item::Work { entries, .. } = &mut case.before[0] else {
                unreachable!()
            };
            entries.remove(0);
            case.take(Vec::new())
        },
    );
}

// Each new part comes between the last one and the message, at the same place
// again and again. That never makes the whole chat's places new.
#[test]
fn a_reply_that_grows_above_a_waiting_message_costs_its_end() {
    for size in SIZES {
        let mut case = Case::new(Level::Work, size, 1);
        case.take(vec![user("waits")]);
        for n in 2..=200 {
            case.end_calls();
            case.reply.push(call(&format!("call-{n}"), false));
            let (parts, _) = case.take(vec![user("waits")]);
            assert_eq!(parts, 2, "call {n} in a chat of {size} messages");
        }
    }
}
