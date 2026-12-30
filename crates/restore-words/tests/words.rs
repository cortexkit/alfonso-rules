//! Render reference cases from synthetic replies to the public facts machines.

use std::{fmt::Write as _, fs, path::Path};

use automation_review::{Choice, End, Event, Offered, RESUME, Review, Row, STATUS, Status};
use cause_words::{Names, Step};
use phone_restore::{Order, Restore, Source};
use restore_words::{
    AutomationWords, ChecklistWords, ComputerWords, ReviewButtons, ReviewDetailWords,
    automation_row, automations, computer, list_label,
};
use sentences::{Language, Of, Piece, Sentence, TimeForm, text};
use serde_json::{Value, json};

const PAIRED: &str = "stu\u{202e}dio\nDesk";
const BACKUP: i64 = 1_767_312_000_000;
const EN: Language = Language::English;

struct AppNames;

impl Names for AppNames {
    fn name(&self, of: Of, id: &str) -> Option<String> {
        (of == Of::Fonso && id == "agent").then(|| "Maple\u{202e}\nDesk".to_owned())
    }
}

fn restore(snapshot: &Value) -> Restore {
    let mut restore = Restore::default();
    let orders = restore.connection(Some(Source::Watch), false, true, true);
    let [Order::Watch { number }] = orders.as_slice() else {
        panic!("expected a watch: {orders:?}");
    };
    restore.frame(*number, snapshot.to_string().as_bytes());
    restore
}

fn computer_page(restore: &Restore, language: Language) -> ComputerWords {
    let (notice, causes) = restore.notice();
    computer(
        restore.card().as_ref(),
        (notice, causes.as_ref()),
        language,
        PAIRED,
        &AppNames,
    )
}

fn reply(review: &mut Review, number: u64, body: &Value) {
    assert!(
        review
            .event(Event::Answer {
                number,
                end: End::Answer(body.to_string().into_bytes())
            })
            .is_empty()
    );
}

fn summary(count: usize, missed: usize) -> Value {
    json!({"run": "review-run", "review_id": "revision", "count": count, "missed": missed})
}

fn review(count: usize, missed: usize, resume: bool) -> Review {
    let mut review = Review::default();
    assert!(
        review
            .event(Event::Connected(Offered {
                status: true,
                resume
            }))
            .is_empty()
    );
    let orders = review.event(Event::Open);
    assert_eq!(orders.len(), 1);
    assert_eq!(
        (orders[0].operation, &orders[0].params),
        (STATUS, &json!({}))
    );
    reply(
        &mut review,
        orders[0].number,
        &json!({ "restore": summary(count, missed) }),
    );
    review
}

fn review_page(review: &Review, language: Language) -> AutomationWords {
    automations(review.page(), language, PAIRED, &AppNames)
}

fn download() -> Restore {
    restore(&json!({"run": {
        "run": "current", "state": "running", "alive": true,
        "lost": {"name": "Fern\u{202e}\nDesk"}, "backup_made_at_ms": BACKUP,
        "step": {"phase": "prepare"},
        "modules": [
            {"module": "claustrum", "state": "back"},
            {"module": "prefrontal", "state": "preparing", "done_bytes": 256, "total_bytes": 512},
            {"module": "new-private-module", "state": "new-state"}
        ]
    }}))
}

fn finish() -> Restore {
    restore(&json!({
        "run": {
            "run": "current", "state": "partial", "changed": true, "lost_removed": true, "lost": {"name": "Fern Desk"},
            "causes": [{"code": "restore_not_verified", "group": "other", "module": "basal"}]
        },
        "todo": {"run": "checklist", "rows": [
            {"id": "review", "done": false, "code": "restore_automations_paused", "group": "other", "module": "basal", "values": {"count": 3}},
            {"id": "future", "done": false, "code": "new_sign_in_cause", "group": "sign_in"},
            {"id": "lost", "done": true, "code": "remove_lost_computer", "group": "sign_in", "module": "ck"}
        ]}
    }))
}

#[test]
fn removal_and_nothing_changed_require_their_own_explicit_facts() {
    for state in [
        "stopped",
        "partial",
        "expired",
        "undone",
        "done",
        "running",
        "new_state",
    ] {
        for removed in [None, Some(false), Some(true)] {
            for changed in [None, Some(false), Some(true)] {
                let mut run = json!({"state": state, "lost": {"name": "Fern Desk"}});
                if let Some(removed) = removed {
                    run["lost_removed"] = json!(removed);
                }
                if let Some(changed) = changed {
                    run["changed"] = json!(changed);
                }
                let words = computer_page(&restore(&json!({ "run": run })), EN);
                let run = words.run.unwrap();
                let expected_unchanged = matches!(state, "stopped" | "partial" | "expired")
                    && removed == Some(false)
                    && changed == Some(false);
                assert_eq!(
                    run.unchanged.as_ref().map(text).as_deref(),
                    expected_unchanged.then_some("Nothing changed.")
                );
                assert_eq!(
                    run.lost_removed.as_ref().map(text).as_deref(),
                    (removed == Some(true)).then_some("Fern Desk has already left your account.")
                );
                assert!(words.checklist.is_none());
            }
        }
    }
    for lost in [
        json!({}),
        json!({"name": "Fern Desk", "this_computer": true}),
    ] {
        let words = computer_page(
            &restore(
                &json!({"run": {"state": "stopped", "lost_removed": true, "changed": false, "lost": lost}}),
            ),
            EN,
        );
        let run = words.run.unwrap();
        assert!(run.lost_removed.is_none() && run.unchanged.is_none());
        assert_eq!(
            text(&run.continuation.unwrap()),
            "You can go on with it in Alfonso on studio Desk."
        );
        assert!(words.checklist.is_none());
    }
    let words = computer_page(
        &restore(
            &json!({"run": {"state": "running", "step": {"phase": "remove_lost"}, "lost_removed": false}}),
        ),
        EN,
    );
    assert!(words.checklist.is_none());
    assert!(words.run.unwrap().phase.is_none());
}

#[test]
fn a_backup_day_is_typed_and_does_not_replace_a_known_name() {
    let from_day = restore(
        &json!({"run": {"state": "running", "backup_made_at_ms": BACKUP, "started_at_ms": 10}}),
    );
    let no_day = restore(&json!({"run": {"state": "running", "started_at_ms": 10}}));
    for language in Language::ALL {
        let day = computer_page(&from_day, language).run.unwrap().heading;
        assert!(day.pieces.contains(&Piece::Time {
            at: BACKUP,
            form: TimeForm::Day
        }));
        let name = computer_page(&download(), language).run.unwrap().heading;
        assert!(name.pieces.contains(&Piece::Name {
            text: "Fern Desk".to_owned(),
            of: Of::Computer,
            id: None
        }));
        assert!(
            !name
                .pieces
                .iter()
                .any(|piece| matches!(piece, Piece::Time { .. }))
        );
        let neither = computer_page(&no_day, language).run.unwrap().heading;
        assert!(
            neither
                .pieces
                .iter()
                .all(|piece| matches!(piece, Piece::Words(_)))
        );
    }
}

#[test]
fn checklist_causes_keep_their_own_identity_and_do_not_create_actions() {
    let mut restore = finish();
    let words = computer_page(&restore, EN);
    assert_eq!(words.run.unwrap().id.as_deref(), Some("current"));
    let checklist = words.checklist.unwrap();
    assert_eq!(checklist.run.as_deref(), Some("checklist"));
    assert_eq!(
        checklist.rows[0].causes[0]
            .step
            .as_ref()
            .map(|step| step.step),
        Some(Step::OpenAutomations)
    );
    assert!(
        text(&checklist.rows[1].causes[0].text).ends_with("has a problem with a sign-in or a key.")
    );
    assert!(checklist.rows[1].causes[0].step.is_none());
    assert_eq!(
        checklist.rows[2].causes[0].step.as_ref().map(|s| s.step),
        Some(Step::OpenComputers)
    );
    let key = checklist.rows[1].key.clone().unwrap();
    assert!(matches!(
        restore.tick(key, true),
        Some(Order::Tick { done: true, .. })
    ));
    let lost = restore.connection(None, false, false, true);
    assert_eq!(lost, [Order::Stop]);
    assert!(
        computer_page(&restore, EN)
            .checklist
            .unwrap()
            .rows
            .iter()
            .all(|row| row.key.is_none())
    );
}

#[test]
fn spending_history_and_unnamed_destinations_word_only_their_own_facts() {
    let restore = restore(&json!({"run": {
        "state": "stopped", "step": {"phase": "prepare"},
        "causes": [{"code": "spending_history_here", "group": "other", "module": "astrocyte"}]
    }}));
    let words = computer(restore.card().as_ref(), (None, None), EN, "\u{202e}", &());
    let run = words.run.unwrap();
    assert_eq!(
        text(&run.heading),
        "This computer already has spending records"
    );
    assert_eq!(
        text(run.causes[0].advice.as_ref().unwrap()),
        "Use a computer with no spending history. Alfonso can’t combine the two histories."
    );
    assert_eq!(
        text(run.continuation.as_ref().unwrap()),
        "You can go on with it in Alfonso on this computer."
    );
    assert!(run.lost_removed.is_none() && run.unchanged.is_none());

    let review = review(0, 1, true);
    let words = automations(review.page(), EN, "\u{202e}", &());
    let card = words.card.unwrap();
    assert_eq!(text(&card.heading), "This computer was brought back");
    assert_eq!(
        text(&card.intro.unwrap()),
        "There are no automations to switch back on."
    );
    assert!(matches!(card.buttons, Some(ReviewButtons::Done(_))));
}

#[test]
fn the_review_stays_in_place_while_the_pressed_button_is_busy() {
    for (count, choice) in [
        (0, Choice::KeepAllOff),
        (5, Choice::KeepAllOff),
        (5, Choice::SwitchBackOn),
    ] {
        let mut review = review(count, 1, true);
        let before = review_page(&review, EN).card.unwrap();
        assert!(before.intro.is_some());
        let orders = review.event(Event::Choose {
            key: before.key.clone(),
            choice,
        });
        assert_eq!(orders.len(), 1);
        assert_eq!(
            review.page().notice,
            Some(automation_review::Notice::Waiting)
        );
        assert_eq!(review_page(&review, EN).card, Some(before));
    }
}

#[test]
fn review_words_keep_counts_keys_choices_and_unknowns_separate() {
    let mut review = review(5, 0, true);
    let card = review_page(&review, EN).card.unwrap();
    let ReviewButtons::Choices { switch_back_on, .. } = card.buttons.unwrap() else {
        panic!("expected choices");
    };
    assert!(switch_back_on.label.pieces.contains(&Piece::Count(5)));
    assert_eq!(switch_back_on.choice, Choice::SwitchBackOn);
    let orders = review.event(Event::Choose {
        key: card.key,
        choice: switch_back_on.choice,
    });
    assert_eq!(orders.len(), 1);
    assert_eq!(
        (orders[0].operation, &orders[0].params),
        (
            RESUME,
            &json!({"run":"review-run","review_id":"revision","choice":"switch_back_on"})
        )
    );
    let waiting = review_page(&review, EN);
    assert!(matches!(
        waiting.card.unwrap().buttons,
        Some(ReviewButtons::Choices { .. })
    ));
    let automation_review::Status::Pending(card) = &review.page().status else {
        panic!("expected a pending choice")
    };
    assert!(!card.can_press);
    assert_eq!(card.sending, Some(Choice::SwitchBackOn));
    assert_eq!(
        text(&waiting.notice.unwrap().notice.text),
        "Checking your choice."
    );
    reply(
        &mut review,
        orders[0].number,
        &json!({"restore":null,"released":true,"run":"review-run","review_id":"revision","choice":"keep_all_off"}),
    );
    let recorded = review_page(&review, EN);
    assert!(recorded.card.is_none());
    let notice = recorded.notice.unwrap();
    assert_eq!(notice.confirmed, Some(Choice::KeepAllOff));
    assert_eq!(text(&notice.notice.text), "Choice recorded: Keep all off.");
}

fn reminders() -> Review {
    let mut review = review(5, 5, true);
    let Status::Pending(card) = &review.page().status else {
        panic!("expected a review");
    };
    let orders = review.event(Event::OpenReminders(card.key.clone()));
    assert_eq!(orders.len(), 1);
    assert_eq!(
        (orders[0].operation, &orders[0].params),
        (
            STATUS,
            &json!({"run":"review-run","review_id":"revision","offset":0})
        )
    );
    let no_start = json!({"flow_id": "remind", "agent_id": "agent", "title": "Board\u{202e}\nnotes", "note": "Ask about the handout.", "at_ms": BACKUP, "outcome": "not_started"});
    let started = json!({"flow_id": "remind", "agent_id": "agent-not-known", "at_ms": BACKUP + 1000, "outcome": "started_unknown"});
    reply(
        &mut review,
        orders[0].number,
        &json!({
            "restore": summary(5, 5), "reminders": [no_start, no_start, started, 42], "next_offset": 4
        }),
    );
    review
}

struct Render {
    language: Language,
    page: String,
}

impl Render {
    fn section(&mut self, label: &str) {
        writeln!(self.page, "\n## {label}").unwrap();
    }

    fn line(&mut self, sentence: &Sentence) {
        assert_eq!(self.language, sentence.language);
        let line = text(sentence);
        assert!(!line.is_empty());
        assert!(!line.contains(['\n', '\u{202e}']));
        assert!(!line.contains("Flows"));
        writeln!(self.page, "{line}").unwrap();
    }

    fn optional(&mut self, sentence: Option<Sentence>) {
        if let Some(sentence) = sentence {
            self.line(&sentence);
        }
    }

    fn checklist(&mut self, checklist: ChecklistWords) {
        self.line(&checklist.heading);
        for task in checklist.rows {
            for cause in task.causes {
                self.line(&cause.text);
                self.optional(cause.advice);
            }
        }
    }
}

fn reference(language: Language) -> String {
    let mut out = Render {
        language,
        page: String::from("# Restore reference (synthetic)\n"),
    };
    out.section("Computer · progress and parts");
    let run = computer_page(&download(), language).run.unwrap();
    out.line(&run.heading);
    out.optional(run.phase);
    out.line(&run.progress.unwrap().text);
    out.optional(run.continuation);
    let sheet = run.parts.unwrap();
    out.line(&sheet.heading);
    out.optional(sheet.chats);
    for row in sheet.rows {
        out.line(&row.title);
        out.optional(row.state);
        out.optional(row.progress.map(|progress| progress.text));
    }

    out.section("Computer · outcome and checklist");
    let rendered = computer_page(&finish(), language);
    let run = rendered.run.unwrap();
    out.line(&run.heading);
    out.line(&run.causes[0].text);
    out.optional(run.lost_removed);
    out.optional(run.continuation);
    out.checklist(rendered.checklist.unwrap());

    out.section("Computer · missing facts and list label");
    for snapshot in [
        json!({"run": {"state": "running", "backup_made_at_ms": BACKUP}}),
        json!({"run": {"state": "done"}}),
        json!({"run": {"state": "unknown"}}),
    ] {
        out.line(
            &computer_page(&restore(&snapshot), language)
                .run
                .unwrap()
                .heading,
        );
    }
    out.line(&list_label(language));

    out.section("Computer · tick notices");
    for end in [
        phone_restore::End::NotSent,
        phone_restore::End::Refused(None),
        phone_restore::End::MayHaveRun,
    ] {
        let mut restore = finish();
        let key = restore.card().unwrap().todo[0].key.clone().unwrap();
        let Some(Order::Tick { number, .. }) = restore.tick(key, true) else {
            panic!("expected a tick");
        };
        let _ = restore.tapped(number, end);
        out.line(&computer_page(&restore, language).notice.unwrap().text);
    }

    for count in [0, 1, 5] {
        out.section(&format!("Automations · count {count}"));
        let mut review = review(count, 5, true);
        let card = review_page(&review, language).card.unwrap();
        out.line(&card.heading);
        out.optional(card.intro);
        out.line(&card.can_go_on.label);
        assert_eq!(card.can_go_on.count, count);
        out.line(&card.reminders.label);
        match card.buttons.unwrap() {
            ReviewButtons::Choices {
                switch_back_on,
                keep_all_off,
            } => {
                assert_ne!(count, 0);
                assert!(
                    switch_back_on
                        .label
                        .pieces
                        .contains(&Piece::Count(count as u64))
                );
                out.line(&switch_back_on.label);
                out.line(&keep_all_off.label);
            }
            ReviewButtons::Done(button) => {
                assert_eq!(count, 0);
                assert_eq!(button.choice, Choice::KeepAllOff);
                out.line(&button.label);
            }
        }
        out.optional(card.advice);
        if count == 5 {
            assert!(review.event(Event::OpenCanGoOn(card.key)).is_empty());
            let Some(ReviewDetailWords::CanGoOn {
                title,
                intro,
                count: all,
            }) = review_page(&review, language).card.unwrap().detail
            else {
                panic!("expected Can go on");
            };
            out.line(&title);
            out.line(&intro);
            assert_eq!(all, count);
            assert!(restore_words::some_not_listed(language, all, all).is_none());
            for (listed, all) in [(3, all), (0, all), (0, 1)] {
                out.line(&restore_words::some_not_listed(language, listed, all).unwrap());
            }
            let row = Row::read(br#"{"restore":{"run":"review-run","review_id":"revision","would_resume":false,"causes":[{"code":"future_code","group":"sign_in"}]}}"#);
            assert!(review.belongs(&row) && !review.can_go_on(&row));
            let row = automation_row(&row, language, PAIRED, &AppNames);
            out.line(&row.label.unwrap());
            out.line(&row.causes[0].text);
        }
    }
    assert!(
        review_page(&review(5, 5, false), language)
            .card
            .unwrap()
            .buttons
            .is_none()
    );

    out.section("Automations · reminders");
    let Some(ReviewDetailWords::Reminders(list)) =
        review_page(&reminders(), language).card.unwrap().detail
    else {
        panic!("expected reminders");
    };
    assert_eq!(list.next_offset, Some(4));
    assert_eq!(list.rows.len(), 4);
    assert_eq!(list.rows[0], list.rows[1]);
    let heading = list.rows[0].heading.as_ref().unwrap();
    assert!(heading.pieces.contains(&Piece::Time {
        at: BACKUP,
        form: TimeForm::Moment
    }));
    assert!(heading.pieces.contains(&Piece::Name {
        text: "Maple Desk".to_owned(),
        of: Of::Fonso,
        id: Some("agent".to_owned())
    }));
    assert!(
        list.rows[0]
            .title
            .as_ref()
            .unwrap()
            .pieces
            .contains(&Piece::Quote {
                text: "Board notes".to_owned(),
                from: None
            })
    );
    out.line(&list.title);
    out.line(&list.intro);
    out.optional(list.incomplete);
    for row in list.rows {
        out.optional(row.heading);
        out.optional(row.title);
        out.optional(row.note);
        out.line(&row.outcome);
    }

    out.section("Automations · notices");
    // These are display inputs, not service replies or recorded results from a live send.
    use automation_review::{Notice, Page};
    for notice in [
        Notice::Changed,
        Notice::Waiting,
        Notice::Confirmed(Choice::SwitchBackOn),
        Notice::Confirmed(Choice::KeepAllOff),
        Notice::Unknown { can_check: true },
        Notice::NotSent(None),
        Notice::Refused {
            code: "not_a_sentence".to_owned(),
            causes: None,
        },
    ] {
        let words = automations(
            &Page {
                status: Status::Empty,
                notice: Some(notice),
            },
            language,
            PAIRED,
            &AppNames,
        );
        let notice = words.notice.unwrap();
        out.line(&notice.notice.text);
        out.optional(notice.check_again);
    }
    out.page
}

#[test]
fn reference_pages_in_all_six_languages() {
    let pages = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pages");
    for language in Language::ALL {
        let file = pages.join(format!("{}.txt", language.tag()));
        let page = reference(language);
        if std::env::var_os("UPDATE_RESTORE_WORDS_PAGES").is_some() {
            fs::create_dir_all(&pages).unwrap();
            fs::write(file, page).unwrap();
        } else {
            assert_eq!(
                page,
                fs::read_to_string(&file).unwrap(),
                "{}",
                file.display()
            );
        }
    }
}
