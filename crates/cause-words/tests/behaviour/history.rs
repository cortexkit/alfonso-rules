//! Samples of the phrases with which Approvals says what somebody allowed or declined earlier.
//!
//! In the two sentences about permissions a word of one choice brings values along that no other word has, so changing one value after
//! the other would show sentences that nobody gets. Here each word stands with the values that belong to it.

use cause_words::{Reader, Where, phrase};
use cortexkit_causes::Text;
use sentences::{Language, Piece};
use serde_json::{Map, Value, json};

type Sample = (String, Map<String, Value>);

const WHAT: [&str; 13] = [
    "nothing",
    "named",
    "read",
    "change",
    "send",
    "read_change",
    "read_send",
    "change_send",
    "all_three",
    "sent_only_to",
    "sign_in_to",
    "sudo_on",
    "ssh_for",
];
const PLACES: [&str; 4] = ["none", "in", "to", "on"];
const HOLDERS: [&str; 6] = [
    "fonso",
    "fonso_and_workers",
    "project",
    "package",
    "automation",
    "computer",
];

/// The samples of a sentence about permissions, each with a label. `None` for every other phrase.
pub(crate) fn samples(code: &str, language: Language) -> Option<Vec<Sample>> {
    let has_millions = matches!(language, Language::Spanish | Language::French);
    let mut all: Vec<Sample> = COMBINATIONS
        .iter()
        .filter(|(whose, ..)| *whose == code)
        .map(|(_, values, _)| {
            let values: Map<String, Value> = serde_json::from_str(values).unwrap();
            (label(&values), values)
        })
        .collect();
    let mut add = |values: Value| {
        let Value::Object(values) = values else {
            unreachable!()
        };
        all.push((label(&values), values));
    };
    match code {
        "history_permission" => {
            for what in WHAT {
                add(permission("named", "none", what, "fonso", 1));
            }
            for place in PLACES {
                for is in ["named", "secret"] {
                    add(permission(is, place, "read", "fonso", 1));
                }
            }
            for holder in HOLDERS {
                for computers in [1, 5] {
                    add(permission("named", "in", "read_change", holder, computers));
                }
                if has_millions {
                    add(permission("named", "in", "read_change", holder, 1_000_000));
                }
            }
            // A program that forgets a value is wrong, but what is said then has to be a sentence, too.
            for (forgotten, is, place, what, holder) in [
                ("computer", "named", "none", "read", "fonso"),
                ("computer", "named", "none", "read", "computer"),
                ("host", "secret", "none", "ssh_for", "fonso"),
                ("places", "secret", "none", "sent_only_to", "fonso"),
                ("places", "secret", "none", "sign_in_to", "fonso"),
                ("port", "secret", "none", "ssh_for", "fonso"),
                ("resource", "named", "in", "read", "fonso"),
                ("resource", "named", "on", "read", "fonso"),
                ("resource", "named", "to", "send", "fonso"),
                ("sudo_computer", "secret", "none", "sudo_on", "fonso"),
                ("user", "secret", "none", "ssh_for", "fonso"),
                ("who", "named", "none", "read", "automation"),
                ("who", "named", "none", "read", "fonso"),
                ("who", "named", "none", "read", "fonso_and_workers"),
                ("who", "named", "none", "read", "package"),
                ("who", "named", "none", "read", "project"),
            ] {
                let mut values = permission(is, place, what, holder, 1);
                let object = values.as_object_mut().unwrap();
                object.remove(forgotten).unwrap();
                // Without all three of them there is no address, so nobody sends the others alone.
                if what == "ssh_for" {
                    for part in ["host", "port", "user"] {
                        object.remove(part);
                    }
                }
                let label = format!("{}, but no {forgotten}", label(object));
                all.push((label, object.clone()));
            }
        }
        "history_permissions" => {
            let counts = if has_millions {
                vec![1, 5, 1_000_000]
            } else {
                vec![1, 5]
            };
            for holders in [
                &[][..],
                &["fonsos"],
                &["automations"],
                &["fonsos", "automations"],
            ] {
                for count in &counts {
                    let mut values = json!({"count": count, "computers": count});
                    for holder in holders {
                        values[*holder] = json!(count);
                    }
                    if *count == 1 {
                        values["computer"] = json!({"id": "c1", "name": "studio"});
                    }
                    let Value::Object(values) = values else {
                        unreachable!()
                    };
                    all.push((label(&values), values));
                }
            }
            let values = json!({"count": 5, "computers": 1});
            let values = values.as_object().unwrap().clone();
            all.push((format!("{}, but no computer", label(&values)), values));
        }
        _ => return None,
    }
    Some(all)
}

/// A permission with the values that these words bring along.
fn permission(is: &str, place: &str, what: &str, holder: &str, computers: u32) -> Value {
    let subject = match (is, place) {
        ("secret", _) => "weather-key",
        (_, "in") => "GitHub",
        (_, "on") => "Browser",
        _ => "Gmail",
    };
    let mut values = json!({
        "is": is,
        "subject": {"id": "s1", "name": subject},
        "place": place,
        "what": what,
        "holder": holder,
        "computers": computers,
    });
    let resource = match place {
        "in" => Some("example/shop"),
        "to" => Some("anna@example.com"),
        "on" => Some("example.com"),
        _ => None,
    };
    if let Some(name) = resource {
        values["resource"] = json!({"id": "r1", "name": name});
    }
    match what {
        "named" => values["named"] = json!("Read issues, Close issues"),
        "sent_only_to" => values["places"] = json!("api.example.com, files.example.com"),
        "sign_in_to" => values["places"] = json!("example.com, shop.example.com"),
        "sudo_on" => values["sudo_computer"] = json!({"id": "c1", "name": "studio"}),
        "ssh_for" => {
            values["user"] = json!("anna");
            values["host"] = json!("server.example.com");
            values["port"] = json!(22);
        }
        _ => {}
    }
    let who = match holder {
        "project" => Some("garden"),
        "package" => Some("toolbox"),
        "automation" => Some("Morning report"),
        "computer" => None,
        _ => Some("Juniper"),
    };
    if let Some(who) = who {
        values["who"] = json!(who);
    }
    if computers == 1 {
        values["computer"] = json!({"id": "c1", "name": "studio"});
    }
    values
}

/// The words of the choices and the numbers, because they tell the samples apart.
fn label(values: &Map<String, Value>) -> String {
    let parts = ["is", "place", "what", "holder"]
        .iter()
        .filter_map(|name| Some(values.get(*name)?.as_str()?.to_owned()));
    let counts = ["count", "fonsos", "automations", "computers"]
        .iter()
        .filter_map(|name| Some(format!("{name} {}", values.get(*name)?)));
    parts.chain(counts).collect::<Vec<_>>().join(", ")
}

/// What stands for a value of another phrase of the history. `None` where any sample does.
pub(crate) fn value(code: &str, name: &str) -> Option<Value> {
    let is_history = ["history_", "settings_file_", "named_"]
        .iter()
        .any(|start| code.starts_with(start));
    let text = match name {
        "automation" => "Morning report v2",
        "category" => "Work logins",
        "entry" => "harbour-token",
        "host" => "server.example.com",
        "modules" => "Approvals, Usage Limits",
        "package" => "garden-tools",
        "places" => "api.example.com, files.example.com",
        "project" => "garden",
        "secret" => "weather-key",
        "setting" => "Interval",
        "user" => "anna",
        "what" => "Read issues, Close issues",
        "version" if code == "history_install_package" => "2.1",
        "command" if is_history => "npm test",
        "file" if is_history => "settings.json",
        "folder" if is_history => "/Users/zoe/garden",
        "path" if is_history => "/Users/zoe/garden/plan.md",
        "program" if is_history => "harbour-cli",
        "program" if code == "program" => "/usr/local/bin/harbour",
        "subject" if is_history => {
            let subject = match code {
                "named_to" => "Gmail",
                "named_on" => "Browser",
                _ => "GitHub",
            };
            return Some(json!({"id": "s1", "name": subject}));
        }
        "resource" if is_history => {
            let resource = match code {
                "named_to" => "anna@example.com",
                "named_on" => "example.com",
                _ => "example/shop",
            };
            return Some(json!({"id": "r1", "name": resource}));
        }
        _ => return None,
    };
    Some(json!(text))
}

/// Phrase, values, and the English that Approvals writes with them. The first eight stand in its recorded histories.
const COMBINATIONS: [(&str, &str, &str); 20] = [
    (
        "history_permission",
        r#"{"is": "named", "subject": {"id": "mail-1", "name": "Gmail"}, "place": "none", "what": "read", "holder": "fonso", "who": "Cedar", "computers": 1, "computer": {"id": "c1", "name": "Studio"}}"#,
        "Gmail: read. For Cedar, on Studio.",
    ),
    (
        "history_permission",
        r#"{"is": "named", "subject": {"id": "mail-1", "name": "Gmail"}, "place": "none", "what": "read", "holder": "fonso", "who": "Marble", "computers": 1, "computer": {"id": "c1", "name": "Studio"}}"#,
        "Gmail: read. For Marble, on Studio.",
    ),
    (
        "history_permission",
        r#"{"is": "named", "subject": {"id": "mail-1", "name": "mail-1"}, "place": "none", "what": "read", "holder": "fonso", "who": "Marble", "computers": 1, "computer": {"id": "c1", "name": "Studio"}}"#,
        "mail-1: read. For Marble, on Studio.",
    ),
    (
        "history_permission",
        r#"{"is": "secret", "subject": {"id": "orchard", "name": "orchard"}, "place": "none", "what": "sent_only_to", "places": "example.com", "holder": "fonso", "who": "Cedar", "computers": 1, "computer": {"id": "c1", "name": "Studio"}}"#,
        "Secret orchard, sent only to example.com. For Cedar, on Studio.",
    ),
    (
        "history_permission",
        r#"{"is": "secret", "subject": {"id": "weather-key", "name": "weather-key"}, "place": "none", "what": "sent_only_to", "places": "api.weather.example/v1", "holder": "fonso", "who": "Cedar", "computers": 2}"#,
        "Secret weather-key, sent only to api.weather.example/v1. For Cedar, on 2 computers.",
    ),
    (
        "history_permissions",
        r#"{"count": 2, "fonsos": 2, "computers": 1, "computer": {"id": "c1", "name": "Studio"}}"#,
        "2 permissions for 2 Fonsos, on Studio.",
    ),
    (
        "history_permissions",
        r#"{"count": 2, "fonsos": 2, "computers": 2}"#,
        "2 permissions for 2 Fonsos, on 2 computers.",
    ),
    (
        "history_permissions",
        r#"{"count": 5, "computers": 1, "computer": {"id": "c1", "name": "Studio"}}"#,
        "5 permissions, on Studio.",
    ),
    (
        "history_permission",
        r#"{"is": "named", "subject": {"id": "github", "name": "GitHub"}, "place": "in", "resource": {"id": "example/shop", "name": "example/shop"}, "what": "read_change", "holder": "fonso_and_workers", "who": "Juniper", "computers": 2}"#,
        "GitHub in example/shop: read and change. For Juniper and its workers, on 2 computers.",
    ),
    (
        "history_permission",
        r#"{"is": "named", "subject": {"id": "mail-1", "name": "Gmail"}, "place": "in", "resource": {"id": "work", "name": "work"}, "what": "read_change", "holder": "fonso", "who": "Cedar", "computers": 1, "computer": {"id": "c1", "name": "Study"}}"#,
        "Gmail in work: read and change. For Cedar, on Study.",
    ),
    (
        "history_permission",
        r#"{"is": "named", "subject": {"id": "mail-1", "name": "Gmail"}, "place": "to", "resource": {"id": "anna", "name": "anna@example.com"}, "what": "send", "holder": "fonso", "who": "Cedar", "computers": 1, "computer": {"id": "c1", "name": "Studio"}}"#,
        "Gmail to anna@example.com: send. For Cedar, on Studio.",
    ),
    (
        "history_permission",
        r#"{"is": "named", "subject": {"id": "browser", "name": "Browser"}, "place": "on", "resource": {"id": "example.com", "name": "example.com"}, "what": "all_three", "holder": "project", "who": "garden", "computers": 1, "computer": {"id": "c1", "name": "Studio"}}"#,
        "Browser on example.com: read, change and send. For garden, on Studio.",
    ),
    (
        "history_permission",
        r#"{"is": "named", "subject": {"id": "github", "name": "GitHub"}, "place": "in", "resource": {"id": "example/shop", "name": "example/shop"}, "what": "named", "named": "Read issues, Close issues", "holder": "automation", "who": "Morning report", "computers": 1, "computer": {"id": "c1", "name": "Studio"}}"#,
        "GitHub in example/shop: Read issues, Close issues. For the automation Morning report, on Studio.",
    ),
    (
        "history_permission",
        r#"{"is": "named", "subject": {"id": "files", "name": "Files"}, "place": "in", "resource": {"id": "garden", "name": "/Users/zoe/garden"}, "what": "change", "holder": "package", "who": "toolbox", "computers": 1, "computer": {"id": "c1", "name": "Studio"}}"#,
        "Files in /Users/zoe/garden: change. For toolbox, on Studio.",
    ),
    (
        "history_permission",
        r#"{"is": "named", "subject": {"id": "calendar", "name": "Calendar"}, "place": "none", "what": "nothing", "holder": "computer", "computers": 1, "computer": {"id": "c1", "name": "Studio"}}"#,
        "Calendar. For the whole computer, on Studio.",
    ),
    (
        "history_permission",
        r#"{"is": "secret", "subject": {"id": "shop", "name": "shop-login"}, "place": "none", "what": "sign_in_to", "places": "example.com, shop.example.com", "holder": "fonso", "who": "Cedar", "computers": 1, "computer": {"id": "c1", "name": "Studio"}}"#,
        "Secret shop-login, to sign in to example.com, shop.example.com. For Cedar, on Studio.",
    ),
    (
        "history_permission",
        r#"{"is": "secret", "subject": {"id": "admin", "name": "admin-password"}, "place": "none", "what": "sudo_on", "sudo_computer": {"id": "c1", "name": "Studio"}, "holder": "fonso", "who": "Cedar", "computers": 1, "computer": {"id": "c1", "name": "Studio"}}"#,
        "Secret admin-password, used by sudo on Studio. For Cedar, on Studio.",
    ),
    (
        "history_permission",
        r#"{"is": "secret", "subject": {"id": "server", "name": "server-key"}, "place": "none", "what": "ssh_for", "user": "anna", "host": "server.example.com", "port": 22, "holder": "fonso_and_workers", "who": "Cedar", "computers": 1, "computer": {"id": "c1", "name": "Studio"}}"#,
        "Secret server-key, used by SSH for anna@server.example.com:22. For Cedar and its workers, on Studio.",
    ),
    (
        "history_permissions",
        r#"{"count": 3, "automations": 1, "computers": 1, "computer": {"id": "c1", "name": "Studio"}}"#,
        "3 permissions for 1 automation, on Studio.",
    ),
    (
        "history_permissions",
        r#"{"count": 4, "fonsos": 1, "automations": 2, "computers": 2}"#,
        "4 permissions for 1 Fonso and 2 automations, on 2 computers.",
    ),
];

/// A phrase in English.
fn english(code: &str, values: &Value) -> String {
    let reader = Reader {
        language: Language::English,
        names: &(),
    };
    let source = json!({"code": code, "values": values});
    let Text::Phrase(source) = Text::from_json(&source).unwrap() else {
        unreachable!()
    };
    let read = phrase(&source, "cingulate", Some(&Where::Here), &reader).unwrap();
    (read.pieces.iter())
        .map(|piece| match piece {
            Piece::Words(text) | Piece::Name { text, .. } => text.to_string(),
            Piece::Count(count) => count.to_string(),
            other => panic!("{other:?} in {code}"),
        })
        .collect()
}

#[test]
fn the_english_of_a_permission_is_what_approvals_writes() {
    for (code, values, theirs) in COMBINATIONS {
        assert_eq!(
            english(code, &serde_json::from_str(values).unwrap()),
            theirs
        );
    }
}

/// Approvals has the English of a permission as one text for each `what`, with the same beginning and end in all thirteen. Here each of these
/// parts stands once, so this puts together every sentence that Approvals can write and compares it.
#[test]
fn every_combination_has_the_english_of_approvals() {
    let secret_or_name = |is: &str, name: &str| match is {
        "secret" => format!("Secret {name}"),
        _ => name.to_owned(),
    };
    let mut compared = 0;
    for what in WHAT {
        for place in PLACES {
            for is in ["named", "secret"] {
                for holder in HOLDERS {
                    for computers in [1, 5] {
                        let values = permission(is, place, what, holder, computers);
                        let name = values["subject"]["name"].as_str().unwrap();
                        let subject = secret_or_name(is, name);
                        let place = match place {
                            "in" => " in example/shop",
                            "to" => " to anna@example.com",
                            "on" => " on example.com",
                            _ => "",
                        };
                        let what = match what {
                            "nothing" => "",
                            "named" => ": Read issues, Close issues",
                            "read" => ": read",
                            "change" => ": change",
                            "send" => ": send",
                            "read_change" => ": read and change",
                            "read_send" => ": read and send",
                            "change_send" => ": change and send",
                            "all_three" => ": read, change and send",
                            "sent_only_to" => ", sent only to api.example.com, files.example.com",
                            "sign_in_to" => ", to sign in to example.com, shop.example.com",
                            "sudo_on" => ", used by sudo on studio",
                            _ => ", used by SSH for anna@server.example.com:22",
                        };
                        let holder = match holder {
                            "fonso" => "Juniper",
                            "fonso_and_workers" => "Juniper and its workers",
                            "project" => "garden",
                            "package" => "toolbox",
                            "automation" => "the automation Morning report",
                            _ => "the whole computer",
                        };
                        let on = if computers == 1 {
                            "on studio"
                        } else {
                            "on 5 computers"
                        };
                        assert_eq!(
                            english("history_permission", &values),
                            format!("{subject}{place}{what}. For {holder}, {on}.")
                        );
                        compared += 1;
                    }
                }
            }
        }
    }
    assert_eq!(compared, 13 * 4 * 2 * 6 * 2);
}
