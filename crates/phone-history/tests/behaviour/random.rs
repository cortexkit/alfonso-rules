//! Three computers whose answers come late, twice or not at all, with entries of the same millisecond, deletes in the middle, and
//! choices that change while a part is on its way. After each step the list is compared with what the computers have written down
//! and told.

use std::{
    cmp::Reverse,
    collections::{BTreeSet, HashSet},
};

use crate::support::*;

/// A question on its way, or its answer.
#[derive(Clone)]
struct Flight {
    ask: Ask,
    /// What the computer has answered, once it was asked.
    answer: Option<Told>,
    /// It has arrived once already.
    is_repeat: bool,
}

#[derive(Clone)]
struct Told {
    body: Value,
    /// Every entry with a smaller number was written down by then.
    known: u64,
    /// How often the history had been deleted by then.
    deleted: u32,
}

/// A delete between the yes and its end.
struct Delete {
    id: CallId,
    computer: usize,
    was_done: bool,
}

struct World {
    phone: Phone,
    written: [Written; 3],
    /// How many entries each computer has ever written. That's the number of the next one.
    numbers: [u64; 3],
    /// How often each history was deleted, and how often it had been when somebody said yes to it here.
    deleted: [u32; 3],
    deleted_at_yes: [u32; 3],
    /// How often it had been when the phone was told of it last, and when it was before that yes. Between this and the yes nobody
    /// can know when somebody else has deleted it.
    deleted_when_told: [u32; 3],
    told_at_yes: [u32; 3],
    /// The clock of all computers.
    clock: Millis,
    flights: Vec<Flight>,
    deletes: Vec<Delete>,
    /// The last question for a first part to each computer.
    first: [Option<AskId>; 3],
    /// What the answer to it knew, and the same for the list on the screen.
    heard: [Option<u64>; 3],
    shown: [Option<u64>; 3],
    before: Option<Before>,
    /// What the page has said at least once, so that nobody trusts a world in which it never happens.
    met: BTreeSet<String>,
    story: Vec<String>,
}

/// The page after the last step.
struct Before {
    choices: Choices,
    ids: Vec<Id>,
    deleted: [u32; 3],
    is_quiet: bool,
}

impl Drop for World {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let start = self.story.len().saturating_sub(40);
            eprintln!("{}", self.story[start..].join("\n"));
        }
    }
}

/// The computer of an entry and its number there.
type Id = (usize, u64);

type Place = (Reverse<Millis>, Reverse<usize>, Reverse<u64>);

fn id(text: &str) -> Id {
    let (computer, number) = text.split_once('-').unwrap();
    (computer.parse().unwrap(), number.parse().unwrap())
}

fn id_in(entry: &Value) -> Id {
    id(entry["id"].as_str().unwrap())
}

/// The order of the list: by time, then by the key of the computer, and then as the computer has them. The keys stand in the
/// alphabet the other way round than the numbers here.
fn place(at: Millis, (computer, number): Id) -> Place {
    (Reverse(at), Reverse(computer), Reverse(number))
}

fn place_of(entry: &Value) -> Place {
    place(entry["answeredAtMs"].as_i64().unwrap(), id_in(entry))
}

fn which(computer: &ComputerKey) -> usize {
    (0..3).find(|one| key(*one) == *computer).unwrap()
}

fn fits(entry: &Value, choices: &Choices) -> bool {
    let is_person = entry["answeredBy"]["kind"] == "person";
    let by = match choices.by {
        Whose::You => is_person,
        Whose::YourFonsos => !is_person,
        Whose::Everybody => true,
    };
    let fonso = choices.fonso.as_ref().map(FonsoId::as_str);
    by && fonso.is_none_or(|fonso| is_for(entry, &json!(fonso)))
}

/// The parameters for these choices, without a cursor.
fn wanted(choices: &Choices) -> Value {
    let by = match choices.by {
        Whose::You => json!("person"),
        Whose::YourFonsos => json!("fonso"),
        Whose::Everybody => Value::Null,
    };
    let fonso = choices.fonso.as_ref().map(FonsoId::as_str);
    with(
        json!({"limit": 50}),
        json!({"answered_by": by, "agent_id": fonso}),
    )
}

impl World {
    fn new() -> Self {
        let mut world = Self {
            phone: Phone::opened(3),
            written: Default::default(),
            numbers: [0; 3],
            deleted: [0; 3],
            deleted_at_yes: [0; 3],
            deleted_when_told: [0; 3],
            told_at_yes: [0; 3],
            clock: NOON,
            flights: Vec::new(),
            deletes: Vec::new(),
            first: [None; 3],
            heard: [None; 3],
            shown: [None; 3],
            before: None,
            met: BTreeSet::new(),
            story: Vec::new(),
        };
        world.takes_orders([false; 3]);
        world
    }

    fn says(&mut self, what: impl Into<String>) {
        self.story.push(what.into());
    }

    fn passes(&mut self, time: Millis) {
        self.clock += time;
        self.phone.now += time;
    }

    fn writes(&mut self, computer: usize, random: &mut Random) {
        let id = format!("{computer}-{}", self.numbers[computer]);
        self.numbers[computer] += 1;
        let by = match random.once_in(2) {
            true => json!({"kind": "person", "device": "phone-1"}),
            false => json!({"kind": "fonso", "agentId": "cedar"}),
        };
        let fonso = *random.one_of(&["cedar", "marble"]);
        let mut more =
            json!({"subject": {"agentId": fonso}, "answeredBy": by, "summary": "The same words"});
        if random.once_in(5) {
            // A service has asked for one Fonso or for both.
            let about = *random.one_of(&[&["cedar"][..], &["marble"], &["cedar", "marble"]]);
            let vault = json!({"label": "Credential Vault"});
            more = with(more, json!({"subject": vault, "about": about}));
        }
        self.says(format!("{id} is written at {}: {more}", self.clock - NOON));
        self.written[computer]
            .entries
            .push(with(entry(&id, self.clock), more));
    }

    /// What is written down goes, and one entry says so.
    fn deletes(&mut self, computer: usize) {
        let id = format!("{computer}-{}", self.numbers[computer]);
        self.numbers[computer] += 1;
        self.deleted[computer] += 1;
        self.says(format!("{computer} is deleted, and {id} remains"));
        self.written[computer].entries = vec![json!({
            "id": id, "answeredAtMs": self.clock, "kind": "history_deleted",
            "answeredBy": {"kind": "person", "device": "tablet-1"},
        })];
    }

    fn state(&self, computer: usize) -> Option<Deleting> {
        let mut all = self.phone.page().deletions.into_iter();
        let its = all.find(|one| one.computer.key == key(computer));
        its.map(|one| one.state)
    }

    fn are_checked(&self) -> [bool; 3] {
        std::array::from_fn(|one| self.state(one) == Some(Deleting::Checking))
    }

    /// Takes what the phone wants to be done. `were_checked` says for which computers it was already finding out what became of a
    /// delete.
    fn takes_orders(&mut self, were_checked: [bool; 3]) {
        let choices = self.phone.page().choices;
        let person = Choices {
            by: Whose::You,
            fonso: None,
        };
        let mut asks = Vec::new();
        for order in self.phone.history.orders() {
            match order {
                Order::Check { .. } => panic!("it's taken where the yes is given"),
                Order::Delete {
                    id,
                    computer,
                    params,
                    ..
                } => {
                    assert_eq!(params, r#"{"userPresence":"verified"}"#);
                    self.deletes.push(Delete {
                        id,
                        computer: which(&computer),
                        was_done: false,
                    });
                }
                Order::Ask {
                    id,
                    computer,
                    params,
                } => asks.push(Ask {
                    id,
                    computer: which(&computer),
                    params,
                }),
            }
        }
        let are_checked = self.are_checked();
        for (at, ask) in asks.iter().enumerate() {
            let computer = ask.computer;
            let params: Value = serde_json::from_str(&ask.params).unwrap();
            let is_first = params.get("before").is_none();
            let plain = with(params, json!({"before": null}));
            // Both can be asked in the same words. The one that finds out comes after the one for the list.
            let is_last = asks[at + 1..].iter().all(|one| one.computer != computer);
            let finds_out = are_checked[computer]
                && is_last
                && (!were_checked[computer] || !is_first && plain != wanted(&choices));
            let its = if finds_out { &person } else { &choices };
            assert_eq!(plain, wanted(its), "nothing of another choice is asked for");
            if is_first && !finds_out {
                self.first[computer] = Some(ask.id);
                self.heard[computer] = None;
            }
            self.says(format!("-> {ask:?}"));
        }
        self.flights.extend(asks.into_iter().map(|ask| Flight {
            ask,
            answer: None,
            is_repeat: false,
        }));
    }

    /// The computer answers a question that is on its way.
    fn answers(&mut self, at: usize, random: &mut Random) -> Told {
        let flight = &mut self.flights[at];
        let computer = flight.ask.computer;
        let (written, known) = (&self.written[computer], self.numbers[computer]);
        let deleted = self.deleted[computer];
        let clock = self.clock;
        let told = flight.answer.get_or_insert_with(|| {
            let most = *random.one_of(&[1, 2, 3, 7, 50]);
            let mut body = written.answer(&flight.ask.params, most, clock);
            if !flight.ask.params.contains("before") && random.once_in(12) {
                // The first entry was too large for this part, so only the cursor leads on.
                let top = json!(format!("before {known}"));
                body = with(body, json!({"entries": [], "next_before": top}));
            }
            Told {
                body,
                known,
                deleted,
            }
        });
        told.clone()
    }

    fn arrives(&mut self, at: usize, random: &mut Random) {
        let told = self.answers(at, random);
        let flight = self.flights.remove(at);
        let (id, computer) = (flight.ask.id, flight.ask.computer);
        let entries = told.body["entries"].as_array().unwrap().iter();
        let ids: Vec<&str> = entries.map(|entry| entry["id"].as_str().unwrap()).collect();
        let next = told.body.get("next_before");
        self.says(format!("<- {id:?} of {computer}: {ids:?}, {next:?}"));
        if self.first[computer] == Some(id) && !flight.is_repeat {
            self.heard[computer] = Some(told.known);
        }
        if !flight.is_repeat {
            self.deleted_when_told[computer] = self.deleted_when_told[computer].max(told.deleted);
        }
        let was_checked = self.are_checked()[computer];
        self.phone.hears(&flight.ask, &told.body);
        if was_checked && self.state(computer) == Some(Deleting::StillThere) {
            assert!(told.deleted <= self.deleted_at_yes[computer]);
        }
        if random.once_in(6) {
            self.flights.push(Flight {
                is_repeat: true,
                ..flight
            });
        }
    }

    fn is_lost(&mut self, at: usize) {
        let flight = self.flights.remove(at);
        self.says(format!("<- nothing for {:?}", flight.ask.id));
        if !flight.is_repeat {
            self.phone.hears_nothing(&flight.ask);
        }
    }

    fn delete_ends(&mut self, at: usize, random: &mut Random) {
        let mut delete = self.deletes.remove(at);
        let computer = delete.computer;
        if random.once_in(2) {
            self.deletes(computer);
            delete.was_done = true;
        }
        let end = match (delete.was_done, random.below(4)) {
            (_, 0 | 1) => End::NotKnown,
            (true, _) => End::Answer(br#"{"deleted": 1}"#),
            (false, 2) => End::NotSent,
            (false, _) => End::Refused("elicitation_presence_required", None),
        };
        self.says(format!("the delete on {computer} ends: {end:?}"));
        let unexpected = self.phone.history.ended(delete.id, end, self.phone.now);
        assert_eq!(unexpected, None);
    }

    fn step(&mut self, random: &mut Random) {
        let now = self.phone.now;
        let mut were_checked = self.are_checked();
        let flight = |all: &[Flight], random: &mut Random| {
            (!all.is_empty()).then(|| random.below(all.len()))
        };
        match random.below(32) {
            0..=4 => {
                // Often in the same millisecond, on one computer or on two.
                self.passes(random.below(3) as Millis);
                let computer = random.below(3);
                self.writes(computer, random);
            }
            5..=14 => {
                if let Some(at) = flight(&self.flights, random) {
                    self.arrives(at, random);
                }
            }
            15 | 16 => {
                if let Some(at) = flight(&self.flights, random) {
                    self.answers(at, random);
                }
            }
            17 => {
                if let Some(at) = flight(&self.flights, random) {
                    self.is_lost(at);
                }
            }
            18..=21 => {
                self.says("more");
                self.phone.history.more(now);
            }
            22 => {
                self.says("refresh");
                self.phone.history.refresh(now);
            }
            23 => {
                let by = *random.one_of(&[Whose::You, Whose::YourFonsos, Whose::Everybody]);
                self.says(format!("{by:?}"));
                self.phone.history.choose_by(by, now);
            }
            24 if random.once_in(2) => {
                let fonso = *random.one_of(&[None, Some("cedar"), Some("marble")]);
                self.says(format!("{fonso:?}"));
                (self.phone.history).choose_fonso(fonso.map(FonsoId::from), now);
            }
            25 => {
                let computer = random.below(3);
                self.says(format!("{computer} is there"));
                self.phone.history.is_there(&key(computer), now);
            }
            26 => {
                self.says("back in front");
                self.phone.history.came_back(now);
            }
            27 => {
                let time = *random.one_of(&[100, 1_000, 5_000, 60_000]);
                self.says(format!("{time} ms"));
                self.clock += time;
                self.phone.waits(time);
                let wake = self.phone.history.wake_at();
                assert!(wake.is_none_or(|at| at > self.phone.now), "{wake:?}");
            }
            28 if random.once_in(3) => {
                self.passes(1);
                self.deletes(random.below(3));
            }
            29 if random.once_in(2) => {
                let computer = random.below(3);
                self.phone.history.press_delete(&key(computer));
                if let Some(question) = self.phone.history.question().cloned() {
                    self.says(format!("yes to a delete on {computer}"));
                    assert!(self.phone.history.confirm(question.id));
                    assert!(!self.phone.history.confirm(question.id), "only once");
                    self.deleted_at_yes[computer] = self.deleted[computer];
                    self.told_at_yes[computer] = self.deleted_when_told[computer];
                    // The phone asks the person who they are, and that takes a while.
                    self.passes(1);
                    let Some(Order::Check { id, .. }) = self.phone.history.orders().pop() else {
                        panic!("a check of the person");
                    };
                    (self.phone.history).checked(id, Checked::Verified, self.phone.now);
                    self.passes(1);
                }
            }
            30 if !self.deletes.is_empty() => {
                let at = random.below(self.deletes.len());
                self.delete_ends(at, random);
            }
            31 if random.once_in(3) => {
                let about = *random.one_of(&[None, Some("cedar")]);
                self.says(format!("the page of {about:?} opens"));
                self.phone.history.open(about.map(FonsoId::from), now);
                self.before = None;
                were_checked = [false; 3];
            }
            _ => {}
        }
        self.takes_orders(were_checked);
        self.is_right();
    }

    fn is_right(&mut self) {
        let page = self.phone.page();
        if page.is_reading {
            assert!(page.rows.is_empty() && page.empty.is_none());
            self.shown = [None; 3];
        } else if !page.is_refreshing {
            self.shown = self.heard;
        }
        let named: BTreeSet<usize> = self.phone.named().into_iter().map(|(one, _)| one).collect();
        let ids: Vec<Id> = page.rows.iter().map(|row| id(&id_of(row))).collect();
        is_in_order(&page, &ids);
        has_no_other_choice(&page);
        self.has_no_hole(&page, &ids, &named);
        self.has_not_moved(&page, &ids, &named);
        if page.empty.is_some() {
            assert!(named.is_empty() && page.rows.is_empty());
            for computer in 0..3 {
                let known = self.shown[computer].expect("it was asked");
                let is_known = |one: &&Value| id_in(one).1 < known;
                let its = self.written[computer].entries.iter().filter(is_known);
                assert_eq!(its.filter(|one| fits(one, &page.choices)).count(), 0);
            }
        }
        let whys = page.notes.iter().map(|note| format!("{:?}", note.why));
        let states = page.deletions.iter().map(|one| format!("{:?}", one.state));
        let empty = page.empty.map(|empty| format!("{empty:?}"));
        self.met.extend(whys.chain(states).chain(empty));
        for deletion in &page.deletions {
            let computer = which(&deletion.computer.key);
            if deletion.state == Deleting::Done {
                assert!(self.deleted[computer] > self.told_at_yes[computer]);
            }
        }
        self.before = Some(Before {
            choices: page.choices,
            ids,
            deleted: self.deleted,
            is_quiet: named.is_empty() && !page.is_reading && !page.is_refreshing,
        });
    }

    /// None is missing between two that are shown, unless its computer is named. And even then its own have no hole.
    fn has_no_hole(&self, page: &Page, ids: &[Id], named: &BTreeSet<usize>) {
        let all: HashSet<&Id> = ids.iter().collect();
        for computer in 0..3 {
            let Some(known) = self.shown[computer] else {
                assert!(page.is_reading || named.contains(&computer));
                continue;
            };
            let last = match named.contains(&computer) {
                true => ids.iter().rposition(|(its, _)| *its == computer),
                false => ids.len().checked_sub(1),
            };
            let Some(last) = last else { continue };
            let end = place(page.rows[last].at, ids[last]);
            for entry in &self.written[computer].entries {
                let id = id_in(entry);
                if place_of(entry) <= end && id.1 < known && fits(entry, &page.choices) {
                    assert!(all.contains(&id), "{id:?} is missing in {ids:?}");
                }
            }
        }
    }

    /// Two rows never change places, and none goes away but by a delete or for a gap that is named. What is older comes in below.
    fn has_not_moved(&self, page: &Page, ids: &[Id], named: &BTreeSet<usize>) {
        let Some(before) = (self.before.as_ref()).filter(|one| one.choices == page.choices) else {
            return;
        };
        let (old, new): (HashSet<_>, HashSet<_>) =
            (before.ids.iter().collect(), ids.iter().collect());
        let mut is_whole = true;
        for (computer, number) in before.ids.iter().filter(|id| !new.contains(id)) {
            let is_excused = named.contains(computer) || self.deleted[*computer] > 0;
            assert!(is_excused, "{computer}-{number} has gone");
            is_whole = false;
        }
        let stayed = before.ids.iter().filter(|id| new.contains(id));
        assert!(stayed.eq(ids.iter().filter(|id| old.contains(id))));
        if before.is_quiet && is_whole && before.deleted == self.deleted {
            assert_eq!(ids[..before.ids.len()], before.ids);
        }
    }

    /// Every computer answers now, and the person scrolls to the end.
    fn comes_to_an_end(&mut self, random: &mut Random) {
        let mut is_read_anew = false;
        for round in 0.. {
            assert!(round < 20_000, "it never ends");
            let were_checked = self.are_checked();
            if !self.deletes.is_empty() {
                self.delete_ends(0, random);
            } else if !self.flights.is_empty() {
                self.arrives(0, random);
            } else if !is_read_anew {
                is_read_anew = true;
                self.says("refresh");
                self.phone.history.refresh(self.phone.now);
            } else if self.phone.page().more == More::Can {
                self.says("more");
                self.phone.history.more(self.phone.now);
                assert_eq!(self.phone.page().more, More::Loading, "scrolling leads on");
            } else {
                break;
            }
            self.takes_orders(were_checked);
            self.is_right();
        }
        let page = self.phone.page();
        assert_eq!(page.notes, []);
        let mut all: Vec<&Value> = (self.written.iter())
            .flat_map(|written| &written.entries)
            .filter(|entry| fits(entry, &page.choices))
            .collect();
        all.sort_by_key(|entry| place_of(entry));
        let shown = page.rows.iter().map(|row| id(&id_of(row)));
        assert!(shown.eq(all.iter().map(|entry| id_in(entry))));
        assert_eq!(page.empty.is_some(), all.is_empty());
    }
}

/// By time, and no entry twice. Those of one computer stand as it has them.
fn is_in_order(page: &Page, ids: &[Id]) {
    let places: Vec<_> = (page.rows.iter().zip(ids))
        .map(|(row, id)| place(row.at, *id))
        .collect();
    assert!(places.is_sorted_by(|one, next| one < next), "{places:?}");
}

fn has_no_other_choice(page: &Page) {
    let whose = match page.choices.by {
        Whose::You => Some(true),
        Whose::YourFonsos => Some(false),
        Whose::Everybody => None,
    };
    for row in page.rows.iter() {
        assert!(whose.is_none_or(|is_you| is_you == matches!(row.by, By::You(_))));
        let fonso = match &row.who {
            Who::Fonso(fonso) => Some(&fonso.id),
            _ => None,
        };
        let wanted = page.choices.fonso.as_ref();
        let mut its = fonso
            .into_iter()
            .chain(row.for_whom.iter().map(|one| &one.id));
        assert!(wanted.is_none_or(|wanted| its.any(|one| one == wanted)));
    }
}

/// `PHONE_HISTORY_CASES` runs another number of them, for a longer look after a change of the rules.
#[test]
fn whatever_happens_the_list_has_no_hole_that_nobody_names() {
    let count = std::env::var("PHONE_HISTORY_CASES").ok();
    let mut met = BTreeSet::new();
    cases(
        count.map_or(400, |count| count.parse().unwrap()),
        |random| {
            let mut world = World::new();
            for _ in 0..random.below(40) {
                let computer = random.below(3);
                world.passes(random.below(3) as Millis);
                world.writes(computer, random);
            }
            for _ in 0..200 {
                world.step(random);
            }
            world.comes_to_an_end(random);
            met.append(&mut world.met);
        },
    );
    let all = [
        "Checking",
        "Done",
        "NoneOfThese",
        "NotKnown",
        "NotReached",
        "NotVerified",
        "NothingYet",
        "Reading",
        "Sending",
        "StillThere",
        "Unreached",
    ];
    assert!(met.iter().eq(all), "{met:?}");
}
