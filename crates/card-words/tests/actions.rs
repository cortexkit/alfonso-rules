//! The names of what a signed permission allows: every published one is there in every language, and nothing else gets a translation.

use std::{collections::BTreeMap, fs, path::Path};

use card_words::{Text, Where, action, actions_by_label, filed, read_entry};
use sentences::{Language, Piece, Sentence, text};
use serde_json::{Value, json};

struct Published {
    id: String,
    label: String,
}

/// Every entry of the two lists that the Credential Vault publishes.
fn published() -> Vec<Published> {
    let github: Value = serde_json::from_str(include_str!(
        "../fixtures/github-vocabulary-v1.7/github-vocabulary.json"
    ))
    .unwrap();
    let secrets: Value = serde_json::from_str(include_str!(
        "../fixtures/secret-vocabulary-v1.1/secret-vocabulary.json"
    ))
    .unwrap();
    [&github["actions"], &github["groups"], &secrets["actions"]]
        .into_iter()
        .flat_map(|list| list.as_array().expect("a list of entries"))
        .map(|one| Published {
            id: one["id"].as_str().unwrap().to_owned(),
            label: one["label"].as_str().unwrap().to_owned(),
        })
        .collect()
}

fn by_id() -> BTreeMap<String, String> {
    (published().into_iter())
        .map(|one| (one.id, one.label))
        .collect()
}

fn foreign() -> impl Iterator<Item = Language> {
    Language::ALL
        .into_iter()
        .filter(|language| *language != Language::English)
}

fn said(sentence: Option<Sentence>) -> String {
    text(&sentence.expect("a known name"))
}

/// What the files of one language have, without the program that reads them. A missing sentence would otherwise come in English.
fn written(language: Language) -> BTreeMap<String, String> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("words/actions")
        .join(format!("{}.ftl", language.tag()));
    (fs::read_to_string(&file).unwrap().lines())
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once(" = "))
        .map(|(key, words)| (key.to_owned(), words.to_owned()))
        .collect()
}

#[test]
fn every_published_name_is_there_in_every_language() {
    let published = published();
    assert_eq!(published.len(), 75);
    let key = |id: &str| match id {
        // A word that Rust keeps for itself can't be the name of a sentence.
        "use" => "use_".to_owned(),
        _ => id.replace('.', "_"),
    };
    for language in Language::ALL {
        let written = written(language);
        assert_eq!(written.len(), published.len(), "{language:?}");
        for one in &published {
            let its = action(language, &one.id, &one.label)
                .unwrap_or_else(|| panic!("{language:?} has no words for {}", one.id));
            assert_eq!(its.language, language, "{}", one.id);
            let its = text(&its);
            if language == Language::English {
                assert_eq!(its, one.label, "{}", one.id);
                assert_eq!(written[&key(&one.id)].replace('’', "'"), one.label);
            } else {
                assert_eq!(its, written[&key(&one.id)], "{language:?}, {}", one.id);
                assert_ne!(its, one.label, "{language:?}, {}", one.id);
            }
        }
    }
}

/// Two actions that sound the same would let somebody allow one and think of the other.
#[test]
fn no_two_actions_have_the_same_name() {
    for language in Language::ALL {
        let mut names = BTreeMap::new();
        for one in published() {
            let name = said(action(language, &one.id, &one.label));
            if let Some(other) = names.insert(name.to_lowercase(), one.id.clone()) {
                panic!("{language:?}: {} and {other} are both “{name}”", one.id);
            }
        }
    }
}

/// "Yorum gönderme" also says "don't send a comment", so no Turkish name ends like that.
#[test]
fn a_turkish_name_never_reads_like_a_dont() {
    for one in published() {
        let name = said(action(Language::Turkish, &one.id, &one.label));
        assert!(name.ends_with("mek") || name.ends_with("mak"), "{name}");
        // "etmek ve tekrarlamak": the first of two verbs has the ending, too.
        for before in name.split(" ve ") {
            assert!(!before.ends_with("me") && !before.ends_with("ma"), "{name}");
        }
    }
}

#[test]
fn a_name_that_is_not_the_published_one_has_no_translation() {
    let labels = by_id();
    for language in Language::ALL {
        for (id, label) in &labels {
            for other in [
                format!("{label} "),
                format!(" {label}"),
                format!("{label}."),
                label.to_uppercase(),
                label.to_lowercase(),
                format!("{label}\u{200b}"),
                String::new(),
            ] {
                assert_eq!(action(language, id, &other), None, "{id}: {other:?}");
            }
        }
        // An apostrophe that only looks like the signed one is another letter.
        let id = "comment_edit_last";
        assert_eq!(labels[id], "Edit the bot's last comment");
        assert_eq!(action(language, id, "Edit the bot’s last comment"), None);
    }
}

#[test]
fn an_unknown_id_has_no_translation_whatever_it_is_called() {
    for language in Language::ALL {
        for id in [
            "",
            "Comment",
            "comment ",
            "use_",
            "github_repo_get",
            "github.repo.delete",
        ] {
            for label in by_id().values() {
                assert_eq!(action(language, id, label), None, "{id:?}: {label}");
            }
        }
    }
}

/// Then the signed id allows something else than the signed name says. No translation may hide that.
#[test]
fn a_name_of_another_id_has_no_translation() {
    let labels = by_id();
    for (id, own) in &labels {
        for label in labels.values().filter(|label| *label != own) {
            assert_eq!(action(Language::Turkish, id, label), None, "{id}: {label}");
        }
    }
}

#[test]
fn several_names_in_one_text_are_said_together_or_not_at_all() {
    let all = |labels: &str| actions_by_label(Language::German, labels).map(|one| text(&one));
    assert_eq!(
        all("Read, Send, Start test runs and releases").unwrap(),
        "Lesen, Senden, Testläufe starten und Versionen veröffentlichen"
    );
    assert_eq!(
        all("Use this secret").unwrap(),
        "Dieses Geheimnis verwenden"
    );
    for unknown in [
        "Read, Merge everything, Send",
        "Merge everything",
        "Read, Merge everything",
        "Merge everything, Read",
        // These begin or end like a known one.
        "Read everything",
        "Read, Send everything",
        "Post a comment and more",
        "Read, Post a comment…",
        // The commas aren't those of a list of names.
        "",
        ", ",
        "Read,",
        "Read, ",
        ", Read",
        "Read,Send",
        "Read, , Send",
        "read, send",
    ] {
        for language in Language::ALL {
            assert_eq!(actions_by_label(language, unknown), None, "{unknown:?}");
        }
    }
}

#[test]
fn a_name_with_a_comma_of_its_own_stays_one_name() {
    let label = "Edit an issue, its labels or assignees";
    assert_eq!(by_id()["issue_edit"], label);
    for language in Language::ALL {
        let own = said(action(language, "issue_edit", label));
        assert_eq!(said(actions_by_label(language, label)), own);
        let comment = said(action(language, "comment", "Post a comment"));
        let around = format!("Post a comment, {label}, Post a comment");
        let comma = match language {
            Language::SimplifiedChinese => "，",
            _ => ", ",
        };
        assert_eq!(
            said(actions_by_label(language, &around)),
            [&*comment, &own, &comment].join(comma)
        );
    }
    // Half of it is no name.
    assert_eq!(actions_by_label(Language::German, "Edit an issue"), None);
}

#[test]
fn a_list_of_all_names_is_read_whole() {
    let labels: Vec<String> = published().into_iter().map(|one| one.label).collect();
    let all = labels.join(", ");
    assert_eq!(said(actions_by_label(Language::English, &all)), all);
    for language in foreign() {
        let read = said(actions_by_label(language, &all));
        for one in published() {
            let own = said(action(language, &one.id, &one.label));
            assert!(read.contains(&own), "{language:?}: {own}");
        }
    }
}

/// The history says this one with a phrase of its own, and a person can see both on one day.
#[test]
fn signing_in_has_the_same_words_as_in_the_history() {
    for language in Language::ALL {
        let phrase = json!({"title": "Sign in with this login", "words": {"title": {"code": "sign_in_with_this_login", "module": "cingulate"}}});
        let there = card_words::explain_notice(
            &phrase,
            "cingulate",
            &Where::Here,
            &card_words::Reader {
                language,
                names: &(),
            },
        )
        .unwrap();
        let Text::Ours(there) = there.title() else {
            panic!("a phrase")
        };
        assert_eq!(
            text(&there[0].lines[0]),
            said(action(language, "sign_in", "Sign in with this login"))
        );
    }
}

/// An entry of the history as Approvals sends it, with these names behind "Can send".
fn entry(names: &str, module: &str) -> Value {
    json!({
        "summary": "Allow this access?",
        "facts": [{"label": "Can send", "value": names}],
        "details": [{"label": "Cedar", "value": format!("Can send: {names} · Covers only this Fonso, not its workers")}],
        "choice": {"answer": "Allowed for an hour"},
        "words": {
            "summary": "as_written",
            "facts": [{"label": {"code": "can_send_label", "module": module}, "value": "as_written"}],
            "details": [{"label": "as_written", "value": {"join": "dots", "of": [
                {"code": "can_send", "module": module, "values": {"what": names}},
                {"code": "covers_fonso_only", "module": "cingulate"},
            ]}}],
            "choice": {"answer": {"code": "answer_for_an_hour", "module": "cingulate"}},
        },
    })
}

#[test]
fn the_history_says_what_was_allowed_in_the_persons_language() {
    let read = |names: &str| {
        filed::entry(
            &entry(names, "cingulate"),
            "cingulate",
            "studio",
            None,
            Language::German,
        )
        .expect("an entry that can be read")
    };
    let line = |of: &Text| match of {
        Text::Ours(paragraphs) => Some(text(&paragraphs[0].lines[0])),
        Text::AsWritten => None,
    };
    let known = read("Post a comment, Sign in with this login");
    assert_eq!(
        line(known.get("facts/0/value").unwrap()).unwrap(),
        "Einen Kommentar schreiben, Mit diesem Login anmelden"
    );
    assert_eq!(
        line(known.get("details/0/value").unwrap()).unwrap(),
        "Kann senden: Einen Kommentar schreiben, Mit diesem Login anmelden · Gilt nur für diesen Fonso, nicht für seine Hilfsagenten"
    );
    // One name that isn't known keeps all of them as they came, and draws them as a name and not as words of the app.
    let names = "Post a comment, Merge everything";
    let unknown = read(names);
    assert_eq!(unknown.get("facts/0/value"), Some(&Text::AsWritten));
    let detail = unknown.get("details/0/value").unwrap();
    assert!(
        line(detail)
            .unwrap()
            .starts_with(&format!("Kann senden: {names} · "))
    );
    let Text::Ours(paragraphs) = detail else {
        panic!("a phrase")
    };
    assert!(
        (paragraphs[0].lines[0].pieces.iter())
            .any(|piece| matches!(piece, Piece::Name { text, .. } if text == names))
    );
}

/// Another service can call something else by the same English word.
#[test]
fn only_the_phrases_of_approvals_are_about_these_names() {
    let mut other = entry("Read", "cingulate");
    other["words"]["facts"][0]["label"] = json!("as_written");
    let reader = card_words::Reader {
        language: Language::German,
        names: &(),
    };
    let words = read_entry(&other, "cingulate", &Where::Here, &reader).unwrap();
    assert_eq!(words.get("facts/0/value"), Some(&Text::AsWritten));
}
