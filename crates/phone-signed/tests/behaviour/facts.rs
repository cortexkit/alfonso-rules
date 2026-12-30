//! Every fact of every statement, against the owner's own list of them.

use phone_signed::{
    Automation, Destination, Facts, InstallWants, Lasts, Part, RunsOn, Undoable, VaultChange,
    VaultEntries, VaultGrant, VaultRight, Wants, Who,
};
use serde_json::{Map, Value, json};

use crate::{
    requests::cases,
    support::{card_of_statement, signed},
};

fn destination(goes_to: &Destination, methods: &Value) -> Value {
    match goes_to {
        Destination::Key { rules, location } => {
            let rules: Vec<Value> = (rules.iter())
                .map(|rule| {
                    let mut its = json!({"host": rule.host, "path_prefix": rule.path_prefix});
                    if let Some(port) = rule.port {
                        its["port"] = port.into();
                    }
                    its
                })
                .collect();
            json!({"kind": "api_key", "rules": rules, "location": location, "methods": methods})
        }
        Destination::Login { origins } => json!({"kind": "login", "origins": origins}),
        Destination::Sudo { .. } => panic!("a statement about sudo has no destination"),
    }
}

fn length(lasts: &Lasts) -> &'static str {
    match lasts {
        Lasts::Once => "once",
        Lasts::HourFromNow => "hour",
        Lasts::Day => "session",
        Lasts::UntilRevoked => "permanent",
        Lasts::WhileInstalled => "version",
        Lasts::Hour { .. } | Lasts::Until { .. } => panic!("no statement says that"),
    }
}

fn grant(grant: &VaultGrant) -> Value {
    let (kind, value) = match &grant.entries {
        VaultEntries::One(id) => ("exact", id),
        VaultEntries::Category(name) => ("category", name),
    };
    let right = match grant.right {
        VaultRight::Read => "read",
        VaultRight::List => "list",
    };
    json!({"operation": right, "selector": {"kind": kind, "value": value}})
}

/// Our facts in the words of the owner's list.
fn in_the_owners_words(facts: &Facts) -> Value {
    match facts {
        Facts::SecretUse(asked) => {
            let [request] = asked.requests.as_slice() else {
                panic!("one request")
            };
            let says = request.says.as_ref().unwrap();
            let mut all = json!({
                "request_id": request.id,
                "member_id": says.vault.id,
                "asking_member_id": says.asked_from,
                "agent_id": says.asks.fonso.as_ref().map(|fonso| &fonso.id),
                "coverage": if says.workers { "agent_and_workers" } else { "scope" },
                "scope": {
                    "kind": match &says.asks.part {
                        Part::Itself => "head",
                        Part::Worker => "worker",
                        Part::Other(kind) => kind,
                    },
                    "owner": says.asks.chat_owner, "reference": says.asks.chat, "epoch": says.asks.chat_epoch,
                },
                "durations": says.lengths.iter().map(length).collect::<Vec<_>>(),
                "expires_at_ms": says.ends_at_ms,
            });
            let more = match &says.wants {
                Wants::Secret {
                    name,
                    secret_version,
                    goes_to,
                } => json!({
                    "kind": "agent_secret", "secret": {"name": name, "incarnation": secret_version},
                    "destination": destination(goes_to, &Value::Null),
                }),
                Wants::Program {
                    name,
                    secret_version,
                    program,
                    path,
                    file,
                    argument_lines,
                    folder,
                    purpose,
                    expects,
                    undoable,
                } => json!({
                    "kind": "local_program", "workdir": folder,
                    "program": {"kind": "file", "name": program, "path": path, "file": file, "argument_lines": argument_lines,
                        "secret": {"name": name, "incarnation": secret_version}, "purpose": purpose, "expects": expects,
                        "undoable": match undoable { Undoable::Yes => "yes", Undoable::No => "no", Undoable::Unknown => "unknown" }},
                }),
                Wants::Sudo {
                    name,
                    secret_version,
                    user,
                    command,
                    folder,
                    purpose,
                    expects,
                    undoable,
                } => json!({
                    "kind": "local_program", "command": command, "workdir": folder,
                    "program": {
                        "kind": "sudo", "secret": {"name": name, "incarnation": secret_version}, "user": user,
                        "purpose": purpose, "expects": expects,
                        "undoable": match undoable {
                            Undoable::Yes => "yes",
                            Undoable::No => "no",
                            Undoable::Unknown => "unknown",
                        },
                    },
                }),
                Wants::Ssh {
                    key,
                    key_version,
                    fingerprint,
                    user,
                    host,
                    port,
                    command,
                    folder,
                } => json!({
                    "kind": "local_program", "command": command, "workdir": folder,
                    "program": {
                        "kind": "ssh", "user": user, "host": host, "port": port,
                        "key": {"credential_id": key, "incarnation": key_version, "fingerprint": fingerprint},
                    },
                }),
            };
            all.as_object_mut()
                .unwrap()
                .extend(more.as_object().unwrap().clone());
            all
        }
        Facts::Install(install) => {
            let [request] = install.requests.as_slice() else {
                panic!("one request")
            };
            let Automation {
                flow_id,
                install_id,
                version,
                code_hash,
                computer: None,
            } = &install.automation
            else {
                panic!("a statement doesn't name the computer by its machine id")
            };
            let RunsOn::Member(runs_on) = &install.runs_on else {
                panic!("{:?}", install.runs_on)
            };
            let mut all = json!({
                "request_id": request.id, "member_id": install.vault,
                "flow": {"flow_id": flow_id, "install_id": install_id, "version": version, "code_hash": code_hash},
                "destination": destination(&request.goes_to, &json!(request.methods)),
                "durations": [length(&request.lasts)], "expires_at_ms": request.ends_at_ms,
            });
            let more = match &request.wants {
                InstallWants::Secret {
                    name,
                    secret_version,
                } => json!({
                    "kind": "flow_secret", "secret": {"name": name, "incarnation": secret_version},
                    "asking_member_id": (Some(runs_on) != install.vault.as_ref()).then_some(runs_on),
                }),
                InstallWants::SavedKey {
                    name,
                    id,
                    key_version,
                } => json!({
                    "kind": "flow_credential", "credential": {"name": name, "id": id, "incarnation": key_version},
                }),
                InstallWants::Connection {
                    name,
                    provider,
                    reference,
                } => json!({
                    "kind": "flow_connection",
                    "connection": {"name": name, "provider": provider, "connect_ref": reference},
                }),
            };
            all.as_object_mut()
                .unwrap()
                .extend(more.as_object().unwrap().clone());
            all
        }
        Facts::VaultAccess(access) => {
            let (kind, name) = match &access.who {
                Who::Plugin(name) => ("enrolled", name),
                Who::Module(name) => ("reserved", name),
            };
            let change = match &access.change {
                VaultChange::TakesIn {
                    asked_name,
                    label,
                    gets,
                } => json!({
                    "kind": "enroll", "proposed_name": asked_name, "final_name": name, "display_name": label,
                    "grants": gets.iter().map(grant).collect::<Vec<_>>(),
                }),
                VaultChange::Gives(one) => json!({"kind": "grant", "grant": grant(one)}),
            };
            json!({
                "kind": "vault_access", "request_id": access.request_id, "computer": access.vault,
                "principal": format!("{kind}:{name}"), "change": change, "op_sha256": access.change_digest,
                "issued_at_ms": access.made_at_ms, "expires_at_ms": access.ends_at_ms,
            })
        }
        other => panic!("no statement: {other:?}"),
    }
}

/// Without what only matters for reading or answering a statement: its version, its mode, how its one host is written, and
/// the kind of a secret, which says the same as the destination.
fn without_form(facts: &Value) -> Value {
    fn clean(value: &Value, within: &str) -> Value {
        match value {
            Value::Object(members) => {
                let stays = |name: &str| match name {
                    "flat" | "fleet" => false,
                    "version" => within == "flow",
                    "kind" => within != "secret",
                    _ => true,
                };
                let members: Map<String, Value> = (members.iter())
                    .filter(|(name, _)| stays(name))
                    .map(|(name, value)| (name.clone(), clean(value, name)))
                    .collect();
                members.into()
            }
            Value::Array(entries) => entries.iter().map(|entry| clean(entry, within)).collect(),
            other => other.clone(),
        }
    }
    clean(facts, "")
}

#[test]
fn every_fact_of_every_statement_is_there() {
    let all = cases("statements.json", "cases");
    assert_eq!(all.len(), 31);
    for case in all {
        let name = case["name"].as_str().unwrap();
        let card = signed(&card_of_statement(&case["statement_b64url"]));
        assert_eq!(card.only_no(), [], "{name}");
        let facts = in_the_owners_words(card.facts().unwrap());
        assert_eq!(facts, without_form(&case["facts"]), "{name}");
    }
}
