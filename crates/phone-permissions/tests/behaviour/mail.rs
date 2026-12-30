//! The reading that the sheet for allowing email shares with this page: what is surely a rule of its own, and when a list is whole.

use crate::support::*;

const MACHINE: &str = "0123456789abcdef0123456789abcdef";

fn row() -> Value {
    json!({
        "id": "rule-1", "module": "plexus", "agent_id": "ada", "holder": {"kind": "agent", "agent_id": "ada"}, "scope": "email_send",
        "scope_label": "Send email", "subject_label": "Gmail", "granted_at_ms": 1,
        "email_scope": {
            "method": "gmail", "computer": MACHINE, "connection_id": "work", "from": ["mila@harbour.example"],
            "account": {"address": "mila@harbour.example", "credential_id": "c", "account_id": "a"},
            "recipients": {"kind": "domain", "value": "print.example"},
        },
    })
}

fn of_mail() -> Value {
    json!({
        "rule_id": "rule-1", "agent_id": "ada", "created_at": 1, "effect": "allow", "method": "apple_mail", "computer": MACHINE,
        "account": {"address": "mila@harbour.example", "mail_account_id": "m"}, "from": ["mila@harbour.example", "post@harbour.example"],
        "recipients": {"kind": "exact", "value": "Orders@print.example"},
    })
}

fn saved(module: &str, answer: &Value) -> Option<Vec<HeldMailRule>> {
    saved_mail_rules(answer.to_string().as_bytes(), module)
}

#[test]
fn a_saved_rule_has_every_word_by_which_a_computer_tells_accounts_apart() {
    let all = saved("plexus", &json!({"rules": [row()]})).expect("it can be read");
    let [rule] = &all[..] else { panic!("{all:?}") };
    let terms = rule.terms.as_ref().expect("whole");
    let account = MailAccount::Gmail {
        connection: "work".into(),
        credential: "c".into(),
        account: "a".into(),
        address: "mila@harbour.example".into(),
    };
    assert_eq!((&terms.account, &*terms.computer), (&account, MACHINE));
    assert_eq!(terms.to, MailTo::AnyoneAt("print.example".into()));
    assert_eq!((rule.effect, rule.is_plain), (Effect::Allowed, true));
    let all =
        saved("cerebellum", &json!({"result": {"rules": [of_mail()]}})).expect("it can be read");
    let terms = all[0].terms.as_ref().expect("whole");
    assert_eq!(terms.from.len(), 2);
    assert_eq!(terms.to, MailTo::Address("Orders@print.example".into()));
}

/// An answer with a single member that nobody knows, or a rule that can't be read, is no answer at all.
#[test]
fn a_saved_rule_that_is_not_as_agreed_makes_the_answer_unreadable() {
    let changed = |path: &str, value: Value| {
        let mut row = row();
        *row.pointer_mut(path).expect("it's there") = value;
        saved("plexus", &json!({"rules": [row]}))
    };
    assert!(
        changed(
            "/email_scope/recipients",
            json!({"kind": "domain", "value": "print.example", "but": 1})
        )
        .is_none()
    );
    assert!(
        changed(
            "/email_scope/account/address",
            json!("somebody@else.example")
        )
        .is_none()
    );
    assert!(changed("/email_scope/computer", json!("studio")).is_none());
    assert!(changed("/email_scope/method", json!("apple_mail")).is_none());
    assert!(changed("/module", json!("cerebellum")).is_none());
    assert!(saved("plexus", &json!({"rules": [row()], "more": 1})).is_none());
    assert!(
        saved(
            "cerebellum",
            &json!({"rules": [with(of_mail(), json!({"until": 5}))]})
        )
        .is_none()
    );
    assert!(
        saved(
            "cerebellum",
            &json!({"rules": [without(of_mail(), "created_at")]})
        )
        .is_none()
    );
    let replies = json!({"from": ["mila@harbour.example"], "recipients": {"kind": "replies"}});
    assert!(saved("cerebellum", &json!({"rules": [with(of_mail(), replies)]})).is_none());
}

/// Whatever of these can't be read counts as if it were there.
#[test]
fn a_rule_is_only_plain_when_nothing_limits_it() {
    let is_plain = |more: Value| {
        let all = saved("plexus", &json!({"rules": [with(row(), more)]})).expect("it can be read");
        all[0].is_plain
    };
    assert!(is_plain(
        json!({"expires_at_ms": null, "ends_with_holder": false, "label": "new"})
    ));
    for more in [
        json!({"expires_at_ms": 5}),
        json!({"expires_at_ms": "soon"}),
        json!({"ends_with_holder": true}),
        json!({"ends_with_holder": "yes"}),
        json!({"fleet": {}}),
        json!({"revoke": {"scope": "this_computer"}}),
        json!({"revoke_pending": 5}),
        json!({"stopped_by": 7}),
        json!({"waiting": {}}),
        json!({"holder": {"kind": "worker", "agent_id": "ada"}}),
    ] {
        assert!(!is_plain(more.clone()), "{more}");
    }
}

#[test]
fn a_list_is_whole_only_by_the_word_of_the_module_itself() {
    let list = |module: &Value| {
        let list = json!({"version": "v", "modules": [module]});
        listed_mail_rules(list.to_string().as_bytes(), "plexus")
    };
    let module = json!({"module": "plexus", "status": "ok", "grants": [row(), with(row(), json!({"id": "x", "scope": "action_rule"}))]});
    let its = list(&module).expect("it was read");
    assert_eq!((its.rules.len(), its.is_whole), (1, true));
    let its = list(&with(module.clone(), json!({"incomplete": true}))).expect("it was read");
    assert_eq!((its.rules.len(), its.is_whole), (1, false));
    let its = list(&with(
        module.clone(),
        json!({"grants": [row(), {"id": "y"}]}),
    ))
    .expect("it was read");
    assert_eq!((its.rules.len(), its.is_whole), (1, false));
    // Two with the same id: nobody could say which one it is.
    let its = list(&with(module.clone(), json!({"grants": [row(), row()]}))).expect("it was read");
    assert!(!its.is_whole);
    let old = json!({"module": "plexus", "status": "unreachable", "last_read": {"grants": [row()], "read_at_ms": 5}});
    assert_eq!(list(&old), None);
    assert_eq!(list(&with(module, json!({"module": "vault"}))), None);
}
