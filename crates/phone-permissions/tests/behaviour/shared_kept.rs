use crate::support::*;

#[test]
fn failed_kept_row_retains_the_listing_computer_without_a_self_entry() {
    let mut failed = shared("grant", &["removed", "applied"]);
    failed["fleet"]["computers"]
        .as_array_mut()
        .unwrap()
        .remove(0);
    failed["revoke"] = json!({"scope": "all_computers", "failed": {"code": "signer_removed"}});
    let mut all = paired(2);
    hears(&mut all, 0, &vault("failed", &[failed]), NOW);
    let shown = only(&all);
    let [place] = shown.places.as_slice() else {
        panic!("one listing computer")
    };
    assert_eq!(place.computer.key, key(0));
    let PlaceState::Kept(Kept::Failed { on }) = &place.state else {
        panic!("failed removal on the listing computer")
    };
    let [other] = &**on else {
        panic!("one reported fleet peer: {on:?}")
    };
    assert_eq!(other.computer.paired.as_ref().unwrap().key, key(1));
}

#[test]
fn kept_then_live_same_label_never_accepts_the_old_tap() {
    let original = shared("grant", &["applied"]);
    let kept = with(
        original.clone(),
        json!({"revoke": {"scope": "this_computer"}}),
    );
    let mut replacement = original.clone();
    replacement["fleet"]["grant_id"] = json!("2".repeat(32));
    let end = End::Refused("permission_row_changed", None);
    for end_before_kept in [true, false] {
        let mut all = one_with(std::slice::from_ref(&original));
        let ask = |all: &mut Permissions| {
            let asks = all.press(&only(all).key);
            assert_eq!(asks.len(), 1);
            let _ = all.heard(
                asks[0].id,
                Came::Answer(&vault("original", std::slice::from_ref(&original))),
                NOW,
            );
            question(all)
        };
        let first = ask(&mut all);
        let calls = all.confirm(first.id, &first.choices[0]);
        assert_eq!(calls.len(), 1);
        let _ = all.ended(calls[0].id, End::NotKnown);
        // The retry reads the still-live row before the kept state or final refusal arrives.
        let old = ask(&mut all);
        if end_before_kept {
            let _ = all.ended(calls[0].id, end);
        }
        hears(
            &mut all,
            0,
            &vault("kept", std::slice::from_ref(&kept)),
            NOW,
        );
        if !end_before_kept {
            let _ = all.ended(calls[0].id, end);
        }
        assert_eq!(states(&only(&all)), [PlaceState::Kept(Kept::Here)]);
        assert!(all.confirm(old.id, &old.choices[0]).is_empty());

        hears(
            &mut all,
            0,
            &vault("new", std::slice::from_ref(&replacement)),
            NOW,
        );
        assert_eq!(only(&all).subject, old.subject);
        let asks = all.press(&only(&all).key);
        assert_eq!(asks.len(), 1);
        let _ = all.heard(asks[0].id, Came::Answer(&unchanged("new")), NOW);
        let current = question(&all);
        assert!(all.confirm(old.id, &old.choices[0]).is_empty());
        let calls = all.confirm(current.id, &current.choices[0]);
        assert_eq!(calls.len(), 1);
        let params: Value = serde_json::from_str(&calls[0].params).unwrap();
        assert_eq!(params["targets"][0]["grant_id"], "2".repeat(32));
    }
}
