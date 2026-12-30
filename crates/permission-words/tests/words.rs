//! Read the same pages in every language and replay the recorded examples through the rules.

mod cases;
mod ends;
mod forms;
mod reasons;
mod recordings;

use std::{cell::Cell, fmt::Write as _, fs, path::Path, sync::Arc};

use permission_words::{
    App, CheckBy, Device, Heading, Language, Reading, Sentence, folders, history, permissions,
};
use phone_permissions as rules;
use sentences::{Of, Piece, text};

thread_local! {
    static NOBODY_KNOWS_A_NAME: Cell<bool> = const { Cell::new(false) };
}

/// The name, or `None` while a page is drawn on which nobody has a name.
fn called(name: &str) -> Option<&str> {
    (!NOBODY_KNOWS_A_NAME.get()).then_some(name)
}

const NOW: i64 = 1_800_000_000_000;

fn app(language: Language, device: Device, check: CheckBy) -> App<'static> {
    App {
        language,
        device,
        check,
        computer: &|_| None,
        fonso: &|_| called("Cedar").map(Into::into),
        project: &|_| None,
        workspace: &|_| None,
        provider: &|_| None,
        saved: &|_| None,
    }
}

fn computer(i: usize) -> Arc<rules::ComputerName> {
    let (label, mark) = [
        ("studio", Some("a12")),
        ("studio", Some("b34")),
        ("loft", None),
        ("shed", None),
    ][i];
    Arc::new(rules::ComputerName {
        key: format!("computer-{i}").into(),
        name: called(label).unwrap_or_default().into(),
        mark: mark.map(Into::into),
    })
}

fn place(i: usize, state: rules::PlaceState) -> rules::Place {
    rules::Place {
        computer: computer(i),
        seen: rules::Seen::WithTheList,
        state,
        stopped_by: None,
        waiting: None,
        can_confirm: false,
        problem: None,
        read_problem: None,
    }
}

fn plain(effect: rules::Effect, places: Vec<rules::Place>) -> rules::Row {
    rules::Row {
        key: "test-row".into(),
        parent: None,
        identity: None,
        holder: rules::HolderKey::Fonso("example-fonso".into()),
        held_by: None,
        through_worker: false,
        subject: rules::TheirWords::of("Use a saved key", 50).unwrap(),
        sentence: None,
        line: None,
        read: None,
        module: Arc::new(rules::Module {
            id: "vault".into(),
            name: "Vault".into(),
        }),
        broad: false,
        effect,
        everywhere: false,
        counts: true,
        methods: Arc::new([]),
        mail: None,
        ends: rules::Ends {
            at: None,
            with: None,
            over: false,
        },
        fonso_is_on: None,
        places,
        elsewhere: vec![],
        revoked: false,
        removed_only_on: None,
        offer: rules::Offer::Nothing,
    }
}

struct Page {
    language: Language,
    text: String,
}

impl Page {
    fn case(&mut self, heading: &str) {
        writeln!(self.text, "\n{heading}").unwrap();
    }
    fn words(&mut self, line: Sentence) {
        assert_eq!(self.language, line.language);
        let line = text(&line);
        assert!(
            !line.trim().is_empty(),
            "empty line after {}",
            self.text.lines().last().unwrap_or("beginning")
        );
        writeln!(self.text, "  {line}").unwrap();
    }
    fn maybe(&mut self, line: Option<Sentence>) {
        if let Some(line) = line {
            self.words(line);
        }
    }
    fn reading(&mut self, reading: Reading) {
        match reading.text {
            card_words::Text::AsWritten => {
                writeln!(self.text, "  [As written] {}", reading.as_written.unwrap()).unwrap()
            }
            card_words::Text::Ours(paragraphs) => {
                for para in paragraphs {
                    for line in para.lines {
                        // A filed reading can stay in English even though the app's own headings are Turkish.
                        assert!(!text(&line).trim().is_empty());
                        writeln!(self.text, "  {}", text(&line)).unwrap();
                    }
                }
            }
        }
    }
    fn heading(&mut self, title: Heading) {
        self.words(title.title);
        self.maybe(title.text);
    }
    fn row(&mut self, row: permissions::RowSays) {
        self.reading(row.title);
        for line in row.lines {
            self.reading(line.says);
        }
        for button in row.buttons {
            self.words(button.words);
        }
    }
    fn entry(&mut self, row: history::RowSays) {
        self.words(row.day);
        self.words(row.time);
        self.reading(row.title);
        for reading in row.asker {
            self.reading(reading);
        }
        self.reading(row.answer);
        self.words(row.by);
    }
    fn folder(&mut self, row: folders::RowSays) {
        self.words(row.kind);
        let name: String = row.name.iter().map(|one| one.text()).collect();
        let path: String = row
            .path
            .iter()
            .flat_map(|step| &step.parts)
            .map(|p| p.text())
            .collect();
        writeln!(self.text, "  {name} · {path}").unwrap();
        self.maybe(row.status);
        self.maybe(row.why);
        self.maybe(row.button);
    }
}

/// Compares the page with the recorded one, or records it.
fn is_recorded(folder: &str, page: &Page) -> bool {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(folder);
    let file = dir.join(format!("{}.txt", page.language.tag()));
    if std::env::var_os("UPDATE").is_some() {
        fs::create_dir_all(&dir).unwrap();
        fs::write(&file, &page.text).unwrap();
    }
    fs::read_to_string(&file).ok().as_deref() == Some(&page.text)
}

fn all_cases(language: Language) -> Page {
    let mut page = Page {
        language,
        text: String::new(),
    };
    cases::permissions(&mut page);
    cases::changes(&mut page);
    cases::history(&mut page);
    cases::folders(&mut page);
    page
}

#[test]
fn references() {
    let mut different = Vec::new();
    for language in Language::ALL {
        let mut page = all_cases(language);
        if matches!(language, Language::English | Language::Turkish) {
            recordings::show(&mut page);
        }
        if !is_recorded("words", &page) {
            different.push(language);
        }
    }
    assert!(
        different.is_empty(),
        "review the words and update: {different:?}"
    );
}

/// The same pages when no Fonso, computer, device and service has a name.
#[test]
fn pages_on_which_nobody_has_a_name() {
    let mut different = Vec::new();
    let mut mistakes = Vec::new();
    for language in Language::ALL {
        NOBODY_KNOWS_A_NAME.set(true);
        let without = all_cases(language);
        NOBODY_KNOWS_A_NAME.set(false);
        for name in ["Cedar", "studio", "loft", "shed", "Service Connections"] {
            let mut own = without.text.lines().filter(|line| !is_filed(line));
            assert!(
                own.all(|line| !line.starts_with("  ") || !line.contains(name)),
                "{name} is on a page without names"
            );
        }
        if !is_recorded("unnamed", &without) {
            different.push(language);
        }
        for page in [without, all_cases(language)] {
            let lines = page.text.lines().filter(|line| line.starts_with("  "));
            for line in lines.filter(|line| !is_filed(line)) {
                if let Some(wrong) = forms::mistake(language, line) {
                    mistakes.push(format!("{language:?}: {wrong} in “{}”", line.trim()));
                }
            }
        }
    }
    assert!(mistakes.is_empty(), "{}", mistakes.join("\n"));
    assert!(
        different.is_empty(),
        "review the words and update: {different:?}"
    );
}

/// The words that a computer wrote itself.
fn is_filed(line: &str) -> bool {
    line.starts_with("  [As written]")
}

fn random_rows(mut check: impl FnMut(&rules::Row, permissions::RowSays)) {
    use rules::{Effect, Elsewhere, NotHere, PlaceState as S, Seen, WhichComputer};
    let app = app(Language::English, Device::IPhone, CheckBy::FaceId);
    let around = permissions::Around {
        app: &app,
        several_computers: true,
        now: NOW,
    };
    let mut seed = 193_u64;
    let mut next = || {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        seed >> 32
    };
    for _ in 0..1024 {
        let n = 1 + (next() as usize % 4);
        let places = (0..n)
            .map(|n| {
                let mut place = place(
                    n,
                    match next() % 6 {
                        0 => S::Allowed,
                        1 => S::Revoked {
                            stopping: false,
                            why: None,
                        },
                        2 => S::Pending {
                            since: None,
                            message: None,
                            why: None,
                        },
                        3 => S::NotKnown,
                        4 => S::NotReached,
                        _ => S::Revoking {
                            asks_the_person: next() % 2 == 0,
                        },
                    },
                );
                if next() % 3 == 0 {
                    place.seen = Seen::NotSince((next() % 2 == 0).then_some(NOW));
                }
                place
            })
            .collect();
        let mut row = plain(
            if next() % 2 == 0 {
                Effect::Allowed
            } else {
                Effect::Refused
            },
            places,
        );
        row.revoked = row
            .places
            .iter()
            .all(|p| matches!(p.state, S::Revoked { .. }));
        if next() % 3 == 0 {
            row.elsewhere.push(Elsewhere {
                computer: WhichComputer {
                    paired: None,
                    name: (next() % 2 == 0).then(|| "island".into()),
                    short_id: "ef5".into(),
                },
                state: rules::AllowedState::Active,
                why: NotHere::NotPaired,
            });
        }
        check(&row, permissions::row(&row, &around));
    }
}

fn app_lines(says: &permissions::RowSays) -> impl Iterator<Item = &Sentence> {
    says.lines
        .iter()
        .filter_map(|line| match &line.says.text {
            card_words::Text::Ours(paragraphs) => Some(paragraphs),
            card_words::Text::AsWritten => None,
        })
        .flatten()
        .flat_map(|one| &one.lines)
}

#[test]
fn an_unqualified_revoke_requires_every_computers_word() {
    let mut observed = false;
    random_rows(|row, says| {
        let says_it = |words: &str| app_lines(&says).any(|line| text(line) == words);
        if says_it("Revoked") || says_it("Revoked on all computers.") {
            observed = true;
            assert_eq!(says_it("Revoked on all computers."), row.places.len() > 1);
            assert!(row.elsewhere.is_empty());
            assert!(
                row.places
                    .iter()
                    .all(|p| matches!(p.state, rules::PlaceState::Revoked { .. })
                        && p.seen == rules::Seen::WithTheList)
            );
        }
    });
    assert!(observed, "the generator must exercise a row-wide revoke");
}

#[test]
fn a_still_counts_line_says_where() {
    let mut observed = false;
    random_rows(|_, says| {
        for line in app_lines(&says).filter(|line| text(line).contains("still counts on")) {
            observed = true;
            assert!(
                text(line).contains("another computer")
                    || line.pieces.iter().any(|piece| matches!(
                        piece,
                        Piece::Name {
                            of: Of::Computer,
                            ..
                        }
                    ))
            );
        }
    });
    assert!(
        observed,
        "the generator must exercise a change that still counts"
    );
}

/// Without any row the page says that it's reading only while a computer is waited for.
#[test]
fn a_page_whose_computers_cannot_be_read_does_not_say_that_it_reads() {
    let app = app(Language::English, Device::IPhone, CheckBy::FaceId);
    let empty = |notes: Vec<rules::Note>, nothing: bool| {
        let page = rules::Page {
            holders: Vec::new(),
            nothing,
            checked_at: None,
            notes: notes.into(),
            said: Vec::new(),
            went_back: Vec::new(),
        };
        permissions::page(&page, &app).empty.map(|says| text(&says))
    };
    let silent = |i| rules::Note::Silent {
        computer: computer(i),
        since: None,
        why: None,
    };
    let awaited = |i| rules::Note::NotYetRead {
        computer: computer(i),
        since: None,
    };
    let reading = Some("Reading permissions…".to_owned());
    assert_eq!(empty(Vec::new(), false), reading);
    assert_eq!(empty(vec![silent(0), awaited(1)], false), reading);
    assert_eq!(empty(vec![silent(0), silent(1)], false), None);
    assert_eq!(
        empty(Vec::new(), true),
        Some("Nothing is allowed without asking.".to_owned())
    );
}

/// Nothing that a computer could still add to is called empty, in any language, and the sentence stands there once.
#[test]
fn a_computer_that_is_still_starting_is_named_in_place_of_an_empty_list() {
    for language in Language::ALL {
        let app = app(language, Device::IPhone, CheckBy::FaceId);
        let starting = |i, takes_long| rules::Note::StillStarting {
            computer: computer(i),
            takes_long,
        };
        let silent = rules::Note::Silent {
            computer: computer(3),
            since: None,
            why: None,
        };
        let page = |holders: Vec<rules::HolderRow>, notes: Vec<rules::Note>| {
            let says = permissions::page(
                &rules::Page {
                    holders,
                    nothing: false,
                    checked_at: None,
                    notes: notes.into(),
                    said: Vec::new(),
                    went_back: Vec::new(),
                },
                &app,
            );
            (says.empty, says.notes)
        };
        let note = |note: &rules::Note| permissions::note(note, &app);
        for takes_long in [false, true] {
            let (first, second) = (starting(2, takes_long), starting(0, takes_long));
            let all = vec![silent.clone(), first.clone(), second.clone()];
            let (empty, notes) = page(Vec::new(), all.clone());
            assert_eq!(empty, Some(note(&first).title));
            assert_eq!(notes, [note(&silent), note(&second)]);

            let its = cases::empty_page(all.clone().into());
            assert_eq!(
                permissions::empty_holder(&its, language),
                Some(note(&first).title)
            );
            assert_eq!(
                permissions::holder_notes(&its, &app),
                [note(&silent), note(&second)]
            );

            // With rows it's a note like any other, and so it is while the page still reads.
            let some = vec![its.holder.clone()];
            let (empty, notes) = page(some, all.clone());
            assert_eq!((empty, notes.len()), (None, 3));
            let awaited = rules::Note::NotYetRead {
                computer: computer(1),
                since: None,
            };
            let (empty, notes) = page(Vec::new(), vec![awaited, first.clone()]);
            assert_eq!(empty, page(Vec::new(), Vec::new()).0);
            assert_eq!(notes[1], note(&first));
        }
        assert_ne!(
            note(&starting(2, false)).title,
            note(&starting(2, true)).title
        );
        // Without such a computer everything is as it was.
        let its = cases::empty_page([silent.clone()].into());
        let none_here = permissions::empty_holder(&its, language);
        let none = permissions::empty_holder(&cases::empty_page([].into()), language);
        assert!(none_here.is_some() && none.is_some() && none != none_here);
        assert_eq!(permissions::holder_notes(&its, &app), [note(&silent)]);
    }
}

#[test]
fn a_computer_that_was_silent_keeps_its_name() {
    random_rows(|row, says| {
        for place in row
            .places
            .iter()
            .filter(|p| matches!(p.seen, rules::Seen::NotSince(_)))
        {
            assert!(app_lines(&says).any(|line| text(line).contains("Not checked")
                && line.pieces.iter().any(|p| matches!(p, Piece::Name { id: Some(id), .. } if id == place.computer.key.as_str()))));
        }
    });
}

#[test]
fn a_pending_copy_elsewhere_is_not_reported_as_allowed() {
    let app = app(Language::English, Device::Computer, CheckBy::Password);
    let around = permissions::Around {
        app: &app,
        several_computers: true,
        now: NOW,
    };
    let mut row = plain(
        rules::Effect::Allowed,
        vec![place(0, rules::PlaceState::Allowed)],
    );
    row.elsewhere.push(rules::Elsewhere {
        computer: rules::WhichComputer {
            name: Some("island".into()),
            paired: None,
            short_id: "ef5".into(),
        },
        state: rules::AllowedState::Pending,
        why: rules::NotHere::NotPaired,
    });
    assert!(app_lines(&permissions::row(&row, &around)).any(|line| {
        let line = text(line);
        line.contains("island") && line.contains("Status unavailable") && !line.contains("allowed")
    }));
    row.elsewhere[0].state = rules::AllowedState::Active;
    assert!(app_lines(&permissions::row(&row, &around)).any(|line| {
        let line = text(line);
        line.contains("island") && line.contains("Also allowed, as far as the other computers know")
    }));
}

#[test]
fn expiry_changes_only_at_the_moment_and_names_use_visible_pieces() {
    let app = app(Language::English, Device::Computer, CheckBy::Password);
    let mut row = plain(
        rules::Effect::Allowed,
        vec![place(0, rules::PlaceState::Allowed)],
    );
    Arc::make_mut(&mut row.places[0].computer).name = "A\nB\u{200b}".into();
    row.ends.at = Some(NOW);
    let before = permissions::row(
        &row,
        &permissions::Around {
            app: &app,
            several_computers: false,
            now: NOW - 1,
        },
    );
    assert_eq!(before.changes_at, Some(NOW));
    assert!(app_lines(&before).any(|line| line.pieces.iter().any(
        |piece| matches!(piece, Piece::Name { text, of: Of::Computer, .. } if text == "A B · a12")
    )));
    assert!(
        app_lines(&before).any(|line| line.pieces.contains(&Piece::Time {
            at: NOW,
            form: sentences::TimeForm::Moment
        }))
    );
    let after = permissions::row(
        &row,
        &permissions::Around {
            app: &app,
            several_computers: false,
            now: NOW,
        },
    );
    assert_eq!(after.changes_at, None);
    assert!(app_lines(&after).any(|line| text(line) == "Its time is over"));
    for (age, changes) in [
        (0, 60_000),
        (60_000, 120_000),
        (3_600_000, 7_200_000),
        (86_400_000, 172_800_000),
    ] {
        assert_eq!(
            permissions::checked(NOW, NOW + age, Language::English).changes_at,
            Some(NOW + changes)
        );
    }
}
