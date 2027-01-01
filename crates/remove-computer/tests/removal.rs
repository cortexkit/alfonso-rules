//! From the question to its end, with the replies that the service recorded.

use remove_computer::{
    Came, Card, Do, Keyed, Listed, Lock, Press, Removal, Reply, Roster, Say, Signed, Why, offered,
};
use remove_computer::{Decision, Entry, Managed, Operation, Preview, Refusal};
use sentences::{Language, text};
use serde_json::{Value, json};

const LAPTOP: &str = "7b0d47d93427f8311160781c7c733fd89f88970aef490d8aa0ee19a4cb8a1b14";
const APP: &str = "e5cde2019dc0b3e464d3d8e12952426e0acca21beabd1e499fb0265bd1e9614d";
const MINUTE: i64 = 60_000;

struct Case(Value);

impl Case {
    fn new(name: &str) -> Self {
        let all: Value = serde_json::from_str(include_str!("../fixtures/phone.json")).unwrap();
        let case = all["cases"].as_array().unwrap().iter();
        Self(
            case.into_iter()
                .find(|case| case["name"] == name)
                .unwrap()
                .clone(),
        )
    }

    fn header(&self, name: &str) -> Option<&str> {
        self.0["headers"][name].as_str()
    }

    fn came(&self) -> Came<'_> {
        Came::Reply(Reply {
            status: u16::try_from(self.0["status"].as_u64().unwrap()).unwrap(),
            body: self.0["reply"].as_str().unwrap().as_bytes(),
            scope: self.header("ck-removal-scope"),
            entries: self.header("ck-removal-entries"),
            last_approver: self.header("ck-last-approver"),
        })
    }
}

fn refused(status: u16, code: &str) -> (u16, String) {
    (status, json!({ "error": code }).to_string())
}

fn reply((status, body): &(u16, String)) -> Came<'_> {
    Came::Reply(Reply {
        status: *status,
        body: body.as_bytes(),
        ..Reply::default()
    })
}

fn number(order: Option<&Do>) -> u64 {
    match order.expect("something to do") {
        Do::MakeKey { number }
        | Do::Ask { number, .. }
        | Do::Sign { number, .. }
        | Do::Send { number, .. } => *number,
    }
}

/// The question about the laptop, as the service recorded it.
fn asked() -> Removal {
    let mut removal = Removal::new(LAPTOP, 0).unwrap();
    let order = removal.next_step();
    removal.came(
        number(order.as_ref()),
        Case::new("phone (off): challenge").came(),
        0,
    );
    removal
}

/// Pressed and signed, with the request on its way.
fn sending() -> (Removal, u64) {
    signed_request(asked())
}

fn signed_request(mut removal: Removal) -> (Removal, u64) {
    assert!(removal.press(MINUTE));
    let order = removal.next_step();
    assert!(matches!(order, Some(Do::Sign { .. })));
    removal.signed(
        number(order.as_ref()),
        Signed::Body("the proof".into()),
        MINUTE,
    );
    let order = removal.next_step();
    assert!(matches!(&order, Some(Do::Send { body, .. }) if body == "the proof"));
    (removal, number(order.as_ref()))
}

fn say() -> Say<'static> {
    Say {
        language: Language::English,
        name: "Laptop",
        why: Why::Gone,
        fonsos: &[],
        loses: false,
        keys: None,
    }
}

type Client = Managed<u8, u8>;

fn preview(prepared: u8) -> Preview<u8> {
    let case = Case::new("phone (off): challenge");
    let entries = case
        .header("ck-removal-entries")
        .unwrap()
        .split(',')
        .map(|item| {
            let (kind, id) = item.trim().split_once(':').unwrap();
            let roster = match kind {
                "rendezvous" => Roster::Devices,
                "machine" => Roster::Keys,
                _ => panic!("unknown list"),
            };
            Entry {
                roster,
                id: id.into(),
            }
        })
        .collect();
    Preview {
        prepared,
        whole: case.header("ck-removal-scope") == Some("account"),
        entries,
        last_approver: case.header("ck-last-approver") == Some("true"),
    }
}

fn client() -> Client {
    let mut m: Client = Removal::new(LAPTOP, 0).unwrap().managed().unwrap();
    let Some(Operation::Prepare(n)) = m.next_step(0) else {
        panic!()
    };
    m.prepared(n, Ok(preview(1)), 0);
    assert_eq!(m.page(&say()).0, asked().page(&say()));
    m
}

fn confirm(m: &mut Client) -> u64 {
    let (_, version) = m.page(&say());
    assert!(m.press(version, 1));
    assert!(!m.press(version, 1));
    let Some(Operation::Confirm(n, 1)) = m.next_step(1) else {
        panic!()
    };
    assert!(m.state().is_busy() && m.next_step(1).is_none());
    n
}

#[test]
fn a_client_cannot_adopt_an_already_issued_request() {
    let mut m = Removal::new(LAPTOP, 0).unwrap();
    assert!(matches!(m.next_step(), Some(Do::Ask { .. })));
    assert!(m.managed::<u8, u8>().is_none());
    assert!(asked().managed::<u8, u8>().is_none());
}

#[test]
fn client_handles_refresh_without_carrying_a_press_across_enrollments() {
    for changed in [true, false] {
        let mut m = client();
        let old = m.page(&say()).1;
        assert!(m.press(old, 1));
        let now = 5 * MINUTE;
        let Some(Operation::Prepare(fresh)) = m.next_step(now) else {
            panic!()
        };
        let mut next = preview(2);
        if changed {
            next.entries.push(Entry {
                roster: Roster::Devices,
                id: APP.into(),
            });
        }
        m.prepared(fresh, Ok(next), now);
        assert!(m.next_step(now).is_none() && !m.press(old, now));
        let (page, version) = m.page(&say());
        assert_eq!(
            page.lines
                .iter()
                .any(|line| text(line).contains("Something changed")),
            changed
        );
        assert!(m.press(version, now));
        assert!(matches!(m.next_step(now), Some(Operation::Confirm(_, 2))));
    }
}

#[test]
fn an_unconfirmed_client_decision_never_triggers_a_third_automatic_request() {
    let mut m = client();
    let n = confirm(&mut m);
    m.decided(n, Decision::Unknown(Some(7)), 2);
    assert!(!m.state().is_busy() && m.next_step(2).is_none());
    let (page, version) = m.page(&say());
    assert!(m.press(version, 3));
    let Some(Operation::Retry(again, 7)) = m.next_step(3) else {
        panic!()
    };
    m.decided(n, Decision::Refused(Refusal::Gone), 4);
    assert!(m.state().is_busy());
    m.decided(again, Decision::Refused(Refusal::Gone), 5);
    assert_eq!(m.page(&say()).0, page);
    assert!(m.state().removed().is_none());
    assert!(m.press(m.page(&say()).1, 6));
    assert!(matches!(m.next_step(6), Some(Operation::RefreshList)));
}

#[test]
fn only_the_client_receipt_for_the_reviewed_list_can_end_the_removal() {
    for matches in [true, false] {
        let mut m = client();
        let n = confirm(&mut m);
        let mut entries = preview(1).entries;
        if !matches {
            entries.reverse();
        }
        m.decided(
            n,
            Decision::Confirmed {
                finished: true,
                whole: true,
                entries,
            },
            1,
        );
        assert_eq!(m.state().removed().is_some(), matches);
        if matches {
            let (mut raw, request) = sending();
            raw.came(request, Case::new("phone (off): decide").came(), MINUTE);
            assert_eq!(m.state().removed(), raw.removed());
            assert_eq!(m.page(&say()).0.title, raw.page(&say()).title);
        }
    }
}

fn title(removal: &Removal) -> String {
    text(&removal.page(&say()).title)
}

fn lines(removal: &Removal) -> Vec<String> {
    let page = removal.page(&say());
    page.lines.iter().map(text).collect()
}

fn works(removal: &Removal) -> bool {
    let page = removal.page(&say());
    page.button.is_some_and(|button| button.works)
}

#[test]
fn it_is_offered_only_when_the_service_says_so() {
    assert!(offered(
        Case::new("device feature on")
            .header("ck-account-features")
            .unwrap()
    ));
    assert!(offered("something-new, removals-other"));
    assert!(!offered(""));
    assert!(!offered("removals-other-later"));
}

#[test]
fn the_recorded_removal_reaches_its_end() {
    for mode in ["off", "enforced"] {
        let mut removal = Removal::new(LAPTOP, 0).unwrap();
        let order = removal.next_step();
        let recorded = Case::new(&format!("phone ({mode}): challenge"));
        let Some(Do::Ask { number, body }) = order else {
            panic!("{order:?}")
        };
        assert_eq!(body, recorded.0["body"].as_str().unwrap());
        assert!(!works(&removal), "nobody agrees before they were told");
        assert!(!removal.is_busy(), "the page can still be closed");
        removal.came(number, recorded.came(), 0);
        assert!(works(&removal) && removal.press(0) && removal.is_busy());
        let Some(Do::Sign { number, challenge }) = removal.next_step() else {
            panic!()
        };
        assert_eq!(challenge, recorded.0["reply"].as_str().unwrap());
        let decide = Case::new(&format!("phone ({mode}): decide"));
        let proof = decide.0["body"].as_str().unwrap();
        removal.signed(number, Signed::Body(proof.into()), 0);
        let Some(Do::Send { number, body }) = removal.next_step() else {
            panic!()
        };
        assert_eq!(body, proof);
        assert_eq!(removal.removed(), None);
        removal.came(number, decide.came(), 0);
        let taken: Vec<Roster> = removal
            .removed()
            .unwrap()
            .iter()
            .map(|entry| entry.roster)
            .collect();
        assert_eq!(taken, [Roster::Devices, Roster::Keys]);
        assert_eq!(title(&removal), "Laptop is removed from your account");
        assert!(!removal.is_busy() && !removal.press(0) && removal.next_step().is_none());
    }
}

#[test]
fn a_challenge_about_anything_else_is_never_signed() {
    let good = Case::new("phone (off): challenge");
    let body: Value = serde_json::from_str(good.0["reply"].as_str().unwrap()).unwrap();
    let entries = good.header("ck-removal-entries").unwrap();
    let with = |member: &str, value: &str| {
        let mut body = body.clone();
        body[member] = json!(value);
        body.to_string()
    };
    let app_first = format!("rendezvous:{APP}, {entries}");
    let key_first = "machine:01R0JWVT40GXFS8PZKJ2D6G0YZ".to_owned();
    for (body, entries) in [
        (with("target_device_id", APP), Some(entries)),
        (with("action", "cancel"), Some(entries)),
        (with("kind", "rotate-token"), Some(entries)),
        (with("target_roster", "machine"), Some(entries)),
        ("[]".to_owned(), Some(entries)),
        (body.to_string(), None),
        (body.to_string(), Some("")),
        (body.to_string(), Some(&app_first)),
        (body.to_string(), Some(&key_first)),
        (body.to_string(), Some("cloud:1")),
    ] {
        let mut removal = Removal::new(LAPTOP, 0).unwrap();
        let order = removal.next_step();
        let came = Came::Reply(Reply {
            status: 200,
            body: body.as_bytes(),
            scope: Some("account"),
            entries,
            last_approver: None,
        });
        removal.came(number(order.as_ref()), came, 0);
        assert!(!removal.press(0), "{body} {entries:?}");
        assert_eq!(removal.next_step(), None);
        assert_eq!(title(&removal), "Laptop wasn’t removed");
    }
}

#[test]
fn an_old_challenge_is_asked_for_again_and_the_same_question_is_agreed_to() {
    let mut removal = asked();
    assert!(removal.press(5 * MINUTE));
    assert!(removal.is_busy());
    let order = removal.next_step();
    assert!(matches!(order, Some(Do::Ask { .. })));
    let came = Case::new("phone (off): challenge");
    removal.came(number(order.as_ref()), came.came(), 5 * MINUTE);
    assert!(matches!(removal.next_step(), Some(Do::Sign { .. })));
}

#[test]
fn a_question_that_changed_is_read_again_before_anything_is_signed() {
    let recorded = Case::new("phone (off): challenge");
    let entries = recorded.header("ck-removal-entries").unwrap();
    let alone = entries.split(',').next().unwrap();
    for (scope, entries, last) in [
        ("entry", entries, None),
        ("account", alone, None),
        ("account", entries, Some("true")),
    ] {
        let mut removal = asked();
        removal.press(5 * MINUTE);
        let order = removal.next_step();
        let changed = Came::Reply(Reply {
            status: 200,
            body: recorded.0["reply"].as_str().unwrap().as_bytes(),
            scope: Some(scope),
            entries: Some(entries),
            last_approver: last,
        });
        removal.came(number(order.as_ref()), changed, 5 * MINUTE);
        assert_eq!(removal.next_step(), None, "nothing is signed");
        assert_eq!(
            lines(&removal)[0],
            "Something changed on your account. Read it again."
        );
        assert_eq!(
            lines(&removal).len(),
            1 + usize::from(last.is_some()),
            "and whether nobody could approve a device then"
        );
        // The person reads it, and agrees to what stands there now.
        assert!(removal.press(5 * MINUTE));
        assert!(matches!(removal.next_step(), Some(Do::Sign { .. })));
        assert_eq!(lines(&removal).len(), usize::from(last.is_some()));
    }
}

#[test]
fn the_service_can_say_at_the_end_that_something_changed() {
    let (mut removal, out) = sending();
    removal.came(out, Case::new("ck account: removal_changed").came(), MINUTE);
    assert_eq!(removal.removed(), None);
    let order = removal.next_step();
    assert!(matches!(order, Some(Do::Ask { .. })));
    let came = Case::new("phone (off): challenge");
    removal.came(number(order.as_ref()), came.came(), MINUTE);
    assert_eq!(removal.next_step(), None);
    assert_eq!(
        lines(&removal),
        ["Something changed on your account. Read it again."]
    );
}

#[test]
fn a_late_signature_removes_nothing_and_asks_anew() {
    let (mut removal, out) = sending();
    removal.came(
        out,
        Case::new("ck account: replaced challenge").came(),
        MINUTE,
    );
    assert!(matches!(removal.next_step(), Some(Do::Ask { .. })));
    assert_eq!(
        lines(&removal),
        ["That took too long, so nothing was removed. You can still do it."]
    );
}

#[test]
fn the_phone_rechecks_the_challenge_after_the_identity_prompt() {
    let until = 270_000;
    for now in [until - 1, until, until + MINUTE] {
        let mut removal = asked();
        assert!(removal.press(until - 2));
        let Some(Do::Sign { number: sign, .. }) = removal.next_step() else {
            panic!()
        };
        removal.signed(sign, Signed::Body("the proof".into()), now);
        if now < until {
            assert!(matches!(removal.next_step(), Some(Do::Send { .. })));
        } else {
            let Some(Do::Ask { number, .. }) = removal.next_step() else {
                panic!("a late signature must not leave the phone")
            };
            removal.came(number, Case::new("phone (off): challenge").came(), now);
            assert!(removal.next_step().is_none(), "do not prompt a second time");
            assert!(works(&removal));
        }
    }
}

#[test]
fn the_phone_never_repeats_a_day_old_proof_when_a_loss_is_reported_late() {
    let (mut removal, out) = sending();
    let day_later = MINUTE + 24 * 60 * MINUTE;
    removal.came(out, Came::Lost, day_later);
    assert!(removal.next_step().is_none(), "the retry window has ended");
    assert_eq!(title(&removal), "It isn’t known whether Laptop was removed");
    assert!(removal.press(day_later));
    assert!(matches!(removal.next_step(), Some(Do::Ask { .. })));
}

#[test]
fn a_lost_answer_sends_the_same_signature_again() {
    let (mut removal, out) = sending();
    removal.came(out, Came::Lost, MINUTE);
    let order = removal.next_step();
    assert!(matches!(&order, Some(Do::Send { body, .. }) if body == "the proof"));
    assert!(removal.is_busy());
    removal.came(
        number(order.as_ref()),
        Case::new("phone (off): decide").came(),
        MINUTE,
    );
    assert!(removal.removed().is_some());
}

#[test]
fn what_is_not_known_stays_unknown_after_a_refusal() {
    let (mut removal, out) = sending();
    removal.came(out, Came::Lost, MINUTE);
    let order = removal.next_step();
    // Whatever the service says to the second one: the first may have counted.
    let refusal = refused(401, "auth_failed");
    removal.came(number(order.as_ref()), reply(&refusal), MINUTE);
    assert_eq!(title(&removal), "It isn’t known whether Laptop was removed");
    assert!(removal.removed().is_none() && !removal.is_busy());
    assert_eq!(removal.next_step(), None, "it waits for the person");
    // Later, also long after the challenge's own end, the same bytes go again.
    assert!(removal.press(20 * 60 * MINUTE));
    let order = removal.next_step();
    assert!(matches!(&order, Some(Do::Send { body, .. }) if body == "the proof"));
    assert!(!works(&removal));
    removal.came(number(order.as_ref()), Came::NotSent, 20 * 60 * MINUTE);
    assert_eq!(title(&removal), "It isn’t known whether Laptop was removed");
}

#[test]
fn an_answer_that_nobody_can_read_and_a_failure_of_the_service_are_lost_answers() {
    for came in [
        (200, "{}".to_owned()),
        (200, json!({"removal": {"state": "pending"}, "scope": "account", "entries": [{"roster": "rendezvous", "device_id": LAPTOP}]}).to_string()),
        (200, json!({"removal": {"state": "removed"}, "scope": "account", "entries": [{"roster": "rendezvous", "device_id": APP}]}).to_string()),
        refused(503, "service_unavailable"),
    ] {
        let (mut removal, out) = sending();
        removal.came(out, reply(&came), MINUTE);
        let order = removal.next_step();
        assert!(matches!(order, Some(Do::Send { .. })), "{came:?}");
        removal.came(number(order.as_ref()), reply(&came), MINUTE);
        assert_eq!(title(&removal), "It isn’t known whether Laptop was removed");
    }
}

#[test]
fn a_receipt_for_a_different_removal_or_list_does_not_confirm_this_one() {
    let recorded = Case::new("phone (off): decide");
    let receipt: Value = serde_json::from_str(recorded.0["reply"].as_str().unwrap()).unwrap();
    for (path, new) in [
        ("/removal/removal_id", json!("another removal")),
        ("/removal/account", json!("another account")),
        ("/removal/target_approval_generation", json!("different")),
        ("/scope", json!("entry")),
        ("/entries/1/roster", json!("new roster")),
        ("/entries/1/device_id", json!(APP)),
    ] {
        let mut wrong = receipt.clone();
        *wrong.pointer_mut(path).unwrap() = new;
        let (mut removal, out) = sending();
        removal.came(out, reply(&(200, wrong.to_string())), MINUTE);
        assert!(removal.removed().is_none(), "mismatched {path}");
        let Some(Do::Send { number, body }) = removal.next_step() else {
            panic!()
        };
        assert_eq!(body, "the proof");
        removal.came(number, recorded.came(), MINUTE);
        assert!(removal.removed().is_some());
    }
}

#[test]
fn a_computer_and_its_other_entries_need_one_matching_receipt_for_the_whole_list() {
    let mut challenge = Case::new("phone (off): challenge");
    let entries = challenge.header("ck-removal-entries").unwrap();
    let other = "42".repeat(32);
    challenge.0["headers"]["ck-removal-entries"] =
        json!(format!("{entries},rendezvous:{APP},rendezvous:{other}"));
    let decision = Case::new("phone (off): decide");
    let mut receipt: Value = serde_json::from_str(decision.0["reply"].as_str().unwrap()).unwrap();
    let rows = receipt["entries"].as_array_mut().unwrap();
    for app in [APP, &other] {
        rows.push(json!({"roster":"rendezvous", "device_id":app}));
    }
    assert_eq!(rows.len(), 4);
    for drop_last in [true, false] {
        let mut removal = Removal::new(LAPTOP, 0).unwrap();
        let request = number(removal.next_step().as_ref());
        removal.came(request, challenge.came(), 0);
        let (mut removal, out) = signed_request(removal);
        let mut incomplete = receipt.clone();
        let rows = incomplete["entries"].as_array_mut().unwrap();
        if drop_last {
            rows.pop();
        } else {
            rows.swap(2, 3);
        }
        removal.came(out, reply(&(200, incomplete.to_string())), MINUTE);
        assert!(removal.removed().is_none());
        let Some(Do::Send { number, body }) = removal.next_step() else {
            panic!()
        };
        assert_eq!(body, "the proof");
        removal.came(number, reply(&(200, receipt.to_string())), MINUTE);
        let removed = removal.removed().unwrap();
        assert_eq!(removed.len(), 4);
        assert_eq!(removed[2].id, APP);
        assert_eq!(removed[3].id, other);
    }
}

#[test]
fn a_day_later_the_question_is_asked_anew() {
    let (mut removal, out) = sending();
    removal.came(out, Came::Lost, MINUTE);
    let order = removal.next_step();
    removal.came(number(order.as_ref()), Came::Lost, MINUTE);
    let next_day = 25 * 60 * MINUTE;
    assert!(removal.press(next_day));
    let order = removal.next_step();
    assert!(matches!(order, Some(Do::Ask { .. })));
    let gone = Case::new("phone: target already gone");
    removal.came(number(order.as_ref()), gone.came(), next_day);
    assert_eq!(title(&removal), "Laptop is no longer in this list");
    assert_eq!(removal.removed(), None);
}

#[test]
fn a_request_that_never_left_changed_nothing() {
    let (mut removal, out) = sending();
    removal.came(out, Came::NotSent, MINUTE);
    assert_eq!(title(&removal), "Remove Laptop from your account?");
    assert!(works(&removal) && removal.press(MINUTE));
    assert!(matches!(removal.next_step(), Some(Do::Ask { .. })));
}

#[test]
fn an_unanswered_question_can_be_asked_again() {
    for came in [Came::NotSent, Came::Lost] {
        let mut removal = Removal::new(LAPTOP, 0).unwrap();
        let order = removal.next_step();
        removal.came(number(order.as_ref()), came, 0);
        let page = removal.page(&say());
        assert_eq!(page.button.unwrap().press, Press::TryAgain);
        assert_eq!(removal.next_step(), None);
        assert!(removal.press(0));
        assert!(matches!(removal.next_step(), Some(Do::Ask { .. })));
    }
}

/// The press on a phone without an approval key, with the key's making on its way.
fn making_a_key() -> (Removal, u64) {
    let mut removal = Removal::without_key(LAPTOP, 0).unwrap();
    assert_eq!(
        removal.next_step(),
        None,
        "the account answers only a phone with a key"
    );
    assert!(works(&removal) && lines(&removal).is_empty());
    assert!(removal.press(MINUTE) && removal.is_busy() && !works(&removal));
    let order = removal.next_step();
    assert!(matches!(order, Some(Do::MakeKey { .. })));
    (removal, number(order.as_ref()))
}

#[test]
fn a_phone_that_never_approved_anything_makes_its_key_and_removes_with_one_press() {
    let (mut removal, key) = making_a_key();
    removal.key_made(key, Keyed::Made, 2 * MINUTE);
    let order = removal.next_step();
    assert!(matches!(order, Some(Do::Ask { .. })) && removal.is_busy());
    let answer = Case::new("phone (off): challenge");
    removal.came(number(order.as_ref()), answer.came(), 2 * MINUTE);
    let order = removal.next_step();
    assert!(matches!(order, Some(Do::Sign { .. })));
    let signed = Signed::Body("the proof".into());
    removal.signed(number(order.as_ref()), signed, 2 * MINUTE);
    let order = removal.next_step();
    let answer = Case::new("phone (off): decide");
    removal.came(number(order.as_ref()), answer.came(), 2 * MINUTE);
    assert!(removal.removed().is_some(), "the account's receipt counts");
}

#[test]
fn what_the_person_could_not_read_before_the_key_was_made_is_read_before_anything_is_signed() {
    let (mut removal, key) = making_a_key();
    removal.key_made(key, Keyed::Made, MINUTE);
    let order = removal.next_step();
    let answer = Case::new("phone (off): challenge");
    let Came::Reply(reply) = answer.came() else {
        unreachable!()
    };
    let last = Came::Reply(Reply {
        last_approver: Some("true"),
        ..reply
    });
    removal.came(number(order.as_ref()), last, MINUTE);
    assert_eq!(removal.next_step(), None);
    assert!(works(&removal) && !removal.is_busy());
    assert_eq!(
        lines(&removal),
        ["After this, none of your devices can approve a new one."]
    );
    assert!(removal.press(MINUTE));
    assert!(matches!(removal.next_step(), Some(Do::Sign { .. })));
}

#[test]
fn without_a_key_the_question_stays_and_says_why() {
    let screen_lock = "This phone has no screen lock, so it can’t check that it’s you. Set one up in Settings first.";
    let passcode = "This phone has no passcode, so it can’t check that it’s you. Set one up in Settings first.";
    for (end, line) in [
        (Keyed::Stopped, None),
        (
            Keyed::Unreached,
            Some("Your account didn’t answer, so nothing can be removed now."),
        ),
        (Keyed::NoLock(Lock::Passcode), Some(passcode)),
        (Keyed::NoLock(Lock::ScreenLock), Some(screen_lock)),
        (
            Keyed::Refused(Refusal::NoKey),
            Some("This phone can’t approve anything for your account yet."),
        ),
        (
            Keyed::Refused(Refusal::TooMany),
            Some("There were too many tries. Try again later."),
        ),
        (
            Keyed::Refused(Refusal::Other),
            Some("Your account refused this."),
        ),
    ] {
        let (mut removal, key) = making_a_key();
        removal.key_made(key + 1, Keyed::Made, MINUTE);
        assert!(removal.is_busy(), "an old end changes nothing");
        removal.key_made(key, end, MINUTE);
        assert_eq!(removal.next_step(), None, "{end:?}");
        assert_eq!(title(&removal), "Remove Laptop from your account?");
        assert_eq!(lines(&removal), line.into_iter().collect::<Vec<_>>());
        // The next press begins with the key again, which may be registered by now.
        assert!(removal.press(MINUTE) && lines(&removal).is_empty());
        assert!(matches!(removal.next_step(), Some(Do::MakeKey { .. })));
    }
    let (mut removal, key) = making_a_key();
    removal.key_made(key, Keyed::Refused(Refusal::PhoneRemoved), MINUTE);
    assert_eq!(title(&removal), "Laptop wasn’t removed");
}

#[test]
fn a_client_library_carries_the_first_press_over_and_no_later_one() {
    let press = |last_approver| {
        let mut m: Client = Removal::without_key(LAPTOP, 0).unwrap().managed().unwrap();
        let shown = m.page(&say()).1;
        assert!(m.next_step(0).is_none() && m.press(shown, 0));
        let Some(Operation::MakeKey(key)) = m.next_step(0) else {
            panic!()
        };
        m.key_made(key, Keyed::Made, 0);
        let Some(Operation::Prepare(number)) = m.next_step(0) else {
            panic!()
        };
        let preview = Preview {
            last_approver,
            ..preview(7)
        };
        m.prepared(number, Ok(preview), 0);
        m
    };
    let mut m = press(false);
    let Some(Operation::Confirm(number, 7)) = m.next_step(0) else {
        panic!()
    };
    let confirmed = Decision::Confirmed {
        finished: true,
        whole: true,
        entries: preview(7).entries,
    };
    m.decided(number, confirmed, 0);
    assert!(
        m.state().removed().is_some(),
        "the account's receipt counts"
    );

    let mut m = press(false);
    let Some(Operation::Confirm(number, 7)) = m.next_step(0) else {
        panic!()
    };
    // After a stop, the account is asked anew. That answer waits for a press of its own.
    m.decided(number, Decision::Cancelled, 0);
    let Some(Operation::Prepare(number)) = m.next_step(0) else {
        panic!()
    };
    m.prepared(number, Ok(preview(8)), 0);
    assert!(m.next_step(0).is_none() && works(m.state()));
    assert!(press(true).next_step(0).is_none());
}

#[test]
fn stopping_the_check_leaves_the_question() {
    let mut removal = asked();
    removal.press(0);
    let order = removal.next_step();
    removal.signed(number(order.as_ref()), Signed::Stopped, 0);
    assert!(works(&removal) && !removal.is_busy());
    assert_eq!(removal.next_step(), None);
    assert!(removal.press(0));
    assert!(matches!(removal.next_step(), Some(Do::Sign { .. })));
}

#[test]
fn an_end_with_an_old_number_changes_nothing() {
    let mut removal = asked();
    removal.press(0);
    let sign = number(removal.next_step().as_ref());
    removal.signed(sign - 1, Signed::NoKey, 0);
    removal.came(sign, Came::Lost, 0);
    removal.signed(sign, Signed::Stopped, 0);
    let before = removal.clone();
    removal.signed(sign, Signed::Body("late".into()), 0);
    assert_eq!(removal, before);
}

#[test]
fn every_refusal_has_its_own_end() {
    for (came, title_text, body) in [
        (
            refused(403, "target_not_allowed"),
            "This phone can’t remove it",
            "Remove a phone on one of your computers.",
        ),
        (
            refused(429, "challenge_limit"),
            "Laptop wasn’t removed",
            "There were too many tries. Try again later.",
        ),
        (
            refused(403, "action_key_required"),
            "Laptop wasn’t removed",
            "This phone can’t approve anything for your account yet.",
        ),
        (
            refused(401, "approver_removed"),
            "Laptop wasn’t removed",
            "This phone was removed from your account.",
        ),
        (
            refused(404, "removal_not_found"),
            "Laptop wasn’t removed",
            "Your account refused this.",
        ),
        (
            refused(409, "removal_self"),
            "Laptop wasn’t removed",
            "Your account refused this.",
        ),
        (
            (405, String::new()),
            "Laptop wasn’t removed",
            "Your account refused this.",
        ),
    ] {
        let mut early = Removal::new(LAPTOP, 0).unwrap();
        let order = early.next_step();
        early.came(number(order.as_ref()), reply(&came), 0);
        let (mut late, out) = sending();
        late.came(out, reply(&came), 0);
        // Before anything is signed, a phone without a key gets to make one.
        let makes_a_key = came.1.contains("action_key_required");
        for removal in [(!makes_a_key).then_some(early), Some(late)]
            .into_iter()
            .flatten()
        {
            let page = removal.page(&say());
            assert_eq!(text(&page.title), title_text, "{came:?}");
            assert_eq!(text(&page.text.unwrap()), body, "{came:?}");
            assert!(page.button.is_none() && page.cards.is_empty());
        }
    }
}

#[test]
fn every_other_entry_of_a_computer_is_shown_and_nothing_else() {
    let (mut removal, out) = sending();
    let row = |id, platform, serves| Listed {
        id,
        platform,
        serves,
    };
    let list = [
        row(LAPTOP, "macos", true),
        row("a", "linux", true),
        row(APP, "macos", false),
        row("b", "windows", false),
        row("c", "ios", false),
        row("d", "android", false),
    ];
    assert!(
        removal.others_left(&list).is_empty(),
        "nothing was removed yet"
    );
    removal.came(out, Case::new("phone (off): decide").came(), 0);
    assert_eq!(removal.others_left(&list), [APP, "b"]);

    // Removing one of them opens the same question. Its end leaves that one out.
    let mut app = Removal::new(APP, 0).unwrap();
    let order = app.next_step();
    app.came(
        number(order.as_ref()),
        Case::new("phone: desktop app challenge").came(),
        0,
    );
    // The account can't distinguish an older computer from an app. A connection
    // therefore needs the full warning even when the phone knows no Fonsos there.
    for language in Language::ALL {
        let context = Say {
            language,
            fonsos: &[],
            loses: false,
            keys: None,
            ..say()
        };
        let question = app.page(&context);
        assert_eq!(question, asked().page(&context));
        let [Card::List { .. }, Card::List { points, .. }] = question.cards.as_slice() else {
            panic!("both warning lists must be visible in {language:?}")
        };
        assert_eq!(points.len(), 2);
        let backup = text(&points[1]);
        assert!(!backup.is_empty());
        if language == Language::English {
            assert_eq!(
                backup,
                "If it used your cloud backup, it may still be able to read your backups."
            );
        }
    }
    let page = app.page(&say());
    assert_eq!(text(&page.title), "Remove Laptop from your account?");
    assert_eq!(page, asked().page(&say()));
    app.press(0);
    let order = app.next_step();
    app.signed(number(order.as_ref()), Signed::Body("the proof".into()), 0);
    let order = app.next_step();
    app.came(
        number(order.as_ref()),
        Case::new("phone: desktop app removal").came(),
        0,
    );
    assert_eq!(app.others_left(&list), ["b"]);
    let page = app.page(&say());
    assert_eq!(text(&page.title), "Laptop’s connection was removed");
}

#[test]
fn one_entry_never_reads_as_the_whole_computer() {
    let mut removal = Removal::new(LAPTOP, 0).unwrap();
    let order = removal.next_step();
    let mut challenge = Case::new("phone (off): challenge");
    challenge.0["headers"]["ck-removal-scope"] = json!("entry");
    challenge.0["headers"]["ck-removal-entries"] = json!(format!("rendezvous:{LAPTOP}"));
    removal.came(number(order.as_ref()), challenge.came(), 0);
    let (mut removal, out) = signed_request(removal);
    let recorded = Case::new("phone (off): decide");
    let mut entry: Value = serde_json::from_str(recorded.0["reply"].as_str().unwrap()).unwrap();
    entry["scope"] = json!("entry");
    entry["removal"]["state"] = json!("retiring");
    entry["entries"].as_array_mut().unwrap().truncate(1);
    removal.came(out, reply(&(200, entry.to_string())), 0);
    let page = removal.page(&say());
    assert_eq!(text(&page.title), "Laptop’s connection was removed");
    assert!(text(&page.text.unwrap()).starts_with("Its other entry may still be in your account."));
    assert!(removal.removed().is_some(), "this phone lets go of it, too");
}

#[test]
fn the_fonsos_stand_in_their_order() {
    let last = |fonsos: &[&str]| {
        let page = asked().page(&Say { fonsos, ..say() });
        let Card::List { points, .. } = &page.cards[1] else {
            panic!()
        };
        text(points.last().unwrap())
    };
    assert!(last(&["Cedar", "Mae", "Juniper"]).starts_with("Cedar, Mae and Juniper. They"));
    assert!(last(&["Cedar", "Mae", "Juniper", "Rowan"]).starts_with("Cedar, Mae and 2 more. They"));
}

#[test]
fn only_a_device_of_the_account_can_be_asked_about() {
    for id in ["", "7B0D", &LAPTOP.to_uppercase(), &LAPTOP[1..]] {
        assert!(Removal::new(id, 0).is_none(), "{id}");
    }
}

/// An app whose client library reads the replies itself has only the status and the code left.
#[test]
fn a_refusal_read_by_a_client_library_is_the_same_one() {
    for (status, code, expected) in [
        (404, "target_not_found", Refusal::Gone),
        (409, "removal_changed", Refusal::Changed),
        (409, "challenge_expired", Refusal::TooLate),
        (403, "target_not_allowed", Refusal::NotAllowed),
        (429, "challenge_limit", Refusal::TooMany),
        (403, "action_key_required", Refusal::NoKey),
        (401, "approver_removed", Refusal::PhoneRemoved),
        (404, "removal_not_found", Refusal::Other),
        // A code counts only with its own status.
        (500, "target_not_found", Refusal::Other),
    ] {
        assert_eq!(Refusal::of(status, code), expected, "{status} {code}");
    }
}

#[test]
fn an_account_that_knows_no_key_of_this_phone_lets_it_make_one() {
    let refusal = || {
        Came::Reply(Reply {
            status: 403,
            body: br#"{"error":"action_key_required"}"#,
            scope: None,
            entries: None,
            last_approver: None,
        })
    };
    let mut removal = Removal::new(LAPTOP, 0).unwrap();
    let order = removal.next_step();
    removal.came(number(order.as_ref()), refusal(), MINUTE);
    assert!(works(&removal) && lines(&removal).is_empty());
    assert!(removal.press(MINUTE));
    let order = removal.next_step();
    assert!(matches!(order, Some(Do::MakeKey { .. })));

    // Said again after the key was made, the question stays with a line, and nothing goes round by itself.
    removal.key_made(number(order.as_ref()), Keyed::Made, MINUTE);
    let order = removal.next_step();
    removal.came(number(order.as_ref()), refusal(), MINUTE);
    assert_eq!(removal.next_step(), None);
    assert_eq!(
        lines(&removal),
        ["This phone can’t approve anything for your account yet."]
    );
    assert!(works(&removal));
}
