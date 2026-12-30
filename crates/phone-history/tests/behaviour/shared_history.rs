use crate::support::*;

#[test]
fn a_late_refresh_replaces_the_old_round_after_timeout() {
    let mut phone = only(entry("before-refresh", NOON - 1));
    assert_eq!(phone.ids(), ["before-refresh"]);
    phone.history.refresh(phone.now);
    let [refresh]: [Ask; 1] = phone.asks().try_into().expect("only one refresh");
    assert!(phone.page().is_refreshing);
    assert_eq!(phone.ids(), ["before-refresh"]);

    let deadline = phone.history.wake_at().expect("refresh deadline");
    phone.waits(deadline - phone.now);
    assert!(!phone.page().is_refreshing);
    assert_eq!(phone.ids(), ["before-refresh"]);
    assert!(phone.asks().is_empty());

    phone.hears(
        &refresh,
        &json!({"entries": [entry("from-refresh", NOON + 1)], "servedAtMs": NOON + 1}),
    );
    assert_eq!(phone.ids(), ["from-refresh"]);
    assert!(phone.page().notes.is_empty());
    assert!(phone.asks().is_empty());
}
