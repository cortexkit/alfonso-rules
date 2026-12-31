//! Every recorded card, and what the page says about it, as text in `tests/pages/`. Whoever changes a sentence reads the difference there.
//!
//! `BLESS_APPROVAL_PAGES=1 cargo test -p approval-words` writes the pages anew.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

use super::text;
use approval_words::{CheckTitle, Headline, check, glance, page, settings_card};
use phone_approval::{
    Action, Age, Answered, Approval, Came, Checked, Event, Names, Now, Opening, Reading, Signer,
    Signing, SigningHere, State, Tap, TextEnd, TextId, VaultName, changed_settings,
};
use phone_signed::{OwnFonso, Pairing, PublicKey, Session};
use serde_json::{Value, json};

use super::{APP, no_naked_quotes, snapshot};

mod key_standing;
mod localized;

#[test]
fn a_secret_request_never_names_its_asker_from_an_unsigned_label() {
    let mut mismatches = Vec::new();
    let mut identities = Vec::new();
    for (file, vault, names_fonso) in [
        ("secret-use-approval-v2/single-phone-get.json", HERE, true),
        (
            "secret-use-fleet-statements-v1/local-v2-ssh-get.json",
            HERE,
            true,
        ),
        (
            "local-secret-cards-served-v1.3/sudo-vault-get-pending.json",
            HOME,
            true,
        ),
        (
            "local-secret-cards-served-v1.3/sudo-vault-worker-get-pending.json",
            HOME,
            false,
        ),
        (
            "local-secret-cards-served-v1.3/ssh-vault-get-pending.json",
            HOME,
            false,
        ),
    ] {
        let sample = read(&manifest().join("../phone-signed/fixtures").join(file));
        let mut found = Vec::new();
        cards(&sample, file, &mut found);
        assert_eq!(found.len(), 1);
        let mut card = found[0].1.clone();
        card["subject"]["label"] = json!("Unverified Cedar");
        let mut phone = Replay::at_vault(&card, Some(vault));
        let shown = phone.page();
        let yes = shown.signed.as_ref().unwrap().yes.as_ref().expect(file);
        let actions = phone.event(Event::Allow(phone_approval::Allow {
            version: shown.version,
            length: yes.choice.id.clone(),
            things: yes.things.clone(),
        }));
        let [Action::Sign(prompt)] = actions.as_slice() else {
            panic!("expected a prompt for {file}: {actions:?}")
        };
        let raw = serde_json::value::to_raw_value(&card).unwrap().into();
        let listing = phone_approval::glance(&raw, &names(Some(vault)));
        for language in sentences::Language::ALL {
            let app = approval_words::App { language, ..APP };
            let row = glance(&listing, &app);
            let page = super::page(&shown, &app);
            let prompt = approval_words::sign(&prompt.words, &app).expect(file);
            for (place, words) in [
                ("list", format!("{row:?}")),
                ("page", format!("{page:?}")),
                ("prompt", format!("{prompt:?}")),
            ] {
                if words.contains("Unverified Cedar") {
                    mismatches.push((file, place, language));
                }
            }
        }
        if names_fonso {
            let Some(phone_approval::Who::Fonso(unknown)) = &shown.who else {
                panic!("lost the signed requester on {file}")
            };
            identities.push((file, unknown.clone()));
            let mut known = names(Some(vault));
            known.computers.own_fonsos.push(OwnFonso {
                agent_id: "agent-A".into(),
                name: "Juniper".into(),
            });
            let named = Replay::with_names(&card, known).page();
            assert!(
                text(&super::page(&named, &APP).head.title).contains("Juniper"),
                "{file}"
            );
        }
    }
    assert!(mismatches.is_empty(), "unsigned label on {mismatches:?}");
    assert_eq!(identities.len(), 3);
    for (file, unknown) in identities {
        assert_eq!(unknown.id, "agent-A", "{file}");
        assert!(unknown.needs_id && unknown.name.is_none(), "{file}");
    }
}

#[test]
fn the_program_prompt_names_the_same_run_and_refuses_an_incomplete_warning() {
    let routes =
        read(&manifest().join("../phone-signed/fixtures/secret-program-input-v1/routes.json"));
    let mut raw = routes["paired-phone"]["get"]["reply"]["result"].clone();
    raw["title"] = json!("An unrelated title");
    let mut phone = Replay::at_vault(&raw, Some(HERE));
    let shown = phone.page();
    let signed = shown.signed.as_ref().unwrap();
    let yes = signed.yes.as_ref().expect("one usable request");
    assert_eq!(yes.choice.lasts, Some(phone_signed::Lasts::Once));
    assert_eq!(yes.things.len(), 1);
    let actions = phone.event(Event::Allow(phone_approval::Allow {
        version: shown.version,
        length: yes.choice.id.clone(),
        things: yes.things.clone(),
    }));
    let [Action::Sign(prompt)] = actions.as_slice() else {
        panic!("expected one identity check: {actions:?}")
    };
    for language in sentences::Language::ALL {
        let app = approval_words::App { language, ..APP };
        let words = super::page(&shown, &app).signed.unwrap();
        assert!(words.yes.is_some());
        assert_eq!(words.covers.len(), 1);
        assert!(text(words.reach.as_ref().unwrap()).contains("studio"));
        assert!(text(words.question.line.as_ref().unwrap()).contains("restic-repo"));
        let check = approval_words::sign(&prompt.words, &app).unwrap();
        assert_eq!(check.title, CheckTitle::App(words.question.title));
        let line = text(&check.line);
        assert!(line.contains("studio") && !line.contains("Cedar"), "{line}");
        let mut wrong = prompt.words.clone();
        wrong.choice.lasts = Some(phone_signed::Lasts::Day);
        assert!(approval_words::sign(&wrong, &app).is_none());
        wrong.choice.lasts = Some(phone_signed::Lasts::Once);
        wrong.choice.reach = phone_signed::Reach::OnlyVault { vault: HOME.into() };
        assert!(approval_words::sign(&wrong, &app).is_none());
        let mut incomplete = shown.clone();
        incomplete.place = phone_approval::Place::On("studio".repeat(100));
        let hidden = super::page(&incomplete, &app).signed.unwrap();
        assert!(hidden.yes.is_none());
        assert!(hidden.requests[0].program.is_none());
        let mut invalid = prompt.words.clone();
        invalid.place = incomplete.place;
        assert!(approval_words::sign(&invalid, &app).is_none());
    }
}

const START: i64 = 1_800_000_000_000;
const STEADY: i64 = 5_000_000;
const COMPUTER: &str = "computer-studio";
const OWN: &str = "11111111111111111111111111111111";
const HERE: &str = "fed-computer:11111111111111111111111111111111";
const HOME: &str = "fed-computer:22222222222222222222222222222222";

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn fixture(path: &str) -> Value {
    read(&manifest().join("../phone-approval/fixtures").join(path))
}

fn read(path: &Path) -> Value {
    let bytes = fs::read(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn directories(path: &Path) -> Vec<PathBuf> {
    let mut list: Vec<_> = fs::read_dir(path)
        .unwrap()
        .map(|one| one.unwrap().path())
        .collect();
    list.sort();
    list
}

fn cards<'a>(one: &'a Value, path: &str, found: &mut Vec<(String, &'a Value)>) {
    match one {
        Value::Object(object)
            if object.contains_key("elicitationId") && object.contains_key("state") =>
        {
            found.push((path.to_owned(), one));
        }
        Value::Object(object) => {
            for (name, value) in object {
                cards(value, &format!("{path}/{name}"), found);
            }
        }
        Value::Array(values) => {
            for (index, value) in values.iter().enumerate() {
                cards(value, &format!("{path}/{index}"), found);
            }
        }
        _ => (),
    }
}

fn names(vault: Option<&str>) -> Names {
    Names {
        computer: "studio".into(),
        vaults: vault
            .map(|id| VaultName {
                id: id.into(),
                name: "studio".into(),
            })
            .into_iter()
            .collect(),
        computers: phone_signed::Place {
            own_fonsos: [
                ("agent-lark", "Lark"),
                ("ag_vector_sample", "Wren"),
                ("example-agent", "Juniper"),
            ]
            .map(|(id, name)| OwnFonso {
                agent_id: id.into(),
                name: name.into(),
            })
            .into(),
            this_vault: vault.map(str::to_owned),
            ..phone_signed::Place::default()
        },
    }
}

struct Replay {
    core: Approval,
    now: Now,
    opening: Option<TextId>,
}

impl Replay {
    fn new(card: &Value) -> Self {
        Self::at_vault(card, None)
    }

    fn at_vault(card: &Value, vault: Option<&str>) -> Self {
        Self::with_names(card, names(vault))
    }

    fn with_names(card: &Value, names: Names) -> Self {
        let now = Now {
            steady: STEADY,
            real: card["createdAtMs"].as_i64().unwrap_or(START),
        };
        let mut phone = Self {
            core: Approval::new(now),
            now,
            opening: None,
        };
        let age = phone.age();
        let actions = phone.event(Event::Open(Opening {
            computer: COMPUTER.into(),
            id: card["elicitationId"].as_str().expect("card id").into(),
            card: Some(Came {
                computer: COMPUTER.into(),
                card: serde_json::value::to_raw_value(card).unwrap().into(),
                age,
            }),
            names,
            own_device: Some(OWN.into()),
        }));
        if let Some(number) = actions.into_iter().find_map(|action| {
            if let Action::Read(number, _) = action {
                Some(number)
            } else {
                None
            }
        }) {
            phone.event(Event::Read(
                number,
                Reading::Answered(json!({"result": card}).to_string().into_bytes(), age),
            ));
        }
        if let Some(about) = phone.core.signs_for() {
            // The public P-256 generator is only a placeholder here: these pages use key availability, not a signature.
            let point = concat!(
                "04",
                "6b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296",
                "4fe342e2fe1a7f9b8ee7eb4a7c0f9e162bce33576b315ececbb6406837bf51f5"
            );
            let bytes: Vec<_> = (0..point.len())
                .step_by(2)
                .map(|at| u8::from_str_radix(&point[at..at + 2], 16).unwrap())
                .collect();
            let pairing = Pairing::new(OWN).unwrap();
            let session = Session::new(&"01".repeat(32), pairing.clone(), "pairing:1").unwrap();
            phone.event(Event::Signing(Signing {
                about,
                here: SigningHere::Ready(Box::new(Signer {
                    key: PublicKey::new(&bytes).unwrap(),
                    pairing: Some(pairing),
                    session: Some(session),
                })),
                clock: Some(now.real - now.steady),
                second: Default::default(),
            }));
        }
        phone.wait();
        phone
    }

    fn age(&self) -> Age {
        Age {
            asked: self.now.steady,
            clock_ahead: None,
        }
    }

    fn event(&mut self, event: Event) -> Vec<Action> {
        let actions = self.core.handle(event, self.now);
        if let Some(id) = actions.iter().find_map(|one| {
            if let Action::OpenText(id, _) = one {
                Some(*id)
            } else {
                None
            }
        }) {
            self.opening = Some(id);
        }
        actions
    }

    fn wait(&mut self) {
        self.now.steady += 1_000;
        self.now.real += 1_000;
        self.event(Event::Tick);
    }

    fn page(&self) -> phone_approval::Page {
        self.core.page().expect("an open page")
    }

    fn snapshot(&self) -> String {
        let reading = self.core.reading().expect("an open page");
        snapshot::write(reading.page(), &page(&reading, &APP))
    }

    fn reads_text(&mut self, reply: &Value) -> String {
        let id = self.opening.take().expect("the page asked for its text");
        let actions = self.event(Event::TextCame(
            id,
            TextEnd::Answered(reply.to_string().into_bytes()),
        ));
        assert!(
            actions
                .iter()
                .any(|action| matches!(action, Action::ShowText(_)))
        );
        let unread = self.snapshot();
        self.event(Event::TextWasRead(id));
        self.wait();
        format!(
            "--- open text ---\n{unread}--- read text ---\n{}",
            self.snapshot()
        )
    }

    fn sends(&mut self, option: &str) -> (phone_approval::AnswerId, String) {
        let tap = |phone: &Self| {
            let page = phone.page();
            Event::Tap(Tap {
                version: page.version,
                choices: page.choices,
                option: option.into(),
            })
        };
        let mut actions = self.event(tap(self));
        let mut prompts = String::new();
        if self.page().options.iter().any(|offer| offer.is_armed) {
            prompts.push_str("--- armed ---\n");
            prompts.push_str(&self.snapshot());
            self.wait();
            actions = self.event(tap(self));
        }
        if let Some(Action::Check(prompt)) = actions
            .iter()
            .find(|action| matches!(action, Action::Check(_)))
        {
            let said = check(prompt, self.core.reading().as_ref(), &APP);
            let title = match said.title {
                CheckTitle::App(sentence) => text(&sentence),
                CheckTitle::Card(card) => card.text,
            };
            no_naked_quotes(&said.line);
            prompts.push_str(&format!("--- check ---\n{title}\n{}\n", text(&said.line)));
            actions = self.event(Event::Checked(
                prompt.number,
                Checked::Verified,
                self.now.steady,
            ));
        }
        let answer = actions
            .into_iter()
            .find_map(|action| {
                if let Action::Answer { number, .. } = action {
                    Some(number)
                } else {
                    None
                }
            })
            .unwrap_or_else(|| panic!("{option} didn't go out: {:?}", self.page()));
        (answer, prompts)
    }
}

type Snapshots = BTreeMap<String, Vec<(String, String)>>;

fn add(pages: &mut Snapshots, set: &str, id: &str, label: &str, content: String) {
    let safe = |name: &str| {
        name.chars()
            .map(|ch| {
                if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.') {
                    ch
                } else {
                    '_'
                }
            })
            .collect::<String>()
    };
    let key = format!("{}--{}.txt", safe(set), safe(id));
    let variants = pages.entry(key).or_default();
    if variants.iter().all(|(_, before)| before != &content) {
        variants.push((label.to_owned(), content));
    }
}

/// Every card as a line in a list, all in one file.
fn add_to_list(pages: &mut Snapshots, set: &str, at: &str, card: &Value, vault: Option<&str>) {
    let raw = serde_json::value::to_raw_value(card).unwrap().into();
    let row = glance(&phone_approval::glance(&raw, &names(vault)), &APP);
    let mut shown = format!("Above: {}\n", text(&row.above));
    match &row.line {
        Headline::App(sentence) => {
            no_naked_quotes(sentence);
            shown.push_str(&format!("Line: {}\n", text(sentence)));
        }
        Headline::Card(own) => shown.push_str(&format!("Card's line: {}\n", own.text)),
    }
    shown.push_str(&format!("Place: {}\n", text(&row.place)));
    if let Some(asked_on) = &row.asked_on {
        shown.push_str(&format!("Asked on: {}\n", text(asked_on)));
    }
    let rows = pages.entry("lines-in-a-list.txt".to_owned()).or_default();
    // Most sets have the same card again and again, before and after an answer.
    let is_known = rows
        .iter()
        .any(|(label, before)| label.starts_with(&format!("{set}/")) && *before == shown);
    if !is_known {
        rows.push((format!("{set}/{at}"), shown));
    }
}

/// "On" and "Off" can be said in every language. A value that a person or a module has written stays as it is, also when it looks like one of them.
#[test]
fn a_changed_setting_says_on_and_off_in_the_persons_language() {
    let file =
        manifest().join("../phone-approval/fixtures/config-plan-filed-v1/service-settings.json");
    let sample = read(&file);
    let mut found = Vec::new();
    cards(&sample, "", &mut found);
    let (_, card) = found.first().expect("a recorded card");
    let said = |from: &str, to: &str| {
        let written = card
            .to_string()
            .replace(r#""from":"Off""#, &format!(r#""from":"{from}""#))
            .replace(r#""to":"On""#, &format!(r#""to":"{to}""#));
        let raw = serde_json::value::RawValue::from_string(written).unwrap();
        let read = changed_settings(&raw, &names(None).computers).expect("changed settings");
        let own = settings_card(&read, Some("studio"), sentences::Language::Turkish);
        let labels = own.settings.before_and_after.clone().unwrap();
        assert_eq!(
            (text(&labels.0), text(&labels.1)),
            ("Önce".into(), "Sonra".into())
        );
        let one = own.settings.changes.into_iter().next().unwrap();
        (one.from.map(|one| text(&one)), one.to.map(|one| text(&one)))
    };
    assert_eq!(
        said("Off", "On"),
        (Some("Kapalı".into()), Some("Açık".into()))
    );
    assert_eq!(
        said("not set", "no entries"),
        (Some("ayarlanmamış".into()), Some("öğe yok".into()))
    );
    assert_eq!(said("off", "On the hour"), (None, None));
}

/// An app with a page of its own for such a card says the same as the page of an approval: the title, the line below it, every change, and what
/// happens to the file after a no.
#[test]
fn a_settings_card_has_the_same_words_without_the_page_of_an_approval() {
    let root = manifest().join("../phone-approval/fixtures");
    let place = names(None).computers;
    let mut nos = BTreeSet::new();
    let mut filed = BTreeMap::new();
    for folder in directories(&root) {
        let set = folder.file_name().unwrap().to_string_lossy().into_owned();
        if !set.starts_with("config-plan") {
            continue;
        }
        for file in directories(&folder) {
            if file.extension().is_none_or(|kind| kind != "json") {
                continue;
            }
            let sample = read(&file);
            let mut found = Vec::new();
            cards(&sample, "", &mut found);
            // Newer services say what a no does to the file. Then the button can say it, too.
            let mut coded = Vec::new();
            for (at, card) in &found {
                let mut card = (*card).clone();
                if card.get("declineDoes").is_none() && card.get("answerNote").is_none() {
                    card["declineDoes"] = serde_json::json!("restores_the_file");
                    coded.push((format!("{at}, coded"), card));
                }
            }
            found.extend(coded.iter().map(|(at, card)| (at.clone(), card)));
            for (at, card) in found {
                let raw = serde_json::value::to_raw_value(card).unwrap();
                let Some(read) = changed_settings(&raw, &place) else {
                    continue;
                };
                let replay = Replay::new(card);
                let reading = replay.core.reading().expect("an open page");
                let shown = page(&reading, &APP);
                let offers = &reading.page().options;
                let Some(no) = offers.iter().position(|offer| !offer.allows) else {
                    continue;
                };
                let own = settings_card(&read, Some("studio"), APP.language);
                let signed = shown.signed.expect("a settings card is signed");
                if set == "config-plan-filed-v1" && !at.ends_with(", coded") {
                    let expected = match file.file_name().unwrap().to_str().unwrap() {
                        "service-settings-with-decline-does.json"
                        | "own-file-with-decline-does.json" => "Undo the change",
                        "own-file.json" | "service-settings.json" | "program-before-write.json" => {
                            "Don’t use the new settings"
                        }
                        "project-file.json" | "project-file-with-decline-does.json" => {
                            "Keep the approved ones"
                        }
                        other => panic!("missing expectation for {other}"),
                    };
                    assert_eq!(text(&own.no), expected, "{file:?} {at}");
                    let counts = filed.entry(file.clone()).or_insert([0, 0]);
                    if at.starts_with("/operator_reads/") {
                        counts[0] += 1;
                    } else {
                        assert!(at.starts_with("/app_without_config_plan_files/"), "{at}");
                        counts[1] += 1;
                    }
                }
                let at = format!("{}{at}", file.display());
                assert_eq!(own.question, signed.question, "{at}");
                assert_eq!(Some(own.settings), signed.settings, "{at}");
                assert_eq!(Some(&own.no), shown.options[no].title.as_ref(), "{at}");
                nos.insert(text(&own.no));
            }
        }
    }
    assert_eq!(filed.len(), 7);
    for (file, counts) in filed {
        assert_eq!(
            counts,
            [9, 1],
            "{file:?}: nine operator reads and one older reader"
        );
    }
    let nos: Vec<_> = nos.iter().map(String::as_str).collect();
    assert_eq!(
        nos,
        [
            "Don’t use the new settings",
            "Keep the approved ones",
            "Undo the change",
            "Undo the changes"
        ]
    );
}

#[test]
fn recorded_cards_and_answers_match_their_pages() {
    let root = manifest().join("../phone-approval/fixtures");
    let mut snapshots = BTreeMap::new();
    let mut seen = 0;
    for folder in directories(&root).into_iter().filter(|one| one.is_dir()) {
        let set = folder.file_name().unwrap().to_str().unwrap();
        if set.ends_with("-invented") {
            // Invented fixtures have their own page tests rather than standing in for recordings.
            continue;
        }
        // The paired app already knows which vault served these records.
        let vault = matches!(
            set,
            "desktop-paired-vault-cards-v1"
                | "desktop-vault-cards-v1"
                | "local-secret-cards-served-v1.4"
        )
        .then_some(HOME);
        for file in directories(&folder)
            .into_iter()
            .filter(|file| file.extension().is_some_and(|ext| ext == "json"))
        {
            let sample = read(&file);
            let filename = file.file_name().unwrap().to_str().unwrap();
            let mut found = Vec::new();
            cards(&sample, filename, &mut found);
            for (at, card) in found {
                seen += 1;
                let phone = Replay::at_vault(card, vault);
                add_to_list(&mut snapshots, set, &at, card, vault);
                add(
                    &mut snapshots,
                    set,
                    card["elicitationId"].as_str().unwrap(),
                    &at,
                    phone.snapshot(),
                );
            }
            if set == "plugin-cards" {
                filed_plugin(&mut snapshots, filename, &sample);
            }
            if set == "config-field-texts" {
                filed_settings(&mut snapshots, filename, &sample);
            }
            if set == "basal-flow-install-cards-v1.10" {
                let mut card =
                    fixture("consent-phone-v1/flow-install-get-pending.json")["result"].clone();
                card["flowInstall"]["author"] = sample["params"]["flow_install"]["author"].clone();
                add(
                    &mut snapshots,
                    set,
                    card["elicitationId"].as_str().unwrap(),
                    filename,
                    Replay::new(&card).snapshot(),
                );
            }
        }
    }
    assert!(seen > 80, "only {seen} received cards");
    replay_answers(&mut snapshots);
    replay_text_answers(&mut snapshots);
    replay_signed_cards(&mut snapshots);
    let rewrite = std::env::var_os("BLESS_APPROVAL_PAGES");
    // A build worker can write the new pages beside a read-only copy of the old ones.
    let here = rewrite
        .as_deref()
        .filter(|value| *value != "1")
        .map_or_else(|| manifest().join("tests/pages"), PathBuf::from);
    if rewrite.is_some() {
        fs::create_dir_all(&here).unwrap();
    }
    let mut expected = BTreeSet::new();
    for (name, variants) in snapshots {
        expected.insert(name.clone());
        let text = variants
            .into_iter()
            .map(|(label, shown)| format!("=== {label} ===\n{shown}"))
            .collect::<Vec<_>>()
            .join("\n");
        let file = here.join(&name);
        if rewrite.is_some() {
            fs::write(&file, &text).unwrap();
        }
        assert_eq!(
            fs::read_to_string(&file).unwrap_or_else(|error| panic!("{}: {error}", file.display())),
            text,
            "{name}"
        );
    }
    let actual = directories(&here)
        .into_iter()
        .filter(|file| file.extension().is_some_and(|ext| ext == "txt"))
        .map(|file| file.file_name().unwrap().to_str().unwrap().to_owned())
        .collect();
    assert_eq!(expected, actual, "stale or missing recorded pages");
}

/// What Approvals serves to a phone for a filed card, and the label and the text of its temporary preview.
fn served<'a>(filed: &'a Value, module: [&str; 2]) -> (Value, Option<(&'a str, &'a str)>) {
    let mut card = json!({
        "elicitationId": "el_1", "state": "pending", "createdAtMs": START,
        "expiresAtMs": START + filed["expires_in_ms"].as_i64().unwrap(),
        "requesterLabel": format!("reserved:{}", module[0]), "requesterName": module[1],
        "materialDamage": filed["material_damage"], "onExpiry": filed["on_expiry"],
        "lateExecution": filed["late_execution"], "dedupKey": filed["dedup_key"], "argsDigest": filed["args_digest"],
    });
    for name in [
        "default", "facts", "kind", "options", "prompt", "target", "title", "urgency", "preview",
        "words",
    ] {
        if let Some(value) = filed.get(name) {
            card[name] = value.clone();
        }
    }
    let preview = filed.get("transient_preview").map(|preview| {
        let (label, text) = (
            preview["label"].as_str().unwrap(),
            preview["text"].as_str().unwrap(),
        );
        card["transientPreview"] = json!({"label": label, "bytes": text.len()});
        if preview["complete"] == true {
            card["transientPreview"]["complete"] = json!(true);
        }
        (label, text)
    });
    (card, preview)
}

fn filed_plugin(pages: &mut Snapshots, filename: &str, filed: &Value) {
    let (card, preview) = served(filed, ["plexus", "Service Connections"]);
    let mut phone = Replay::new(&card);
    let mut words = phone.snapshot();
    if let Some((label, text)) = preview {
        words.push_str(&phone.reads_text(
            &json!({"result": {"label": label, "text": text, "challenge": "test-challenge"}}),
        ));
    }
    add(pages, "plugin-cards", "el_1", filename, words);
}

/// A setting can apply at once and still wait, because its module holds it back for a restart that the same change causes. The
/// page never says "right away" above and names the restart below.
#[test]
fn a_setting_that_its_module_holds_back_counts_later() {
    let sample = read(&manifest().join("../phone-signed/fixtures/config-consent-v3/filings.json"));
    let mut plan = sample["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["name"] == "plain-change")
        .unwrap()["params"]["config_plan"]
        .clone();
    let mut says = || {
        let card = json!({
            "elicitationId": "el_1", "kind": "config_plan", "state": "pending",
            "createdAtMs": START, "expiresAtMs": START + 600_000, "configPlan": plan,
            "options": [{"id": "approve", "label": "Approve", "effect": "choose"}, {"id": "decline", "label": "Decline", "effect": "decline"}],
        });
        plan["apply"]["modules"][0]["deferred_live_fields"] = json!([]);
        let replay = Replay::new(&card);
        let words = page(&replay.core.reading().unwrap(), &APP);
        let settings = words.signed.unwrap().settings.unwrap();
        crate::text(settings.changes[0].applies.as_ref().unwrap())
    };
    assert_eq!(says(), "Applies when Unnamed service restarts");
    assert_eq!(
        says(),
        "Applies right away",
        "the module holds nothing back"
    );
}

fn filed_settings(pages: &mut Snapshots, filename: &str, filed: &Value) {
    let fields = filed["plan"]["changeset"]["fields"].as_array().unwrap();
    let changes: Vec<_> = fields.iter().map(|field| {
        let mut change = json!({
            "module_id": field["module_id"], "path": field["path"],
            "old": field["old"]["value"], "new": field["new"]["value"],
            "old_source": field["old_source"], "new_source": field["new_source"], "apply": field["apply"],
        });
        if field["project_id"].is_string() { change["project_id"] = field["project_id"].clone(); }
        change
    }).collect();
    // The sample is a filing, not a served card. Carry its exact rows inside the same kind of frame the service would add.
    let card = json!({
        "elicitationId": "el_1", "kind": "config_plan", "state": "pending",
        "createdAtMs": START, "expiresAtMs": START + 600_000,
        "configPlan": {"plan_digest": "sha256:ab", "base_revision": "42",
            "apply": {"operation": "change", "rollback_to": null, "modules": [], "review": null}, "changes": changes},
        "fieldTexts": filed["field_texts"], "fieldDirections": filed["field_directions"],
        "options": [{"id": "approve", "label": "Approve", "effect": "choose"}, {"id": "decline", "label": "Decline", "effect": "decline"}],
    });
    let phone = Replay::new(&card);
    assert_eq!(phone.page().signed.unwrap().changes.len(), fields.len());
    add(
        pages,
        "config-field-texts",
        "el_1",
        filename,
        phone.snapshot(),
    );
}

fn replay_answers(pages: &mut Snapshots) {
    let sandbox = fixture("sandbox-escape-v1/cases.json");
    let danger = fixture("danger-option-group-v1/answer-danger-declared.json");
    let media = "consent-requester-astrocyte-media-v1.3";
    // Use the returned AnswerId, so a reply can affect the page only if the real rules sent that answer.
    for (set, label, card, params, reply) in [
        (
            "answer-any-device-v1",
            "phone answer",
            fixture("answer-any-device-v1/phone-get-reply.json")["result"].clone(),
            fixture("answer-any-device-v1/phone-answer-request.json")["params"].clone(),
            fixture("answer-any-device-v1/phone-answer-reply.json"),
        ),
        (
            "sandbox-escape-v1",
            "run-once",
            sandbox["phone-get"]["reply"]["result"].clone(),
            sandbox["run-once"]["params"].clone(),
            sandbox["run-once"]["reply"].clone(),
        ),
        (
            "danger-option-group-v1",
            "declared danger answer",
            fixture("danger-option-group-v1/get-declared.json")["reply"].clone(),
            danger["request"].clone(),
            json!({"result": danger["reply"]}),
        ),
        (
            media,
            "allowance exhausted answer",
            fixture(&format!("{media}/allowance-exhausted-phone-get-reply.json"))["result"].clone(),
            fixture(&format!(
                "{media}/allowance-exhausted-phone-answer-request.json"
            ))["params"]
                .clone(),
            fixture(&format!(
                "{media}/allowance-exhausted-phone-answer-reply.json"
            )),
        ),
        (
            media,
            "rule ask answer",
            fixture(&format!("{media}/rule-ask-phone-get-reply.json"))["result"].clone(),
            fixture(&format!("{media}/rule-ask-phone-answer-request.json"))["params"].clone(),
            fixture(&format!("{media}/rule-ask-phone-answer-reply.json")),
        ),
    ] {
        let mut phone = Replay::new(&card);
        let option = params["choiceId"].as_str().unwrap();
        let (answer, prompts) = phone.sends(option);
        let age = phone.age();
        phone.event(Event::Answered(
            answer,
            Answered::Answered(reply.to_string().into_bytes(), age),
        ));
        assert!(matches!(phone.page().state, State::Settled(_)), "{label}");
        add(
            pages,
            set,
            card["elicitationId"].as_str().unwrap(),
            label,
            format!("{prompts}--- after answer ---\n{}", phone.snapshot()),
        );
    }

    for (quick_set, tool_set, other_set) in [
        (
            "session-cards-v1",
            "tool-permission-v1.1",
            Some("consent-phone-v1"),
        ),
        (
            "session-cards-v1-0.98.0",
            "tool-permission-v1.1-0.98.0",
            None,
        ),
    ] {
        replay_quick_refusals(pages, quick_set, tool_set, other_set);
    }

    let card = &sandbox["phone-get"]["reply"]["result"];
    for label in [
        "answer-at-expiry",
        "desktop-answer-refused",
        "head-answer-refused",
        "unverified-run-once-refused",
    ] {
        let mut phone = Replay::new(card);
        let (answer, prompts) = phone.sends("run_once");
        let code = sandbox[label]["reply"]["error"]["code"]
            .as_str()
            .unwrap()
            .to_owned();
        phone.event(Event::Answered(
            answer,
            Answered::Refused {
                code,
                message: String::new(),
            },
        ));
        assert!(
            !matches!(phone.page().state, State::Sending { .. }),
            "{label}"
        );
        add(
            pages,
            "sandbox-escape-v1",
            card["elicitationId"].as_str().unwrap(),
            label,
            format!("{prompts}--- after refusal ---\n{}", phone.snapshot()),
        );
    }

    let picks = fixture("consent-card-picks-v2/cases.json");
    for (label, case) in picks["answer_refusals"].as_object().unwrap() {
        let reply = &case["reply"]["body"];
        let card = &reply["result"]["elicitation"];
        let mut phone = Replay::new(card);
        let version = phone.page().version;
        phone.event(Event::Pick {
            version,
            section: "calendars".into(),
            thing: "greenhouse".into(),
            on: true,
        });
        let (answer, prompts) = phone.sends("approve");
        let age = phone.age();
        phone.event(Event::Answered(
            answer,
            Answered::Answered(reply.to_string().into_bytes(), age),
        ));
        assert!(phone.page().line.is_some(), "{label}");
        add(
            pages,
            "consent-card-picks-v2",
            card["elicitationId"].as_str().unwrap(),
            label,
            format!("{prompts}--- after refusal ---\n{}", phone.snapshot()),
        );
    }
    let card = &picks["phone_pending"]["reply"]["body"]["result"]["records"][0];
    let mut phone = Replay::new(card);
    for thing in ["orchard", "volunteers"] {
        let version = phone.page().version;
        phone.event(Event::Pick {
            version,
            section: "calendars".into(),
            thing: thing.into(),
            on: true,
        });
    }
    let (answer, prompts) = phone.sends("approve");
    let age = phone.age();
    let reply = &picks["phone_approved"]["reply"]["body"];
    phone.event(Event::Answered(
        answer,
        Answered::Answered(reply.to_string().into_bytes(), age),
    ));
    assert!(
        matches!(phone.page().state, State::Settled(_)),
        "picked approval"
    );
    add(
        pages,
        "consent-card-picks-v2",
        card["elicitationId"].as_str().unwrap(),
        "accepted selection",
        format!("{prompts}--- after answer ---\n{}", phone.snapshot()),
    );
}

fn replay_quick_refusals(
    pages: &mut Snapshots,
    quick_set: &str,
    tool_set: &str,
    other_set: Option<&str>,
) {
    let quick = fixture(&format!("{quick_set}/access-phone-get-reply.json"))["result"].clone();
    for (set, file) in [
        (quick_set, "access-answer-lasting-reply.json"),
        (tool_set, "phone-head-leg-reply.json"),
    ]
    .into_iter()
    .chain(other_set.map(|set| (set, "answer-not-found.json")))
    {
        let mut phone = Replay::new(&quick);
        let (answer, prompts) = phone.sends("allow_once");
        let reply = fixture(&format!("{set}/{file}"));
        let age = phone.age();
        phone.event(Event::Answered(
            answer,
            Answered::Answered(reply.to_string().into_bytes(), age),
        ));
        assert!(!matches!(phone.page().state, State::Sending { .. }));
        add(
            pages,
            set,
            quick["elicitationId"].as_str().unwrap(),
            file,
            format!("{prompts}--- after refusal ---\n{}", phone.snapshot()),
        );
    }
}

fn replay_text_answers(pages: &mut Snapshots) {
    let once = fixture("transient-preview-once-v1/phone.json");
    for (set, label, steps, option) in [
        (
            "transient-preview-v1",
            "phone",
            fixture("transient-preview-v1/phone.json"),
            "create_once",
        ),
        (
            "transient-preview-v1",
            "cut notice",
            fixture("transient-preview-v1/cut-notice.json"),
            "create_once",
        ),
        (
            "transient-preview-v1",
            "mail sized",
            fixture("transient-preview-v1/mail-sized.json"),
            "create_once",
        ),
        (
            "transient-preview-once-v1",
            "new reader",
            once["new_reader"].clone(),
            "send",
        ),
        (
            "transient-preview-once-v1",
            "old reader",
            once["old_reader"].clone(),
            "send",
        ),
    ] {
        let card = &steps["get"]["reply"]["result"];
        let mut phone = Replay::new(card);
        let reading = phone.reads_text(&steps["preview_open"]["reply"]);
        let (answer, prompts) = phone.sends(option);
        let age = phone.age();
        let reply = &steps["approve"]["reply"];
        phone.event(Event::Answered(
            answer,
            Answered::Answered(reply.to_string().into_bytes(), age),
        ));
        assert!(matches!(phone.page().state, State::Settled(_)), "{label}");
        add(
            pages,
            set,
            card["elicitationId"].as_str().unwrap(),
            label,
            format!(
                "{reading}{prompts}--- after answer ---\n{}",
                phone.snapshot()
            ),
        );
    }
}

fn replay_signed_cards(pages: &mut Snapshots) {
    // Signed approvals also have served samples in the crate that reads their facts.
    let root = manifest().join("../phone-signed/fixtures");
    for (set, file, vault) in [
        ("grant-card-alternatives-v1", "cases.json", HERE),
        ("grant-card-secrets-v1", "cases.json", HERE),
        ("flow-install-secrets-v1", "phone-get.json", HOME),
        ("secret-use-approval-v1", "single-phone-get.json", HOME),
        ("secret-use-approval-v1", "batch-phone-get.json", HOME),
        (
            "vault-access-cards-served-v1",
            "enroll-four-grants-get-reply.json",
            HERE,
        ),
        ("config-plan-v5", "desktop-key-removed-get-reply.json", HERE),
        ("secret-sign-in-v1", "permission-card.json", HERE),
        ("secret-sign-in-v1", "worker-card.json", HERE),
        ("secret-hour-v1", "worker-card.json", HERE),
        ("grant-hour-v1", "key-card.json", HERE),
        ("secret-use-approval-v2", "single-phone-get.json", HOME),
        ("flow-install-secrets-v2", "phone-get.json", HOME),
        (
            "local-secret-cards-served-v1.3",
            "ssh-vault-get-pending.json",
            HOME,
        ),
        (
            "local-secret-cards-served-v1.3",
            "sudo-vault-get-pending.json",
            HOME,
        ),
        (
            "local-secret-cards-served-v1.3",
            "sudo-vault-worker-get-pending.json",
            HOME,
        ),
    ] {
        let sample = read(&root.join(set).join(file));
        let mut found = Vec::new();
        cards(&sample, file, &mut found);
        assert!(!found.is_empty(), "no served cards in {set}/{file}");
        for (at, card) in found {
            let phone = Replay::at_vault(card, Some(vault));
            add_to_list(pages, set, &at, card, Some(vault));
            assert!(
                phone.page().signed.is_some(),
                "not a signed card in {set}/{at}"
            );
            add(
                pages,
                set,
                card["elicitationId"].as_str().unwrap(),
                &at,
                phone.snapshot(),
            );
        }
    }
}
