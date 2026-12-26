//! What chats and rooms show of the messages. Only this ends a message that was taken, and it settles every doubt.

use crate::answer;
use crate::events::{Millis, Now};
use crate::limits::{CLOCKS_DIFFER, ROOM_LISTS_ENDED};
use crate::lists::{Awaits, ChatShows, PostState, ROOMS_HUB, RoomShows, Shows, WaitingPost};
use crate::machine::{Outbox, World};
use crate::message::{Dirt, Held, Live, Step, Taken};
use crate::names::{Door, MessageId, To};
use crate::shown::Why;
use crate::turn::Ending;
use crate::wishes;

impl Outbox {
    pub(crate) fn chat_shows(&mut self, shows: &ChatShows) {
        let door = Door::Chat(shows.chat.clone());
        let now = self.turn.now;
        for (id, shows) in &shows.messages {
            let Some(held) = self.held.get_mut(id) else {
                continue;
            };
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
            }
            match shows {
                Shows::Arrived => arrives(held, now),
                Shows::Waits { awaits } => {
                    if let Some(taken) = is_taken(held, door, now) {
                        taken.awaits.clone_from(awaits);
                    }
                }
                Shows::Refused(unsent) => ends(held, answer::unsent(unsent), door, now),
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
                        ends(held, answer::rejected(reason.clone()), &door, now);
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

/// A stopped entry is still the same message when the current chat shows it under the same id.
fn follows_the_entry(held: &mut Held, world: &World, door: &Door) {
    let Some(live) = held.free() else {
        return;
    };
    if !matches!(live.to, To::Fonso { .. }) || world.door(&live.to).as_ref() != Some(door) {
        return;
    }
    if let Step::Stopped(stopped) = &mut live.step
        && stopped.left.as_ref().is_some_and(|left| left != door)
    {
        stopped.left = Some(door.clone());
        held.has_to_write(Dirt::Now);
    }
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

/// The list says that the message has ended without reaching anybody.
fn ends(held: &mut Held, stop: answer::Stop, door: &Door, now: Now) {
    let Some(live) = held.free() else {
        return;
    };
    if matches!(&live.step, Step::Stopped(stopped) if stopped.is_final) {
        // The same list comes again and again.
        return;
    }
    live.stops(stop, now);
    ended_behind(live, door);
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
            if stopped.why == Why::MayHaveArrived && stopped.left.as_ref() == Some(door) =>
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
                again,
                is_final: false,
            };
            live.stops(stop, now);
            held.has_to_write(Dirt::Now);
        }
        _ => {}
    }
}
