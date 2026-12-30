use std::{fmt::Write, fs, path::Path};

use key_edit::{Button, Page};

use super::*;

fn button(out: &mut String, label: &Sentence, button: &Button) {
    writeln!(
        out,
        "{}: {:?}; {:?}",
        shown(label),
        button.blocked,
        button.last_try
    )
    .unwrap();
    if let Some(why) = &button.why {
        writeln!(out, "  {}", shown(why)).unwrap();
    }
    for line in &button.lines {
        writeln!(out, "  {}", shown(line)).unwrap();
    }
}

pub(super) fn draw(out: &mut String, scenario: &str, page: Page, l: Language) {
    writeln!(out, "[{scenario}]\n{}", shown(&page.title)).unwrap();
    if page.offer_edit {
        writeln!(out, "{}", shown(&page.labels.edit)).unwrap();
    }
    for line in [&page.awaits, &page.behind, &page.missing]
        .into_iter()
        .flatten()
    {
        writeln!(out, "{}", shown(line)).unwrap();
    }
    writeln!(out, "{}", shown(&page.labels.websites)).unwrap();
    for field in &page.websites {
        write!(out, "  {}", field.text).unwrap();
        if page.can_remove {
            write!(out, "  [{}]", shown(&page.labels.remove)).unwrap();
        }
        writeln!(out).unwrap();
        if let Some(problem) = field.problem(l) {
            writeln!(out, "    {}", shown(&problem)).unwrap();
        }
    }
    if page.can_add {
        writeln!(out, "{}", shown(&page.labels.add)).unwrap();
    }
    if let Some(sites) = &page.current_websites {
        writeln!(
            out,
            "{}: {}",
            shown(&page.labels.current_websites),
            sites.join(", ")
        )
        .unwrap();
    }
    for hint in &page.website_hints {
        writeln!(out, "{}", shown(hint)).unwrap();
    }
    button(out, &page.labels.save_websites, &page.save_websites);
    if let Some(line) = page.coverage.first().and_then(|coverage| coverage.line(l)) {
        writeln!(out, "{}", shown(&line)).unwrap();
    }
    writeln!(
        out,
        "{}: {}. {}",
        shown(&page.labels.key),
        shown(&page.labels.saved),
        shown(&page.labels.never_shown)
    )
    .unwrap();
    if page.offer_replace {
        writeln!(out, "{}", shown(&page.labels.replace)).unwrap();
    }
    if page.replace_open {
        writeln!(
            out,
            "{}\n{}: ••••••••\n{}",
            shown(&page.replace_title),
            shown(&page.new_value),
            shown(&page.replacement_goes)
        )
        .unwrap();
        for line in [&page.replacement_keeps, &page.key_problem]
            .into_iter()
            .flatten()
        {
            writeln!(out, "{}", shown(line)).unwrap();
        }
        writeln!(out, "{}", shown(&page.labels.cancel)).unwrap();
    }
    if page.replace_open || page.replace_key.last_try != key_edit::Said::None {
        button(out, &page.labels.replace_key, &page.replace_key);
    }
    writeln!(out).unwrap();
}

fn pages(language: Language) -> String {
    let mut out = String::new();
    let mut raw = row(1);
    raw["sync"] = json!({"items":[{"item_id":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","version":1}]});
    raw["edit_keeps"] = json!({"permissions":3,"automations":1});
    raw["grants"] = json!([{"grant_id":"invented","covers":{"rules":[{"host":"api.example","path_prefix":"/reports"}]}}]);
    let mut edit = opened(&raw, MEMBER, true);
    draw(&mut out, "saved key", edit.page(language), language);
    change(&mut edit, "http://api.example");
    draw(&mut out, "wrong address", edit.page(language), language);
    change(&mut edit, "api.example/reports");
    edit.apply(Event::AddWebsite);
    edit.apply(Event::WebsiteChanged(
        1,
        format!("x.test/{}", "a".repeat(130)),
    ));
    draw(&mut out, "add and remove", edit.page(language), language);
    let sent = press(&mut edit, Part::Websites);
    draw(&mut out, "saving", edit.page(language), language);
    ended(&mut edit, &sent, Answer::NotSent);
    draw(&mut out, "not reached", edit.page(language), language);
    let sent = press(&mut edit, Part::Websites);
    ended(&mut edit, &sent, Answer::Lost);
    draw(&mut out, "no answer", edit.page(language), language);
    let sent = press(&mut edit, Part::Websites);
    ended(
        &mut edit,
        &sent,
        Answer::Answered(&json!({"error":{"code":"pairing_unavailable"}})),
    );
    draw(
        &mut out,
        "retry refused before checking the first send",
        edit.page(language),
        language,
    );
    edit.apply(Event::CancelWebsites);

    key(&mut edit);
    draw(&mut out, "key replacement", edit.page(language), language);
    let sent = press(&mut edit, Part::Key);
    raw["edit_keeps"]["at_least"] = json!(true);
    raw["revision"] = json!(2);
    raw["host"] = json!("current.example");
    raw["this_computer_only"] = json!(true);
    raw.as_object_mut().unwrap().remove("sync");
    let changed = json!({"error":{"code":"row_changed","row":raw}});
    ended(&mut edit, &sent, Answer::Answered(&changed));
    draw(&mut out, "changed elsewhere", edit.page(language), language);
    let sent = press(&mut edit, Part::Key);
    ended(
        &mut edit,
        &sent,
        Answer::Answered(&json!({"error":{"code":"sync_update_needed"}})),
    );
    draw(&mut out, "update needed", edit.page(language), language);

    let mut raw = row(1);
    raw["kind"] = json!("site_login");
    raw["origin"] = json!("https://accounts.example");
    raw["awaits"] = json!({"name":"Laptop"});
    let mut login = opened(&raw, MEMBER, true);
    draw(
        &mut out,
        "waiting for replacement",
        login.page(language),
        language,
    );
    raw.as_object_mut().unwrap().remove("awaits");
    raw["behind"] = json!([{"name":"Laptop"},{}]);
    got(&mut login, Some(&raw), true);
    key(&mut login);
    draw(
        &mut out,
        "password and two behind",
        login.page(language),
        language,
    );
    raw["behind"] = json!([{}, {}, {}]);
    got(&mut login, Some(&raw), true);
    draw(&mut out, "three behind", login.page(language), language);
    let sent = press(&mut login, Part::Key);
    assert!(has(&login.apply(Event::PairingEnded), &Action::ReadAgain));
    assert!(ended(&mut login, &sent, Answer::Lost).is_empty());
    draw(
        &mut out,
        "left while saving",
        login.page(language),
        language,
    );
    computer_words(&mut out, language);
    let _ = out.pop();
    out
}

fn computer_words(out: &mut String, language: Language) {
    for (heading, computer) in [
        ("named computer", Some("Studio")),
        ("unnamed computer", None),
    ] {
        let mut raw = row(1);
        raw["this_computer_only"] = json!(true);
        let mut edit = KeyEdit::new(NAME.into(), MEMBER.into(), computer.map(str::to_owned));
        edit.apply(Event::Access {
            connected: true,
            changes: Ok(()),
        });
        got(&mut edit, Some(&raw), true);
        change(&mut edit, "draft.example");
        writeln!(out, "[{heading}]").unwrap();
        for line in &edit.page(language).website_hints {
            writeln!(out, "{}", shown(line)).unwrap();
        }
        key(&mut edit);
        writeln!(out, "{}", shown(&edit.page(language).replacement_goes)).unwrap();
        for code in [
            "secret_remote_setup_incomplete",
            "sync_not_ready",
            "sync_update_needed",
        ] {
            let sent = press(&mut edit, Part::Key);
            ended(
                &mut edit,
                &sent,
                Answer::Answered(&json!({"error":{"code":code}})),
            );
            let page = edit.page(language);
            assert!(!page.replace_key.lines.is_empty(), "{language:?}: {code}");
            for line in &page.replace_key.lines {
                writeln!(out, "{}", shown(line)).unwrap();
            }
        }
        writeln!(out).unwrap();
    }
}

/// Compares the pages with the stored file, or writes that file if `WRITE_KEY_EDIT_PAGES` is set.
pub(super) fn reads_as_reviewed(name: &str, now: &str) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pages");
    let path = dir.join(format!("{name}.txt"));
    if std::env::var_os("WRITE_KEY_EDIT_PAGES").is_some() {
        fs::create_dir_all(&dir).unwrap();
        fs::write(&path, now).unwrap();
    }
    assert_eq!(
        fs::read_to_string(path).unwrap_or_default(),
        now,
        "{name}: run with WRITE_KEY_EDIT_PAGES=1"
    );
}

#[test]
fn every_language_reads_as_reviewed() {
    for language in Language::ALL {
        reads_as_reviewed(language.tag(), &pages(language));
    }
}
