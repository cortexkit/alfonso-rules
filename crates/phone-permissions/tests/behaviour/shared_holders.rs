use crate::support::*;

fn worker(id: &str, parent: &str) -> Value {
    held_by(
        id,
        json!({"kind": "worker", "agent_id": parent, "scope_ref": "worker-scope"}),
    )
}

#[test]
fn future_or_absent_source_does_not_change_the_worker_holder() {
    let rows = [
        worker("absent-source", "ada"),
        with(
            worker("unknown-source", "ada"),
            json!({"source": "future-source"}),
        ),
        with(
            worker("named-source", "ada"),
            json!({"source": "worker", "granted_at_upper_bound_ms": 123}),
        ),
    ];
    let all = one_with(&rows);
    let ada = HolderKey::Fonso("ada".into());
    let page = all.page();
    assert_eq!(page.holders.len(), 1);
    assert_eq!((&page.holders[0].key, page.holders[0].count), (&ada, 3));
    let rows = all.holder(&ada, NOW).rows;
    assert_eq!(rows.len(), 3);
    assert!(
        rows.iter()
            .all(|row| row.through_worker && row.holder == ada)
    );
}

#[test]
fn nonworker_holders_do_not_depend_on_the_source_word() {
    for (row, holder) in [
        (row("direct"), HolderKey::Fonso("ada".into())),
        (
            held_by("personal", json!({"kind": "operator"})),
            HolderKey::Yours,
        ),
        (
            held_by("program", json!({"kind": "enrolled", "name": "Helper"})),
            HolderKey::Programs,
        ),
        (
            held_by(
                "project",
                json!({"kind": "project", "project_root": "/work/garden"}),
            ),
            HolderKey::Project("/work/garden".into()),
        ),
    ] {
        for value in [row.clone(), with(row, json!({"source": "worker"}))] {
            let shown = only(&one_with(&[value]));
            assert_eq!(shown.holder, holder);
            assert!(!shown.through_worker);
            assert_eq!(shown.offer, Offer::Revoke);
        }
    }
}

#[test]
fn reloaded_worker_grants_keep_their_holder_and_exact_revoke_targets() {
    let first = worker("first-worker", "ada");
    let second = with(
        worker("second-worker", "ada"),
        json!({"module": "plexus", "scope": "target_rule"}),
    );
    let body = |version| {
        answer(
            version,
            &[
                module("plexus", std::slice::from_ref(&second)),
                module("vault", std::slice::from_ref(&first)),
            ],
        )
    };
    let mut all = paired(1);
    hears(&mut all, 0, &body("initial"), NOW);
    let holder = HolderKey::Fonso("ada".into());
    let initial = all.holder(&holder, NOW).rows;
    hears(&mut all, 0, &body("reloaded"), NOW + MINUTE);
    let reloaded = all.holder(&holder, NOW + MINUTE).rows;
    let keys = |rows: &[Row]| rows.iter().map(|row| row.key.clone()).collect::<Vec<_>>();
    assert_eq!(keys(&reloaded), keys(&initial));
    assert_eq!(reloaded.len(), 2);
    for (provider, id) in [("vault", "first-worker"), ("plexus", "second-worker")] {
        let row = reloaded
            .iter()
            .find(|row| &*row.module.id == provider)
            .expect("worker grant from this provider");
        assert!(row.through_worker);
        assert_eq!((&row.holder, row.offer), (&holder, Offer::Revoke));
        let asks = all.press(&row.key);
        assert_eq!(asks.len(), 1);
        let _ = all.heard(asks[0].id, Came::Answer(&body("reloaded")), NOW + MINUTE);
        let ready = question(&all);
        let calls = all.confirm(ready.id, &ready.choices[0]);
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].computer, key(0));
        assert_eq!(
            serde_json::from_str::<Value>(&calls[0].params).unwrap(),
            json!({"module": provider, "id": id})
        );
    }
}

#[test]
fn an_agent_holder_page_does_not_take_installed_module_grants() {
    let installed = held_by(
        "installed",
        json!({"kind": "installed_module", "module_id": "key-helper"}),
    );
    let all = one_with(&[installed, row("agent")]);
    let scoped = all.holder(&HolderKey::Fonso("ada".into()), NOW);
    let program = all.holder(&HolderKey::Installed("key-helper".into()), NOW);
    assert_eq!(scoped.rows.len(), 1);
    assert_eq!(scoped.rows[0].subject.as_str(), "key agent");
    assert_eq!(program.rows.len(), 1);
    assert_eq!(program.rows[0].subject.as_str(), "key installed");
}

#[test]
fn an_inclusive_only_fonso_keeps_its_alphabetical_slot() {
    let direct = |id, agent| held_by(id, json!({"kind": "agent", "agent_id": agent}));
    let middle = held_by(
        "inclusive",
        json!({"kind": "agent", "agent_id": "middle", "workers": true}),
    );
    let mut all = one_with(&[direct("a", "last"), middle, direct("z", "first")]);
    all.set_fonsos(vec![
        fonso("last", "Zadie", 0),
        fonso("middle", "Mina", 0),
        fonso("first", "Ada", 0),
    ]);
    let shown = all.page().holders;
    let keys: Vec<_> = shown.into_iter().map(|row| row.key).collect();
    assert_eq!(
        keys,
        [
            HolderKey::Fonso("first".into()),
            HolderKey::FonsoAndWorkers("middle".into()),
            HolderKey::Fonso("last".into())
        ]
    );
}
