use super::*;
use crate::chat_levels::Level;
use crate::rows::items::{
    Arrival, Arrivals, Call, Notice, Party, Reasoning, Said, Sign, Sum, User,
};

fn call(id: &str, group: Kind, sum: Option<Sum>) -> Entry {
    Entry::Call(Call {
        id: id.into(),
        group,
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
        at: 0,
        end: 0,
        sum,
        doing: None,
        resumed: None,
        pinned: None,
    })
}

fn read(id: &str, path: &str) -> Entry {
    call(
        id,
        Kind::Reads,
        Some(Sum {
            key: "read".into(),
            did: super::super::tools::Did::ReadFiles,
            once: false,
            thing: Some(path.into()),
        }),
    )
}

fn ran(id: &str) -> Entry {
    call(
        id,
        Kind::Shell,
        Some(Sum {
            key: "bash".into(),
            did: super::super::tools::Did::RunCommands,
            once: false,
            thing: None,
        }),
    )
}

fn verb_only(id: &str, group: Kind, key: &str, verb: &str, once: bool) -> Entry {
    call(
        id,
        group,
        Some(Sum {
            key: key.into(),
            did: match key {
                "stamp" => super::super::tools::Did::OutputsStamp,
                "board" => super::super::tools::Did::BoardUpdate,
                "web" => super::super::tools::Did::SearchWeb,
                _ => super::super::tools::Did::TestOnly(verb.into()),
            },
            once,
            thing: None,
        }),
    )
}

fn thinking(id: &str) -> Entry {
    Entry::Reasoning(Reasoning {
        id: id.into(),
        text: "…".into(),
        dropped: None,
    })
}

fn notice(id: &str) -> Entry {
    Entry::Notice(Notice {
        whole: "".into(),
        time: String::new(),
        woke: None,
        id: id.into(),
        from: "Magic Context".into(),
        text: "Context 41% full".into(),
    })
}

fn work(id: &str, entries: Vec<Entry>) -> Item {
    Item::Work {
        id: id.into(),
        entries,
    }
}

fn user(id: &str) -> Item {
    Item::User(User {
        id: id.into(),
        text: "Hello".into(),
        quote: None,
        changed_by: Vec::new(),
        about: None,
        photos: 0,
        files: Vec::new(),
        sending: None,
        time: String::new(),
    })
}

fn said(id: &str) -> Item {
    Item::Said(Said {
        id: id.into(),
        markdown: "Done.".into(),
        rich: None,
        quote: None,
        about: None,
        time: String::new(),
    })
}

fn pm(id: &str) -> Item {
    Item::Message(arrival(id))
}

fn arrival(id: &str) -> Arrival {
    Arrival {
        reading: Default::default(),
        id: id.into(),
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
    }
}

fn arrived(id: &str, rows: usize) -> Item {
    Item::Arrivals(Arrivals {
        id: id.into(),
        delivery: None,
        rows: (0..rows).map(|n| arrival(&format!("{id}-{n}"))).collect(),
    })
}

fn atoms(items: &[Item]) -> Vec<Atom<'_>> {
    items
        .iter()
        .flat_map(|item| match item {
            Item::Work { entries, .. } => entries.iter().map(Atom::Entry).collect::<Vec<_>>(),
            other => vec![Atom::Item(other)],
        })
        .collect()
}

#[test]
fn a_stretchs_line_counts_each_thing_once_in_the_order_kinds_first_happened() {
    let items = [
        work(
            "w",
            vec![
                read("r1", "a.rs"),
                ran("b1"),
                read("r2", "a.rs"),
                read("r3", "b.rs"),
                ran("b2"),
                ran("b3"),
            ],
        ),
        pm("m1"),
        pm("m2"),
        arrived("in", 3),
    ];
    // One file read twice is one file.
    assert_eq!(
        summed(&atoms(&items)).phrases,
        ["Read 2 files", "Ran 3 commands", "Sent 2 PMs", "3 arrived"]
    );
}

#[test]
fn a_kind_with_no_noun_is_said_by_its_verb_with_how_many_times() {
    let items = [work(
        "w",
        vec![
            verb_only(
                "s1",
                Kind::Housekeeping,
                "stamp",
                "Stamped old outputs",
                true,
            ),
            verb_only(
                "s2",
                Kind::Housekeeping,
                "stamp",
                "Stamped old outputs",
                true,
            ),
            verb_only(
                "b1",
                Kind::Housekeeping,
                "board",
                "Updated the board",
                false,
            ),
            verb_only(
                "b2",
                Kind::Housekeeping,
                "board",
                "Updated the board",
                false,
            ),
            verb_only("w1", Kind::Other, "web", "Searched the web", false),
            call("x", Kind::Other, None),
        ],
    )];
    assert_eq!(
        summed(&atoms(&items)).phrases,
        [
            "Stamped old outputs",
            "Updated the board 2 times",
            "Searched the web",
            "Made 1 call"
        ]
    );
}

#[test]
fn a_line_names_four_kinds_and_says_how_many_more() {
    let entries = (0..6)
        .map(|n| {
            verb_only(
                &format!("c{n}"),
                Kind::Other,
                &format!("k{n}"),
                &format!("Did {n}"),
                false,
            )
        })
        .collect();
    let items = [work("w", entries)];
    assert_eq!(
        summed(&atoms(&items)).phrases,
        ["Did 0", "Did 1", "Did 2", "Did 3", "and 2 more"]
    );
}

#[test]
fn a_stretch_that_only_thought_says_so_and_one_with_nothing_says_nothing() {
    let thought = [work("w", vec![thinking("t")])];
    assert_eq!(summed(&atoms(&thought)).phrases, ["Thought"]);
    let words = [Item::Commentary {
        id: "c".into(),
        text: "Reading both files now.".into(),
    }];
    assert!(summed(&atoms(&words)).phrases.is_empty());
}

#[test]
fn a_stretchs_time_and_cost_come_from_its_calls() {
    let mut first = ran("a");
    let mut second = ran("b");
    let mut gone = ran("c");
    if let (Entry::Call(a), Entry::Call(b), Entry::Call(c)) = (&mut first, &mut second, &mut gone) {
        use crate::context::TokenCount;
        (a.at, a.end, a.tokens) = (
            1_000,
            4_000,
            Some(TokenCount {
                tokens: 1_200,
                estimated: false,
            }),
        );
        (b.at, b.end, b.tokens, b.failed) = (
            5_000,
            66_000,
            Some(TokenCount {
                tokens: 11_300,
                estimated: true,
            }),
            true,
        );
        // A dropped result costs nothing now.
        (c.tokens, c.dropped) = (
            Some(TokenCount {
                tokens: 900,
                estimated: false,
            }),
            true,
        );
    }
    let items = [work("w", vec![first, second, gone])];
    let sum = summed(&atoms(&items));
    assert_eq!(sum.took, "1 m 05 s");
    assert_eq!(sum.long, None);
    let count = sum.tokens.unwrap();
    assert_eq!(count.tokens, 12_500);
    assert!(count.estimated);
    assert_eq!(sum.failed, 1);
    assert_eq!(thousands(count.tokens, Language::English), "12,500");
}

#[test]
fn lengths_of_time_read_in_words() {
    assert_eq!(lasted(840, Language::English), "840 ms");
    assert_eq!(lasted(3_240, Language::English), "3.2 s");
    assert_eq!(lasted(45_400, Language::English), "45 s");
    assert_eq!(lasted(125_000, Language::English), "2 m 05 s");
    // Rounded before it is split: never "1 m 60 s".
    assert_eq!(lasted(119_600, Language::English), "2 m 00 s");
    assert_eq!(lasted(4_800_000, Language::English), "1 h 20 m");
}

fn ids(shown: &[Shown]) -> Vec<String> {
    shown
        .iter()
        .map(|one| match one {
            Shown::Item(item) => item.id().to_string(),
            Shown::Block(block) => block.id.clone(),
            Shown::Stretch(stretch) => format!("{}:{:?}", stretch.id, stretch.how),
            Shown::Now(now) => format!("now:{now:?}"),
        })
        .collect()
}

fn turn() -> Vec<Item> {
    vec![
        user("u1"),
        work("w1", vec![thinking("t1"), read("r1", "a.rs"), notice("n1")]),
        said("s1"),
        user("u2"),
        work("w2", vec![ran("b1")]),
        Item::Commentary {
            id: "c1".into(),
            text: "Now the tests.".into(),
        },
        work(
            "w3",
            vec![
                ran("b2"),
                verb_only(
                    "h1",
                    Kind::Housekeeping,
                    "board",
                    "Updated the board",
                    false,
                ),
            ],
        ),
        said("s2"),
    ]
}

#[test]
fn a_note_before_a_message_without_a_call_has_no_summary_but_is_still_visible() {
    let items = [
        Item::Commentary {
            id: "note".into(),
            text: "Checking the gate.".into(),
        },
        said("answer"),
    ];
    let everything = shown(&items, &Level::Everything.view(), &HashMap::new(), false);
    assert_eq!(ids(&everything), ["note", "answer"]);
    for level in Level::ALL {
        let mut view = level.view();
        let initial = shown(&items, &view, &HashMap::new(), false);
        match level {
            Level::Conversation | Level::Activity => assert_eq!(ids(&initial), ["answer"]),
            Level::Work | Level::Everything => assert_eq!(ids(&initial), ["note", "answer"]),
        }
        view.kind_mut(Kind::Commentary).show = true;
        for group in [true, false] {
            view.kind_mut(Kind::Commentary).group = group;
            let live = shown(&items[..1], &view, &HashMap::new(), true);
            assert!(matches!(
                live.as_slice(),
                [Shown::Item(Item::Commentary { .. }), Shown::Now(_)]
            ));
            let settled = shown(&items, &view, &HashMap::new(), false);
            assert_eq!(ids(&settled), ["note", "answer"]);
        }
    }
}

#[test]
fn conversation_shows_messages_alone() {
    let mut items = turn();
    items.push(Item::AskReply(crate::rows::items::AskReplyCard {
        id: "clarification".into(),
        ask: Some("question".into()),
        place: Default::default(),
        earlier: None,
    }));
    let activity = shown(&items, &Level::Activity.view(), &HashMap::new(), false);
    assert!(ids(&activity).iter().any(|id| id == "clarification"));
    let shown = shown(&items, &Level::Conversation.view(), &HashMap::new(), false);
    assert_eq!(ids(&shown), ["u1", "s1", "u2", "s2"]);
}

#[test]
fn activity_shows_one_line_for_each_stretch_and_a_press_opens_it() {
    let items = turn();
    let view = Level::Activity.view();
    let shut = shown(&items, &view, &HashMap::new(), false);
    // Commentary doesn't show at this level, so it ends nothing: the
    // calls on either side of it are one stretch.
    assert_eq!(
        ids(&shut),
        ["u1", "run:r1:Line", "s1", "u2", "run:b1:Line", "s2"]
    );
    let Shown::Stretch(second) = &shut[4] else {
        panic!("the fifth thing is a stretch")
    };
    assert_eq!(second.summary.phrases, ["Ran 2 commands"]);
    assert!(second.newest);
    let opened = HashMap::from([("run:r1".to_string(), true)]);
    let open = shown(&items, &view, &opened, false);
    assert_eq!(ids(&open)[1], "run:r1:Open");
}

#[test]
fn work_notes_stay_between_calls_even_after_a_later_stretch_begins() {
    let items = turn();
    for level in Level::ALL {
        let mut view = level.view();
        view.kind_mut(Kind::Commentary).show = true;
        let notes = shown(&items, &view, &HashMap::new(), false);
        let ids = ids(&notes);
        let at = ids.iter().position(|id| id == "c1").expect("work note");
        if level == Level::Conversation {
            assert_eq!(ids, ["u1", "s1", "u2", "c1", "s2"]);
        } else {
            assert!(ids[at - 1].starts_with("run:b1:"));
            assert!(ids[at + 1].starts_with("run:b2:"));
        }
    }
}

#[test]
fn work_can_still_group_notes_and_leave_housekeeping_out() {
    let items = turn();
    let mut view = Level::Work.view();
    view.kind_mut(Kind::Commentary).group = true;
    let shown = shown(&items, &view, &HashMap::new(), false);
    assert_eq!(
        ids(&shown),
        ["u1", "run:t1:Line", "s1", "u2", "run:b1:Open", "s2"]
    );
    let Shown::Stretch(newest) = &shown[4] else {
        panic!("the fifth thing is a stretch")
    };
    // Commentary shows here and is folded in, between two blocks.
    let parts: Vec<String> = newest
        .parts
        .iter()
        .map(|part| match part {
            Part::Block(block) => block
                .entries
                .iter()
                .map(|entry| entry.id())
                .collect::<Vec<_>>()
                .join("+"),
            Part::Item(item) => item.id().to_string(),
        })
        .collect();
    assert_eq!(parts, ["b1", "c1", "b2"]);
}

// A press on an open stretch's line shuts it, the newest one too, and
// it stays shut. Where every stretch is shown in full there is no line
// to press, so nothing the person chose earlier changes that.
#[test]
fn a_stretch_stands_as_the_person_last_left_it() {
    let items = turn();
    let chosen = HashMap::from([("run:b1".to_string(), false), ("run:t1".to_string(), true)]);
    let work = shown(&items, &Level::Work.view(), &chosen, false);
    assert_eq!(
        ids(&work),
        [
            "u1",
            "run:t1:Open",
            "s1",
            "u2",
            "run:b1:Line",
            "c1",
            "run:b2:Open",
            "s2"
        ]
    );
    let everything = shown(&items, &Level::Everything.view(), &chosen, false);
    assert!(
        everything
            .iter()
            .all(|one| !matches!(one, Shown::Stretch(stretch) if stretch.how != How::Full))
    );
}

#[test]
fn everything_shows_every_stretch_in_full_with_what_came_with_results() {
    let items = turn();
    let shown = shown(&items, &Level::Everything.view(), &HashMap::new(), false);
    assert_eq!(
        ids(&shown),
        [
            "u1",
            "run:t1:Full",
            "s1",
            "u2",
            "run:b1:Full",
            "c1",
            "run:b2:Full",
            "s2"
        ]
    );
    let Shown::Stretch(first) = &shown[1] else {
        panic!("the second thing is a stretch")
    };
    let Part::Block(block) = &first.parts[0] else {
        panic!("the stretch starts with a block")
    };
    let entries: Vec<&str> = block.entries.iter().map(|entry| entry.id()).collect();
    assert_eq!(entries, ["t1", "r1", "n1"]);
}

#[test]
fn conversation_shows_enabled_messages_even_with_group_saved_on() {
    let items = [said("before"), pm("out"), arrived("in", 1), said("after")];
    let mut view = Level::Conversation.view();
    let choices = HashMap::new();
    assert_eq!(
        ids(&shown(&items, &view, &choices, false)),
        ["before", "after"]
    );
    view.kind_mut(Kind::Sent).show = true;
    for collapse in [true, false] {
        view.kind_mut(Kind::Sent).collapse = collapse;
        assert_eq!(
            ids(&shown(&items, &view, &choices, false)),
            ["before", "out", "after"]
        );
    }
    view.kind_mut(Kind::Arrivals).show = true;
    assert_eq!(
        ids(&shown(&items, &view, &choices, false)),
        ["before", "out", "in", "after"]
    );
    view.stretches = Stretches::Collapsed;
    assert_eq!(
        ids(&shown(&items, &view, &choices, false)),
        ["before", "run:out:Line", "after"]
    );
}

#[test]
fn hidden_stretches_keep_shown_calls_with_their_own_result_notices() {
    let items = [work(
        "w",
        vec![
            ran("hidden"),
            notice("not-shown"),
            thinking("thought"),
            read("read", "a.rs"),
            notice("attached"),
        ],
    )];
    let mut view = Level::Conversation.view();
    for kind in [Kind::Thinking, Kind::Reads, Kind::Rides] {
        view.kind_mut(kind).show = true;
    }
    let rows = shown(&items, &view, &HashMap::new(), false);
    let [Shown::Block(block)] = rows.as_slice() else {
        panic!("expected one visible block")
    };
    assert_eq!(
        block.entries.iter().map(|e| e.id()).collect::<Vec<_>>(),
        ["thought", "read", "attached"]
    );
}

#[test]
fn what_came_with_a_result_goes_where_its_call_goes() {
    let items = [work(
        "w",
        vec![
            verb_only(
                "h1",
                Kind::Housekeeping,
                "board",
                "Updated the board",
                false,
            ),
            notice("n-hidden"),
            read("r1", "a.rs"),
            notice("n-shown"),
        ],
    )];
    // Housekeeping doesn't show at the Work level, so the notice that
    // came with its result doesn't either.
    let mut view = Level::Work.view();
    let folded = shown(&items, &view, &HashMap::new(), false);
    let Shown::Stretch(stretch) = &folded[0] else {
        panic!("one stretch")
    };
    let Part::Block(block) = &stretch.parts[0] else {
        panic!("one block")
    };
    let entries: Vec<&str> = block.entries.iter().map(|entry| entry.id()).collect();
    assert_eq!(entries, ["r1", "n-shown"]);
    // Reads standing in the chat by themselves take their notice along.
    view.kind_mut(Kind::Reads).group = false;
    let apart = shown(&items, &view, &HashMap::new(), false);
    let Shown::Block(block) = &apart[0] else {
        panic!("a block standing apart")
    };
    let entries: Vec<&str> = block.entries.iter().map(|entry| entry.id()).collect();
    assert_eq!(entries, ["r1", "n-shown"]);
}

#[test]
fn a_working_alfonso_has_a_line_at_the_chats_end() {
    let mut items = turn();
    items.pop();
    let mut doing = ran("b9");
    if let Entry::Call(call) = &mut doing {
        call.doing = Some(crate::rows::items::Doing {
            key: Some("b9".into()),
            words: "Running the tests".into(),
            only_names: false,
        });
    }
    items.push(work("w9", vec![doing]));
    // At Conversation the line stands beside the picture, once. Its
    // words are the chat's, from the call its reader says runs now: the
    // rows carry none of them, so the newest call in the rows can't
    // stand in for the running one.
    let quiet = shown(&items, &Level::Conversation.view(), &HashMap::new(), true);
    assert_eq!(quiet.last(), Some(&Shown::Now(Now::Doing)));
    // Only the row of the very call that runs can word it.
    let words = |items: &[Item], call| crate::rows::items::doing(items, call).map(str::to_owned);
    assert_eq!(words(&items, "b9").as_deref(), Some("Running the tests"));
    assert_eq!(words(&items, "b10"), None);
    // A row that only names its tool leaves the words to the tool's view.
    let mut named = ran("b9");
    if let Entry::Call(call) = &mut named {
        call.doing = Some(crate::rows::items::Doing {
            key: Some("b9".into()),
            words: "Calling lookup".into(),
            only_names: true,
        });
    }
    assert_eq!(words(&[work("w9", vec![named])], "b9"), None);
    assert_eq!(
        quiet
            .iter()
            .filter(|one| matches!(one, Shown::Now(_)))
            .count(),
        1
    );
    // At Activity the stretch the Alfonso is in is open, and the line
    // only says that it works.
    let active = shown(&items, &Level::Activity.view(), &HashMap::new(), true);
    assert_eq!(
        ids(&active)[4..],
        ["run:b1:Open".to_string(), "now:Working".to_string()]
    );
    // With no call since the last thing said, the same line stands.
    let thinking = [user("u")];
    let line = shown(
        &thinking,
        &Level::Conversation.view(),
        &HashMap::new(),
        true,
    );
    assert_eq!(line.last(), Some(&Shown::Now(Now::Doing)));
    // At rest there is no line at all.
    let rest = shown(&items, &Level::Conversation.view(), &HashMap::new(), false);
    assert!(!rest.iter().any(|one| matches!(one, Shown::Now(_))));
}
