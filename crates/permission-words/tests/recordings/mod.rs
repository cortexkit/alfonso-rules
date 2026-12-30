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
