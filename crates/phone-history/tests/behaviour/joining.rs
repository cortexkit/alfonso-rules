//! One list of several computers: what stands in it, what is asked for, and who is named.

use crate::support::*;

fn minutes(all: impl IntoIterator<Item = Millis>) -> Vec<Millis> {
    all.into_iter()
        .map(|minute| NOON + minute * 60_000)
        .collect()
}

#[test]
fn a_row_waits_for_every_computer_that_is_read() {
    let written = [
        Written::at(0, minutes([1, 3, 5])),
        Written::at(1, minutes([2, 4])),
    ];
    let mut phone = Phone::opened(2);
    let asks = phone.asks();
    assert_eq!(asks.len(), 2);
    phone.hears(&asks[0], &written[0].answer(&asks[0].params, 50, NOON));
    let page = phone.page();
    assert!(page.is_reading && page.rows.is_empty() && page.notes.is_empty());

    phone.hears(&asks[1], &written[1].answer(&asks[1].params, 50, NOON));
    assert_eq!(phone.ids(), ["0-2", "1-1", "0-1", "1-0", "0-0"]);
    let page = phone.page();
    assert_eq!(
        (page.is_reading, page.more, page.notes.len()),
        (false, More::None, 0)
    );
}

#[test]
fn the_list_ends_where_a_computer_cannot_say_what_comes_next() {
    // One computer is busy and has a part full of answers in an hour, and the other has few.
    let written = [
        Written::at(0, minutes(0..120)),
        Written::at(1, minutes([-10, 60, 100])),
    ];
    let mut phone = Phone::opened(2);
    for ask in phone.asks() {
        phone.hears(&ask, &written[ask.computer].answer(&ask.params, 50, NOON));
    }
    let ids = phone.ids();
    assert_eq!((ids.len(), ids.last().unwrap().as_str()), (51, "0-70"));
    assert_eq!(phone.page().more, More::Can);
    assert_eq!(
        phone.asks().len(),
        0,
        "nothing is read before somebody scrolls"
    );

    phone.history.more(phone.now);
    phone.history.more(phone.now);
    let asks = phone.asks();
    assert_eq!(
        asks.len(),
        1,
        "only the computer that has more is asked, and once"
    );
    assert_eq!(phone.page().more, More::Loading);
    assert!(
        asks[0].params.contains(r#""before":"before 70""#),
        "{}",
        asks[0].params
    );
    phone.hears(&asks[0], &written[0].answer(&asks[0].params, 50, NOON));
    let more = phone.ids();
    assert_eq!(more[..51], ids);
    assert_eq!((more.len(), more[101].as_str()), (102, "0-20"));

    phone.history.more(phone.now);
    phone.is_answered(&written);
    let ids = phone.ids();
    assert_eq!((ids.len(), ids[122].as_str()), (123, "1-0"));
    assert_eq!(phone.page().more, More::None);
}

#[test]
fn a_computer_that_does_not_answer_stops_nobody_and_is_named() {
    let written = [
        Written::at(0, minutes([1, 3])),
        Written::at(1, minutes([2, 4])),
    ];
    let mut phone = Phone::opened(2);
    let asks = phone.asks();
    phone.hears(&asks[0], &written[0].answer(&asks[0].params, 50, NOON));
    assert_eq!(phone.history.wake_at(), Some(5_000));
    phone.waits(4_999);
    assert!(phone.page().is_reading);
    phone.waits(1);
    assert_eq!(phone.ids(), ["0-1", "0-0"]);
    assert_eq!(phone.named(), [(1, Missing::Reading)]);
    assert_eq!(phone.history.wake_at(), None);

    // It answers after all, and its rows go in at their time.
    phone.hears(&asks[1], &written[1].answer(&asks[1].params, 50, NOON));
    assert_eq!(phone.ids(), ["1-1", "0-1", "1-0", "0-0"]);
    assert_eq!(phone.named(), []);

    // Now it can't be reached. What is there stays, and the page can't say that this is all.
    phone.history.refresh(phone.now);
    let asks = phone.asks();
    phone.hears_nothing(&asks[1]);
    phone.hears(&asks[0], &written[0].answer(&asks[0].params, 50, NOON));
    assert_eq!(phone.ids(), ["1-1", "0-1", "1-0", "0-0"]);
    assert_eq!(phone.named(), [(1, Missing::Unreached)]);
    assert_eq!(phone.page().notes[0].down_to, Some(NOON + 120_000));

    // With a new session it's read again.
    phone.history.is_there(&key(0), phone.now);
    assert_eq!(phone.asks().len(), 0);
    phone.history.is_there(&key(1), phone.now);
    assert_eq!(phone.is_answered(&written), 1);
    assert_eq!(phone.named(), []);
}

/// Somebody has two computers, and one of them is always off.
#[test]
fn nobody_waits_again_for_one_that_was_silent() {
    let written = [Written::at(0, minutes([1])), Written::at(1, minutes([2]))];
    let mut phone = Phone::opened(2);
    let asks = phone.asks();
    phone.hears_nothing(&asks[1]);
    phone.hears(&asks[0], &written[0].answer(&asks[0].params, 50, NOON));
    assert_eq!(phone.ids(), ["0-0"]);

    phone.history.choose_by(Whose::Everybody, phone.now);
    let asks = phone.asks();
    assert_eq!(asks.len(), 2, "it's asked all the same");
    phone.hears(&asks[0], &written[0].answer(&asks[0].params, 50, NOON));
    assert_eq!(phone.ids(), ["0-0"]);
    assert_eq!(phone.named(), [(1, Missing::Unreached)]);

    phone.history.refresh(phone.now);
    let asks = phone.asks();
    phone.hears(&asks[0], &written[0].answer(&asks[0].params, 50, NOON));
    assert!(!phone.page().is_refreshing);
}

#[test]
fn an_older_part_that_does_not_come_lets_the_others_go_on() {
    let written = [
        Written::at(0, minutes(0..120)),
        Written::at(1, minutes(0..60)),
    ];
    let mut phone = Phone::opened(2);
    for ask in phone.asks() {
        phone.hears(&ask, &written[ask.computer].answer(&ask.params, 50, NOON));
    }
    // The first computer is down to minute 70, and the other one has nothing above 59.
    assert_eq!(phone.ids().len(), 50);
    phone.history.more(phone.now);
    let asks = phone.asks();
    assert_eq!(asks.len(), 1);
    phone.waits(5_000);
    let ids = phone.ids();
    assert_eq!((ids.len(), ids[50].as_str()), (100, "1-59"));
    assert_eq!(phone.named(), [(0, Missing::Reading)]);
    assert_eq!(phone.page().notes[0].down_to, Some(NOON + 70 * 60_000));

    // It comes back, and reads on by itself until it's down where the list is.
    assert_eq!(asks[0].computer, 0);
    phone.hears(&asks[0], &written[0].answer(&asks[0].params, 50, NOON));
    assert_eq!(phone.named(), [(0, Missing::Reading)]);
    assert_eq!(phone.is_answered(&written), 1);
    assert_eq!(phone.named(), []);
}

/// The other computer has two answers in many weeks, and this one hundreds.
#[test]
fn one_that_comes_late_does_not_read_its_whole_history_by_itself() {
    let written = [
        Written::at(0, minutes(0..900)),
        Written::at(1, minutes([-1, 899])),
    ];
    let mut phone = Phone::opened(2);
    let asks = phone.asks();
    phone.hears(&asks[1], &written[1].answer(&asks[1].params, 50, NOON));
    phone.waits(5_000);
    phone.hears(&asks[0], &written[0].answer(&asks[0].params, 50, NOON));
    assert_eq!(phone.is_answered(&written), 4);
    assert_eq!(phone.ids().len(), 252);
    assert_eq!(phone.named(), [(0, Missing::Reading)]);
    // Then each scroll brings one more part.
    phone.history.more(phone.now);
    assert_eq!(phone.is_answered(&written), 1);
    assert_eq!(phone.ids().len(), 302);
}

#[test]
fn what_is_new_comes_in_one_step_above_what_is_there() {
    let mut written = [
        Written::at(0, minutes(0..80)),
        Written::at(1, minutes(0..80)),
    ];
    let mut phone = Phone::opened(2);
    phone.is_answered(&written);
    phone.history.more(phone.now);
    phone.is_answered(&written);
    let before = phone.ids();
    assert_eq!(before.len(), 160);

    written[0].entries.push(entry("0-80", NOON + 100 * 60_000));
    written[1].entries.push(entry("1-80", NOON + 99 * 60_000));
    phone.waits(59_999);
    phone.history.came_back(phone.now);
    assert_eq!(phone.asks().len(), 0);
    phone.waits(1);
    phone.history.came_back(phone.now);
    let asks = phone.asks();
    phone.hears(&asks[0], &written[0].answer(&asks[0].params, 50, NOON));
    // The other one could have something between these two.
    assert_eq!(phone.ids(), before);
    assert!(phone.page().is_refreshing);
    phone.hears(&asks[1], &written[1].answer(&asks[1].params, 50, NOON));
    let after = phone.ids();
    assert_eq!(after[..2], ["0-80", "1-80"]);
    assert_eq!(after[2..], before, "what was read before is still there");
    assert_eq!(phone.asks().len(), 0);
}

#[test]
fn a_history_that_was_deleted_elsewhere_goes_with_the_next_reading() {
    let mut written = [Written::at(0, minutes(0..80)), Written::at(1, minutes([5]))];
    let mut phone = Phone::opened(2);
    phone.is_answered(&written);
    phone.history.more(phone.now);
    phone.is_answered(&written);
    let row = phone.page().rows[70].key.clone();
    assert!(phone.history.open_answer(&row));

    written[0].entries = vec![with(
        entry("0-80", NOON + 90 * 60_000),
        json!({"kind": "history_deleted", "subject": null, "choice": null, "summary": "History deleted"}),
    )];
    phone.history.refresh(phone.now);
    assert!(phone.history.answer().is_some());
    phone.is_answered(&written);
    assert_eq!(phone.ids(), ["0-80", "1-0"]);
    assert_eq!(phone.history.answer(), None);
    assert_eq!(phone.page().rows[0].given.effect, Effect::Deleted);
}

#[test]
fn entries_of_the_same_moment_keep_their_order() {
    let same = |number| Written::at(number, [NOON; 60]);
    let written = [same(0), same(1)];
    let mut phone = Phone::opened(2);
    let asks = phone.asks();
    phone.hears(&asks[1], &written[1].answer(&asks[1].params, 50, NOON));
    phone.hears(&asks[0], &written[0].answer(&asks[0].params, 50, NOON));
    let before = phone.ids();
    assert_eq!((before.len(), before[0].as_str()), (50, "1-59"));
    phone.history.more(phone.now);
    phone.is_answered(&written);
    let after = phone.ids();
    assert_eq!(after[..50], before);
    phone.history.more(phone.now);
    phone.is_answered(&written);
    let end = phone.ids();
    assert_eq!((end.len(), &end[..after.len()]), (120, &after[..]));
}

/// More new entries than fit into a part, and all in the millisecond of the last one that is shown.
#[test]
fn a_gap_within_one_millisecond_is_read_and_named() {
    let mut written = [Written::at(0, [NOON; 1])];
    let mut phone = Phone::opened(1);
    phone.is_answered(&written);
    written[0] = Written::at(0, [NOON; 60]);
    phone.history.refresh(phone.now);
    let ask = phone.asks().remove(0);
    phone.hears(&ask, &written[0].answer(&ask.params, 50, NOON));
    assert_eq!(phone.named(), [(0, Missing::Reading)]);
    assert_eq!(phone.is_answered(&written), 1);
    assert_eq!((phone.ids().len(), phone.named().len()), (60, 0));
}

#[test]
fn computers_that_keep_no_history_are_named_and_not_asked() {
    let mut phone = Phone::paired(1);
    phone.history.set_computers(
        vec![
            computer(0, Some(true)),
            computer(1, Some(false)),
            computer(2, None),
        ],
        0,
    );
    phone.history.open(None, 0);
    let asks = phone.asks();
    assert_eq!(asks.len(), 1);
    phone.hears(
        &asks[0],
        &Written::at(0, []).answer(&asks[0].params, 50, NOON),
    );
    // Nobody has heard yet what the third one can do, so it's waited for.
    assert!(phone.page().is_reading);
    phone.waits(5_000);
    let named = [(1, Missing::NeedsUpdate), (2, Missing::Unreached)];
    assert_eq!(phone.named(), named);
    assert_eq!(phone.page().empty, None);

    phone.history.set_computers(
        vec![
            computer(0, Some(true)),
            computer(1, Some(false)),
            computer(2, Some(true)),
        ],
        phone.now,
    );
    let written = [Written::at(0, []), Written::at(1, []), Written::at(2, [])];
    assert_eq!(phone.is_answered(&written), 1);
    assert_eq!(phone.named(), [(1, Missing::NeedsUpdate)]);
    assert_eq!(phone.page().empty, Some(Empty::NothingYet));

    // The second one is updated.
    phone.history.set_computers(
        (0..3).map(|one| computer(one, Some(true))).collect(),
        phone.now,
    );
    assert_eq!(phone.page().empty, None);
    assert_eq!(phone.is_answered(&written), 1);
    assert_eq!(phone.page().empty, Some(Empty::NothingYet));
}

#[test]
fn a_computer_that_is_unpaired_takes_its_rows_along() {
    let written = [
        Written::at(0, minutes([1, 3])),
        Written::at(1, minutes([2])),
    ];
    let mut phone = Phone::opened(2);
    phone.is_answered(&written);
    assert_eq!(phone.ids().len(), 3);
    phone
        .history
        .set_computers(vec![computer(0, Some(true))], 0);
    assert_eq!(phone.ids(), ["0-1", "0-0"]);
    // One that comes new goes in at its time.
    phone
        .history
        .set_computers((0..2).map(|one| computer(one, Some(true))).collect(), 0);
    assert_eq!(phone.named(), [(1, Missing::Reading)]);
    assert_eq!(phone.is_answered(&written), 1);
    assert_eq!(phone.ids(), ["0-1", "1-0", "0-0"]);
}

#[test]
fn the_computer_is_only_named_where_two_rows_read_the_same() {
    let same = |id: &str, minute: Millis| {
        with(
            entry(id, NOON + minute * 60_000),
            json!({"summary": "Install the plugin Gmail"}),
        )
    };
    let mut written = [Written::default(), Written::default()];
    written[0].entries = vec![same("0-0", 1), same("0-1", 2), entry("0-2", NOON + 180_000)];
    let mut phone = Phone::opened(2);
    phone.is_answered(&written);
    assert!(phone.page().rows.iter().all(|row| row.computer.is_none()));

    let keys = |phone: &Phone| -> Vec<RowKey> {
        phone
            .page()
            .rows
            .iter()
            .map(|row| row.key.clone())
            .collect()
    };
    let before = keys(&phone);
    written[1].entries = vec![same("1-0", 0)];
    phone.history.refresh(phone.now);
    phone.is_answered(&written);
    assert_eq!(keys(&phone)[..3], before);
    let named: Vec<Option<String>> = (phone.page().rows.iter())
        .map(|row| row.computer.as_ref().map(|one| one.name.to_string()))
        .collect();
    let name = |name: &str| Some(name.to_owned());
    assert_eq!(named, [None, name("studio"), name("studio"), name("mbp")]);
}

/// The first was answered on studio, and the second on studio for another computer. Both say "Alfonso on studio".
#[test]
fn two_ways_to_the_same_words_read_the_same() {
    let same = |id: &str, by: Value| {
        let more = json!({"summary": "Install the plugin Gmail", "answeredBy": by});
        with(entry(id, NOON), more)
    };
    let own = same("0-0", json!({"kind": "person", "surface": "operator_app"}));
    let paired = json!({
        "kind": "person", "device": "s", "deviceName": "studio", "deviceKind": "computer",
    });
    let computers = |other: Value| {
        let written = [vec![own.clone()], vec![other]].map(|entries| Written { entries });
        let mut phone = Phone::opened(2);
        phone.is_answered(&written);
        let rows = phone.page().rows;
        rows.iter().filter(|row| row.computer.is_some()).count()
    };
    assert_eq!(computers(same("1-0", paired.clone())), 2);
    // For somebody else it's another request.
    let other = with(same("1-0", paired), json!({"about": ["marble"]}));
    assert_eq!(computers(other), 0);
}

#[test]
fn a_part_without_an_entry_leads_on() {
    let mut phone = Phone::opened(1);
    let ask = phone.asks().remove(0);
    let empty = |next: &str| json!({"entries": [], "next_before": next, "servedAtMs": NOON});
    phone.hears(&ask, &empty("a"));
    let ask = phone.asks().remove(0);
    assert!(ask.params.contains(r#""before":"a""#));
    assert_eq!(phone.page().empty, None);
    phone.hears(
        &ask,
        &json!({"entries": [entry("0-0", NOON)], "servedAtMs": NOON}),
    );
    assert_eq!((phone.ids().len(), phone.page().more), (1, More::None));

    // But not forever.
    let mut phone = Phone::opened(1);
    for part in 0..20 {
        let mut asks = phone.asks();
        if asks.is_empty() {
            assert_eq!(phone.named(), [(0, Missing::Unreadable)]);
            assert_eq!(part, 6);
            return;
        }
        let body = empty(&part.to_string()).to_string();
        let _ = phone
            .history
            .heard(asks.remove(0).id, Came::Answer(body.as_bytes()), 0);
    }
    panic!("it goes on and on");
}
