//! How much work a page is. The work is counted, because a time would be another one on every computer.

use automations_page::*;
use chrono::Utc;

use crate::zones::HOUR;

const MANY: usize = 2_000;

fn many() -> Vec<Automation> {
    (0..MANY)
        .map(|key| {
            let computer = ["studio", "attic", "laptop"][key % 3];
            // A name that comes at another place than its key, and often twice.
            let name = format!("Watch {}", key * 7_919 % 1_500);
            Automation {
                kind: Some(Kind {
                    id: format!("kind {}", key % 40).into(),
                    title: Some(format!("Kind {}", key % 40).into()),
                    line: Some("Watches".into()),
                }),
                purpose: Some("Wakes the owner.".into()),
                values: vec!["Zoë".into(), "five minutes".into()],
                next_run_at: Some(key as i64 * HOUR),
                runs_once: key % 40 < 20,
                needs: (key % 4 == 0).then_some(Need::Key),
                ..Automation::new(key.to_string(), name, computer, Stands::On)
            }
        })
        .collect()
}

#[test]
fn two_thousand_are_sorted_and_folded_once() {
    let all = Automations::new(many());
    let made = all.work();
    // The names of the automations, the kinds and the computers.
    assert_eq!(made.folded, (MANY + 40 + 3) as u64);
    // 2000 times the 11 steps in which it can be halved, and the few kinds and computers.
    assert!(made.compared < 24_000, "{made:?}");
    assert_eq!(made.looked_at, 0);

    let asked = Asked::default();
    for hour in 0..10 {
        let before = all.work();
        assert!(matches!(
            all.page(&asked, hour * HOUR, &Utc),
            Shown::Page(_)
        ));
        let after = all.work();
        assert_eq!(after.folded, before.folded);
        assert_eq!(after.looked_at - before.looked_at, MANY as u64);
        // Only the rows under NEEDS YOU, which are few when they're folded.
        assert!(after.compared - before.compared < 100, "{after:?}");
    }
    let before = all.work();
    all.kind_page("kind 3", &asked, 0, &Utc).unwrap();
    all.paused_page(&asked);
    let after = all.work();
    assert_eq!(
        (after.folded, after.compared),
        (before.folded, before.compared)
    );

    // The first search folds what a search reads: the purpose and two values. The next ones fold what was typed and nothing else.
    let search = |typed: &str| {
        let before = all.work();
        let asked = Asked {
            typed: typed.into(),
            ..Asked::default()
        };
        let Shown::Found(found) = all.page(&asked, 0, &Utc) else {
            panic!("something was typed")
        };
        let after = all.work();
        assert_eq!(after.compared, before.compared);
        assert_eq!(after.looked_at - before.looked_at, MANY as u64);
        (found.rows.len(), after.folded - before.folded)
    };
    assert_eq!(search("z"), (MANY, 3 * MANY as u64 + 1));
    assert_eq!(search("zo"), (MANY, 1));
    assert_eq!(search("zoe five"), (MANY, 1));
    assert_eq!(search("nowhere"), (0, 1));
}

/// Nothing of it grows faster than the list, and nothing is too deep or too large.
#[test]
fn a_very_long_list_of_equal_names_is_arranged_too() {
    let list: Vec<_> = (0..50_000)
        .map(|key| Automation {
            needs: Some(Need::Approval),
            ..Automation::new(format!("{key:05}"), "", "", Stands::On)
        })
        .collect();
    let all = Automations::new(list);
    let Shown::Page(page) = all.page(&Asked::default(), 0, &Utc) else {
        panic!("nothing was typed")
    };
    assert_eq!((page.needs.len(), page.running.len()), (50_000, 50_000));
    let keys = page.running.iter().map(|row| match row {
        RunRow::One { key } => key.clone(),
        RunRow::Kind { .. } => panic!("none has a kind"),
    });
    assert!(keys.is_sorted());
}
