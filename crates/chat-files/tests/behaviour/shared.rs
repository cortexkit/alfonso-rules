//! One photo for two Fonsos: the same bytes in the folder, and two ways that have nothing to do with each other.

use chat_files::{Action, Change, Event, File, OwnerId};
use chat_outbox::{FilesSay, NotRun, Wanted};
use serde_json::json;

use crate::support::*;

/// The photo as each of the two messages has it.
fn both() -> [File; 2] {
    ["f1-0", "f1-1"].map(|id| File {
        stored_as: "f1.jpg".to_owned(),
        ..photo(id, 200 * KIB)
    })
}

fn to_the_laptop() -> Wanted {
    Wanted {
        to: laptop(),
        ..to_mila()
    }
}

#[test]
fn each_owner_brings_the_same_bytes_to_its_own_computer() {
    let mut app = App::at_studio();
    app.is_here("laptop");
    let [one, other] = both();
    app.has("m1", vec![one.clone()]);
    app.has("m2", vec![other.clone()]);
    let first = called(&app.brings("m1", to_mila()));
    let second = called(&app.brings("m2", to_the_laptop()));
    assert_eq!(
        (first.operation, second.operation),
        ("upload.begin", "upload.begin")
    );
    let first = called(&app.answers(&first, begun("up1")));
    let second = called(&app.answers(&second, begun("up2")));
    for call in [&first, &second] {
        assert_eq!(call.piece.as_ref().expect("a piece").stored_as, "f1.jpg");
    }

    // One message ends, and with it only its own upload.
    let ends = Event::Free {
        owner: OwnerId::new("m1"),
        may_be_used: false,
    };
    assert_eq!(app.does(ends), []);
    let abort = called(&app.did_not_run(&first, NotRun::NoConnection));
    assert_eq!(abort.operation, "upload.abort");
    let rest = called(&app.takes(&second));
    let finish = called(&app.takes(&rest));
    let ready = app.answers(&finish, json!({ "attachment_id": "up2" }));
    assert_eq!(
        said(&ready),
        FilesSay::Ready(vec![attachment(&other, "up2")])
    );
}

#[test]
fn a_smaller_photo_is_only_for_the_owner_that_needs_one() {
    let mut app = App::at_studio();
    app.is_here("laptop");
    let [one, other] = both();
    app.has("m1", vec![one.clone()]);
    app.has("m2", vec![other]);
    let begin = called(&app.brings("m1", to_mila()));
    let mut small = begun("up1");
    small["max_image_bytes"] = json!(100 * KIB);
    let asks = app.answers(&begin, small);
    let [Action::MakeSmaller { file, .. }] = &asks[..] else {
        panic!("a smaller photo is wanted: {asks:?}");
    };
    assert_eq!(*file, one);
    let made = File {
        stored_as: "small.jpg".to_owned(),
        size: 90 * KIB,
        ..one
    };
    let actions = app.files.handle(
        Event::Smaller {
            file: made.id.clone(),
            made: Some(made.clone()),
        },
        app.now,
    );
    let writes = actions.iter().find_map(|action| match action {
        Action::Write(write) => Some(&write.changes[..]),
        _ => None,
    });
    let changes = writes.expect("the line names the new one");
    assert!(matches!(changes, [Change::Replaced { file, .. }] if *file == made));

    let begin = called(&app.brings("m2", to_the_laptop()));
    let piece = called(&app.answers(&begin, begun("up2"))).piece;
    let piece = piece.expect("a piece of the photo as it was");
    assert_eq!(piece.stored_as, "f1.jpg");
}
