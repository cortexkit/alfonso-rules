//! The switch for automatic updates.
//!
//! It stands where the computers say, and a tap only asks one of them to change it. Each change has a number that rises, and a
//! group of computers shares one row of numbers. The computer that gets a tap refuses it unless the number is the one that
//! the person has seen, so two devices can never undo each other's change without noticing.

use std::{collections::HashMap, sync::Arc};

use phone_merge::{ComputerKey, Millis};

use crate::{
    computers::{ComputerName, Computers, Lane, Standing},
    events::{Body, CallId, Order, SwitchChange, SwitchEnd},
    installed::{Setting, setting},
    json::Members,
    limits,
    page::WhichComputer,
    turn::Turn,
};

/// Which offer of the switch a tap is about. It's another one as soon as the switch stands otherwise, or would be changed at
/// another computer, and after each tap. The number means nothing: a screen only gives it back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SwitchId(pub u64);

/// The switch for automatic updates, for all computers together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Switch {
    /// How it stands, as a computer says it. `None` if that isn't known. Then it's shown neither on nor off.
    pub on: Option<bool>,
    /// The last change of it, if there ever was one.
    pub changed: Option<LastChange>,
    /// What has to be said beside it.
    pub status: Option<SwitchStatus>,
    /// What to give to [`Event::TapSwitch`](crate::Event::TapSwitch). `None` while it can't be tapped.
    pub tap: Option<SwitchId>,
    /// The computer that a tap goes to. It asks the person on this phone to verify that it's them, and the
    /// change counts for all.
    pub goes_to: Option<Arc<ComputerName>>,
}

/// The last change of the switch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LastChange {
    /// When, by the clock of the computer.
    pub at: Millis,
    /// On which computer.
    pub on: WhichComputer,
}

/// What is said beside the switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SwitchStatus {
    /// Nobody can say how it stands: no computer answers or says it, or they don't share one.
    Unavailable,
    /// A change is on its way, or it's being looked at.
    Checking,
    /// It wasn't changed, because it was changed somewhere else in the meantime.
    ChangedElsewhere,
    /// Nobody knows whether the change has arrived. The switch stands where the computers say.
    NotConfirmed,
    /// It wasn't changed.
    NotChanged,
    /// It wasn't changed, because the computer doesn't know the latest of the others yet.
    NotReady,
    /// It wasn't changed, because the person hasn't shown who they are.
    NotVerified,
}

/// Where a number of a change counts.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Group {
    Fleet(Arc<str>),
    /// A computer that stands for itself.
    Alone(ComputerKey),
}

fn group(setting: &Setting, lane: &Lane) -> Group {
    match &setting.fleet {
        Some(fleet) => Group::Fleet(fleet.clone()),
        None => Group::Alone(lane.computer.key.clone()),
    }
}

/// The latest that anybody has said about one group.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Latest {
    Setting(Setting),
    /// Two computers have named the same number and different things. Only a later number ends that.
    Contradiction(i64),
}

impl Latest {
    fn position(&self) -> i64 {
        match self {
            Self::Setting(setting) => setting.position,
            Self::Contradiction(position) => *position,
        }
    }
}

/// What a tap would change, and where it would go.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Offer {
    setting: Setting,
    group: Group,
    computer: Arc<ComputerName>,
}

#[derive(Debug, Default)]
enum Phase {
    #[default]
    Idle,
    /// A change is out.
    Sent {
        call: CallId,
        offer: Offer,
        on: bool,
    },
    /// A computer has done it, and nobody has read it back yet.
    Saved {
        group: Group,
        position: i64,
    },
    /// Nobody knows whether a change has arrived.
    Doubt {
        call: CallId,
        offer: Offer,
        on: bool,
        /// Only a reading with a higher number can know of it.
        after: u64,
        /// Then the person hears that it isn't known.
        until: Millis,
        /// They have heard it.
        is_told: bool,
    },
    Failed(SwitchStatus),
}

#[derive(Debug, Default)]
pub(crate) struct Switching {
    latest: HashMap<Group, Latest>,
    phase: Phase,
    /// What a computer has refused because there was a later change. It's never offered again.
    refused: Option<(Group, Setting)>,
    offer: Option<(SwitchId, Offer)>,
}

impl Switching {
    /// Works out anew what is true, after anything that may have changed it.
    pub fn look(&mut self, computers: &Computers, turn: &mut Turn) {
        self.latest.retain(|group, _| match group {
            Group::Alone(key) => computers.lane(key).is_some(),
            Group::Fleet(_) => true,
        });
        for (lane, setting) in said(computers) {
            self.learns(group(setting, lane), setting);
        }
        match &mut self.phase {
            Phase::Saved { group, position }
                if is_read_back(group, *position, &self.latest, computers) =>
            {
                self.phase = Phase::Idle;
            }
            Phase::Doubt {
                offer,
                on,
                after,
                until,
                is_told,
                ..
            } => {
                let of_later = |lane: &Lane| lane.is_current() && lane.heard > *after;
                let is_later = said(computers).any(|(lane, setting)| {
                    of_later(lane)
                        && group(setting, lane) == offer.group
                        && setting.position > offer.setting.position
                });
                if is_later {
                    let now = self.latest.get(&offer.group);
                    let is_as_wished = matches!(now, Some(Latest::Setting(now)) if now.on == *on);
                    self.phase = if is_as_wished {
                        Phase::Idle
                    } else {
                        Phase::Failed(SwitchStatus::ChangedElsewhere)
                    };
                } else {
                    // Another computer can lag behind, so only the computer that was asked can say "no".
                    let its = computers.lane(&offer.computer.key);
                    *is_told |= its.is_none_or(of_later) || turn.has_come(*until);
                }
            }
            _ => {}
        }
        let offer = self.offers(computers);
        let is_same = match (&self.offer, &offer) {
            (Some((_, before)), Some(now)) => before == now,
            (None, None) => true,
            _ => false,
        };
        if !is_same {
            self.offer = offer.map(|offer| (SwitchId(turn.number()), offer));
        }
    }

    fn learns(&mut self, group: Group, setting: &Setting) {
        let Some(known) = self.latest.get_mut(&group) else {
            self.latest.insert(group, Latest::Setting(setting.clone()));
            return;
        };
        if setting.position > known.position() {
            *known = Latest::Setting(setting.clone());
        } else if setting.position == known.position()
            && matches!(known, Latest::Setting(known) if known != setting)
        {
            *known = Latest::Contradiction(setting.position);
        }
    }

    /// The person has tapped.
    pub fn tapped(&mut self, seen: SwitchId, on: bool, turn: &mut Turn) {
        let is_seen = |offer: &&(SwitchId, Offer)| offer.0 == seen && offer.1.setting.on != on;
        let Some((_, offer)) = self.offer.as_ref().filter(is_seen) else {
            return;
        };
        let offer = offer.clone();
        let call = CallId(turn.number());
        turn.act(Order::Switch {
            call,
            computer: offer.computer.key.clone(),
            change: SwitchChange {
                on,
                position: offer.setting.position,
                fleet: offer.setting.fleet.clone(),
            },
        });
        self.phase = Phase::Sent { call, offer, on };
    }

    /// Returns whether all computers have to be read now.
    pub fn ended(&mut self, call: CallId, end: &SwitchEnd, turn: &Turn) -> bool {
        let (offer, on) = match &self.phase {
            Phase::Sent {
                call: open,
                offer,
                on,
            }
            | Phase::Doubt {
                call: open,
                offer,
                on,
                ..
            } if *open == call => (offer.clone(), *on),
            _ => return false,
        };
        let is_in_doubt = matches!(self.phase, Phase::Doubt { .. });
        self.phase = match end {
            SwitchEnd::NotKnown if is_in_doubt => return false,
            SwitchEnd::NotSent => Phase::Failed(SwitchStatus::NotChanged),
            SwitchEnd::Refused(code) => {
                if code == "setting_changed" {
                    self.refused = Some((offer.group, offer.setting));
                }
                Phase::Failed(match code.as_str() {
                    "setting_changed" => SwitchStatus::ChangedElsewhere,
                    "operator_declined" | "operator_presence_unavailable" => {
                        SwitchStatus::NotVerified
                    }
                    "hub_not_ready" => SwitchStatus::NotReady,
                    _ => SwitchStatus::NotChanged,
                })
            }
            SwitchEnd::Answer(body) if let Some(saved) = proof(body, &offer, on) => {
                self.learns(offer.group.clone(), &saved);
                Phase::Saved {
                    group: offer.group,
                    position: saved.position,
                }
            }
            // An answer that doesn't show the change is no better than none.
            SwitchEnd::Answer(_) | SwitchEnd::NotKnown => Phase::Doubt {
                call,
                offer,
                on,
                after: turn.number,
                until: turn.after(limits::CALL),
                is_told: false,
            },
        };
        true
    }

    /// Nobody looks any more. What was said about the last tap was for its reader.
    pub fn closes(&mut self) {
        if !matches!(self.phase, Phase::Sent { .. }) {
            self.phase = Phase::Idle;
        }
    }

    /// `None` without a paired computer: then there is nothing to switch.
    pub fn shown(&self, computers: &Computers) -> Option<Switch> {
        if computers.lanes.is_empty() {
            return None;
        }
        let is_busy = self.is_busy();
        let status = match &self.phase {
            Phase::Idle => None,
            Phase::Sent { .. } | Phase::Saved { .. } => Some(SwitchStatus::Checking),
            Phase::Doubt { is_told, .. } if *is_told => Some(SwitchStatus::NotConfirmed),
            Phase::Doubt { .. } => Some(SwitchStatus::Checking),
            Phase::Failed(status) => Some(*status),
        };
        let setting = self.stands(computers).map(|(_, setting)| setting);
        // The computer that has done it says so itself, before anybody has read it back.
        let saved = || match &self.phase {
            Phase::Saved { group, position }
                if groups(computers).iter().all(|one| one == group) =>
            {
                match self.latest.get(group) {
                    Some(Latest::Setting(saved)) if saved.position == *position => Some(saved),
                    _ => None,
                }
            }
            _ => None,
        };
        let setting = setting.or_else(saved);
        // While a computer hasn't answered yet, that's no reason to say that nothing can be known.
        let is_waiting =
            || (computers.lanes.iter()).any(|lane| lane.standing == Standing::Checking);
        let status = match (setting, status) {
            (None, None) if is_waiting() => Some(SwitchStatus::Checking),
            (None, None) => Some(SwitchStatus::Unavailable),
            (_, status) => status,
        };
        let offer = self.offer.as_ref().filter(|_| !is_busy);
        Some(Switch {
            on: setting.map(|setting| setting.on),
            changed: (setting.and_then(|setting| setting.changed.as_ref())).map(|(at, machine)| {
                LastChange {
                    at: *at,
                    on: WhichComputer::of(machine, computers),
                }
            }),
            status,
            tap: offer.map(|(id, _)| *id),
            goes_to: offer.map(|(_, offer)| offer.computer.clone()),
        })
    }

    fn is_busy(&self) -> bool {
        matches!(
            self.phase,
            Phase::Sent { .. } | Phase::Saved { .. } | Phase::Doubt { is_told: false, .. }
        )
    }

    /// The setting that holds for all: there's one group only, and a computer says now what is the latest about it.
    fn stands(&self, computers: &Computers) -> Option<(Group, &Setting)> {
        let mut groups = groups(computers).into_iter();
        let group = groups.next()?;
        if groups.next().is_some() {
            return None;
        }
        let Some(Latest::Setting(latest)) = self.latest.get(&group) else {
            return None;
        };
        let is_said_now =
            said(computers).any(|(lane, setting)| lane.is_current() && setting == latest);
        is_said_now.then_some((group, latest))
    }

    fn offers(&self, computers: &Computers) -> Option<Offer> {
        if self.is_busy() {
            return None;
        }
        let (group, setting) = self.stands(computers)?;
        let is_refused =
            (self.refused.as_ref()).is_some_and(|(at, refused)| *at == group && refused == setting);
        if is_refused {
            return None;
        }
        let (lane, _) = said(computers).find(|(lane, its)| {
            let can = lane.offers.is_some_and(|offers| offers.switch);
            can && lane.is_current() && *its == setting
        })?;
        Some(Offer {
            setting: setting.clone(),
            group,
            computer: lane.name.clone(),
        })
    }
}

/// What each computer has said last, whether it's current or not.
fn said(computers: &Computers) -> impl Iterator<Item = (&Lane, &Setting)> {
    (computers.lanes.iter()).filter_map(|lane| Some((lane, lane.installed()?.setting.as_ref()?)))
}

/// The groups that the paired computers belong to, each once.
fn groups(computers: &Computers) -> Vec<Group> {
    let mut groups = Vec::new();
    for (lane, setting) in said(computers) {
        let its = group(setting, lane);
        if !groups.contains(&its) {
            groups.push(its);
        }
    }
    groups
}

/// Whether a reading of the computers decides again after a change that was saved.
fn is_read_back(
    saved: &Group,
    position: i64,
    latest: &HashMap<Group, Latest>,
    computers: &Computers,
) -> bool {
    let is_contradicted = matches!(
        latest.get(saved),
        Some(Latest::Contradiction(at)) if *at >= position
    );
    is_contradicted
        || said(computers).any(|(lane, setting)| {
            lane.is_current() && (group(setting, lane) != *saved || setting.position >= position)
        })
}

/// The saved setting, if the answer shows that exactly this change was done.
fn proof(body: &Body, offer: &Offer, on: bool) -> Option<Setting> {
    let saved = setting(&Members::of_answer(&body.0, limits::PAGE_BYTES).ok()?)?;
    let is_it = saved.on == on
        && saved.fleet == offer.setting.fleet
        && saved.position > offer.setting.position;
    is_it.then_some(saved)
}
