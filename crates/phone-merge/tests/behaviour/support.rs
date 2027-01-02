//! Short words for the values that the tests are made of. All names are invented.

use std::fmt::Debug;

use phone_merge::{
    Approval, ApprovalKey, Badge, Carried, Change, Computer, Directory, FonsoRow, Keyed, Known,
    Location, Memory, Merged, NameRow, Place, PlaceStatus, Question, QuestionRow, Read, Room,
    RunRow, changes, merge,
};

/// Every row carries a text along, so that a test sees which computer's row was taken.
#[derive(Clone, Debug, PartialEq)]
pub struct Texts;

impl Carried for Texts {
    type Name = String;
    type Run = String;
    type Place = String;
    type Question = String;
    type Approval = String;
    type Room = String;
}

pub type AComputer = Computer<Texts>;
pub type APlace = Place<String>;
pub type AQuestion = Question<String>;
pub type ARun = RunRow<String>;

/// A paired computer that has said nothing. Its box id is made from its key.
pub fn computer(key: &str) -> AComputer {
    let mut computer = Computer::new(key.into());
    computer.box_id = Some(box_of(key).as_str().into());
    computer
}

pub fn box_of(key: &str) -> String {
    format!("box-{key}")
}

/// Answers, one after the other: `computer("studio").names(1, &["ada"]).at([here("ada", 2)])`.
pub trait Says: Sized {
    fn names(self, log_position: i64, fonsos: &[&str]) -> Self;
    fn runs(self, rows: impl IntoIterator<Item = ARun>) -> Self;
    fn at(self, places: impl IntoIterator<Item = APlace>) -> Self;
    /// Questions that were read after the last answer about places.
    fn asks(self, questions: impl IntoIterator<Item = AQuestion>) -> Self;
    fn approvals(self, approvals: impl IntoIterator<Item = Approval<String>>) -> Self;
    fn rooms(self, rooms: impl IntoIterator<Item = Room<String>>) -> Self;
    fn silent(self, since: i64) -> Self;
}

impl Says for AComputer {
    fn names(mut self, log_position: i64, fonsos: &[&str]) -> Self {
        let rows = fonsos.iter().map(|fonso| NameRow {
            fonso: (*fonso).into(),
            carry: format!("{fonso} by {}", self.key),
        });
        self.directory = Some(Directory {
            log_position,
            rows: rows.collect(),
        });
        self
    }
    fn runs(mut self, rows: impl IntoIterator<Item = ARun>) -> Self {
        self.running = Some(rows.into_iter().collect());
        self
    }
    fn at(mut self, places: impl IntoIterator<Item = APlace>) -> Self {
        self.places = Some(places.into_iter().collect());
        self
    }
    fn asks(mut self, questions: impl IntoIterator<Item = AQuestion>) -> Self {
        self.questions = Some(Read::new(
            questions.into_iter().collect(),
            self.places.as_deref(),
        ));
        self
    }
    fn approvals(mut self, approvals: impl IntoIterator<Item = Approval<String>>) -> Self {
        self.approvals = Some(approvals.into_iter().collect());
        self
    }
    fn rooms(mut self, rooms: impl IntoIterator<Item = Room<String>>) -> Self {
        self.rooms = Some(rooms.into_iter().collect());
        self
    }
    fn silent(mut self, since: i64) -> Self {
        self.silent_since = Some(since);
        self
    }
}

pub fn running(fonso: &str, session: &str) -> ARun {
    RunRow {
        fonso: fonso.into(),
        running: true,
        board: None,
        pending_ask_count: None,
        latest_activity: None,
        carry: session.to_owned(),
    }
}

pub fn stopped(fonso: &str) -> ARun {
    RunRow {
        running: false,
        ..running(fonso, "stopped")
    }
}

fn place(fonso: &str, status: PlaceStatus, epoch: i64) -> APlace {
    Place {
        fonso: fonso.into(),
        status,
        known: true,
        stale: false,
        epoch,
        holder_box: None,
        holder_name: None,
        rests: None,
        carry: String::new(),
    }
}

pub fn here(fonso: &str, epoch: i64) -> APlace {
    place(fonso, PlaceStatus::HeldHere, epoch)
}

/// "On another computer", without saying which.
pub fn elsewhere(fonso: &str, epoch: i64) -> APlace {
    place(fonso, PlaceStatus::HeldElsewhere, epoch)
}

pub fn resting(fonso: &str, epoch: i64) -> APlace {
    APlace {
        rests: Some("removed_from_account".to_owned()),
        ..elsewhere(fonso, epoch)
    }
}

/// "On the computer with this box id, which calls itself by this name."
pub fn on_box(fonso: &str, epoch: i64, box_id: &str, name: &str) -> APlace {
    APlace {
        holder_box: Some(box_id.into()),
        holder_name: Some(name.to_owned()),
        ..elsewhere(fonso, epoch)
    }
}

/// "On this paired computer."
pub fn on(fonso: &str, epoch: i64, key: &str) -> APlace {
    on_box(fonso, epoch, &box_of(key), key)
}

pub fn archived(fonso: &str, epoch: i64) -> APlace {
    place(fonso, PlaceStatus::Archived, epoch)
}

pub fn other_word(fonso: &str, epoch: i64) -> APlace {
    place(fonso, PlaceStatus::Other, epoch)
}

pub fn unclaimed(fonso: &str) -> APlace {
    APlace {
        known: false,
        ..place(fonso, PlaceStatus::Unclaimed, 0)
    }
}

/// The same answer from a computer that isn't sure of it.
pub fn stale(place: APlace) -> APlace {
    APlace {
        stale: true,
        ..place
    }
}

pub fn ask(id: &str, fonso: &str) -> AQuestion {
    Question {
        id: id.into(),
        revision: 1,
        asker: Some(fonso.into()),
        head: None,
        stops: false,
        readable: true,
        counts: true,
        asked_at: Some(1_000),
        carry: "Which branch?".to_owned(),
    }
}

pub fn card(id: &str, fonso: &str) -> Approval<String> {
    Approval {
        id: id.into(),
        round: Some(1),
        fonso: Some(fonso.into()),
        stops: false,
        readable: true,
        counts: true,
        carry: "Push to main?".to_owned(),
    }
}

pub fn room(id: &str, head_seq: u64, last_activity: Option<i64>) -> Room<String> {
    Room {
        id: id.into(),
        head_seq,
        last_activity,
        carry: id.to_owned(),
    }
}

pub fn key(computer: &str, id: &str) -> ApprovalKey {
    ApprovalKey {
        computer: computer.into(),
        id: id.into(),
    }
}

/// The phone over time: it takes in answers and merges after each, always with the memory of the last time.
pub struct Phone {
    pub known: Known<Texts>,
    pub memory: Memory<Texts>,
    pub list: Merged<Texts>,
}

impl Phone {
    pub fn new(computers: impl IntoIterator<Item = AComputer>) -> Self {
        Self::with_memory(computers, Memory::default())
    }

    pub fn with_memory(
        computers: impl IntoIterator<Item = AComputer>,
        memory: Memory<Texts>,
    ) -> Self {
        let known = Known {
            computers: computers.into_iter().collect(),
        };
        let (list, _) = merge(&known, &memory);
        let mut phone = Self {
            known,
            memory,
            list,
        };
        phone.merge();
        phone
    }

    /// Merges, and checks that merging the same again changes nothing.
    fn merge(&mut self) {
        let before = self.list.clone();
        (self.list, self.memory) = merge(&self.known, &self.memory);
        check_changes(&before.fonsos, &self.list.fonsos);
        check_changes(&before.questions, &self.list.questions);
        check_changes(&before.approvals, &self.list.approvals);
        check_changes(&before.rooms, &self.list.rooms);
        let again = merge(&self.known, &self.memory);
        assert_eq!(
            again.0, self.list,
            "the same answers gave another list the second time"
        );
        assert_eq!(
            again.1, self.memory,
            "the same answers gave another memory the second time"
        );
    }

    /// The next answer of a computer.
    pub fn hears(&mut self, key: &str, answer: impl FnOnce(AComputer) -> AComputer) -> &mut Self {
        let place = self
            .known
            .computers
            .iter()
            .position(|computer| computer.key.as_str() == key)
            .expect("it's paired");
        self.known.computers[place] = answer(self.known.computers[place].clone());
        self.merge();
        self
    }

    pub fn unpairs(&mut self, key: &str) -> &mut Self {
        self.known
            .computers
            .retain(|computer| computer.key.as_str() != key);
        self.merge();
        self
    }

    /// The app is ended and started again: only what is on the disk is left. Questions and approvals never are.
    pub fn starts_again(&mut self) -> &mut Self {
        self.memory = Memory::from_saved(self.memory.saved());
        for computer in &mut self.known.computers {
            computer.questions = None;
            computer.approvals = None;
        }
        self.merge();
        self
    }

    pub fn fonso(&self, fonso: &str) -> &FonsoRow<Texts> {
        fonso_in(&self.list, fonso)
    }

    pub fn place(&self, fonso: &str) -> String {
        place_in(&self.list, fonso)
    }

    pub fn questions(&self) -> Vec<&str> {
        self.list
            .questions
            .iter()
            .map(|row| row.question.as_str())
            .collect()
    }

    pub fn question(&self, id: &str) -> &QuestionRow<Texts> {
        self.list
            .question(&id.into())
            .expect("the question is in the list")
    }

    pub fn badge(&self, fonso: &str) -> Badge {
        self.fonso(fonso).badge
    }
}

/// One merge without any memory.
pub fn merged(computers: impl IntoIterator<Item = AComputer>) -> Merged<Texts> {
    merge(
        &Known {
            computers: computers.into_iter().collect(),
        },
        &Memory::default(),
    )
    .0
}

pub fn fonso_in<'a>(list: &'a Merged<Texts>, fonso: &str) -> &'a FonsoRow<Texts> {
    list.fonsos
        .iter()
        .find(|row| row.fonso.as_str() == fonso)
        .expect("the Fonso is in the list")
}

/// The place in one word: a computer's key, or `?`, `elsewhere`, `archive`, `not running`.
pub fn place_in(list: &Merged<Texts>, fonso: &str) -> String {
    match &fonso_in(list, fonso).location {
        Location::On(computer) => computer.to_string(),
        Location::Resting(computer) => format!("resting on {computer}"),
        Location::NotRunning => "not running".to_owned(),
        Location::Archived => "archive".to_owned(),
        Location::Elsewhere { .. } => "elsewhere".to_owned(),
        Location::Unknown => "?".to_owned(),
    }
}

/// The session of the row that says what the Fonso is doing.
pub fn session_in<'a>(list: &'a Merged<Texts>, fonso: &str) -> Option<&'a str> {
    fonso_in(list, fonso)
        .run
        .as_ref()
        .map(|run| run.carry.as_str())
}

/// Does the steps on the old list, as a screen does.
pub fn apply<R: Keyed + Clone>(before: &[R], steps: &[Change<R>]) -> Vec<R>
where
    R::Key: Debug,
{
    let mut rows = before.to_vec();
    let place = |rows: &[R], key: &R::Key| {
        rows.iter()
            .position(|row| row.key() == key)
            .expect("the row is there")
    };
    for step in steps {
        match step {
            Change::Remove(key) => {
                rows.remove(place(&rows, key));
            }
            Change::Put { after, row } => {
                assert!(
                    rows.iter().all(|other| other.key() != row.key()),
                    "{:?} was put in twice",
                    row.key()
                );
                let index = after.as_ref().map_or(0, |after| place(&rows, after) + 1);
                rows.insert(index, row.clone());
            }
            Change::Replace(row) => {
                let index = place(&rows, row.key());
                rows[index] = row.clone();
            }
        }
    }
    rows
}

/// Checks that the changes between two lists lead from the one to the other. Returns how many there are.
pub fn check_changes<R: Keyed + PartialEq + Clone + Debug>(before: &[R], after: &[R]) -> usize
where
    R::Key: Debug,
{
    let steps = changes(before, after);
    assert_eq!(
        apply(before, &steps),
        after,
        "the changes don't lead to the new list"
    );
    if before == after {
        assert_eq!(steps.len(), 0, "equal lists have changes");
    }
    steps.len()
}

/// Random numbers that are the same in every run (SplitMix64).
///
/// `proptest` would bring some twenty crates into a crate that has none, only to make a failing case smaller. The cases
/// here are small from the beginning.
pub struct Random(u64);

impl Random {
    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    /// True once in `times`.
    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for index in (1..items.len()).rev() {
            items.swap(index, self.below(index + 1));
        }
    }
}

/// Runs a test with many random cases. A failing one says how it's run again alone.
pub fn cases(test: &str, count: u64, mut run: impl FnMut(&mut Random)) {
    struct Repeat<'a>(&'a str, u64);
    impl Drop for Repeat<'_> {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!(
                    "repeat this case: PHONE_MERGE_CASE={} cargo test -p phone-merge {}",
                    self.1, self.0
                );
            }
        }
    }
    let only: Option<u64> = std::env::var("PHONE_MERGE_CASE")
        .ok()
        .map(|case| case.parse().expect("a number"));
    for case in only.map_or(0..count, |case| case..case + 1) {
        let _repeat = Repeat(test, case);
        run(&mut Random(case.wrapping_mul(0xD6E8_FEB8_6659_FD93)));
    }
}
