//! Invented lives: one page, a computer, a person who presses anything that stands there, and a second device. Requests and answers take their
//! time, overtake each other and get lost.
//!
//! What has to hold is checked against what the computer really did and against what has really come to the phone, never against what the crate
//! says about itself.

use project_move::{
    ASSIGN, Came, Move, Offers, Order, PLACES, PREVIEW, PreviewId, SendId, Sheet, SheetId, View,
};
use sentences::{Language, text};
use serde_json::{Value, json};

use crate::{
    computer::{Change, Computer, GARDEN, HOME, ORCHARD, PROJECT, Person},
    phone::{BOTH, button, says, studio},
};

/// The same numbers in every run, so that a failure comes back.
struct Dice(u64);

impl Dice {
    fn next(&mut self, below: usize) -> usize {
        // The generator SplitMix64: small, and the same on every machine.
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        usize::try_from((mixed ^ (mixed >> 31)) % u64::try_from(below).unwrap()).unwrap()
    }

    fn one<T: Clone>(&mut self, of: &[T]) -> T {
        of[self.next(of.len())].clone()
    }

    fn once_in(&mut self, times: usize) -> bool {
        self.next(times) == 0
    }
}

/// How often something happened, so that no promise holds only because nothing ever did.
#[derive(Debug, Default)]
struct Seldom {
    sent: u32,
    sent_again: u32,
    moved: u32,
    /// The computer answered a key that it knew.
    repeated: u32,
    lost_before: u32,
    lost_after: u32,
    /// The phone gave up waiting, and the request came to the computer later.
    given_up: u32,
    declined: u32,
    changed: u32,
    blocked: u32,
    refused: u32,
    not_known: u32,
    /// The list has shown what the lost answer would have said.
    seen_in_list: u32,
    elsewhere: u32,
    old_presses: u32,
    old_answers: u32,
    old_lists: u32,
    broken: u32,
    opened_again: u32,
    new_pages: u32,
    offers_gone: u32,
    /// A move of a page that had been closed since.
    moved_behind: u32,
    settled_at_the_end: u32,
}

#[derive(Clone, Debug)]
enum What {
    Preview(PreviewId),
    Send(SendId, String),
    Places,
}

/// A request on its way, or its answer.
#[derive(Clone, Debug)]
struct Flight {
    what: What,
    params: Value,
    answer: Option<Value>,
    /// The phone doesn't wait for it any more.
    is_given_up: bool,
}

/// What the computer has said about the place, with the number of the list.
type Word = Option<(u64, Option<String>)>;

struct Life<'d> {
    computer: Computer,
    page: Move,
    now: i64,
    dice: &'d mut Dice,
    count: &'d mut Seldom,
    flights: Vec<Flight>,
    keys: u32,
    /// The key of the press that this page waits for.
    pressed: Option<String>,
    /// All sheets that stood there, with a button that could be pressed.
    sheets: Vec<Sheet>,
    /// The newest list that has come, and the newest word after a move.
    listed: Word,
    told: Word,
    is_offered: bool,
    is_open: bool,
}

/// The sentences of this preview, made here once more from the plain rules of the page.
fn wanted(preview: &Value) -> Vec<String> {
    let names: Vec<&str> = (preview["fonsos"].as_array().unwrap().iter())
        .map(|one| one["name"].as_str().unwrap())
        .collect();
    let stays = "Its folders and its own memories stay with it.";
    let come = match names[..] {
        [] => String::new(),
        [one] => format!("{one} comes along. "),
        [one, two] => format!("{one} and {two} come along. "),
        [one, two, three] => format!("{one}, {two} and {three} come along. "),
        [one, two, three, ..] => {
            let more = names.len() - 3;
            format!("{one}, {two}, {three} and {more} more come along. ")
        }
    };
    let to = preview["to"]["name"].as_str().unwrap();
    let mut wanted = vec![format!("{come}{stays}")];
    wanted.push(match preview["from"]["name"].as_str() {
        Some(from) => format!(
            "Rules and memories that all of {from} shares stay there. From now on, those of {to} count."
        ),
        None => format!("From now on, the rules and memories that all of {to} shares count."),
    });
    let links = preview["crossing_links"].as_array().unwrap();
    for link in links.iter().take(2) {
        let name = |member: &str| link[member].as_str().map(str::to_owned);
        let (fonso, supervisor) = (name("fonso").unwrap(), name("supervisor").unwrap());
        let place = name("workspace").map_or_else(String::new, |place| format!(" in {place}"));
        wanted.push(format!(
            "{fonso} reports to {supervisor}{place}. That ends with the move, and {fonso} then reports to you."
        ));
    }
    match links.len().saturating_sub(2) {
        0 => {}
        1 => wanted.push("1 more Fonso reports to somebody who stays behind. That ends too, and that Fonso then reports to you.".into()),
        more => wanted.push(format!("{more} more Fonsos report to somebody who stays behind. That ends too, and they then report to you.")),
    }
    wanted
}

impl Life<'_> {
    fn view(&self) -> View {
        self.page.view()
    }

    /// Takes the orders. None of them may move the project, because nobody has pressed.
    fn takes(&mut self, orders: Vec<Order>) {
        for order in orders {
            let (what, params) = match order {
                Order::ReadPlaces => (What::Places, Value::Null),
                Order::Preview { id, params } => (What::Preview(id), params),
                Order::Send { .. } => panic!("something went out by itself"),
            };
            self.goes_out(what, params);
        }
        self.looks();
    }

    fn goes_out(&mut self, what: What, params: Value) {
        self.flights.push(Flight {
            what,
            params,
            answer: None,
            is_given_up: false,
        });
    }

    /// What the row shows after this word of the computer.
    fn name_of(&self, word: &Word) -> Option<String> {
        let (_, place) = word.as_ref()?;
        let place = place.as_ref()?;
        if place == "(none)" {
            return Some("No workspace".to_owned());
        }
        let mut spaces = self.computer.workspaces.iter();
        spaces.find(|one| one.0 == *place).map(|one| one.1.clone())
    }

    /// What has to hold for everything that is drawn.
    fn looks(&mut self) {
        let view = self.view();
        assert!(view.list.is_none() || view.sheet.is_none());
        // The newest word of the computer, and nothing else. After a move of an earlier page there can be a newer one that only the list brings.
        let newest = |word: &Word| word.as_ref().map(|(number, _)| *number);
        let said = if newest(&self.told) > newest(&self.listed) {
            &self.told
        } else {
            &self.listed
        };
        let shown = view.row.name.as_ref().map(text);
        let name = self.name_of(said);
        assert_eq!(shown, name, "the row says something else than the computer");

        let is_waiting = view.waits_for.is_some();
        assert_eq!(is_waiting, view.row.is_working);
        assert!(
            !is_waiting || self.pressed.is_some(),
            "it waits for nothing"
        );
        if let Some(sheet) = view.sheet {
            let said = says(&sheet);
            assert!(!said.is_empty() || sheet.is_working);
            if said == ["It isn’t known yet whether it was moved."] {
                assert!(self.pressed.is_some());
                let target = text(&sheet.title);
                let there = shown.unwrap_or_default();
                assert!(
                    !target.ends_with(&format!("into {there}?")),
                    "the list knows it: {target}"
                );
            }
            if button(&sheet).is_some() && !self.sheets.iter().any(|old| old.number == sheet.number)
            {
                self.sheets.push(sheet);
            }
        }
    }

    /// A press on the sheet with this number, whichever stands there now.
    fn presses(&mut self, number: SheetId) {
        let stood = self.view().sheet;
        self.keys += 1;
        let key = format!("press-{}", self.keys);
        let orders = self.page.presses(number, &key);
        let Some(stood) = stood.filter(|stood| stood.number == number) else {
            assert_eq!(orders, [], "a press on an older sheet");
            self.count.old_presses += 1;
            return;
        };
        let label = button(&stood);
        let mut rest = Vec::new();
        for order in orders {
            let Order::Send {
                id,
                key: sent,
                params,
            } = order
            else {
                rest.push(order);
                continue;
            };
            assert_eq!(params["requestKey"], json!(sent));
            self.count.sent += 1;
            match label.as_deref() {
                // Exactly what stood there.
                Some("Move") => {
                    assert_eq!(sent, key, "a new press has a new key");
                    let digest = params["planDigest"].as_str().unwrap();
                    let preview = self.computer.previews[digest].clone();
                    assert_eq!(says(&stood), wanted(&preview));
                    assert_eq!(preview["blocked_by"], json!([]));
                    assert_eq!(params["workspaceId"], preview["to"]["id"]);
                    let title = format!(
                        "Move {} into {}?",
                        preview["project"]["name"].as_str().unwrap(),
                        preview["to"]["name"].as_str().unwrap()
                    );
                    assert_eq!(text(&stood.title), title);
                }
                // The same press once more.
                Some("Try again") => {
                    assert_eq!(says(&stood), ["It isn’t known yet whether it was moved."]);
                    assert_eq!(Some(&sent), self.pressed.as_ref());
                    self.count.sent_again += 1;
                }
                other => panic!("{other:?} sends something"),
            }
            self.pressed = Some(sent.clone());
            self.goes_out(What::Send(id, sent), params);
        }
        self.takes(rest);
    }

    fn person(&mut self) {
        let view = self.view();
        match self.dice.next(12) {
            0 | 1 => self.page.changes(),
            2..=4 if view.list.is_some() => {
                let to = self.dice.one(&[GARDEN, HOME, ORCHARD, "wk-nowhere"]);
                let orders = self.page.chooses(to);
                self.takes(orders);
            }
            5..=8 => {
                if let Some(sheet) = view.sheet {
                    self.presses(sheet.number);
                }
            }
            9 if !self.sheets.is_empty() => {
                let old = self.dice.next(self.sheets.len());
                self.presses(self.sheets[old].number);
            }
            10 if self.dice.once_in(3) => {
                self.page.closes();
                // A sheet that says “It isn’t known yet” ends its press when it's closed.
                if !self.view().row.is_working {
                    self.forgets_what_is_over();
                }
            }
            11 if self.dice.once_in(if view.row.is_working { 3 } else { 10 }) => {
                self.opens_again();
            }
            _ => {}
        }
        self.looks();
    }

    /// Asks the page whether it still has a press, by its row and by the sheet behind it.
    fn forgets_what_is_over(&mut self) {
        let view = self.view();
        if view.waits_for.is_some() || view.sheet.is_some() {
            return;
        }
        // A press whose end nobody knows stands behind “Change”.
        self.page.changes();
        let has_press = self.view().sheet.is_some();
        if view.list.is_none() && self.view().list.is_some() {
            self.page.closes();
        }
        if view.row.change.is_some() && !has_press {
            self.pressed = None;
        }
    }

    fn opens_again(&mut self) {
        if self.dice.once_in(2) {
            self.page.leaves();
            self.is_open = false;
            self.count.opened_again += 1;
            // Answers come while it's closed.
            for _ in 0..self.dice.next(3) {
                self.pressed = None;
                self.flies();
            }
        } else {
            // After a restart nothing is known.
            self.page = Move::new(PROJECT, "Harbour walk", studio(), Language::English);
            self.page.set_offers(BOTH);
            (self.listed, self.told) = (None, None);
            self.sheets.clear();
            self.count.new_pages += 1;
        }
        self.pressed = None;
        self.is_open = true;
        let orders = self.page.opens();
        self.takes(orders);
    }

    /// Something that this phone has no part in.
    fn somebody(&mut self) {
        let change = match self.dice.next(9) {
            0 | 1 => Change::Moves(Some(self.dice.one(&[GARDEN, HOME, ORCHARD]))),
            2 if self.dice.once_in(4) => Change::Moves(None),
            3 => {
                let name = self.dice.one(&["Wren", "Hazel", "Linden"]);
                let project = self.dice.one(&["pj-beds", "pj-pears", PROJECT]);
                Change::TakesName(name, project)
            }
            4 | 5 => Change::FreesName(self.dice.one(&["pj-beds", "pj-pears"])),
            6 => Change::Links(
                self.dice.one(&["Juniper", "Wren", "Hazel"]),
                self.dice.one(&[None, Some("Cedar")]),
            ),
            7 => Change::Renames(self.dice.one(&["Harbour walk", "Harbour"])),
            _ => {
                self.computer.hub = self.dice.one(&[
                    None,
                    None,
                    Some("hub_unavailable"),
                    Some("hub_not_ready"),
                    Some("hub_write_unsettled"),
                ]);
                self.computer.refuses = self.dice.one(&[
                    None,
                    None,
                    None,
                    Some(("write_not_permitted", None)),
                    Some(("odd", Some("Odd."))),
                ]);
                self.computer.person = self.dice.one(&[
                    Person::Agrees,
                    Person::Agrees,
                    Person::Declines,
                    Person::CantBeAsked,
                ]);
                return;
            }
        };
        if self.dice.once_in(4) {
            self.computer.changes_while_asking = Some(change);
        } else {
            self.computer.somebody(&change);
        }
    }

    /// One request or one answer goes on, in any order.
    fn flies(&mut self) {
        if self.flights.is_empty() {
            return;
        }
        let at = self.dice.next(self.flights.len());
        let mut flight = self.flights.swap_remove(at);
        let Some(answer) = flight.answer.take() else {
            self.arrives(flight);
            return;
        };
        let is_move = matches!(flight.what, What::Send(..));
        if self.dice.once_in(6) {
            self.count.lost_after += u32::from(is_move);
            if !flight.is_given_up {
                self.comes(&flight, Came::Nothing);
            }
            return;
        }
        let mut bytes = answer.to_string().into_bytes();
        if self.dice.once_in(20) {
            self.count.broken += 1;
            let half = bytes.len() / 2;
            bytes.truncate(half);
        }
        self.comes(&flight, Came::Said(&bytes));
    }

    fn arrives(&mut self, mut flight: Flight) {
        let is_move = matches!(flight.what, What::Send(..));
        match self.dice.next(12) {
            0 => {
                self.count.lost_before += u32::from(is_move);
                let came = self.dice.one(&[Came::Nothing, Came::NotSent]);
                if !flight.is_given_up {
                    self.comes(&flight, came);
                }
                return;
            }
            // The phone stops waiting, and the request still goes on.
            1..=3 if is_move && !flight.is_given_up => {
                self.count.given_up += 1;
                flight.is_given_up = true;
                self.comes(&flight, Came::Nothing);
                self.flights.push(flight);
                return;
            }
            _ => {}
        }
        let operation = match &flight.what {
            What::Places => PLACES,
            What::Preview(_) => PREVIEW,
            What::Send(_, key) => {
                let asked = self.computer.questions.len();
                let waits_for = self.view().waits_for;
                let (moves, repeated) = (self.computer.moves.len(), self.computer.repeated);
                let answer = self.computer.answers(ASSIGN, &flight.params);
                self.count.repeated += self.computer.repeated - repeated;
                if self.computer.moves.len() > moves {
                    self.count.moved += 1;
                    self.count.moved_behind += u32::from(self.pressed.as_ref() != Some(key));
                }
                // The question on the phone is the one that the page has named for this press.
                if let Some((of, code)) = self.computer.questions.get(asked)
                    && self.pressed.as_ref() == Some(of)
                    && let Some(waits_for) = waits_for
                {
                    assert_eq!(code, waits_for);
                }
                let code = answer["code"].as_str().unwrap_or_default();
                match code {
                    "" => {}
                    "operator_approval_stale" => self.count.changed += 1,
                    "operator_declined" | "operator_presence_unavailable" => {
                        self.count.declined += 1;
                    }
                    _ => self.count.refused += 1,
                }
                let mut keys: Vec<&String> =
                    self.computer.moves.iter().map(|(key, _)| key).collect();
                keys.sort_unstable();
                keys.dedup();
                assert_eq!(
                    keys.len(),
                    self.computer.moves.len(),
                    "one press moved twice"
                );
                flight.answer = Some(answer);
                self.flights.push(flight);
                return;
            }
        };
        flight.answer = Some(self.computer.answers(operation, &flight.params));
        self.flights.push(flight);
    }

    /// The end of a request comes to the page.
    fn comes(&mut self, flight: &Flight, came: Came<'_>) {
        let read = |came: Came<'_>| match came {
            Came::Said(bytes) => serde_json::from_slice::<Value>(bytes).ok(),
            _ => None,
        };
        match &flight.what {
            What::Places => {
                if let Some(list) = read(came) {
                    let list = &list["result"];
                    let number = list["generation"].as_u64().unwrap();
                    let projects = list["projects"].as_array().unwrap();
                    let ours = projects.iter().find(|one| one["projectId"] == PROJECT);
                    let place = ours.map(|ours| {
                        let place = ours["workspaceId"].as_str();
                        place.unwrap_or("(none)").to_owned()
                    });
                    let newest = [&self.listed, &self.told];
                    let newest = newest.into_iter().flatten().map(|(number, _)| *number);
                    if newest.max().is_none_or(|newest| newest <= number) {
                        self.listed = Some((number, place));
                    } else {
                        self.count.old_lists += 1;
                    }
                }
                let before = self.view();
                self.page.set_places(came);
                let after = self.view();
                if before.row.is_working && !after.row.is_working && after.sheet.is_none() {
                    self.count.seen_in_list += 1;
                }
            }
            What::Preview(id) => {
                let orders = self.page.previewed(id, came);
                self.count.old_answers +=
                    u32::from(orders.is_empty() && self.view().list.is_some());
                let sheet = self.view().sheet;
                self.count.blocked += u32::from(sheet.is_some_and(|sheet| sheet.main.is_none()));
                self.takes(orders);
            }
            What::Send(id, key) => {
                let is_waiting = self.view().row.is_working && self.pressed.as_ref() == Some(key);
                let answer = read(came).filter(|answer| answer["result"].is_object());
                let orders = self.page.ended(self.now, id, came);
                if let Some(answer) = answer {
                    let number = answer["result"]["generation"].as_u64().unwrap();
                    let place = answer["result"]["workspaceId"].as_str().unwrap();
                    let word = (number, Some(place.to_owned()));
                    let newest = [&self.listed, &self.told];
                    let newest = newest.into_iter().flatten().map(|(number, _)| *number);
                    let is_news = newest.max().is_none_or(|newest| newest < number);
                    // Of a press that the page has forgotten, it may leave the word to the list, and then it has to read one.
                    let name = self.view().row.name.as_ref().map(text);
                    let is_taken = is_waiting || name == self.name_of(&Some(word.clone()));
                    if is_news && is_taken {
                        self.told = Some(word);
                    }
                    assert!(!self.is_open || orders == [Order::ReadPlaces]);
                }
                self.takes(orders);
            }
        }
        self.forgets_what_is_over();
        self.looks();
    }

    fn passes(&mut self, seconds: i64) {
        for _ in 0..seconds {
            self.now += 1_000;
            let before = self.view().row.is_working;
            let orders = self.page.time(self.now);
            self.takes(orders);
            let is_over = before && !self.view().row.is_working;
            self.count.not_known += u32::from(is_over);
        }
    }

    fn lives(&mut self) {
        let orders = self.page.opens();
        self.takes(orders);
        for _ in 0..260 {
            match self.dice.next(20) {
                0 => self.somebody(),
                1 if self.dice.once_in(8) => {
                    let gone = self.dice.one(&[
                        Offers::default(),
                        Offers {
                            assign: false,
                            ..BOTH
                        },
                    ]);
                    self.page.set_offers(gone);
                    self.is_offered = false;
                    self.count.offers_gone += 1;
                    self.forgets_what_is_over();
                }
                2 if !self.is_offered => {
                    self.page.set_offers(BOTH);
                    self.is_offered = true;
                }
                3 | 4 => {
                    let seconds = self.dice.one(&[1, 3, 12, 31]);
                    self.passes(seconds);
                }
                5..=11 => self.person(),
                _ => self.flies(),
            }
            self.looks();
            let place = self.computer.place().flatten();
            let elsewhere = self.pressed.is_some() && place == Some(ORCHARD);
            self.count.elsewhere += u32::from(elsewhere);
        }
        self.ends_well();
    }

    /// From now on everybody is there and answers, and nobody else changes anything.
    fn ends_well(&mut self) {
        self.computer.hub = None;
        self.computer.refuses = None;
        self.computer.changes_while_asking = None;
        self.computer.person = Person::Agrees;
        self.page.set_offers(BOTH);
        let was_waiting = self.view().row.is_working;
        for _ in 0..80 {
            for flight in std::mem::take(&mut self.flights) {
                let mut flight = flight;
                let answer = match flight.answer.take() {
                    Some(answer) => answer,
                    None => {
                        let operation = match &flight.what {
                            What::Places => PLACES,
                            What::Preview(_) => PREVIEW,
                            What::Send(..) => ASSIGN,
                        };
                        self.computer.answers(operation, &flight.params)
                    }
                };
                let bytes = answer.to_string().into_bytes();
                self.comes(&flight, Came::Said(&bytes));
            }
            self.passes(1);
        }
        let view = self.view();
        assert!(!view.row.is_working, "it waits for ever");
        self.count.settled_at_the_end += u32::from(was_waiting);
        // The app reads the list now and then.
        if !was_waiting {
            let list = self.computer.places();
            let flight = Flight {
                what: What::Places,
                params: Value::Null,
                answer: None,
                is_given_up: false,
            };
            self.comes(&flight, Came::Said(list.to_string().as_bytes()));
        }
        let place = self.computer.place().flatten().map(|place| {
            let mut spaces = self.computer.workspaces.iter();
            spaces.find(|one| one.0 == place).unwrap().1.clone()
        });
        assert_eq!(
            self.view().row.name.as_ref().map(text),
            Some(place.unwrap_or_else(|| "No workspace".into())),
            "the page shows another place"
        );
        // And the person can still move it, whatever stands there.
        for _ in 0..8 {
            if let Some(sheet) = self.view().sheet {
                if text(&sheet.title).ends_with("into Orchard?") && button(&sheet).is_some() {
                    self.presses(sheet.number);
                } else {
                    self.page.closes();
                }
            } else {
                self.page.changes();
                let orders = self.page.chooses(ORCHARD);
                self.takes(orders);
            }
            for _ in 0..3 {
                for mut flight in std::mem::take(&mut self.flights) {
                    self.computer.fonsos.retain(|one| one.project != "pj-pears");
                    let answer = flight.answer.take().unwrap_or_else(|| match &flight.what {
                        What::Places => self.computer.places(),
                        What::Preview(_) => self.computer.answers(PREVIEW, &flight.params),
                        What::Send(..) => self.computer.answers(ASSIGN, &flight.params),
                    });
                    let bytes = answer.to_string().into_bytes();
                    self.comes(&flight, Came::Said(&bytes));
                }
            }
            let is_there = self.view().row.name.as_ref().map(text) == Some("Orchard".into());
            if is_there && self.view().sheet.is_none() {
                assert_eq!(self.computer.place(), Some(Some(ORCHARD)));
                return;
            }
        }
        panic!("it can't be moved any more: {:?}", self.view());
    }
}

/// Says which life it was when one of them fails.
struct Seed(u64);

impl Drop for Seed {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!("in the life {}", self.0);
        }
    }
}

/// For many more of them: `LIVES=100000 cargo test --release -p project-move lives`. `FROM=4711 LIVES=4712` is a single one.
#[test]
fn whatever_happens_a_press_moves_what_it_showed_and_once() {
    let mut count = Seldom::default();
    let lives = std::env::var("LIVES").map_or(400, |lives| lives.parse().unwrap());
    let from = std::env::var("FROM").map_or(0, |from| from.parse().unwrap());
    for seed in from..lives {
        let _says_which = Seed(seed);
        let mut dice = Dice(seed);
        let mut page = Move::new(PROJECT, "Harbour walk", studio(), Language::English);
        page.set_offers(BOTH);
        let mut life = Life {
            computer: Computer::new(),
            page,
            now: 0,
            dice: &mut dice,
            count: &mut count,
            flights: Vec::new(),
            keys: 0,
            pressed: None,
            sheets: Vec::new(),
            listed: None,
            told: None,
            is_offered: true,
            is_open: true,
        };
        life.lives();
    }
    let said = format!("{count:?}");
    println!("{said}");
    let counts = said.split(|ch: char| !ch.is_ascii_digit());
    let is_often = |count: &str| count.parse::<u32>().unwrap() > 5;
    let all_often = counts.filter(|one| !one.is_empty()).all(is_often);
    assert!(all_often || from > 0, "{said}");
}
