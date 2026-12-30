//! The connection between the Catalog page and its installation review.

use crate::{Asked, Here, InstalledPackage, PackageKind, What};
use phone_catalog::{Button, ComputerKey, Package, Seen, State};

/// A current reading can prove absence (an empty vector). A missing or old reading cannot.
pub fn installed_on(package: &Package, key: &ComputerKey) -> Option<Vec<InstalledPackage>> {
    let id = &package.row.id;
    let computer = package
        .computers
        .iter()
        .find(|row| row.computer.key == *key)?;
    if computer.seen != Seen::Now {
        return None;
    }
    // Only the Catalog can distinguish an absent package from one with no readable versions.
    if computer.versions.is_empty() && computer.state != State::NotInstalled {
        return None;
    }
    let state = |state: &State| match state {
        State::Ready { .. } => Here::Ready,
        State::NeedsApproval => Here::NeedsApproval,
        State::NotReady { waits_for } => Here::Waiting {
            modules: waits_for.iter().map(|its| its.id.to_string()).collect(),
        },
        State::NotAvailable => Here::NotAvailable,
        State::NotInstalled | State::Unknown => Here::NotKnown,
        State::Offline => Here::Offline,
    };
    let versions = computer.versions.iter().map(|its| InstalledPackage {
        kind: PackageKind::from_word(&id.kind),
        name: id.name.to_string(),
        version: its.version.to_string(),
        is_selected: its.is_chosen == Some(true),
        state: state(&its.state),
    });
    Some(versions.collect())
}

/// What a tap on this page can ask for. The names and versions are those of the page.
fn asked_on(package: &Package, computer: &ComputerKey, what: What, version: &str) -> Asked {
    let row = &package.row;
    Asked {
        computer: computer.as_str().to_owned(),
        what,
        kind: PackageKind::from_word(&row.id.kind),
        name: row.id.name.to_string(),
        version: version.to_owned(),
        // Only for a skill from GitHub, and the catalog never offers a review of one.
        content: None,
        title: Some(row.title.text.to_string()),
    }
}

/// The exact install or update offered on this page, never a different computer.
pub fn review_of(package: &Package) -> Option<Asked> {
    match &package.button {
        Button::Install { computer, version } => {
            Some(asked_on(package, &computer.key, What::Add, version))
        }
        Button::Update { computer, from, to } => {
            let from = Some(from.to_string());
            Some(asked_on(package, &computer.key, What::Update { from }, to))
        }
        Button::None(_) => None,
    }
}

/// Only versions awaiting approval, on their respective paired computers.
pub fn approvals_of(package: &Package) -> Vec<(ComputerKey, Asked)> {
    let computers = package.computers.iter().filter_map(|its| {
        let key = &its.computer.key;
        let asked = asked_on(package, key, What::ApproveHere, its.approve.as_ref()?);
        Some((key.clone(), asked))
    });
    computers.collect()
}
