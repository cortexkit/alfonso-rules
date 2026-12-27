use super::*;

use crate::Language;
use crate::rows::items::Entry as RowEntry;

#[test]
fn language_changes_redraw_without_moving_the_reader_or_closing_a_stretch() {
    let mut bench = Bench::of(vec![
        person("earlier", 1, "Look in the file."),
        call("read", 2, "read", json!({"path":"/code/layout.rs"})),
        call("worker", 3, "work", json!({"action":"run"})),
        reply("anchor", 4, "I found the cause."),
        person("later", 5, "Thanks."),
    ]);
    bench.checks = false;
    let mut settings = Level::Everything.view();
    settings.stretches = crate::chat_levels::Stretches::Collapsed;
    let mut view = steps::View::new(settings, Language::English);
    let parts = bench.making.parts();
    let mut list = steps::List::default();
    list.apply(view.set(parts, ViewChange::Working(false)));
    let stretch = view
        .rows()
        .find(|row| matches!(row.what, steps::What::Line { .. }))
        .unwrap()
        .key
        .clone();
    list.apply(view.set(
        parts,
        ViewChange::Opened {
            key: stretch.clone(),
            open: true,
        },
    ));

    let ids = |list: &steps::List| {
        list.rows()
            .iter()
            .map(|held| held.name.clone())
            .collect::<Vec<_>>()
    };
    let anchor = list
        .rows()
        .iter()
        .find(|held| held.name.starts_with("anchor:"))
        .unwrap()
        .name
        .clone();
    let anchored_at = list.named(&anchor).unwrap();
    assert!(anchored_at > 0 && anchored_at + 1 < list.rows().len());
    let original_ids = ids(&list);
    let original_revisions: Vec<_> = list.rows().iter().map(|row| row.revision).collect();
    let original_words = worded(&list);
    assert!(original_words.len() > 1);

    let measurements: HashMap<_, _> = list
        .rows()
        .iter()
        .enumerate()
        .map(|(at, held)| {
            let (language, name) = held.drawing_key();
            ((language, name.to_owned()), at + 10)
        })
        .collect();
    // As soon as a real translation ships, exercise it; until then the
    // German request tests language identity under the English fallback.
    let language = Language::ALL
        .into_iter()
        .find(|language| *language != Language::English && chat_words::has(*language))
        .unwrap_or(Language::German);
    bench.setting.language = language;
    assert_eq!(bench.set().messages, 5);
    let applied = list.apply(view.set(bench.making.parts(), ViewChange::Language(language)));
    assert!(!applied.order);
    assert_eq!(ids(&list), original_ids);
    assert_eq!(list.named(&anchor), Some(anchored_at));
    assert_eq!(view.chosen().get(&stretch), Some(&true));
    assert!(matches!(
        list.row(&stretch).unwrap().row.what,
        steps::What::Line { open: true, .. }
    ));
    for (held, before) in list.rows().iter().zip(original_revisions) {
        assert!(held.revision > before);
        let (language, name) = held.drawing_key();
        assert!(!measurements.contains_key(&(language, name.to_owned())));
    }
    if chat_words::has(language) {
        let translated = worded(&list);
        assert_eq!(translated.len(), original_words.len());
        for (now, before) in translated.iter().zip(&original_words) {
            assert_ne!(now, before);
        }
    }

    bench.setting.language = Language::English;
    assert_eq!(bench.set().messages, 5);
    list.apply(view.set(
        bench.making.parts(),
        ViewChange::Language(Language::English),
    ));
    assert_eq!(ids(&list), original_ids);
    assert_eq!(list.named(&anchor), Some(anchored_at));
    for held in list.rows() {
        let (language, name) = held.drawing_key();
        assert!(measurements.contains_key(&(language, name.to_owned())));
    }
}

fn worded(list: &steps::List) -> Vec<String> {
    let mut phrases = Vec::new();
    for held in list.rows() {
        match &held.row.what {
            steps::What::Line { summary, .. } => phrases.extend(summary.phrases.clone()),
            steps::What::Entry(entry) => {
                // A standalone file name is the person's data, not app wording.
                if let RowEntry::Call(call) = &**entry
                    && !call.cut_middle
                {
                    phrases.push(call.title.clone());
                }
            }
            _ => {}
        }
    }
    phrases
}
