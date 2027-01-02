//! Counts the work of a merge. A count says the same on every computer; a time doesn't.

use std::cell::Cell;
use std::rc::Rc;

use phone_merge::{
    Carried, Computer, Directory, Known, Memory, NameRow, Place, PlaceStatus, Question, Read,
    RunRow,
};
use phone_merge::{merge, merge_counting_work};

/// Counts how often it's copied.
#[derive(Debug, Default)]
struct Copied(Rc<Cell<u64>>);

impl Clone for Copied {
    fn clone(&self) -> Self {
        self.0.set(self.0.get() + 1);
        Self(self.0.clone())
    }
}

impl PartialEq for Copied {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Counting;

impl Carried for Counting {
    type Name = Copied;
    type Run = Copied;
    type Place = Copied;
    type Question = Copied;
    type Approval = ();
    type Room = ();
}

/// Every computer knows every Fonso, lists a question of each, and says that it's on the first one.
fn world(fonsos: usize, computers: usize, copied: &Rc<Cell<u64>>) -> Known<Counting> {
    let ids: Vec<phone_merge::FonsoId> = (0..fonsos)
        .map(|index| format!("fonso-{index}").into())
        .collect();
    let carry = || Copied(copied.clone());
    let computers = (0..computers).map(|index| {
        let mut computer = Computer::<Counting>::new(format!("computer-{index}").into());
        computer.box_id = Some(format!("box-{index}").into());
        let names = ids
            .iter()
            .map(|fonso| NameRow {
                fonso: fonso.clone(),
                carry: carry(),
            })
            .collect();
        computer.directory = Some(Directory {
            log_position: index as i64,
            rows: names,
        });
        let run = |fonso: &phone_merge::FonsoId| RunRow {
            fonso: fonso.clone(),
            running: true,
            board: None,
            pending_ask_count: None,
            latest_activity: None,
            carry: carry(),
        };
        computer.running = Some(ids.iter().map(run).collect());
        let place = |fonso: &phone_merge::FonsoId| Place {
            fonso: fonso.clone(),
            status: if index == 0 {
                PlaceStatus::HeldHere
            } else {
                PlaceStatus::HeldElsewhere
            },
            known: true,
            stale: false,
            epoch: 3,
            holder_box: Some("box-0".into()),
            holder_name: None,
            rests: None,
            carry: carry(),
        };
        computer.places = Some(ids.iter().map(place).collect());
        let question = |fonso: &phone_merge::FonsoId| Question {
            id: format!("question-of-{fonso}").into(),
            revision: 1,
            asker: Some(fonso.clone()),
            head: None,
            stops: false,
            readable: true,
            counts: true,
            asked_at: None,
            carry: carry(),
        };
        let questions = ids.iter().map(question).collect();
        computer.questions = Some(Read::new(questions, computer.places.as_deref()));
        computer
    });
    Known {
        computers: computers.collect(),
    }
}

#[test]
fn a_merge_touches_each_entry_a_fixed_number_of_times() {
    let work = |fonsos| {
        let copied = Rc::default();
        let known = world(fonsos, 5, &copied);
        let (_, memory) = merge(&known, &Memory::default());
        copied.set(0);
        let (list, _, touched) = merge_counting_work(&known, &memory);
        assert_eq!((list.fonsos.len(), list.questions.len()), (fonsos, fonsos));
        (touched, copied.get())
    };
    let (touched, copied) = work(1_000);
    let entries = 5 * 4 * 1_000;
    assert!(
        touched <= 6 * entries,
        "{touched} looks at {entries} entries"
    );
    // The name, what it does and the place of each Fonso once; its question for the list and for the memory.
    assert_eq!(
        copied,
        5 * 1_000,
        "a merge copies only what gets into the list"
    );
    assert_eq!(
        work(2_000),
        (2 * touched, 2 * copied),
        "twice the Fonsos made more than twice the work"
    );
}
