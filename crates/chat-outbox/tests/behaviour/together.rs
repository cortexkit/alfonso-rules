//! The same thing for several at once: all of them are kept, or none.

use chat_outbox::{
    Action, Answer, Change, Command, ComputerId, Event, FileId, FonsoId, Letter, Place, State, To,
    Write,
};

use crate::support::{App, AsId, DAY, OK, at, done, id_in, replied, to_mila, to_the_room};

fn to(fonso: &str) -> To {
    To::Fonso {
        fonso: FonsoId::new(fonso),
        mode: None,
    }
}

impl App {
    /// The same words for Mila, Juniper, who is on another computer, and a room.
    fn three(&self) -> Vec<Letter> {
        let letter = |id: &str, to| Letter {
            text: "Look at this".into(),
            ..self.letter(id, to)
        };
        vec![
            letter("s-1", to_mila()),
            letter("s-2", to("juniper")),
            letter("s-3", to_the_room()),
        ]
    }

    fn knows_juniper(&mut self) {
        let chat = at("laptop", "opencode2", "ses_juniper");
        self.does(Event::Fonso(FonsoId::new("juniper"), Place::At(chat)));
    }
}

fn write_of(actions: &[Action]) -> &Write {
    match actions {
        [Action::Write(write)] => write,
        other => panic!("not just one write: {other:?}"),
    }
}

#[test]
fn letters_that_belong_together_begin_in_one_write_and_go_their_own_ways() {
    let mut app = App::at_studio();
    app.knows_juniper();
    let actions = app.handles(Event::SendTogether(app.three()));
    let write = write_of(&actions).clone();
    let begins = |change: &Change| matches!(change, Change::Begin { from: None, .. });
    assert_eq!(write.changes.len(), 3);
    assert!(write.changes.iter().all(begins));
    assert!(app.outbox.all_messages().is_empty(), "nobody sees them yet");

    let number = write.number;
    app.puts(write);
    let actions = app.handles(Event::Stored(number));
    for id in ["s-1", "s-2", "s-3"] {
        let reply = replied(id, Command::Send, done(id));
        assert_eq!(actions.iter().filter(|it| **it == reply).count(), 1);
    }
    let requests = actions.iter().filter_map(|action| match action {
        Action::Send(request) => Some(request.clone()),
        _ => None,
    });
    let requests: Vec<_> = requests.collect();
    // Mila and the room are both on studio, and neither waits for the other.
    let gone: Vec<_> = requests.iter().map(id_in).collect();
    assert_eq!(gone, ["s-1".as_id(), "s-3".as_id()]);
    app.answers(&requests[0], OK);
    assert_eq!(app.state("s-1"), State::Taken { awaits: None });

    // The other computer comes later, also after a start.
    app.starts_again(DAY);
    app.knows_juniper();
    let actions = app.is_here("laptop");
    let [Action::Send(request)] = &actions[..] else {
        panic!("one message goes to the laptop: {actions:?}");
    };
    assert_eq!(id_in(request), "s-2".as_id());
    assert_eq!(request.computer, ComputerId::new("laptop"));
}

#[test]
fn when_they_cannot_be_stored_none_of_them_is_there() {
    let mut app = App::at_studio();
    app.disk_fails = true;
    let actions = app.does(Event::SendTogether(app.three()));
    let refused = |id| replied(id, Command::Send, Answer::NotStored);
    assert_eq!(actions, ["s-1", "s-2", "s-3"].map(refused));
    assert!(app.outbox.all_messages().is_empty());
    assert_eq!(app.outbox.wake_at(), None);
    assert!(app.disk.is_empty());

    app.disk_fails = false;
    app.does(Event::SendTogether(app.three()));
    assert_eq!(app.outbox.all_messages().len(), 3);
}

#[test]
fn one_that_cannot_be_taken_keeps_back_all_of_them() {
    let mut app = App::at_studio();
    let check = |app: &mut App, letters: Vec<Letter>, answer: &Answer| {
        let replies: Vec<_> = (letters.iter())
            .map(|its| Action::Reply {
                id: its.id.clone(),
                command: Command::Send,
                answer: answer.clone(),
            })
            .collect();
        assert_eq!(app.handles(Event::SendTogether(letters)), replies);
        assert!(app.outbox.all_messages().is_empty());
    };
    let mut letters = app.three();
    letters[1].id = "no id at all".as_id();
    check(&mut app, letters, &Answer::BadId);
    // A room takes no files.
    let mut letters = app.three();
    letters
        .iter_mut()
        .for_each(|its| its.files = vec![FileId::new("f1")]);
    check(&mut app, letters, &Answer::NoFilesHere);
    let mut letters = app.three();
    letters[2].id = "s-1".as_id();
    check(&mut app, letters, &Answer::IdInUse);
    assert_eq!(app.writes, 0);
}

#[test]
fn the_same_letters_twice_are_there_once() {
    let mut app = App::at_studio();
    let actions = app.handles(Event::SendTogether(app.three()));
    let write = write_of(&actions).clone();
    // Once more before the first write is confirmed, and once more after it.
    assert_eq!(app.handles(Event::SendTogether(app.three())), []);
    let number = write.number;
    app.puts(write);
    let replies = |actions: &[Action]| {
        let is_done = |action: &&Action| {
            matches!(
                action,
                Action::Reply {
                    answer: Answer::Done(_),
                    ..
                }
            )
        };
        actions.iter().filter(is_done).count()
    };
    assert_eq!(replies(&app.handles(Event::Stored(number))), 6);
    assert_eq!(replies(&app.does(Event::SendTogether(app.three()))), 3);
    assert_eq!(app.outbox.all_messages().len(), 3);
    assert_eq!(app.writes, 1);
}
