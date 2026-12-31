//! What Approvals has recorded: every step of every file, as a whole page in a text that a person can read through, and the
//! stories of its README played through.

use std::{fmt::Write, fs, path::Path};

use crate::support::*;

/// The phone that has called in the recorded answers.
const ZOES_PHONE: &str = "11111111111111111111111111111111";

const V086: &str = "answer-history-v1-0.86.0";
const V090: &str = "answer-history-v1-0.90.0";
const V092: &str = "answer-history-v1-0.92.0";
const TAGGED: &str = "answer-history-v1";
const HISTORY_SETS: [&str; 4] = [V086, V090, V092, TAGGED];
const WORD_SETS: [&str; 3] = [
    "answer-history-words-v1",
    "answer-history-words-v1-0.98.0",
    "answer-history-words-v1-0.99.0",
];

fn folder(set: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(set)
}

fn steps(set: &str, file: &str) -> Vec<Value> {
    let sample = fs::read(folder(set).join(file)).expect("a sample");
    let sample: Value = serde_json::from_slice(&sample).expect("JSON");
    sample["steps"].as_array().expect("steps").clone()
}

fn recorded_in(set: &str, file: &str, story: &str) -> Value {
    step(set, file, story)["reply"].clone()
}

fn displayed(wording: &EntryWording, path: &str) -> Option<String> {
    let paragraphs = wording
        .texts
        .iter()
        .find(|(key, _)| key == path)?
        .1
        .as_ref()?;
    Some(card_words::filed::plain(paragraphs))
}

#[test]
fn recorded_history_words_show_the_computer_and_change_language_without_changing_the_answer() {
    for set in WORD_SETS {
        history_words_in_each_language(set);
    }
}

fn history_words_in_each_language(set: &str) {
    use sentences::Language::{English, German};

    let reply = recorded_in(set, "saved-answers.json", "saved answers");
    let mut phone = Phone::paired(1);
    let mut keeper = computer(0, Some(true));
    keeper.machine = Some("10000000000000000000000000000000".into());
    phone.history.set_computers(vec![keeper], 0);
    phone.history.open(None, 0);
    let ask = phone.asks().remove(0);
    phone.hears(&ask, &reply);
    let before = phone.ids();
    let original = phone
        .page()
        .rows
        .iter()
        .find(|row| id_of(row) == "el_orchard_15")
        .unwrap()
        .clone();
    assert!(phone.history.open_answer(&original.key));
    let english = phone.history.answer().unwrap();
    assert_eq!(
        english.details[4].label.as_ref().unwrap().text,
        "This computer"
    );
    let shown = english.wording.as_ref().unwrap();
    assert_eq!(shown.language, "en");
    assert_eq!(
        displayed(shown, "details/4/label").as_deref(),
        Some("studio")
    );
    assert!(phone.history.set_language(German));
    assert_eq!(phone.ids(), before);
    let mut german = phone.history.answer().unwrap();
    let shown = german.wording.take().unwrap();
    assert_eq!(shown.language, "de");
    assert_eq!(
        displayed(&shown, "details/4/label").as_deref(),
        Some("studio")
    );
    assert_eq!(
        displayed(&shown, "choice/answer").as_deref(),
        Some("Erlaubt")
    );
    let mut filed_answer = english;
    filed_answer.wording = None;
    assert_eq!(
        german, filed_answer,
        "the meaning, identifiers and technical details did not change"
    );
    assert!(phone.history.set_language(English));
    assert_eq!(
        phone.history.answer().unwrap().wording.unwrap().language,
        "en"
    );

    let mut phone = only(json!({
        "id": "example", "kind": "permission_given", "answeredAtMs": 600,
        "summary": "Messages in shared rooms don’t leave this computer.",
        "choice": {"answer": "Allowed", "effect": "grant"},
        "words": {
            "summary": {"module": "prefrontal", "code": "rooms_stuck"},
            "choice": {"answer": {"module": "cingulate", "code": "answer_allowed"}},
        },
    }));
    let row = phone.page().rows[0].clone();
    let english = row.wording.as_ref().unwrap();
    assert_eq!(
        displayed(english, "summary").as_deref(),
        Some("Messages in shared rooms don’t leave studio.")
    );
    assert!(phone.history.open_answer(&row.key));
    phone.history.set_language(German);
    let german = phone.history.answer().unwrap().wording.unwrap();
    assert!(displayed(&german, "summary").unwrap().contains("studio"));
}

#[test]
fn recorded_history_without_words_or_with_an_unknown_phrase_keeps_each_entry_as_filed() {
    for set in HISTORY_SETS {
        let reply = recorded_in(set, "pages.json", "first page");
        let mut phone = answered(reply);
        phone.history.set_language(sentences::Language::German);
        let rows = phone.page().rows;
        let without = rows.iter().find(|row| id_of(row) == "acc_10").unwrap();
        assert!(without.wording.is_none(), "{set}");
        assert_eq!(without.asked.as_ref().unwrap().text, "Run: rm -r old-plans");
        assert!(phone.history.open_answer(&without.key));
        let answer = phone.history.answer().unwrap();
        assert!(!answer.is_incomplete, "{set}");
        assert!(answer.wording.is_none(), "{set}");
        let command = &answer.facts[if set == TAGGED { 1 } else { 2 }];
        assert_eq!(command.label.as_ref().unwrap().text, "Command");
        assert_eq!(text(&command.text), "rm -r old-plans");
        assert!(command.is_command, "{set}");

        let grant = rows.iter().find(|row| id_of(row) == "el_11").unwrap();
        match set {
            V092 | TAGGED => assert_eq!(
                displayed(grant.wording.as_ref().unwrap(), "choice/answer").as_deref(),
                Some("Nicht erlaubt")
            ),
            _ => assert!(grant.wording.is_none(), "{set}"),
        }
    }

    for set in WORD_SETS {
        with_an_unknown_phrase(set);
    }
}

fn with_an_unknown_phrase(set: &str) {
    let mut named = recorded_in(set, "saved-answers.json", "saved answers");
    let entries = named["result"]["entries"].as_array_mut().unwrap();
    let broken = entries
        .iter_mut()
        .find(|entry| entry["id"] == "el_orchard_14")
        .unwrap();
    broken["words"]["choice"]["answer"]["code"] = json!("a_phrase_nobody_knows");
    let mut phone = answered(named);
    phone.history.set_language(sentences::Language::German);
    let rows = phone.page().rows;
    let row = rows
        .iter()
        .find(|row| id_of(row) == "el_orchard_14")
        .unwrap();
    assert!(row.wording.is_none());
    assert_eq!(
        row.asked.as_ref().unwrap().text,
        "Change settings of Orchard, Garden"
    );
    assert!(rows.iter().any(|row| row.wording.is_some()));
    assert!(phone.history.open_answer(&row.key));
    assert!(phone.history.answer().unwrap().wording.is_none());
}

#[test]
fn the_recorded_words_pages_keep_all_rows_and_open_their_answers() {
    for (set, reports) in [(WORD_SETS[0], 7), (WORD_SETS[1], 9)] {
        history_words_pages(set, reports);
    }
}

fn history_words_pages(set: &str, reports: usize) {
    for (file, story, count, translated) in [
        ("deleted.json", "after deletion", 1, 1),
        (
            "lifted.json",
            "the permissions given and denials lifted",
            7,
            7,
        ),
        ("permission-requests.json", "permission requests", 13, 13),
        ("removed.json", "the removals", 3, 0),
        ("reported.json", "the ended permissions", reports, 1),
        ("saved-answers.json", "saved answers", 17, 16),
    ] {
        let mut phone = answered(recorded_in(set, file, story));
        phone.history.set_language(sentences::Language::German);
        let rows = phone.page().rows;
        assert_eq!(rows.len(), count, "{set}/{file}");
        assert_eq!(
            rows.iter().filter(|row| row.wording.is_some()).count(),
            translated,
            "{set}/{file}"
        );
        for row in rows.iter() {
            assert!(phone.history.open_answer(&row.key));
            let answer = phone.history.answer().unwrap();
            assert!(!answer.is_incomplete, "{file}: {}", id_of(row));
            assert_eq!(
                answer.wording.as_ref().map(|words| words.language),
                row.wording.as_ref().map(|_| "de"),
                "{file}: {}",
                id_of(row)
            );
        }
    }
}

#[test]
fn the_recorded_reports_keep_their_effect_even_when_their_words_are_unknown() {
    for (set, long_reports) in [(WORD_SETS[0], 0), (WORD_SETS[1], 2)] {
        recorded_reports(set, long_reports);
    }
}

fn recorded_reports(set: &str, long_reports: usize) {
    let mut phone = answered(recorded_in(set, "reported.json", "the ended permissions"));
    phone.history.set_language(sentences::Language::German);
    let rows = phone.page().rows;
    let revoked = ("Revoked", Effect::Revoked);
    let removed = ("Removed", Effect::Removed);
    let mut expected = vec![revoked; long_reports];
    expected.extend([
        removed, revoked, removed, revoked, removed, revoked, revoked,
    ]);
    assert_eq!(rows.len(), expected.len());
    for (row, (label, effect)) in rows.iter().zip(expected) {
        assert_eq!(row.what, What::PermissionRemoved);
        assert_eq!(row.given.effect, effect);
        assert_eq!(row.given.answer.as_ref().unwrap().text, label);
    }

    // The invented module's phrases have no translation. Only the last report names a real service.
    let (row, invented) = rows.split_last().unwrap();
    assert!(invented.iter().all(|row| row.wording.is_none()));
    assert_eq!(
        displayed(row.wording.as_ref().unwrap(), "choice/answer").as_deref(),
        Some("Widerrufen")
    );
    assert!(phone.history.open_answer(&row.key));
    let answer = phone.history.answer().unwrap();
    let wording = answer.wording.as_ref().unwrap();
    assert_eq!(
        displayed(wording, "details/1/label").as_deref(),
        Some("Widerrufen auf")
    );
    assert_eq!(
        displayed(wording, "details/1/value").as_deref(),
        Some("studio")
    );
}

fn step(set: &str, file: &str, story: &str) -> Value {
    steps(set, file)
        .into_iter()
        .find(|step| step["story"] == story)
        .expect("this story")
}

#[test]
fn recorded_removals_only_say_revoked_when_an_allow_was_ended() {
    let removed = ("Removed", Effect::Removed);
    let revoked = ("Revoked", Effect::Revoked);
    for (set, expected) in [
        (V086, [removed, removed, removed]),
        (V090, [removed, revoked, revoked]),
        (V092, [removed, revoked, revoked]),
        (TAGGED, [removed, revoked, revoked]),
    ] {
        let mut phone = answered(recorded_in(set, "removed.json", "the removals"));
        phone.history.set_language(sentences::Language::German);
        let rows = phone.page().rows;
        assert_eq!(rows.len(), expected.len(), "{set}");
        for (row, (label, effect)) in rows.iter().zip(expected) {
            assert_eq!(row.what, What::PermissionRemoved, "{set}");
            assert_eq!(row.given.effect, effect, "{set}");
            assert_eq!(row.given.answer.as_ref().unwrap().text, label, "{set}");
            assert!(row.wording.is_none(), "{set}");
            assert!(phone.history.open_answer(&row.key));
            let answer = phone.history.answer().unwrap();
            assert_eq!(answer.what, What::PermissionRemoved, "{set}");
            assert_eq!(answer.given, row.given, "{set}");
            assert!(answer.wording.is_none(), "{set}");
            assert!(!answer.is_incomplete, "{set}");
        }
    }
}

/// Zoe's phone, with `studio` paired and the page open.
fn zoes() -> Phone {
    let mut phone = Phone::paired(1);
    phone.history.set_fonsos(Vec::new());
    phone.history.set_own_device(Some(ZOES_PHONE.into()));
    phone.history.open(None, 0);
    phone
}

/// Brings the recorded reply to a question.
fn hears(phone: &mut Phone, ask: &Ask, step: &Value) {
    let body = step["reply"].to_string();
    let came = match step["reply"]["code"].as_str() {
        Some(code) => Came::Refused(code, None),
        None => Came::Answer(body.as_bytes()),
    };
    assert_eq!(phone.history.heard(ask.id, came, phone.now), None);
}

fn fonso(one: &Named) -> String {
    one.name.as_deref().unwrap_or("(no name)").to_owned()
}

fn who(who: &Who) -> String {
    match who {
        Who::Fonso(one) => fonso(one),
        Who::Worker { of, title: None } => format!("a worker of {}", fonso(of)),
        Who::Worker {
            of,
            title: Some(title),
        } => format!("{}'s worker \"{}\"", fonso(of), title.text),
        Who::Other(words) => format!("\"{}\"", words.text),
        Who::Part(id) => format!("the part {id}"),
        Who::NotNamed => "(nobody that is named)".to_owned(),
    }
}

fn by(by: &By) -> String {
    match by {
        By::You(Device::ThisPhone) => "this phone".to_owned(),
        By::You(Device::Other { name, kind }) => format!("{name} ({kind:?})"),
        By::You(Device::AlfonsoOn(name)) => format!("Alfonso on {name}"),
        By::You(Device::NoLongerPaired {
            name: Some(name),
            kind,
        }) => format!("{name} ({kind:?}), no longer paired"),
        By::You(other) => format!("{other:?}"),
        By::Fonso(one) => format!("by {}", fonso(one)),
        By::NotKnown => "(not known)".to_owned(),
    }
}

/// A row as a person reads it: who, what, the answer and from where.
fn line(row: &Row) -> [String; 4] {
    let words =
        |text: &Option<CardText>| text.as_ref().map_or("(none)", |text| &text.text).to_owned();
    let mut asked = who(&row.who);
    if !row.for_whom.is_empty() {
        let names: Vec<String> = row.for_whom.iter().map(fonso).collect();
        asked = format!("{asked} for {}", names.join(" and "));
    }
    [
        asked,
        words(&row.asked),
        words(&row.given.answer),
        by(&row.by),
    ]
}

/// The page, and each of its rows opened.
fn shown(phone: &mut Phone) -> String {
    let mut out = String::new();
    let page = phone.page();
    // These recordings are from before there were reasons.
    let named = format!("{:?}", phone.named()).replace(", why: None }", " }");
    writeln!(
        out,
        "{:?}, empty: {:?}, missing: {named}",
        page.more, page.empty
    )
    .unwrap();
    for row in page.rows.iter() {
        writeln!(out, "* {} | {}", row.at, line(row).join(" | ")).unwrap();
        assert!(phone.history.open_answer(&row.key));
        let one = phone.history.answer().expect("it's open");
        writeln!(out, "    {:?}, {:?}", one.what, one.given.effect).unwrap();
        for (name, text) in [("title", &one.title), ("summary", &one.summary)] {
            if let Some(text) = text {
                writeln!(out, "    {name}: {}", text.text).unwrap();
            }
        }
        if !one.prompt.is_empty() {
            writeln!(out, "    prompt: {}", text(&one.prompt)).unwrap();
        }
        if let Some(target) = &one.target {
            writeln!(out, "    about: {} \"{}\"", target.kind, target.label.text).unwrap();
        }
        if let Some(id) = one.target.as_ref().and_then(|target| target.id.as_ref()) {
            writeln!(out, "    in the catalog: {id}").unwrap();
        }
        for (name, details) in [
            ("fact", &one.facts),
            ("detail", &one.details),
            ("not allowed", &one.refused),
        ] {
            for detail in details {
                let label = detail.label.as_ref().map_or("(none)", |label| &label.text);
                let kind = if detail.is_command { ", one width" } else { "" };
                writeln!(out, "    {name}{kind}: {label}: {}", text(&detail.text)).unwrap();
            }
        }
        for picked in &one.picked {
            writeln!(out, "    picked: {}", picked.text).unwrap();
        }
        for (is_so, words) in [
            (one.is_verified, "verified"),
            (one.is_shortened, "shortened"),
            (one.is_incomplete, "NOT ALL OF IT CAN BE READ"),
        ] {
            if is_so {
                writeln!(out, "    {words}").unwrap();
            }
        }
        for of in &one.permissions_of {
            writeln!(out, "    leads to the permissions of {}", fonso(of)).unwrap();
        }
    }
    out
}

/// What becomes of one recorded step.
fn page_of(set: &str, step: &Value) -> String {
    match step["request"]["method"].as_str().expect("a method") {
        HISTORY => {
            let mut phone = zoes();
            let ask = phone.asks().remove(0);
            hears(&mut phone, &ask, step);
            shown(&mut phone)
        }
        DELETE => {
            let (mut phone, id) = deleting(set);
            let body = step["reply"].to_string();
            let end = match step["reply"]["code"].as_str() {
                Some(code) => End::Refused(code, None),
                None => End::Answer(body.as_bytes()),
            };
            assert_eq!(phone.history.ended(id, end, phone.now), None);
            format!("{:?}\n", phone.page().deletions[0].state)
        }
        // The page of the permissions sends these and reads what comes back.
        "permissions.revoke" | "fleet.record_publish" => "(not a call of this page)\n".to_owned(),
        other => panic!("an unknown call: {other}"),
    }
}

/// Somebody has read the first page, and the delete is on its way.
fn deleting(set: &str) -> (Phone, CallId) {
    let mut phone = zoes();
    let ask = phone.asks().remove(0);
    hears(&mut phone, &ask, &step(set, "pages.json", "last page"));
    phone.history.press_delete(&key(0));
    let question = phone.history.question().expect("a question").id;
    assert!(phone.history.confirm(question));
    let Order::Check { id, .. } = phone.history.orders().remove(0) else {
        panic!("a check of the person");
    };
    phone.history.checked(id, Checked::Verified, phone.now);
    let Order::Delete { id, params, .. } = phone.history.orders().remove(0) else {
        panic!("a delete");
    };
    let recorded = &step(set, "deleted.json", "deleted")["request"]["params"];
    assert_eq!(
        serde_json::from_str::<Value>(&params).expect("JSON"),
        *recorded
    );
    (phone, id)
}

/// `pages.txt` has what the page makes of each step. After a change that is meant, `PHONE_HISTORY_PAGES=write` writes the file
/// anew, and the difference is read like any other code.
#[test]
fn every_recorded_step_shows_its_page() {
    let mut all = String::new();
    for set in HISTORY_SETS {
        let list = fs::read_to_string(folder(set).join("SHA256SUMS")).expect("the list of samples");
        let files = list.lines().map(|line| &line[66..]);
        let files: Vec<&str> = files.filter(|file| file.ends_with(".json")).collect();
        let mut there: Vec<String> = (fs::read_dir(folder(set)).expect("the samples"))
            .map(|file| file.expect("a file").file_name())
            .map(|name| name.into_string().expect("a plain name"))
            .filter(|name| name.ends_with(".json"))
            .collect();
        there.sort();
        assert_eq!(there, files, "every file in {set} is read");

        for file in files {
            for (at, step) in steps(set, file).iter().enumerate() {
                let story = step["story"].as_str().expect("a story");
                if !all.is_empty() {
                    all.push('\n');
                }
                write!(all, "== {set}/{file} {at}: {story}\n{}", page_of(set, step)).unwrap();
            }
        }
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/behaviour/pages.txt");
    if std::env::var("PHONE_HISTORY_PAGES").is_ok_and(|what| what == "write") {
        fs::write(&path, &all).expect("it can be written");
    }
    let expected = fs::read_to_string(&path).unwrap_or_default();
    for (one, other) in all.split("\n== ").zip(expected.split("\n== ")) {
        assert!(
            one == other,
            "the page is another one:\n{one}\n-- expected --\n{other}"
        );
    }
    assert_eq!(all.len(), expected.len());
}

/// The three pages after each other are one list, and each row says what the table in the README says about its entry.
#[test]
fn the_three_pages_are_one_list_with_the_rows_of_the_table() {
    for set in [V092, TAGGED] {
        the_three_pages(set);
    }
}

fn the_three_pages(set: &str) {
    let mut phone = zoes();
    let ask = phone.asks().remove(0);
    hears(&mut phone, &ask, &step(set, "pages.json", "first page"));
    for story in ["next page", "last page"] {
        assert_eq!(phone.page().more, More::Can);
        phone.history.more(phone.now);
        let ask = phone.asks().remove(0);
        let step = step(set, "pages.json", story);
        let params: Value = serde_json::from_str(&ask.params).expect("JSON");
        assert_eq!(params["before"], step["request"]["params"]["before"]);
        hears(&mut phone, &ask, &step);
    }
    let page = phone.page();
    assert_eq!((page.more, page.notes.len()), (More::None, 0));
    let rows: Vec<[String; 4]> = page.rows.iter().map(|row| line(row)).collect();
    let expected = [
        [
            "\"Credential Vault\" for Cedar",
            "Secret weather-key, sent only to api.weather.example/v1. For Cedar, on 2 computers.",
            "Not allowed",
            "this phone",
        ],
        [
            "\"Quick session\"",
            "Run: rm -r old-plans",
            "Not allowed",
            "this phone",
        ],
        [
            "Marble",
            "Change /Users/zoe/garden/plan.md",
            "Always allowed",
            "Alfonso on studio",
        ],
        [
            "\"Laptop · Marble\"",
            "Change the planting board",
            "Allowed once",
            "Alfonso on studio",
        ],
        [
            "Cedar",
            "Use 2 saved secrets",
            "Allowed in part",
            "this phone",
        ],
        [
            "Cedar",
            "Send email with Gmail",
            "Allowed once",
            "this phone",
        ],
        [
            "Birch",
            "Open the garden forum?",
            "Not allowed",
            "Alfonso on studio",
        ],
        [
            "Cedar's worker \"Water the beds\"",
            "Run a command outside the sandbox",
            "Allowed once",
            "this phone",
        ],
        [
            "Cedar",
            "Open your seed orders?",
            "Allowed once",
            "this phone",
        ],
    ];
    assert_eq!(rows, expected);

    let mut leads = Vec::new();
    for row in page.rows.iter() {
        assert!(phone.history.open_answer(&row.key));
        let one = phone.history.answer().expect("it's open");
        assert!(!one.is_incomplete);
        assert_eq!(one.is_verified, id_of(row) == "el_1");
        assert_eq!(one.refused.len(), usize::from(id_of(row) == "el_7"));
        leads.extend((one.permissions_of.iter()).map(|of| (id_of(row), fonso(of))));
    }
    let lasting = [("acc_9", "Marble"), ("el_7", "Cedar")];
    assert_eq!(
        leads,
        lasting.map(|(id, name)| (id.to_owned(), name.to_owned()))
    );
}

/// The page of Marble has the vault's request, although Marble hasn't asked itself.
#[test]
fn a_fonso_finds_what_was_asked_for_it() {
    for set in [V092, TAGGED] {
        history_found_by_fonso(set);
    }
}

fn history_found_by_fonso(set: &str) {
    let recorded = step(set, "members.json", "found by a Fonso it was for");
    let mut phone = zoes();
    phone.history.choose_fonso(Some("agent-marble".into()), 0);
    let ask = phone.asks().remove(0);
    let params: Value = serde_json::from_str(&ask.params).expect("JSON");
    let params = with(params, json!({"limit": null}));
    assert_eq!(params, recorded["request"]["params"]);
    hears(&mut phone, &ask, &recorded);
    let rows: Vec<[String; 4]> = (phone.page().rows.iter()).map(|row| line(row)).collect();
    let expected = [
        "\"Credential Vault\" for Cedar and Marble",
        "2 permissions for 2 Fonsos, on 2 computers.",
        "Not allowed",
        "this phone",
    ];
    assert_eq!(rows, [expected]);
}

/// Each of these entries is there for one member, as the second table of the README says.
#[test]
fn the_rarer_members_are_read() {
    for set in [V092, TAGGED] {
        rarer_members(set);
    }
}

fn rarer_members(set: &str) {
    let mut phone = zoes();
    let ask = phone.asks().remove(0);
    hears(
        &mut phone,
        &ask,
        &step(set, "members.json", "rarer members"),
    );
    let rows = phone.page().rows;
    let mut open = |at: usize| {
        assert!(phone.history.open_answer(&rows[at].key));
        phone.history.answer().expect("it's open")
    };
    assert_eq!(open(0).for_whom, rows[0].for_whom);
    let plugin = open(1).target.expect("it's about a plugin");
    assert_eq!(plugin.id.as_deref(), Some("@example/plugin-mail"));
    let picked = ["Garden beds", "Garden Club"].map(|text| CardText {
        text: text.to_owned(),
        at: phone_approval::At::AsWritten,
    });
    assert_eq!(open(2).picked, picked);
    let shortened: Vec<bool> = (0..5).map(|at| open(at).is_shortened).collect();
    assert_eq!(shortened, [false, false, false, true, false]);
    let gone = Device::NoLongerPaired {
        name: Some("Zoe's old phone".into()),
        kind: DeviceKind::Phone,
    };
    assert_eq!(rows[4].by, By::You(gone));
}

/// The computer's clock stood still for this recording, so the entry that remains has the very moment of the yes.
#[test]
fn a_recorded_delete_is_found_after_a_lost_answer() {
    for set in [V092, TAGGED] {
        recorded_delete(set);
    }
}

fn recorded_delete(set: &str) {
    let (mut phone, id) = deleting(set);
    assert_eq!(phone.history.ended(id, End::NotKnown, phone.now), None);
    let ask = phone.asks().remove(0);
    let after = step(set, "deleted.json", "the list after deleting");
    hears(&mut phone, &ask, &after);
    assert_eq!(phone.page().deletions[0].state, Deleting::Done);
    let ask = phone.asks().remove(0);
    hears(&mut phone, &ask, &after);
    let rows: Vec<[String; 4]> = (phone.page().rows.iter()).map(|row| line(row)).collect();
    let remains = [
        "(nobody that is named)",
        "History deleted",
        "Deleted",
        "this phone",
    ];
    assert_eq!(rows, [remains]);
}

/// Browser and Computer Use reports calendars and reminder lists that a person took away from a Fonso. Its reports are recorded, and the
/// entries that Approvals makes of them are put together here as in its own recordings.
#[test]
fn removed_calendars_and_reminder_lists_are_said_with_their_number_in_each_language() {
    let approvals = |code: &str| json!({"module": "cingulate", "code": code});
    let fact = |label: Value, value: Value| json!({"label": label, "value": value});
    let file = folder("ability-removals-v1").join("reports.json");
    let reports: Value = serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
    let mut rows = Vec::new();
    for report in reports.as_array().unwrap() {
        assert_eq!(report["method"], "permissions.report_removed");
        assert_eq!(report["params"]["pressed"], "ability_reduced");
        rows.extend(report["params"]["rows"].as_array().unwrap().iter().cloned());
    }
    assert_eq!(rows.len(), 4);
    let mut page = String::new();
    for language in sentences::Language::ALL {
        writeln!(page, "== {}", language.tag()).unwrap();
        for row in &rows {
            let what = &row["scope_label"];
            let mut said = row["words"]["scope_label"].clone();
            said["module"] = json!("cerebellum");
            let mut phone = only(json!({
                "id": "rm_report_cerebellum:1", "kind": "permission_removed", "answeredAtMs": 1_798_700_000_000_i64,
                "answeredBy": {"kind": "person", "place": "this_computer"}, "was": "allow",
                "subject": {"agentId": "cedar", "headAgentId": "cedar", "label": "Cedar"},
                "summary": format!("Revoked · {}", what.as_str().unwrap()),
                "choice": {"id": "this_computer", "answer": "Revoked", "label": "Revoked", "effect": "remove"},
                "details": [
                    fact(json!("Revoked with"), json!("Keeping fewer choices for the ability")),
                    fact(json!("Permission"), what.clone()),
                ],
                "words": {
                    "summary": {"join": "dots", "of": [approvals("history_revoked"), said]},
                    "choice": {"answer": approvals("answer_revoked")},
                    "details": [
                        fact(approvals("revoked_with"), approvals("by_ability_reduced")),
                        fact(approvals("permission"), said),
                    ],
                },
            }));
            phone.history.set_language(language);
            let row = phone.page().rows[0].clone();
            let summary = displayed(row.wording.as_ref().unwrap(), "summary").unwrap();
            assert!(phone.history.open_answer(&row.key));
            let words = phone.history.answer().unwrap().wording.unwrap();
            assert_eq!(words.language, language.tag());
            writeln!(page, "* {summary}").unwrap();
            for at in 0..2 {
                let [label, value] = ["label", "value"]
                    .map(|part| displayed(&words, &format!("details/{at}/{part}")).unwrap());
                writeln!(page, "    {label} | {value}").unwrap();
            }
        }
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/behaviour/ability-removals.txt");
    if std::env::var("PHONE_HISTORY_PAGES").is_ok_and(|what| what == "write") {
        fs::write(&path, &page).expect("it can be written");
    }
    assert_eq!(page, fs::read_to_string(&path).unwrap_or_default());
}

/// A press in a module can take many permissions away at once. That's one entry, with a line for each of them.
#[test]
fn what_a_press_in_a_module_took_away_is_one_entry() {
    let folder =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/approvals-history-removals-v1");
    let mut all = String::new();
    for file in [
        "ability-reduced",
        "denial-removed",
        "plugin-off",
        "without-by",
        "server-removed",
    ] {
        let sample = fs::read(folder.join(format!("{file}.json"))).expect("a sample");
        let sample: Value = serde_json::from_slice(&sample).expect("JSON");
        let step = json!({
            "reply": sample["history"]["reply"],
            "request": {"method": HISTORY},
        });
        let page = page_of(V092, &step);
        assert!(!page.contains("NOT ALL OF IT"), "{file}:\n{page}");
        if !all.is_empty() {
            all.push('\n');
        }
        write!(all, "== {file}\n{page}").unwrap();
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/behaviour/removals.txt");
    if std::env::var("PHONE_HISTORY_PAGES").is_ok_and(|what| what == "write") {
        fs::write(&path, &all).expect("it can be written");
    }
    assert_eq!(all, fs::read_to_string(&path).unwrap_or_default());
}
