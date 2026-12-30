use phone_install::{Action, Changed, Mark, Need, NoYes, PluginRow, Risk, Tools, Wrong};

use crate::offers::ADA;
use crate::support::*;

#[test]
fn google_and_slack_account_scopes_are_not_fonso_choices_or_signed_ticks() {
    for (file, case, name, address, provider, version, account_scope, label, mark) in [
        (
            "google-slack-google-gmail-scope-update.json",
            "phone-google-gmail-scope-update",
            "Gmail",
            "https://gmailmcp.googleapis.com/mcp/v1self",
            "google-workspace",
            "1.0.1",
            "https://www.googleapis.com/auth/gmail.compose",
            "Manage your drafts and send email",
            Some(Mark::New),
        ),
        (
            "google-slack-slack-first-install.json",
            "phone-slack-first-install",
            "Slack",
            "https://mcp.slack.com/mcp",
            "slack",
            "1.0.0",
            "chat:write",
            "Send messages as you",
            None,
        ),
    ] {
        let served = review(file, case);
        let mut phone = Phone::with(&served);
        let page = phone.page().review.unwrap();
        let plugin = page.plugins().next().unwrap();
        assert_eq!(plugin.package, served["subject"]["name"]);
        assert_eq!(plugin.version, version);
        let service = plugin.service.as_ref().unwrap();
        assert_eq!(
            (
                service.name.as_str(),
                service.address.as_str(),
                &service.tools
            ),
            (name, address, &Tools::FromTheServer)
        );
        assert_eq!(
            plugin.needs,
            [Need {
                provider: provider.to_owned(),
                address: None
            }]
        );
        let scope = plugin
            .scopes
            .iter()
            .find(|row| row.scope.scope == account_scope)
            .unwrap();
        assert_eq!(
            (scope.scope.label.as_deref(), scope.mark),
            (Some(label), mark)
        );
        if mark == Some(Mark::New) {
            let update = plugin.update.as_ref().unwrap();
            assert_eq!(update.from, "1.0.0");
            assert!(!update.keeps_access);
            assert!(plugin.scopes.iter().any(|row| row.scope.scope
                == "https://www.googleapis.com/auth/gmail.modify"
                && row.mark == Some(Mark::Kept)));
        } else {
            assert_eq!(plugin.update, None);
        }
        let [list] = page.choices.as_slice() else {
            panic!("one Fonso choice section")
        };
        assert_eq!(
            (
                list.key.as_str(),
                list.options[0].id.as_str(),
                list.options[0].label.as_str()
            ),
            ("alfonsos", ADA, "Ada")
        );
        assert_eq!(list.options.len(), 1);
        phone.chooses("alfonsos", account_scope, true);
        assert!(phone.page().choosing[0].chosen.is_empty());
        phone.chooses("alfonsos", ADA, true);
        phone.says_yes();
        let (_, args) = phone.apply();
        assert_eq!(args["selections"], json!({"alfonsos": [ADA]}));
        assert!(args.get("grant_containers").is_none());
        assert!(
            phone
                .said
                .iter()
                .all(|action| !matches!(action, Action::Sign { .. }))
        );
    }
}

#[test]
fn action_disclosures_keep_both_sides_flags_and_reply_order() {
    let mut served = review(
        "plugin-update-action-rows.json",
        "phone-plugin-update-action-rows-prepare",
    );
    let rows = &mut served["sections"][0]["facts"][0]["update"]["rows"];
    rows[1]["after"]["limited_inputs"] = json!(true);
    rows[1]["after"]["unavailable"] = json!(true);
    rows[2]["after"]["email_send"] = json!(true);
    rows[2]["after"]["targets"] = json!([]);
    let mut phone = Phone::with(&served);
    let page = phone.page().review.unwrap();
    let plugin = page.plugins().next().unwrap();
    let update = plugin.update.as_ref().unwrap();
    assert_eq!(
        (
            update.from.as_str(),
            plugin.version.as_str(),
            update.keeps_access
        ),
        ("1.0.0", "2.0.0", false)
    );
    let rows: Vec<_> = update
        .rows
        .iter()
        .map(|one| {
            let PluginRow::Action {
                name,
                change,
                before,
                after,
                also,
            } = one
            else {
                panic!("an action row")
            };
            assert!(also.is_empty());
            (name.as_str(), change, before.as_ref(), after.as_ref())
        })
        .collect();
    assert_eq!(
        rows.iter()
            .map(|(name, change, _, _)| (*name, *change))
            .collect::<Vec<_>>(),
        [
            ("get_issue", &Changed::Removed),
            ("search_issues", &Changed::Changed),
            ("send_email", &Changed::Added)
        ]
    );
    let removed = rows[0].2.unwrap();
    assert_eq!(removed.title.as_deref(), Some("Read an issue"));
    assert_eq!(removed.risk, Risk::Read);
    assert!(rows[0].3.is_none());
    let (before, after) = (rows[1].2.unwrap(), rows[1].3.unwrap());
    assert_eq!(
        (before.risk.clone(), before.asks_first),
        (Risk::Read, false)
    );
    assert_eq!((after.risk.clone(), after.asks_first), (Risk::Write, true));
    assert_eq!(after.targets, ["web.host"]);
    assert_eq!(after.title.as_deref(), Some("Send issue searches"));
    assert!(!before.has_limited_inputs && after.has_limited_inputs);
    assert!(!before.is_unavailable && after.is_unavailable);
    assert!(rows[2].2.is_none());
    let email = rows[2].3.unwrap();
    assert!(email.sends_email && email.asks_first && email.targets.is_empty());
    assert_eq!(email.risk, Risk::Destructive);
    phone.says_yes();
    assert_eq!(phone.apply().1["review_digest"], served["review_digest"]);

    served["sections"][0]["facts"][0]["update"]["rows"][2]["after"]["targets"] = json!(["email"]);
    let mut phone = Phone::with(&served);
    assert!(matches!(phone.page().no_yes, Some(NoYes::NotClear { .. })));
    assert!(
        phone
            .page()
            .review
            .unwrap()
            .flaws
            .iter()
            .any(
                |flaw| flaw.place == "sections[0].facts[0].update.rows[2].after.email_send"
                    && flaw.wrong == Wrong::Contradicts
            )
    );
    phone.says_yes();
    assert!(phone.is_quiet());
}

#[test]
fn a_connection_change_discloses_the_exact_old_and_new_sign_in() {
    let served = review(
        "plugin-update-sign-in-changed.json",
        "phone-plugin-update-sign-in-changed-prepare",
    );
    let mut phone = Phone::with(&served);
    let page = phone.page().review.unwrap();
    let plugin = page.plugins().next().unwrap();
    let service = plugin.service.as_ref().unwrap();
    let endpoint = "https://mcp.linear.app/mcp";
    let before = Need {
        provider: "linear".to_owned(),
        address: None,
    };
    let after = Need {
        provider: "mcp".to_owned(),
        address: Some(endpoint.to_owned()),
    };
    assert_eq!(service.address, endpoint);
    assert_eq!(
        service.tools,
        Tools::Reviewed {
            reads: 2,
            writes: 3
        }
    );
    assert_eq!(plugin.needs, std::slice::from_ref(&after));
    let update = plugin.update.as_ref().unwrap();
    assert!(!update.keeps_access);
    assert_eq!(
        update.rows,
        [PluginRow::SignIn {
            before: Some(before),
            after: Some(after)
        }]
    );
    phone.says_yes();
    assert_eq!(phone.apply().1["review_digest"], served["review_digest"]);
}

#[test]
fn only_an_explicit_null_connector_discloses_no_service() {
    let served = review("plugin-connectorless.json", "phone-connectorless-prepare");
    let mut phone = Phone::with(&served);
    let page = phone.page().review.unwrap();
    let plugin = page.plugins().next().unwrap();
    assert_eq!(plugin.package, "@cortexkit/plugin-skills-only");
    assert_eq!(plugin.service, None);
    assert!(plugin.scopes.is_empty() && plugin.needs.is_empty() && page.choices.is_empty());
    phone.says_yes();
    assert_eq!(phone.apply().1["review_id"], served["review_id"]);

    for (case, connector) in [
        ("omitted", None),
        ("false", Some(json!(false))),
        ("empty", Some(json!({}))),
    ] {
        let mut bad = served.clone();
        let fact = bad["sections"][0]["facts"][0].as_object_mut().unwrap();
        if let Some(connector) = connector {
            fact.insert("connector".to_owned(), connector);
        } else {
            fact.remove("connector");
        }
        let mut phone = Phone::with(&bad);
        let page = phone.page();
        assert!(
            matches!(page.no_yes, Some(NoYes::NotClear { .. })),
            "{case}"
        );
        assert!(
            page.review.unwrap().flaws.iter().any(|flaw| flaw
                .place
                .starts_with("sections[0].facts[0].connector")
                && flaw.wrong == Wrong::NotReadable),
            "{case}"
        );
        phone.says_yes();
        assert!(phone.is_quiet(), "{case}");
    }
}
