//! What a changed setting is called on a card, in the person's language. The computer sends title and values in English, and only what the module
//! publishes in exactly these words is translated.

use phone_approval::changed_settings;
use phone_signed::Place;
use sentences::{Language, text};
use serde_json::{Value, json};

fn sample() -> Value {
    serde_json::from_str(include_str!(
        "../../../phone-approval/fixtures/config-field-texts/consent-request-field-texts.json"
    ))
    .unwrap()
}

/// The sample is only what a computer hands in: a plan of changed settings and the words for them. This makes the card out of it that an app gets.
fn card(plan: &[Value], texts: &[Value]) -> Value {
    let changes: Vec<Value> = (plan.iter())
        .map(|field| {
            let mut change = json!({
                "module_id": field["module_id"], "path": field["path"],
                "old": field["old"]["value"], "new": field["new"]["value"],
                "old_source": field["old_source"], "new_source": field["new_source"], "apply": field["apply"],
            });
            if field["project_id"].is_string() {
                change["project_id"] = field["project_id"].clone();
            }
            change
        })
        .collect();
    json!({
        "elicitationId": "el_1", "kind": "config_plan", "state": "pending", "createdAtMs": 1, "expiresAtMs": 2,
        "configPlan": {"plan_digest": "sha256:ab", "base_revision": "42",
            "apply": {"operation": "change", "rollback_to": null, "modules": [], "review": null}, "changes": changes},
        "fieldTexts": texts,
        "options": [{"id": "approve", "label": "Approve", "effect": "choose"}, {"id": "decline", "label": "Decline", "effect": "decline"}],
    })
}

type Said = [Option<String>; 3];

/// Title, before and after of each change, in the order of the card.
fn said(card: &Value, language: Language) -> Vec<Said> {
    let raw = serde_json::value::to_raw_value(card).unwrap();
    let changed = changed_settings(&raw, &Place::default()).expect("changed settings");
    assert!(changed.rows.iter().all(|row| row.words.is_some()));
    let words = approval_words::settings_card(&changed, Some("studio"), language);
    let changes = words.settings.changes.into_iter();
    changes
        .map(|one| [one.title, one.from, one.to].map(|one| one.map(|one| text(&one))))
        .collect()
}

/// One change of a setting that CortexKit really has, with the words that a computer sends for it.
fn change(module: &str, path: &str, title: &str, from: &str, to: &str, language: Language) -> Said {
    let sample = sample();
    let mut field = sample["plan"]["changeset"]["fields"][0].clone();
    field["module_id"] = json!(module);
    field["path"] = json!(path);
    let texts = json!({
        "module_id": module, "path": path, "module_name": "Example Tools", "title": title, "from": from, "to": to,
    });
    said(&card(&[field], &[texts]), language).remove(0)
}

fn turkish(module: &str, path: &str, title: &str, from: &str, to: &str) -> Said {
    change(module, path, title, from, to, Language::Turkish)
}

fn all(words: [&str; 3]) -> Said {
    words.map(|one| (!one.is_empty()).then(|| one.to_owned()))
}

/// The recorded module is made up and publishes nothing. So its titles and choices stay as they came, and only the words of every setting are said.
#[test]
fn a_module_that_nobody_knows_keeps_its_own_words() {
    let sample = sample();
    let fields = sample["plan"]["changeset"]["fields"].as_array().unwrap();
    let texts = sample["field_texts"].as_array().unwrap();
    let said = said(&card(fields, texts), Language::Turkish);
    assert_eq!(said.len(), 19);
    let common = |value: &Value| {
        let known = match value.as_str().unwrap() {
            "On" => "Açık",
            "Off" => "Kapalı",
            "not set" => "ayarlanmamış",
            "no entries" => "öğe yok",
            _ => return None,
        };
        Some(known.to_owned())
    };
    for (one, sent) in said.iter().zip(texts) {
        let expected = [None, common(&sent["from"]), common(&sent["to"])];
        assert_eq!(*one, expected, "{sent}");
    }
}

/// The recorded forms of a title and of the values, each at a setting that CortexKit has.
#[test]
fn a_known_setting_is_said_in_turkish() {
    let restart = "Bölümü durdurmadan veya yeniden başlatmadan önce sor";
    let title = "Ask before restarting or stopping modules";
    for module in ["daemon", "subc"] {
        assert_eq!(
            turkish(module, "/confirm_module_control", title, "Off", "On"),
            all([restart, "Kapalı", "Açık"])
        );
    }
    assert_eq!(
        turkish(
            "basal",
            "/flow_install/self",
            "Own automations",
            "Ask me first",
            "Don't ask"
        ),
        all([
            "Fonsonun kendi otomasyonları",
            "Önce bana sor",
            "Bana sorma"
        ])
    );
    // With the setting above it before the name, and with the one above that.
    for (group, own) in [
        ("Result reranking", "Sonuçların yeniden sıralanması"),
        ("Search", "Arama"),
    ] {
        assert_eq!(
            turkish(
                "aft",
                "/search/rerank/backend",
                &format!("{group}: Provider"),
                "Off",
                "Local AI Engine"
            ),
            all([
                &format!("{own}: Sağlayıcı"),
                "Kapalı",
                "Yerel Yapay Zekâ Motoru"
            ])
        );
    }
    // With a heading of the page before the name.
    assert_eq!(
        turkish(
            "broca",
            "/session_storage/encryption",
            "Storage: Encrypt saved chats",
            "Off",
            "On"
        ),
        all(["Depolama: Kaydedilen sohbetleri şifrele", "Kapalı", "Açık"])
    );
    // An earlier id of the same part, and the name of the setting before and after an update of the part.
    for (english, own) in [
        (
            "Keep conversations ready between messages",
            "Sohbetleri mesajlar arasında hazır tut",
        ),
        (
            "Keep chats ready between messages",
            "Sohbetlerin mesajlar arasında hazır tutulması",
        ),
    ] {
        assert_eq!(
            turkish(
                "prefrontal-core",
                "/cache/keep_warm",
                english,
                "Automatic",
                "Scheduled hours"
            ),
            all([own, "Otomatik", "Belirlenen saatlerde"])
        );
    }
}

/// Half a translated title says less than an English one.
#[test]
fn a_title_that_is_only_half_known_stays_english() {
    let path = "/search/rerank/backend";
    for title in [
        "Voice: Provider",
        "Search: Engine",
        "Search : Provider",
        "Search:Provider",
        "Provider: Search",
        "Provider: ",
        ": Provider",
        // Both are known, but this one stands above other settings.
        "Meaning search: Provider",
        "Search by meaning: Provider",
        // Another English than the published one means something else.
        "The provider",
    ] {
        assert_eq!(
            turkish("aft", path, title, "1", "2"),
            all(["", "", ""]),
            "{title}"
        );
    }
}

#[test]
fn a_title_made_of_the_path_stays_as_it_came() {
    assert_eq!(
        turkish(
            "aft",
            "/search/rerank/rerank_candidates",
            "rerank candidates",
            "50",
            "80"
        ),
        all(["", "", ""])
    );
    assert_eq!(
        turkish("aft", "/search/rerank/top_n", "top n", "50", "80"),
        all(["", "", ""])
    );
    assert_eq!(
        turkish(
            "astrocyte",
            "/spend_limits/alfonso/Fable",
            "Fable's limit",
            "20",
            "40"
        ),
        all(["", "", ""])
    );
}

/// A path, a model or a number is what a person wrote, also when it looks like the label of a choice somewhere else.
#[test]
fn what_a_person_wrote_is_never_translated() {
    assert_eq!(
        turkish(
            "aft",
            "/storage/cache_dir",
            "Cache folder",
            "not set",
            "/home/example/notes"
        ),
        all(["Önbellek klasörü", "ayarlanmamış", ""])
    );
    assert_eq!(
        turkish(
            "aft",
            "/search/rerank/model",
            "Model",
            "Local AI Engine",
            "Remote server"
        ),
        all(["Model", "", ""])
    );
    assert_eq!(
        turkish(
            "aft",
            "/search/rerank/backend",
            "Provider",
            "Ollama",
            "remote"
        ),
        all(["Sağlayıcı", "", ""])
    );
}

#[test]
fn each_language_joins_the_heading_in_its_own_way() {
    let own = |language| {
        let [title, ..] = change(
            "aft",
            "/search/rerank/model",
            "Result reranking: Model",
            "a",
            "b",
            language,
        );
        title.unwrap()
    };
    assert_eq!(own(Language::English), "Result reranking: Model");
    assert_eq!(
        own(Language::German),
        "Neusortierung der Ergebnisse: Modell"
    );
    assert_eq!(
        own(Language::French),
        "Reclassement des résultats\u{a0}: Modèle"
    );
    assert_eq!(own(Language::SimplifiedChinese), "结果重新排序：模型");
}

/// Below the changes the card says when they count. A service from somebody else has the name there that stands above its settings, in quotation marks,
/// so one that calls itself like a part of CortexKit doesn't read like that part. A name with a character that nobody can see isn't repeated.
#[test]
fn a_service_has_the_same_name_where_the_card_says_when_its_settings_count() {
    let recorded: Value = serde_json::from_str(include_str!(
        "../../../phone-approval/fixtures/config-plan-filed-v1/own-file.json"
    ))
    .unwrap();
    let together = |name: &str, language: Language| {
        let mut card = recorded["app_without_config_plan_files"]["reply"]["result"].clone();
        card["fieldTexts"][0]["module_name"] = json!(name);
        let raw = serde_json::value::to_raw_value(&card).unwrap();
        let changed = changed_settings(&raw, &Place::default()).expect("changed settings");
        let words = approval_words::settings_card(&changed, Some("studio"), language);
        let (title, effects) = words.settings.modules.first().expect("one service").clone();
        (text(&title), text(effects.last().expect("an effect")))
    };
    for (name, language, title, effect) in [
        (
            "Example Tools",
            Language::English,
            "Example Tools",
            "All new settings of “Example Tools” take effect together.",
        ),
        (
            "Credential Vault",
            Language::English,
            "Credential Vault",
            "All new settings of “Credential Vault” take effect together.",
        ),
        (
            "Example Tools",
            Language::Turkish,
            "Example Tools",
            "“Example Tools” hizmetinin tüm yeni ayarları aynı anda geçerli olur.",
        ),
        (
            "Exam\u{200b}ple",
            Language::English,
            "Unnamed service",
            "All new settings of Unnamed service take effect together.",
        ),
    ] {
        let said = together(name, language);
        assert_eq!(
            (said.0.as_str(), said.1.as_str()),
            (title, effect),
            "{name}"
        );
    }
}
