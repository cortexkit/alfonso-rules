//! The served card's words on the page and in the list, not just how a phrase reads by itself.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
};

use approval_words::{App, CardWording, CheckTitle, Headline, LeftOut, check, glance, page};
use card_words::said::{self, Allowed, Text};
use phone_approval::{At, CardText, Check, CheckAbout, CheckId, Place, Who};
use phone_signed::Facts;
use sentences::Language;
use serde_json::{Value, json, value::to_raw_value};

use super::{APP, Replay, cards, directories, manifest, names, read, served, snapshot, text};

const SHORTER_CARDS: [(&str, &str, &[&str]); 6] = [
    (
        "card-words",
        "card-words-v1-0.98.0",
        &["card-words/fixtures/card-words-v1.1"],
    ),
    (
        "phone-approval",
        "phone-ordinary-cards-v1-0.98.0",
        &["phone-approval/fixtures/phone-ordinary-cards-v1.7"],
    ),
    (
        "phone-approval",
        "served-time-v1-0.98.0",
        &["phone-approval/fixtures/served-time-v1"],
    ),
    (
        "phone-approval",
        "session-cards-v1-0.98.0",
        &[
            "card-words/fixtures/session-cards-v1.5",
            "phone-approval/fixtures/session-cards-v1",
        ],
    ),
    (
        "phone-approval",
        "tool-permission-v1.1-0.98.0",
        &[
            "phone-approval/fixtures/tool-permission-v1.5",
            "phone-approval/fixtures/tool-permission-v1.1",
        ],
    ),
    (
        "phone-approval",
        "windows-paths-v1-0.98.0",
        &["phone-approval/fixtures/windows-paths-v1"],
    ),
];

#[test]
fn shorter_cards_keep_the_choice_ids_of_their_predecessors() {
    fn choices(card: &Value) -> Vec<String> {
        Replay::new(card)
            .page()
            .options
            .into_iter()
            .map(|one| one.id)
            .collect()
    }
    let mut matched = 0;
    let mut differences = Vec::new();
    for (owner, tagged, previous) in SHORTER_CARDS {
        let fixtures = manifest().join("..").join(owner).join("fixtures");
        for file in files(&fixtures.join(tagged)) {
            let filename = file.file_name().unwrap().to_str().unwrap();
            // Some newer sets only supplied a subset of the files. Use the newest copy of each file.
            let Some(before) = previous
                .iter()
                .map(|dir| manifest().join("..").join(dir).join(filename))
                .find(|path| path.is_file())
            else {
                continue;
            };
            let (before, after) = (read(&before), read(&file));
            let (mut predecessors, mut successors) = (Vec::new(), Vec::new());
            cards(&before, filename, &mut predecessors);
            cards(&after, filename, &mut successors);
            let successors: BTreeMap<_, _> = successors.into_iter().collect();
            for (at, old) in predecessors {
                let expected = choices(old);
                if expected.is_empty() {
                    continue;
                }
                matched += 1;
                let Some(new) = successors.get(&at) else {
                    differences.push(format!("{tagged}/{at}: no card at the recorded location"));
                    continue;
                };
                let mut expected = expected;
                if tagged == "windows-paths-v1-0.98.0" && filename == "tool-exec.json" {
                    // This command now asks about this run only, not future runs.
                    expected.retain(|id| id != "allow_scope");
                }
                let actual = choices(new);
                if actual != expected {
                    differences.push(format!(
                        "{tagged}/{at}: {}: {actual:?}, expected {expected:?}",
                        new["prompt"]
                    ));
                }
            }
        }
    }
    assert!(matched > 40, "only {matched} paired answerable cards");
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn shorter_cards_name_everything_a_yes_allows() {
    let mut seen = 0;
    let mut with_home = 0;
    let mut missing = BTreeSet::new();
    for (owner, tagged, _) in SHORTER_CARDS {
        let dir = manifest()
            .join("..")
            .join(owner)
            .join("fixtures")
            .join(tagged);
        for file in files(&dir) {
            let sample = read(&file);
            let mut found = Vec::new();
            cards(
                &sample,
                file.file_name().unwrap().to_str().unwrap(),
                &mut found,
            );
            for (at, card) in found {
                let replay = Replay::new(card);
                let reading = replay.core.reading().unwrap();
                let page_read = reading.page();
                if !page_read.options.iter().any(|one| one.allows) {
                    continue;
                }
                seen += 1;
                let allowed = Allowed {
                    command: card["command"]
                        .as_str()
                        .or_else(|| card["sandboxEscape"]["command"].as_str()),
                    paths: card["paths"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .collect(),
                    pattern: page_read
                        .options
                        .iter()
                        .any(|one| one.id == "allow_scope")
                        .then(|| card["pattern"].as_str())
                        .flatten(),
                    home: card["home"].as_str(),
                };
                with_home += usize::from(allowed.home.is_some());
                let filed = said::Shown {
                    question: [&card["title"], &card["prompt"]]
                        .into_iter()
                        .filter_map(Value::as_str)
                        .map(Text::Filed)
                        .collect(),
                    rows: card["facts"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|row| {
                            if row["label"] == "Covers" && row["value"] == "Everything" {
                                Some(Text::Everything)
                            } else {
                                row["value"].as_str().map(Text::Filed)
                            }
                        })
                        .chain(card["sandboxEscape"]["command"].as_str().map(Text::Filed))
                        .collect(),
                    buttons: card["options"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .flat_map(|one| [&one["label"], &one["detail"]])
                        .filter_map(Value::as_str)
                        .map(Text::Filed)
                        .collect(),
                };
                let left = said::left_out(&allowed, &filed);
                if left != said::LeftOut::default() {
                    missing.insert(format!(
                        "{tagged}/{at}: filed {} leaves out {left:?}",
                        card["prompt"]
                    ));
                }
                for language in Language::ALL {
                    let shown = page(&reading, &App { language, ..APP });
                    if shown.left_out != LeftOut::default() {
                        missing.insert(format!(
                            "{tagged}/{at}: {language:?} leaves out {:?}",
                            shown.left_out
                        ));
                    }
                }
            }
        }
    }
    assert!(seen > 40, "only {seen} answerable cards");
    assert!(with_home > 0, "no answerable card supplied a home for ~");
    assert!(
        missing.is_empty(),
        "{}",
        missing.into_iter().collect::<Vec<_>>().join("\n")
    );
}

fn files(root: &Path) -> Vec<PathBuf> {
    let mut files_seen = Vec::new();
    for path in directories(root) {
        if path.is_dir()
            && !path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .ends_with("-invented")
        {
            files_seen.extend(files(&path));
        } else if path.extension().is_some_and(|ext| ext == "json") {
            files_seen.push(path);
        }
    }
    files_seen
}

fn check_file(name: &str, body: &str) {
    let bless = std::env::var_os("BLESS_CARD_PAGE_WORDS");
    let root = bless
        .as_deref()
        .filter(|value| *value != "1")
        .map_or_else(|| manifest().join("tests/pages/card-text"), PathBuf::from);
    if bless.is_some() {
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join(name), body).unwrap();
    }
    let file = root.join(name);
    assert_eq!(
        fs::read_to_string(&file).unwrap_or_else(|error| panic!("{}: {error}", file.display())),
        body,
        "{name}"
    );
}

/// Each different page once, below the names of all cards that have it.
fn once_each(pages: BTreeMap<String, Vec<String>>) -> String {
    let mut output = String::new();
    let mut groups = pages
        .into_iter()
        .map(|(body, at)| (at, body))
        .collect::<Vec<_>>();
    groups.sort();
    for (at, body) in groups {
        for place in at {
            writeln!(output, "=== {place} ===").unwrap();
        }
        writeln!(output, "{body}").unwrap();
    }
    output.pop();
    output
}

/// A signed card has no words of a service, so all that isn't a name, an id or an address has to be the app's own. Whatever is still in English
/// here is what a person signs without being able to read it.
#[test]
fn every_recorded_signed_card_is_drawn_in_turkish_and_german() {
    let vocabularies = manifest().join("../card-words/fixtures");
    let github = read(&vocabularies.join("github-vocabulary-v1.7/github-vocabulary.json"));
    let secrets = read(&vocabularies.join("secret-vocabulary-v1.1/secret-vocabulary.json"));
    let published: BTreeSet<String> = [&github["actions"], &github["groups"], &secrets["actions"]]
        .into_iter()
        .flat_map(|list| list.as_array().unwrap())
        .map(|one| one["id"].as_str().unwrap().to_owned())
        .collect();
    for language in [Language::Turkish, Language::German] {
        let mut pages = BTreeMap::<_, Vec<_>>::new();
        let (mut translated, mut left) = (BTreeSet::new(), BTreeSet::new());
        for which in ["phone-approval", "phone-signed"] {
            let root = manifest().join("..").join(which).join("fixtures");
            for file in files(&root) {
                let sample = read(&file);
                let name = file.strip_prefix(&root).unwrap().to_string_lossy();
                let mut found = Vec::new();
                cards(&sample, &name, &mut found);
                for (at, card) in found {
                    let replay = Replay::new(card);
                    let reading = replay.core.reading().unwrap();
                    let Some(facts) =
                        (reading.page().signed.as_ref()).and_then(|signed| signed.facts.as_deref())
                    else {
                        continue;
                    };
                    let shown = page(&reading, &App { language, ..APP });
                    let words = &shown.signed.as_ref().unwrap().permissions;
                    let permissions: Vec<_> = match facts {
                        Facts::Permission(one) => vec![one],
                        Facts::Permissions(all) => all.iter().collect(),
                        Facts::Install(install) => install
                            .permissions
                            .iter()
                            .map(|one| &one.permission)
                            .collect(),
                        _ => Vec::new(),
                    };
                    assert_eq!(words.len(), permissions.len(), "{at}");
                    let rows = words.iter().flat_map(|one| &one.rows);
                    let facts = permissions.iter().flat_map(|one| &one.rows);
                    for (words, facts) in rows.zip(facts) {
                        for (said, ability) in words.abilities.iter().zip(&facts.abilities) {
                            match said {
                                Some(said) => {
                                    assert_eq!(said.language, language);
                                    translated.insert(ability.label.clone());
                                }
                                None => {
                                    left.insert(ability.id.clone());
                                }
                            }
                        }
                    }
                    let body = snapshot::write_in(reading.page(), &shown, Some(language));
                    pages.entry(body).or_default().push(format!("{which}/{at}"));
                }
            }
        }
        for label in [
            "Use this secret",
            "Sign in with this login",
            "Start test runs and releases",
        ] {
            assert!(translated.contains(label), "no card has {label}");
        }
        // Other services have actions with names of their own, such as "Always use" one tool. Only what the vault has published is known here.
        let missing: Vec<_> = left.intersection(&published).collect();
        assert!(missing.is_empty(), "{language:?}: {missing:?}");
        check_file(&format!("signed-{}.txt", language.tag()), &once_each(pages));
    }
}

#[test]
fn every_recorded_card_has_its_words_on_the_page_or_stays_english() {
    let app = |language| App { language, ..APP };
    let mut pages = BTreeMap::<_, BTreeMap<_, Vec<_>>>::new();
    let mut without = BTreeSet::new();
    let mut translated = 0;
    let mut with_words = 0;
    for which in ["phone-approval", "phone-signed", "card-words"] {
        let root = manifest().join("..").join(which).join("fixtures");
        for file in files(&root) {
            let sample = read(&file);
            let name = file.strip_prefix(&root).unwrap().to_string_lossy();
            let shorter = SHORTER_CARDS.iter().any(|(owner, set, _)| {
                *owner == which && Path::new(name.as_ref()).starts_with(set)
            });
            let mut found = Vec::new();
            cards(&sample, &name, &mut found);
            for (at, card) in found {
                let at = format!("{which}/{at}");
                // Supply the paired vault independently of the card. Without it every
                // transfer would produce only the unreadable-card fallback.
                let vault = Path::new(name.as_ref())
                    .starts_with("vault-recovery-transfer-served-v1")
                    .then_some("fed-computer:9a1b770246dc582398a10d395abc782d");
                let replay = Replay::at_vault(card, vault);
                let reading = replay.core.reading().unwrap();
                let row =
                    phone_approval::glance(&to_raw_value(card).unwrap().into(), &names(vault));
                if card.get("words").is_none() {
                    assert!(
                        page(&reading, &app(Language::French)).card.is_none(),
                        "{at}"
                    );
                    assert!(glance(&row, &app(Language::French)).card.is_none(), "{at}");
                    without.insert(format!("{at}: English\n"));
                    if !shorter {
                        continue;
                    }
                } else {
                    with_words += 1;
                }
                for language in Language::ALL {
                    let shown = page(&reading, &app(language));
                    let list = glance(&row, &app(language));
                    if let Headline::Card(question) = &list.line
                        && let At::Card(path) = &question.at
                        && let Some(said) = &list.card
                    {
                        assert_eq!(said.all().count(), 1, "{at}: row shows only its question");
                        let page_text = shown.card.as_ref().and_then(|card| card.get(path));
                        assert_eq!(page_text, said.get(path), "{at}: {path}, {language:?}");
                    }
                    // A wildcard row can render its typed English phrase even when the rest of the card uses filed English.
                    let card_language = shown
                        .card
                        .as_ref()
                        .map_or(Language::English, |card| card.language);
                    if card_language != Language::English {
                        translated += 1;
                        assert_eq!(card_language, language, "{at}");
                    }
                    let label = if shown
                        .signed
                        .as_ref()
                        .is_some_and(|signed| signed.transfer.is_some())
                    {
                        "Signed transfer facts"
                    } else if card_language != Language::English {
                        card_language.tag()
                    } else {
                        "English"
                    };
                    let mut body = format!("Card texts: {label}\n");
                    if let Headline::Card(question) = &list.line {
                        writeln!(
                            body,
                            "List: {}",
                            snapshot::card_text(list.card.as_ref(), question)
                        )
                        .unwrap();
                    }
                    body.push_str(&snapshot::write(reading.page(), &shown));
                    pages
                        .entry(language.tag())
                        .or_default()
                        .entry(body)
                        .or_default()
                        .push(at.clone());
                }
            }
        }
    }
    assert!(
        with_words > 20 && translated > 100 && without.len() > 80,
        "{with_words} with facts, {translated} localized pages, {} without facts",
        without.len()
    );
    for (lang, pages) in pages {
        check_file(&format!("{lang}.txt"), &once_each(pages));
    }
    check_file(
        "without-words.txt",
        &without.into_iter().collect::<String>(),
    );
}

/// Each recorded card for one change in Calendar, Contacts or Reminders, as it stands on the page before and after its text was opened. The text
/// itself is English. So each sentence that protects somebody has to stand above it in the person's language.
#[test]
fn the_cards_for_one_change_say_everything_around_their_text_in_each_language() {
    let samples =
        read(&manifest().join("../card-words/fixtures/ability-changes-v1/change-cards.json"));
    for language in Language::ALL {
        let app = App { language, ..APP };
        let mut body = String::new();
        for sample in samples.as_array().unwrap() {
            let case = sample["case"].as_str().unwrap();
            let filed = &sample["request"]["params"];
            let (card, preview) = served(filed, ["cerebellum", "Browser and Computer Use"]);
            let mut replay = Replay::new(&card);
            let (label, text) = preview.unwrap();
            replay.reads_text(
                &json!({"result": {"label": label, "text": text, "challenge": "test-challenge"}}),
            );
            let reading = replay.core.reading().unwrap();
            let shown = page(&reading, &app);
            let filed_notes = filed["words"]["preview_notes"]
                .as_array()
                .map_or(0, Vec::len);
            let notes = &shown.to_read.as_ref().unwrap().notes;
            if language == Language::English {
                assert!(shown.card.is_none() && notes.is_empty(), "{case}");
            } else {
                assert_eq!(shown.card.as_ref().unwrap().language, language, "{case}");
                assert_eq!(notes.len(), filed_notes, "{case}");
            }
            assert!(shown.options.iter().all(|one| one.pale.is_none()), "{case}");
            writeln!(body, "=== {case} ===").unwrap();
            writeln!(body, "{}", snapshot::write(reading.page(), &shown)).unwrap();
        }
        body.pop();
        check_file(&format!("changes-{}.txt", language.tag()), &body);
    }
}

/// The cards about websites, apps, the mouse and logins with their short texts, whole, as they stand on the page. The sentences below a
/// title are one running text there, so they have to be read together and beside the buttons.
#[test]
fn the_calm_cards_about_websites_and_apps_read_whole_on_the_page_in_each_language() {
    let of_the_page = |name: &str| !name.starts_with("ability-") && !name.starts_with("organizer-");
    let recordings = [
        ("calm-cards-1", "calm-cards"),
        ("calm-cards-2", "chat-cards"),
    ];
    for (language, (recording, pages)) in
        (Language::ALL.into_iter()).flat_map(|language| recordings.map(|one| (language, one)))
    {
        let folder = manifest().join("../card-words/fixtures").join(recording);
        let app = App { language, ..APP };
        let mut body = String::new();
        for file in files(&folder) {
            let name = file.file_stem().unwrap().to_str().unwrap();
            // Nothing on the cards about abilities and about one change has become shorter. Their pages are elsewhere.
            if !of_the_page(name) {
                continue;
            }
            let mut filed = read(&file);
            // For an answer on all computers, Approvals puts a signed permission in place of their filed names. No recording has one for
            // these cards, and an app refuses the names alone. This page is about the sentences, so the answer stands here without either.
            for option in filed["options"].as_array_mut().unwrap() {
                option.as_object_mut().unwrap().remove("grant");
            }
            let (card, _) = served(&filed, ["cerebellum", "Browser and Computer Use"]);
            let replay = Replay::new(&card);
            let reading = replay.core.reading().unwrap();
            let shown = page(&reading, &app);
            // It names more sites than one value can, so it has no words and stays in English as a whole.
            let has_words = name != "websites-too-many";
            assert_eq!(
                shown.card.as_ref().map(|one| one.language),
                (has_words && language != Language::English).then_some(language),
                "{name}"
            );
            writeln!(body, "=== {name} ===").unwrap();
            writeln!(body, "{}", snapshot::write(reading.page(), &shown)).unwrap();
        }
        body.pop();
        check_file(&format!("{pages}-{}.txt", language.tag()), &body);
    }
}

#[test]
fn command_note_uses_the_filers_words_beside_the_approval_services_words() {
    let sample: Value = serde_json::from_str(include_str!("command-note.json")).unwrap();
    for (route, has_words) in [("phone-get", true), ("note-without-words-phone-get", false)] {
        let card = &sample[route]["reply"]["result"];
        let replay = Replay::new(card);
        let reading = replay.core.reading().unwrap();
        assert_eq!(reading.served().unwrap().filed_by(), Some("aft"));
        let note = reading
            .page()
            .what
            .as_ref()
            .unwrap()
            .command
            .as_ref()
            .unwrap()
            .note
            .as_ref()
            .unwrap();
        assert_eq!(note.text, card["commandNote"].as_str().unwrap());
        for language in Language::ALL {
            let shown = page(&reading, &App { language, ..APP });
            // A note without words keeps the whole card in English.
            let translated = has_words && language != Language::English;
            assert_eq!(shown.card.is_some(), translated, "{route} {language:?}");
            if let Some(card) = &shown.card {
                assert!(card.get("command_note").is_some(), "{route} {language:?}");
            }
        }
    }
    let served: Value = serde_json::from_str(include_str!(
        "../../../../card-words/fixtures/sandbox-escape-v1.8/asked-each-time.json"
    ))
    .unwrap();
    let card = served["phone-get"]["reply"]["result"].clone();
    let combined = &served["both-sentences-phone-get"]["reply"]["result"];
    assert!(
        combined["commandNote"]
            .as_str()
            .unwrap()
            .ends_with(card["commandNote"].as_str().unwrap())
    );
    for language in Language::ALL {
        let app = App { language, ..APP };
        let shown = |raw| {
            let replay = Replay::new(raw);
            page(&replay.core.reading().unwrap(), &app).card
        };
        // One unknown phrase makes the entire card fall back, including the options.
        let mut unknown = combined.clone();
        unknown["words"]["command_note"]["of"][0]["code"] = json!("invented_phrase");
        assert!(shown(&unknown).is_none(), "{language:?}");
        assert_eq!(
            shown(combined).is_some(),
            language != Language::English,
            "{language:?}"
        );
        if language == Language::English {
            assert!(shown(&card).is_none(), "English uses the original text");
            continue;
        }
        let translated =
            shown(&card).unwrap_or_else(|| panic!("the filer owns the note: {language:?}"));
        assert_eq!(translated.language, language);
        assert!(translated.get("command_note").is_some());
        assert!(translated.get("options/run_once/label").is_some());
        let mut wrong = card.clone();
        wrong["words"]["command_note"]["module"] = json!("cingulate");
        assert!(shown(&wrong).is_none());
    }
}

fn example() -> Value {
    json!({
        "elicitationId": "example", "state": "pending", "kind": "consent",
        "title": "Ask for help?", "prompt": "Ask for help?", "requesterLabel": "reserved:plexus",
        "options": [{"id": "allow", "effect": "grant", "label": "Allow once"},
                    {"id": "deny", "effect": "decline", "label": "Not now"}],
        "default": "deny",
        "words": {"title": "as_written", "prompt": "as_written",
                  "options": {"allow": {"label": {"code": "allow_once"}},
                              "deny": {"label": {"code": "not_now"}}}}
    })
}

#[test]
fn all_or_nothing_is_checked_against_the_texts_this_view_shows() {
    let app = App {
        language: Language::French,
        ..APP
    };
    let card = example();
    let shown = |card: &Value| {
        let replay = Replay::new(card);
        page(&replay.core.reading().unwrap(), &app)
    };
    let result = shown(&card);
    let translated = result.card.unwrap();
    assert_eq!(
        translated.all().map(|(path, _)| path).collect::<Vec<_>>(),
        [
            "options/allow/label",
            "options/deny/label",
            "prompt",
            "title"
        ]
    );
    assert!(super::text(&result.silence.unwrap()).contains("Pas maintenant"));

    let mut two_labels = card.clone();
    two_labels["options"][1]["local_label"] = json!("Allow once");
    two_labels["words"]["options"]["deny"]["local_label"] = json!({"code": "allow_once"});
    let result = shown(&two_labels);
    let translation = result.card.unwrap();
    assert!(translation.get("options/deny/local_label").is_none());
    assert!(super::text(&result.silence.unwrap()).contains("Pas maintenant"));

    let mut no_path = card.clone();
    // The full card is readable, but no text is made for an empty member with no words of its own.
    no_path["title"] = json!("");
    no_path["words"].as_object_mut().unwrap().remove("title");
    let reader = card_words::Reader {
        language: app.language,
        names: &(),
    };
    assert!(card_words::read(&no_path, "plexus", &reader).is_some());
    assert!(shown(&no_path).card.is_none());
    let row = phone_approval::glance(&to_raw_value(&no_path).unwrap().into(), &names(None));
    assert!(glance(&row, &app).card.is_some());

    let mut no_module = card.clone();
    no_module["requesterLabel"] = json!("direct");
    assert!(shown(&no_module).card.is_none());
    no_module["words"]["options"]["deny"]["label"]["module"] = json!("plexus");
    no_module["words"]["options"]["allow"]["label"]["module"] = json!("plexus");
    assert!(shown(&no_module).card.is_some());

    let mut damaged = card.clone();
    damaged["words"]["options"]["deny"] = json!(7);
    assert!(shown(&damaged).card.is_none());
}

/// A recorded request for paid media, with words for every text on it: each says that the text stays as it is.
fn paid_with_words() -> Value {
    let mut card = super::fixture(
        "consent-requester-astrocyte-media-v1.3/rule-ask-phone-get-reply.json",
    )["result"]
        .clone();
    let words = json!("as_written");
    let mark = |fields: &Value, candidates: &[&str]| -> Value {
        candidates
            .iter()
            .filter(|name| fields[**name].is_string())
            .map(|&name| (name.to_owned(), words.clone()))
            .collect::<serde_json::Map<_, _>>()
            .into()
    };
    let options = card["options"]
        .as_array()
        .unwrap()
        .iter()
        .map(|option| {
            (
                option["id"].as_str().unwrap().to_owned(),
                mark(option, &["label", "detail", "local_label"]),
            )
        })
        .collect::<serde_json::Map<_, _>>();
    let facts = card["facts"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|fact| mark(fact, &["label", "value"]))
        .collect::<Vec<_>>();
    let mut all = mark(&card, &["title", "prompt"]);
    all["target"] = mark(&card["target"], &["label"]);
    all["options"] = options.into();
    if card["facts"].is_array() {
        all["facts"] = json!(facts);
    }
    if card["noAnswer"].is_string() {
        all["no_answer"] = words;
    }
    card["words"] = all;
    card
}

/// What a paid request makes stands in its closed scope, where no words fit beside it. The card's own list says the same, and that row
/// has words.
#[test]
fn what_a_paid_request_makes_is_said_with_the_words_of_its_row() {
    let app = App {
        language: Language::French,
        ..APP
    };
    let mut card = paid_with_words();
    // A one-word output makes it easy to check that the question quotes the translated row.
    card["scope"]["media"]["output"] = json!("Output");
    card["facts"][0]["value"] = json!("Output");
    card["words"]["facts"][0]["value"] = json!({"code": "output"});
    let replay = Replay::new(&card);
    let reading = replay.core.reading().unwrap();
    let shown = page(&reading, &app);
    let title = text(&shown.question.unwrap().title);
    let of_row = shown.card.expect("the card is in French");
    let CardWording::Ours(said) = of_row.get("facts/0/value").unwrap() else {
        panic!("words of the service")
    };
    let said = text(&said[0].lines[0]);
    assert_ne!(said, "Output");
    assert!(
        title.contains(&format!("«\u{202f}{said}\u{202f}»")),
        "{title}"
    );

    let raw = to_raw_value(&card).unwrap().into();
    let list = glance(&phone_approval::glance(&raw, &names(None)), &app);
    let Headline::App(line) = list.line else {
        panic!("a sentence of the app")
    };
    assert!(text(&line).contains(&said), "{line:?}");
}

/// Spending Tracker records requests, not the replies a phone sees. Borrow the request ID, timestamps
/// and requester identity from a recorded phone reply, but take all displayed facts from each request.
#[test]
fn recorded_media_uses_the_same_output_on_the_list_and_the_page() {
    let root = manifest().join("../card-words/fixtures/spending-media-words-v1");
    for name in [
        "image",
        "video",
        "speech",
        "transcription",
        "music",
        "allowances",
        "limit",
        "image-legacy",
    ] {
        let request = read(&root.join(format!("{name}.card.json")));
        let mut card =
            super::fixture("consent-requester-astrocyte-media-v1.3/rule-ask-phone-get-reply.json")
                ["result"]
                .clone();
        for field in ["title", "target", "prompt", "options", "scope", "facts"] {
            card[field] = request[field].clone();
        }
        card["noAnswer"] = request["no_answer"].clone();
        if let Some(words) = request.get("words") {
            card["words"] = words.clone();
        }
        let replay = Replay::new(&card);
        let reading = replay.core.reading().unwrap();
        let media = reading
            .page()
            .what
            .as_ref()
            .unwrap()
            .media
            .as_ref()
            .unwrap();
        let scope = &request["scope"]["media"];
        assert_eq!(
            media.estimate_nanos,
            scope["est_cost_nanos"].as_u64().unwrap()
        );
        assert_eq!(media.maximum_nanos, scope["max_cost_nanos"].as_u64());
        assert_eq!(media.output.text, scope["output"]);
        let row = phone_approval::glance(&to_raw_value(&card).unwrap().into(), &names(None));
        for language in Language::ALL {
            let app = App { language, ..APP };
            let shown = page(&reading, &app);
            let translated = language != Language::English && name != "image-legacy";
            assert_eq!(shown.card.is_some(), translated, "{name} {language:?}");
            let output = if let Some(words) = shown.card {
                let CardWording::Ours(said) = words.get("facts/0/value").unwrap() else {
                    panic!("{name}")
                };
                text(&said[0].lines[0])
            } else {
                scope["output"].as_str().unwrap().to_owned()
            };
            let title = text(&shown.question.unwrap().title);
            let Headline::App(line) = glance(&row, &app).line else {
                panic!("{name}")
            };
            assert!(
                title.contains(&output),
                "{name} {language:?}: {title} vs {output}"
            );
            assert!(
                text(&line).contains(&output),
                "{name} {language:?}: {line:?} vs {output}"
            );
        }
    }
}

/// Without such a row nothing says it in the person's language, so the texts of the card stay English together.
#[test]
fn an_output_that_no_row_repeats_keeps_the_card_english() {
    let app = App {
        language: Language::French,
        ..APP
    };
    let mut card = paid_with_words();
    let is_there = |card: &Value| {
        let replay = Replay::new(card);
        let reading = replay.core.reading().unwrap();
        assert!(reading.page().what.as_ref().unwrap().media.is_some());
        page(&reading, &app).card.is_some()
    };
    assert!(
        is_there(&card),
        "each text stays as it is, and that is known"
    );
    card["facts"][0]["value"] = json!("Something else");
    assert!(!is_there(&card));
}

/// The system's window has the words of the page behind it, and only while that page shows the card that was tapped.
#[test]
fn the_window_of_the_system_says_the_card_in_the_same_language() {
    let app = App {
        language: Language::French,
        ..APP
    };
    let mut card = example();
    // Any phrase that stands alone will do for the question.
    for name in ["title", "prompt"] {
        card[name] = json!("Not now");
        card["words"][name] = json!({"code": "not_now"});
    }
    let replay = Replay::new(&card);
    let reading = replay.core.reading().unwrap();
    let what = reading.page().what.clone().unwrap();
    let question = what.title.clone().or(what.prompt.clone()).unwrap();
    let option = reading.page().options[0].label.clone();
    let mut asked = Check {
        number: CheckId::for_tests(1),
        question: question.clone(),
        who: Who::NotNamed,
        place: Place::On("studio".into()),
        option: option.clone(),
        about: CheckAbout::TheCard,
    };
    let shown = page(&reading, &app).card.expect("the page is in French");
    let ours = |text: &CardText| {
        let At::Card(path) = &text.at else {
            panic!("a text of the card")
        };
        let Some(CardWording::Ours(paragraphs)) = shown.get(path) else {
            panic!("words of the service")
        };
        super::text(&paragraphs[0].lines[0])
    };

    let said = check(&asked, Some(&reading), &app);
    let CheckTitle::App(title) = said.title else {
        panic!("not in English")
    };
    assert_eq!(super::text(&title), ours(&question));
    assert_ne!(super::text(&title), question.text);
    assert!(super::text(&said.line).contains(&ours(&option)));

    // The card has changed since.
    asked.question.text.push('?');
    let said = check(&asked, Some(&reading), &app);
    assert_eq!(said.title, CheckTitle::Card(asked.question.clone()));
    assert!(super::text(&said.line).contains(&option.text));
}
