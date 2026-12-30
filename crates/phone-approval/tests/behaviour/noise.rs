//! Cards with anything in them. Whatever comes: never a panic, and never a yes to something that the page doesn't show.
//!
//! The judge here reads the card in its own way and knows nothing of how the crate does it.

use phone_approval::{
    Action, Answered, CardText, Checked, Event, Kind, Offer, Page, Place, ProgramsAre, Reading,
    TextEnd, TextIs,
};
use phone_approval_fakes::sample;
use serde_json::{Value, json};

use crate::choice_support::{asks_who, to_anna};
use crate::support::{
    OWN, Phone, Random, SECOND, answer_of, answered, bytes, card, cases, check_of, choosing,
    dangerous, with, yes,
};
use crate::texts::opening_of;

/// Whether a member at this place says something about what a yes allows, or about who asks. Numbers stand for places in a
/// list.
fn matters(place: &str) -> bool {
    let names: Vec<&str> = (place.split('/').skip(1))
        .map(|name| {
            if name.parse::<usize>().is_ok() {
                "#"
            } else {
                name
            }
        })
        .collect();
    match names[..] {
        [name] => [
            "elicitationId",
            "kind",
            "state",
            "title",
            "prompt",
            "target",
            "facts",
            "options",
            "preview",
            "explanation",
            "changes",
            "subject",
            "requesterName",
            "requirePresence",
            "appliesTo",
            "expiresAtMs",
            "cardPicks",
            "picksDigest",
            "inputs",
            "command",
            "sandboxEscape",
            "grant",
            "transientPreview",
        ]
        .contains(&name),
        // A group that can't be read takes away its own option and no other.
        ["options", "#", name] => {
            ["id", "label", "detail", "effect", "require_presence"].contains(&name)
        }
        ["facts", "#", name] => ["label", "value"].contains(&name),
        ["preview" | "explanation" | "changes", name] => ["label", "text"].contains(&name),
        ["target", name] => ["kind", "label"].contains(&name),
        ["subject", name] => ["agentId", "headAgentId", "label"].contains(&name),
        ["sandboxEscape", name] => [
            "command",
            "cwd",
            "shell",
            "escapes_level",
            "background",
            "reason",
        ]
        .contains(&name),
        ["cardPicks", name] => name == "sections",
        ["cardPicks", "sections", "#", name] => {
            ["key", "label", "min", "max", "options"].contains(&name)
        }
        ["cardPicks", "sections", "#", "options", "#", name] => ["id", "label"].contains(&name),
        _ => false,
    }
}

fn start(random: &mut Random) -> Value {
    let tool = |card: Value| {
        with(card, |card| {
            card["kind"] = json!("tool_permission");
            card["paths"] = json!(["/example/notes"]);
            card["command"] = json!("ls");
        })
    };
    match random.below(10) {
        8 => to_anna(),
        9 => asks_who(),
        0 => card(),
        1 => dangerous(),
        2 | 3 => choosing(),
        4 => tool(card()),
        5 => with(dangerous(), |card| {
            card["appliesTo"] = json!("every_computer");
            card["requirePresence"] = json!(true);
            card["preview"] = json!({"label": "Draft", "text": "Dear Zoë"});
        }),
        6 => sample("option-presence-v1/phone.json")["get"]["reply"]["result"].clone(),
        _ => sample("sandbox-escape-v1/always.json")["get-with-feature"]["reply"]["result"].clone(),
    }
}

fn any_value(random: &mut Random) -> Value {
    let words = [
        "",
        " ",
        "grant",
        "decline",
        "danger",
        "every_computer",
        "allow",
        "deny",
        "consent",
        "sandbox_escape",
        "pending",
        "answered",
        "\u{202E}abc",
        "\u{0}",
        "Lark",
    ];
    match random.below(12) {
        0 => Value::Null,
        1 => json!(true),
        2 => json!(false),
        3 => json!(random.next_u64()),
        4 => json!(-(random.below(1 << 40) as i64)),
        5 => json!(0.5),
        6 => json!([]),
        7 => json!({}),
        8 => json!([any_value(random)]),
        9 => json!({"label": any_value(random), "text": "Text"}),
        _ => json!(*random.of(&words)),
    }
}

/// Every place in the card, as pointers.
fn places(value: &Value, at: &str, found: &mut Vec<String>) {
    match value {
        Value::Object(members) => {
            for (name, value) in members {
                let place = format!("{at}/{name}");
                places(value, &place, found);
                found.push(place);
            }
        }
        Value::Array(values) => {
            for (place, value) in values.iter().enumerate() {
                let place = format!("{at}/{place}");
                places(value, &place, found);
                found.push(place);
            }
        }
        _ => {}
    }
}

/// Changes something somewhere. A pointer that comes back names a member that is to stand twice in the text.
fn spoil(card: &mut Value, random: &mut Random) -> Option<String> {
    let mut found = Vec::new();
    places(card, "", &mut found);
    let place = random.of(&found).clone();
    let (parent, name) = place.rsplit_once('/').expect("it begins with one");
    match random.below(10) {
        0..=2 => match card.pointer_mut(parent) {
            Some(Value::Object(members)) => {
                members.remove(name);
            }
            Some(Value::Array(values)) => {
                values.remove(name.parse().expect("a position"));
            }
            _ => {}
        },
        3..=6 => *card.pointer_mut(&place).expect("it's there") = any_value(random),
        7 => {
            // The value of another place, for example the id of another option.
            let other = card.pointer(random.of(&found)).cloned();
            *card.pointer_mut(&place).expect("it's there") = other.expect("it's there");
        }
        8 => {
            let value = any_value(random);
            let names = [
                "group",
                "require_presence",
                "inputs",
                "grant",
                "signsGrants",
                "cardPicks",
                "transientPreview",
                "effect",
                "new",
            ];
            if let Some(Value::Object(members)) = card.pointer_mut(parent) {
                members.insert((*random.of(&names)).to_owned(), value);
            }
        }
        _ => {
            let is_named = matches!(card.pointer(parent), Some(Value::Object(_)));
            return is_named.then_some(place);
        }
    }
    None
}

/// The card as text, in which the member at this place stands twice with different values.
fn doubled(card: &Value, place: &str) -> String {
    let (_, name) = place.rsplit_once('/').expect("a pointer");
    let mark = "a-mark-that-is-nowhere-else";
    let mut marked = card.clone();
    let value = marked.pointer_mut(place).expect("it's there");
    let old = std::mem::replace(value, json!(mark)).to_string();
    let twice = format!("\"Another value\",{}:{old}", json!(name));
    marked.to_string().replace(&json!(mark).to_string(), &twice)
}

fn text(value: &Value) -> Option<&str> {
    value.as_str()
}

fn shown(text: &CardText) -> &str {
    text.text.as_str()
}

/// Whether the page says everything that this yes allows.
fn judge(card: &Value, page: &Page, offer: &Offer, twice: Option<&str>) {
    let what = page.what.as_ref().expect("the card is shown");
    let kind = match card["kind"].as_str() {
        Some("consent") => Kind::Consent,
        Some("tool_permission") => Kind::ToolPermission,
        Some("sandbox_escape") => Kind::SandboxEscape,
        Some("flow_decision") => Kind::FlowDecision,
        other => panic!("no yes for {other:?}"),
    };
    assert_eq!(what.kind, kind);
    assert_eq!(card["state"], "pending");
    assert_eq!(
        (
            what.prompt.as_ref().map(shown),
            what.title.as_ref().map(shown)
        ),
        (text(&card["prompt"]), text(&card["title"]))
    );
    assert!(what.prompt.is_some());
    for (member, part) in [
        ("preview", &what.preview),
        ("explanation", &what.explanation),
        ("changes", &what.changes),
    ] {
        let shown = part
            .as_ref()
            .map(|part| (Some(shown(&part.label)), Some(shown(&part.text))));
        let there = card
            .get(member)
            .map(|part| (text(&part["label"]), text(&part["text"])));
        assert_eq!(shown, there);
    }
    let facts: Vec<_> = (what.facts.iter())
        .map(|fact| (Some(shown(&fact.label)), Some(shown(&fact.value))))
        .collect();
    let there: Vec<_> = match card.get("facts") {
        Some(facts) => {
            let facts = facts.as_array().expect("a list");
            facts
                .iter()
                .map(|fact| (text(&fact["label"]), text(&fact["value"])))
                .collect()
        }
        None => Vec::new(),
    };
    assert_eq!(facts, there);
    assert_eq!(
        what.target.as_ref().map(|target| shown(&target.label)),
        card.get("target").and_then(|target| text(&target["label"]))
    );

    // Where it counts.
    let everywhere = card
        .get("appliesTo")
        .is_some_and(|word| word == "every_computer");
    assert_eq!(
        matches!(page.place, Place::EveryComputer { .. }),
        everywhere
    );
    assert!(card.get("appliesTo").is_none_or(Value::is_string));

    // The option, and its way back.
    let options = card["options"].as_array().expect("a list");
    let mine: Vec<_> = options
        .iter()
        .filter(|option| option["id"] == offer.id.as_str())
        .collect();
    let [option] = mine[..] else {
        panic!("{} options with this id", mine.len());
    };
    assert_eq!(option["effect"], "grant");
    assert_eq!(
        (Some(shown(&offer.label)), offer.detail.as_ref().map(shown)),
        (text(&option["label"]), option.get("detail").and_then(text))
    );
    let is_for_programs = kind == Kind::SandboxEscape && offer.id == "always_programs";
    assert_eq!(
        offer.is_dangerous,
        is_for_programs || option.get("group").is_some()
    );
    if is_for_programs {
        let programs = page.programs.as_ref().expect("they are shown");
        assert_eq!(programs.are, ProgramsAre::Offered);
        let filed = &card["sandboxEscape"]["always_programs"];
        let texts = |all: &Value| {
            let all = all.as_array().expect("a list").iter();
            all.map(|path| text(path).expect("a path").to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(Some(shown(&programs.project)), text(&filed["project_root"]));
        assert_eq!(
            programs.programs.iter().map(shown).collect::<Vec<_>>(),
            texts(&filed["programs"])
        );
        assert_eq!(
            programs.worktrees.as_ref().map(|its| its
                .folders
                .iter()
                .map(|text| text.text.clone())
                .collect::<Vec<_>>()),
            filed.get("worktrees").map(texts)
        );
    }
    assert!(
        options
            .iter()
            .all(|option| option["effect"] == "grant" || option["effect"] == "decline")
    );
    assert!(options.iter().any(|option| option["effect"] == "decline"));
    let asks = |value: Option<&Value>| match value {
        None => false,
        Some(Value::Bool(asks)) => *asks,
        Some(other) => panic!("nobody knows what {other} means"),
    };
    let needs = [
        asks(card.get("requirePresence")),
        asks(option.get("require_presence")),
    ];
    let is_older = kind == Kind::SandboxEscape && card.get("requirePresence").is_none();
    assert_eq!(offer.needs_check, is_older || needs.contains(&true));

    // What would have to be there, too.
    assert!(card.get("inputs").is_none_or(|inputs| *inputs == json!([])));
    assert!(card.get("grant").is_none());
    // The text was opened and read by now.
    assert_eq!(page.text.is_some(), card.get("transientPreview").is_some());
    if let Some(text) = &page.text {
        assert!(matches!(text.is, TextIs::Here { was_read: true, .. }));
    }
    match card.get("cardPicks") {
        Some(picks) => {
            assert_eq!(kind, Kind::Consent);
            assert!(
                card["picksDigest"]
                    .as_str()
                    .is_some_and(|digest| !digest.is_empty())
            );
            let sections = picks["sections"].as_array().expect("a list");
            assert_eq!(page.sections.len(), sections.len());
            for (shown, there) in page.sections.iter().zip(sections) {
                assert_eq!(
                    (json!(shown.section.key), json!(shown.section.label.text)),
                    (there["key"].clone(), there["label"].clone())
                );
                let things: Vec<_> = shown
                    .section
                    .options
                    .iter()
                    .map(|thing| json!([thing.id, thing.label.text]))
                    .collect();
                let there: Vec<_> = there["options"]
                    .as_array()
                    .expect("a list")
                    .iter()
                    .map(|thing| json!([thing["id"], thing["label"]]))
                    .collect();
                assert_eq!(things, there);
            }
        }
        None => assert!(card.get("picksDigest").is_none() && page.sections.is_empty()),
    }
    if kind == Kind::SandboxEscape {
        let there = &card["sandboxEscape"];
        let command = what.command.as_ref().expect("the command is shown");
        // Of the other yes, everything that it allows was looked at above.
        assert!(is_for_programs || offer.id == "run_once", "{}", offer.id);
        assert_eq!(
            json!([
                command.text.text,
                command.folder.text,
                command.shell.text,
                command.keeps_running,
                command.reason.text
            ]),
            json!([
                there["command"],
                there["cwd"],
                there["shell"],
                there["background"],
                there["reason"]
            ])
        );
        assert!(!command.text.text.contains(['\u{202E}', '\u{0}']));
    }
    if let Some(tool) = &what.tool {
        assert_eq!(
            tool.command.as_ref().map(shown),
            card.get("command").and_then(text)
        );
        // An unreadable display hint is absent; the ordinary question and options must still stand.
        let paths = card.get("paths").filter(|paths| {
            twice != Some("/paths")
                && paths
                    .as_array()
                    .is_some_and(|paths| paths.iter().all(Value::is_string))
        });
        assert_eq!(
            json!(tool.paths.iter().map(|path| &path.text).collect::<Vec<_>>()),
            paths.cloned().unwrap_or(json!([]))
        );
    }
}

fn drive(card: &Value, text: String) -> (Page, Vec<Action>, Vec<Action>) {
    let mut phone = Phone::new();
    let number = phone.opens(None, "el_1");
    let end = Reading::Answered(text.into_bytes(), phone.age());
    let mut trace = phone.does(Event::Read(number, end));
    if let Some((number, _)) = opening_of(&trace) {
        // The computer opens exactly what the card has announced.
        let marker = &card["transientPreview"];
        let size = marker["bytes"].as_u64().expect("a number") as usize;
        let opened =
            json!({"label": marker["label"], "text": "x".repeat(size), "challenge": "word"});
        trace.extend(phone.does(Event::TextCame(number, TextEnd::Answered(bytes(&opened)))));
        trace.extend(phone.does(Event::TextWasRead(number)));
    }
    trace.extend(phone.waits(SECOND));
    for section in phone.page().sections {
        for thing in section
            .section
            .options
            .iter()
            .take(section.section.min as usize)
        {
            trace.extend(phone.picks(&section.section.key, &thing.id, true));
        }
    }
    let page = phone.page();
    for pale in page.options.iter().filter(|offer| offer.pale.is_some()) {
        assert_eq!(phone.taps(&pale.id), [], "{card}");
    }
    if page.ticks_allow.is_some() {
        return (page, trace, vec![]);
    }
    let offer = page
        .options
        .iter()
        .find(|offer| offer.allows && offer.pale.is_none())
        .or_else(|| page.options.iter().find(|offer| !offer.allows));
    let Some(offer) = offer else {
        return (page, trace, vec![]);
    };
    let mut actions = phone.taps(&offer.id);
    if offer.takes_two_taps {
        assert_eq!(actions, []);
        trace.extend(phone.waits(SECOND));
        actions = phone.taps(&offer.id);
    }
    if offer.needs_check {
        assert_eq!(answer_of(&actions), None);
        let check = check_of(&actions).expect("a check");
        let end = phone.is_checked(check, Checked::Verified);
        trace.extend(actions);
        actions = end;
    }
    (page, trace, actions)
}

/// A card can explicitly give all its own text as written. These are valid words for an unspoiled random consent card.
fn own_words(card: &Value) -> Value {
    let mark = json!("as_written");
    let fields = |value: &Value, names: &[&str]| -> Value {
        names
            .iter()
            .filter(|name| value[**name].is_string())
            .map(|&name| (name.to_owned(), mark.clone()))
            .collect::<serde_json::Map<_, _>>()
            .into()
    };
    let keyed = |list: &Value, id: &str, names: &[&str]| -> Value {
        list.as_array()
            .unwrap()
            .iter()
            .filter_map(|row| Some((row[id].as_str()?.to_owned(), fields(row, names))))
            .collect::<serde_json::Map<_, _>>()
            .into()
    };
    let mut words = fields(card, &["title", "prompt"]);
    for (member, path) in [("commandNote", "command_note"), ("noAnswer", "no_answer")] {
        if card[member].is_string() {
            words[path] = mark.clone();
        }
    }
    for (member, path) in [
        ("target", "target"),
        ("preview", "preview"),
        ("transientPreview", "transient_preview"),
        ("signIn", "sign_in"),
    ] {
        if card[member].is_object() {
            words[path] = fields(&card[member], &["label"]);
        }
    }
    for (member, labels) in [
        ("options", &["label", "detail", "local_label"][..]),
        ("inputs", &["label"][..]),
    ] {
        if card[member].is_array() {
            words[member] = keyed(&card[member], "id", labels);
        }
    }
    if let Some(facts) = card["facts"].as_array() {
        words["facts"] = facts
            .iter()
            .map(|one| fields(one, &["label", "value"]))
            .collect();
    }
    if let Some(sections) = card["cardPicks"]["sections"].as_array() {
        words["picks"] = sections
            .iter()
            .filter_map(|section| {
                let mut words = fields(section, &["label"]);
                words["rows"] = keyed(&section["options"], "id", &["label", "name", "detail"]);
                Some((section["key"].as_str()?.to_owned(), words))
            })
            .collect::<serde_json::Map<_, _>>()
            .into();
    }
    words
}

#[test]
fn a_yes_only_to_what_is_shown() {
    use std::sync::atomic::{AtomicU64, Ordering};
    let (offered, refused) = (AtomicU64::new(0), AtomicU64::new(0));
    cases("a_yes_only_to_what_is_shown", 10_000, |case| {
        let random = &mut Random::new(case);
        let mut card = start(random);
        if card["kind"] == "sandbox_escape" {
            card["expiresAtMs"] = json!(crate::support::START + 600_000);
        }
        card.as_object_mut().unwrap().remove("words");
        let right = own_words(&card);
        let mut twice = None;
        for _ in 0..random.below(4) {
            twice = spoil(&mut card, random);
            if twice.is_some() || !card.is_object() {
                break;
            }
        }
        let wire = |card: &Value| match &twice {
            Some(place) => doubled(card, place),
            None => card.to_string(),
        };
        let baseline = drive(&card, wire(&card));
        if card.is_object() {
            let other = own_words(&with(dangerous(), |card| {
                card["title"] = json!("A different question");
                card["options"][0]["id"] = json!("other-option");
            }));
            for (name, words) in [
                ("right", right),
                ("other card", other),
                ("damaged", json!({"title": 17})),
            ] {
                let with_words = with(card.clone(), |card| card["words"] = words);
                let against = drive(&with_words, wire(&with_words));
                // Action equality includes the calls' original JSON, not a reconstruction of their parameters.
                assert_eq!(
                    against, baseline,
                    "{name} words changed a decision in case {case}"
                );
            }
        }
        let (page, _, actions) = baseline;
        if page.ticks_allow.is_some() {
            // The computer hasn't said what the ticks allow.
            assert!(!page.options.iter().any(|its| its.allows && its.is_ready));
            return;
        }
        let can_be_given = |offer: &&Offer| offer.allows && offer.pale.is_none();
        let Some(offer) = page.options.iter().find(can_be_given) else {
            refused.fetch_add(1, Ordering::Relaxed);
            return;
        };
        if let Some(place) = &twice {
            assert!(!matters(place), "{place} stands twice in {card}");
        }
        offered.fetch_add(1, Ordering::Relaxed);
        judge(&card, &page, offer, twice.as_deref());

        // And what goes out is just that.
        let (_, params) = answer_of(&actions).expect("it goes out");
        assert_eq!(params["choiceId"], offer.id.as_str());
        let mut options = card["options"].as_array().expect("a list").iter();
        let option = options.find(|option| option["id"] == offer.id.as_str());
        let has_more = option.expect("it's on the card").get("grant").is_some();
        assert!(!has_more, "it needs a signature: {card}");
        assert_eq!(params.get("picksDigest"), card.get("picksDigest"));
        let has_text = card.get("transientPreview").is_some();
        assert_eq!(params.get("previewChallenge").is_some(), has_text);
    });
    // The test would say nothing if one of the two never happened.
    if std::env::var("PHONE_APPROVAL_CASE").is_err() {
        assert!(offered.into_inner() > 1_000 && refused.into_inner() > 1_000);
    }
}

#[test]
fn any_bytes() {
    cases("any_bytes", 5_000, |case| {
        let random = &mut Random::new(case);
        let noise = |random: &mut Random| {
            let mut text = match random.below(3) {
                0 => (0..random.below(40))
                    .map(|_| random.next_u64() as u8)
                    .collect(),
                1 => yes(&answered(&start(random), "allow", Some(OWN))),
                _ => bytes(&json!({"result": start(random)})),
            };
            for _ in 0..random.below(4) {
                if text.is_empty() {
                    break;
                }
                let at = random.below(text.len() as u64) as usize;
                match random.below(3) {
                    0 => text.truncate(at),
                    1 => text[at] = random.next_u64() as u8,
                    _ => text.insert(at, *random.of(b"{}[]\",:\\0")),
                }
            }
            text
        };
        let mut phone = Phone::with(&card());
        let (number, _) = answer_of(&phone.taps("allow")).expect("it goes out");
        let reply = noise(random);
        phone.does(Event::Answered(
            number,
            Answered::Answered(reply, phone.age()),
        ));
        for _ in 0..3 {
            if let Some(number) = phone.reading {
                let reply = noise(random);
                phone.does(Event::Read(number, Reading::Answered(reply, phone.age())));
            }
            phone.does(Event::LookAgain);
            phone.waits(SECOND);
        }
    });
}
