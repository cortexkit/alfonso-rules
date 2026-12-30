//! The public list: page after page, what stays when that breaks off, and what is kept.

use crate::support::*;

fn flows(names: &[&str]) -> Vec<Value> {
    names
        .iter()
        .map(|name| listing(&format!("@example/{name}")))
        .collect()
}

fn short(phone: &Phone) -> Vec<String> {
    let names = phone.names();
    names
        .iter()
        .map(|name| name.replace("@example/", ""))
        .collect()
}

/// Every request, by its path. There is no other way for anything to reach the internet.
#[test]
fn nothing_but_a_cursor_ever_stands_in_a_request() {
    let mut phone = Phone::open(1);
    assert_eq!(phone.fetches[0].1, "/v1/browse?limit=50");
    phone.looks(Filter::Flows, "something private");
    phone.page(&flows(&["a"]), Some("Wz=&q=x"));
    assert_eq!(
        phone.fetches[0].1,
        "/v1/browse?limit=50&cursor=Wz%3D%26q%3Dx"
    );
    phone.lists(&flows(&["b"]));
    phone.looks(Filter::All, "a");
    assert_eq!(phone.fetches, []);
    assert_eq!(HOST, "catalog.cortexkit.io");
}

#[test]
fn without_a_list_from_before_the_pages_stand_there_as_they_come() {
    let mut phone = Phone::open(0);
    assert!(phone.list().public.is_reading && !phone.list().is_surely_empty);
    phone.page(&flows(&["b", "a"]), Some("1"));
    assert_eq!(short(&phone), ["b", "a"]);
    phone.lists(&flows(&["c"]));
    assert_eq!(short(&phone), ["b", "a", "c"]);
    let public = phone.list().public;
    assert_eq!(public.read_at, Some(REAL));
    assert!(!public.is_reading && !public.is_partial && public.trouble.is_none());
}

#[test]
fn a_new_walk_moves_nothing_before_its_end() {
    let mut phone = Phone::read(&flows(&["a", "b", "c"]), &[]);
    phone.event(Event::Closes);
    phone.wait(2 * MINUTE);
    phone.event(Event::Opens);
    phone.page(&flows(&["new", "a"]), Some("1"));
    assert_eq!(short(&phone), ["a", "b", "c"]);
    phone.lists(&flows(&["c"]));
    assert_eq!(
        short(&phone),
        ["new", "a", "c"],
        "b is gone, by a whole walk"
    );
}

/// The registry keeps its answers for a minute itself.
#[test]
fn it_is_read_at_each_opening_but_not_twice_in_a_minute() {
    let mut phone = Phone::read(&flows(&["a"]), &[]);
    phone.event(Event::Closes);
    phone.wait(59 * SECOND);
    phone.event(Event::Opens);
    assert_eq!(phone.fetches, []);
    phone.event(Event::Closes);
    phone.wait(SECOND);
    phone.event(Event::Opens);
    assert_eq!(phone.fetches.len(), 1);
    // While it's open, nothing is asked again by itself.
    phone.lists(&flows(&["a"]));
    phone.wait(60 * MINUTE);
    assert_eq!(phone.fetches, []);
}

/// The second page doesn't come. What was found is new, the rest is as it was, and nobody says that it's whole.
/// "Try again" may be pressed because of a computer, while the list itself is new.
#[test]
fn leaving_right_after_another_try_takes_no_button_away() {
    let mut phone = Phone::read(&flows(&["a"]), &[installed(&[])]);
    let button = phone.package("@example/a").button;
    assert!(matches!(button, Button::Install { .. }));
    phone.event(Event::TryAgain);
    assert_eq!(phone.fetches.len(), 1);
    phone.event(Event::Closes);
    phone.event(Event::Opens);
    assert_eq!(phone.fetches, [], "it was read a moment ago");
    phone.says(0, &installed(&[]));
    assert_eq!(phone.package("@example/a").button, button);
}

#[test]
fn a_walk_that_breaks_off_replaces_what_it_has_found_and_leaves_the_rest() {
    let mut phone = Phone::read(&flows(&["a", "b", "c", "d"]), &[installed(&[])]);
    phone.event(Event::Closes);
    phone.wait(2 * MINUTE);
    phone.event(Event::Opens);
    phone.says(0, &installed(&[]));
    let newer = with(
        listing("@example/b"),
        json!({"latest_version": "2.0.0", "title": "Better"}),
    );
    phone.page(&[listing("@example/x"), newer], Some("1"));
    phone.fetched(Fetched::NoAnswer);

    // "a" stood before everything that was found, and "c" behind "b".
    assert_eq!(short(&phone), ["a", "x", "b", "c", "d"]);
    let public = phone.list().public;
    assert!(public.is_partial && !public.is_reading);
    assert_eq!(public.trouble, Some(PublicTrouble::NoAnswer));
    assert_eq!(public.read_at, Some(REAL), "the last whole walk");
    let published = |name: &str| phone.package(name).published.expect("it's listed");
    let b = published("@example/b");
    assert_eq!((&*b.version, b.is_new), ("2.0.0", true));
    assert!(!published("@example/c").is_new);
    // Only what the registry has said just now can be installed.
    let button = |name: &str| phone.package(name).button;
    assert!(matches!(button("@example/b"), Button::Install { .. }));
    assert_eq!(button("@example/c"), Button::None(NoButton::ListingIsOld));
}

#[test]
fn a_walk_that_finds_nothing_leaves_everything_as_earlier() {
    for (fetched, trouble) in [
        (Fetched::NoAnswer, PublicTrouble::NoAnswer),
        (
            Fetched::Answer(503, Body(Vec::new())),
            PublicTrouble::Refused { status: 503 },
        ),
        // A redirect isn't followed.
        (
            Fetched::Answer(302, Body(Vec::new())),
            PublicTrouble::Refused { status: 302 },
        ),
        (
            Fetched::Answer(400, bytes(&json!({"error": {}}))),
            PublicTrouble::Refused { status: 400 },
        ),
        (
            Fetched::Answer(200, Body(b"<html>".to_vec())),
            PublicTrouble::Unreadable,
        ),
        (
            Fetched::Answer(200, bytes(&json!({"packages": []}))),
            PublicTrouble::Unreadable,
        ),
        (
            Fetched::Answer(200, public(&vec![listing("@example/a"); 51], None)),
            PublicTrouble::Unreadable,
        ),
        (
            Fetched::Answer(
                200,
                bytes(&json!({"schema": "ck-catalog-browse/v2", "packages": []})),
            ),
            PublicTrouble::Unreadable,
        ),
        (
            Fetched::Answer(
                200,
                bytes(&json!({"schema": "ck-catalog-browse/v1", "packages": [], "cursor": 5})),
            ),
            PublicTrouble::Unreadable,
        ),
    ] {
        let mut phone = Phone::read(&flows(&["a"]), &[installed(&[])]);
        phone.event(Event::Closes);
        phone.wait(2 * MINUTE);
        phone.event(Event::Opens);
        phone.says(0, &installed(&[]));
        phone.fetched(fetched);
        assert_eq!(short(&phone), ["a"]);
        let public = phone.list().public;
        assert_eq!(
            (public.trouble, public.read_at),
            (Some(trouble), Some(REAL))
        );
        assert!(!public.is_partial);
        let button = phone.package("@example/a").button;
        assert_eq!(button, Button::None(NoButton::ListingIsOld));
    }
}

/// It's tried twice more by itself, and then the person, a new session or the next opening has to begin it.
#[test]
fn it_is_tried_again_after_growing_pauses_and_then_no_more() {
    let mut phone = Phone::new(1);
    phone.event(Event::Opens);
    phone.fetched(Fetched::NoAnswer);
    phone.wait(4 * SECOND);
    assert_eq!(phone.fetches, []);
    phone.wait(SECOND);
    phone.fetched(Fetched::NoAnswer);
    phone.wait(29 * SECOND);
    assert_eq!(phone.fetches, []);
    phone.wait(SECOND);
    phone.fetched(Fetched::NoAnswer);
    phone.wait(60 * MINUTE);
    assert_eq!(phone.fetches, []);

    phone.event(Event::SessionUp(key(0)));
    phone.fetched(Fetched::NoAnswer);
    phone.event(Event::TryAgain);
    phone.lists(&flows(&["a"]));
    assert_eq!(phone.list().public.trouble, None);
}

/// Nobody may wait for an answer without end, also when the caller never reports it.
#[test]
fn a_request_without_any_end_is_given_up() {
    let mut phone = Phone::open(0);
    let (lost, _) = phone.fetches[0].clone();
    phone.wait(40 * SECOND);
    assert_eq!(phone.list().public.trouble, Some(PublicTrouble::NoAnswer));
    assert_eq!(phone.fetches, []);
    // It comes all the same, and nobody wants it any more.
    phone.event(Event::Fetched(
        lost,
        Fetched::Answer(200, public(&flows(&["late"]), None)),
    ));
    assert_eq!(short(&phone), [""; 0]);
}

/// Android has stopped the app for an hour, and the answer waits in front of the tick.
#[test]
fn an_answer_that_waited_with_the_app_still_counts() {
    let mut phone = Phone::open(1);
    phone.now += 60 * MINUTE;
    phone.lists(&flows(&["a"]));
    phone.says(0, &installed(&[held("@example/a", "1.0.0")]));
    phone.event(Event::Tick);
    assert_eq!(short(&phone), ["a"]);
    assert_eq!(phone.list().public.trouble, None);
    assert_eq!(phone.package("@example/a").computers[0].seen, Seen::Now);
}

#[test]
fn a_cursor_that_is_not_known_any_more_begins_the_walk_anew_once() {
    let refused = || Fetched::Answer(400, bytes(&json!({"error": {"code": "invalid_request"}})));
    let mut phone = Phone::open(0);
    phone.page(&flows(&["a", "b"]), Some("1"));
    phone.fetched(refused());
    assert_eq!(phone.fetches[0].1, "/v1/browse?limit=50");
    assert_eq!(short(&phone), ["a", "b"], "nothing goes meanwhile");
    phone.page(&flows(&["b"]), Some("2"));
    assert_eq!(short(&phone), ["a", "b"]);
    phone.fetched(refused());
    assert_eq!(phone.fetches, [], "only once");
    let public = phone.list().public;
    assert!(public.is_partial);
    assert_eq!(public.trouble, Some(PublicTrouble::Refused { status: 400 }));
    // The next walk that reaches the end is the truth.
    phone.wait(5 * SECOND);
    phone.lists(&flows(&["b"]));
    assert_eq!(short(&phone), ["b"]);
    assert!(!phone.list().public.is_partial);
}

#[test]
fn pages_without_an_end_are_not_followed_for_ever() {
    // The same place again.
    let mut phone = Phone::open(0);
    phone.page(&flows(&["a"]), Some("1"));
    phone.page(&flows(&["b"]), Some("1"));
    assert_eq!(phone.fetches, []);
    assert_eq!(phone.list().public.trouble, Some(PublicTrouble::Endless));
    assert_eq!(short(&phone), ["a", "b"]);
    phone.wait(MINUTE);
    assert_eq!(phone.fetches, [], "it would be the same again");

    // Always a new one: forty pages are followed, and the fortieth can be the last.
    for is_last in [true, false] {
        let mut phone = Phone::open(0);
        for page in 0..39 {
            phone.page(&flows(&[&format!("p{page}")]), Some(&format!("{page}")));
        }
        phone.page(&flows(&["last"]), (!is_last).then_some("more"));
        assert_eq!(phone.fetches, []);
        assert_eq!(phone.list().rows.len(), 40);
        assert_eq!(phone.list().public.is_partial, !is_last);
    }
}

#[test]
fn a_package_that_comes_twice_stands_there_once_as_it_came_last() {
    let mut phone = Phone::open(0);
    let titled = |title: &str| with(listing("@example/b"), json!({"title": title}));
    phone.page(&[titled("Old"), listing("@example/c")], Some("1"));
    phone.lists(&[listing("@example/d"), titled("New")]);
    assert_eq!(short(&phone), ["b", "c", "d"]);
    assert_eq!(&*phone.row("@example/b").title.text, "New");
}

/// The spelling, the kind and the capitals all count.
#[test]
fn only_the_same_kind_and_exactly_the_same_name_are_one_package() {
    let skill = with(listing("@example/é"), json!({"kind": "skill"}));
    let phone = Phone::read(
        &[
            listing("@example/é"),
            skill,
            listing("@example/e\u{301}"),
            listing("@example/É"),
        ],
        &[installed(&[held("@example/e\u{301}", "1.0.0")])],
    );
    let used: Vec<bool> = (phone.list().rows.iter())
        .map(|row| row.used == Used::ByNobody)
        .collect();
    assert_eq!(used, [false, false, true, false]);
}

#[test]
fn a_row_that_cannot_be_read_is_missed_and_costs_nothing_else() {
    let broken = [
        json!(5),
        without(listing("@example/x"), "kind"),
        without(listing("@example/x"), "latest_version"),
        with(listing("@example/x"), json!({"name": " "})),
        // With these it would read as another package.
        with(listing("@example/x"), json!({"name": "@example/\u{202e}x"})),
        with(listing("@example/x"), json!({"latest_version": "1.0.0\n"})),
    ];
    for row in broken {
        let mut phone = Phone::open(1);
        phone.says(0, &installed(&[]));
        phone.page(&[listing("@example/a"), row.clone()], Some("1"));
        phone.lists(&flows(&["b"]));
        assert_eq!(short(&phone), ["a", "b"], "{row}");
        let public = phone.list().public;
        assert!(public.is_partial && public.trouble.is_none(), "{row}");
        // What was read just now can be installed, whatever stands beside it.
        assert!(matches!(
            phone.package("@example/a").button,
            Button::Install { .. }
        ));
    }
}

/// Its new row can't be read, and that's no sign that the package is gone.
#[test]
fn a_known_package_whose_new_row_is_broken_stays_as_it_was() {
    let mut phone = Phone::read(&flows(&["a", "b", "c"]), &[installed(&[])]);
    phone.wait(2 * MINUTE);
    phone.event(Event::TryAgain);
    let broken = with(listing("@example/b"), json!({"latest_version": 2}));
    phone.lists(&[listing("@example/a"), broken, listing("@example/c")]);
    assert_eq!(short(&phone), ["a", "b", "c"]);
    assert!(phone.list().public.is_partial);
    let button = |name: &str| phone.package(name).button;
    assert_eq!(button("@example/b"), Button::None(NoButton::ListingIsOld));
}

/// Whatever else is wrong in a row is as if it weren't said.
#[test]
fn a_wrong_member_never_costs_the_row() {
    let row = json!({
        "name": "@example/plugin-x", "kind": "plugin", "latest_version": "1.0.0", "title": " Too wide ", "summary": 7,
        "icon": {"sha256": "ABC", "url": "https://example.com/x"}, "first_party": 1, "published_at": "soon",
        "plugin": {"reads": -1, "writes": 2.5, "tools": "elsewhere"}, "ability": [], "memory": {"role": 3, "serves": [5]},
    });
    let phone = Phone::read(&[row], &[]);
    let row = phone.row("@example/plugin-x");
    assert_eq!(&*row.title.text, "@example/plugin-x");
    assert_eq!(
        (&row.summary, &row.picture, &row.role),
        (&None, &None, &None)
    );
    assert!(!row.publisher.as_ref().expect("a scope").is_certified);
    let page = phone.package("@example/plugin-x");
    assert_eq!(page.outside, None, "nobody has said whose it is");
    let published = page.published.expect("it's listed");
    assert_eq!(
        (published.at, published.reads, published.changes),
        (None, None, None)
    );
    assert!(!published.actions_come_later);
}

#[test]
fn plugin_counts_need_the_end_of_the_unsearched_list() {
    let plugin = |name| with(listing(name), json!({"kind":"plugin", "category":"code"}));
    let mut phone = Phone::open(0);
    phone.looks(Filter::Plugins, "");
    phone.page(&[plugin("@example/one")], Some("more"));
    assert!(!phone.list().can_count_plugins);
    phone.lists(&[plugin("@example/two")]);
    assert_eq!(phone.names().len(), 2);
    assert!(phone.list().can_count_plugins);
    phone.looks(Filter::Plugins, "two");
    assert_eq!(phone.names().len(), 1);
    assert!(!phone.list().can_count_plugins);
    phone.looks(Filter::All, "");
    assert!(!phone.list().can_count_plugins);
    let mut partial = Phone::read(&[plugin("@example/one"), Value::Null], &[]);
    partial.looks(Filter::Plugins, "");
    assert!(!partial.list().can_count_plugins);
}

#[test]
fn categories_describe_only_plugins_and_survive_a_restart() {
    let response: Value = serde_json::from_str(include_str!(
        "../../fixtures/catalog-browse-category-v1/browse-category.json"
    ))
    .unwrap();
    let raw = response["complete"]["body"].as_str().unwrap();
    let mut recorded = Phone::open(0);
    recorded.fetched(Fetched::Answer(200, Body(raw.as_bytes().to_vec())));
    let names = ["@vendor/skill-sorted-first", "@vendor/skill-sorted-second"];
    assert_eq!(recorded.names(), names);
    assert!(recorded.list().rows.iter().all(|r| r.category.is_none()));

    let body: Value = serde_json::from_str(raw).unwrap();
    let mut rows: Vec<_> = body["packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            with(
                r.clone(),
                json!({"kind":"plugin", "plugin":{"tools":"from_server"}}),
            )
        })
        .collect();
    let phone = Phone::read(&rows, &[]);
    assert_eq!(phone.row(names[0]).category.as_deref(), Some("finance"));
    assert!(phone.row(names[0]).tools_from_server);
    assert_eq!(phone.row(names[1]).category, None);
    let bytes = phone.catalog.to_keep(&Kept::Public).unwrap();
    let mut restored = Phone::new(0);
    assert!(restored.catalog.restore(&Kept::Public, &bytes));
    assert_eq!(restored.list().rows, phone.list().rows);
    for (value, word) in [
        (json!("future_category"), Some("future_category")),
        (Value::Null, None),
        (json!("untrusted title"), None),
    ] {
        rows[0]["category"] = value;
        let changed = Phone::read(&rows, &[]);
        assert_eq!(changed.names(), names);
        assert_eq!(changed.row(names[0]).category.as_deref(), word);
        assert_eq!(
            changed.package(names[0]).button,
            phone.package(names[0]).button
        );
    }
}

#[test]
fn the_list_is_there_at_once_after_a_start() {
    let mut phone = Phone::read(&flows(&["b", "a"]), &[]);
    assert_eq!(phone.kept, [Kept::Public]);
    let bytes = phone.catalog.to_keep(&Kept::Public).expect("a list");
    phone.wait(MINUTE);

    let mut next = Phone::new(1);
    assert_eq!(next.catalog.to_keep(&Kept::Public), None);
    assert!(next.catalog.restore(&Kept::Public, &bytes));
    assert_eq!(short(&next), ["b", "a"]);
    next.event(Event::Opens);
    assert_eq!(next.list().public.read_at, Some(REAL));
    assert_eq!(
        next.package("@example/a").button,
        Button::None(NoButton::Checking)
    );
    next.fetched(Fetched::NoAnswer);
    assert_eq!(short(&next), ["b", "a"]);
    assert_eq!(
        next.package("@example/a").button,
        Button::None(NoButton::ListingIsOld)
    );

    // Nothing older takes the place of something newer, and nonsense is as good as nothing.
    assert!(!next.catalog.restore(&Kept::Public, &bytes));
    for wrong in [&b""[..], b"{}", br#"{"format":2,"what":{}}"#, b"\xff"] {
        assert!(!Phone::new(0).catalog.restore(&Kept::Public, wrong));
    }
}

/// The person leaves in the middle. Nothing goes on in the back, and what was found stays.
#[test]
fn a_walk_ends_when_nobody_looks() {
    let mut phone = Phone::open(0);
    phone.page(&flows(&["a"]), Some("1"));
    phone.event(Event::Closes);
    assert_eq!((phone.fetches.len(), phone.catalog.wake_at()), (0, None));
    assert_eq!(short(&phone), ["a"]);
    phone.event(Event::Opens);
    assert_eq!(phone.fetches.len(), 1, "it was never whole");
}
