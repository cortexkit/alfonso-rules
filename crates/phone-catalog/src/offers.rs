//! What can be done about a package, and why not.

use std::sync::Arc;

use crate::{
    computers::{Computers, Lane, Standing},
    installed::{Approval, HeldVersion, Pin, Update},
    names::{Kind, PackageId, Version},
    page::{Button, NoButton},
    walk::Public,
};

/// The update that a computer has for a package: the chosen version and the newer one. `None` unless the computer has said it
/// just now, and everything that it says about the package could be read.
pub(crate) fn update_at<'a>(
    lane: &'a Lane,
    id: &PackageId,
) -> Option<(&'a Arc<HeldVersion>, &'a Arc<str>)> {
    if !lane.is_sure_about(id) {
        return None;
    }
    let Pin::One(pin) = lane.installed()?.packages.get(id)?.pin() else {
        return None;
    };
    match &pin.update {
        Update::Offered { version, .. } => Some((pin, version)),
        Update::None | Update::Unclear => None,
    }
}

/// Whether a computer can be asked for a review of this package at all.
fn can_be_reviewed(id: &PackageId) -> bool {
    id.kind() != Kind::Other && id.is_from_a_registry()
}

/// The version that waits for an approval on this computer, if this phone can give it.
pub(crate) fn approval_at(lane: &Lane, id: &PackageId) -> Option<Arc<str>> {
    let can_review = lane.offers.is_some_and(|offers| offers.review);
    if !can_review || !lane.is_sure_about(id) || !can_be_reviewed(id) {
        return None;
    }
    let Pin::One(pin) = lane.installed()?.packages.get(id)?.pin() else {
        return None;
    };
    let is_it = pin.approval == Approval::Needed && Version::read(&pin.version).is_some();
    is_it.then(|| pin.version.clone())
}

/// The button of the page. The first computer in the order of pairing that answers and can make a review decides what it is.
pub(crate) fn button(id: &PackageId, public: &Public, computers: &Computers) -> Button {
    match decide(id, public, computers) {
        Ok(button) => button,
        Err(why) => Button::None(why),
    }
}

fn decide(id: &PackageId, public: &Public, computers: &Computers) -> Result<Button, NoButton> {
    let listed = public.rows.iter().find(|row| row.listing.id == *id);
    let listing = match listed {
        Some(row) if row.is_new => &row.listing,
        _ if public.is_reading() => return Err(NoButton::Checking),
        None if public.is_whole_and_new() => return Err(NoButton::NotInTheCatalog),
        _ => return Err(NoButton::ListingIsOld),
    };
    if !can_be_reviewed(id) {
        return Err(NoButton::NotUnderstood);
    }
    let mut why = match computers.lanes.is_empty() {
        true => NoButton::NoComputer,
        false => NoButton::NoComputerAnswers,
    };
    for lane in &computers.lanes {
        match lane.standing {
            Standing::Current => {}
            Standing::Checking => {
                why = NoButton::Checking;
                continue;
            }
            Standing::Silent | Standing::Refused => continue,
        }
        if !lane.is_sure_about(id) {
            if why == NoButton::NoComputerAnswers {
                why = NoButton::Unclear;
            }
            continue;
        }
        match lane.offers {
            // It isn't passed over: in a moment it may be the one that decides.
            None => return Err(NoButton::Checking),
            Some(offers) if !offers.review => {
                if why == NoButton::NoComputerAnswers {
                    why = NoButton::NotFromThePhone;
                }
                continue;
            }
            Some(_) => {}
        }
        let computer = lane.name.clone();
        let held = lane
            .installed()
            .and_then(|installed| installed.packages.get(id));
        let Some(held) = held else {
            let version = listing.version.clone();
            return match Version::read(&version) {
                Some(_) => Ok(Button::Install { computer, version }),
                None => Err(NoButton::NotUnderstood),
            };
        };
        if let Some((pin, newer)) = update_at(lane, id) {
            return Ok(Button::Update {
                computer,
                from: pin.version.clone(),
                to: newer.clone(),
            });
        }
        return Err(match held.pin() {
            Pin::One(_) => NoButton::Installed,
            Pin::Nothing | Pin::Unclear => NoButton::Unclear,
        });
    }
    Err(why)
}
