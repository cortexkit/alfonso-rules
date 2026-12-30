//! A saved website login has a user name and a password, so its page never calls it a key.

use std::fmt::Write;

use key_edit::{Button, Kind, NoChanges, Page};

use super::{
    pages::{draw, reads_as_reviewed},
    *,
};

/// Every answer of the vault that has words of its own, and one that the page doesn't know.
const REFUSALS: [(&str, &str); 21] = [
    ("last_website", ""),
    ("limit_exceeded", ""),
    ("limit_exceeded", "question_too_long"),
    ("secret_multi_host_disabled", ""),
    ("secret_basic_auth_disabled", ""),
    ("secret_port_unsupported", ""),
    ("secret_key_unusable", "placeholder_text"),
    ("secret_key_unusable", "too_short"),
    ("secret_key_unusable", "unsendable_character"),
    ("secret_home_elsewhere", ""),
    ("secret_remote_setup_incomplete", ""),
    ("sync_not_ready", ""),
    ("sync_update_needed", ""),
    ("op_version_unsupported", ""),
    ("statement_outdated", ""),
    ("phone_not_registered", ""),
    ("pairing_unavailable", ""),
    ("phone_not_attested", ""),
    ("approval_unavailable", ""),
    ("invalid_params", ""),
    ("not_known_here", ""),
];

/// The pages of one kind as a person would read them, and every sentence that they gave the app,
/// including those that the drawing leaves out.
struct Tour {
    language: Language,
    kind: Kind,
    out: String,
    given: Vec<String>,
}

impl Tour {
    fn row(&self, revision: u64) -> Value {
        let mut raw = row(revision);
        if self.kind == Kind::Login {
            raw["kind"] = json!("site_login");
        }
        self.sites(&mut raw, &["accounts.example"]);
        raw
    }

    fn sites(&self, raw: &mut Value, hosts: &[&str]) {
        *raw = match self.kind {
            Kind::ApiKey => with(raw, "rules", rules(hosts)),
            Kind::Login => with(raw, "origins", origins(hosts)),
        };
    }

    fn covers(&self, hosts: &[&str]) -> Value {
        match self.kind {
            Kind::ApiKey => json!({"rules": rules(hosts)}),
            Kind::Login => json!({"origins": origins(hosts)}),
        }
    }

    fn take(&mut self, page: &Page) {
        let l = self.language;
        let labels = &page.labels;
        let mut given = vec![
            &page.title,
            &labels.edit,
            &labels.websites,
            &labels.key,
            &labels.add,
            &labels.remove,
            &labels.cancel,
            &labels.save_websites,
            &labels.replace,
            &labels.replace_key,
            &labels.saved,
            &labels.never_shown,
            &labels.current_websites,
            &page.new_value,
            &page.replace_title,
            &page.replacement_goes,
        ];
        given.extend(&page.website_hints);
        given.extend(
            [
                &page.replacement_keeps,
                &page.key_problem,
                &page.awaits,
                &page.behind,
                &page.missing,
            ]
            .into_iter()
            .flatten(),
        );
        for Button { why, lines, .. } in [&page.save_websites, &page.replace_key] {
            given.extend(why);
            given.extend(lines);
        }
        self.given.extend(given.into_iter().map(shown));
        let problems = page.websites.iter().filter_map(|field| field.problem(l));
        let coverage = page.coverage.iter().filter_map(|coverage| coverage.line(l));
        self.given
            .extend(problems.chain(coverage).map(|line| shown(&line)));
    }

    fn show(&mut self, scenario: &str, edit: &KeyEdit) {
        let page = edit.page(self.language);
        self.take(&page);
        draw(&mut self.out, scenario, page, self.language);
    }

    /// Only what is said about a disabled or a failed save.
    fn lines(&mut self, about: &str, edit: &KeyEdit) {
        let page = edit.page(self.language);
        self.take(&page);
        let button = if page.replace_open {
            &page.replace_key
        } else {
            &page.save_websites
        };
        for line in button.why.iter().chain(&button.lines) {
            writeln!(self.out, "{about}: {}", shown(line)).unwrap();
        }
    }
}

fn with(raw: &Value, name: &str, value: Value) -> Value {
    let mut raw = raw.clone();
    raw[name] = value;
    raw
}

fn rules(hosts: &[&str]) -> Value {
    hosts.iter().map(|host| json!({"host": host})).collect()
}

fn origins(hosts: &[&str]) -> Value {
    hosts
        .iter()
        .map(|host| json!(format!("https://{host}")))
        .collect()
}

fn on(computer: Option<&str>, raw: &Value) -> KeyEdit {
    let name = raw["name"].as_str().unwrap();
    let mut edit = KeyEdit::new(name.into(), MEMBER.into(), computer.map(str::to_owned));
    edit.apply(Event::Access {
        connected: true,
        changes: Ok(()),
    });
    got(&mut edit, Some(raw), false);
    edit
}

fn tour(kind: Kind, language: Language) -> Tour {
    let mut tour = Tour {
        language,
        kind,
        out: String::new(),
        given: Vec::new(),
    };
    saved_and_websites(&mut tour);
    replacement(&mut tour);
    gone(&mut tour);
    kept(&mut tour);
    no_changes(&mut tour);
    refusals(&mut tour);
    let _ = tour.out.pop();
    tour
}

fn saved_and_websites(tour: &mut Tour) {
    let mut raw = tour.row(1);
    tour.sites(&mut raw, &["accounts.example", "old.example"]);
    raw["sync"] = json!({"items":[{"item_id":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","version":1}]});
    raw["grants"] = json!([{"grant_id":"some","covers":tour.covers(&["accounts.example"])}]);
    let mut edit = on(Some("Studio"), &raw);
    tour.show("saved", &edit);
    raw["grants"][0]["covers"] = tour.covers(&[]);
    got(&mut edit, Some(&raw), false);
    edit.apply(Event::WebsiteChanged(1, "new.example".into()));
    tour.show("another website", &edit);
    edit.apply(Event::WebsiteChanged(1, "new.example:8443".into()));
    tour.show("a port", &edit);

    raw.as_object_mut().unwrap().remove("sync");
    raw["this_computer_only"] = json!(true);
    let mut edit = on(Some("Studio"), &raw);
    edit.apply(Event::RemoveWebsite(1));
    tour.show("one website less on this computer only", &edit);
    let sent = press(&mut edit, Part::Websites);
    ended(&mut edit, &sent, Answer::Lost);
    tour.show("no answer", &edit);
}

fn replacement(tour: &mut Tour) {
    let mut raw = tour.row(1);
    raw["awaits"] = json!({"name":"Laptop"});
    let mut edit = on(Some("Studio"), &raw);
    tour.show("waiting for a replacement", &edit);
    raw.as_object_mut().unwrap().remove("awaits");
    raw["behind"] = json!([{"name":"Laptop"}]);
    raw["edit_keeps"] = json!({"permissions":1});
    got(&mut edit, Some(&raw), false);
    key(&mut edit);
    tour.show("replacement", &edit);
    edit.apply(Event::KeyChanged(Looked::CantBeSent));
    tour.show("a character that can’t be sent", &edit);
    edit.apply(Event::KeyChanged(Looked::TooLong));
    tour.show("too long", &edit);
    edit.apply(Event::KeyChanged(Looked::Fine));
    let sent = press(&mut edit, Part::Key);
    let changed = json!({"error":{"code":"row_changed","row":tour.row(2)}});
    ended(&mut edit, &sent, Answer::Answered(&changed));
    tour.show("changed elsewhere", &edit);
    raw["revision"] = json!(3);
    raw["sync_conflict"] = json!({});
    got(&mut edit, Some(&raw), false);
    tour.show("different versions", &edit);
}

fn gone(tour: &mut Tour) {
    let mut edit = on(Some("Studio"), &tour.row(1));
    got(&mut edit, None, false);
    tour.show("deleted elsewhere", &edit);

    let mut edit = on(Some("Studio"), &tour.row(1));
    key(&mut edit);
    press(&mut edit, Part::Key);
    edit.apply(Event::Close);
    tour.show("left while saving", &edit);

    let mut raw = tour.row(1);
    raw["name"] = json!("");
    let mut edit = on(Some("Studio"), &raw);
    key(&mut edit);
    tour.show("no name", &edit);
}

fn kept(tour: &mut Tour) {
    writeln!(tour.out, "[what stays]").unwrap();
    for at_least in [false, true] {
        for (permissions, automations) in [(1, 0), (3, 0), (0, 1), (0, 3), (1, 1), (3, 3)] {
            let mut raw = tour.row(1);
            raw["edit_keeps"] = json!({"permissions": permissions, "automations": automations,
                "at_least": at_least});
            let page = on(None, &raw).page(tour.language);
            tour.take(&page);
            let line = shown(page.replacement_keeps.as_ref().unwrap());
            writeln!(tour.out, "{line}").unwrap();
        }
    }
    writeln!(tour.out).unwrap();
}

fn no_changes(tour: &mut Tour) {
    writeln!(tour.out, "[no changes from this phone]").unwrap();
    for why in [
        NoChanges::Unsupported,
        NoChanges::ReadOnly,
        NoChanges::Elsewhere,
        NoChanges::MissingSetup,
    ] {
        let mut edit = on(Some("Studio"), &tour.row(1));
        edit.apply(Event::Access {
            connected: true,
            changes: Err(why),
        });
        tour.lines(&format!("{why:?}"), &edit);
    }
    writeln!(tour.out).unwrap();
}

fn refusals(tour: &mut Tour) {
    for (heading, computer) in [
        ("refused by a named computer", Some("Studio")),
        ("refused by an unnamed computer", None),
    ] {
        writeln!(tour.out, "[{heading}]").unwrap();
        for (code, reason) in REFUSALS {
            for part in [Part::Websites, Part::Key] {
                let mut edit = on(computer, &tour.row(1));
                if part == Part::Websites {
                    change(&mut edit, "new.example");
                } else {
                    key(&mut edit);
                }
                let sent = press(&mut edit, part);
                let answer = json!({"error":{"code":code,"reason":reason}});
                ended(&mut edit, &sent, Answer::Answered(&answer));
                if part == Part::Websites {
                    tour.lines(format!("{code} {reason}").trim_end(), &edit);
                } else {
                    tour.take(&edit.page(tour.language));
                }
            }
        }
        writeln!(tour.out).unwrap();
    }
}

fn says(sentence: &str, words: &[&str]) -> bool {
    sentence
        .split(|one: char| !one.is_alphabetic())
        .any(|word| words.iter().any(|not| word.eq_ignore_ascii_case(not)))
}

#[test]
fn every_language_of_a_login_reads_as_reviewed() {
    for language in Language::ALL {
        let name = format!("login-{}", language.tag());
        reads_as_reviewed(&name, &tour(Kind::Login, language).out);
    }
}

#[test]
fn a_login_is_never_called_a_key_and_a_key_never_a_login() {
    let login = tour(Kind::Login, EN);
    for line in &login.given {
        assert!(!says(line, &["key", "keys"]), "of a login: {line}");
    }
    let key = tour(Kind::ApiKey, EN);
    for line in &key.given {
        assert!(
            !says(line, &["login", "logins", "password", "passwords"]),
            "of a key: {line}"
        );
    }
}
