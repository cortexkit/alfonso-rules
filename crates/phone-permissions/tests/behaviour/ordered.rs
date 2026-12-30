use phone_permissions::{CannotRevokeAll, revoke_all_params};
use serde_json::{Value, json};

fn scoped(body: &Value, id: &str) -> Result<Value, CannotRevokeAll> {
    let params = revoke_all_params("plexus", id, body.to_string().as_bytes())?;
    Ok(serde_json::from_str(&params).unwrap())
}

fn served_list() -> Value {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../fixtures/permissions-fleet-v1/served-list-applied.json"
    ))
    .unwrap();
    fixture["reply"].clone()
}

#[test]
fn a_shared_revoke_matches_the_recording_and_ignores_a_deny_with_the_same_id() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../fixtures/permissions-last-read-v1/revoke-shared-all-computers.json"
    ))
    .unwrap();
    let mut reply = fixture["read"]["reply"].clone();
    reply["modules"][0]["grants"][1]["id"] = "mail-shared".into();
    let wrapped = json!({ "result": reply });
    assert_eq!(
        scoped(&wrapped, "mail-shared"),
        Ok(fixture["revoke"]["request"].clone())
    );
}

#[test]
fn a_shared_revoke_requires_exactly_one_identifiable_allow_row() {
    use CannotRevokeAll::UnclearTarget;
    let mut reply = served_list();
    assert_eq!(scoped(&reply, "other"), Err(UnclearTarget));
    let rows = reply["modules"][0]["grants"].as_array_mut().unwrap();
    let row = rows[0].clone();
    rows.push(row.clone());
    assert_eq!(scoped(&reply, "provider-row"), Err(UnclearTarget));
    for (field, invalid) in [("grant_id", json!(123)), ("row_key", json!(" "))] {
        let mut bad = row.clone();
        bad["fleet"][field] = invalid;
        reply["modules"][0]["grants"] = json!([bad]);
        assert_eq!(scoped(&reply, "provider-row"), Err(UnclearTarget));
    }
    reply["modules"][0]["grants"][0]["effect"] = "deny".into();
    assert_eq!(scoped(&reply, "provider-row"), Err(UnclearTarget));
}

/// "There isn't one" would be too much: the module isn't there yet.
#[test]
fn a_module_that_is_missing_while_its_computer_starts_is_not_an_empty_one() {
    for (more, expected) in [
        (json!({}), CannotRevokeAll::UnclearTarget),
        (
            json!({"catalog_incomplete": true}),
            CannotRevokeAll::NotListed,
        ),
    ] {
        let mut reply = served_list();
        reply["modules"] = json!([]);
        reply
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        assert_eq!(scoped(&reply, "provider-row"), Err(expected));
    }
}

#[test]
fn a_shared_revoke_requires_the_computer_to_offer_it_in_a_fresh_list() {
    let mut reply = served_list();
    let fleet = &mut reply["modules"][0]["grants"][0]["fleet"];
    fleet.as_object_mut().unwrap().remove("revoke_all");
    assert_eq!(
        scoped(&reply, "provider-row"),
        Err(CannotRevokeAll::NotOffered)
    );
    for disabled in [json!(false), json!("true")] {
        reply["modules"][0]["grants"][0]["fleet"]["revoke_all"] = disabled;
        assert_eq!(
            scoped(&reply, "provider-row"),
            Err(CannotRevokeAll::NotOffered)
        );
    }
    let mut reply = served_list();
    let module = &mut reply["modules"][0];
    module["last_read"] = json!({"grants": module["grants"]});
    module["status"] = "unreachable".into();
    assert_eq!(
        scoped(&reply, "provider-row"),
        Err(CannotRevokeAll::NotListed)
    );
}
