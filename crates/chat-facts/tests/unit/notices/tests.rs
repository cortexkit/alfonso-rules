use super::*;

/// Prefrontal delivers the notice of another module with a wake that says whose it
/// is. That module's card may stand for the wake, and no third one's. It never
/// stands for a wake that brought more, which nobody would see.
#[test]
fn a_card_stands_only_where_its_writer_and_the_whole_wake_allow_it() {
    let recorded = |change: fn(&mut Value)| {
        let mut reply: Value = serde_json::from_str(fixture!(
            "phone-reader-wake-notice-record-v2/02-wake-records.json"
        ))
        .unwrap();
        change(&mut reply["result"]);
        let body = reply.to_string().into_bytes();
        let wakes = crate::wake::decode(&body).unwrap();
        let cards = crate::wake::decode_notices(&body).unwrap();
        let at = Location::Message("msg_2");
        let belongs = |sender| card_belongs_to_row(at, sender, wakes.get("msg_2"), &cards["msg_2"]);
        (belongs("prefrontal"), belongs("other"), belongs("aft"))
    };
    assert_eq!(recorded(|_| ()), (true, true, true));
    // The card is of a module that the wake doesn't name.
    let third = recorded(|reply| reply["notices"]["msg_2"]["sender"] = "other".into());
    assert_eq!(third, (false, true, false));
    let two = recorded(|reply| {
        let items = reply["messages"]["msg_2"]["items"].as_array_mut().unwrap();
        items.push(items[0].clone());
    });
    assert_eq!(two, (false, false, true));
}

/// A file of Occipital's `phone-reader-notices-v1`, as tagged.
fn sample(name: &str) -> Vec<u8> {
    let path = format!(
        "{}/fixtures/phone-reader-notices-v1/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

#[test]
fn notices_read_by_call_in_delivery_order() {
    let calls = decode(&sample("02-notices.json")).unwrap();
    assert_eq!(calls.len(), 2, "a call no notice rode is left out");
    assert_eq!(calls["ck_one"].len(), 1);
    assert_eq!(calls["ck_one"][0].sender, "magic-context");
    assert_eq!(
        calls["ck_one"][0].delivered_as.as_deref(),
        Some("tool_result")
    );
    let two: Vec<&str> = calls["ck_two"].iter().map(|n| n.sender.as_str()).collect();
    assert_eq!(two, ["prefrontal-core", "example-notifier"]);
    assert_eq!(calls["ck_two"][0].text, "[WK R1]");
    let after = decode(&sample("05-notices-after-hint.json")).unwrap();
    assert!(after["ck_three"][0].text.starts_with("Context is at 71%"));
}

/// A notice that rode a call can carry the agent whose words it is, as a
/// peer's message does, in Occipital's `phone-reader-notices-v2`.
#[test]
fn a_riding_notice_names_the_agent_it_speaks_for() {
    let path = format!(
        "{}/fixtures/phone-reader-notices-v2/02-notices-speaks-for.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let calls = decode(&std::fs::read(path).unwrap()).unwrap();
    let notice = &calls["ck_one"][0];
    assert_eq!(notice.sender, "prefrontal-core");
    assert_eq!(
        notice.speaks_for.as_ref().map(|s| s.agent_id.as_str()),
        Some("agent_example_peer")
    );
    let own = decode(&sample("02-notices.json")).unwrap();
    assert!(own["ck_one"][0].speaks_for.is_none());
}
