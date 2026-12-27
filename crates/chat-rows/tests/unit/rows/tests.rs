use super::items::{Action, Does, SendingKind, User};
use super::*;
use crate::chat_levels::Level;

fn sent(id: &str, text: &str, kind: SendingKind, does: Option<Does>) -> Item {
    Item::User(User {
        id: id.into(),
        text: id.into(),
        quote: None,
        changed_by: Vec::new(),
        about: None,
        photos: 0,
        files: Vec::new(),
        sending: Some(Sending {
            kind,
            text: text.into(),
            reason: None,
            actions: does
                .into_iter()
                .map(|does| Action {
                    label: does.key().into(),
                    does: Some(does),
                })
                .collect(),
            press: None,
            tip: None,
        }),
        time: String::new(),
    })
}

fn standing_shown(items: &[Item]) -> Vec<bool> {
    rows(
        items,
        &Level::Conversation.view(),
        &HashMap::new(),
        false,
        crate::Language::English,
    )
    .into_iter()
    .filter_map(|row| match row.what {
        What::Item(Item::User(user)) if user.sending.is_some() => Some(row.show_standing),
        _ => None,
    })
    .collect()
}

#[test]
fn consecutive_waiting_messages_show_one_standing_line() {
    use SendingKind::Floating;
    for text in [
        "Adding to this turn",
        "Queued: sends when Mira finishes this turn",
        "Sending…",
    ] {
        let mut items = [
            sent("first", text, Floating, None),
            sent("second", text, Floating, None),
        ];
        assert_eq!(
            standing_shown(&items),
            [false, true],
            "{text}: only the last row shows the line"
        );
        let Item::User(first) = &mut items[0] else {
            unreachable!()
        };
        first.sending.as_mut().unwrap().text = "Sent · 12:34".into();
        assert_eq!(
            standing_shown(&items),
            [true, true],
            "different states each show a line"
        );
        let Item::User(first) = &mut items[0] else {
            unreachable!()
        };
        first.sending = None;
        assert_eq!(
            standing_shown(&items),
            [true],
            "only the second still waits"
        );
    }
}

/// Two that wait for the vault say why once. Two that wait for a chat to come
/// back can each name another reason.
#[test]
fn messages_that_wait_for_the_same_say_why_once() {
    let waits = |id, reason: &str| {
        let kind = SendingKind::TemporaryRefusal;
        let mut item = sent(id, "Waiting for this chat to come back", kind, None);
        let Item::User(user) = &mut item else {
            unreachable!()
        };
        user.sending.as_mut().unwrap().reason = Some(reason.into());
        item
    };
    let folder = "This chat comes back once its folder is chosen on this computer.";
    let again = "This chat is being brought back from the backup.";
    assert_eq!(
        standing_shown(&[waits("first", again), waits("second", again)]),
        [false, true]
    );
    assert_eq!(
        standing_shown(&[waits("first", folder), waits("second", again)]),
        [true, true]
    );
}

#[test]
fn a_control_a_different_tone_or_another_row_ends_the_run() {
    let text = "Queued: sends when Mira finishes this turn";
    let waiting = |id| sent(id, text, SendingKind::Floating, None);
    let shows =
        |between| standing_shown(&[waiting("first"), between, waiting("last"), waiting("later")]);
    for action in [
        Does::SendNow,
        Does::TryAgain,
        Does::Edit,
        Does::Delete,
        Does::Discard,
    ] {
        assert_eq!(
            shows(sent("middle", text, SendingKind::Floating, Some(action))),
            [true, true, false, true]
        );
    }
    assert_eq!(
        shows(sent("middle", text, SendingKind::Unconfirmed, None)),
        [true, true, false, true]
    );
    assert_eq!(
        shows(Item::Caption {
            id: "break".into(),
            text: "Next steps".into()
        }),
        [true, false, true]
    );
}
