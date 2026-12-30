//! What chats and rooms show of the messages. Only this ends a message that was taken, and it settles every doubt.

use crate::answer;
use crate::events::{Millis, Now};
use crate::limits::{CLOCKS_DIFFER, ROOM_LISTS_ENDED};
use crate::lists::{Awaits, ChatShows, PostState, ROOMS_HUB, RoomShows, Shows, WaitingPost};
use crate::machine::{Outbox, World};
use crate::message::{Begins, Dirt, Held, ListedRetry, Live, Step, Taken};
use crate::names::{Door, MessageId, Room, To};
use crate::shown::Why;
use crate::turn::Ending;
use crate::wishes;

impl Outbox {
    pub(crate) fn chat_shows(&mut self, shows: &ChatShows) {
        let door = Door::Chat(shows.chat.clone());
        let now = self.turn.now;
        for (id, shows) in &shows.messages {
            // Until the acceptance write lands, only the predecessor is established locally. Read both again once it lands.
            let replaces = self
                .held
                .get(id)
                .and_then(|held| held.begins.as_ref())
                .and_then(Begins::replaces);
            if replaces.is_some_and(|old| {
                self.held
                    .get(old)
                    .and_then(Held::seen)
                    .and_then(Live::retry)
                    .is_some()
            }) {
                continue;
            }
            let Some(held) = self.held.get_mut(id) else {
                continue;
            };
            held.listed_retry_is_shown(shows, &door);
            let refusal = match shows {
                Shows::Refused(unsent) => {
                    let stop = answer::unsent(unsent);
                    let permits_retry = crate::retry::retryable_refusal(unsent, &stop);
                    Some((stop, permits_retry))
                }
                _ => None,
            };
            let listed = refusal
                .as_ref()
                .filter(|(_, permits)| *permits)
                .map(|(stop, _)| stop);
            revokes_retry(held, &door, listed);
            let step = held.seen().map(|live| &live.step);
            // Withdrawal of the predecessor is neither a receipt for our replacement nor permission to drop its words.
            if matches!(step, Some(Step::Retrying(_)))
                || matches!(step, Some(Step::Stopped(stopped)) if stopped.retry_lost)
            {
                continue;
            }
            if matches!(step, Some(Step::Stopped(stopped))
                if stopped.requires_guarded_retry() && stopped.left.as_ref() != Some(&door))
            {
                continue;
            }
            if refusal.is_some()
                && let Some(live) = held.seen()
                && self.world.door(&live.to).as_ref() != Some(&door)
                && !match &live.step {
                    Step::Waiting(waiting) => {
                        waiting.left.as_ref().is_some_and(|left| left.door == door)
                    }
                    Step::Taken(taken) => taken.door == door,
                    Step::Stopped(stopped) => stopped.left.as_ref() == Some(&door),
                    Step::Retrying(_) => false,
                }
            {
                continue;
            }
            // Compare with the door that recorded the refusal, before following a moved chat.
            let refreshes_same_refusal = matches!((step, shows),
                (Some(Step::Stopped(stopped)), Shows::Refused(refusal))
                if stopped.left.as_ref() == Some(&door)
                    && stopped.code.is_some() && stopped.code == refusal.runner_code
            );
            if matches!(shows, Shows::Refused(_) | Shows::Unknown) {
                follows_the_entry(held, &self.world, &door);
            }
            let old_door = left_behind(held, &self.world, shows, &door);
            let (shows, door) = match &old_door {
                Some(old_door) => (&Shows::Unknown, old_door),
                None => (shows, &door),
            };
            if wishes::settled_by_the_list(held, id, shows, door, now) {
                continue;
            }
            if let Shows::Waits { .. } | Shows::Other = shows
                && let Some(taken) = is_taken(held, door, now)
            {
                taken.is_in_line = matches!(shows, Shows::Waits { .. });
                if !taken.is_in_line
                    && let Some(awaits) = &mut taken.awaits
                {
                    awaits.account_reset_at_ms = None;
                }
            }
            match shows {
                Shows::Arrived => arrives(held, now),
                Shows::Waits { awaits } => {
                    if let Some(taken) = is_taken(held, door, now) {
                        taken.awaits.clone_from(awaits);
                    }
                }
                Shows::Refused(_) => {
                    if let Some((stop, permits_retry)) = refusal {
                        ends(held, stop, door, now, refreshes_same_refusal, permits_retry);
                    }
                }
                Shows::Unknown => may_have_arrived(held, door, now),
                // The answer to the person's own wish may have been lost. Then their words are still wanted here.
                Shows::TakenBack if is_wanted_back(held) => wishes::has_let_go_after_all(held, now),
                Shows::TakenBack => arrives(held, now),
                Shows::NeverSeen => was_never_seen(held, door, now),
                Shows::Other => {}
            }
        }
    }

    pub(crate) fn room_shows(&mut self, shows: &RoomShows) {
        let door = Door::Room(shows.room.clone());
        let now = self.turn.now;
        if let Some(list) = &shows.waiting {
            for entry in &list.entries {
                let Some(held) = self.held.get_mut(&entry.id) else {
                    continue;
                };
                match &entry.state {
                    PostState::Sending { waiting } => {
                        let awaits = waiting.clone().map(|reason| Awaits {
                            party: ROOMS_HUB.to_owned(),
                            reason,
                            ..Awaits::default()
                        });
                        is_under_way(held, &door, list.is_whole, entry, awaits, now);
                    }
                    PostState::Other => {
                        is_under_way(held, &door, list.is_whole, entry, None, now);
                    }
                    PostState::Rejected { reason } => {
                        ends(
                            held,
                            answer::rejected(reason.clone()),
                            &door,
                            now,
                            false,
                            false,
                        );
                    }
                }
            }
            if list.is_whole {
                let ids: Vec<_> = list.entries.iter().map(|entry| &entry.id).collect();
                self.is_not_in(&door, &ids, shows.oldest);
            }
        }
        for held in self.held.values_mut() {
            let event = held.free().and_then(|live| match &live.step {
                Step::Taken(taken) if taken.door == door => taken.event.as_ref(),
                _ => None,
            });
            if event.is_some_and(|event| shows.events.contains(event)) {
                arrives(held, now);
            }
        }
        for id in &shows.posts {
            if let Some(held) = self.held.get_mut(id)
                && held
                    .free()
                    .is_some_and(|live| is_for_the_room(&live.to, &shows.room))
            {
                arrives(held, now);
            }
        }
    }

    /// Every other post that this room has taken isn't in its whole list of waiting ones.
    fn is_not_in(&mut self, door: &Door, ids: &[&MessageId], oldest: Option<Millis>) {
        let now = self.turn.now;
        for (id, held) in &mut self.held {
            let Some(live) = held.free() else {
                continue;
            };
            let Step::Taken(taken) = &live.step else {
                continue;
            };
            if taken.door != *door || ids.contains(&id) {
                continue;
            }
            // Everything that is shown is newer, so this one is in the part that isn't, for example after a compaction.
            let is_older =
                oldest.is_some_and(|oldest| oldest > taken.at.saturating_add(CLOCKS_DIFFER));
            let has_left_the_list = taken.listed.is_some_and(|listed| !listed.is_over(now));
            if has_left_the_list || is_older {
                arrives(held, now);
            }
        }
    }
}

/// A report about another address cannot revoke the proof, and a missing row in a partial list is not a report.
fn revokes_retry(held: &mut Held, door: &Door, listed: Option<&answer::Stop>) {
    let live = if let Some(open) = &mut held.command {
        // If a local edit or deletion fails to be stored, its undo must not restore a stale offer.
        matches!(open.undo.step, Step::Stopped(_)).then_some(open.undo.as_mut())
    } else {
        held.free()
    };
    let Some(live) = live else {
        return;
    };
    let stopped = match &mut live.step {
        Step::Stopped(stopped) => stopped,
        Step::Retrying(retry) if !retry.listed => &mut retry.original,
        _ => return,
    };
    if stopped.left.as_ref() == Some(door)
        && stopped.listed_retry == ListedRetry::Proved
        && !listed.is_some_and(|stop| stop.code == stopped.code)
    {
        stopped.listed_retry = ListedRetry::Revoked;
        held.has_to_write(Dirt::Now);
    }
}

/// A stopped entry is still the same message when the current chat shows it under the same id.
fn follows_the_entry(held: &mut Held, world: &World, door: &Door) {
    let Some(live) = held.free() else {
        return;
    };
    if !matches!(live.to, To::Fonso { .. }) || world.door(&live.to).as_ref() != Some(door) {
        return;
    }
    if let Step::Stopped(stopped) = &mut live.step
        && !crate::retry::account_stop(stopped)
        && !awaits_account_entry(stopped)
        && stopped.left.as_ref().is_some_and(|left| left != door)
    {
        stopped.left = Some(door.clone());
        held.has_to_write(Dirt::Now);
    }
}

/// Whether it's for this room, by whichever of its computers.
fn is_for_the_room(to: &To, shown: &Room) -> bool {
    matches!(to, To::Room { room, .. } if room.room == shown.room)
}

/// The chat or the room has the message, or somebody has taken it back. Its words aren't needed here any more.
fn arrives(held: &mut Held, now: Now) {
    let Some(live) = held.free() else {
        return;
    };
    // If the app ends before this is stored, a taken message is only taken once more, and the chat shows it again. But
    // any other would go out again.
    let dirt = match live.step {
        Step::Taken(_) => Dirt::Lazy,
        _ => Dirt::Now,
    };
    held.lose_words(dirt, now);
}

/// Whether it has stopped after the person had asked its computer for the words.
fn is_wanted_back(held: &mut Held) -> bool {
    let step = held.free().map(|live| &live.step);
    matches!(step, Some(Step::Stopped(stopped)) if stopped.is_wanted_back)
}

/// The computer lists the message, so it has taken it. `None` if this is no news about it.
fn is_taken<'a>(held: &'a mut Held, door: &Door, now: Now) -> Option<&'a mut Taken> {
    let mut dirt = Dirt::None;
    let live = held.free()?;
    match &live.step {
        Step::Taken(_) => {}
        Step::Stopped(stopped) if stopped.is_final => return None,
        Step::Retrying(_) => return None,
        Step::Waiting(_) | Step::Stopped(_) => {
            live.take(Taken::new(door.clone(), None, now));
            dirt = Dirt::Now;
        }
    }
    if let Step::Taken(taken) = &mut live.step
        && taken.door != *door
    {
        taken.moves_to(door.clone());
        dirt = dirt.max(Dirt::Lazy);
    }
    held.has_to_write(dirt);
    match &mut held.free()?.step {
        Step::Taken(taken) => Some(taken),
        _ => None,
    }
}

/// The room lists the post. A whole list is remembered: when the post isn't in a later one, it has arrived.
fn in_the_list<'a>(
    held: &'a mut Held,
    door: &Door,
    is_whole: bool,
    now: Now,
) -> Option<&'a mut Taken> {
    let is_the_first = is_whole && is_taken(held, door, now)?.listed.is_none();
    if is_the_first {
        held.has_to_write(Dirt::Lazy);
    }
    let taken = is_taken(held, door, now)?;
    if is_whole {
        // That it was seen once more isn't worth a write. The older moment only makes the outbox more careful.
        taken.listed = Some(Ending::after(ROOM_LISTS_ENDED, now));
    }
    Some(taken)
}

/// The post is in the list, so the room will show it under this event.
fn is_under_way(
    held: &mut Held,
    door: &Door,
    is_whole: bool,
    entry: &WaitingPost,
    awaits: Option<Awaits>,
    now: Now,
) {
    let Some(taken) = in_the_list(held, door, is_whole, now) else {
        return;
    };
    taken.awaits = awaits;
    if taken.event.is_none() && entry.event.is_some() {
        taken.event.clone_from(&entry.event);
        held.has_to_write(Dirt::Lazy);
    }
}

fn awaits_account_entry(stopped: &crate::message::Stopped) -> bool {
    stopped.code.as_deref() == Some("not_delivered")
        && (matches!(stopped.why, Why::Refused { .. })
            || matches!(&stopped.why, Why::NotDelivered(Some(reason)) if matches!(reason.as_str(), "routing_refused" | "error")))
}

/// The chat or room reports that the message has ended.
fn ends(
    held: &mut Held,
    stop: answer::Stop,
    door: &Door,
    now: Now,
    refreshes_same_refusal: bool,
    permits_retry: bool,
) {
    let Some(live) = held.free() else {
        return;
    };
    if let Step::Stopped(stopped) = &mut live.step
        && stopped.is_final
    {
        // A replayed receipt lacks the original end time. The same chat's
        // list can supply it once. Later lists must not restart that pause.
        let confirms_account = awaits_account_entry(stopped)
            && stopped.left.as_ref() == Some(door)
            && matches!(
                stop.code.as_deref(),
                Some("account_limit_exhausted" | "account_selection_refused")
            )
            && match (&stopped.why, &stop.why) {
                (Why::Refused { by: old, .. }, Why::Refused { by: new, .. }) => old == new,
                (Why::NotDelivered(_), Why::Refused { .. }) => true,
                _ => false,
            };
        let proves_listed_refusal = permits_retry
            && stopped.left.as_ref() == Some(door)
            && stopped.listed_retry == ListedRetry::Unproved
            && !matches!(
                stopped.why,
                Why::NotChecked | Why::HostRefused(_) | Why::NotBackedUp | Why::TakenBack
            );
        if !confirms_account && !proves_listed_refusal {
            // A newer pool snapshot updates the display, not the retry decision or its deadline.
            if refreshes_same_refusal && stopped.account_reset_at_ms != stop.account_reset_at_ms {
                stopped.account_reset_at_ms = stop.account_reset_at_ms;
                held.has_to_write(Dirt::Now);
            }
            return;
        }
    }
    live.stops(stop, now);
    ended_behind(live, door);
    if permits_retry && let Step::Stopped(stopped) = &mut live.step {
        stopped.listed_retry = ListedRetry::Proved;
    }
    held.has_to_write(Dirt::Now);
}

/// Notes that it's this chat or room that has said so.
fn ended_behind(live: &mut Live, door: &Door) {
    if let Step::Stopped(stopped) = &mut live.step {
        stopped.left = Some(door.clone());
    }
}

/// The list says that nobody knows whether the message ran.
fn may_have_arrived(held: &mut Held, door: &Door, now: Now) {
    let Some(live) = held.free() else {
        return;
    };
    let is_known = |why: &Why| *why == Why::MayHaveArrived;
    if matches!(&live.step, Step::Stopped(stopped) if stopped.is_final || is_known(&stopped.why)) {
        return;
    }
    live.stops_because(Why::MayHaveArrived, None, now);
    ended_behind(live, door);
    held.has_to_write(Dirt::Now);
}

/// The old place of a message that was taken there, if its Fonso has moved on and the chat at the new place has never had it.
///
/// Then nobody can say any more what has become of it. The old place doesn't have the chat, and the new one doesn't know what the old
/// one had taken: the Fonso may have had the message before the move. When it turns up there later, the list says so.
fn left_behind(held: &mut Held, world: &World, shows: &Shows, door: &Door) -> Option<Door> {
    let live = held.free().filter(|_| *shows == Shows::NeverSeen)?;
    let Step::Taken(taken) = &live.step else {
        return None;
    };
    if taken.is_anothers {
        // It was refused at the old place, so the Fonso surely never got it there.
        return None;
    }
    let is_there_now =
        matches!(live.to, To::Fonso { .. }) && world.door(&live.to) == Some(door.clone());
    (is_there_now && taken.door != *door).then(|| taken.door.clone())
}

/// The computer was asked for the message by its id, and doesn't know it.
///
/// One that is still on its way isn't touched: the question can have overtaken it, and the next try says more.
fn was_never_seen(held: &mut Held, door: &Door, now: Now) {
    let Some(live) = held.free() else {
        return;
    };
    match &live.step {
        Step::Taken(taken) if taken.door == *door => arrives(held, now),
        Step::Stopped(stopped)
            if stopped.why == Why::MayHaveArrived
                && stopped.left.as_ref() == Some(door)
                // The chat of a backup has never seen what ran in the one that it replaced.
                && stopped.code.as_deref() != Some(answer::OUTCOME_UNKNOWN) =>
        {
            // After a call for the words, the computer can keep the old id as one that was taken back.
            let again = if stopped.is_wanted_back {
                answer::NEW_ID
            } else {
                answer::Again::SameId
            };
            let stop = answer::Stop {
                why: Why::NotDelivered(None),
                code: None,
                causes: None,
                account_reset_at_ms: None,
                again,
                is_final: false,
            };
            live.stops(stop, now);
            held.has_to_write(Dirt::Now);
        }
        _ => {}
    }
}
