//! The recorded chats, notice by notice, with four screens on each of them: the
//! whole list and the Simple view, both at the chat's end and around an entry of
//! a long talk before it. [`Desk::passes`] holds after every notice what must
//! never happen on a screen.

use super::*;
use crate::list::shown::tests::recorded::{Told, chats};

const SCREENS: [(u64, Level); 4] = [
    (1, Level::Everything),
    (2, Level::Conversation),
    (3, Level::Everything),
    (4, Level::Conversation),
];

/// The chat with a long talk before it, and the four screens. All of it is told
/// to a watch of the whole list.
pub(super) fn desk(told: &Told) -> Desk {
    let mut opened = told.opened.clone();
    let mut entries = history(60);
    entries.append(&mut opened.entries);
    opened.entries = entries;
    for entry in &mut opened.entries {
        entry.rev = entry.rev.clamp(1, opened.as_of);
    }
    let mut desk = Desk::new(ROOM);
    desk.has("a", Computer::opened(&opened));
    desk.shows(1, "a", Level::Everything, Part::End);
    desk.shows(2, "a", Level::Conversation, Part::End);
    desk.goes(3, "a", Level::Everything, "h12");
    desk.goes(4, "a", Level::Conversation, "h10");
    desk.polls();
    for screen in [3, 4] {
        assert_eq!(desk.drawn(screen).shown().below(), Edge::More);
    }
    desk
}

/// A watch of the whole list is never told a chat in the Simple view.
pub(super) fn played() -> impl Iterator<Item = Told> {
    let chats = chats().into_iter();
    chats.filter(|told| told.opened.view == View::Full)
}

pub(super) fn told(desk: &mut Desk, notice: &Answer) {
    desk.a().hears(notice);
    desk.notices("a", notice);
}

#[test]
fn rows_keep_their_order_and_none_goes_while_a_chat_is_told_to_four_screens() {
    let mut grown = 0;
    for chat in played() {
        // The next notice comes at once, in the middle of a word, or later. The
        // two that read on come to the chat's end early or late.
        for (frames, steps) in [(1, 4), (3, 1), (20, 9)] {
            let mut desk = desk(&chat);
            for notice in &chat.notices {
                told(&mut desk, notice);
                for _ in 0..frames {
                    let moved = desk.polls().moved;
                    grown += moved.len();
                }
                for screen in [3, 4] {
                    desk.pane(screen).scrolls(steps);
                }
            }
            desk.rests();
            for _ in 0..80 {
                for screen in [3, 4] {
                    desk.pane(screen).scrolls(2);
                }
                grown += desk.polls().moved.len();
            }
            for (screen, _) in SCREENS {
                desk.is_whole(screen);
                assert_eq!(desk.drawn(screen).shown().below(), Edge::Whole);
            }
            // The screens with one view stand in one part now.
            for (end, other) in [(1, 3), (2, 4)] {
                assert!(std::ptr::eq(desk.drawn(end), desk.drawn(other)));
            }
        }
    }
    assert!(grown >= 60, "two screens in each of them: {grown}");
}

#[test]
fn a_screen_that_leaves_and_comes_back_after_each_notice_finds_its_rows_and_all_that_came() {
    let mut cut_short = 0;
    for chat in played() {
        for (screen, _) in SCREENS {
            // Nothing new while nobody looked, or the next notice.
            for misses in [false, true] {
                let mut desk = desk(&chat);
                let mut notices = chat.notices.iter();
                while let Some(notice) = notices.next() {
                    told(&mut desk, notice);
                    cut_short += usize::from(desk.polls().due.is_some());
                    let at = Screen(screen);
                    let before = desk.before(at).unwrap();
                    let draws = desk.screens.draws(at).unwrap().clone();
                    desk.leaves(screen);
                    assert!(desk.screens.of(at).is_none());
                    desk.polls();
                    if misses && let Some(notice) = notices.next() {
                        told(&mut desk, notice);
                        desk.polls();
                    }
                    desk.returns(screen, draws);
                    let passed = desk.passes();
                    assert!(passed.changed.contains(&at) && passed.moved.is_empty());
                    desk.keeps(at, &before, &passed);
                    // It alone draws from its part, so nothing waits there.
                    desk.is_whole(screen);
                }
                desk.rests();
                desk.is_whole(screen);
            }
        }
    }
    assert!(cut_short > 20, "it was hardly ever left early: {cut_short}");
}
