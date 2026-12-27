//! A chat that changed its harness and came back, read as an app reads it: its
//! end first, then page after page up to its beginning, over both changes.

use super::*;

/// One view: what was asked of the chat and what came, in the order that the
/// set's README gives.
type Told = Vec<Asked>;

#[derive(serde::Deserialize)]
struct Asked {
    params: Value,
    answer: Answer,
}

const FILES: [(&str, &str); 3] = [
    ("before", fixture!("chat-list-switched-v2/1-before.json")),
    (
        "switched",
        fixture!("chat-list-switched-v2/2-switched.json"),
    ),
    ("back", fixture!("chat-list-switched-v2/3-back.json")),
];

fn each(mut check: impl FnMut(&str, View, &Told)) {
    for (name, json) in FILES {
        let told: HashMap<String, Told> = serde_json::from_str(json).unwrap();
        for (view, said) in [(View::Full, "full"), (View::Simple, "simple")] {
            check(name, view, &told[said]);
        }
    }
}

fn opened(view: View, answer: &Answer) -> Bench {
    let mut bench = Bench::new();
    bench.view = view;
    assert_eq!(bench.held.opened(answer), Taken::Done);
    bench.draw();
    bench
}

fn read(bench: &mut Bench, answer: &Answer) {
    let openings = bench.held.openings();
    assert_eq!(bench.held.read(answer, openings), Taken::Done);
    bench.draw();
}

/// The runs held, each as its entries' ids.
fn runs(bench: &Bench) -> Vec<Vec<String>> {
    let runs = bench.held.runs(bench.view).into_iter();
    let ids = runs.map(|run| run.entries.iter().map(|entry| entry.id.clone()).collect());
    ids.collect()
}

fn keys(bench: &Bench) -> Vec<String> {
    let parts = bench.making.parts().iter();
    parts.map(|part| part.key.to_string()).collect()
}

#[test]
fn page_by_page_the_chat_is_the_one_read_whole() {
    each(|name, view, told| {
        let whole = told.iter().find(|one| one.params["count"] == 200);
        let whole = opened(view, &whole.unwrap().answer);
        let mut paged = opened(view, &told[0].answer);
        let pages = told.iter().filter(|one| one.params.get("before").is_some());
        let mut pages_read = 0;
        for page in pages {
            read(&mut paged, &page.answer);
            pages_read += 1;
            assert_eq!(runs(&paged).len(), 1, "{name}, {view:?}: a hole");
        }
        assert!(pages_read > 0, "{name}, {view:?}: read in pages");
        assert_eq!(runs(&paged), runs(&whole), "{name}, {view:?}");
        let rows = keys(&paged);
        assert_eq!(rows, keys(&whole), "{name}, {view:?}");
        let mut once = rows.clone();
        once.sort();
        once.dedup();
        assert_eq!(once.len(), rows.len(), "{name}, {view:?}: a row twice");
    });
}

/// The chat's beginning, jumped to from its end, keeps its distance from the
/// end until what is between them is read.
#[test]
fn a_jump_to_the_beginning_keeps_what_is_missing_between() {
    let mut apart = 0;
    each(|name, view, told| {
        let mut jumped = opened(view, &told[0].answer);
        let end = runs(&jumped).pop().unwrap();
        let first = told.iter().find(|one| one.params.get("around").is_some());
        let first = first.unwrap();
        read(&mut jumped, &first.answer);
        let held = runs(&jumped);
        let whole = told.iter().find(|one| one.params["count"] == 200);
        let whole = runs(&opened(view, &whole.unwrap().answer)).pop().unwrap();
        assert_eq!(held[0][0], whole[0], "{name}, {view:?}: the beginning");
        assert_eq!(held.last().unwrap().last(), end.last(), "{name}, {view:?}");
        match held.as_slice() {
            [one] => assert_eq!(one, &whole, "{name}, {view:?}"),
            [_, last] => {
                assert_eq!(last, &end, "{name}, {view:?}");
                assert!(held.concat().len() < whole.len(), "{name}, {view:?}");
                apart += 1;
            }
            more => panic!("{name}, {view:?}: {} runs", more.len()),
        }
    });
    assert!(apart > 0, "the recorded chats are longer than two pages");
}
