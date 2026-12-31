//! Replay every recorded ordinary-card story through the phone approval state machine.
//!
//! What the phone got as a list or as a card goes in, a recorded answer is the end of a tap, and after each step the page has
//! to say what the README of the set says about it. Each story is played four times: with its refusals as they were recorded,
//! and with each of them turned into the other forms that a refusal can have. The page has to say the same every time.

use std::collections::{BTreeMap, BTreeSet};

use phone_approval::{
    Answered, By, CardText, Checked, End, Ending, Event, Offer, Page, Place, Reading, Silence,
    State, Who,
};
use phone_approval_fakes::sample;
use serde_json::{Value, json};

use crate::support::{OTHER, OWN, Phone, SECOND, answer_of, bytes, card, check_of, with};

pub(super) const ORDINARY_SETS: [&str; 2] =
    ["phone-ordinary-cards-v1", "phone-ordinary-cards-v1-0.98.0"];

const FILES: [&str; 5] = [
    "consent",
    "tool-permission",
    "macos-permission",
    "sandbox-escape",
    "refusals",
];

/// How a refusal reaches the phone.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Form {
    Recorded,
    /// As a reply with `ok: false`, with the card beside it.
    ReplyWithCard,
    /// The same without the card.
    Reply,
    /// As an error of the call itself.
    Error,
}

/// The steps of a story, in their order.
fn story(set: &str, file: &str, name: &str) -> Vec<Value> {
    let recorded = sample(&format!("{set}/{file}.json"));
    let steps = recorded["steps"]
        .as_array()
        .expect("a story has steps")
        .clone();
    steps
        .into_iter()
        .filter(|step| step["story"] == name)
        .collect()
}

/// The card with this id as it was while it waited. Some stories have it only with its end, which is then taken off, and a
/// card that this phone never got is an invented one.
fn waiting(set: &str, file: &str, id: &str) -> Value {
    fn find(value: &Value, id: &str, found: &mut Vec<Value>) {
        match value {
            Value::Object(members) => {
                if members.get("elicitationId").is_some_and(|this| this == id)
                    && members.contains_key("state")
                {
                    found.push(value.clone());
                }
                members.values().for_each(|value| find(value, id, found));
            }
            Value::Array(values) => values.iter().for_each(|value| find(value, id, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    find(&sample(&format!("{set}/{file}.json")), id, &mut found);
    let place = found
        .iter()
        .position(|card| card["state"] == "pending")
        .unwrap_or(0);
    let known = found.get(place).cloned().unwrap_or_else(|| {
        with(card(), |card| {
            card["elicitationId"] = json!(id);
            card["options"][0]["id"] = json!("allow_once");
        })
    });
    with(known, |card| {
        card["state"] = json!("pending");
        let members = card.as_object_mut().expect("a card is an object");
        for end in [
            "answeredAtMs",
            "answeredBy",
            "answeredChoiceId",
            "answeredDevice",
            "code",
            "outcome",
            "presence",
        ] {
            members.remove(end);
        }
    })
}

/// The page in a few words.
fn words(page: &Page) -> String {
    let mark = |offer: &Offer| format!("{}{}", offer.id, if offer.needs_check { "!" } else { "" });
    let options: Vec<String> = page.options.iter().map(mark).collect();
    let label =
        |label: &Option<CardText>| label.as_ref().map_or("?", |label| &label.text).to_owned();
    let state = match &page.state {
        State::Open {
            without: Some(without),
        } => format!("{without:?}"),
        State::Open { without: None } => format!("open [{}]", options.join(" ")),
        State::Settled(settled) => {
            let how = match &settled.how {
                Ending::Allowed(option) => format!("allowed '{}'", label(option)),
                Ending::Declined(option) => format!("declined '{}'", label(option)),
                Ending::Unclear(option) => format!("unclear '{}'", label(option)),
                Ending::Expired => "expired".to_owned(),
                Ending::Withdrawn => "withdrawn".to_owned(),
                Ending::AccessAdded => "access added".to_owned(),
                Ending::PersonStopped => "stopped by the person".to_owned(),
                Ending::ApprovalRecorded => "approval recorded".to_owned(),
            };
            format!("{how} by {:?}", settled.by)
        }
        other => format!("{other:?}"),
    };
    match &page.line {
        Some(line) => format!("{state}, {line:?}"),
        None => state,
    }
}

struct Player {
    set: &'static str,
    file: &'static str,
    form: Form,
    phone: Phone,
    /// By the computers' clock, where the phone's clock stands.
    clock: i64,
    is_reading: bool,
    told: Vec<String>,
}

impl Player {
    fn new(set: &'static str, file: &'static str, form: Form, clock: i64) -> Self {
        let mut player = Self {
            set,
            file,
            form,
            phone: Phone::new(),
            clock,
            is_reading: false,
            told: Vec::new(),
        };
        player.starts(clock);
        player
    }

    /// Another phone that has heard nothing yet.
    fn starts(&mut self, clock: i64) {
        self.phone = Phone::new();
        self.phone.now.real = clock;
        self.is_reading = false;
    }

    /// The time of the story passes.
    fn until(&mut self, clock: i64) {
        let left = clock - self.phone.now.real;
        if left > 0 {
            self.phone.passes(left);
        }
    }

    fn opens(&mut self, row: Option<&Value>, id: &str) {
        self.phone.opens(row, id);
        self.is_reading = true;
    }

    fn reads(&mut self, card: &Value) {
        if self.is_reading {
            self.phone.reads(card);
            self.is_reading = false;
        } else {
            self.phone.hears(card);
        }
    }

    fn is_open(&self, id: &str) -> bool {
        self.phone.approval.page().is_some_and(|page| page.id == id)
    }

    fn plays(&mut self, step: &Value) {
        let request = &step["request"];
        let reply = &step["reply"];
        let clock = step["clockMs"].as_i64().expect("a moment");
        // What programs and other phones do, this one only hears of.
        if step["route"] != "phone" && step["route"] != "non_operator_phone" {
            return;
        }
        let id = request["params"]["elicitationId"]
            .as_str()
            .unwrap_or_default();
        match request["method"].as_str() {
            Some("consent.list_pending") => {
                self.until(clock);
                let Some(cards) = reply["result"]["records"].as_array() else {
                    // The app's core reads the list. This machine never hears of a refused one.
                    return self.told.push(format!(
                        "list refused: {}",
                        reply["code"].as_str().expect("a code")
                    ));
                };
                if self.phone.approval.page().is_none() {
                    let Some(first) = cards.first() else {
                        return self.told.push("empty list".to_owned());
                    };
                    let id = first["elicitationId"].as_str().expect("an id").to_owned();
                    self.opens(Some(first), &id);
                }
                self.phone.lists(cards);
            }
            Some("consent.get") => {
                self.until(clock);
                if !self.is_open(id) || reply["result"].is_null() {
                    self.opens(None, id);
                }
                match reply.get("result") {
                    Some(card) => self.reads(card),
                    None => {
                        let code = reply["code"].as_str().expect("a code").to_owned();
                        let end = match self.form {
                            // The whole body as it came is taken for the refusal that it is.
                            Form::Error => Reading::Answered(bytes(reply), self.phone.age()),
                            _ => Reading::Refused(code, self.phone.age()),
                        };
                        let number = self.phone.reading.expect("a reading has begun");
                        self.phone.does(Event::Read(number, end));
                        self.is_reading = false;
                    }
                }
            }
            Some("consent.answer") => return self.answers(id, &request["params"], reply, clock),
            other => panic!("the phone never calls {other:?}"),
        }
        self.told.push(words(&self.phone.page()));
    }

    /// The person taps, and the recorded answer comes back.
    fn answers(&mut self, id: &str, params: &Value, reply: &Value, clock: i64) {
        let waiting = waiting(self.set, self.file, id);
        let choice = params["choiceId"].as_str().expect("a choice");
        if !self.is_open(id) || !matches!(self.phone.state(), State::Open { .. }) {
            // The card has ended or isn't here. So this is a phone that hasn't heard of it.
            self.starts(self.clock);
            self.opens(Some(&waiting), id);
            self.reads(&waiting);
        }
        self.phone.waits(SECOND);
        let offered = self.phone.offered();
        let mut option = choice.to_owned();
        if !offered.iter().any(|offer| offer == choice) {
            // This app never sends that. The recorded end is still one that a tap can have.
            assert_eq!(self.phone.taps(choice), [], "{choice} isn't offered");
            let Some(first) = offered.first() else {
                return self.told.push(words(&self.phone.page()));
            };
            if reply["result"]["ok"] == true {
                self.phone.hears(&reply["result"]["elicitation"]);
                return self.told.push(words(&self.phone.page()));
            }
            option = first.clone();
        }
        let mut actions = self.phone.taps(&option);
        if let Some(check) = check_of(&actions) {
            assert_ne!(choice, "deny");
            actions = self.phone.is_checked(check, Checked::Verified);
        } else {
            // Nothing in these stories asks for a check that this app leaves out.
            assert!(params["userPresence"].is_null());
        }
        let (number, sent) = answer_of(&actions).expect("it goes out");
        if option == choice {
            // It's the recorded call, but for the features, and for the check that some stories leave out on purpose.
            let plain = |params: &Value| {
                with(params.clone(), |params| {
                    let members = params.as_object_mut().expect("parameters are an object");
                    members.remove("clientFeatures");
                    members.remove("userPresence");
                })
            };
            assert_eq!(plain(&sent), plain(params));
            let asks = waiting["requirePresence"] == true && choice != "deny";
            assert_eq!(sent["userPresence"] == "verified", asks, "{choice}");
        }
        self.until(clock);
        let end = self.end(reply, &waiting);
        let actions = self.phone.does(Event::Answered(number, end));
        // A refusal that says too little is followed by a reading, which brings the card as it is.
        if crate::support::read_of(&actions).is_some() && self.phone.state() != State::Over {
            let now = &reply["result"]["elicitation"];
            let now = if now.is_null() { &waiting } else { now };
            self.phone.reads(now);
        } else {
            self.is_reading = crate::support::read_of(&actions).is_some();
        }
        self.told.push(words(&self.phone.page()));
    }

    /// The recorded end, in the form that is played.
    fn end(&self, reply: &Value, waiting: &Value) -> Answered {
        let whole = |reply: &Value| Answered::Answered(bytes(reply), self.phone.age());
        let result = &reply["result"];
        let is_error = result.is_null();
        let no = if is_error { reply } else { result };
        if result["ok"] == true {
            return whole(reply);
        }
        let code = no["code"].as_str().expect("a refusal has a code");
        let message = match &no["message"] {
            Value::String(text) => text.clone(),
            Value::Null => String::new(),
            other => other.to_string(),
        };
        let error = || Answered::Refused {
            code: code.to_owned(),
            message: message.clone(),
        };
        match self.form {
            Form::Recorded if is_error => error(),
            Form::Recorded => whole(reply),
            Form::Error => error(),
            Form::Reply => whole(&json!({"result": {"ok": false, "code": code}})),
            Form::ReplyWithCard => {
                let card = no.get("elicitation").unwrap_or(waiting);
                whole(&json!({"result": {"ok": false, "code": code, "elicitation": card}}))
            }
        }
    }
}

/// What the page says after each step of the phone.
fn expected(set: &str) -> BTreeMap<(&'static str, &'static str), Vec<&'static str>> {
    const OPEN: &str = "open [allow_once deny]";
    const CHECKED: &str = "open [allow_once! deny]";
    const COMMAND: &str = "open [run_once decline]";
    const PERMISSION: &str = "open [allow_once allow_scope deny]";
    const YES: &str = "allowed 'Allow once' by ThisPhone";
    const RUN: &str = "allowed 'Run once' by ThisPhone";
    let (lasting, before_denial) = if set.ends_with("-0.98.0") {
        (
            "allowed 'Always allow changes to /example/orchard/notes.md' by ThisPhone",
            OPEN,
        )
    } else {
        ("allowed 'Allow for this task' by ThisPhone", PERMISSION)
    };
    let rows: [(&str, &str, &[&str]); 29] = [
        ("consent", "allowed and read back", &[OPEN, OPEN, YES]),
        (
            "consent",
            "declined",
            &["declined 'Don't allow' by ThisPhone"],
        ),
        // The phone in the three stories of this name sent its first yes without a check. This one never does, so the same
        // refusal tells it that the computer doesn't accept the phone.
        (
            "consent",
            "presence check on approval",
            &[
                CHECKED,
                "open [allow_once! deny], PhoneNotAccepted",
                YES,
                "declined 'Don't allow' by ThisPhone",
            ],
        ),
        ("consent", "the same answer twice", &[YES, YES, YES]),
        (
            "consent",
            "answered by another device",
            &["allowed 'Allow once' by AnotherDevice"],
        ),
        (
            "consent",
            "withdrawn then answered",
            &["withdrawn by Nobody"],
        ),
        (
            "consent",
            "expired then answered",
            &["expired by Nobody", "expired by Nobody"],
        ),
        (
            "consent",
            "changed content replaces the card",
            &[
                "withdrawn by Nobody",
                "withdrawn by Nobody",
                "withdrawn by Nobody",
                OPEN,
            ],
        ),
        ("consent", "same content refreshes expiry", &[OPEN, OPEN]),
        (
            "consent",
            "no-answer and every-computer text",
            &[OPEN, OPEN, OPEN],
        ),
        (
            "consent",
            "unknown id",
            &["Gone(NotThere)", "Gone(NotThere)"],
        ),
        (
            "consent",
            "an unoffered choice",
            &[
                "open [allow_once deny], NotOffered",
                "open [allow_once deny], NotOffered",
            ],
        ),
        (
            "tool-permission",
            "a fonso's three choices",
            &[
                PERMISSION,
                YES,
                PERMISSION,
                lasting,
                before_denial,
                "declined 'Don't allow' by ThisPhone",
            ],
        ),
        (
            "tool-permission",
            "escalated by head with note",
            &[PERMISSION, YES],
        ),
        (
            "tool-permission",
            "still on head leg",
            &["Gone(NotThere)", "Gone(FonsoDecides)"],
        ),
        // The card names no device, and the second answer says only that there was a first one.
        (
            "tool-permission",
            "the same answer twice",
            &[YES, "allowed 'Allow once' by Somebody"],
        ),
        (
            "tool-permission",
            "withdrawn then answered",
            &["withdrawn by Nobody"],
        ),
        (
            "tool-permission",
            "quick session choices",
            &[OPEN, "open [allow_once deny], NotOffered", YES],
        ),
        (
            "tool-permission",
            "presence check on approval",
            &[
                "open [allow_once! allow_scope! deny]",
                "open [allow_once! allow_scope! deny], PhoneNotAccepted",
                YES,
            ],
        ),
        (
            "macos-permission",
            "informational card lifecycle",
            &[
                "OnlyInforms",
                "OnlyInforms",
                "OnlyInforms",
                "withdrawn by Nobody",
                "withdrawn by Nobody",
            ],
        ),
        ("sandbox-escape", "run once", &[COMMAND, RUN]),
        (
            "sandbox-escape",
            "declined",
            &["declined 'Don't run' by ThisPhone"],
        ),
        (
            "sandbox-escape",
            "always allow these programs",
            &[
                "open [run_once always_programs decline]",
                // The second reading didn't declare `sandbox-escape-always`, so it has one option less, and that's a change.
                "open [run_once decline], Changed",
                "allowed 'Always allow these programs for this project' by ThisPhone",
            ],
        ),
        (
            "sandbox-escape",
            "presence check on approval",
            &[
                "open [run_once! decline]",
                "open [run_once! decline], PhoneNotAccepted",
                RUN,
            ],
        ),
        (
            "sandbox-escape",
            "without approval feature",
            &[
                "empty list",
                "Gone(NotThere)",
                "open [run_once decline], PhoneNotAccepted",
                "open [run_once decline], PhoneNotAccepted",
                "open [run_once decline], PhoneNotAccepted",
                "declined 'Don't run' by ThisPhone",
            ],
        ),
        (
            "sandbox-escape",
            "expired then answered",
            &["Over", "Over", "expired by Nobody"],
        ),
        ("sandbox-escape", "the same answer twice", &[RUN, RUN]),
        (
            "refusals",
            "no operator rights",
            &[
                "list refused: elicitation_operator_required",
                "Away, PhoneNotAccepted",
                "open [allow_once deny], PhoneNotAccepted",
                "Away, PhoneNotAccepted",
                "open [allow_once allow_scope deny], PhoneNotAccepted",
                OPEN,
                PERMISSION,
            ],
        ),
        (
            "refusals",
            "malformed client features",
            &[
                "list refused: elicitation_invalid_request",
                "list refused: elicitation_invalid_request",
                "list refused: elicitation_invalid_request",
                "Away",
                "Away",
                "open [allow_once deny], NotAnswered",
                "open [allow_once deny], NotAnswered",
                "open [allow_once deny], NotAnswered",
                "open [allow_once deny], NotAnswered",
            ],
        ),
    ];
    rows.into_iter()
        .map(|(file, name, told)| ((file, name), told.to_vec()))
        .collect()
}

#[test]
fn every_story() {
    let wrong = ORDINARY_SETS
        .into_iter()
        .flat_map(replay_stories)
        .collect::<Vec<_>>();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn replay_stories(set: &'static str) -> Vec<String> {
    let expected = expected(set);
    let mut recorded = BTreeSet::new();
    for file in FILES {
        for step in sample(&format!("{set}/{file}.json"))["steps"]
            .as_array()
            .unwrap()
        {
            recorded.insert((file, step["story"].as_str().unwrap().to_owned()));
        }
    }
    let known: BTreeSet<_> = expected
        .keys()
        .map(|(file, name)| (*file, (*name).to_owned()))
        .collect();
    assert_eq!(
        recorded, known,
        "{set}: a story without a line, or a line without a story"
    );

    let mut wrong = Vec::new();
    for form in [
        Form::Recorded,
        Form::ReplyWithCard,
        Form::Reply,
        Form::Error,
    ] {
        for ((file, name), told) in &expected {
            let steps = story(set, file, name);
            let clock = steps[0]["clockMs"].as_i64().unwrap();
            let mut player = Player::new(set, file, form, clock);
            steps.iter().for_each(|step| player.plays(step));
            if player.told != *told {
                wrong.push(format!(
                    "{set}/{file}: {name} ({form:?})\n  {:#?}\n  and not {told:#?}",
                    player.told
                ));
            }
        }
    }
    wrong
}

/// The card of a step in a story.
fn of(set: &str, file: &str, name: &str, method: &str, count: usize) -> Value {
    let steps = story(set, file, name).into_iter();
    let mut found =
        steps.filter(|step| step["route"] == "phone" && step["request"]["method"] == method);
    found.nth(count).expect("there is such a step")["reply"]["result"].clone()
}

/// The other device was first, and it chose the same. The computer says `ok` to ours, too.
#[test]
fn the_same_choice_from_another_device_first() {
    for set in ORDINARY_SETS {
        same_choice_from_another_device(set);
    }
}

fn same_choice_from_another_device(set: &str) {
    let reply = of(
        set,
        "consent",
        "answered by another device",
        "consent.answer",
        0,
    );
    let theirs = reply["elicitation"].clone();
    assert_eq!(
        (&theirs["answeredDevice"], &theirs["answeredChoiceId"]),
        (&json!(OTHER), &json!("allow_once"))
    );
    let mut phone = Phone::with(&waiting(set, "consent", "el_6"));
    let (number, _) = answer_of(&phone.taps("allow_once")).unwrap();
    phone.is_answered(
        number,
        bytes(&json!({"result": {"ok": true, "alreadyAnswered": true, "elicitation": theirs}})),
    );
    let State::Settled(settled) = phone.state() else {
        panic!("it has ended");
    };
    assert_eq!(settled.by, By::AnotherDevice);
    assert_ne!(OWN, OTHER);
}

#[test]
fn an_end_that_moves() {
    for set in ORDINARY_SETS {
        end_that_moves(set);
    }
}

fn end_that_moves(set: &str) {
    let name = "same content refreshes expiry";
    let (first, second) = (
        of(set, "consent", name, "consent.get", 0),
        of(set, "consent", name, "consent.get", 1),
    );
    let end = |card: &Value| card["expiresAtMs"].as_i64().unwrap();
    let mut phone = Phone::with(&first);
    let before = phone.page();
    phone.hears(&second);
    let page = phone.page();
    let (End::At(old), End::At(new)) = (before.end, page.end) else {
        panic!("both have an end");
    };
    assert_eq!(new - old, end(&second) - end(&first));
    assert_eq!(
        (page.version, page.line),
        (before.version, None),
        "it's no change of the card"
    );
}

#[test]
fn a_card_and_the_one_that_replaces_it() {
    for set in ORDINARY_SETS {
        card_and_replacement(set);
    }
}

fn card_and_replacement(set: &str) {
    let name = "changed content replaces the card";
    let old = of(set, "consent", name, "consent.get", 0);
    let list = of(set, "consent", name, "consent.list_pending", 0);
    let mut phone = Phone::with(&waiting(set, "consent", "el_9"));
    phone.lists(list["records"].as_array().unwrap());
    phone.reads(&old);
    let State::Settled(settled) = phone.state() else {
        panic!("it was withdrawn");
    };
    assert_eq!(
        (settled.how, settled.replaced_by.as_deref()),
        (Ending::Withdrawn, Some("el_10"))
    );
    assert_eq!(phone.page().id, "el_9");
}

#[test]
fn what_the_cards_say() {
    for set in ORDINARY_SETS {
        cards_texts(set);
    }
}

fn cards_texts(set: &str) {
    let name = "no-answer and every-computer text";
    let words = CardText {
        text: "If you don't answer, the dashboard stays closed.".to_owned(),
        at: phone_approval::At::Card("no_answer".into()),
    };
    let page = Phone::with(&of(set, "consent", name, "consent.get", 0)).page();
    assert_eq!(page.silence, Silence::Words(words));
    assert_eq!(page.place, Place::On("studio".to_owned()));
    let page = Phone::with(&of(set, "consent", name, "consent.get", 1)).page();
    let everywhere = Place::EveryComputer {
        asked_on: "studio".to_owned(),
    };
    assert_eq!(page.place, everywhere);
    assert_eq!(
        page.silence,
        Silence::Option(CardText {
            text: "Don't allow".to_owned(),
            at: phone_approval::At::Card("options/deny/label".into())
        })
    );

    let page = Phone::with(&of(
        set,
        "tool-permission",
        "escalated by head with note",
        "consent.get",
        0,
    ))
    .page();
    let Some(Who::Worker { of: fonso, .. }) = page.who else {
        panic!("a worker asks");
    };
    assert_eq!(fonso.name.as_deref(), Some("Cedar"));
    let note = "River needs the seed inventory for the spring plan";
    assert_eq!(
        page.what.unwrap().note,
        Some(CardText {
            text: note.to_owned(),
            at: phone_approval::At::AsWritten
        })
    );

    // It ends by itself, and nothing on it can be tapped before.
    let mut phone = Phone::with(&of(
        set,
        "macos-permission",
        "informational card lifecycle",
        "consent.get",
        0,
    ));
    let page = phone.page();
    assert_eq!(
        (page.end, page.silence, page.options.len()),
        (End::Never, Silence::NotSaid, 0)
    );
    for option in ["allow_once", "deny", ""] {
        assert_eq!(phone.taps(option), []);
    }
}

/// Once the computer lets the phone read again, the page doesn't go on saying that it doesn't.
#[test]
fn rights_that_come_back() {
    let mut phone = Phone::new();
    let number = phone.opens(None, "el_1");
    let end = Reading::Refused("elicitation_not_owner".to_owned(), phone.age());
    phone.does(Event::Read(number, end));
    assert_eq!(words(&phone.page()), "Away, PhoneNotAccepted");
    phone.does(Event::LookAgain);
    phone.reads(&card());
    assert_eq!(words(&phone.page()), "open [allow deny]");
}
