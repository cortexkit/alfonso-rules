//! What a chat takes in one message: at the tap, and once more on the way.

use chat_files::{Action, Event, File, Limits};
use chat_outbox::{FileId, FileTrouble, FilesSay, Wanted};
use serde_json::json;

use crate::support::*;

fn text(id: &str, size: u64) -> File {
    File {
        mime: "text/plain".to_owned(),
        long_side: None,
        ..photo(id, size)
    }
}

const MIB: u64 = 1024 * KIB;

#[test]
fn a_chat_that_says_nothing_takes_four_of_each_with_twenty_mebibytes() {
    let limits = Limits::default();
    let four = |file: fn(&str, u64) -> File| ["1", "2", "3", "4"].map(|id| file(id, 20 * MIB));
    let mut files: Vec<File> = four(photo).into();
    files.extend(four(text));
    assert_eq!(limits.check(&files), Ok(()));
    for one_more in [photo("5", 1), text("5", 1)] {
        let more = files.iter().chain([&one_more]);
        assert_eq!(limits.check(more), Err(FileTrouble::TooMany));
    }
    for large in [photo("1", 20 * MIB + 1), text("1", 20 * MIB + 1)] {
        let limit = Some(20 * MIB);
        assert_eq!(limits.check([&large]), Err(FileTrouble::TooLarge { limit }));
    }
}

#[test]
fn the_bytes_that_a_chat_names_are_for_all_files_that_are_no_photos() {
    let limits = Limits {
        files_bytes: Some(50_000_000),
        ..Limits::default()
    };
    let limit = limits.files_bytes;
    let pdf = |size| text("a", size);
    assert_eq!(limits.check(&[pdf(50_000_000), photo("p", 5)]), Ok(()));
    let two = [pdf(25_000_001), pdf(25_000_001)];
    let together = FileTrouble::TooLargeTogether { limit };
    assert_eq!(limits.check(&two), Err(together));
    let alone = FileTrouble::TooLarge { limit };
    assert_eq!(limits.check(&[pdf(50_000_001)]), Err(alone));
}

fn takes(photos: u64) -> Event {
    Event::Takes {
        chat: studio(),
        limits: Limits {
            photos,
            ..Limits::default()
        },
    }
}

/// The Fonso can get another model while the files are on their way.
#[test]
fn files_that_are_too_many_by_now_stop_before_the_message_goes() {
    let too_many = FilesSay::Stopped {
        why: FileTrouble::TooMany,
        code: None,
    };
    let two = || vec![photo("f1", 300 * KIB), photo("f2", 7)];
    let mut app = App::at_studio();
    app.has("m1", two());
    let begin = called(&app.brings("m1", to_mila()));
    assert_eq!(app.does(takes(2)), []);
    let piece = called(&app.answers(&begin, begun("up1")));
    assert_eq!(said(&app.does(takes(1))), too_many);
    assert_eq!(app.takes(&piece), [], "nobody waits for it any more");
    // It's the same for one that begins only now.
    assert_eq!(said(&app.brings("m1", to_mila())), too_many);
    // But one that may have arrived stays what it was, and the project has room for all.
    for wanted in [
        Wanted {
            same_bytes: true,
            ..to_mila()
        },
        Wanted {
            into_project: true,
            ..to_mila()
        },
    ] {
        let mut app = App::at_studio();
        app.does(takes(1));
        app.has("m1", two());
        assert_eq!(called(&app.brings("m1", wanted)).operation, "upload.begin");
    }
}

#[test]
fn the_limits_are_looked_at_when_the_last_photo_is_smaller() {
    let mut app = App::at_studio();
    app.has("m1", vec![photo("f1", 300 * KIB), photo("f2", 7)]);
    let begin = called(&app.brings("m1", to_mila()));
    let mut limited = begun("up1");
    limited["max_image_bytes"] = json!(100);
    let actions = app.answers(&begin, limited);
    assert!(matches!(actions[..], [Action::MakeSmaller { .. }]));
    assert_eq!(app.does(takes(1)), [], "the photo is still being made");
    let made = File {
        stored_as: "f1-2.jpg".to_owned(),
        size: 90,
        ..photo("f1", 300 * KIB)
    };
    let actions = app.does(Event::Smaller {
        file: FileId::new("f1"),
        made: Some(made),
    });
    let why = FileTrouble::TooMany;
    let [Action::Say { says, .. }, Action::Call(abort)] = &actions[..] else {
        panic!("{actions:?}");
    };
    assert_eq!(*says, FilesSay::Stopped { why, code: None });
    assert_eq!(abort.operation, "upload.abort");
}

/// A computer that was updated may take less than before.
#[test]
fn what_a_session_carries_counts_only_for_that_session() {
    let mut app = App::at_studio();
    let computer = studio().computer;
    let max_bytes = 10 * KIB;
    let carries = Event::Carries {
        computer,
        max_bytes,
    };
    assert_eq!(app.does(carries.clone()), []);
    let piece = app.has_begun(photo("f1", 300 * KIB));
    assert_eq!(piece.piece.as_ref().expect("a piece").length, 10 * KIB);
    app.did_not_run(&piece, chat_outbox::NotRun::NoConnection);
    let next = app.is_here("studio");
    assert_eq!(
        step(&next).1,
        Some((0, 128 * KIB)),
        "nobody has said it yet"
    );
}
