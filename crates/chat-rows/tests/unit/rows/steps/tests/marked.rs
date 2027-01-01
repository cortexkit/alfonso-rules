use super::*;
use limits::{call, reply, work};

fn calls(ids: &[&str]) -> Item {
    work(ids.iter().map(|id| call(id, true)).collect())
}

fn take(bench: &mut Bench, items: Vec<Item>) -> Vec<ChangeSet> {
    let touched = bench.take(items, &|_| false);
    bench.changes(&touched).unwrap()
}

fn quiet() -> Bench {
    let mut bench = Bench::new([Level::Activity.view()]);
    bench.set(0, ViewChange::Working(false)).unwrap();
    take(&mut bench, vec![calls(&["old", "last"])]);
    bench
}

#[test]
fn resuming_adds_below_the_shut_line_until_an_answer_folds_the_new_work() {
    for silent_turns in [0, 2] {
        let mut bench = quiet();
        let line = "run:old";
        let mut ids = vec!["old", "last"];
        let mut after = line;
        let no_jump = |changes: &ChangeSet| {
            assert!(changes.changes.iter().all(|change| match change {
                Change::Remove { .. } => false,
                Change::Put { row, .. } | Change::Replace { row } => &*row.key != line,
            }));
        };
        for id in ["one", "two", "three"].into_iter().take(silent_turns + 1) {
            let starts = bench.set_changes(0, ViewChange::Working(true)).unwrap();
            no_jump(&starts);
            ids.push(id);
            let changes = take(&mut bench, vec![calls(&ids)]);
            no_jump(&changes[0]);
            assert!(changes[0].changes.iter().any(|change| matches!(change,
                Change::Put { row, after: Some(before), was: None }
                    if &*row.key == id && &**before == after && row.stretch.is_none()
            )));
            after = id;
            if ids.len() < 3 + silent_turns {
                bench.set(0, ViewChange::Working(false)).unwrap();
            }
        }
        let view = &bench.views[0].view;
        assert_eq!(&*view.row_of(&bench.parts, "last").unwrap().key, line);
        assert_eq!(&*view.row_of(&bench.parts, "one").unwrap().key, "one");
        let changes = take(&mut bench, vec![calls(&ids), reply("said", "Done.")]);
        let replaced = changes[0].changes.iter().filter(|change| matches!(change,
            Change::Replace { row } if &*row.key == line && matches!(row.what, What::Line { open: false, .. })
        ));
        assert_eq!(replaced.count(), 1);
        let removed = changes[0].changes.iter().filter_map(|change| match change {
            Change::Remove { key } => Some(&**key),
            _ => None,
        });
        assert_eq!(
            removed.collect::<std::collections::BTreeSet<_>>(),
            ids[2..].iter().copied().collect()
        );
    }
}

#[test]
fn a_step_that_comes_as_the_turn_begins_stands_below_the_line() {
    let mut bench = quiet();
    bench.works_from_now(true);
    let changes = take(&mut bench, vec![calls(&["old", "last", "new"])]);
    assert!(
        changes[0].changes.iter().all(|change| match change {
            Change::Put { .. } => true,
            Change::Replace { row } => matches!(row.what, What::End),
            Change::Remove { .. } => false,
        }),
        "only the room under the last row changes"
    );
    let view = &bench.views[0].view;
    assert_eq!(&*view.row_of(&bench.parts, "last").unwrap().key, "run:old");
    assert_eq!(&*view.row_of(&bench.parts, "new").unwrap().key, "new");
}

#[test]
fn a_mark_follows_the_line_up_and_falls_back_to_surviving_folded_parts() {
    let mut bench = quiet();
    bench.set(0, ViewChange::Working(true)).unwrap();
    take(&mut bench, vec![calls(&["old", "last", "tail"])]);
    let changes = take(&mut bench, vec![calls(&["older", "old", "last", "tail"])]);
    assert_eq!(
        goes_on(&changes[0]),
        [("run:older".into(), "run:old".into())]
    );

    let memory = bench.views[0].view.memory();
    let touched = bench.take(vec![calls(&["older", "replacement", "tail"])], &|_| false);
    bench.update(&touched).unwrap();
    let view = &bench.views[0].view;
    assert_eq!(
        &*view.row_of(&bench.parts, "older").unwrap().key,
        "run:older"
    );
    assert_eq!(
        &*view.row_of(&bench.parts, "replacement").unwrap().key,
        "replacement"
    );
    let get = |view: &View| view.rows().cloned().collect::<Vec<_>>();
    let mut anew = View::new(Level::Activity.view(), crate::Language::English);
    anew.set(&bench.parts, ViewChange::Remembers(memory));
    anew.set(&bench.parts, ViewChange::Working(true));
    assert_eq!(get(&anew), get(view));

    take(&mut bench, vec![calls(&["replacement", "tail"])]);
    assert!(matches!(
        bench.views[0].view.rows().next().unwrap().what,
        What::Line { open: true, .. }
    ));
}

#[test]
fn pressing_a_marked_line_chooses_for_the_whole_stretch() {
    let mut bench = quiet();
    bench.set(0, ViewChange::Working(true)).unwrap();
    take(&mut bench, vec![calls(&["old", "last", "tail"])]);
    let key: Arc<str> = "run:old".into();
    bench
        .set(
            0,
            ViewChange::Opened {
                key: key.clone(),
                open: true,
            },
        )
        .unwrap();
    let row = bench.views[0].view.row_of(&bench.parts, "last").unwrap();
    assert_eq!(row.stretch.as_ref(), Some(&key));
    bench
        .set(
            0,
            ViewChange::Opened {
                key: key.clone(),
                open: false,
            },
        )
        .unwrap();
    let row = bench.views[0].view.row_of(&bench.parts, "tail").unwrap();
    assert_eq!(row.key, key);
    bench
        .set(0, ViewChange::Forgotten(vec![key.clone()]))
        .unwrap();
    let row = bench.views[0].view.row_of(&bench.parts, "tail").unwrap();
    assert_eq!(row.stretch.as_ref(), Some(&key));
}

#[test]
fn the_line_counts_only_the_folded_calls() {
    let mut bench = quiet();
    bench.set(0, ViewChange::Working(true)).unwrap();
    let Entry::Call(mut extra) = call("tail", true) else {
        unreachable!()
    };
    extra.failed = true;
    extra.end = 700_000;
    extra.tokens = Some(crate::context::TokenCount {
        tokens: 200,
        estimated: false,
    });
    let mut entries = vec![call("old", true), call("last", true), Entry::Call(extra)];
    take(&mut bench, vec![work(entries.clone())]);

    let summary = |bench: &Bench| {
        let view = &bench.views[0].view;
        let What::Line {
            summary,
            open: false,
        } = &view.rows().next().unwrap().what
        else {
            panic!("the line stays shut")
        };
        summary.clone()
    };
    let before = summary(&bench);
    assert_eq!(before.failed, 0);
    assert_eq!(before.long, None);
    assert_eq!(before.tokens, None);

    let Entry::Call(last) = &mut entries[1] else {
        unreachable!()
    };
    last.failed = true;
    take(&mut bench, vec![work(entries.clone())]);
    assert_eq!(summary(&bench).failed, 1);

    take(&mut bench, vec![work(entries), reply("said", "Done.")]);
    let after = summary(&bench);
    assert_eq!(after.failed, 2);
    assert_eq!(after.long, Some((1_000, 700_000)));
    assert_eq!(after.tokens.unwrap().tokens, 200);
}

#[test]
fn changing_settings_discards_the_mark_even_if_stretches_still_collapse() {
    let mut bench = quiet();
    bench.set(0, ViewChange::Working(true)).unwrap();
    take(&mut bench, vec![calls(&["old", "last", "tail"])]);
    let mut settings = Level::Activity.view();
    settings.time = !settings.time;
    bench.set(0, ViewChange::Level(settings)).unwrap();
    let row = bench.views[0].view.row_of(&bench.parts, "last").unwrap();
    assert_eq!(row.stretch.as_deref(), Some("run:old"));
}
