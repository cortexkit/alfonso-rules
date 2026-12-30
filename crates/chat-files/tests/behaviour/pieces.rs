//! How large the pieces are on different networks, and who has the next turn. The clock is in the test's hand.

use chat_files::{Action, Call, Event};
use chat_outbox::{Address, ComputerId, Millis, NotRun, Standing, Wanted};
use serde_json::json;

use crate::support::*;

/// Brings a file over a network that carries so many bytes in a second. Gives the size and the time of each piece.
fn over(app: &mut App, first: Call, bytes_in_a_second: u64) -> Vec<(u64, Millis)> {
    let mut call = first;
    let mut pieces = Vec::new();
    while let Some(piece) = call.piece.clone() {
        // The way there and back.
        let took = 100 + (piece.length * 1_000 / bytes_in_a_second) as Millis;
        app.now += took;
        pieces.push((piece.length, took));
        call = called(&app.takes(&call));
    }
    pieces
}

#[test]
fn on_a_slow_network_a_piece_needs_four_seconds_at_most() {
    let mut app = App::at_studio();
    let first = app.has_begun(photo("f1", 1024 * KIB));
    let pieces = over(&mut app, first, 20_000);
    assert_eq!(pieces[0].0, 128 * KIB);
    let rest = &pieces[1..];
    assert!(
        rest.iter()
            .all(|(size, took)| *size == 64 * KIB && *took < 4 * SECOND)
    );
    assert_eq!(rest.len(), 14);
}

#[test]
fn on_a_fast_network_the_pieces_grow_to_what_the_computer_takes() {
    let mut app = App::at_studio();
    let first = app.has_begun(photo("f1", 10 * 1024 * KIB));
    let pieces = over(&mut app, first, 20_000_000);
    let sizes: Vec<_> = pieces.iter().map(|(size, _)| size / KIB).collect();
    assert_eq!(sizes[..5], [128, 256, 512, 1024, 1024]);
    assert_eq!(pieces.len(), 13);

    // A computer that takes less gets less.
    let mut app = App::at_studio();
    app.has("m1", vec![photo("f1", 1000 * KIB)]);
    let begin = called(&app.brings("m1", to_mila()));
    let mut answer = begun("up1");
    answer["chunk_bytes"] = (200 * KIB).into();
    let first = called(&app.answers(&begin, answer));
    let pieces = over(&mut app, first, 20_000_000);
    let sizes: Vec<_> = pieces.iter().map(|(size, _)| size / KIB).collect();
    assert_eq!(sizes, [128, 200, 200, 200, 200, 72]);
}

#[test]
fn on_a_very_slow_network_the_pieces_do_not_become_dust() {
    let mut app = App::at_studio();
    let first = app.has_begun(photo("f1", 400 * KIB));
    let pieces = over(&mut app, first, 1_000);
    let sizes: Vec<_> = pieces.iter().map(|(size, _)| size / KIB).collect();
    assert_eq!(sizes[..5], [128, 64, 32, 16, 16]);
}

#[test]
fn between_one_and_four_seconds_nothing_changes() {
    for took in [SECOND, 4 * SECOND] {
        let mut app = App::at_studio();
        let first = app.has_begun(photo("f1", 1024 * KIB));
        app.now += took;
        let next = app.takes(&first);
        assert_eq!(step(&next).1, Some((128 * KIB, 128 * KIB)));
    }
}

/// Otherwise a piece that has waited behind a message would make the network look slow.
#[test]
fn the_time_of_a_piece_begins_when_it_leaves() {
    let mut app = App::at_studio();
    let first = app.has_begun(photo("f1", 1024 * KIB));
    app.now += 20 * SECOND;
    assert_eq!(app.does(Event::Leaves(first.number)), []);
    app.now += SECOND / 2;
    let next = app.takes(&first);
    assert_eq!(step(&next).1, Some((128 * KIB, 256 * KIB)));
}

/// On a network that carries no large piece in time, the same piece would get lost again and again.
#[test]
fn a_lost_piece_is_smaller_the_next_time_and_a_new_session_remembers_it() {
    let mut app = App::at_studio();
    let first = app.has_begun(photo("f1", 1024 * KIB));
    app.loses(&first);
    let status = called(&app.is_here("studio"));
    let next = app.answers(&status, json!({ "committed": 0 }));
    assert_eq!(step(&next).1, Some((0, 64 * KIB)));

    // A fast one may be another network by now, so it begins from the first size.
    let mut app = App::at_studio();
    let first = app.has_begun(photo("f1", 9 * 1024 * KIB));
    let second = called(&app.takes(&first));
    assert_eq!(second.piece.as_ref().expect("a piece").length, 256 * KIB);
    app.did_not_run(&second, NotRun::NoConnection);
    let again = app.is_here("studio");
    assert_eq!(step(&again).1, Some((128 * KIB, 128 * KIB)));
}

#[test]
fn a_piece_that_is_too_large_for_the_way_is_cut() {
    let mut app = App::at_studio();
    let mut piece = app.has_begun(photo("f1", 1024 * KIB));
    for size in [64, 32, 16] {
        piece = called(&app.did_not_run(&piece, NotRun::TooLarge));
        assert_eq!(piece.piece.as_ref().expect("a piece").length, size * KIB);
    }
    // Smaller it doesn't get, so the owner hears of it.
    let actions = app.did_not_run(&piece, NotRun::TooLarge);
    assert!(matches!(actions[..], [Action::Say { .. }]));
}

/// A "Stop" for this computer finds at most one piece on the line.
#[test]
fn a_computer_gets_one_call_at_a_time_and_the_chats_take_turns() {
    let chat = |session: &str| Address {
        session: session.to_owned(),
        ..studio()
    };
    let mut app = App::at_studio();
    let mut out = Vec::new();
    for (owner, file) in [("m1", "f1"), ("m2", "f2"), ("m3", "f3")] {
        app.has(owner, vec![photo(file, 300 * KIB)]);
        let wanted = Wanted {
            to: chat(owner),
            ..to_mila()
        };
        out.extend(app.brings(owner, wanted));
    }
    // Nobody brings anything to a computer that isn't there.
    app.has("m4", vec![photo("f4", 7)]);
    let elsewhere = Wanted {
        to: laptop(),
        ..to_mila()
    };
    assert_eq!(app.brings("m4", elsewhere), []);

    let mut order = Vec::new();
    let mut uploads = 0;
    while let [Action::Call(call)] = &out[..] {
        let call = call.clone();
        app.now += 2 * SECOND;
        let params: serde_json::Value = serde_json::from_str(&call.params).expect("JSON");
        out = match call.operation {
            "upload.begin" => {
                uploads += 1;
                order.push(format!(
                    "begin {}",
                    params["session"].as_str().expect("a chat")
                ));
                app.answers(&call, begun(&format!("up{uploads}")))
            }
            "upload.chunk" => {
                order.push(params["upload_id"].as_str().expect("an id").to_owned());
                app.takes(&call)
            }
            _ => app.answers(&call, json!({ "attachment_id": params["upload_id"] })),
        };
        out.retain(|action| !matches!(action, Action::Say { .. }));
        assert!(out.len() <= 1, "{out:?}");
    }
    let expected = [
        "begin m1", "begin m2", "begin m3", "up1", "up2", "up3", "up1", "up2", "up3", "up1", "up2",
        "up3",
    ];
    assert_eq!(order, expected);
}

#[test]
fn an_answer_that_never_comes_counts_as_lost_after_five_minutes() {
    let mut app = App::at_studio();
    let piece = app.has_begun(photo("f1", 300 * KIB));
    app.now += 5 * MINUTE;
    // The answer may still wait in the queue, so only a tick ends the wait.
    let away = Event::Computer(ComputerId::new("laptop"), Standing::Away);
    assert_eq!(app.does(away), []);
    assert_eq!(app.files.wake_at(), Some(app.now));
    assert_eq!(app.does(Event::Tick), []);
    let status = called(&app.waits(5 * SECOND));
    assert_eq!(status.operation, "upload.status");
    assert_eq!(app.takes(&piece), [], "too late");
}
