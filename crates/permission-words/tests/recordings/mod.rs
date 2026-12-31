use std::{
    fs,
    path::{Path, PathBuf},
};

use super::{NOW, Page, app, computer};
use permission_words::{CheckBy, Device, Language, folders, history, permissions};
use serde_json::{Value, json};

// Reuse the rules' own little computers. The recording files still come from the rules crates.
#[allow(dead_code)]
#[path = "../../../phone-folders/tests/behaviour/support.rs"]
pub(crate) mod f;
#[allow(dead_code)]
#[path = "../../../phone-history/tests/behaviour/support.rs"]
pub(crate) mod h;
#[allow(dead_code)]
#[path = "../../../phone-permissions/tests/behaviour/support.rs"]
pub(crate) mod p;

fn fixtures(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(name)
        .join("fixtures")
}

fn read(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn files(dir: &Path) -> Vec<PathBuf> {
    let mut list = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            list.extend(files(&path));
        } else if path.extension().is_some_and(|ext| ext == "json") {
            list.push(path);
        }
    }
    list.sort();
    list
}

#[test]
fn the_history_menu_keeps_all_fonsos_when_one_is_selected() {
    let app = app(Language::English, Device::IPhone, CheckBy::FaceId);
    let mut list = h::Phone::opened(1).page();
    let all = history::page(&list, &app);
    assert_eq!(all.all_fonsos, all.fonso);
    list.choices.fonso = Some("cedar".into());
    let selected = history::page(&list, &app);
    assert_ne!(selected.fonso, all.fonso);
    assert_eq!(selected.all_fonsos, all.fonso);
}

pub(crate) fn show(page: &mut Page) {
    let app = app(page.language, Device::IPhone, CheckBy::FaceId);
    let around = permissions::Around {
        app: &app,
        several_computers: true,
        now: NOW,
    };
    let root = fixtures("phone-permissions");
    let mut lists = 0;
    for path in files(&root) {
        let sample = read(&path);
        let mut replies = Vec::new();
        replies_with(&sample, "modules", &mut replies);
        for reply in replies
            .into_iter()
            .filter(|reply| reply.get("version").is_some())
        {
            let mut rules = p::paired(2);
            rules.set_fonsos(vec![
                p::fonso("agent-alf", "Alf", 0),
                p::fonso("agent-river", "River", 1),
            ]);
            rules.set_language(page.language);
            let taken = p::hears(&mut rules, 0, reply.to_string().as_bytes(), NOW);
            if taken.unexpected.is_some() {
                continue;
            }
            lists += 1;
            page.case(&format!(
                "Recorded permissions · {}",
                path.strip_prefix(&root).unwrap().display()
            ));
            let original = rules.page();
            let says = permissions::page(&original, &app);
            page.words(says.intro);
            page.maybe(says.empty);
            for one in says.notes {
                page.heading(one);
            }
            for (one, button) in says.restored {
                page.words(one);
                page.maybe(button);
            }
            for row in p::all_rows(&rules) {
                page.row(permissions::row(&row, &around));
            }
        }
    }
    assert!(lists > 30, "expected the recorded permission lists");

    let root = fixtures("phone-history");
    let mut lists = 0;
    let mut answers = 0;
    for path in files(&root) {
        let sample = read(&path);
        let mut replies = Vec::new();
        replies_with(&sample, "entries", &mut replies);
        for reply in replies {
            let mut phone = h::Phone::opened(1);
            phone.history.set_language(page.language);
            let ask = phone.asks().pop().unwrap();
            phone.hears(&ask, reply);
            page.case(&format!(
                "Recorded history · {}",
                path.strip_prefix(&root).unwrap().display()
            ));
            lists += 1;
            let original = phone.page();
            let shown = history::page(&original, &app);
            page.words(shown.title);
            if let Some((text, button)) = shown.empty {
                page.words(text);
                page.maybe(button);
            }
            for row in original.rows.iter() {
                page.entry(history::row(row, &app));
                if phone.history.open_answer(&row.key) {
                    answers += 1;
                    let answer = phone.history.answer().unwrap();
                    super::cases::draw_answer(page, history::answer(&answer, &app));
                }
            }
        }
    }
    assert!(
        lists > 5 && answers > 5,
        "expected recorded history lists and full answers"
    );

    let root = fixtures("phone-folders");
    let computer = computer(0);
    let around = folders::Around {
        language: page.language,
        computer: Some(&computer),
        is_starting: false,
    };
    let mut lists = 0;
    for path in files(&root) {
        let recorded = read(&path);
        let Some(cases) = recorded.as_array() else {
            continue;
        };
        for case in cases
            .iter()
            .filter(|case| case["request"]["method"] == "enumerate")
        {
            let had = f::Phone::with(&case["reply"]).page();
            page.case(&format!(
                "Recorded folders · {}",
                case["case"].as_str().unwrap()
            ));
            lists += 1;
            let shown = folders::page(&had, &around);
            page.words(shown.title);
            page.words(shown.warning);
            for line in shown.notes.lines {
                page.words(line);
            }
            for (rows, kind) in [
                (had.workspaces, phone_folders::Kind::Workspace),
                (had.projects, phone_folders::Kind::Project),
            ] {
                for row in rows {
                    page.folder(folders::row(&row, kind, &around));
                }
            }
        }
    }
    assert!(lists > 8, "expected recorded folder lists");
}

fn replies_with<'a>(value: &'a Value, key: &str, out: &mut Vec<&'a Value>) {
    match value {
        Value::Object(object) if object.get(key).is_some_and(Value::is_array) => out.push(value),
        Value::Object(object) => {
            for child in object.values() {
                replies_with(child, key, out);
            }
        }
        Value::Array(values) => {
            for child in values {
                replies_with(child, key, out);
            }
        }
        _ => {}
    }
}

#[test]
fn search_finds_title_and_lines_but_does_not_index_buttons() {
    for lang in [Language::English, Language::Turkish] {
        let rules = p::one_with(&[
            p::with(
                p::row("weather"),
                json!({"subject_label":"Çay café", "revoke_pending":{"requested_at_ms":1}}),
            ),
            p::row("plain"),
        ]);
        let app = app(lang, Device::IPhone, CheckBy::FaceId);
        let around = permissions::Around {
            app: &app,
            several_computers: false,
            now: NOW,
        };
        let rows = p::all_rows(&rules);
        let pending = rows
            .iter()
            .find(|row| row.subject.as_str() == "Çay café")
            .unwrap();
        let plain = rows
            .iter()
            .find(|row| row.subject.as_str() != "Çay café")
            .unwrap();
        let says = permissions::row(pending, &around);
        assert!(
            super::app_lines(&says).any(|line| sentences::text(line).contains(
                if lang == Language::English {
                    "Revoke pending"
                } else {
                    "bekleniyor"
                }
            ))
        );
        let mut page = Page {
            language: lang,
            text: String::new(),
        };
        page.reading(says.title);
        for line in says.lines {
            page.reading(line.says);
        }
        let finds = |text: &str| {
            permissions::search(&rules, text, &around)
                .into_iter()
                .flat_map(|found| found.rows)
        };
        let lines = page.text.replace("[As written] ", "");
        for word in lines.split_whitespace() {
            let query = p::folded(word).to_uppercase();
            assert!(
                finds(&query).any(|row| row.key == pending.key),
                "{lang:?}: {word}"
            );
        }
        let query = if lang == Language::English {
            "CAFE REVOKE"
        } else {
            "CAY BEKLENIYOR"
        };
        assert!(rules.search(query, NOW).is_empty());
        assert!(finds(query).any(|row| row.key == pending.key));
        let plain_says = permissions::row(plain, &around);
        assert!(!plain_says.buttons.is_empty());
        let label = sentences::text(&plain_says.buttons.first().unwrap().words);
        assert!(!finds(&label).any(|row| row.key == plain.key));
        if lang == Language::English {
            assert!(finds("Revoke").any(|row| row.key == pending.key));
        }
        let also = std::cell::Cell::new(0);
        let found = rules.search_also("plain", NOW, &|row| {
            assert_ne!(
                row.key, plain.key,
                "don't ask for a row already found by its own words"
            );
            also.set(also.get() + 1);
            String::new()
        });
        assert_eq!(found[0].rows[0].key, plain.key);
        assert!(also.get() > 0);
    }
}

/// A recorded question of the vault, with the names of what a bot may do on GitHub. The same words stand in it as on the row.
#[test]
fn a_question_about_a_signed_permission_says_its_actions_in_the_persons_language() {
    let cases = read(&fixtures("phone-permissions").join("permissions-github-links-v1/cases.json"));
    let case = (cases.as_array().unwrap().iter()).find(|one| one["case"] == "before-main");
    let grants = case.unwrap()["reply"]["result"]["grants"]
        .as_array()
        .unwrap();
    let list = p::answer("v1", &[p::module("claustrum", grants)]);
    let own = |readings: Vec<permission_words::Reading>| -> Vec<String> {
        let mut page = Page {
            language: Language::Turkish,
            text: String::new(),
        };
        readings.into_iter().for_each(|one| page.reading(one));
        page.text
            .lines()
            .map(|line| line.trim().to_owned())
            .collect()
    };
    for (language, access, extras) in [
        (
            Language::English,
            "[As written] Read, Change, Send, Cancel and repeat test runs",
            [
                "[As written] Delete harmful comments from strangers",
                "[As written] Set labels on other people's issues",
                "[As written] Start test runs and releases",
            ],
        ),
        (
            Language::Turkish,
            "Okumak, Değiştirmek, Göndermek, Test çalıştırmalarını iptal etmek ve tekrarlamak",
            [
                "Depoda yetkisi olmayan kişilerin zararlı yorumlarını silmek",
                "Başkalarının issue kayıtlarına etiket eklemek veya bu kayıtlardan etiket kaldırmak",
                "Testleri başlatmak ve sürümleri yayımlamak",
            ],
        ),
    ] {
        let app = app(language, Device::IPhone, CheckBy::FaceId);
        let around = permissions::Around {
            app: &app,
            several_computers: false,
            now: NOW,
        };
        let mut rules = p::paired(1);
        rules.set_language(language);
        p::hears(&mut rules, 0, &list, NOW);
        let rows = p::all_rows(&rules);
        let on_the_row = permissions::row(&rows[0], &around).lines;
        assert!(
            own(on_the_row.into_iter().map(|line| line.says).collect())
                .contains(&access.to_owned())
        );

        for ask in rules.press(&rows[0].key) {
            let _ = rules.heard(ask.id, p::Came::Answer(&list), NOW);
        }
        let asked = p::question(&rules);
        let says = own(permissions::question(&asked, &app).paragraphs);
        assert_eq!(says[1], access, "{language:?}");
        let ends = permissions::linked_ends(&asked, &asked.choices[0], &around);
        assert_eq!(own(ends.into_iter().map(|end| end.words).collect()), extras);
    }
}

/// A recorded permission of Browser and Computer Use: one kind of change in one calendar. The question before a revoke names both, in the
/// person's language.
#[test]
fn a_permission_for_changes_says_what_and_where_on_its_row_and_in_the_question() {
    let cases = read(&fixtures("phone-permissions").join("ability-changes-v1/permissions.json"));
    let grants = cases[0]["reply"]["grants"].as_array().unwrap();
    let list = p::answer("v1", &[p::module("cerebellum", grants)]);
    let own = |language, readings: Vec<permission_words::Reading>| -> Vec<String> {
        let mut page = Page {
            language,
            text: String::new(),
        };
        readings.into_iter().for_each(|one| page.reading(one));
        (page.text.lines())
            .map(|line| line.trim().to_owned())
            .collect()
    };
    for (language, what, place, revoke) in [
        (
            Language::English,
            "Edit events",
            "The calendar “A calendar” (An account)",
            "Revoke",
        ),
        (
            Language::Turkish,
            "Etkinlikleri düzenlemek",
            "“A calendar” takvimi (An account)",
            "Geri al",
        ),
        (
            Language::Spanish,
            "Editar eventos",
            "El calendario «A calendar» (An account)",
            "Revocar",
        ),
        (
            Language::German,
            "Ereignisse bearbeiten",
            "Der Kalender „A calendar“ (An account)",
            "Widerrufen",
        ),
        (
            Language::French,
            "Modifier des événements",
            "Le calendrier «\u{202f}A calendar\u{202f}» (An account)",
            "Révoquer",
        ),
        (
            Language::SimplifiedChinese,
            "编辑日程",
            "日历“A calendar”（An account）",
            "撤销",
        ),
    ] {
        let app = app(language, Device::IPhone, CheckBy::FaceId);
        let around = permissions::Around {
            app: &app,
            several_computers: false,
            now: NOW,
        };
        let mut rules = p::paired(1);
        rules.set_language(language);
        p::hears(&mut rules, 0, &list, NOW);
        let row = p::only(&rules);
        let says = permissions::row(&row, &around);
        assert_eq!(own(language, vec![says.title]), [what]);
        let lines = own(
            language,
            says.lines.into_iter().map(|line| line.says).collect(),
        );
        assert!(lines.contains(&place.to_owned()), "{lines:?}");
        let buttons: Vec<_> = says
            .buttons
            .iter()
            .map(|one| sentences::text(&one.words))
            .collect();
        assert_eq!(buttons, [revoke]);

        for ask in rules.press(&row.key) {
            let _ = rules.heard(ask.id, p::Came::Answer(&list), NOW);
        }
        let asked = permissions::question(&p::question(&rules), &app);
        assert_eq!(own(language, asked.paragraphs), [what, place]);
    }
}

/// A recorded history, in which a person has allowed the use of saved secrets. The names of what was allowed stand in it beside "Can send".
#[test]
fn an_answer_in_the_history_says_what_was_allowed_in_the_persons_language() {
    let samples = [
        fixtures("phone-history").join("answer-history-v1-0.92.0/members.json"),
        fixtures("phone-signed").join("grant-hour-v1/login-card-in-its-last-hour.json"),
    ]
    .map(|path| read(&path));
    let mut replies = Vec::new();
    for sample in &samples {
        replies_with(sample, "entries", &mut replies);
    }
    for (language, can_send, names) in [
        (
            Language::Turkish,
            "Gönderebilir",
            [
                "Bu gizli bilgiyi kullanmak",
                "Bu giriş bilgisiyle oturum açmak",
            ],
        ),
        (
            Language::German,
            "Kann senden",
            ["Dieses Geheimnis verwenden", "Mit diesem Login anmelden"],
        ),
    ] {
        let app = app(language, Device::IPhone, CheckBy::FaceId);
        let mut page = Page {
            language,
            text: String::new(),
        };
        for reply in &replies {
            let mut phone = h::Phone::opened(1);
            phone.history.set_language(language);
            let ask = phone.asks().pop().unwrap();
            phone.hears(&ask, reply);
            for row in phone.page().rows.iter() {
                assert!(phone.history.open_answer(&row.key));
                let says = history::answer(&phone.history.answer().unwrap(), &app);
                for one in says.facts.into_iter().chain(says.details) {
                    one.label.into_iter().for_each(|one| page.reading(one));
                    one.reading.into_iter().for_each(|one| page.reading(one));
                    for paragraph in &one.filed {
                        page.text.push_str(&format!("  [As filed] {paragraph:?}\n"));
                    }
                }
            }
        }
        for name in names {
            assert!(
                page.text.contains(&format!("{can_send}: {name} · ")),
                "{}",
                page.text
            );
        }
        assert!(
            page.text
                .contains(&format!("  {can_send}\n  {}\n", names[0])),
            "{}",
            page.text
        );
        for english in ["Use this secret", "Sign in with this login"] {
            assert!(
                !page.text.contains(english),
                "{language:?}: {english}\n{}",
                page.text
            );
        }
    }
}

/// The refusal that stops a permission is quoted in the sentence about it.
#[test]
fn a_quoted_name_of_an_action_is_in_the_language_of_its_sentence() {
    let app = app(Language::German, Device::IPhone, CheckBy::FaceId);
    let around = permissions::Around {
        app: &app,
        several_computers: false,
        now: NOW,
    };
    let line = |words: &str, names_actions| {
        let mut row = super::plain(
            phone_permissions::Effect::Allowed,
            vec![super::place(2, phone_permissions::PlaceState::Allowed)],
        );
        row.places[0].stopped_by = Some(phone_permissions::StoppedBy::Refusal(
            phone_permissions::OtherRow {
                row: "other".into(),
                holder: phone_permissions::HolderKey::AnyFonso,
                words: phone_permissions::TheirWords::of(words, 100).unwrap(),
                names_actions,
                mail: None,
            },
        ));
        let says = permissions::row(&row, &around);
        super::app_lines(&says)
            .map(sentences::text)
            .collect::<String>()
    };
    assert!(line("Read, Send", true).contains("„Lesen, Senden“"));
    assert!(line("Read, Send", false).contains("„Read, Send“"));
    assert!(line("Read, Merge everything", true).contains("„Read, Merge everything“"));
}
