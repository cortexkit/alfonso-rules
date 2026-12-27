use occipital_chat_list::Entry;

use super::*;

const BACKUP: &str = fixture!("chat-list-holds-v1-pretag/from-the-backup.json");
const SIGN_IN: &str = fixture!("chat-list-holds-v1-pretag/paused-for-a-sign-in.json");
const LIMIT: &str = fixture!("chat-list-holds-v1-pretag/paused-at-a-limit.json");
const VAULT: &str = fixture!("chat-list-holds-v1-pretag/locked-vault.json");

/// The recorded message, with this in place of what it waits for the first time.
fn held(recorded: &str, (from, to): (&str, &str)) -> QueuedSend {
    assert!(recorded.contains(from), "{from}");
    let recorded = recorded.replacen(from, to, 1);
    let recorded: serde_json::Value = serde_json::from_str(&recorded).unwrap();
    let entry: Entry = serde_json::from_value(recorded["entries"][0].clone()).unwrap();
    QueuedSend::of_entry(&entry).unwrap()
}

/// Every wait of a held message that has no end. Chat Views recorded four of them;
/// the others are the same entries with another cause.
#[test]
fn a_held_message_says_what_ends_its_wait() {
    let folder = held(BACKUP, ("needs_folder", "needs_folder"))
        .awaits
        .and_then(|awaits| awaits.path)
        .expect("the entry names the folder");
    let its_folder = format!(
        "This chat comes back once its folder is chosen on this computer. It was {folder}."
    );
    let chat = "Waiting for this chat to come back";
    let reply = "Waiting for the reply before it";
    for (recorded, cause, line, words) in [
        (BACKUP, ("needs_folder", "needs_folder"), chat, &*its_folder),
        (
            BACKUP,
            ("needs_folder", "still_used"),
            chat,
            "The computer that the backup is from still uses this chat. It comes back here a few \
             minutes after CortexKit stops there.",
        ),
        (
            BACKUP,
            ("needs_folder", "failing"),
            chat,
            "This chat couldn\u{2019}t be brought back from the backup yet. CortexKit keeps trying.",
        ),
        (
            BACKUP,
            ("needs_folder", "restoring"),
            chat,
            "This chat is being brought back from the backup.",
        ),
        (
            SIGN_IN,
            ("auth_required", "auth_required"),
            reply,
            "This Fonso\u{2019}s last reply is paused until its sign-in or key works again.",
        ),
        (
            SIGN_IN,
            ("auth_required", "spend_limit"),
            reply,
            "A spending limit pauses this Fonso\u{2019}s last reply.",
        ),
        (
            SIGN_IN,
            ("auth_required", "spend_check"),
            reply,
            "This Fonso’s last reply waits until your spending can be checked.",
        ),
        (
            SIGN_IN,
            ("auth_required", "tool_held"),
            reply,
            "This Fonso\u{2019}s last reply waits for an approval.",
        ),
        (
            LIMIT,
            ("account_limit", "account_limit"),
            reply,
            "This Fonso\u{2019}s last reply is paused until a model account has room.",
        ),
        (
            VAULT,
            ("key_unavailable", "key_unavailable"),
            "Waiting for the Credential Vault",
            "It\u{2019}s locked or still starting on the Fonso\u{2019}s computer. Your message goes \
             out by itself once it opens.",
        ),
    ] {
        let expected = Waits {
            line: line.into(),
            reason: Some(words.into()),
        };
        assert_eq!(
            held(recorded, cause).waits("Alma", 0, Zone::Utc, crate::Language::English),
            Some(expected),
            "{cause:?}"
        );
    }
}

/// What this app doesn't know gets no words, and neither does a message that isn't
/// held.
#[test]
fn an_unknown_wait_has_no_words() {
    for (recorded, change) in [
        (BACKUP, ("session_restoring", "brand_new")),
        (BACKUP, ("needs_folder", "brand_new")),
        (SIGN_IN, ("auth_required", "brand_new")),
        (SIGN_IN, ("auth_required", "restart")),
        (SIGN_IN, ("\"cause\"", "\"because\"")),
        (VAULT, ("key_unavailable", "brand_new")),
    ] {
        assert_eq!(
            held(recorded, change).waits("Alma", 0, Zone::Utc, crate::Language::English),
            None,
            "{change:?}"
        );
    }
    let mut taken = held(SIGN_IN, ("auth_required", "auth_required"));
    assert!(
        taken
            .waits("Alma", 0, Zone::Utc, crate::Language::English)
            .is_some()
    );
    taken.held = None;
    assert_eq!(
        taken.waits("Alma", 0, Zone::Utc, crate::Language::English),
        None
    );
}

#[test]
fn a_message_behind_a_reply_that_waits_for_earlier_spending_is_not_held_for_long() {
    assert_eq!(Until::of_pause(Some("spending_unsettled")), None);
    assert_eq!(
        paused_words(Some("spending_unsettled"), crate::Language::English),
        "this Fonso’s last reply waits until earlier spending is added up"
    );
}
