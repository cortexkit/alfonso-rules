//! Nothing that a person or a Fonso has written gets into a log.

use automations_page::*;
use chrono::Utc;

#[test]
fn no_debug_shows_a_name_a_purpose_or_a_value() {
    let secret = || TheirWords::from("Secret Zoë");
    let make = |key: &str, stands| Automation {
        line: Some(secret()),
        purpose: Some(secret()),
        kind: Some(Kind {
            id: "watch".into(),
            title: Some(secret()),
            line: Some(secret()),
        }),
        fonso: Some(Fonso {
            id: "f1".into(),
            name: Some(secret()),
            workspace: None,
        }),
        values: vec![secret()],
        needs: Some(Need::Key),
        ..Automation::new(key, secret(), secret(), stands)
    };
    let mut list: Vec<_> = ["1", "2", "3", "4"]
        .map(|key| make(key, Stands::On))
        .to_vec();
    list.push(make("5", Stands::Paused));
    let mut said = format!("{list:?}");
    let all = Automations::new(list);
    for typed in ["", "secret"] {
        let asked = Asked {
            typed: typed.into(),
            ..Asked::default()
        };
        let kind = all.kind_page("watch", &asked, 0, &Utc);
        said += &format!(
            "{asked:?} {:?} {kind:?} {:?}",
            all.page(&asked, 0, &Utc),
            all.paused_page(&asked)
        );
    }
    // After a search the folded texts are held, too.
    said += &format!("{all:?} {:?}", FoundSays::Value(secret()));
    let said = said.to_lowercase();
    assert!(said.contains("theirwords(…)") && said.contains("several"));
    assert!(!said.contains("secret") && !said.contains("zo"), "{said}");
}
