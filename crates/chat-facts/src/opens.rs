//! What pressing a card in the chat opens, from the references on its record.

use crate::{
    notices::NoticeRecord,
    wake::{WakeItem, WakeRefs},
};

/// The destination, even if the window has to show the card's own words instead.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Opens {
    Conversation {
        from: String,
        to: String,
        message: String,
    },
    /// A message the chat's own Alfonso sent: the same conversation as a
    /// message it received opens. `to` is the recipient's name; the card's
    /// recipient also carries its id where the chat knows it, and the
    /// window finds the Alfonso by that id first when the card is pressed.
    /// `message` is the sent message's id when the send's reply or its
    /// record named one; without it the conversation opens at its newest
    /// message.
    Sent {
        to: Option<String>,
        message: Option<String>,
    },
    Room {
        room: String,
        seq: u64,
    },
    Work {
        item: Option<String>,
        task: Option<String>,
    },
    Sidekick {
        id: String,
    },
    Command {
        task: String,
    },
    Ask {
        id: String,
    },
    Approval {
        id: String,
    },
    #[default]
    Words,
}

/// A module record belongs to the item only if the caller has verified that
/// the module's notice describes that arrival, not another item in its wake.
pub fn opens(item: &WakeItem, record: Option<&NoticeRecord>) -> Opens {
    match &item.refs {
        WakeRefs::PeerMessage { id } => match (&item.from, &item.to) {
            (Some(from), Some(to)) if !from.agent_id.is_empty() && !to.agent_id.is_empty() => {
                Opens::Conversation {
                    from: from.agent_id.clone(),
                    to: to.agent_id.clone(),
                    message: id.clone(),
                }
            }
            _ => Opens::Words,
        },
        WakeRefs::RoomPost {
            room, first_seq, ..
        } => Opens::Room {
            room: room.clone(),
            seq: *first_seq,
        },
        WakeRefs::WorkerQuestion { task, .. } => Opens::Work {
            item: None,
            task: Some(task.clone()),
        },
        WakeRefs::WorkResult { item, task, .. } => Opens::Work {
            item: item.clone(),
            task: Some(task.clone()),
        },
        WakeRefs::SidekickAnswer { id } => Opens::Sidekick { id: id.clone() },
        WakeRefs::ApprovalCard { id } => Opens::Approval { id: id.clone() },
        WakeRefs::AskAnswer { ask, .. } => Opens::Ask { id: ask.clone() },
        WakeRefs::Notice { .. } => record.map_or(Opens::Words, opens_notice),
        WakeRefs::Mail(_) | WakeRefs::Unknown { .. } => Opens::Words,
    }
}

/// Some module notices ride a tool result without a Prefrontal wake item.
pub fn opens_notice(record: &NoticeRecord) -> Opens {
    command_task(record).map_or(Opens::Words, |task| Opens::Command { task: task.into() })
}

/// The id Prefrontal gave a message, read from the reply to the call that
/// sent it (`queued pmid=pm_…`). That reply is text for the sending model,
/// with no field of its own for the id, so a reply worded another way gives
/// none.
pub fn sent_message_id(reply: &str) -> Option<&str> {
    let (_, rest) = reply.split_once("pmid=")?;
    let end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(rest.len());
    let id = &rest[..end];
    (id.len() > "pm_".len() && id.starts_with("pm_")).then_some(id)
}

pub fn command_task(record: &NoticeRecord) -> Option<&str> {
    if record.sender != "aft"
        || !matches!(
            record.view.as_str(),
            "nv1:aft:bash_finished:1" | "nv1:aft:bash_still_running:1" | "nv1:aft:bash_watch:1"
        )
    {
        return None;
    }
    record
        .data
        .get("task_id")?
        .as_str()
        .filter(|id| !id.is_empty())
}

impl Opens {
    /// Uses already known peer and room names, not reference ids.
    pub fn spoken_label(
        &self,
        peer: Option<&str>,
        room_name: Option<&str>,
        language: chat_words::Language,
    ) -> String {
        use chat_words::{Of, facts, name, text};
        let with_peer = |peer: Option<&str>| {
            facts::open_conversation(language, peer.map(|peer| name(peer, Of::Fonso)))
        };
        text(&match self {
            Self::Conversation { .. } => with_peer(peer),
            Self::Sent { to, .. } => with_peer(to.as_deref()),
            Self::Room { seq, .. } => facts::open_room(
                language,
                room_name.map(|room| name(room.trim_start_matches('#'), Of::Other)),
                *seq,
            ),
            Self::Work { .. } | Self::Sidekick { .. } => facts::open_worker(language),
            Self::Command { .. } => facts::open_command_report(language),
            Self::Ask { .. } => facts::open_ask(language),
            Self::Approval { .. } => facts::open_approval(language),
            Self::Words => facts::open_notice(language),
        })
    }
}

#[cfg(test)]
#[path = "../tests/unit/opens/tests.rs"]
mod tests;
