//! A screen reads up to where older messages can't be read any more, in the
//! recorded answers `chat-list-rollback-v1`, and changes over when they can be.

use super::*;
use crate::list::making::OLDER_UNAVAILABLE;

fn computer(answer: &str) -> Computer {
    Computer::opened(&serde_json::from_str(answer).unwrap())
}

fn tail() -> Computer {
    computer(fixture!("chat-list-rollback-v1/tail.json"))
}

fn reopened() -> Computer {
    computer(fixture!("chat-list-rollback-v1/reopened.json"))
}

fn has_the_line(desk: &Desk) -> bool {
    let rows = &desk.panes[&Screen(1)].list;
    let at = rows.iter().position(|row| *row.key == *OLDER_UNAVAILABLE);
    assert!(at.is_none_or(|at| at == 0), "it is the first row");
    at.is_some()
}

/// Scrolls up until nothing older comes, and holds after each step that the line
/// is there only when nothing older is left. Gives how often more was to come.
fn reads_up(desk: &mut Desk) -> usize {
    let mut more = 0;
    for _ in 0..80 {
        desk.pane(1).scrolls(-2);
        desk.polls();
        let above = desk.drawn(1).shown().above();
        assert_eq!(
            has_the_line(desk),
            above == Edge::Whole && has_the_member(desk)
        );
        more += usize::from(above == Edge::More);
    }
    assert_eq!(desk.drawn(1).shown().above(), Edge::Whole);
    more
}

fn has_the_member(desk: &Desk) -> bool {
    let held = desk.chats.of(&chat("a")).unwrap().held();
    let content = &held.chat().unwrap().content;
    content.contains_key("olderUnavailable")
}

fn at_the_top() -> Desk {
    let mut desk = Desk::new(ROOM);
    desk.has("a", tail());
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.polls();
    assert!(!has_the_line(&desk));
    assert!(reads_up(&mut desk) > 2, "it came page by page");
    assert!(has_the_line(&desk));
    desk
}

#[test]
fn a_screen_reads_page_by_page_up_to_the_line_and_then_asks_for_nothing() {
    let mut desk = at_the_top();
    assert_eq!(desk.ids(1)[0], "m21");
    desk.answers = false;
    desk.looks();
    assert!(desk.reads.is_empty());
    desk.is_whole(1);
}

/// The line belongs to no entry, and the screen says what is right under it. If
/// it said nothing, it would count as one that stands at the chat's end.
#[test]
fn a_screen_with_the_line_in_sight_names_the_oldest_entry() {
    let desk = at_the_top();
    let pane = &desk.panes[&Screen(1)];
    let sees = |last: usize| {
        let in_sight = Some((&*pane.list[0].key, &*pane.list[last].key));
        desk.drawn(1).sees(&pane.rows, in_sight, false).between
    };
    let named = |last: &str| Some(("m21".to_owned(), last.to_owned()));
    assert_eq!(sees(0), named("m21"));
    assert_eq!(sees(2), named("m22#ccall_22"));
    let end = pane.list.len() - 1;
    assert_eq!(sees(end), named("m30#k1"));
}

#[test]
fn after_the_update_the_older_messages_come_and_nothing_in_sight_goes() {
    let mut desk = at_the_top();
    // The first message is at the top of the screen.
    desk.pane(1).scrolls(1);
    desk.polls();
    let in_sight = |desk: &Desk| {
        let pane = &desk.panes[&Screen(1)];
        let (first, last) = pane.in_sight().unwrap();
        let keys = pane.list[first..=last].iter().map(|row| row.key.clone());
        keys.collect::<Vec<_>>()
    };
    let before = in_sight(&desk);
    assert_eq!(&*before[0], "m21:person");
    *desk.a() = reopened();
    desk.opens_again();
    desk.polls();
    assert!(!has_the_line(&desk));
    assert_eq!(in_sight(&desk), before);
    reads_up(&mut desk);
    assert_eq!(desk.ids(1)[0], "m1");
    desk.is_whole(1);

    // The update is undone once more while somebody reads what then goes.
    *desk.a() = tail();
    desk.opens_again();
    desk.polls();
    assert_eq!(desk.ids(1).last().unwrap(), "m30#k1");
    reads_up(&mut desk);
    assert!(has_the_line(&desk));
    assert_eq!(desk.ids(1)[0], "m21");
    desk.is_whole(1);
}
