//! Every automation is exactly where the rules put it, in many lists by chance.
//!
//! What the rules say is written here a second time, plainly and for one automation at a time, and compared with the page.

use std::collections::{BTreeMap, BTreeSet};

use automations_page::*;

use crate::{
    random::{self, Chance},
    zones,
};

fn fits(its: &Automation, asked: &Asked) -> bool {
    let fonso = its.fonso.as_ref();
    let workspace = fonso.and_then(|fonso| fonso.workspace.clone());
    its.reaches_everyone
        || (asked.fonsos.is_empty() || fonso.is_some_and(|fonso| asked.fonsos.contains(&fonso.id)))
            && (asked.workspaces.is_empty()
                || workspace.is_some_and(|id| asked.workspaces.contains(&id)))
}

fn needs(its: &Automation) -> Option<Need> {
    if its.held_by_review {
        return None;
    }
    match its.stands {
        Stands::Paused => None,
        Stands::Off(need) => Some(need),
        Stands::On | Stands::Unknown => match (its.needs, its.last_run) {
            (Some(need), _) => Some(need),
            (None, Some(LastRun { failed: true, .. })) => Some(Need::RunFailed),
            _ => None,
        },
    }
}

fn is_on(its: &Automation) -> bool {
    matches!(its.stands, Stands::On | Stands::Unknown)
}

fn kind(its: &Automation) -> Option<String> {
    let id = its.kind.as_ref()?.id.to_string();
    (!id.is_empty()).then_some(id)
}

/// The kind in whose rows it's counted.
fn folds(its: &Automation) -> Option<String> {
    kind(its).filter(|_| its.stands != Stands::Unknown)
}

fn urgency(need: Need) -> usize {
    match need {
        Need::Approval | Need::UpdateApproval | Need::Key | Need::SignIn => 0,
        Need::RunFailed | Need::Decision => 1,
        Need::StoppedByComputer | Need::StoppedByMove => 2,
    }
}

fn is_far(at: i64) -> bool {
    at == i64::MIN || at == i64::MAX
}

fn once(its: &Automation) -> Option<i64> {
    its.next_run_at.filter(|at| its.runs_once && !is_far(*at))
}

/// By what equal names are ordered. The four computers of these lists stand in this order.
fn place(its: &Automation) -> (String, String, usize, Key) {
    let name = its.name.as_str();
    let computers = ["", "Attic", "attic", "studio"];
    let computer = computers
        .iter()
        .position(|one| *one == its.computer.as_str());
    (
        random::compared(name).to_owned(),
        name.to_owned(),
        computer.unwrap(),
        its.key.clone(),
    )
}

fn by_name<'a>(all: impl Iterator<Item = &'a Automation>) -> Vec<Key> {
    let mut all: Vec<_> = all.map(place).collect();
    all.sort();
    all.into_iter().map(|(.., key)| key).collect()
}

fn check_page(all: &[Automation], asked: &Asked, page: &Page, now: i64) {
    let shown: Vec<&Automation> = all.iter().filter(|its| fits(its, asked)).collect();
    let on = || shown.iter().copied().filter(|its| is_on(its));
    let of = |id: &str| on().filter(|its| folds(its).as_deref() == Some(id)).count() as u64;

    // Nothing is lost: each is in one of these numbers.
    let waiting: Vec<_> = shown
        .iter()
        .filter_map(|its| Some((*its, needs(its)?)))
        .collect();
    let off = waiting.iter().filter(|(its, _)| !is_on(its)).count();
    let running: u64 = (page.running.iter())
        .map(|row| match row {
            RunRow::Kind { count, .. } => *count,
            RunRow::One { .. } => 1,
        })
        .sum();
    assert_eq!(running, on().count() as u64);
    let left = page.left_out;
    assert_eq!(left.search, 0);
    assert_eq!(
        all.len() as u64,
        running + off as u64 + page.paused + left.filter + left.review
    );
    assert_eq!(left.filter, (all.len() - shown.len()) as u64);
    assert_eq!(page.is_empty, all.is_empty());
    let paused = shown.iter().filter(|its| its.stands == Stands::Paused);
    assert_eq!(page.paused, paused.count() as u64);

    // NEEDS YOU: each in its own row or in the count of its kind, and never in both.
    let mut groups: BTreeMap<(String, Need), Vec<&Automation>> = BTreeMap::new();
    for (its, need) in &waiting {
        if let Some(kind) = folds(its) {
            groups.entry((kind, *need)).or_default().push(its);
        }
    }
    let is_folded = |its: &Automation, need: Need| {
        folds(its).is_some_and(|kind| groups[&(kind, need)].len() > 2)
    };
    let single: BTreeSet<_> = (waiting.iter())
        .filter(|(its, need)| !is_folded(its, *need))
        .map(|(its, need)| (its.key.clone(), *need))
        .collect();
    let mut ones = Vec::new();
    let mut several = BTreeSet::new();
    for row in &page.needs {
        match row {
            NeedRow::One { key, need } => ones.push((key.clone(), *need)),
            NeedRow::Several {
                kind,
                need,
                count,
                of: whole,
                ..
            } => {
                let group = &groups[&(kind.to_string(), *need)];
                assert_eq!(*count, group.len() as u64);
                assert!(*count > 2 && several.insert((kind.to_string(), *need)));
                let expected = group.iter().all(|its| is_on(its)).then(|| of(kind));
                assert_eq!(*whole, expected);
                assert!(whole.is_none_or(|whole| whole >= *count));
            }
        }
    }
    assert_eq!(ones.len(), single.len());
    assert_eq!(ones.iter().cloned().collect::<BTreeSet<_>>(), single);
    assert_eq!(
        several.len(),
        groups.values().filter(|group| group.len() > 2).count()
    );
    let find = |key: &Key| shown.iter().copied().find(|its| its.key == *key).unwrap();
    let places: Vec<_> = (page.needs.iter())
        .map(|row| match row {
            NeedRow::One { key, need } => (
                urgency(*need),
                random::compared(find(key).name.as_str()).to_owned(),
            ),
            NeedRow::Several { title, need, .. } => (urgency(*need), title.as_str().to_lowercase()),
        })
        .collect();
    assert!(places.is_sorted(), "{places:?}");
    for urgent in 0..3 {
        let these = ones.iter().filter(|(_, need)| urgency(*need) == urgent);
        let these: Vec<Key> = these.map(|(key, _)| key.clone()).collect();
        assert_eq!(these, by_name(these.iter().map(find)));
    }

    // RUNNING: the large kinds, then the others by name.
    let singles = on().filter(|its| folds(its).is_none_or(|kind| of(&kind) == 1));
    let rows: Vec<Key> = (page.running.iter())
        .skip_while(|row| matches!(row, RunRow::Kind { .. }))
        .map(|row| match row {
            RunRow::One { key } => key.clone(),
            RunRow::Kind { .. } => panic!("a kind below a single one"),
        })
        .collect();
    assert_eq!(rows, by_name(singles));
    let mut kinds = BTreeSet::new();
    let mut order = Vec::new();
    for row in &page.running {
        let RunRow::Kind {
            kind,
            title,
            says,
            count,
        } = row
        else {
            break;
        };
        assert!(*count > 1 && *count == of(kind) && kinds.insert(kind.clone()));
        order.push((std::cmp::Reverse(*count), title.as_str().to_lowercase()));
        let its: Vec<_> = on()
            .filter(|its| folds(its).as_deref() == Some(kind))
            .collect();
        let times: Option<Vec<i64>> = its.iter().map(|its| once(its)).collect();
        let next = times.and_then(|times| times.into_iter().filter(|at| *at > now).min());
        let said = match says {
            Some(KindSays::Next(when)) => Some(when.at),
            _ => None,
        };
        assert_eq!(said, next);
    }
    assert!(order.is_sorted(), "{order:?}");
    let expected: BTreeSet<_> = on().filter_map(folds).filter(|kind| of(kind) > 1).collect();
    assert_eq!(kinds.len(), expected.len());
}

fn check_kind(all: &[Automation], id: &str, asked: &Asked, page: &KindPage) {
    let whole: Vec<_> = all
        .iter()
        .filter(|its| kind(its).as_deref() == Some(id))
        .collect();
    let shown: Vec<_> = whole
        .iter()
        .copied()
        .filter(|its| fits(its, asked))
        .collect();
    let find = |key: &Key| shown.iter().copied().find(|its| its.key == *key).unwrap();
    let mut waiting: Vec<_> = (shown.iter())
        .filter_map(|its| Some((urgency(needs(its)?), place(its))))
        .collect();
    waiting.sort();
    let waiting: Vec<Key> = waiting.into_iter().map(|(_, place)| place.3).collect();
    assert_eq!(page.needs, waiting);
    let paused = shown
        .iter()
        .copied()
        .filter(|its| its.stands == Stands::Paused);
    assert_eq!(page.paused, by_name(paused));
    let others = || {
        shown
            .iter()
            .copied()
            .filter(|its| is_on(its) && needs(its).is_none())
    };
    let is_timed = shown
        .iter()
        .filter(|its| is_on(its))
        .all(|its| once(its).is_some());
    let count = match &page.others {
        Others::ByName(keys) => {
            assert!(!is_timed || keys.is_empty());
            assert_eq!(*keys, by_name(others()));
            keys.len()
        }
        Others::ByDay {
            today,
            tomorrow,
            later,
        } => {
            assert!(is_timed);
            let rows: Vec<&Due> = today.iter().chain(tomorrow).chain(later).collect();
            for due in &rows {
                assert_eq!(once(find(&due.key)), Some(due.when.at));
            }
            let places = rows.iter().map(|due| (due.when.at, place(find(&due.key))));
            assert!(places.clone().is_sorted());
            let keys: BTreeSet<Key> = rows.iter().map(|due| due.key.clone()).collect();
            assert_eq!(keys, others().map(|its| its.key.clone()).collect());
            let day =
                |rows: &[Due], day: &[Day]| rows.iter().all(|due| day.contains(&due.when.day));
            assert!(day(today, &[Day::Earlier, Day::Today]) && day(tomorrow, &[Day::Tomorrow]));
            assert!(day(later, &[Day::Later, Day::OtherYear]));
            rows.len()
        }
    };
    let placed = page.needs.len() + page.paused.len() + count;
    let left = page.left_out;
    assert_eq!(
        whole.len() as u64,
        placed as u64 + left.filter + left.review + left.search
    );
    assert_eq!(left.filter, (whole.len() - shown.len()) as u64);
}

fn the_page(all: &Automations, asked: &Asked, now: i64, zone: &zones::Clocks) -> Page {
    match all.page(asked, now, zone) {
        Shown::Page(page) => page,
        Shown::Found(_) => panic!("nothing was typed"),
    }
}

#[test]
fn every_automation_is_where_the_rules_put_it_whatever_the_order_of_the_input() {
    let mut seen = [0; 4];
    for seed in 0..3_000 {
        let mut chance = Chance::new(seed);
        let now = zones::utc(2026, 12, 30, 9, 41) + chance.below(5) as i64 * zones::DAY / 2;
        let zone = chance.of(&zones::all());
        let mut list = random::automations(&mut chance, now);
        let asked = random::asked(&mut chance);
        let all = Automations::new(list.clone());
        let page = the_page(&all, &asked, now, &zone);
        check_page(&list, &asked, &page, now);
        chance.shuffle(&mut list);
        let again = Automations::new(list.clone());
        assert_eq!(the_page(&again, &asked, now, &zone), page);

        let ids: BTreeSet<_> = list.iter().filter_map(kind).collect();
        for id in &ids {
            let page = all.kind_page(id, &asked, now, &zone).unwrap();
            check_kind(&list, id, &asked, &page);
            assert_eq!(again.kind_page(id, &asked, now, &zone).unwrap(), page);
            seen[0] += usize::from(matches!(page.others, Others::ByDay { .. }));
        }
        assert!(all.kind_page("nothing of it", &asked, now, &zone).is_none());
        let paused = all.paused_page(&asked);
        let is_paused = |its: &&Automation| its.stands == Stands::Paused;
        let hidden = list
            .iter()
            .filter(|its| is_paused(its) && !fits(its, &asked))
            .count();
        assert_eq!(
            paused.paused,
            by_name(
                list.iter()
                    .filter(|its| is_paused(its) && fits(its, &asked))
            )
        );
        assert_eq!(
            (paused.left_out.filter, paused.paused.len() as u64),
            (hidden as u64, page.paused)
        );
        assert_eq!(again.paused_page(&asked), paused);

        // A word that every one has finds every one.
        let everything = Asked {
            typed: "studio".into(),
            ..asked.clone()
        };
        let with_word: Vec<_> = (list.iter().cloned())
            .map(|mut its| {
                its.values.push("Studio".into());
                its
            })
            .collect();
        let Shown::Found(found) = Automations::new(with_word).page(&everything, now, &zone) else {
            panic!("a word was typed")
        };
        let keys: Vec<Key> = found.rows.iter().map(|row| row.key.clone()).collect();
        assert_eq!(keys, by_name(list.iter().filter(|its| fits(its, &asked))));
        assert_eq!(list.len() as u64, keys.len() as u64 + found.left_out.filter);

        seen[1] += page
            .needs
            .iter()
            .filter(|row| matches!(row, NeedRow::Several { of: Some(_), .. }))
            .count();
        seen[2] += page
            .needs
            .iter()
            .filter(|row| matches!(row, NeedRow::Several { of: None, .. }))
            .count();
        let has_next = |row: &&RunRow| {
            matches!(
                row,
                RunRow::Kind {
                    says: Some(KindSays::Next(_)),
                    ..
                }
            )
        };
        seen[3] += page.running.iter().filter(has_next).count();
    }
    assert!(
        seen.iter().all(|count| *count > 100),
        "too few of something: {seen:?}"
    );
}
