//! A translator reads these pages without the app: every rendered message in file order, with representative values.

mod source;

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
};

use fluent_syntax::ast;
use sentences::{Filling, Kind, Language, Of, Piece, Sentence, TimeForm, Wanted};

use crate::{parts::unnamed, w};

use source::{Hints, Pick, Used};

const AT: i64 = 1_800_000_000_000;
const UNTIL: i64 = 30_000;
const AMOUNT: u64 = 40_000_000;
const RESERVED: u64 = 50_000_000;

#[test]
fn the_words_read_as_recorded_for_each_complete_language() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let words = root.join("words");
    let pages = root.join("tests/words");
    let update = std::env::var_os("UPDATE").is_some_and(|value| value == "1");
    if update {
        fs::create_dir_all(&pages).unwrap();
    }
    let mut expected = BTreeSet::new();
    for language in Language::ALL {
        if !w::TABLE.entries().any(|entry| entry.has(language)) {
            continue;
        }
        let filename = format!("{}.txt", language.tag());
        let path = pages.join(&filename);
        let page = page(&words, language);
        if update {
            fs::write(&path, &page).unwrap();
        }
        let before = fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{}: {error}; run with UPDATE=1", path.display()));
        let changed_at = before
            .lines()
            .zip(page.lines())
            .position(|(one, two)| one != two)
            .unwrap_or_else(|| before.lines().count().min(page.lines().count()));
        assert!(
            before == page,
            "{} differs at line {}; write it with UPDATE=1 and read the diff",
            path.display(),
            changed_at + 1
        );
        expected.insert(filename);
    }
    assert_eq!(
        expected,
        filenames(&pages),
        "missing or stale reference pages"
    );
}

fn filenames(path: &Path) -> BTreeSet<String> {
    fs::read_dir(path)
        .unwrap()
        .map(|one| one.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".txt"))
        .collect()
}

fn areas(path: &Path) -> Vec<PathBuf> {
    let mut areas: Vec<_> = fs::read_dir(path)
        .unwrap()
        .map(|one| one.unwrap().path())
        .filter(|one| one.is_dir() && !one.ends_with("terms"))
        .collect();
    areas.sort();
    areas
}

fn page(root: &Path, language: Language) -> String {
    let filename = format!("{}.ftl", language.tag());
    let mut out = format!(
        "Approval words — {}\nValues are examples; bracketed times stand for the app’s clock display.\n",
        language.tag()
    );
    let mut terms_seen = BTreeSet::new();
    let mut keys = BTreeSet::new();
    for area in areas(root) {
        let name = area.file_name().unwrap().to_str().unwrap();
        let path = area.join(&filename);
        let file =
            fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        for item in source::parse(&file).body {
            if let ast::Entry::Message(message) = item {
                let key = format!("{name}/{}", message.id.name);
                assert!(keys.insert(key.clone()), "duplicate message {key}");
                let used = write_message(&mut out, &key, &message, language);
                terms_seen.extend(used);
            }
        }
    }
    assert_eq!(
        keys,
        w::TABLE.entries().map(|one| one.key().to_owned()).collect(),
        "the reference must cover the whole approval table"
    );
    let terms = root.join("terms").join(&filename);
    let local = terms.is_file().then(|| fs::read_to_string(terms).unwrap());
    let shared = root
        .join("../../sentences-build/words/terms")
        .join(&filename);
    let shared = fs::read_to_string(shared).unwrap();
    // Keep checking the check-method terms here now that other pages can use them too.
    let moved = source::parse(&shared).body.into_iter().filter(|item| {
        matches!(item, ast::Entry::Term(term) if matches!(term.id.name, "check-method" | "check-method-first"))
    });
    let local = local
        .as_deref()
        .map(source::parse)
        .into_iter()
        .flat_map(|file| file.body);
    source::unused_terms(&mut out, local.chain(moved), &terms_seen);
    out
}

fn write_message(
    out: &mut String,
    key: &str,
    message: &ast::Message<&str>,
    language: Language,
) -> BTreeSet<source::TermUse> {
    let entry = w::TABLE
        .find(key)
        .unwrap_or_else(|| panic!("no compiled message for {key}"));
    let compiled = entry.message(language).unwrap();
    assert_eq!(
        compiled.language, language,
        "{key} fell back to another language"
    );
    let wants = entry.wants();
    let mut hints = Hints::default();
    for pattern in source::patterns(message) {
        hints.read(pattern);
    }
    let examples: Vec<_> = wants
        .iter()
        .map(|want| examples(key, want, &hints, language))
        .collect();
    let mut seen_lines = BTreeSet::new();
    let mut terms_seen = BTreeSet::new();
    writeln!(out, "\n{key}").unwrap();
    each(&examples, &mut Vec::new(), &mut |examples| {
        let values = examples
            .iter()
            .map(|one| one.filling.clone())
            .collect::<Vec<_>>();
        let named = wants
            .iter()
            .zip(examples)
            .map(|(want, example)| (want.name, example.pick))
            .collect::<BTreeMap<_, _>>();
        let mut used = Used::default();
        for pattern in source::patterns(message) {
            used.read(pattern, language, &named);
        }
        let labels = wants
            .iter()
            .zip(examples)
            .filter(|(want, _)| used.values.contains(want.name))
            .map(|(want, example)| format!("${}={}", want.name, example.label))
            .collect::<Vec<_>>()
            .join(", ");
        let said = compiled
            .say(&values)
            .unwrap_or_else(|| panic!("{key} has a gap for {labels}"));
        let with_labels = |text| {
            if labels.is_empty() {
                format!("  {text}")
            } else {
                format!("  {labels} → {text}")
            }
        };
        let mut line = with_labels(draw(&said.says));
        for (attribute, sentence) in [
            ("short", said.short),
            ("help", said.help),
            ("alone", compiled.alone(&values).map(|(words, _)| words)),
        ] {
            if let Some(sentence) = sentence {
                write!(line, "\n    .{attribute}: {}", draw(&sentence)).unwrap();
            }
        }
        if seen_lines.insert(line.clone()) {
            writeln!(out, "{line}").unwrap();
        }
        terms_seen.extend(used.terms);
    });
    terms_seen
}

fn each<'a>(
    remaining: &'a [Vec<Example<'a>>],
    before: &mut Vec<&'a Example<'a>>,
    visit: &mut impl FnMut(&[&Example<'a>]),
) {
    match remaining.split_first() {
        Some((next, rest)) => {
            for example in next {
                before.push(example);
                each(rest, before, visit);
                before.pop();
            }
        }
        None => visit(before),
    }
}

struct Example<'a> {
    label: String,
    pick: Pick<'a>,
    filling: Option<Filling>,
}

impl<'a> Example<'a> {
    fn new(label: impl Into<String>, pick: Pick<'a>, filling: Filling) -> Self {
        Self {
            label: label.into(),
            pick,
            filling: Some(filling),
        }
    }
}

fn examples<'a>(
    key: &str,
    want: &Wanted<&'a str>,
    hints: &Hints<'_>,
    language: Language,
) -> Vec<Example<'a>> {
    let variable = want.name;
    let named =
        |text, of| Example::new(text, Pick::Present, Filling::name(text, of, None).unwrap());
    let number =
        |count: u64| Example::new(count.to_string(), Pick::Count(count), Filling::count(count));
    let fixed = |label, filling| Example::new(label, Pick::Present, filling);
    let mut list = match &want.kind {
        Kind::Choice(words) => words
            .iter()
            .map(|word| Example::new(*word, Pick::Word(word), Filling::choice(word)))
            .collect(),
        Kind::Choices(words) => words
            .iter()
            .enumerate()
            .map(|(at, word)| Example::new(*word, Pick::Word(word), Filling::choices(vec![at], 1)))
            .collect(),
        Kind::Count => hints
            .counts(variable, language)
            .into_iter()
            .map(number)
            .collect(),
        Kind::Countdown => vec![fixed("30 s", Filling::countdown(UNTIL))],
        Kind::Time => vec![fixed("14:05", Filling::time(AT))],
        Kind::Place => vec![
            Example::new("[here]", Pick::Here, Filling::place(sentences::Where::Here)),
            named("studio", Of::Computer),
        ],
        Kind::Any if matches!(variable, "count" | "minimum" | "maximum") => hints
            .counts(variable, language)
            .into_iter()
            .map(number)
            .collect(),
        _ => vec![example(key, variable, language)],
    };
    if hints.unnamed.contains(variable) {
        list.insert(0, Example::new("[unnamed]", Pick::Unnamed, unnamed()));
    }
    if want.is_optional {
        list.insert(
            0,
            Example {
                label: "[missing]".to_owned(),
                pick: Pick::Missing,
                filling: None,
            },
        );
    }
    list
}

fn example(key: &str, variable: &str, language: Language) -> Example<'static> {
    let named =
        |text, of| Example::new(text, Pick::Present, Filling::name(text, of, None).unwrap());
    let quoted = |text| {
        Example::new(
            text,
            Pick::Present,
            Filling::quote(language, text, None).unwrap(),
        )
    };
    let own = |text: &str| {
        Example::new(
            text,
            Pick::Present,
            Filling::words(Sentence {
                language,
                pieces: vec![Piece::Words(text.to_owned())],
            }),
        )
    };
    let money = |nanos| {
        Example::new(
            dollars(nanos),
            Pick::Present,
            Filling::money(nanos, "USD").unwrap(),
        )
    };
    match (key, variable) {
        (_, "amount") => money(AMOUNT),
        (_, "reserved") => money(RESERVED),
        (_, "time") => Example::new("14:05", Pick::Present, Filling::time(AT)),
        (_, "home") => named("studio", Of::Computer),
        (_, "fonso" | "who") => named("Juniper", Of::Fonso),
        (_, "program" | "requester") => named("Backup Helper", Of::Program),
        (_, "part") => named("Browser and Computer Use", Of::Module),
        ("approval/quick_project", "project") | ("signed/holder_project", "project") => {
            quoted("Orchard Photos")
        }
        (_, "project") => named("Orchard Photos", Of::Project),
        (_, "version") if key.starts_with("signed/") => {
            Example::new("4", Pick::Count(4), Filling::count(4))
        }
        ("approval/comparison_rest_quoted", "version") => quoted("2.1 Beta"),
        (_, "version") => named("2.1.0", Of::Address),
        ("signed/wants_login_quoted_site", "site") => quoted("Local Site"),
        (_, "site") => named("harbour.example", Of::Address),
        ("signed/key_header", "name") => quoted("X-API-Key"),
        ("signed/key_query", "name") => quoted("api_key"),
        ("signed/key_json", "name") => quoted("/auth/key"),
        ("signed/key_basic", "name") => quoted("build"),
        (_, "name")
            if key.starts_with("signed/access_list_all")
                || key.starts_with("signed/access_read_all") =>
        {
            quoted("Work Logins")
        }
        (_, "name")
            if key.starts_with("signed/access_list_one")
                || key.starts_with("signed/access_read_one") =>
        {
            quoted("Harbour token")
        }
        (_, "name") => quoted("Harbour"),
        (_, "account") => named("Work Mail", Of::Other),
        (_, "thing") => named("Photo Library", Of::Other),
        (_, "noun") => own("mailbox"),
        (_, "choices") => Example::new(
            "Inbox + Work + 3 more",
            Pick::Present,
            Filling::first_quotes(language, ["Inbox", "Work"], 3).unwrap(),
        ),
        (_, "computers") => Example::new(
            "studio + laptop",
            Pick::Present,
            Filling::names(language, ["studio", "laptop"], Of::Computer).unwrap(),
        ),
        (_, "methods") => Example::new(
            "GET + POST",
            Pick::Present,
            Filling::names(language, ["GET", "POST"], Of::Other).unwrap(),
        ),
        (_, "flow") => quoted("Daily Briefing"),
        (_, "secret") => quoted("Harbour token"),
        (_, "login") => quoted("Harbour"),
        (_, "package") => quoted("Harbour Reporter"),
        (_, "host") => quoted("build.example"),
        (_, "user") => quoted("build"),
        (_, "section") => quoted("Accounts"),
        (_, "choice") => quoted("Allow once"),
        (_, "output") => quoted("one 10-second video"),
        ("settings/changed_wrote", "text") => quoted("Set the limit to 5"),
        ("approval/approval_worker_title", "text") => quoted("Sort my photos"),
        (_, "text") => quoted("Harbour Studio"),
        (_, "programming_language") => named("TypeScript", Of::Other),
        (_, "cost") => own("Cost: USD 0.04"),
        (_, "place") => own("on studio"),
        (_, "reason") => own("The request has expired."),
        (_, "first") => own("Allow"),
        (_, "second") => own("For a day"),
        (_, "label") => own("Details"),
        _ => named("Harbour Studio", Of::Other),
    }
}

fn dollars(nanos: u64) -> String {
    let mut rest = format!("{:09}", nanos % 1_000_000_000);
    while rest.len() > 2 && rest.ends_with('0') {
        rest.pop();
    }
    format!("USD {}.{rest}", nanos / 1_000_000_000)
}

fn draw(sentence: &Sentence) -> String {
    let mut out = String::new();
    for piece in &sentence.pieces {
        match piece {
            Piece::Money { nanos, currency } if currency == "USD" => out.push_str(&dollars(*nanos)),
            Piece::Countdown { until: UNTIL } => out.push_str("⟨30 s⟩"),
            Piece::Time {
                at: AT,
                form: TimeForm::Moment,
            } => out.push_str("⟨14:05⟩"),
            _ => out.push_str(&sentences::text(&Sentence {
                language: sentence.language,
                pieces: vec![piece.clone()],
            })),
        }
    }
    out
}
