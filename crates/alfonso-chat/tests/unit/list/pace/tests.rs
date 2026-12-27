//! Each test plays a screen: a list of entries that changes, and a clock that
//! calls the pace when it asks to be called.

use super::*;
use occipital_chat_list::{Answer, Held, Kind, State, View};

#[derive(Clone, Debug)]
struct Row {
    id: String,
    words: Option<String>,
    thinking: bool,
    writing: bool,
    person: bool,
}

/// A text that is being written.
fn open(id: &str, words: &str) -> Row {
    Row {
        id: id.into(),
        words: Some(words.into()),
        thinking: false,
        writing: true,
        person: false,
    }
}

/// A finished text.
fn done(id: &str, words: &str) -> Row {
    Row {
        writing: false,
        ..open(id, words)
    }
}

fn thought(row: Row) -> Row {
    Row {
        thinking: true,
        ..row
    }
}

/// A call, or anything else that appears as a whole. It may still be written.
fn call(id: &str) -> Row {
    Row {
        words: None,
        ..open(id, "")
    }
}

fn person(id: &str) -> Row {
    Row {
        words: None,
        person: true,
        ..done(id, "")
    }
}

/// What a screen shows of a row: `None` for all of it.
type Shown = (String, Option<usize>);

struct Screen {
    pace: Pace,
    rows: Vec<Row>,
    now: Instant,
    /// Every wait the pace asked for.
    waits: Vec<Duration>,
}

impl Screen {
    /// A screen that begins to show a chat holding `rows`, up to its end.
    fn open(rows: Vec<Row>) -> Self {
        let mut screen = Self {
            pace: Pace::new(),
            rows: Vec::new(),
            now: Instant::now(),
            waits: Vec::new(),
        };
        screen.show(rows);
        screen
    }

    fn observe(&mut self, rows: Vec<Row>, at_end: bool) {
        self.rows = rows;
        let entries = self.rows.iter().map(|row| Listed {
            id: &row.id,
            words: row.words.as_deref(),
            thinking: row.thinking,
            writing: row.writing,
            person: row.person,
        });
        self.pace.observe(entries, at_end, self.now);
    }

    /// The list becomes `rows`. Nothing that is shown and still in the list goes
    /// away or gets shorter, unless a text no longer begins with what it showed.
    fn show(&mut self, rows: Vec<Row>) {
        let before = self.shown();
        let words: HashMap<String, Option<String>> = self
            .rows
            .iter()
            .map(|row| (row.id.clone(), row.words.clone()))
            .collect();
        self.observe(rows, true);
        let after: HashMap<String, Option<usize>> = self.shown().into_iter().collect();
        for (id, shown) in before {
            let Some(row) = self.rows.iter().find(|row| row.id == id) else {
                continue;
            };
            let is_shown = after.get(&id);
            let is_shown = is_shown.unwrap_or_else(|| panic!("{id} went away"));
            let shown = shown.map(|shown| &words[&id].as_deref().unwrap()[..shown]);
            match (shown, is_shown) {
                (_, None) => {}
                (Some(shown), Some(at)) => {
                    assert!(row.words.as_deref().unwrap()[..*at].starts_with(shown));
                }
                (None, Some(_)) => panic!("{id} was whole"),
            }
        }
    }

    /// Cuts the list at the front, as an app does.
    fn shown(&self) -> Vec<Shown> {
        let Some(front) = self.pace.front() else {
            let rows = self.rows.iter();
            return rows.map(|row| (row.id.clone(), None)).collect();
        };
        let at = self.rows.iter().position(|row| row.id == front.id);
        let at = at.expect("the front stands in the list");
        let mut shown = Vec::new();
        for (n, row) in self.rows.iter().enumerate() {
            if n == at {
                assert!(!row.person);
                let words = row.words.as_deref().expect("the front stands in a text");
                assert!(words.is_char_boundary(front.shown));
                shown.push((row.id.clone(), Some(front.shown)));
            } else if n < at || row.person {
                shown.push((row.id.clone(), None));
            }
        }
        shown
    }

    /// The names of what is shown, with the shown words of the front's entry.
    fn sees(&self) -> Vec<String> {
        let words = |id: &str| {
            let row = self.rows.iter().find(|row| row.id == id).unwrap();
            row.words.clone().unwrap()
        };
        let shown = self.shown().into_iter();
        shown
            .map(|(id, shown)| match shown {
                Some(shown) => format!("{id}: {}", &words(&id)[..shown]),
                None => id,
            })
            .collect()
    }

    /// One step, `after` the present. It says rightly what it changed.
    fn step(&mut self, after: Duration) -> Moved {
        self.now += after;
        let before = self.shown();
        let moved = self.pace.step(self.now);
        let after = self.shown();
        match moved {
            Moved::No => assert_eq!(before, after),
            Moved::Within => {
                let ids = |shown: &[Shown]| -> Vec<String> {
                    shown.iter().map(|(id, _)| id.clone()).collect()
                };
                assert_eq!(ids(&before), ids(&after));
                assert_ne!(before, after);
            }
            Moved::On => assert_ne!(before, after),
        }
        let after: HashMap<String, Option<usize>> = after.into_iter().collect();
        for (id, before) in before {
            let after = after[&id].unwrap_or(usize::MAX);
            assert!(after >= before.unwrap_or(usize::MAX), "{id} got shorter");
        }
        moved
    }

    /// Goes on by `seconds`, stepping whenever the pace asks for it. If it asks
    /// for nothing, everything is shown up to a text that is being written.
    fn play(&mut self, seconds: f64) {
        let end = self.now + Duration::from_secs_f64(seconds);
        let mut steps = 0;
        while let Some(due) = self.pace.due_in(self.now) {
            if self.now + due > end {
                break;
            }
            self.waits.push(due);
            self.step(due);
            steps += 1;
            assert!(steps < 100_000, "the pace never rests");
        }
        if self.pace.due_in(self.now).is_none()
            && let Some(front) = self.pace.front()
        {
            let row = self.rows.iter().find(|row| row.id == front.id);
            assert!(row.unwrap().writing, "a finished text holds up the rest");
        }
        self.now = end;
    }
}

/// An open chat at its end, in which a text with these words just began.
fn began(words: &str) -> Screen {
    let mut screen = Screen::open(vec![person("p")]);
    screen.show(vec![person("p"), open("a", words)]);
    screen
}

fn grow(screen: &mut Screen, words: &str) {
    let mut rows = screen.rows.clone();
    rows.last_mut().unwrap().words = Some(words.into());
    screen.show(rows);
}

/// All within half a second and the drain.
const GOAL: f64 = 0.651;

// What is before the front at once.

#[test]
fn a_chat_that_opens_shows_whole_also_what_is_being_written() {
    let rows = vec![
        person("p"),
        thought(done("t", "Let me see.")),
        call("c"),
        open("a", "Half a wo"),
        person("waits"),
    ];
    let whole = ["p", "t", "c", "a: Half a wo", "waits"];
    let mut screen = Screen::open(rows.clone());
    assert_eq!(screen.sees(), whole);
    assert_eq!(screen.pace.due_in(screen.now), None);

    // Before anything was read, a list doesn't reach the chat's end.
    screen.pace = Pace::new();
    screen.observe(Vec::new(), false);
    screen.observe(rows, true);
    assert_eq!(screen.sees(), whole);
}

#[test]
fn a_screen_that_comes_to_the_end_shows_it_whole() {
    let mut screen = began("Some words that nobody waits for ");
    screen.observe(vec![person("p")], false);
    let rows = vec![person("p"), done("a", "All of it."), open("b", "And more ")];
    screen.observe(rows, true);
    assert_eq!(screen.sees(), ["p", "a", "b: And more "]);
}

#[test]
fn what_is_paged_in_shows_whole() {
    let mut screen = began("New words come in here ");
    // Also an entry that nobody ever said is finished.
    let mut rows = vec![done("older", "Long ago."), open("old", "And this ")];
    rows.extend(screen.rows.clone());
    screen.show(rows);
    assert_eq!(screen.sees(), ["older", "old", "p", "a: "]);
}

/// Before the reply to the person's first message in sight, nothing is before
/// the front, only that message behind it.
#[test]
fn what_is_paged_in_above_the_persons_message_shows_whole() {
    let mut screen = Screen::open(Vec::new());
    screen.show(vec![person("asks")]);
    let old = "An answer from yesterday, read with an older page.";
    screen.show(vec![done("old", old), person("asks")]);
    assert_eq!(screen.sees(), ["old", "asks"]);
    // The reply still begins from nothing.
    let reply = open("reply", "It is being written ");
    screen.show(vec![done("old", old), person("asks"), reply]);
    assert_eq!(screen.sees(), ["old", "asks", "reply: "]);
}

#[test]
fn a_text_begins_from_nothing_in_front_of_the_reader() {
    let mut screen = began("The box holds a cat. ");
    assert_eq!(screen.sees(), ["p", "a: "]);
    screen.play(2.);
    assert_eq!(screen.sees(), ["p", "a: The box holds a cat. "]);

    // Also the first one of an empty chat, and one that comes in one piece.
    let mut screen = Screen::open(Vec::new());
    screen.show(vec![done("a", "Good morning.")]);
    assert_eq!(screen.sees(), ["a: "]);
    screen.play(0.151);
    assert_eq!(screen.sees(), ["a"]);
    assert_eq!(screen.pace.front(), None);
}

/// The front has nothing before it that is still in the list: this is another
/// part of the chat, or another chat.
#[test]
fn a_list_with_nothing_in_common_shows_whole() {
    let mut screen = Screen::open(vec![person("p"), done("a", "Words.")]);
    let rows = vec![person("q"), done("b", "Other words."), open("c", "And ")];
    screen.show(rows);
    assert_eq!(screen.sees(), ["q", "b", "c: And "]);
}

#[test]
fn everything_shows_after_nobody_looked() {
    let mut screen = began("");
    screen.show(vec![
        person("p"),
        done("a", "Plenty of words came while nobody was looking."),
        call("c"),
        open("b", "And then th"),
    ]);
    screen.step(Duration::from_millis(16));
    assert_eq!(screen.step(Duration::from_millis(501)), Moved::On);
    assert_eq!(screen.sees(), ["p", "a", "c", "b: And then th"]);
}

/// Nobody has to step while nothing waits, so that time is no absence.
#[test]
fn a_rest_in_the_stream_isnt_an_absence() {
    let mut screen = began("Hello wor");
    screen.play(3.);
    assert_eq!(screen.sees(), ["p", "a: Hello "]);
    grow(&mut screen, "Hello world, and then a good many more words ");
    screen.step(Duration::from_millis(16));
    assert_eq!(screen.sees(), ["p", "a: Hello "]);
}

// The front.

#[test]
fn nothing_behind_the_front_is_shown_but_the_persons_messages() {
    let mut screen = began("The first text. ");
    let rows = |a| {
        vec![
            person("p"),
            a,
            call("c"),
            person("waits"),
            open("b", "The second text. "),
        ]
    };
    screen.show(rows(open("a", "The first text. ")));
    assert_eq!(screen.sees(), ["p", "a: ", "waits"]);
    // It stays in a text that is being written, with all of it shown.
    screen.play(3.);
    assert_eq!(screen.sees(), ["p", "a: The first text. ", "waits"]);
    screen.show(rows(done("a", "The first text. ")));
    assert_eq!(screen.sees(), ["p", "a", "c", "waits", "b: "]);
    screen.play(2.);
    assert_eq!(
        screen.sees(),
        ["p", "a", "c", "waits", "b: The second text. "]
    );
}

#[test]
fn what_has_no_words_is_passed_at_once() {
    let mut screen = Screen::open(vec![person("p")]);
    screen.show(vec![person("p"), call("c"), done("empty", ""), call("d")]);
    assert_eq!(screen.sees(), ["p", "c", "empty", "d"]);
    assert_eq!(screen.pace.front(), None);
    // But a text that has no words yet will get some.
    let mut rows = screen.rows.clone();
    rows.extend([open("a", ""), call("e")]);
    screen.show(rows);
    assert_eq!(screen.sees(), ["p", "c", "empty", "d", "a: "]);
    assert_eq!(screen.pace.due_in(screen.now), None);
}

/// A message that waits stands below everything, so what comes next comes in
/// above it.
#[test]
fn a_text_begins_above_a_message_that_waits() {
    let mut screen = Screen::open(vec![person("p"), person("waits")]);
    screen.show(vec![person("p"), open("a", "The box "), person("waits")]);
    assert_eq!(screen.sees(), ["p", "a: ", "waits"]);
}

#[test]
fn the_front_never_goes_back() {
    let mut screen = began("The box holds a cat and a dog. ");
    screen.play(0.1);
    let shown = screen.pace.front().unwrap().shown;
    assert!(shown > 0 && shown < 20, "{shown}");
    let words = screen.rows[1].words.clone().unwrap();

    // What comes in before it is shown, also a text.
    let late = done("late", "A word before.");
    screen.show(vec![person("p"), late, open("a", &words)]);
    assert_eq!(screen.pace.front().unwrap().shown, shown);
    assert_eq!(screen.sees()[1], "late");

    // Another end of the same beginning goes on from there.
    let other = format!("{}and nothing else. ", &words[..shown]);
    grow(&mut screen, &other);
    assert_eq!(screen.pace.front().unwrap().shown, shown);

    // Another beginning shows whole, and what comes after it is paced.
    let another = open("a", "Another answer. ");
    let rows = vec![person("p"), done("late", "A word before."), another];
    screen.observe(rows, true);
    assert_eq!(screen.sees()[2], "a: Another answer. ");
    grow(&mut screen, "Another answer. With more ");
    assert_eq!(screen.sees()[2], "a: Another answer. ");

    // What it passed stays whole, though it is written again.
    screen.show(vec![person("p"), done("a", "Another answer. ")]);
    screen.show(vec![person("p"), open("a", "Another answer. With more ")]);
    assert_eq!(screen.sees(), ["p", "a"]);
}

#[test]
fn a_withdrawn_front_stands_at_the_end_of_the_one_before() {
    let before = [person("p"), done("a", "Before."), call("c")];
    let with = |more: &[Row]| [&before[..], more].concat();
    let mut screen = Screen::open(before.to_vec());
    screen.show(with(&[
        open("b", "An attempt that fails "),
        open("d", "x "),
    ]));
    screen.play(0.1);
    screen.show(with(&[open("e", "The next attempt ")]));
    assert_eq!(screen.sees(), ["p", "a", "c", "e: "]);

    // Also if the one before goes with it, and when it stood at the end.
    screen.show(vec![person("p"), before[1].clone(), open("f", "Again ")]);
    assert_eq!(screen.sees(), ["p", "a", "f: "]);
    screen.show(vec![person("p"), before[1].clone()]);
    assert_eq!(screen.pace.front(), None);
    screen.show(vec![person("p"), open("g", "And again ")]);
    assert_eq!(screen.sees(), ["p", "g: "]);
}

#[test]
fn a_step_says_whether_more_than_one_row_changed() {
    let mut screen = began("Two words and more ");
    let due = screen.pace.due_in(screen.now).unwrap();
    assert_eq!(screen.step(due / 2), Moved::No);
    assert_eq!(screen.step(due), Moved::Within);
    screen.show(vec![
        person("p"),
        done("a", "Two words and more "),
        call("c"),
    ]);
    assert_eq!(screen.step(DRAIN), Moved::On);
    assert_eq!(screen.sees(), ["p", "a", "c"]);
}

// How fast it goes.

#[test]
fn a_finished_text_drains_evenly() {
    let long = "word ".repeat(60) + "end";
    let mut screen = began("");
    screen.pace.gap = GAP_MAX;
    screen.show(vec![person("p"), done("a", &long), call("c")]);
    screen.play(0.075);
    // It is on its way there, not one jump at the end.
    let half = screen.pace.front().unwrap().shown;
    assert!(half > long.len() / 4 && half < long.len() * 3 / 4, "{half}");
    screen.play(0.076);
    assert_eq!(screen.sees(), ["p", "a", "c"]);
}

#[test]
fn what_waits_behind_is_shown_within_half_a_second_and_in_steps() {
    let words = "Some words of a middling length, forty of them. ";
    let names: Vec<String> = (0..12).map(|n| format!("t{n}")).collect();
    let mut rows = vec![person("p")];
    let mut screen = Screen::open(rows.clone());
    for name in &names {
        rows.extend([done(name, words), call(&format!("{name} call"))]);
    }
    rows.push(open("last", "It goes on "));
    screen.show(rows);
    let mut on = 0;
    let end = screen.now + BACKLOG_SPAN;
    while let Some(due) = screen.pace.due_in(screen.now) {
        if screen.now + due > end {
            break;
        }
        on += usize::from(screen.step(due) == Moved::On);
    }
    let front = screen.pace.front().unwrap();
    assert_eq!(front.id, "last");
    assert!(on > 8, "it jumped over most: {on}");
}

/// Something that waits behind a text that is being written makes it go faster.
#[test]
fn what_waits_behind_counts_into_the_backlog() {
    let words = "A few words that wait here for their turn ";
    let shown = |behind: Option<Row>| {
        let mut screen = began("");
        screen.pace.gap = GAP_MAX;
        let mut rows = vec![person("p"), open("a", words)];
        rows.extend(behind);
        screen.show(rows);
        screen.play(0.3);
        screen.pace.front().unwrap().shown
    };
    // 41 characters over a second, or with three more over half a second.
    assert_eq!(&words[..shown(None)], "A few ");
    let shown = shown(Some(done("b", "Ok.")));
    assert_eq!(&words[..shown], "A few words that ");

    // However long it waits there, the words before it come at a pace.
    let mut screen = began("");
    let rows = |a| vec![person("p"), a, done("b", words)];
    screen.show(rows(open("a", "")));
    screen.play(2.);
    screen.show(rows(open("a", words)));
    screen.step(Duration::from_millis(16));
    assert!(screen.pace.front().unwrap().shown < words.len() / 2);
    screen.show(rows(done("a", words)));
    screen.step(Duration::from_millis(16));
    assert!(screen.pace.front().unwrap().shown < words.len() / 2);
}

#[test]
fn finished_thinking_shows_at_once_when_text_stands_below_it() {
    let words = "Thinking about this for a while now, and lon";
    let thinking = |more: &[Row]| {
        let rows = [person("p"), thought(done("t", words))];
        [&rows[..], more].concat()
    };
    let mut screen = began("");
    // Neither a message that waits nor a call nor an empty text is said.
    for behind in [person("waits"), call("c"), open("a", "")] {
        screen.show(thinking(&[behind]));
        assert_ne!(screen.pace.due_in(screen.now), Some(Duration::ZERO));
    }
    screen.show(thinking(&[open("a", "Answer ")]));
    assert_eq!(screen.pace.due_in(screen.now), Some(Duration::ZERO));
    assert_eq!(screen.step(Duration::ZERO), Moved::On);
    assert_eq!(screen.sees(), ["p", "t", "a: "]);
}

#[test]
fn a_batch_shows_word_by_word_over_the_expected_gap() {
    let words = "The quick brown fox jumps over the lazy dog again and again ";
    let mut screen = began(words);
    // 60 characters over 0.3 s: "The " takes 4 of them.
    let due = screen.pace.due_in(screen.now).unwrap();
    assert!(due > Duration::from_millis(15) && due < Duration::from_millis(25));
    for turn in 1.. {
        screen.play(0.01);
        let shown = screen.pace.front().unwrap().shown;
        assert!(shown == 0 || words[..shown].ends_with(' '), "{shown}");
        match turn {
            10 => assert!(shown > 0 && shown < words.len() / 2),
            30 => assert!(shown > words.len() / 2),
            _ => assert!(turn < 200, "it never shows whole"),
        }
        if shown == words.len() {
            break;
        }
    }
}

#[test]
fn the_last_word_waits_for_its_space_or_for_the_end() {
    let mut screen = began("Checking the range [0, 5).");
    screen.play(2.);
    assert_eq!(screen.sees(), ["p", "a: Checking the range "]);
    screen.show(vec![person("p"), done("a", "Checking the range [0, 5).")]);
    screen.play(0.151);
    assert_eq!(screen.sees(), ["p", "a"]);
}

#[test]
fn a_long_run_without_a_space_shows_anyway() {
    let words = "/a/very/long/path/without/a/space/in/it";
    let mut screen = began(words);
    screen.play(1.);
    let shown = screen.pace.front().unwrap().shown;
    assert_eq!(shown, words.len() - (UNBROKEN - 1));
    let mut screen = began(&words[..UNBROKEN - 1]);
    screen.play(1.);
    assert_eq!(screen.pace.front().unwrap().shown, 0);
}

#[test]
fn a_link_shows_whole() {
    let words = "See [the docs](https://example.com/a) for more ";
    let from = words.find('[').unwrap();
    let to = words.find(')').unwrap() + 1;
    for end in from + 1..to {
        assert_eq!(next_stop(&words[..end], from, false), None, "{end}");
    }
    assert_eq!(next_stop(words, from, false), Some(to));
    let mut screen = began(&words[..to - 1]);
    screen.play(2.);
    assert_eq!(screen.sees(), ["p", "a: See "]);
    grow(&mut screen, words);
    screen.play(2.);
    assert_eq!(screen.pace.front().unwrap().shown, words.len());

    // A chat that opened in the middle of a link shows its rest in one piece.
    let mut screen = Screen::open(vec![open("a", &words[..from + 6])]);
    grow(&mut screen, &words[..to - 1]);
    screen.play(2.);
    assert_eq!(screen.pace.front().unwrap().shown, from + 6);
    assert_eq!(next_stop(words, from + 6, false), Some(to));

    // Brackets that begin no link hold back nothing.
    for words in ["an [aside] here ", "[\n  1,\n  2 ", "- [ ] to do "] {
        let mut screen = began(words);
        screen.play(2.);
        assert_eq!(screen.pace.front().unwrap().shown, words.len());
    }
    let endless = format!("[{} ", "x".repeat(LABEL_MAX + 1));
    assert!(next_stop(&endless, 0, false).is_some());
    let endless = format!("[x]({} ", "x".repeat(ADDRESS_MAX + 1));
    assert!(next_stop(&endless, 0, false).is_some());
}

#[test]
fn the_expected_gap_follows_the_batches() {
    let mut screen = began("a ");
    screen.now += Duration::from_secs(1);
    grow(&mut screen, "a b ");
    let gap = 0.7 * FIRST_GAP + 0.3 * 1.0;
    assert!((screen.pace.gap - gap).abs() < 1e-6);
    screen.now += Duration::from_millis(10);
    grow(&mut screen, "a b c ");
    let gap = 0.7 * gap + 0.3 * GAP_MIN;
    assert!((screen.pace.gap - gap).abs() < 1e-6);
}

#[test]
fn much_that_waits_catches_up() {
    let words = "word ".repeat(200);
    let mut screen = began("");
    screen.pace.gap = GAP_MAX;
    grow(&mut screen, &words);
    screen.play(0.5);
    let left = words.len() - screen.pace.front().unwrap().shown;
    assert!(left < BACKLOG, "{left} wait");
}

/// The time to the next step counts from the last one. If it began anew with
/// each batch, a slow word would never show while batches come.
#[test]
fn batches_dont_put_off_a_step() {
    let mut words = String::from("Extraordinarily l");
    let mut screen = began(&words);
    for _ in 0..8 {
        screen.play(0.05);
        words.push('o');
        grow(&mut screen, &words);
    }
    assert_eq!(screen.sees(), ["p", "a: Extraordinarily "]);
}

#[test]
fn open_signs_are_closed_at_the_front() {
    let front = |shown| Front { id: "a", shown };
    let words = "It is **very important** to know";
    assert_eq!(front("It is **very ".len()).draw(words), "It is **very** ");
    // Other words than the pace was told of are cut where a character ends.
    assert_eq!(front(2).draw("日本"), "");
    assert_eq!(front(9).draw("日本"), "日本");
}

// Nothing depends on how much there is.

/// The same words come in below a short chat and a long one, and at the end of
/// a short text and a long one. The pace asks for the same steps at the same
/// times.
#[test]
fn waits_dont_depend_on_the_length_of_the_chat_or_the_text() {
    let play = |entries: usize, said: usize| {
        let mut rows: Vec<Row> = (0..entries)
            .map(|n| done(&format!("e{n}"), "Said before."))
            .collect();
        let said = "word ".repeat(said);
        rows.push(open("a", &said));
        let mut screen = Screen::open(rows);
        let mut shown = Vec::new();
        for batch in 1..=10 {
            let more = "some more words [here](//example.org) ".repeat(batch);
            grow(&mut screen, &(said.clone() + &more));
            screen.play(0.1);
            shown.push(screen.pace.front().unwrap().shown - said.len());
        }
        screen.play(5.);
        assert_eq!(screen.pace.front().unwrap().shown, said.len() + 380);
        (screen.waits, shown)
    };
    let (waits, shown) = play(1, 1);
    assert!(waits.len() > 20 && waits.len() < 200, "{}", waits.len());
    assert_eq!(play(3000, 1), (waits.clone(), shown.clone()));
    assert_eq!(play(1, 20_000), (waits, shown));
}

// Everything together. [`Screen::show`] and [`Screen::step`] check after every
// change that nothing shown goes away.

/// What the pace is told of a held list.
fn listed(held: &Held) -> Vec<Row> {
    let runs = held.runs(View::Full);
    let entries = runs.iter().flat_map(|run| &run.entries);
    entries
        .map(|entry| Row {
            id: entry.id.clone(),
            words: matches!(entry.kind, Kind::Passage | Kind::Thinking)
                .then(|| entry.text().unwrap_or_default().into()),
            thinking: entry.kind == Kind::Thinking,
            writing: entry.state == State::Writing,
            person: matches!(entry.kind, Kind::Person | Kind::HandOff | Kind::AskAnswer),
        })
        .collect()
}

fn recorded(name: &str) -> serde_json::Value {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/");
    serde_json::from_slice(&std::fs::read(format!("{folder}{name}.json")).unwrap()).unwrap()
}

fn answer(value: &serde_json::Value) -> Answer {
    serde_json::from_value(value.clone()).unwrap()
}

/// Recorded chats, one of each program that runs a Fonso, taken in as an app
/// does. No text comes in before the front, so all of them come at the pace.
#[test]
fn recorded_chats_end_whole() {
    let (mut begun, mut paced) = (0, 0);
    for name in [
        "anthropic",
        "antigravity",
        "claude-code",
        "gemini",
        "openai-chat",
        "openai-responses",
        "openai-responses-no-summary",
        "opencode2",
        "pi",
    ] {
        let chat = recorded(&format!("chat-list-played-draft-6/{name}"));
        // Slow and fast, and with no time at all between two notices.
        for pause in [0.3, 0.1, 0.01, 0.] {
            let mut held = Held::new();
            held.opened(&answer(&chat["opened"]));
            let mut screen = Screen::open(listed(&held));
            for notice in chat["notices"].as_array().unwrap() {
                held.noticed(&answer(notice));
                let rows = listed(&held);
                let texts = rows.iter().filter(|row| row.words.is_some());
                assert!(texts.filter(|row| row.writing).count() < 2, "{name}");
                let new: Vec<String> = rows
                    .iter()
                    .filter(|row| row.words.as_deref().is_some_and(|words| !words.is_empty()))
                    .filter(|row| screen.rows.iter().all(|held| held.id != row.id))
                    .map(|row| row.id.clone())
                    .collect();
                screen.show(rows);
                // Before the front, a new text would appear whole and push down
                // what the reader sees.
                for (id, shown) in screen.shown() {
                    let whole = shown.is_none() && new.contains(&id);
                    assert!(!whole, "{name}: {id} came in before the front");
                }
                begun += new.len();
                paced += usize::from(screen.pace.due_in(screen.now).is_some());
                screen.play(pause);
            }
            screen.play(GOAL);
            assert_eq!(screen.pace.front(), None, "{name}");
        }
    }
    assert!(begun > 40 && paced >= begun, "{begun} {paced}");
}

/// A chat with every kind of entry shows whole when it opens. If its entries
/// come in one by one, each in one piece, none is held up for long, and a
/// message that waits stands there from the beginning.
#[test]
fn every_kind_of_entry_gets_past_the_front() {
    let mut held = Held::new();
    held.opened(&answer(&recorded("chat-list-draft-6/every-kind")));
    let rows = listed(&held);
    assert_eq!(rows.len(), 18);
    assert_eq!(Screen::open(rows.clone()).pace.front(), None);

    let waits = recorded("chat-list-draft-6/waiting");
    let waits = person(waits["entries"][0]["id"].as_str().unwrap());
    for pause in [0.2, 0.05, 0.] {
        let mut screen = Screen::open(vec![waits.clone()]);
        for count in 1..=rows.len() {
            screen.show([&rows[..count], std::slice::from_ref(&waits)].concat());
            assert_eq!(screen.sees().last(), Some(&waits.id));
            screen.play(pause);
        }
        screen.play(GOAL);
        assert_eq!(screen.pace.front(), None);
    }
}

/// Changes at random, with words of several bytes and pieces of links. After
/// each pause of half a second and the drain, nothing waits but behind a text
/// that is being written.
#[test]
fn any_order_of_changes_keeps_the_rules() {
    const PIECES: [&str; 9] = [
        "word ",
        "häl",
        "ften ",
        "日本語の文章",
        "👩‍🚀 ",
        "[a",
        "](b",
        ") ",
        "\n",
    ];
    let mut random = 7u64;
    let mut pick = |n: usize| {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
        (random >> 33) as usize % n
    };
    let mut behind = 0;
    for _ in 0..400 {
        // The first entry is never withdrawn, so that the list stays the same.
        let mut rows = vec![person("first")];
        let mut screen = Screen::open(rows.clone());
        for n in 0..60 {
            for _ in 0..=pick(3) {
                let at = pick(rows.len());
                match pick(9) {
                    0..=2 => {
                        let id = format!("r{n} {}", rows.len());
                        let new = match pick(6) {
                            0 => person(&id),
                            1 => call(&id),
                            2 => done(&id, "It came in one piece."),
                            3 => thought(open(&id, "")),
                            _ => open(&id, ""),
                        };
                        // Most come at the end, some before others.
                        let at = if pick(4) == 0 { at + 1 } else { rows.len() };
                        if rows.iter().all(|row| row.id != new.id) {
                            rows.insert(at, new);
                        }
                    }
                    3 if at > 0 => drop(rows.remove(at)),
                    4 | 5 => rows[at].writing = false,
                    _ => {
                        if let Some(row) = rows.iter_mut().rev().find(|row| row.writing)
                            && let Some(words) = &mut row.words
                        {
                            *words += PIECES[pick(PIECES.len())];
                        }
                    }
                }
            }
            screen.show(rows.clone());
            behind += usize::from(screen.pace.texts.len() > 1);
            if pick(10) > 0 {
                screen.play(pick(200) as f64 / 1000.);
                continue;
            }
            screen.play(GOAL);
            if let Some(front) = screen.pace.front() {
                let row = rows.iter().find(|row| row.id == front.id);
                assert!(row.unwrap().writing, "{} waits too long", front.id);
            }
        }
        rows.iter_mut().for_each(|row| row.writing = false);
        screen.show(rows);
        screen.play(GOAL);
        assert_eq!(screen.pace.front(), None);
        assert_eq!(screen.pace.due_in(screen.now), None);
    }
    assert!(behind > 1000, "little ever waited: {behind}");
}

#[test]
fn a_revealed_words_space_belongs_outside_its_temporary_marks() {
    assert_eq!(closed("**Implementing stream "), "**Implementing stream** ");
    assert_eq!(closed("*one **two\n"), "*one **two***\n");
    assert_eq!(closed("~~old\u{a0}"), "~~old~~\u{a0}");
    assert_eq!(closed("**done**  "), "**done**  ");
    assert_eq!(closed("`code "), "`code `");
}

#[test]
fn spans_left_open_close_for_display() {
    assert_eq!(closed("This is **bold te"), "This is **bold te**");
    assert_eq!(closed("an *ital"), "an *ital*");
    assert_eq!(closed("a ~~gone"), "a ~~gone~~");
    assert_eq!(closed("run `cargo te"), "run `cargo te`");
    assert_eq!(closed("**bold and *both"), "**bold and *both***");
    // Closed spans, bullets and spaced stars stay as written.
    assert_eq!(closed("**done** and `ok`"), "**done** and `ok`");
    assert_eq!(closed("* a bullet"), "* a bullet");
    assert_eq!(closed("2 * 3 is six"), "2 * 3 is six");
    // Markers inside code are not formatting.
    assert_eq!(closed("`a*b` then **x"), "`a*b` then **x**");
    // Inside an open fence nothing is closed.
    assert_eq!(closed("```rust\nlet x = **y"), "```rust\nlet x = **y");
}
