use phone_install::{Changed, From, NoYes, PackageKind, Wrong};

use crate::support::*;

#[test]
fn a_bundled_skill_belongs_to_one_plugin_and_one_exact_archive_path() {
    let original = review(
        "agent-plugin-skills-only.json",
        "agent-plugin-skills-only-prepare",
    );
    let mut phone = Phone::with(&original);
    let shown = phone.page().review.unwrap();
    let package = &shown.packages[0];
    assert_eq!(package.name, "@cortexkit/plugin-meeting-notes");
    assert_eq!(package.kind, PackageKind::Plugin);
    assert_eq!(package.version, "1.0.0");
    assert_eq!(package.skills, ["meeting-notes"]);
    assert!(
        matches!(&package.from, From::Publisher { scope, is_certified: true, .. } if scope == "@cortexkit")
    );
    phone.says_yes();
    assert_eq!(phone.apply().1["review_id"], original["review_id"]);

    for (case, rows, place) in [
        (
            "another path",
            json!([{"name": "meeting-notes", "path": "skills/another/SKILL.md"}]),
            "packages[0].bundled_skills[0].path",
        ),
        (
            "duplicate",
            json!([
                original["packages"][0]["bundled_skills"][0],
                original["packages"][0]["bundled_skills"][0]
            ]),
            "packages[0].bundled_skills",
        ),
        (
            "case collision",
            json!([original["packages"][0]["bundled_skills"][0], {"name": "Meeting-Notes", "path": "skills/Meeting-Notes/SKILL.md"}]),
            "packages[0].bundled_skills",
        ),
    ] {
        let mut bad = original.clone();
        bad["packages"][0]["bundled_skills"] = rows;
        let mut phone = Phone::with(&bad);
        let page = phone.page();
        assert!(
            matches!(page.no_yes, Some(NoYes::NotClear { .. })),
            "{case}"
        );
        assert!(
            page.review
                .unwrap()
                .flaws
                .iter()
                .any(|flaw| flaw.place == place && flaw.wrong == Wrong::Contradicts),
            "{case}: {place}"
        );
        phone.says_yes();
        assert!(phone.is_quiet(), "{case}");
    }
}

#[test]
fn removed_flow_rows_keep_their_before_side_and_cannot_have_an_after_side() {
    let mut update = review("phone.json", "phone-prepare-board-tidy-update");
    let disclosure = &mut update["sections"][0]["facts"][0]["flow"]["update"];
    disclosure["access"] = json!({"wider": false, "growth": [], "clears_values": false});
    disclosure["rows"] = json!([
        {"label": "Archive folder", "change": "removed", "before": "Older mail", "after": null},
        {"label": "Destinations", "change": "changed", "before": "Inbox", "after": "Mail"},
        {"label": "New rule", "change": "added", "before": null, "after": "Starred"}
    ]);
    let mut phone = Phone::with(&update);
    let shown = phone.page().review.unwrap();
    let flows = shown.flows().next().unwrap();
    assert_eq!(flows.package, "@example/flow-board-tidy");
    let rows = &flows.update.as_ref().unwrap().rows;
    assert_eq!(
        rows.iter()
            .map(|one| (
                one.label.as_str(),
                &one.change,
                one.before.as_deref(),
                one.after.as_deref()
            ))
            .collect::<Vec<_>>(),
        [
            (
                "Archive folder",
                &Changed::Removed,
                Some("Older mail"),
                None
            ),
            (
                "Destinations",
                &Changed::Changed,
                Some("Inbox"),
                Some("Mail")
            ),
            ("New rule", &Changed::Added, None, Some("Starred")),
        ]
    );
    phone.says_yes();
    assert_eq!(phone.apply().1["review_id"], update["review_id"]);

    update["sections"][0]["facts"][0]["flow"]["update"]["rows"][0]["after"] =
        json!("Not really removed");
    let mut phone = Phone::with(&update);
    let page = phone.page();
    assert!(matches!(page.no_yes, Some(NoYes::NotClear { .. })));
    assert!(page.review.unwrap().flaws.iter().any(|flaw| flaw.place
        == "sections[0].facts[0].flow.update.rows[0].change"
        && flaw.wrong == Wrong::Contradicts));
    phone.says_yes();
    assert!(phone.is_quiet());
}
