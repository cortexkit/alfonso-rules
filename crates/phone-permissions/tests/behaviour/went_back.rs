use crate::support::*;

fn recorded(name: &str) -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/permissions-went-back-v1")
        .join(name);
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

fn take(all: &mut Permissions, ask: Ask, reply: &Value) -> Taken {
    all.heard(ask.id, Came::Answer(reply.to_string().as_bytes()), NOW)
}

#[test]
fn restores_are_kept_with_the_list_and_dismissed_only_by_number() {
    let first = recorded("list-phone.json");
    let unchanged = recorded("unchanged.json");
    let seen = recorded("seen.json");
    let later = recorded("list-after-seen.json");
    let mut all = paired(2);
    let one = key(0);
    let two = key(1);
    let ask = all.ask(&one).unwrap();
    let sent: Value = serde_json::from_str(&ask.params).unwrap();
    assert!(
        sent["clientFeatures"]
            .as_array()
            .unwrap()
            .contains(&first["request"]["clientFeatures"][0])
    );
    assert!(take(&mut all, ask, &first["reply"]).list_changed);
    let ask = all.ask(&two).unwrap();
    assert!(take(&mut all, ask, &first["reply"]).list_changed);

    let kept = all.to_keep(&one).unwrap();
    let mut restored = paired(2);
    assert!(restored.restore(&one, &kept));
    let page = restored.page();
    let notice = &page.went_back[0];
    let number = seen["request"]["noticed_at_ms"].as_i64().unwrap();
    assert_eq!(notice.noticed_at_ms, number);
    assert_eq!(notice.to_ms, 1_797_796_800_000);
    assert!(!notice.can_dismiss);
    assert!(restored.dismiss_went_back(&one, number).is_none());

    assert!(all.can_dismiss_went_back(std::slice::from_ref(&one)));
    let shown = all.page().went_back;
    assert_eq!(
        (&shown[0].computer.key, &shown[1].computer.key),
        (&one, &two)
    );
    assert!(shown[0].can_dismiss && !shown[1].can_dismiss);
    assert!(all.dismiss_went_back(&one, number - 1).is_none());
    let ack = all.dismiss_went_back(&one, number).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&ack.params()).unwrap(),
        seen["request"]
    );
    assert!(all.dismiss_went_back(&one, number).is_none());
    assert_eq!(all.page().went_back, [shown[1].clone()]);
    assert_eq!(all.to_keep(&one).unwrap(), kept);

    let ask = all.went_back_seen_ended(&ack, false).unwrap();
    assert_eq!(all.page().went_back, shown);
    assert_eq!(
        serde_json::from_str::<Value>(&ask.params).unwrap()["since_version"],
        unchanged["request"]["since_version"]
    );
    assert!(!take(&mut all, ask, &unchanged["reply"]).list_changed);
    assert_eq!(all.page().went_back, shown);

    let ack = all.dismiss_went_back(&one, number).unwrap();
    let ask = all.went_back_seen_ended(&ack, true).unwrap();
    assert!(!take(&mut all, ask, &unchanged["reply"]).list_changed);
    assert_eq!(all.page().went_back, shown, "only the list decides");

    let ack = all.dismiss_went_back(&one, number).unwrap();
    let ask = all.went_back_seen_ended(&ack, true).unwrap();
    assert!(take(&mut all, ask, &later["reply"]).list_changed);
    assert_eq!(all.page().went_back, [shown[1].clone()]);
}

#[test]
fn an_unreadable_restore_notice_does_not_cost_the_list() {
    let mut all = paired(1);
    let mut reply = recorded("list-phone.json")["reply"].clone();
    reply["went_back"]["noticed_at_ms"] = json!("unknown");
    let ask = all.ask(&key(0)).unwrap();
    let result = take(&mut all, ask, &reply);
    assert!(result.list_changed && result.unexpected.is_none());
    assert!(!all.page().holders.is_empty());
    assert!(all.page().went_back.is_empty());

    let mut disk: Value = serde_json::from_slice(&all.to_keep(&key(0)).unwrap()).unwrap();
    disk["went_back"] = reply["went_back"].clone();
    let mut restored = paired(1);
    assert!(restored.restore(&key(0), disk.to_string().as_bytes()));
    assert!(!restored.page().holders.is_empty());
    assert!(restored.page().went_back.is_empty());
}
