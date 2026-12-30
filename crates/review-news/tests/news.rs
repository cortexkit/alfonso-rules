//! When a question says that notes were answered or a document was replaced, and in which words.

use review_news::{File, News, Review, mark, on_none};
use sentences::{Language, text};

fn file<'a>(earlier: &'a [&'a str], last_opened: Option<&'a str>) -> File<'a> {
    File {
        artifact: "now",
        earlier,
        last_opened,
    }
}

fn review(file: Option<&'static str>, answered_at: Option<i64>) -> Review<'static> {
    Review {
        id: "rv",
        file,
        answered_at,
    }
}

/// Of a question with this one document. A single document says the same as its question.
fn news(file: &File<'_>, reviews: &[Review<'_>], seen: Option<i64>) -> (bool, bool) {
    let one = News::of_file(file, reviews, |_| seen);
    assert_eq!(one, News::of_question(&[*file], reviews, |_| seen));
    (one.answered, one.changed)
}

#[test]
fn an_answer_to_a_note_is_news_until_it_was_shown_here() {
    let plan = file(&[], Some("now"));
    let answered = [review(Some("now"), Some(50))];
    assert_eq!(news(&plan, &answered, None), (true, false));
    assert_eq!(news(&plan, &answered, Some(49)), (true, false));
    assert_eq!(news(&plan, &answered, Some(50)), (false, false));
    assert_eq!(
        news(&plan, &[review(Some("now"), None)], None),
        (false, false)
    );
}

#[test]
fn a_replaced_document_is_news_until_its_new_version_was_opened() {
    let none = [];
    assert_eq!(
        news(&file(&["old"], Some("old")), &none, None),
        (false, true)
    );
    assert_eq!(
        news(&file(&["old"], Some("now")), &none, None),
        (false, false)
    );
    // Nobody has read it here, and nothing says that somebody read it elsewhere.
    assert_eq!(news(&file(&["old"], None), &none, None), (false, false));
}

#[test]
fn notes_written_on_another_device_show_what_was_read_there() {
    let on_old = review(Some("old"), Some(50));
    assert_eq!(
        news(&file(&["old"], None), &[on_old], Some(50)),
        (false, true)
    );
    let on_new = review(Some("now"), Some(50));
    assert_eq!(
        news(&file(&["old"], None), &[on_old, on_new], Some(50)),
        (false, false)
    );
}

/// The Fonso attached a file with another name instead of the one with the notes, so the service can't say which took its place.
#[test]
fn notes_on_a_document_that_is_gone_mark_only_the_question() {
    let gone = [review(Some("another"), Some(50))];
    let plan = file(&["old"], Some("now"));
    assert_eq!(News::of_file(&plan, &gone, |_| None), News::default());
    let all = News::of_question(&[plan], &gone, |_| None);
    assert!(all.answered && all.on.is_none() && !all.changed);
    assert_eq!(on_none(&[plan], &gone, |_| None).unwrap().id, "rv");
    assert_eq!(
        News::of_question(&[plan], &gone, |_| Some(50)),
        News::default()
    );
    // They are on the other document as long as it stands there.
    let another = File {
        artifact: "another",
        ..file(&[], None)
    };
    let all = News::of_question(&[plan, another], &gone, |_| None);
    assert_eq!(all.on, Some("another"));
    assert!(on_none(&[plan, another], &gone, |_| None).is_none());
}

#[test]
fn a_review_without_a_document_marks_only_the_question() {
    let unnamed = [review(None, Some(50))];
    let plan = file(&[], None);
    assert_eq!(News::of_file(&plan, &unnamed, |_| None), News::default());
    let all = News::of_question(&[plan], &unnamed, |_| None);
    assert!(all.answered && all.on.is_none() && !all.changed);
    assert!(!News::of_question(&[plan], &unnamed, |_| Some(50)).answered);
}

#[test]
fn a_line_opens_the_version_that_the_notes_are_on() {
    let reviews = [review(Some("old"), Some(50))];
    let news = News::of_file(&file(&["old"], Some("now")), &reviews, |_| None);
    assert_eq!(news.on, Some("old"));
    let line = news.on_file("now", "Ada", Language::English).unwrap();
    assert_eq!(
        text(&line),
        "Ada answered your notes on the earlier version"
    );
}

/// To write the file anew after a change: `WRITE_NEWS_PAGES=1 cargo test -p review-news`.
#[test]
fn every_line_reads_as_it_was_read_last() {
    let mut now = String::new();
    let new = |answered, on, changed| News {
        answered,
        on,
        changed,
    };
    for language in Language::ALL {
        now.push_str(&format!("{language:?}\n"));
        for news in [
            new(true, Some("now"), false),
            new(true, Some("now"), true),
            new(true, Some("old"), true),
            new(false, None, true),
            new(true, None, false),
            new(false, None, false),
        ] {
            let line = |sentence: Option<_>| sentence.as_ref().map_or("–".into(), text);
            let card = line(news.on_card("Ada", language));
            let row = line(news.on_file("now", "Ada", language));
            now.push_str(&format!("  {card} | {row}\n"));
        }
        let nameless = new(true, None, false).on_card("", language).unwrap();
        now.push_str(&format!(
            "  {} | {}\n",
            text(&nameless),
            text(&mark(language))
        ));
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/pages/lines.txt");
    if std::env::var_os("WRITE_NEWS_PAGES").is_some() {
        std::fs::write(path, &now).unwrap();
    }
    let kept = std::fs::read_to_string(path).unwrap_or_default();
    assert!(
        kept == now,
        "a line reads differently now: write the file anew and look at it"
    );
}
