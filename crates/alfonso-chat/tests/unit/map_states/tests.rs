use super::*;
use crate::context::Stamped;

fn session() -> SessionRef {
    SessionRef {
        harness: "opencode2".into(),
        runner: "thalamus-harness".into(),
        session: "s".into(),
    }
}

fn state(id: &str, state: State) -> MessageState {
    MessageState {
        message_id: id.into(),
        state,
        compartment_id: None,
        outside_reason: None,
        split: None,
        stamped_parts: Vec::<Stamped>::new(),
        dropped_parts: Vec::new(),
        items: None,
    }
}

fn ready(states: Vec<MessageState>) -> Result<States, String> {
    Ok(States::Ready {
        version: "v".into(),
        compartments: Vec::new(),
        messages: states,
        unreadable: Vec::new(),
    })
}

fn ids(range: std::ops::Range<usize>) -> Vec<String> {
    range.map(|i| format!("m{i}")).collect()
}

/// The stored messages of a chat that goes on above them.
#[derive(Clone)]
struct Chat {
    names: Vec<String>,
    revision: u64,
    older: bool,
}

impl Chat {
    fn now_has(&mut self, names: Vec<String>) {
        self.names = names;
        self.revision += 1;
    }
}

impl<'a> From<&'a Chat> for Holds<'a> {
    fn from(chat: &'a Chat) -> Self {
        Self {
            names: &chat.names,
            revision: Revision::List(chat.revision),
            older: chat.older,
        }
    }
}

fn chat(range: std::ops::Range<usize>) -> Chat {
    Chat {
        names: ids(range),
        revision: 1,
        older: true,
    }
}

/// A reader that comes back starts its first round at once, however
/// lately the last one began, and shows what was read until the round
/// reads it again.
#[test]
fn a_reader_that_comes_back_reads_at_once_and_keeps_what_was_read() {
    let key = session();
    let mut maps = MapStates::default();
    maps.acquire(&key);
    let (held, chat, now) = (ids(0..2), chat(0..2), Instant::now());
    let first = maps.request(&key, &chat, now).unwrap();
    maps.begin(&first, now);
    maps.apply(
        &first,
        ready(vec![state("m0", State::Raw), state("m1", State::Raw)]),
    );
    maps.read_again(&key);
    assert!(maps.wait(&key, now).is_some(), "the round's gap is over");
    maps.begin_wait(&key);
    assert_eq!(maps.request(&key, &chat, now), None);

    maps.start_over(&key);
    assert_eq!(maps.wait(&key, now), None);
    let again = maps.request(&key, &chat, now).unwrap();
    assert_eq!((again.new_round, again.ids.len()), (true, 2));
    maps.begin(&again, now);
    assert_eq!(maps.read(&key, &held, true).unwrap().states.len(), 2);
}

/// The map draws what it hasn't read as a box of its own. A chat's every
/// turn starts a round, and that box must not come back until the round
/// has met the summary again.
#[test]
fn a_later_round_is_still_whole_on_its_way_to_the_summary() {
    let key = session();
    let mut maps = MapStates::default();
    maps.acquire(&key);
    let (held, chat, now) = (ids(5..7), chat(5..7), Instant::now());
    let whole = |maps: &MapStates| maps.read(&key, &held, true).unwrap().complete;
    let first = maps.request(&key, &chat, now).unwrap();
    maps.begin(&first, now);
    assert!(!whole(&maps));
    let answer = vec![state("m5", State::Summarized), state("m6", State::Raw)];
    maps.apply(&first, ready(answer));
    assert!(whole(&maps));

    maps.read_again(&key);
    let later = now + ROUND_GAP;
    let again = maps.request(&key, &chat, later).unwrap();
    assert!(again.new_round);
    maps.begin(&again, later);
    assert!(whole(&maps), "the round is on its way");
    maps.apply(&again, Err("It didn\u{2019}t answer.".into()));
    assert!(whole(&maps), "the round failed");
    maps.forget(&key);
    assert!(!whole(&maps), "another computer's chat");
}

/// More live messages than one read names are read again whole in a later
/// round, the oldest too, though their earlier states are all held.
#[test]
fn a_later_round_reads_the_older_batches_again() {
    let key = session();
    let mut maps = MapStates::default();
    maps.acquire(&key);
    let chat = chat(0..PER_READ + 50);
    let mut now = Instant::now();
    for round in 0..2 {
        let mut sizes = Vec::new();
        while let Some(asked) = maps.request(&key, &chat, now) {
            sizes.push(asked.ids.len());
            maps.begin(&asked, now);
            let answer = ready(asked.ids.iter().map(|id| state(id, State::Raw)).collect());
            assert!(asked.advanced_by(&answer));
            maps.apply(&asked, answer);
        }
        assert_eq!(sizes, [PER_READ, 50], "round {round}");
        maps.read_again(&key);
        assert_eq!(maps.request(&key, &chat, now), None, "before the gap");
        now += ROUND_GAP;
    }
}

/// Only a state of a message the read asked for counts as progress.
#[test]
fn a_read_advances_only_with_a_message_it_asked_for() {
    let asked = MapRequest {
        session: session(),
        ids: ids(0..2),
        new_round: true,
    };
    assert!(asked.advanced_by(&ready(vec![state("m1", State::Raw)])));
    assert!(!asked.advanced_by(&ready(vec![state("m9", State::Raw)])));
    assert!(!asked.advanced_by(&ready(Vec::new())));
    assert!(!asked.advanced_by(&Ok(States::Unchanged {
        version: "v".into()
    })));
    assert!(!asked.advanced_by(&Err("not now".into())));
}

#[test]
fn forgetting_map_reads_starts_a_new_round_without_dropping_holds() {
    let key = session();
    let other = SessionRef {
        session: "other".into(),
        ..session()
    };
    let mut maps = MapStates::default();
    let shown = [key.clone(), other.clone()];
    maps.show(&shown);
    let held = ids(0..1);
    let chat = chat(0..1);
    let now = Instant::now();
    for session in &shown {
        maps.acquire(session);
        maps.acquire(session);
        let request = maps.request(session, &chat, now).unwrap();
        maps.begin(&request, now);
        maps.apply(&request, ready(vec![state("m0", State::Summarized)]));
        maps.read_again(session);
        let reread = maps.request(session, &chat, now + ROUND_GAP).unwrap();
        maps.begin(&reread, now + ROUND_GAP);
        maps.apply(&reread, Err("offline".into()));
        maps.begin_wait(session);
    }
    let now = now + ROUND_GAP;
    maps.forget(&key);

    assert!(!maps.shows_other_than(&shown));
    assert!(maps.held(&key));
    assert!(maps.state(&key, "m0").is_none());
    let read = maps.read(&key, &held, true).unwrap();
    assert!(read.states.is_empty());
    assert!(!read.complete);
    assert_eq!(read.failed, None);
    let mut fresh = MapStates::default();
    fresh.acquire(&key);
    assert_eq!(maps.wait(&key, now), None);
    assert_eq!(
        maps.request(&key, &chat, now),
        fresh.request(&key, &chat, now)
    );

    assert!(maps.request(&other, &chat, now).is_none());
    let untouched = &maps.by[&other];
    assert_eq!(untouched.holders, 2);
    assert!(untouched.shown);
    assert_eq!(untouched.states.len(), 1);
    assert_eq!(untouched.states["m0"].0, 1);
    assert_eq!(maps.state(&other, "m0").unwrap().state, State::Summarized);
    assert_eq!(
        maps.read(&other, &held, true).unwrap().failed,
        Some("offline")
    );
    assert_eq!(untouched.round, 2);
    assert_eq!(untouched.started, Some(now));
    assert!(!untouched.reading && untouched.stale && !untouched.met_summary && untouched.waiting);

    maps.show(&[]);
    maps.release(&key);
    assert!(maps.held(&key));
    maps.release(&key);
    assert!(!maps.reads(&key));
}

/// A chat on screen reads every live message it holds, as a map does, so
/// its marks reach past the newest hundred, but never has its transcript
/// read further back. Closing a map keeps what a shown chat still uses.
#[test]
fn a_shown_chat_reads_every_held_message_without_reading_older_pages() {
    let mut maps = MapStates::default();
    let chat = chat(0..150);
    let now = Instant::now();
    assert!(maps.shows_other_than(&[session()]));
    maps.show(&[session()]);
    assert!(
        !maps.shows_other_than(&[session()]),
        "nothing more to change"
    );
    assert!(maps.reads(&session()) && !maps.held(&session()));
    for range in [50..150, 0..50] {
        let read = maps.request(&session(), &chat, now).expect("a read");
        assert_eq!(read.ids, ids(range.clone()));
        maps.begin(&read, now);
        let mut answer: Vec<MessageState> =
            ids(range).iter().map(|id| state(id, State::Raw)).collect();
        answer[0].outside_reason = Some("read".into());
        maps.apply(&read, ready(answer));
    }
    assert_eq!(
        maps.state(&session(), "m0")
            .unwrap()
            .outside_reason
            .as_deref(),
        Some("read")
    );
    assert!(!maps.held(&session()), "a chat alone reads no older page");
    maps.acquire(&session());
    maps.release(&session());
    assert!(maps.reads(&session()), "the chat still shows it");
    maps.show(&[]);
    assert!(!maps.reads(&session()), "nothing shows it any more");
}

#[test]
fn a_round_reads_newest_first_until_a_summarized_message() {
    let mut maps = MapStates::default();
    maps.acquire(&session());
    let now = Instant::now();
    let held = ids(0..150);
    let chat = chat(0..150);
    let first = maps.request(&session(), &chat, now).expect("a first read");
    assert_eq!(first.ids, ids(50..150), "the newest hundred, oldest first");
    assert_eq!(
        first.params()["message_ids"].as_array().unwrap().len(),
        PER_READ
    );
    maps.begin(&first, now);
    assert!(
        maps.request(&session(), &chat, now).is_none(),
        "one read at a time"
    );
    maps.apply(
        &first,
        ready(
            ids(50..150)
                .iter()
                .map(|id| state(id, State::Raw))
                .collect(),
        ),
    );
    let second = maps.request(&session(), &chat, now).expect("the rest");
    assert_eq!(second.ids, ids(0..50));
    maps.begin(&second, now);
    let mut answer: Vec<MessageState> = ids(0..50).iter().map(|id| state(id, State::Raw)).collect();
    answer[10].state = State::Summarized;
    maps.apply(&second, ready(answer));
    assert!(
        maps.request(&session(), &chat, now).is_none(),
        "read on past the summary"
    );
    let read = maps.read(&session(), &held, true).unwrap();
    assert!(read.complete, "meeting a summary ends the conversation");
    assert!(!maps.needs_older(&session(), &chat));
}

#[test]
fn every_held_message_live_asks_for_the_older_page() {
    let mut maps = MapStates::default();
    maps.acquire(&session());
    let now = Instant::now();
    let held = ids(0..30);
    let mut chat = chat(0..30);
    let asked = maps.request(&session(), &chat, now).unwrap();
    maps.begin(&asked, now);
    maps.apply(
        &asked,
        ready(held.iter().map(|id| state(id, State::Raw)).collect()),
    );
    assert!(maps.needs_older(&session(), &chat));
    assert!(!maps.read(&session(), &held, true).unwrap().complete);
    // With no older history, every held message is the conversation.
    chat.older = false;
    chat.revision += 1;
    assert!(!maps.needs_older(&session(), &chat));
    assert!(maps.read(&session(), &held, false).unwrap().complete);
}

#[test]
fn a_change_reads_everything_again_but_not_before_the_gap() {
    let mut maps = MapStates::default();
    maps.acquire(&session());
    let now = Instant::now();
    let held = ids(0..10);
    let chat = chat(0..10);
    let asked = maps.request(&session(), &chat, now).unwrap();
    maps.begin(&asked, now);
    maps.apply(
        &asked,
        ready(held.iter().map(|id| state(id, State::Raw)).collect()),
    );
    assert!(maps.request(&session(), &chat, now).is_none(), "all read");
    maps.read_again(&session());
    let soon = now + Duration::from_secs(3);
    assert_eq!(
        maps.wait(&session(), soon),
        Some(Duration::from_secs(7)),
        "the next round waits out the gap"
    );
    assert!(maps.request(&session(), &chat, soon).is_none());
    let later = now + ROUND_GAP;
    let again = maps
        .request(&session(), &chat, later)
        .expect("a new round after the gap");
    assert_eq!(again.ids, held, "every message read again");
}

fn answer_raw(maps: &mut MapStates, asked: &MapRequest, now: Instant) {
    maps.begin(asked, now);
    maps.apply(
        asked,
        ready(asked.ids.iter().map(|id| state(id, State::Raw)).collect()),
    );
}

#[test]
fn transcript_changes_invalidate_map_progress_without_rereading_known_ids() {
    let session = session();
    let now = Instant::now();
    let mut maps = MapStates::default();
    maps.acquire(&session);
    let mut chat = chat(206..406);
    for expected in [306..406, 206..306] {
        let asked = maps.request(&session, &chat, now).unwrap();
        assert_eq!(asked.ids, ids(expected));
        answer_raw(&mut maps, &asked, now);
    }
    assert!(maps.request(&session, &chat, now).is_none());
    assert!(maps.needs_older(&session, &chat));

    chat.now_has(ids(206..407));
    let asked = maps.request(&session, &chat, now);
    assert_eq!(
        asked.as_ref().map(|r| r.ids.as_slice()),
        Some(ids(406..407).as_slice()),
        "a newly held message needs a read even after the map ran out of ids"
    );
    answer_raw(&mut maps, &asked.unwrap(), now);
    assert!(maps.needs_older(&session, &chat));

    chat.now_has(ids(1..407));
    let asked = maps.request(&session, &chat, now).unwrap();
    assert_eq!(asked.ids, ids(106..206), "only the prepended ids are new");
    answer_raw(&mut maps, &asked, now);
    let next = maps.request(&session, &chat, now).unwrap();
    assert_eq!(next.ids, ids(6..106), "more prepended ids are unread");

    chat.now_has(ids(107..407));
    assert!(
        maps.request(&session, &chat, now).is_none(),
        "unread ids were trimmed"
    );
    assert!(maps.needs_older(&session, &chat));

    let mut rewritten = ids(107..406);
    rewritten.push("replacement".into());
    chat.now_has(rewritten);
    let asked = maps.request(&session, &chat, now).unwrap();
    assert_eq!(
        asked.ids,
        ["replacement"],
        "the rewrite kept the same length"
    );
    maps.begin(&asked, now);
    maps.apply(&asked, Err("offline".into()));
    assert!(maps.request(&session, &chat, now).is_none());
    assert!(!maps.needs_older(&session, &chat));

    let later = now + ROUND_GAP;
    let mut newest = ids(307..406);
    newest.push("replacement".into());
    for expected in [newest, ids(207..307), ids(107..207)] {
        let asked = maps.request(&session, &chat, later).unwrap();
        assert_eq!(asked.ids, expected, "the next round rereads the held ids");
        answer_raw(&mut maps, &asked, later);
    }
    assert!(maps.request(&session, &chat, later).is_none());
}

#[test]
fn partial_map_replies_leave_missing_and_unreadable_ids_due() {
    let session = session();
    let now = Instant::now();
    let mut maps = MapStates::default();
    maps.acquire(&session);
    let held = chat(0..103);
    let asked = maps.request(&session, &held, now).unwrap();
    assert_eq!(asked.ids, ids(3..103));
    maps.begin(&asked, now);
    maps.apply(
        &asked,
        Ok(States::Ready {
            version: "v".into(),
            compartments: Vec::new(),
            messages: asked
                .ids
                .iter()
                .filter(|id| !matches!(id.as_str(), "m99" | "m102"))
                .map(|id| state(id, State::Raw))
                .collect(),
            unreadable: vec!["m102: unknown state".into()],
        }),
    );
    assert!(!maps.needs_older(&session, &held));
    let rest = maps.request(&session, &held, now).unwrap();
    assert_eq!(rest.ids, ["m0", "m1", "m2", "m99", "m102"]);
    maps.begin(&rest, now);
    maps.apply(
        &rest,
        Ok(States::Unchanged {
            version: "v".into(),
        }),
    );
    assert!(!maps.needs_older(&session, &held));
    assert_eq!(maps.request(&session, &held, now), Some(rest.clone()));
    answer_raw(&mut maps, &rest, now);
    assert!(maps.needs_older(&session, &held));
    assert!(maps.request(&session, &held, now).is_none());
}

#[test]
fn an_unchanged_map_poll_checks_no_held_ids() {
    let session = session();
    let now = Instant::now();
    let mut maps = MapStates::default();
    maps.acquire(&session);
    let held = chat(0..1_000);
    while let Some(asked) = maps.request(&session, &held, now) {
        answer_raw(&mut maps, &asked, now);
    }
    let checks = maps.by[&session].id_checks;
    assert!(checks > 0);
    assert!(
        checks <= 2 * held.names.len(),
        "a round scans each id at most twice"
    );
    for _ in 0..10 {
        assert!(maps.needs_older(&session, &held));
        assert!(maps.request(&session, &held, now).is_none());
    }
    assert_eq!(
        maps.by[&session].id_checks, checks,
        "unchanged polls checked held ids"
    );
}

#[test]
fn the_last_map_let_go_forgets_the_reads() {
    let mut maps = MapStates::default();
    maps.acquire(&session());
    maps.acquire(&session());
    maps.release(&session());
    assert!(maps.held(&session()));
    maps.release(&session());
    assert!(!maps.held(&session()));
}
