use super::*;

/// A sample's reply body, as the service served it.
fn served(sample: &str) -> Vec<u8> {
    let value: Value = serde_json::from_str(sample).unwrap();
    serde_json::to_vec(&value["response"]).unwrap()
}

#[test]
fn states_read_every_state_and_both_part_lists() {
    let States::Ready {
        compartments,
        messages,
        unreadable,
        ..
    } = states(&served(fixture!(
        "mc-app-read/context.states/matrix-standalone.json"
    )))
    .unwrap()
    else {
        panic!("ready")
    };
    assert!(unreadable.is_empty(), "{unreadable:?}");
    assert_eq!(
        compartments[0].last_message_id.as_deref(),
        Some("summarized")
    );
    let by_id = |id: &str| messages.iter().find(|m| m.message_id == id).unwrap();
    assert_eq!(by_id("raw").state, State::Raw);
    assert_eq!(
        (
            by_id("summarized").state.clone(),
            by_id("summarized").compartment_id.as_deref()
        ),
        (State::Summarized, Some("1"))
    );
    assert_eq!(
        (
            by_id("before").state.clone(),
            by_id("before").outside_reason.as_deref()
        ),
        (State::Outside, Some("before_first_compartment"))
    );
    let stamp = &by_id("stamp").stamped_parts[0];
    assert_eq!(
        (
            stamp.part_ref.clone(),
            stamp.size.tokens,
            stamp.stage.as_str()
        ),
        (PartRef::Index(2), Some(16), "queued")
    );
    let partial = &by_id("partial").dropped_parts[0];
    assert_eq!(
        (partial.part_ref.clone(), partial.size.tokens),
        (PartRef::Index(4), None)
    );
}

#[test]
fn every_part_address_and_split_side_is_read() {
    let States::Ready { messages, .. } = states(&served(fixture!(
        "mc-app-read/context.states/part-refs-pi.json"
    )))
    .unwrap() else {
        panic!("ready")
    };
    let refs: Vec<_> = messages
        .iter()
        .flat_map(|m| m.dropped_parts.iter().map(|d| d.part_ref.clone()))
        .collect();
    assert!(refs.iter().any(|r| matches!(r, PartRef::TextOrdinal(_))));
    assert!(refs.iter().any(|r| matches!(r, PartRef::ContentKey(_))));
    assert!(refs.iter().any(|r| matches!(r, PartRef::Index(_))));

    let States::Ready { messages, .. } = states(&served(fixture!(
        "mc-app-read/context.states/part-refs-mode3.json"
    )))
    .unwrap() else {
        panic!("ready")
    };
    assert!(messages.iter().any(|m| {
        m.stamped_parts
            .iter()
            .any(|s| s.part_ref == PartRef::PartKey("prt_3a".into()))
    }));

    let States::Ready {
        messages,
        compartments,
        ..
    } = states(&served(fixture!(
        "mc-app-read/context.states/split-sides.json"
    )))
    .unwrap()
    else {
        panic!("ready")
    };
    // A span may leave a bound unnamed.
    assert_eq!(compartments[0].first_message_id, None);
    let sides: Vec<_> = messages
        .iter()
        .filter_map(|m| m.split.as_ref().map(|s| s.side.as_str()))
        .collect();
    assert_eq!(sides, ["end", "start", "middle"]);
    let middle = messages
        .iter()
        .find_map(|m| m.split.clone().filter(|s| s.side == "middle"))
        .unwrap();
    assert_eq!(
        (middle.from, middle.through),
        (Some(PartRef::Index(2)), Some(PartRef::Index(3)))
    );
}

#[test]
fn an_unchanged_reply_has_no_rows_and_one_bad_row_does_not_lose_the_others() {
    let unchanged = states(&served(fixture!(
        "mc-app-read/context.states/unchanged.json"
    )))
    .unwrap();
    assert!(matches!(unchanged, States::Unchanged { .. }));

    let mut sample: Value = serde_json::from_str(fixture!(
        "mc-app-read/context.states/matrix-standalone.json"
    ))
    .unwrap();
    let total = sample["response"]["messages"].as_array().unwrap().len();
    sample["response"]["messages"][0]["state"] = Value::from(7);
    let States::Ready {
        messages,
        unreadable,
        ..
    } = states(&serde_json::to_vec(&sample["response"]).unwrap()).unwrap()
    else {
        panic!("ready")
    };
    assert_eq!((messages.len(), unreadable.len()), (total - 1, 1));
}

/// From `mc-app-read-samples-v23` on, a `context.states` reply no longer
/// carries `session_kind`. The reader never took that member: both of the
/// set's states samples, the local one and the one a paired computer
/// serves, read whole.
#[test]
fn states_read_without_the_session_kind_member() {
    for raw in [
        fixture!("mc-app-read-samples-v26/states.json"),
        fixture!("mc-app-read-samples-v26/fed-app-context-states.json"),
    ] {
        let sample: Value = serde_json::from_str(raw).unwrap();
        assert!(
            sample["response"]["result"].get("session_kind").is_none(),
            "the sample still carries the member"
        );
        let body = result_of(
            &serde_json::to_vec(&sample["response"]).unwrap(),
            crate::Language::English,
        )
        .unwrap();
        let States::Ready {
            messages,
            unreadable,
            ..
        } = states(&body).unwrap()
        else {
            panic!("ready states");
        };
        assert!(unreadable.is_empty(), "{unreadable:?}");
        let sent = sample["response"]["result"]["messages"]
            .as_array()
            .unwrap()
            .len();
        assert!(sent > 0, "the sample holds messages");
        assert_eq!(messages.len(), sent);
    }
}

/// `mc-app-read-samples-v24` adds the mark of a part the host stored
/// but the model never received. The tagged states sample reads whole,
/// with the mark on the call that never ran and on the words after it,
/// and on nothing in the reply that completed.
#[test]
fn the_tagged_states_sample_marks_the_parts_the_model_never_received() {
    let sample: Value =
        serde_json::from_str(fixture!("mc-app-read-samples-v26/states-not-sent.json")).unwrap();
    let body = result_of(
        &serde_json::to_vec(&sample["response"]).unwrap(),
        crate::Language::English,
    )
    .unwrap();
    let States::Ready {
        messages,
        unreadable,
        ..
    } = states(&body).unwrap()
    else {
        panic!("ready states");
    };
    assert!(unreadable.is_empty(), "{unreadable:?}");
    let marks = |id: &str| -> Vec<(String, bool, Option<u64>)> {
        messages
            .iter()
            .find(|m| m.message_id == id)
            .and_then(|m| m.items.clone())
            .unwrap_or_else(|| panic!("no items for {id}"))
            .into_iter()
            .map(|item| (item.kind, item.not_sent, item.tokens))
            .collect()
    };
    assert_eq!(marks("completed-reply"), [("text".into(), false, Some(6))]);
    assert_eq!(
        marks("cut-reply"),
        [
            ("tool".into(), true, Some(0)),
            ("text".into(), true, Some(0))
        ]
    );
}

#[test]
fn state_items_keep_user_text_origins() {
    let mut sample: Value =
        serde_json::from_str(fixture!("mc-app-read-samples-v18/states.json")).unwrap();
    let read = |sample: &Value| {
        let body = result_of(
            &serde_json::to_vec(&sample["response"]).unwrap(),
            crate::Language::English,
        )
        .unwrap();
        let States::Ready {
            messages,
            unreadable,
            ..
        } = states(&body).unwrap()
        else {
            panic!("ready states");
        };
        assert!(unreadable.is_empty(), "{unreadable:?}");
        messages
    };
    let messages = read(&sample);
    let item = |id: &str| {
        let message = messages.iter().find(|m| m.message_id == id).unwrap();
        message
            .items
            .as_ref()
            .unwrap()
            .iter()
            .find(|item| item.part_ref == PartRef::PartKey("p".into()))
            .unwrap()
    };
    assert_eq!(item("m1").origin, Some(Origin::Person));
    assert_eq!(
        item("m3").origin,
        Some(Origin::Notice {
            sender: "prefrontal".into()
        })
    );
    assert_eq!(item("m2").origin, None, "non-user parts have no origin");
    // Another agent's words, with no notice mark: a lead agent's brief.
    assert_eq!(
        item("m4").origin,
        Some(Origin::Agent {
            agent_id: "agent_brief".into(),
            name: Some("BROCA".into())
        })
    );
    // A notice relaying an agent's post stays a notice from its module.
    assert_eq!(
        item("m5").origin,
        Some(Origin::Notice {
            sender: "prefrontal".into()
        })
    );

    sample["response"]["result"]["messages"][0]["items"][0]["origin"] =
        serde_json::json!({ "kind": "future_origin", "sender": { "module": "future" } });
    let messages = read(&sample);
    assert_eq!(messages.len(), 6, "an unknown origin must not hide a row");
    assert_eq!(
        messages[0].items.as_ref().unwrap()[0].origin,
        Some(Origin::Other("future_origin".into()))
    );
    sample["response"]["result"]["messages"][0]["items"][0]
        .as_object_mut()
        .unwrap()
        .remove("origin");
    assert_eq!(
        read(&sample)[0].items.as_ref().unwrap()[0].origin,
        None,
        "older builds omit origin even on user text"
    );
}
