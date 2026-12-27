use super::*;

fn refusal(archive: Option<&str>) -> NotReadable {
    NotReadable {
        op: "session.chat_read",
        message: "no".into(),
        archive: archive.map(str::to_owned),
    }
}

#[test]
fn a_new_link_asks_again_and_only_coming_back_ends_an_archive() {
    let chat = |id: &str| ("broca".to_owned(), id.to_owned());
    let (private, archived) = (chat("private"), chat("archived"));
    let mut refusals = Refusals::default();
    assert!(refusals.refuse(&private, refusal(None)));
    assert!(!refusals.refuse(&private, refusal(None)), "it is no news");
    assert!(refusals.refuse(&archived, refusal(Some("a1"))));
    assert_eq!(
        refusals
            .words(&archived, "Clio", crate::Language::English)
            .as_deref(),
        Some("Clio is archived.")
    );
    assert_eq!(
        refusals
            .words(&private, "Clio", crate::Language::English)
            .as_deref(),
        Some("This chat can’t be shown in the app.")
    );

    assert_eq!(refusals.new_connection(), [private.clone()].into());
    assert!(!refusals.is_refused(&private) && refusals.is_refused(&archived));
    assert!(!refusals.clear_archive(&archived, "a2"), "another archive");
    assert!(refusals.clear_archive(&archived, "a1"));
    assert_eq!(
        refusals.words(&archived, "Clio", crate::Language::English),
        None
    );
}
