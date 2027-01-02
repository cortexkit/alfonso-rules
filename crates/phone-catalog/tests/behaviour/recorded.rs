//! The recorded answers, as whole pages in a text that a person can read through, and a look at whether anything of them has
//! been forgotten.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    fs,
    path::{Path, PathBuf},
};

use crate::support::*;

/// Something that a computer or the registry has said, and where that stands.
struct Said {
    place: String,
    whole: Whole,
}

#[derive(Clone)]
enum Whole {
    /// The body of an answer to `catalog.installed`.
    Installed(Value),
    /// The body of an answer of `/v1/browse`.
    Browse(Value),
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

/// Every JSON file of the samples, by the lists of their checksums.
fn files() -> Vec<String> {
    let mut files = Vec::new();
    for folder in [
        "catalog-auto-updates-v1.1",
        "catalog-browse-icon-v1",
        "catalog-installed-v1.11",
    ] {
        let list = fs::read_to_string(root().join(folder).join("SHA256SUMS")).expect("a list");
        let names = list.lines().map(|line| &line[66..]);
        let json = names.filter(|name| name.ends_with(".json"));
        files.extend(json.map(|name| format!("{folder}/{name}")));
    }
    assert_eq!(files.len(), 3 + 5 + 15);
    files
}

fn sample(file: &str) -> Value {
    let bytes = fs::read(root().join(file)).expect("a sample");
    serde_json::from_slice(&bytes).expect("JSON")
}

fn inner(text: &Value) -> Value {
    serde_json::from_str(text.as_str().expect("a text")).expect("JSON in a text")
}

/// Everything in a file that a phone can hear about packages, in its order.
fn said(file: &str) -> Vec<Said> {
    let mut all = Vec::new();
    match sample(file) {
        // The registry: under each name one exchange, or a list of them.
        Value::Object(members) => {
            for (name, exchanges) in members {
                let exchanges = match exchanges {
                    Value::Array(list) => list,
                    one => vec![one],
                };
                for (at, one) in exchanges
                    .iter()
                    .enumerate()
                    .filter(|(_, one)| one["status"] == 200)
                {
                    all.push(Said {
                        place: format!("{name}/{at}"),
                        whole: Whole::Browse(inner(&one["body"])),
                    });
                }
            }
        }
        // The computers: a list of exchanges, whose answers are JSON or a text with JSON.
        Value::Array(exchanges) => {
            for (at, one) in exchanges.iter().enumerate() {
                let reply = match one.get("reply_bytes") {
                    Some(text) => inner(text),
                    None => one["reply"].clone(),
                };
                if reply["result"].get("packages").is_some() {
                    let case = one["case"].as_str().unwrap_or_default();
                    all.push(Said {
                        place: format!("{at} {case}").trim_end().into(),
                        whole: Whole::Installed(reply),
                    });
                }
            }
        }
        _ => panic!("{file}"),
    }
    all
}

/// A phone that has heard this, and nothing else.
fn hears(whole: &Whole) -> Phone {
    let mut phone = Phone::open(1);
    match whole {
        Whole::Installed(answer) => {
            phone.lists(&[]);
            phone.says(0, answer);
        }
        Whole::Browse(page) => {
            phone.says(0, &installed(&[]));
            phone.fetched(Fetched::Answer(200, bytes(page)));
        }
    }
    phone
}

#[test]
fn recorded_uninstalled_plugin_rows_carry_only_reported_counts() {
    let record = said("catalog-browse-icon-v1/browse-plugin-tools.json");
    let mut phone = hears(&record[0].whole);
    let counted = "@cortexkit/plugin-browse-counted";
    let counts = |phone: &Phone, name: &str| {
        let row = phone.row(name);
        (row.reads, row.changes)
    };
    assert_eq!(counts(&phone, counted), (Some(2), Some(0)));
    assert_eq!(counts(&phone, "@cortexkit/plugin-browse-mcp"), (None, None));
    assert_eq!(counts(&phone, "@vendor/plugin-browse-bundle"), (None, None));
    phone.changes(
        0,
        1,
        &installed(&[with(held(counted, "1.0.0"), json!({"kind": "plugin"}))]),
    );
    assert_eq!(phone.row(counted).used, Used::ByNobody);
    assert_eq!(counts(&phone, counted), (None, None));
}

/// Everything that the screens get, without what is the same for each.
fn pages(phone: &Phone) -> String {
    let list = phone.list();
    let mut text = String::new();
    if list.public.is_partial || list.public.is_reading {
        writeln!(text, "public {:?}", list.public).unwrap();
    }
    if !list.notes.is_empty() {
        writeln!(text, "notes {:?}", list.notes).unwrap();
    }
    let mut switch = list.switch.expect("a computer");
    // Its number says only which look it was.
    if switch.tap.is_none() {
        switch.goes_to = None;
    }
    writeln!(
        text,
        "switch on {:?}, changed {:?}, {:?}, can be tapped {}",
        switch.on,
        switch.changed.map(|its| (its.at, its.on.machine)),
        switch.status,
        switch.tap.is_some()
    )
    .unwrap();
    for row in &list.rows {
        let page = phone.catalog.package(&row.id).expect("a page");
        assert_eq!(page.row, *row);
        package(&page, &mut text);
    }
    text
}

fn package(page: &Package, text: &mut String) {
    let row = &page.row;
    let scope = row
        .title
        .scope
        .as_deref()
        .map(|scope| format!(" · {scope}"));
    writeln!(
        text,
        "{:?} {}{}",
        row.kind,
        row.title.text,
        scope.unwrap_or_default()
    )
    .unwrap();
    if row.title.text != row.id.name {
        writeln!(text, "  {}", row.id.name).unwrap();
    }
    let publisher = row
        .publisher
        .as_ref()
        .map(|its| (&*its.name, its.is_certified, its.is_repository));
    writeln!(text, "  by {publisher:?}, outside {:?}", page.outside).unwrap();
    for (name, words) in [
        ("summary", &row.summary),
        ("picture", &row.picture),
        ("role", &row.role),
    ] {
        if let Some(words) = words {
            writeln!(text, "  {name} {words}").unwrap();
        }
    }
    writeln!(text, "  used {}, update {}", used(&row.used), row.update).unwrap();
    if let Some(published) = &page.published {
        writeln!(text, "  {published:?}").unwrap();
    }
    writeln!(text, "  button {}", button(&page.button)).unwrap();
    let on = &page.computers[0];
    writeln!(
        text,
        "  there {:?}, chosen {:?}, approve {:?}",
        on.state, on.chosen, on.approve
    )
    .unwrap();
    if let Some(trouble) = &on.trouble {
        writeln!(text, "  {trouble:?}").unwrap();
    }
    if let Some(check) = &on.check {
        writeln!(text, "  {check:?}").unwrap();
    }
    for one in &on.versions {
        writeln!(
            text,
            "  = {} {:?}, chosen {:?}, update {:?}",
            one.version, one.state, one.is_chosen, one.update
        )
        .unwrap();
        let publisher = one
            .publisher
            .as_ref()
            .map(|its| (&*its.name, its.is_certified));
        let title = one.title.as_ref().map(|title| &title.text);
        writeln!(
            text,
            "    by {publisher:?}, title {title:?}, wanted itself {:?}, needed by {:?}",
            one.is_wanted_itself, one.needed_by
        )
        .unwrap();
        writeln!(text, "    users {}", users(&one.users)).unwrap();
        for more in [
            one.came_by_itself
                .as_ref()
                .map(|its| format!("came by itself {} on {}", its.at, its.on.machine)),
            one.memory.as_ref().map(|its| format!("{its:?}")),
            one.github.as_ref().map(|its| format!("{its:?}")),
        ]
        .into_iter()
        .flatten()
        {
            writeln!(text, "    {more}").unwrap();
        }
    }
}

fn users(users: &Users) -> String {
    let fonsos: Vec<&str> = users.fonsos.iter().map(|one| one.id.as_str()).collect();
    let projects: Vec<&str> = users.projects.iter().map(|one| &*one.id).collect();
    let machines: Vec<&str> = users.computers.iter().map(|one| &*one.machine).collect();
    format!("{fonsos:?} {projects:?} {machines:?}, all {}", users.is_all)
}

fn used(used: &Used) -> String {
    match used {
        Used::By {
            fonsos,
            projects,
            computers,
            is_all,
        } => {
            format!(
                "by {fonsos} Fonsos, {projects} projects, {} computers, all {is_all}",
                computers.len()
            )
        }
        other => format!("{other:?}"),
    }
}

fn button(button: &Button) -> String {
    match button {
        Button::Install { version, .. } => format!("install {version}"),
        Button::Update { from, to, .. } => format!("update {from} to {to}"),
        Button::None(why) => format!("none: {why:?}"),
    }
}

/// `pages.txt` has the pages for each answer that was recorded. After a change that is meant, `PHONE_CATALOG_PAGES=write`
/// writes the file anew, and the difference is read like any other code.
#[test]
fn every_recorded_answer_shows_its_pages() {
    let mut text = String::new();
    let mut seen = BTreeSet::new();
    let mut count = 0;
    for file in files() {
        writeln!(text, "== {file}").unwrap();
        for said in said(&file) {
            count += 1;
            let phone = hears(&said.whole);
            assert_eq!(phone.notes, [""; 0], "{file} {}", said.place);
            let shown = pages(&phone);
            // Several samples say the same to several listeners.
            if seen.insert(shown.clone()) {
                writeln!(text, "-- {}\n{shown}", said.place).unwrap();
            } else {
                writeln!(text, "-- {}\nas before\n", said.place).unwrap();
            }
        }
    }
    assert_eq!(count, 12 + 82, "every answer was looked at");
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/behaviour/pages.txt");
    if std::env::var("PHONE_CATALOG_PAGES").is_ok_and(|what| what == "write") {
        fs::write(&path, &text).expect("it can be written");
    }
    let expected = fs::read_to_string(&path).expect("pages.txt");
    for (one, other) in text.split("\n-- ").zip(expected.split("\n-- ")) {
        assert!(
            one == other,
            "the page is another one:\n{one}\n-- expected --\n{other}"
        );
    }
    assert_eq!(text.len(), expected.len());
}

/// What isn't seen on any page, whatever stands in it, and why that's right.
const NOT_SHOWN: &[(&str, &str)] = &[
    (
        "browse/packages[]/icon/url",
        "a picture is only ever known by its digest",
    ),
    (
        "installed/auto_updates/fleet",
        "it goes into the tap, and decides whether two computers mean the same",
    ),
    (
        "installed/packages[]/publisher/scope",
        "it's the beginning of the name, and that one counts",
    ),
];

/// Changes one value a little, in ways that a computer could mean.
fn others(value: &Value) -> Vec<Value> {
    match value {
        Value::Bool(is) => vec![json!(!is)],
        Value::Number(number) => vec![json!(number.as_i64().expect("a whole one") + 1)],
        Value::String(text) => {
            let is_hex = text.len() >= 32 && text.bytes().all(|b| b.is_ascii_hexdigit());
            let end = if text.ends_with('1') { "2" } else { "1" };
            match (is_hex, text.contains("Z")) {
                (true, _) => vec![json!(format!("{}{end}", &text[..text.len() - 1]))],
                (_, true) => vec![json!(text.replace("09:", "10:"))],
                _ => vec![json!(format!("{text}{end}"))],
            }
        }
        Value::Array(list) if list.is_empty() => vec![json!(["another"])],
        Value::Array(_) => vec![json!([])],
        _ => Vec::new(),
    }
}

/// All members below a value, each with its path. In a list each entry has the same one.
fn members(value: &Value, path: &str, at: &str, all: &mut Vec<(String, String)>) {
    match value {
        Value::Object(object) => {
            for (name, member) in object {
                let path = format!("{path}/{name}");
                let at = format!("{at}/{name}");
                all.push((path.clone(), at.clone()));
                members(member, &path, &at, all);
            }
        }
        Value::Array(list) => {
            for (index, one) in list.iter().enumerate() {
                members(one, &format!("{path}[]"), &format!("{at}/{index}"), all);
            }
        }
        _ => {}
    }
}

/// The most frequent mistake is something that is read and never shown. So each member of each sample is changed and taken
/// away: if no page is another one then, it has to stand in the list above with the reason.
#[test]
fn every_member_is_on_a_page_or_has_a_reason() {
    let mut shown: BTreeMap<String, bool> = BTreeMap::new();
    for file in files() {
        for said in said(&file) {
            let (name, body) = match &said.whole {
                Whole::Installed(answer) => ("installed", &answer["result"]),
                Whole::Browse(page) => ("browse", page),
            };
            let before = pages(&hears(&said.whole));
            let mut all = Vec::new();
            members(body, name, "", &mut all);
            for (path, at) in all {
                let is_shown = shown.entry(path).or_default();
                if *is_shown {
                    continue;
                }
                let value = body.pointer(&at).expect("it's there").clone();
                let (parent, last) = at.rsplit_once('/').expect("a path");
                let mut changed: Vec<Value> = others(&value)
                    .into_iter()
                    .map(|other| {
                        let mut body = body.clone();
                        *body.pointer_mut(&at).expect("it's there") = other;
                        body
                    })
                    .collect();
                let mut less = body.clone();
                let parent = less.pointer_mut(parent).and_then(Value::as_object_mut);
                parent.expect("an object").remove(last);
                changed.push(less);
                *is_shown = changed.into_iter().any(|body| {
                    let whole = match &said.whole {
                        Whole::Installed(_) => Whole::Installed(json!({"result": body})),
                        Whole::Browse(_) => Whole::Browse(body),
                    };
                    pages(&hears(&whole)) != before
                });
            }
        }
    }
    assert!(shown.len() > 60, "{shown:#?}");
    let hidden: BTreeSet<&str> = (shown.iter().filter(|(_, is)| !**is))
        .map(|(path, _)| &**path)
        .collect();
    let with_a_reason: BTreeSet<&str> = NOT_SHOWN.iter().map(|(path, _)| *path).collect();
    assert_eq!(hidden, with_a_reason);
}

/// What is asked of the computers and of the registry is what the samples were recorded with.
#[test]
fn the_requests_are_the_recorded_ones() {
    let mut taps = 0;
    for file in files() {
        let Value::Array(exchanges) = sample(&file) else {
            continue;
        };
        for one in &exchanges {
            let request = match (one.get("request_bytes"), one.get("op")) {
                (Some(text), _) => inner(text),
                (None, Some(operation)) => json!({"method": operation, "params": one["request"]}),
                (None, None) => panic!("{file}"),
            };
            match request["method"].as_str().expect("a method") {
                // How a phone asks for both stands in `Phone::event`.
                "catalog.installed" | "catalog.installed_watch" => {
                    assert_eq!(request["params"], json!({}))
                }
                "catalog.auto_updates_set" => {
                    taps += 1;
                    let params = &request["params"];
                    let position = params["expect_log_position"].as_i64().expect("a number");
                    let on = params["on"].as_bool().expect("a yes or a no");
                    let fleet = params
                        .get("expect_fleet")
                        .map(|its| its.as_str().expect("an id"));
                    // Nothing was ever changed there, so the switch can't be tapped to where it stands.
                    if position == 0 && !on {
                        continue;
                    }
                    let answer =
                        json!({"packages": [], "auto_updates": setting(!on, position, fleet)});
                    let mut phone = Phone::read(&[], &[answer]);
                    let seen = phone.switch().tap.expect("it can be tapped");
                    phone.event(Event::TapSwitch { seen, on });
                    let (_, _, change) = phone.switches.pop().expect("a change");
                    assert_eq!(
                        (change.on, change.position, change.fleet.as_deref()),
                        (on, position, fleet)
                    );
                }
                "catalog.check_updates" | "catalog.install_status" | "catalog_consumer.check" => {}
                other => panic!("{file}: {other}"),
            }
        }
    }
    assert_eq!(taps, 24);
}

/// From the tap to the end, with each recorded answer of a computer.
#[test]
fn each_recorded_change_of_the_switch_ends_as_the_computer_has_said() {
    let exchanges = sample("catalog-auto-updates-v1.1/switch.json");
    let mut seen = BTreeSet::new();
    for one in exchanges.as_array().expect("a list") {
        let request = inner(&one["request_bytes"]);
        if request["method"] != "catalog.auto_updates_set" {
            continue;
        }
        let params = &request["params"];
        let (on, position) = (
            params["on"] == true,
            params["expect_log_position"].as_i64().expect("a number"),
        );
        if position == 0 && !on {
            continue;
        }
        let fleet = params.get("expect_fleet").and_then(Value::as_str);
        let before = json!({"packages": [], "auto_updates": setting(!on, position, fleet)});
        let mut phone = Phone::read(&[], &[before]);
        let tapped = phone.switch().tap.expect("it can be tapped");
        phone.event(Event::TapSwitch { seen: tapped, on });
        let (call, ..) = phone.switches.pop().expect("a change");
        let reply = inner(&one["reply_bytes"]);
        let (end, expected) = match reply.get("code").and_then(Value::as_str) {
            Some(code) => (
                SwitchEnd::Refused(code.into()),
                match code {
                    "setting_changed" => SwitchStatus::ChangedElsewhere,
                    "operator_declined" | "operator_presence_unavailable" => {
                        SwitchStatus::NotVerified
                    }
                    "hub_not_ready" => SwitchStatus::NotReady,
                    _ => SwitchStatus::NotChanged,
                },
            ),
            None => (SwitchEnd::Answer(bytes(&reply)), SwitchStatus::Checking),
        };
        let is_done = matches!(end, SwitchEnd::Answer(_));
        phone.event(Event::SwitchEnded(call, end));
        let switch = phone.switch();
        assert_eq!(switch.status, Some(expected), "{}", one["case"]);
        if is_done {
            assert_eq!(switch.on, Some(on), "{}", one["case"]);
        }
        seen.insert(format!("{expected:?}"));
    }
    assert_eq!(seen.len(), 5, "{seen:?}");
}

/// Every notice of the recorded watches is one, and each leads to one reading.
#[test]
fn each_recorded_notice_is_understood() {
    let mut count = 0;
    for file in files() {
        let Value::Array(exchanges) = sample(&file) else {
            continue;
        };
        for one in exchanges
            .iter()
            .filter(|one| one["op"] == "catalog.installed_watch")
        {
            let mut phone = Phone::open(1);
            phone.says(0, &installed(&[]));
            for frame in one["frames"].as_array().expect("a list") {
                count += 1;
                phone.wait(3 * SECOND);
                let watch = phone.watch(0).expect("a watch");
                phone.event(Event::Noticed(watch, bytes(&frame["body"])));
                assert_eq!(phone.notes, [""; 0]);
                phone.says(0, &installed(&[]));
            }
        }
    }
    assert_eq!(count, 12);
}

/// The recorded walk from page to page, and every recorded refusal.
#[test]
fn the_recorded_walk_and_the_refusals_of_the_registry() {
    let browse = sample("catalog-browse-icon-v1/browse.json");
    let mut phone = Phone::open(0);
    for exchange in browse["cursor_walk"].as_array().expect("a list") {
        let path = exchange["path"].as_str().expect("a path");
        let asked = &phone.fetches[0].1;
        let cursor = |path: &str| {
            path.split(['?', '&'])
                .find(|part| part.starts_with("cursor="))
                .map(str::to_owned)
        };
        assert_eq!(cursor(asked), cursor(path));
        phone.fetched(Fetched::Answer(200, bytes(&inner(&exchange["body"]))));
    }
    assert_eq!(phone.fetches, []);
    let mut whole = Phone::open(0);
    whole.fetched(Fetched::Answer(
        200,
        bytes(&inner(&browse["complete"]["body"])),
    ));
    assert_eq!(phone.list().rows, whole.list().rows);

    for refusal in browse["refusals"].as_array().expect("a list") {
        let mut phone = Phone::open(0);
        phone.fetched(Fetched::Answer(400, bytes(&inner(&refusal["body"]))));
        assert_eq!(
            phone.list().public.trouble,
            Some(PublicTrouble::Refused { status: 400 })
        );
    }
}

/// A search on the phone finds what the registry itself has found.
#[test]
fn a_search_agrees_with_the_registry() {
    let browse = sample("catalog-browse-icon-v1/browse.json");
    let mut phone = Phone::open(0);
    phone.fetched(Fetched::Answer(
        200,
        bytes(&inner(&browse["complete"]["body"])),
    ));
    for (exchange, filter, search) in [
        ("searched", Filter::All, "SOFTWARE"),
        ("filtered", Filter::Skills, ""),
        ("plugins", Filter::Plugins, ""),
    ] {
        let expected = inner(&browse[exchange]["body"]);
        let expected: Vec<&str> = (expected["packages"].as_array().expect("a list").iter())
            .map(|row| row["name"].as_str().expect("a name"))
            .collect();
        phone.looks(filter, search);
        assert_eq!(phone.names(), expected, "{exchange}");
    }
}
