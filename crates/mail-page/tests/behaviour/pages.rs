//! Every page with its words. What a person reads stands in `tests/pages/english.txt`, and the pages with the longest and the most important
//! sentences stand beside it in every other language.
//!
//! After a change of words: `WRITE_MAIL_PAGES=1 cargo test -p mail-page pages`, then read the difference.

use std::{fmt::Write as _, fs, path::Path};

use mail_page::{Event, Lost, Standing, facts::Field, page::Press, words};
use sentences::Language;
use serde_json::{Value, json};

use crate::{
    app::{App, BIRCH, OAK, STUDIO, all_new, computer, fonso, reads, say},
    services::{CEDAR, LOOKED, MIRA},
};

const HOUR: i64 = 3_600_000;

/// The pages that are written down in every language.
const CHOSEN: [&str; 19] = [
    "the list, and the computer that looks doesn't answer",
    "a problem: Mail is closed",
    "a problem: the limit, until tomorrow",
    "a problem: Mira works elsewhere now",
    "a problem: macOS doesn't allow it",
    "mail may have been missed",
    "the limit waits for a computer that is off",
    "the limit waits for two updates",
    "the limit waits for a computer that this phone doesn't know",
    "the list to pick from",
    "the list to pick from: closed, not allowed, not readable",
    "a new address",
    "a new address with a rule, its end seen",
    "a new address that another Fonso has, its end not seen yet",
    "a new address that another Fonso has, and the access gets limited",
    "the answer got lost",
    "nobody could say what became of it",
    "an assigned address with a problem",
    "unassign while the computer that looks doesn't answer",
];

/// Mira has two addresses, one of Gmail with a rule and one of Apple Mail without.
pub fn with_two() -> App {
    let mut app = App::new();
    let all = app.services.accounts.clone();
    let rule = json!({"from": ["ada@example.org"], "subject_contains": "Invoice"});
    app.services.assign(MIRA, &all[0], rule);
    app.services.assign(MIRA, &all[1], all_new());
    app.start();
    app
}

fn with_state(source: usize, state: Value) -> App {
    let mut app = with_two();
    let address = app.services.accounts[source].address.clone();
    app.services.get(&address).state = state;
    app.signal();
    app
}

/// A list to pick from with one of everything.
pub fn with_everything() -> App {
    let mut app = App::new();
    app.computers.push(computer(STUDIO, "studio", true));
    let all = app.services.accounts.clone();
    app.services.assign(MIRA, &all[1], all_new());
    let account = crate::app::account;
    let mut google = account(BIRCH, "apple_mail", "billing@example.com");
    google.reason = Some("use_gmail".into());
    let studio = account(BIRCH, "gmail", "studio@example.com");
    app.services.assign(CEDAR, &studio, all_new());
    let mut more = vec![
        google,
        studio,
        account(OAK, "gmail", "billing@example.com"),
        account(OAK, "gmail", "only@example.com"),
    ];
    for (at, reason) in [
        "mail_closed",
        "not_readable",
        "computer_unreachable",
        "too_old",
        "not_yet",
        "a_new_reason",
    ]
    .into_iter()
    .enumerate()
    {
        let mut one = account(BIRCH, "apple_mail", &format!("reason{at}@example.com"));
        one.reason = Some(reason.into());
        more.push(one);
    }
    for (at, name) in ["Office", "Orders"].into_iter().enumerate() {
        let mut one = account(BIRCH, "apple_mail", "shared@example.net");
        one.id = format!("shared {at}");
        one.name = name.into();
        more.push(one);
        let mut one = account(BIRCH, "apple_mail", "office@example.net");
        one.id = format!("office {at}");
        one.reason = Some("twice".into());
        one.names = vec!["Office".into(), "Office".into()];
        more.push(one);
    }
    app.services.accounts.extend(more);
    app.start();
    app
}

fn ready_to_assign() -> App {
    let mut app = App::opened();
    app.pick("billing@example.com");
    app.answer_all();
    app
}

fn typed(app: &mut App) {
    app.give(Event::AddRule(Field::From));
    app.give(Event::TypedFrom("ada@example.org".into()));
    app.give(Event::EndedFrom);
    app.give(Event::AddRule(Field::Subject));
    app.give(Event::TypedSubject("Invoice".into()));
}

fn all() -> Vec<(&'static str, App)> {
    let mut out: Vec<(&'static str, App)> = Vec::new();
    let mut add = |name, app| out.push((name, app));

    add("the list", {
        let mut app = with_two();
        app.set_answers(OAK, false);
        app
    });
    add("the list, and the computer that looks doesn't answer", {
        let mut app = with_two();
        app.give(Event::Home(Some(OAK.into())));
        app.set_answers(BIRCH, false);
        app.answer_all();
        app
    });
    add("nothing assigned", App::opened());
    add("the list is read for the first time", {
        let mut app = App::new();
        app.meet();
        app.give(Event::Opened);
        app
    });
    add("no computer could say it", {
        let mut app = App::new();
        app.services.apart.extend([BIRCH.into(), OAK.into()]);
        app.start();
        app
    });
    add("no computer answers", {
        let mut app = with_two();
        app.set_answers(BIRCH, false);
        app.set_answers(OAK, false);
        app.wait(3 * 3_600_000);
        app
    });
    for (name, source, state) in [
        ("a problem: not known", 0, json!({"code": "a_new_code"})),
        (
            "a problem: nobody has looked yet",
            0,
            json!({"code": "starting"}),
        ),
        (
            "a problem: Mail is closed",
            1,
            json!({"code": "mail_closed"}),
        ),
        (
            "a problem: sign in again",
            0,
            json!({"code": "sign_in_needed", "credential_id": "oauth:google-workspace:work"}),
        ),
        (
            "a problem: sign in again on another computer",
            0,
            json!({"code": "sign_in_needed", "credential_id": "oauth:google-workspace:work", "home_computer_id": OAK}),
        ),
        (
            "a problem: Gmail is gone",
            0,
            json!({"code": "sign_in_needed"}),
        ),
        (
            "a problem: Mail lost the account",
            1,
            json!({"code": "sign_in_needed"}),
        ),
        (
            "a problem: the limit for today",
            0,
            json!({"code": "limit_reached"}),
        ),
        (
            "a problem: the limit, until this evening",
            0,
            json!({"code": "limit_reached", "retry_at_ms": LOOKED + 10 * HOUR}),
        ),
        (
            "a problem: the limit, until tomorrow",
            0,
            json!({"code": "limit_reached", "retry_at_ms": LOOKED + 24 * HOUR}),
        ),
        (
            "a problem: the limit, until another day",
            0,
            json!({"code": "limit_reached", "retry_at_ms": LOOKED + 72 * HOUR}),
        ),
        (
            "a problem: the source can't reach its computer",
            0,
            json!({"code": "computer_unreachable"}),
        ),
        (
            "a problem: Mira works elsewhere now",
            0,
            json!({"code": "fonso_elsewhere", "computer_id": OAK}),
        ),
        (
            "a problem: Mira works elsewhere now, and it's Apple Mail",
            1,
            json!({"code": "fonso_elsewhere", "computer_id": OAK}),
        ),
        (
            "a problem: macOS doesn't allow it",
            1,
            json!({"code": "permission_missing", "permission": "automation", "permission_state": "denied"}),
        ),
        ("a problem: too old", 0, json!({"code": "too_old"})),
        ("a problem: the clock", 1, json!({"code": "clock_wrong"})),
    ] {
        add(name, with_state(source, state));
    }
    add("mail may have been missed", {
        let mut app = with_two();
        app.services.get("billing@example.com").gap = Some("gap-1".into());
        app.services.get("repairs@example.com").gap = Some("gap-2".into());
        app.signal();
        app
    });
    for (name, waiting) in [
        (
            "the limit waits for a computer that is off",
            vec![(OAK, "unreachable")],
        ),
        (
            "the limit waits for two updates",
            vec![
                (OAK, "too_old"),
                (STUDIO, "too_old"),
                (BIRCH, "not_confirmed"),
            ],
        ),
        ("the limit waits for a moment", vec![(OAK, "restarting")]),
        (
            "the limit waits for a computer that this phone doesn't know",
            vec![("09090909090909090909090909090909", "not_confirmed")],
        ),
    ] {
        add(name, {
            let mut app = App::new();
            app.computers.push(computer(STUDIO, "studio", true));
            app.services.starts_pending = true;
            app.services.waiting = waiting
                .into_iter()
                .map(|(key, reason)| (key.to_owned(), reason.to_owned()))
                .collect();
            let account = app.services.accounts[0].clone();
            app.services.assign(MIRA, &account, all_new());
            app.start();
            app
        });
    }
    add("no more addresses fit", {
        let mut app = App::new();
        for at in 0..32 {
            let one = crate::app::account(BIRCH, "gmail", &format!("a{at}@example.com"));
            app.services.assign(MIRA, &one, all_new());
        }
        app.start();
        app
    });

    add("the list to pick from", {
        let mut app = with_everything();
        app.press(Press::AssignAddress);
        app.answer_all();
        app
    });
    add("the list to pick from, and a computer doesn't answer", {
        let mut app = with_two();
        app.computers.push(computer(STUDIO, "studio", true));
        app.set_answers(OAK, false);
        app.press(Press::AssignAddress);
        app.answer_all();
        app
    });
    add("the list to pick from is being read", {
        let mut app = App::opened();
        app.press(Press::AssignAddress);
        app.answer("mail.source_addresses");
        app
    });
    add(
        "the list to pick from: closed, not allowed, not readable",
        {
            let mut app = App::new();
            app.computers.push(computer(STUDIO, "studio", true));
            let closed = json!({"reason": "mail_closed", "retryable": true});
            let refused = json!({"permission": "automation", "reason": "permission_missing", "retryable": true});
            for (key, why) in [(BIRCH, closed), (OAK, refused), (STUDIO, json!({}))] {
                app.services
                    .closed
                    .insert((key.into(), "apple_mail".into()), why);
            }
            app.start();
            app.press(Press::AssignAddress);
            app.answer_all();
            app
        },
    );
    add("nothing matches", {
        let mut app = App::opened();
        app.press(Press::AssignAddress);
        app.answer_all();
        app.give(Event::Searched("nobody".into()));
        app
    });
    add("nobody knows where Mira works", {
        let mut app = App::opened();
        app.give(Event::Home(None));
        app.press(Press::AssignAddress);
        app.answer_all();
        app
    });

    add("a new address, before the first review", {
        let mut app = App::opened();
        app.pick("billing@example.com");
        app
    });
    add("a new address", ready_to_assign());
    add("a new address with a rule, its end seen", {
        let mut app = ready_to_assign();
        app.see_end();
        typed(&mut app);
        app
    });
    add(
        "a new address of Apple Mail, and the access is limited already",
        {
            let mut app = App::opened();
            app.services.limited.insert(MIRA.into());
            app.pick("repairs@example.com");
            app.answer_all();
            app
        },
    );
    add(
        "a new address that another Fonso has, its end not seen yet",
        {
            let mut app = with_everything();
            app.pick("studio@example.com");
            app.answer_all();
            app
        },
    );
    add("a new address that another Fonso has", {
        let mut app = with_everything();
        app.pick("studio@example.com");
        app.answer_all();
        app.see_end();
        app
    });
    add(
        "a new address that another Fonso has, and the access gets limited",
        {
            let mut app = App::new();
            let account = app.services.accounts[0].clone();
            app.services.assign(CEDAR, &account, all_new());
            app.start();
            app.pick("billing@example.com");
            app.answer_all();
            app.see_end();
            app
        },
    );
    add("what was typed isn't an address", {
        let mut app = ready_to_assign();
        app.give(Event::AddRule(Field::From));
        app.give(Event::TypedFrom("Ada at example".into()));
        app.give(Event::EndedFrom);
        app.give(Event::AddRule(Field::Subject));
        app.give(Event::TypedSubject("x".repeat(257)));
        app
    });
    for (name, standing) in [
        ("a yes of this phone doesn't count yet", Standing::Waits),
        ("a yes of this phone doesn't count", Standing::NotListed),
    ] {
        add(name, {
            let mut app = App::opened();
            app.give(Event::Standing {
                computer: BIRCH.into(),
                standing,
            });
            app.pick("billing@example.com");
            app.answer_all();
            app
        });
    }
    add("the change is under way", {
        let mut app = ready_to_assign();
        app.see_end();
        app.press(Press::LimitAndAssign);
        app.answer("mail.prepare");
        app
    });
    add("the change is under way, and its page is closed", {
        let mut app = ready_to_assign();
        app.see_end();
        app.press(Press::LimitAndAssign);
        app.answer("mail.prepare");
        app.give(Event::Back);
        app
    });
    add("the answer got lost", {
        let mut app = ready_to_assign();
        app.see_end();
        app.press(Press::LimitAndAssign);
        app.answer("mail.prepare");
        app.lose_answer("mail.commit");
        app
    });
    add("nobody could say what became of it", {
        let mut app = ready_to_assign();
        app.see_end();
        app.press(Press::LimitAndAssign);
        app.answer("mail.prepare");
        let order = app.take("mail.commit");
        app.reply(&order, Err(Lost::MayHaveArrived));
        app.wait(121_000);
        app
    });
    for (name, refusal) in [
        (
            "refused: taken",
            json!({"code": "address_taken", "detail": {"agent_id": CEDAR}}),
        ),
        ("refused: changed", json!({"code": "changed_since_review"})),
        ("refused: over", json!({"code": "review_ended"})),
        (
            "refused: not verified",
            json!({"code": "not_verified", "cause": "operator_declined"}),
        ),
        ("refused: too many", json!({"code": "too_many"})),
        (
            "refused: too old",
            json!({"code": "too_old", "detail": {"computer_id": OAK}}),
        ),
        (
            "refused for an unknown reason",
            json!({"code": "a_new_code"}),
        ),
    ] {
        add(name, {
            let mut app = ready_to_assign();
            app.see_end();
            app.press(Press::LimitAndAssign);
            let mut result = refusal.clone();
            result["status"] = json!("not_done");
            app.answer("mail.prepare");
            let order = app.take("mail.commit");
            app.reply(&order, Ok(json!({ "result": result })));
            app
        });
    }
    for (name, refusal) in [
        (
            "the computer can't reach the others",
            json!({"code": "computer_unreachable", "message": "", "detail": {"retryable": true}}),
        ),
        (
            "another computer can't be reached",
            json!({"code": "computer_unreachable", "message": "", "detail": {"computer_id": OAK}}),
        ),
        (
            "a sender wasn't accepted",
            json!({"code": "not_an_address", "message": ""}),
        ),
    ] {
        add(name, {
            let mut app = ready_to_assign();
            app.see_end();
            typed(&mut app);
            app.press(Press::LimitAndAssign);
            let order = app.take("mail.prepare");
            app.reply(&order, Ok(json!({ "error": refusal })));
            app
        });
    }

    add("an assigned address", {
        let mut app = with_two();
        app.open("billing@example.com");
        app
    });
    add("an assigned address where a lot of mail arrives", {
        let mut app = with_state(0, json!({"code": "ok", "checks_less_often": true}));
        app.open("billing@example.com");
        app
    });
    add("an assigned address with a problem", {
        let mut app = with_state(1, json!({"code": "mail_closed"}));
        app.open("repairs@example.com");
        app
    });
    add("an assigned address whose computer doesn't answer", {
        let mut app = with_two();
        app.give(Event::Home(Some(OAK.into())));
        app.set_answers(BIRCH, false);
        app.answer_all();
        app.open("billing@example.com");
        app
    });
    add("a narrower rule", {
        let mut app = with_two();
        app.open("repairs@example.com");
        typed(&mut app);
        app
    });
    add("a wider rule, after the first press", {
        let mut app = with_two();
        app.open("billing@example.com");
        app.give(Event::RemoveRule(Field::Subject));
        app.press(Press::Save);
        app.answer("mail.prepare");
        app
    });
    add("the address changed meanwhile", {
        let mut app = with_two();
        app.open("billing@example.com");
        app.give(Event::TypedSubject("Receipt".into()));
        let held = app.services.get("billing@example.com");
        held.revision += 1;
        held.rule = all_new();
        app.signal();
        app
    });
    add("the address was taken away meanwhile", {
        let mut app = with_two();
        app.open("billing@example.com");
        app.give(Event::TypedSubject("Receipt".into()));
        app.services
            .assigned
            .retain(|one| one.address != "billing@example.com");
        app.signal();
        app
    });
    add("unassign", {
        let mut app = with_two();
        app.open("billing@example.com");
        app.press(Press::AskUnassign);
        app
    });
    add("unassign while the computer that looks doesn't answer", {
        let mut app = with_two();
        app.give(Event::Home(Some(OAK.into())));
        app.set_answers(BIRCH, false);
        app.answer_all();
        app.open("billing@example.com");
        app.press(Press::AskUnassign);
        app
    });
    out
}

/// The pages in this language, and “What counts?” below them.
fn written(language: Language, pages: &[(&'static str, App)]) -> String {
    let mut out = String::new();
    let mut write = |name: &str, lines: &[String]| {
        let _ = writeln!(out, "{name}");
        for line in lines {
            let _ = writeln!(out, "    {line}");
        }
        out.push('\n');
    };
    let is_written = |name: &str| matches!(language, Language::English) || CHOSEN.contains(&name);
    for (name, app) in pages.iter().filter(|(name, _)| is_written(name)) {
        write(
            name,
            &reads(&app.page(), &app.words_in(language), app.now.wall),
        );
    }
    let help: Vec<_> = words::help(language, &fonso(MIRA, "Mira"))
        .iter()
        .map(|one| say(one, LOOKED))
        .collect();
    write("what counts", &help);
    let limited = say(&words::only_assigned(language), LOOKED);
    write("below a limited plugin in another list", &[limited]);
    out
}

#[test]
fn the_pages_read_as_written_down() {
    let pages = all();
    for name in CHOSEN {
        assert!(pages.iter().any(|(one, _)| *one == name), "no page {name}");
    }
    for language in Language::ALL {
        let now = written(language, &pages);
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/pages")
            .join(format!("{language:?}.txt").to_lowercase());
        if std::env::var_os("WRITE_MAIL_PAGES").is_some() {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, &now).unwrap();
        }
        assert!(
            fs::read_to_string(&path).is_ok_and(|kept| kept == now),
            "the pages read differently in {language:?} now: write them anew and look at the difference"
        );
    }
}

/// A word that fits nowhere, such as a name that the app doesn't know, never makes a page that can't be drawn.
#[test]
fn every_page_has_words_in_every_language() {
    for (name, app) in all() {
        for language in Language::ALL {
            let words = app.words_in(language);
            let lines = reads(&app.page(), &words, app.now.wall);
            assert!(!lines.iter().any(String::is_empty), "{name} {language:?}");
            assert!(!format!("{words:?}").contains('@'));
        }
    }
}
