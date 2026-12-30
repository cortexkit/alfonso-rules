//! Rooms from several computers, each listed once and served by one computer.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use crate::changes::Keyed;
use crate::ids::{ComputerKey, RoomId};
use crate::known::{Carried, Computer, Millis, Room};
use crate::work::Work;

/// A room in the common list.
#[derive(Clone, Debug, PartialEq)]
pub struct RoomRow<C: Carried> {
    /// The room.
    pub room: RoomId,
    /// The computer that serves it: it's read from there, and everything that the person writes goes there.
    pub computer: ComputerKey,
    /// When that computer has answered last, if it's silent.
    pub silent_since: Option<Millis>,
    /// The number of the newest event there.
    pub head_seq: u64,
    /// When something last happened in it.
    pub last_activity: Option<Millis>,
    /// The caller's value from that computer's row.
    pub carry: C::Room,
}

impl<C: Carried> Keyed for RoomRow<C> {
    type Key = RoomId;
    fn key(&self) -> &RoomId {
        &self.room
    }
}

/// Makes one list of all rooms, and says which computer serves each.
///
/// The computer that serves a room stays the same while it answers and lists the room. All computers list a shared
/// room, and their numbers differ only by the moment of reading, so "the highest number" would name another computer
/// after each round. It decides only when a new one has to be found.
///
/// Each computer's rooms keep their order. Between the computers the latest activity comes first, and at the same
/// moment the computer that was paired first.
pub(crate) fn merge_rooms<C: Carried>(
    computers: &[Computer<C>],
    remembered: &BTreeMap<RoomId, ComputerKey>,
    work: &Work,
) -> (Vec<RoomRow<C>>, BTreeMap<RoomId, ComputerKey>) {
    let mut servers: HashMap<&RoomId, (usize, &Room<C::Room>)> = HashMap::new();
    for (index, computer) in computers.iter().enumerate() {
        for room in work.each(computer.rooms.iter().flatten()) {
            let strength = |index: usize, room: &Room<C::Room>| {
                let computer: &Computer<C> = &computers[index];
                (
                    computer.silent_since.is_none(),
                    remembered.get(&room.id) == Some(&computer.key),
                    room.head_seq,
                )
            };
            let best = servers.entry(&room.id).or_insert((index, room));
            if strength(index, room) > strength(best.0, best.1) {
                *best = (index, room);
            }
        }
    }

    let mut waiting: Vec<VecDeque<&Room<C::Room>>> = Vec::new();
    for (index, computer) in computers.iter().enumerate() {
        let mut listed = HashSet::new();
        waiting.push(
            work.each(computer.rooms.iter().flatten())
                .filter(|room| servers[&room.id].0 == index && listed.insert(&room.id))
                .collect(),
        );
    }
    let mut rows = Vec::new();
    loop {
        let mut next: Option<(usize, Option<Millis>)> = None;
        for (index, rooms) in waiting.iter().enumerate() {
            let Some(room) = rooms.front() else { continue };
            // `None` is less than any moment, so a room without one comes after those that have one.
            if next.is_none_or(|(_, latest)| room.last_activity > latest) {
                next = Some((index, room.last_activity));
            }
        }
        let Some((index, _)) = next else { break };
        let Some(room) = waiting[index].pop_front() else {
            break;
        };
        work.one();
        let computer = &computers[index];
        rows.push(RoomRow {
            room: room.id.clone(),
            computer: computer.key.clone(),
            silent_since: computer.silent_since,
            head_seq: room.head_seq,
            last_activity: room.last_activity,
            carry: room.carry.clone(),
        });
    }

    let mut serving: BTreeMap<RoomId, ComputerKey> = rows
        .iter()
        .map(|row| (row.room.clone(), row.computer.clone()))
        .collect();
    // A computer that hasn't been read yet may well go on listing the rooms it served.
    let unread: HashSet<&ComputerKey> = computers
        .iter()
        .filter(|computer| computer.rooms.is_none())
        .map(|computer| &computer.key)
        .collect();
    for (room, computer) in remembered {
        if unread.contains(computer) {
            serving
                .entry(room.clone())
                .or_insert_with(|| computer.clone());
        }
    }
    (rows, serving)
}
