//! What Browser and Computer Use asks on cards, in all languages: websites, apps, the mouse and the keyboard, logins, a browser that is
//! stuck, emails with Apple Mail, and the abilities of a Fonso.

mod whole_cards;

use std::{collections::BTreeSet, fs, path::Path};

use card_words::{Reader, Text, Why, explain, read};
use sentences::{EnglishZone, Language, text};
use serde_json::{Value, json};

const OWNER: &str = "cerebellum";
const FIRST_RECORDING: &str = "browser-cards-v1";
const CURRENT_RECORDING: &str = "browser-cards-v2";
/// The same cards with fewer and shorter texts, which newer versions send.
const CALM_RECORDING: &str = "calm-cards-1";
const CALM_CARDS: usize = 81;
/// Those of them that are different since every writing in Slack, Discord and Telegram is asked for.
const CHAT_RECORDING: &str = "calm-cards-2";
const CHAT_CARDS: usize = 22;
/// The cards about Apple Mail, since a Fonso writes emails only from accounts that it may read.
const MAIL_RECORDING: &str = "mail-writing-cards-1";
const MAIL_CARDS: usize = 2;

/// It names more sites than a list in a sentence shows. An app would say "and 3 more" where the person has to see everything that they
/// allow, so this card comes without words.
const WITHOUT_WORDS: &str = "websites-too-many";

fn json_at(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

/// All recorded cards, in the order of their names.
fn recorded(recording: &str) -> Vec<(String, Value)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(recording);
    let mut cards: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|file| {
            let path = file.unwrap().path();
            let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
            (name, json_at(&path))
        })
        .collect();
    cards.sort_by(|(one, _), (other, _)| one.cmp(other));
    cards
}

fn recorded_with_words(recording: &str) -> Vec<(String, Value)> {
    let mut cards = recorded(recording);
    cards.retain(|(name, _)| name != WITHOUT_WORDS);
    cards
}

/// Invented cards for the phrases and forms that no recorded card has.
fn own() -> Vec<(String, Value)> {
    let cases: Value = serde_json::from_str(include_str!("filings/browser-cards.json")).unwrap();
    let cases = cases.as_array().unwrap().iter();
    cases
        .map(|one| {
            let name = one["case"].as_str().unwrap().to_owned();
            (name, one["card"].clone())
        })
        .collect()
}

fn reader(language: Language) -> Reader<'static> {
    Reader {
        language,
        names: &(),
    }
}

/// The cards write the one moment that they have in UTC.
fn zone() -> EnglishZone {
    EnglishZone {
        offset: chrono::FixedOffset::east_opt(0).unwrap(),
        now: 0,
    }
}

#[test]
fn the_earlier_browser_cards_keep_their_known_english_differences() {
    let cards = recorded_with_words(FIRST_RECORDING);
    assert_eq!(cards.len(), 79);
    let english = reader(Language::English);
    let mut differences = Vec::new();
    for (name, card) in cards {
        let words = explain(&card, OWNER, &english).unwrap_or_else(|why| panic!("{name}: {why}"));
        differences.extend(words.differences(zone()).map(|one| {
            json!({"card": name, "path": one.path, "filed": one.filed, "rendered": one.rendered})
        }));
    }
    let expected: Vec<Value> =
        serde_json::from_str(include_str!("filings/browser-cards-v1-differences.json")).unwrap();
    for (actual, expected) in differences.iter().zip(&expected) {
        assert_eq!(actual, expected);
    }
    assert_eq!(differences.len(), expected.len());
}

#[test]
fn the_invented_browser_cards_match_their_filed_english() {
    whole_cards::prove(OWNER, &own(), zone());
}

#[test]
fn the_current_browser_cards_match_their_filed_english() {
    let cards = recorded_with_words(CURRENT_RECORDING);
    assert_eq!(cards.len(), 81);
    whole_cards::prove(OWNER, &cards, zone());
}

#[test]
fn the_cards_about_browsers_and_apps_read_whole_in_every_language() {
    let mut cards = recorded_with_words(FIRST_RECORDING);
    cards.extend(own());
    whole_cards::pages("browser-cards", OWNER, &cards, zone());
}

#[test]
fn the_current_browser_cards_read_whole_in_every_language() {
    let cards = recorded_with_words(CURRENT_RECORDING);
    whole_cards::pages(CURRENT_RECORDING, OWNER, &cards, zone());
}

#[test]
fn the_calm_browser_cards_match_their_filed_english() {
    let cards = recorded_with_words(CALM_RECORDING);
    assert_eq!(cards.len(), CALM_CARDS - 1);
    whole_cards::prove(OWNER, &cards, zone());
    let cards = recorded_with_words(CHAT_RECORDING);
    assert_eq!(cards.len(), CHAT_CARDS);
    whole_cards::prove(OWNER, &cards, zone());
    let cards = recorded_with_words(MAIL_RECORDING);
    assert_eq!(cards.len(), MAIL_CARDS);
    whole_cards::prove(OWNER, &cards, zone());
}

#[test]
fn the_calm_browser_cards_read_whole_in_every_language() {
    for recording in [CALM_RECORDING, CHAT_RECORDING, MAIL_RECORDING] {
        let cards = recorded_with_words(recording);
        whole_cards::pages(recording, OWNER, &cards, zone());
    }
}

/// What Browser and Computer Use says itself has to differ from its English on every card, or a phrase has no translation or a copied one.
/// The texts that may read the same are listed here, so that a new one is looked at.
#[test]
fn nothing_on_a_calm_card_stays_english_but_names_and_addresses() {
    let mut english_ones = BTreeSet::new();
    let cards = recorded_with_words(CALM_RECORDING);
    for (name, card) in cards
        .into_iter()
        .chain(recorded_with_words(CHAT_RECORDING))
        .chain(recorded_with_words(MAIL_RECORDING))
    {
        let english = explain(&card, OWNER, &reader(Language::English)).unwrap();
        for reach in REACH {
            let language = reach.language;
            let words = read(&card, OWNER, &reader(language))
                .unwrap_or_else(|| panic!("{name}, {language:?}: a phrase has no translation"));
            for (at, said) in words.all() {
                // What the person has in Calendar, Mail and the like: they chose these names themselves.
                if at.starts_with("picks/") && at.contains("/rows/") {
                    continue;
                }
                let text = match said {
                    Text::AsWritten => english.filed(at).unwrap().to_owned(),
                    said if rendered(Some(said)) == rendered(english.get(at)) => {
                        rendered(Some(said))
                    }
                    _ => continue,
                };
                let is_known = NAMES.contains(&&*text)
                    || is_an_address(&text)
                    || text.starts_with("Editor Editor Editor ")
                    // A moment that the app writes, not this crate.
                    || text == "<at 1700000000250>"
                    || (language, &*text) == (Language::German, "App");
                if !is_known {
                    english_ones.insert(format!("{language:?}, {at}: {text}"));
                }
            }
        }
    }
    assert_eq!(english_ones, BTreeSet::new());
}

/// What others have named: programs, their publishers, a login, and the abilities of a Fonso.
const NAMES: [&str; 23] = [
    "Arc",
    "Calendar",
    "Chrome Canary",
    "Chromium",
    "Contacts",
    "Editor",
    "Editor? Publisher Example OK",
    "Example (Publisher) Ltd…079ba6adbde381ca…",
    "Example Publisher",
    "Fixture Publisher",
    "Ghostty",
    "Mail",
    "Messages",
    "Microsoft Edge",
    "Opera",
    "Python",
    "Reminders",
    "Safari",
    "Slack",
    "Test window",
    "Vivaldi",
    "Writing in Apple Mail",
    "work",
];

/// One or several addresses, paths or identifiers such as `com.example.Editor`, and nothing else.
fn is_an_address(text: &str) -> bool {
    text.split(", ")
        .all(|one| one.contains(['.', '/', '\\']) && !one.contains(' '))
}

#[test]
fn a_card_with_too_many_sites_stays_as_it_came() {
    for (recording, count) in [
        (FIRST_RECORDING, 80),
        (CURRENT_RECORDING, 82),
        (CALM_RECORDING, CALM_CARDS),
    ] {
        let cards = recorded(recording);
        assert_eq!(cards.len(), count, "{recording}");
        let (_, card) = cards
            .iter()
            .find(|(name, _)| name == WITHOUT_WORDS)
            .unwrap();
        assert!(card.get("words").is_none(), "{recording}");
        for language in Language::ALL {
            let why = explain(card, OWNER, &reader(language)).unwrap_err();
            assert_eq!(why.reason, Why::MissingWords, "{recording}");
            assert!(
                read(card, OWNER, &reader(language)).is_none(),
                "{recording}"
            );
        }
    }
}

#[test]
fn each_phrase_about_browsers_and_apps_stands_on_a_card_or_permission_row() {
    fn walk(value: &Value, codes: &mut BTreeSet<String>) {
        match value {
            Value::Object(fields) => {
                codes.extend(
                    (fields.get("code"))
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                );
                fields.values().for_each(|one| walk(one, codes));
            }
            Value::Array(all) => all.iter().for_each(|one| walk(one, codes)),
            _ => {}
        }
    }
    let list =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../cause-words/words/cerebellum/causes.json");
    let listed: BTreeSet<_> = (json_at(&list)["phrases"].as_array().unwrap().iter())
        .map(|one| one["code"].as_str().unwrap().to_owned())
        .collect();
    let mut codes = BTreeSet::new();
    for (_, card) in recorded_with_words(FIRST_RECORDING)
        .into_iter()
        .chain(recorded_with_words(CURRENT_RECORDING))
        .chain(recorded_with_words(CALM_RECORDING))
        .chain(recorded_with_words(CHAT_RECORDING))
        .chain(recorded_with_words(MAIL_RECORDING))
        .chain(own())
    {
        walk(&card["words"], &mut codes);
    }
    for rows in [
        include_str!("../fixtures/browser-permission-rows-v1/rows.json"),
        include_str!("filings/change-rows.json"),
    ] {
        let rows: Value = serde_json::from_str(rows).unwrap();
        for row in rows["grants"].as_array().unwrap() {
            walk(&row["words"], &mut codes);
        }
    }
    let changes: Value = serde_json::from_str(include_str!("filings/change-cards.json")).unwrap();
    for one in changes.as_array().unwrap() {
        walk(&one["card"]["words"], &mut codes);
    }
    // Eleven of them come only from versions before 0.5.0. The older recordings have them.
    assert_eq!(listed.len(), 266);
    assert_eq!(codes, listed);
}

/// One phrase, read as the title of a card that has nothing else.
fn say(code: &str, values: Value, language: Language) -> String {
    let card = json!({
        "kind": "consent", "title": "Title", "prompt": "Question",
        "options": [{"id": "deny", "label": "No"}],
        "words": {
            "title": {"code": code, "values": values}, "prompt": "as_written",
            "options": {"deny": {"label": "as_written"}},
        },
    });
    let words =
        explain(&card, OWNER, &reader(language)).unwrap_or_else(|why| panic!("{code}: {why}"));
    rendered(words.get("title"))
}

fn rendered(at: Option<&Text>) -> String {
    let Some(Text::Ours(paragraphs)) = at else {
        panic!("expected a rendered text, got {at:?}");
    };
    paragraphs
        .iter()
        .flat_map(|one| &one.lines)
        .map(text)
        .collect()
}

#[test]
fn the_email_button_says_it_sends_and_names_who_may_keep_sending() {
    let address = "anna@example.com";
    let button = |values: Value, language| {
        let card = json!({
            "kind": "consent", "title": "Title", "prompt": "Question",
            "options": [{"id": "send_always", "label": "Send"}],
            "words": {
                "title": "as_written", "prompt": "as_written",
                "options": {
                    "send_always": {"label": {"code": "always_allow_emails_to", "values": values}}
                },
            },
        });
        let words = explain(&card, OWNER, &reader(language)).unwrap();
        if language != Language::English {
            assert!(read(&card, OWNER, &reader(language)).is_some());
        }
        rendered(words.get("options/send_always/label"))
    };
    for (where_, expected) in [
        (
            "unsaid",
            [
                "Send, and always allow this Fonso to email anna@example.com",
                "Send, and always allow Cedar to email anna@example.com",
            ],
        ),
        (
            "this_computer",
            [
                "Send, and always allow this Fonso to email anna@example.com, on this computer only",
                "Send, and always allow Cedar to email anna@example.com, on this computer only",
            ],
        ),
    ] {
        let unnamed = json!({"address": address, "where": where_});
        let mut named = unnamed.clone();
        named["fonso"] = json!({"id": "agent-cedar", "name": "Cedar"});
        for (values, expected) in [unnamed.clone(), named.clone()].into_iter().zip(expected) {
            assert_eq!(button(values, Language::English), expected);
        }
        for (reach, this_fonso) in REACH.into_iter().zip([
            "bu fonso",
            "este fonso",
            "diesem fonso",
            "ce fonso",
            "这个 fonso",
        ]) {
            for (values, sender) in [(unnamed.clone(), this_fonso), (named.clone(), "cedar")] {
                let button = button(values, reach.language).to_lowercase();
                for piece in [address, reach.always, sender] {
                    assert!(button.contains(piece), "{button}");
                }
                assert_eq!(
                    button.contains(this_fonso),
                    sender == this_fonso,
                    "{button}"
                );
                assert_eq!(
                    button.contains(reach.only_here),
                    where_ == "this_computer",
                    "{button}"
                );
            }
        }
    }
}

/// What a language says for a site with everything below it, for a site alone, for this computer alone, for at most a time, and for the
/// computer as a whole.
struct Reach {
    language: Language,
    below: &'static str,
    alone: &'static str,
    only_here: &'static str,
    at_most: &'static str,
    always: &'static str,
    all_public: &'static str,
}

const REACH: [Reach; 5] = [
    Reach {
        language: Language::Turkish,
        below: "tüm alt alan adları dahil",
        alone: "alt alan adları hariç",
        only_here: "yalnızca bu bilgisayarda",
        at_most: "en fazla",
        always: "her zaman izin ver",
        all_public: "herkese açık tüm web sitelerinde",
    },
    Reach {
        language: Language::Spanish,
        below: "con todos los subdominios",
        alone: "sin subdominios",
        only_here: "solo en este equipo",
        at_most: "como máximo",
        always: "permitir siempre",
        all_public: "todos los sitios web públicos",
    },
    Reach {
        language: Language::German,
        below: "mit allen subdomains",
        alone: "ohne subdomains",
        only_here: "nur auf diesem computer",
        at_most: "höchstens",
        always: "immer erlauben",
        all_public: "allen öffentlichen websites",
    },
    Reach {
        language: Language::French,
        below: "avec tous les sous-domaines",
        alone: "sans les sous-domaines",
        only_here: "uniquement sur cet ordinateur",
        at_most: "au maximum",
        always: "toujours autoriser",
        all_public: "tous les sites web publics",
    },
    Reach {
        language: Language::SimplifiedChinese,
        below: "包括所有子域名",
        alone: "不包括子域名",
        only_here: "仅限在这台电脑上",
        at_most: "最多",
        always: "始终允许",
        all_public: "所有公开网站",
    },
];

/// A button names what widens or narrows its yes before the sites, so that a long list can't hide it.
#[test]
fn a_button_for_sites_says_how_far_its_yes_reaches_before_it_names_them() {
    let names = |name: &str| json!({"names": [name], "total": 1});
    for reach in REACH {
        for here in [false, true] {
            for (domains, sites) in [(true, false), (false, true), (true, true)] {
                let mut values = json!({"where": if here { "this_computer" } else { "unsaid" }});
                if domains {
                    values["domains"] = names("orchard.example");
                }
                if sites {
                    values["sites"] = names("harvest.example");
                }
                let button = say("always_allow_on_sites", values, reach.language).to_lowercase();
                let at = |words: &str| button.find(words);
                let first = at("orchard.example").or(at("harvest.example")).unwrap();
                assert!(at(reach.always).unwrap() < first, "{button}");
                assert_eq!(at(reach.only_here).is_some(), here, "{button}");
                assert!(at(reach.only_here).is_none_or(|at| at < first), "{button}");
                assert_eq!(at(reach.below).is_some(), domains, "{button}");
                assert_eq!(at(reach.alone).is_some(), sites, "{button}");
                if domains {
                    assert!(at(reach.below) < at("orchard.example"), "{button}");
                }
                if sites {
                    assert!(at(reach.alone) < at("harvest.example"), "{button}");
                }
            }
        }
        let time = 1_800_000;
        let button = say(
            "allow_on_sites_for_a_while",
            json!({"sites": names("harvest.example"), "time": time}),
            reach.language,
        );
        for words in [reach.at_most, reach.alone] {
            let at = button.to_lowercase().find(words).unwrap();
            assert!(at < button.find("harvest.example").unwrap(), "{button}");
        }
        for code in [
            "allow_on_listed_sites_for_a_while",
            "allow_on_public_sites_for_a_while",
        ] {
            let button = say(code, json!({"time": time}), reach.language).to_lowercase();
            assert!(button.contains(reach.at_most), "{button}");
        }
        // Below a button without room for them, the sites are told apart in the same words.
        for (code, value, words) in [
            ("domains_are", "domains", reach.below),
            ("sites_are", "sites", reach.alone),
        ] {
            let below = say(
                code,
                json!({value: names("orchard.example")}),
                reach.language,
            );
            assert!(below.to_lowercase().contains(words), "{below}");
        }
    }
}

#[test]
fn a_button_for_all_public_sites_says_all_and_where_it_counts() {
    for reach in REACH {
        for here in [false, true] {
            let place = json!({"where": if here { "this_computer" } else { "unsaid" }});
            for (code, mark) in [
                ("always_allow_on_public_sites", reach.all_public),
                ("always_allow_on_listed_sites", reach.always),
                ("card_allow_public_always", reach.all_public),
                ("card_allow_always", reach.always),
            ] {
                let button = say(code, place.clone(), reach.language).to_lowercase();
                assert!(button.contains(mark), "{button}");
                assert!(button.contains(reach.always), "{button}");
                assert_eq!(button.contains(reach.only_here), here, "{button}");
            }
        }
    }
}

/// The settings use the same three names. One that differs in one place would look like a fourth kind of access.
#[test]
fn a_kind_of_access_has_one_name_everywhere() {
    for (language, names) in [
        (
            Language::Turkish,
            ["Gezinmek", "Düzenlemek", "Tam site erişimi"],
        ),
        (
            Language::Spanish,
            ["Navegar", "Editar", "Acceso completo al sitio"],
        ),
        (
            Language::German,
            ["Surfen", "Bearbeiten", "Voller Website-Zugriff"],
        ),
        (
            Language::French,
            ["Naviguer", "Modifier", "Accès complet au site"],
        ),
        (
            Language::SimplifiedChinese,
            ["浏览", "编辑", "完全访问网站"],
        ),
    ] {
        let marks = language.quotes();
        for (access, name) in ["browse", "edit", "full"].into_iter().zip(names) {
            let of_access = json!({"access": access});
            let below = say("named_access_covers", of_access.clone(), language);
            assert!(below.starts_with(name), "{below}");
            for code in ["access_on_listed_sites", "access_on_public_sites"] {
                let label = say(code, of_access.clone(), language).to_lowercase();
                assert!(label.contains(&name.to_lowercase()), "{label}");
            }
            for (code, values) in [
                ("all_public_websites_permission", of_access.clone()),
                (
                    "website_permission",
                    json!({"access": access, "reach": "exact", "site": "orchard.example"}),
                ),
            ] {
                let label = say(code, values, language);
                assert!(label.ends_with(name), "{label}");
            }
            for browser in ["own", "yours"] {
                for (public, public_name) in [("browse", names[0]), ("edit", names[1])] {
                    let values = json!({"access": access, "browser": browser, "public": public});
                    let mut codes = vec!["ask_for_website_access"];
                    if access != "browse" {
                        codes.push("ask_for_more_website_access");
                    }
                    for code in codes {
                        let question = say(code, values.clone(), language);
                        let quoted: Vec<_> = question
                            .split(marks.open)
                            .skip(1)
                            .map(|rest| rest.split(marks.close).next().unwrap())
                            .map(|name| name.trim_matches('\u{202f}'))
                            .collect();
                        assert_eq!(quoted, [name, public_name], "{question}");
                    }
                }
            }
        }
    }
}
