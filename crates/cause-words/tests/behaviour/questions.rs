//! Samples of the questions of "Verify it's you" that Connected Devices asks.
//!
//! One changed value after the other isn't enough for them: a word of one choice brings values along that no other word has, and two
//! choices together make a sentence of their own. So here each word stands with each word of the others, with the values that belong to it.

use std::collections::BTreeSet;

use cortexkit_causes::{PhraseDefinition, ValueSpec, ValueType};
use sentences::Language;
use serde_json::{Map, Value, json};

/// Phrase, value, choice, words: the value is there with these words of the choice, and with no other. If a choice is itself brought by
/// another one, it stands before the values that it brings.
const COMES_WITH: [(&str, &str, &str, &[&str]); 24] = [
    ("add_computer_that_may_add", "others", "scope", &["more"]),
    (
        "add_computer_that_may_add",
        "replaces",
        "replacement",
        &["yes"],
    ),
    ("add_computer_to_account", "others", "scope", &["more"]),
    (
        "add_computer_to_account",
        "replaces",
        "replacement",
        &["yes"],
    ),
    (
        "allow_device_actions",
        "actions",
        "availability",
        &["available", "future_listed"],
    ),
    (
        "allow_device_actions",
        "has_more",
        "availability",
        &["available", "future_listed"],
    ),
    ("allow_device_actions", "more", "has_more", &["yes"]),
    (
        "allow_device_sign_ins_and_keys",
        "device",
        "identity",
        &["named"],
    ),
    (
        "choose_computer_hub",
        "target",
        "choice",
        &["set", "rejoin", "leave"],
    ),
    (
        "give_group_operation",
        "devices",
        "used_by",
        &["current", "current_and_future"],
    ),
    (
        "give_group_operation",
        "has_more",
        "used_by",
        &["current", "current_and_future"],
    ),
    ("give_group_operation", "more", "has_more", &["yes"]),
    ("keep_replaced_computer", "target", "identity", &["named"]),
    (
        "pair_computer",
        "answers",
        "access",
        &["alfonso", "alfonso_and_add_computers"],
    ),
    ("pair_computer", "others", "introduces", &["some"]),
    ("pair_computer_replacing", "answers", "access", &["alfonso"]),
    ("pair_computer_replacing", "others", "introduces", &["some"]),
    (
        "pair_computer_replacing_with_alfonso_and_add_computers",
        "others",
        "introduces",
        &["some"],
    ),
    (
        "pair_device_with_computers",
        "computers",
        "targets",
        &["listed"],
    ),
    (
        "pair_approved_computer",
        "local_computer",
        "here",
        &["named"],
    ),
    (
        "pair_introduced_computer",
        "local_computer",
        "here",
        &["named"],
    ),
    (
        "pair_introduced_computer_with_alfonso",
        "local_computer",
        "here",
        &["named"],
    ),
    ("pair_qr_device", "group", "access", &["group"]),
    ("restore_device_access", "count", "shows_count", &["yes"]),
];

/// The samples of one question, each with a label. `None` for a phrase of the card, which has values of other types.
pub(crate) fn samples(
    phrase: &PhraseDefinition,
    language: Language,
) -> Option<Vec<(String, Map<String, Value>)>> {
    if phrase.r#as.as_str() != "sentence"
        && phrase
            .values
            .iter()
            .any(|value| value.value_type == ValueType::Names)
    {
        return None;
    }
    let mut all = vec![Map::new()];
    for value in &phrase.values {
        let forms = forms(value, language)?;
        all = (all.iter())
            .flat_map(|before| {
                forms.iter().map(|form| {
                    let mut one = before.clone();
                    one.insert(value.name.clone(), form.clone());
                    one
                })
            })
            .collect();
    }
    let rules = || COMES_WITH.iter().filter(|rule| rule.0 == phrase.code);
    for value in phrase.values.iter().filter(|value| value.optional) {
        let has_rule = rules().any(|rule| rule.1 == value.name);
        assert!(has_rule, "{}: when is `{}` there?", phrase.code, value.name);
    }
    for sample in &mut all {
        for (_, value, choice, words) in rules() {
            let is_there = (sample.get(*choice))
                .and_then(Value::as_str)
                .is_some_and(|word| words.contains(&word));
            if !is_there {
                sample.remove(*value);
            }
        }
    }
    if phrase.code == "pair_qr_device" {
        all.retain(is_worth_reading);
    }
    // A program that forgets a value is wrong, but what is said then has to be a sentence, too.
    let mut without = Vec::new();
    for (_, value, choice, words) in rules() {
        for word in *words {
            let full = (all.iter())
                .find(|one| one.get(*choice) == Some(&json!(word)) && one.contains_key(*value));
            let mut one = full.unwrap().clone();
            one.remove(*value);
            // Without a list, nothing says how many more there are.
            if matches!(*value, "actions" | "devices" | "has_more") {
                one.remove("has_more");
                one.remove("more");
            }
            without.push((format!("{}, but no {value}", label(phrase, &one)), one));
        }
    }
    let mut before = BTreeSet::new();
    let all = all.into_iter().map(|one| (label(phrase, &one), one));
    let mut all: Vec<_> = all
        .filter(|(_, one)| before.insert(Value::from(one.clone()).to_string()))
        .collect();
    all.extend(without);
    Some(all)
}

/// All words with all others are 144 questions, and nobody reads those. Each proof stands with each kind of device and with each access,
/// and what the device may do then stands with each of them only where nothing is said about a proof.
fn is_worth_reading(sample: &Map<String, Value>) -> bool {
    let is = |name: &str, word: &str| sample[name] == word;
    let same_place = is("class", "phone") && is("access", "group")
        || is("class", "app") && is("access", "none")
        || is("class", "sim") && is("access", "declared");
    is("proof", "none") || same_place && (is("approves", "no") || is("proof", "verified"))
}

/// The words of the choices and the numbers, because they tell the samples apart.
fn label(phrase: &PhraseDefinition, sample: &Map<String, Value>) -> String {
    let parts = phrase.values.iter().filter_map(|value| {
        let said = sample.get(&value.name)?;
        match value.value_type {
            ValueType::Choice => Some(format!("{} {}", value.name, said.as_str()?)),
            ValueType::Count => Some(format!("{} {said}", value.name)),
            ValueType::Names => Some(format!("{} {}", value.name, said["total"])),
            _ => None,
        }
    });
    let label = parts.collect::<Vec<_>>().join(", ");
    if label.is_empty() {
        "all".to_owned()
    } else {
        label
    }
}

fn forms(value: &ValueSpec, language: Language) -> Option<Vec<Value>> {
    let name = match value.name.as_str() {
        "actions" => "Read files, Send messages",
        "computers" => "\"studio\" (key 7c1e), \"attic\" (key 09bd)",
        "device" | "phone" => "Pixel 9",
        "devices" => "Pixel 9, iPad",
        "digits" => "482913",
        "group" => "Family",
        "introducer" => "attic",
        "key" => "4f7k",
        "left" => "studio",
        "local_computer" => "garden",
        "name" => "workshop",
        "old" | "replaces" => "old studio",
        "operation" => "Read files",
        "platform" => "Android",
        "right" => "attic",
        "switch" => "Files",
        "target" => "studio",
        _ => "model.json",
    };
    match value.value_type {
        ValueType::Name => Some(vec![json!(name)]),
        ValueType::Choice => Some(
            value
                .options
                .iter()
                .flatten()
                .map(|one| json!(one))
                .collect(),
        ),
        ValueType::Count => {
            let mut counts = vec![json!(1), json!(5)];
            // Only these two have a form of their own for whole millions.
            if matches!(language, Language::Spanish | Language::French) {
                counts.push(json!(1_000_000));
            }
            Some(counts)
        }
        // Two with the same name are told apart by their short keys.
        ValueType::Names => Some(vec![
            json!({"names": ["\"studio\""], "total": 1}),
            json!({"names": ["\"studio\" (01234567)", "\"studio\" (76543210)"], "total": 2}),
        ]),
        _ => None,
    }
}
