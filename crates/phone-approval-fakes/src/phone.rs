//! Use this pretend phone to drive an approval page without an app, a network, or a real clock.
//! It can open cards, feed the page events, and advance time on demand.

use phone_approval::{
    Action, Age, AnswerId, Answered, Approval, Came, CheckId, Checked, Draws, Event, Listed,
    Millis, Names, Now, Offer, Opening, Page, ReadId, Reading, RowsId, SecondKey, SignEnd, SignId,
    State, Tap,
};
use phone_signed::OwnFonso;
use serde_json::{Value, json};
use service_answers::Json;

use crate::{sample, signed_cards::HERE};

/// A second in milliseconds.
pub const SECOND: Millis = 1_000;
/// A minute in milliseconds.
pub const MINUTE: Millis = 60 * SECOND;

/// The computer that the tests open a card on.
pub const STUDIO: &str = "computer-studio";
/// The fingerprint of the pretend phone.
pub const OWN: &str = "11111111111111111111111111111111";
/// The fingerprint of another device.
pub const OTHER: &str = "22222222222222222222222222222222";
/// Where the time of day stands at first. The phone and the computer agree unless a test says otherwise.
pub const START: Millis = 1_800_000_000_000;

/// Wraps the value as the service's raw JSON. Panics if serialization fails.
pub fn json_of(value: &Value) -> Json {
    let raw = serde_json::value::to_raw_value(value).expect("it's JSON");
    Json::from(raw)
}

/// Serializes a value to JSON bytes for a service reply.
pub fn bytes(value: &Value) -> Vec<u8> {
    value.to_string().into_bytes()
}

/// Reads the card at a JSON pointer in a recorded file. An empty pointer means `/result`.
/// Panics if the file can't be read as JSON or the pointer finds nothing.
pub fn sample_card(path: &str, pointer: &str) -> Value {
    let pointer = if pointer.is_empty() {
        "/result"
    } else {
        pointer
    };
    let found = sample(path).pointer(pointer).cloned();
    found.unwrap_or_else(|| panic!("{path} has nothing at {pointer}"))
}

/// An ordinary card that is over ten minutes after [`START`].
pub fn card() -> Value {
    json!({
        "elicitationId": "el_1",
        "kind": "consent",
        "title": "Allow app access",
        "prompt": "Lark wants to use the garden calendar.",
        "target": {"kind": "app", "label": "Garden calendar"},
        "facts": [{"label": "Reads", "value": "All entries"}],
        "options": [
            {"id": "allow", "label": "Allow once", "effect": "grant"},
            {"id": "deny", "label": "Not now", "effect": "decline"},
        ],
        "default": "deny",
        "onExpiry": "deny",
        "state": "pending",
        "createdAtMs": START - MINUTE,
        "expiresAtMs": START + 10 * MINUTE,
        "requesterLabel": "reserved:example",
        "requesterName": "Garden Helper",
        "subject": {"agentId": "agent-lark", "headAgentId": "agent-lark", "label": "Lark"},
    })
}

/// The same with a dangerous option.
pub fn dangerous() -> Value {
    with(card(), |card| {
        let danger = json!({"id": "all", "label": "Use the whole computer", "effect": "grant", "group": "danger"});
        card["options"].as_array_mut().expect("a list").push(danger);
    })
}

/// The same with something to choose.
pub fn choosing() -> Value {
    with(card(), |card| {
        card["picksDigest"] = json!("digest one");
        card["cardPicks"] = json!({"sections": [
            {"key": "calendars", "kind": "calendar", "label": "Calendars", "itemNoun": "calendar", "min": 1, "max": 2,
             "options": [{"id": "a", "label": "Orchard"}, {"id": "b", "label": "Greenhouse"}, {"id": "c", "label": "Home"}]},
            {"key": "chats", "kind": "chat", "label": "Chats", "min": 0, "max": 1,
             "options": [{"id": "x", "label": "Garden Club"}, {"id": "y", "label": "Family"}]},
        ]});
    })
}

/// Applies a change to a card and returns the changed card.
pub fn with<R>(mut card: Value, change: impl FnOnce(&mut Value) -> R) -> Value {
    change(&mut card);
    card
}

/// The card, answered with this option by the device with this fingerprint, if it's one with a fingerprint.
/// Panics if `card` is not a JSON object.
pub fn answered(card: &Value, option: &str, device: Option<&str>) -> Value {
    with(card.clone(), |card| {
        card["state"] = json!("answered");
        card["answeredChoiceId"] = json!(option);
        card["answeredAtMs"] = json!(START + SECOND);
        if let Some(device) = device {
            card["answeredDevice"] = json!(device);
        }
    })
}

/// Returns a copy of the card with the given state. Panics if `card` is not a JSON object.
pub fn ended(card: &Value, state: &str) -> Value {
    with(card.clone(), |card| card["state"] = json!(state))
}

/// The card as it stands in a reply. It never says there whether its computer takes one signature for several things.
fn in_a_reply(card: &Value) -> Value {
    with(card.clone(), |card| {
        card.as_object_mut()
            .expect("a card")
            .remove("signatureList");
    })
}

/// The bytes of a successful answer that returns this card. Panics if `card` is not an object.
pub fn yes(card: &Value) -> Vec<u8> {
    let card = in_a_reply(card);
    bytes(&json!({"result": {"ok": true, "alreadyAnswered": false, "elicitation": card}}))
}

/// The bytes of a refused answer with this code and an optional card.
/// Panics if a supplied card is not an object.
pub fn no(code: &str, card: Option<&Value>) -> Vec<u8> {
    let mut reply = json!({"ok": false, "code": code});
    if let Some(card) = card {
        reply["elicitation"] = in_a_reply(card);
    }
    bytes(&json!({ "result": reply }))
}

/// The phone's display names for the studio computer and its requester, Lark.
pub fn names() -> Names {
    Names {
        computer: "studio".to_owned(),
        computers: phone_signed::Place {
            own_fonsos: vec![own_fonso("agent-lark", "Lark")],
            ..phone_signed::Place::default()
        },
        ..Names::default()
    }
}

/// This phone's own name for a Fonso.
pub fn own_fonso(id: &str, name: &str) -> OwnFonso {
    OwnFonso {
        agent_id: id.to_owned(),
        name: name.to_owned(),
    }
}

/// The names for a card of the computer with this vault.
pub fn from_the_vault(mut names: Names, vault: &str) -> Names {
    names.computers.this_vault = Some(vault.to_owned());
    names
}

/// The app on a phone.
pub struct Phone {
    /// The approval page's state machine.
    pub approval: Approval,
    /// The phone's wall and monotonic clocks.
    pub now: Now,
    /// The last reading that has begun.
    pub reading: Option<ReadId>,
    /// The vault of the computer that the cards come from, as the pairing says it.
    pub vault: String,
    /// How it stands with the second key at that computer.
    pub second: SecondKey,
    /// Not everything on a page is in sight at once. Then a test says by itself which rows were on the screen.
    pub has_a_small_screen: bool,
}

impl Default for Phone {
    fn default() -> Self {
        Self::new()
    }
}

impl Phone {
    /// Starts a phone at [`START`], paired with the studio computer, with no card open.
    pub fn new() -> Self {
        Self::new_with_draws(Draws::default())
    }

    /// Starts a phone without an open card, drawing the requested optional parts of the page.
    pub fn new_with_draws(draws: Draws) -> Self {
        let now = Now {
            steady: 5_000_000,
            real: START,
        };
        Self {
            approval: Approval::with_draws(now, draws),
            now,
            reading: None,
            vault: HERE.to_owned(),
            second: SecondKey::Not,
            has_a_small_screen: false,
        }
    }

    /// A phone with this card open from the list, read once, and long enough for a tap.
    /// Panics if the card lacks a string id or opening it starts no read.
    pub fn with(card: &Value) -> Self {
        Self::with_draws(card, Draws::default())
    }

    /// Opens and reads a card on a phone drawing the requested optional parts of the page.
    pub fn with_draws(card: &Value, draws: Draws) -> Self {
        let mut phone = Self::new_with_draws(draws);
        phone.opens(Some(card), id(card));
        phone.reads(card);
        phone.waits(SECOND);
        phone
    }

    /// Opens a card. Gives back the number of the reading that begins.
    /// Panics if opening starts no read.
    pub fn opens(&mut self, card: Option<&Value>, id: &str) -> ReadId {
        let card = card.map(|card| self.came(card));
        let actions = self.does(Event::Open(Opening {
            computer: STUDIO.to_owned(),
            id: id.to_owned(),
            card,
            names: from_the_vault(names(), &self.vault),
            own_device: Some(OWN.to_owned()),
        }));
        read_of(&actions).expect("a card is read when it's opened")
    }

    /// Feeds an event to the page and returns its actions, marking visible rows as read on a large screen.
    pub fn does(&mut self, event: Event) -> Vec<Action> {
        let mut actions = self.approval.handle(event, self.now);
        while let Some(rows) = self.rows_in_sight() {
            actions.extend(self.approval.handle(Event::RowsWereRead(rows), self.now));
        }
        self.reading = read_of(&actions).or(self.reading);
        actions
    }

    /// Rows on the page that a large screen shows at once, and that it hasn't spoken of yet.
    fn rows_in_sight(&self) -> Option<RowsId> {
        let page = self.approval.page().filter(|_| !self.has_a_small_screen)?;
        let mut rows = page
            .options
            .iter()
            .filter_map(|its| its.signs.as_ref()?.rows);
        let rows = rows.find(|rows| !rows.on_a_sheet && !rows.was_read)?;
        Some(rows.id)
    }

    /// The age of a reply received now, without an estimate of the computer's clock.
    pub fn age(&self) -> Age {
        Age {
            asked: self.now.steady,
            clock_ahead: None,
        }
    }

    /// Wraps a card as a notice from the studio computer. Panics if the card can't be serialized.
    pub fn came(&self, card: &Value) -> Came {
        Came {
            computer: STUDIO.to_owned(),
            card: json_of(card),
            age: self.age(),
        }
    }

    /// A notice about a card arrives.
    /// Panics if the card can't be serialized.
    pub fn hears(&mut self, card: &Value) -> Vec<Action> {
        let came = self.came(card);
        self.does(Event::Came(came))
    }

    /// Delivers the computer's list of cards and returns the page's actions.
    /// Panics if a card can't be serialized.
    pub fn lists(&mut self, cards: &[Value]) -> Vec<Action> {
        let age = self.age();
        self.does(Event::Listed(Listed {
            computer: STUDIO.to_owned(),
            cards: cards.iter().map(json_of).collect(),
            age,
        }))
    }

    /// The reading that is under way brings this card.
    /// Panics if no read has started.
    pub fn reads(&mut self, card: &Value) -> Vec<Action> {
        let number = self.reading.expect("a reading has begun");
        let end = Reading::Answered(bytes(&json!({ "result": card })), self.age());
        self.does(Event::Read(number, end))
    }

    /// The page as it stands now. Panics if no page is open.
    pub fn page(&self) -> Page {
        self.approval.page().expect("a page is open")
    }

    /// The state shown on the page. Panics if no page is open.
    pub fn state(&self) -> State {
        self.page().state
    }

    /// The offer with this id. Panics if the page is closed or doesn't offer it.
    pub fn offer(&self, option: &str) -> Offer {
        let found = self
            .page()
            .options
            .into_iter()
            .find(|offer| offer.id == option);
        found.unwrap_or_else(|| panic!("{option} isn't offered: {:#?}", self.page()))
    }

    /// The ids of what is offered.
    /// Panics if no page is open.
    pub fn offered(&self) -> Vec<String> {
        (self.page().options.into_iter())
            .map(|offer| offer.id)
            .collect()
    }

    /// A tap on what the page shows now.
    /// Panics if no page is open.
    pub fn taps(&mut self, option: &str) -> Vec<Action> {
        let page = self.page();
        self.does(Event::Tap(Tap {
            version: page.version,
            choices: page.choices,
            option: option.to_owned(),
        }))
    }

    /// Toggles a choice on the current page and returns the resulting actions.
    /// Panics if no page is open.
    pub fn picks(&mut self, section: &str, thing: &str, on: bool) -> Vec<Action> {
        let version = self.page().version;
        self.does(Event::Pick {
            version,
            section: section.to_owned(),
            thing: thing.to_owned(),
            on,
        })
    }

    /// Delivers the result of an owner check at the current time.
    pub fn is_checked(&mut self, number: CheckId, end: Checked) -> Vec<Action> {
        self.does(Event::Checked(number, end, self.now.steady))
    }

    /// The device's prompt for a signature ends now.
    pub fn is_signed(&mut self, number: SignId, end: SignEnd) -> Vec<Action> {
        self.does(Event::Signed(number, end, self.now.steady))
    }

    /// The computer answers.
    pub fn is_answered(&mut self, number: AnswerId, reply: Vec<u8>) -> Vec<Action> {
        let age = self.age();
        self.does(Event::Answered(number, Answered::Answered(reply, age)))
    }

    /// Lets the time pass, and wakes the machine whenever it wants to be.
    /// Panics if the machine asks to wake again without advancing its wake time.
    pub fn waits(&mut self, span: Millis) -> Vec<Action> {
        let end = self.now.steady + span;
        let mut actions = Vec::new();
        while let Some(at) = self.approval.wake_at().filter(|at| *at <= end) {
            self.passes((at - self.now.steady).max(0));
            actions.extend(self.does(Event::Tick));
            let wake = self.approval.wake_at();
            assert!(
                wake.is_none_or(|wake| wake > self.now.steady),
                "it wakes for ever"
            );
        }
        self.passes(end - self.now.steady);
        actions
    }

    /// The time passes, and nobody wakes the machine.
    pub fn passes(&mut self, span: Millis) {
        self.now.steady += span;
        self.now.real += span;
    }
}

/// The card's id. Panics if `elicitationId` is missing or isn't a string.
pub fn id(card: &Value) -> &str {
    card["elicitationId"].as_str().expect("a card has an id")
}

/// The reading that begins.
pub fn read_of(actions: &[Action]) -> Option<ReadId> {
    actions.iter().find_map(|action| match action {
        Action::Read(number, _) => Some(*number),
        _ => None,
    })
}

/// The check that begins.
pub fn check_of(actions: &[Action]) -> Option<CheckId> {
    actions.iter().find_map(|action| match action {
        Action::Check(check) => Some(check.number),
        _ => None,
    })
}

/// The answer that goes out, with its parameters.
/// Panics if it isn't a `consent.answer` call to the studio computer with JSON parameters.
pub fn answer_of(actions: &[Action]) -> Option<(AnswerId, Value)> {
    actions.iter().find_map(|action| match action {
        Action::Answer { number, call, .. } => {
            assert_eq!(
                (call.service, call.operation),
                ("cingulate", "consent.answer")
            );
            assert_eq!(call.computer, STUDIO);
            let params = serde_json::from_str(&call.params).expect("the parameters are JSON");
            Some((*number, params))
        }
        _ => None,
    })
}

/// Numbers that look random and are the same in every run of a case.
pub struct Random(u64);

impl Random {
    /// Starts a repeatable sequence for this case number.
    pub fn new(case: u64) -> Self {
        Self(case.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5DEE_CE66)
    }

    /// The next number in the sequence.
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    /// From 0 up to and without `end`.
    /// Panics if `end` is zero.
    pub fn below(&mut self, end: u64) -> u64 {
        self.next_u64() % end
    }

    /// True one time in `count` on average. Panics if `count` is zero.
    pub fn one_in(&mut self, count: u64) -> bool {
        self.below(count) == 0
    }

    /// Picks one of the items. Panics if the slice is empty.
    pub fn of<'a, T>(&mut self, some: &'a [T]) -> &'a T {
        &some[self.below(some.len() as u64) as usize]
    }
}

/// Runs a test with many random cases on a few threads. When a case fails, the hint names the test
/// and the `PHONE_APPROVAL_CASE` value that reruns it alone.
///
/// `PHONE_APPROVAL_CASES` asks for another number of them, for a longer search than fits into every test run.
/// Panics if an override isn't a `u64` or a case panics.
pub fn cases(test: &str, count: u64, run: impl Fn(u64) + Sync) {
    struct Repeat<'a>(&'a str, u64);
    impl Drop for Repeat<'_> {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!("repeat test {} with PHONE_APPROVAL_CASE={}", self.0, self.1);
            }
        }
    }
    let number = |name| {
        let number = std::env::var(name).ok();
        number.map(|number| number.parse::<u64>().expect("a number"))
    };
    if let Some(only) = number("PHONE_APPROVAL_CASE") {
        return run(only);
    }
    let count = number("PHONE_APPROVAL_CASES").unwrap_or(count);
    const THREADS: u64 = 4;
    std::thread::scope(|scope| {
        for first in 0..THREADS {
            let run = &run;
            scope.spawn(move || {
                for case in (first..count).step_by(THREADS as usize) {
                    let repeat = Repeat(test, case);
                    run(case);
                    drop(repeat);
                }
            });
        }
    });
}
