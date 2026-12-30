//! Looks whether the parts of a review fit together.
//!
//! The page puts together what stands at several places: a package, what its module says about it, its program, its sign-ins. If
//! two of them say different things, the person can't know which one holds, and there's no yes.

use std::collections::BTreeSet;

use crate::choices::ChoiceKind;
use crate::reading::{Notes, Wrong, each_once};
use crate::review::{Change, Content, FLOWS, NeedRow, PLUGINS, Package, Review, SourceRow, Status};

pub(crate) fn check(
    review: &Review,
    sources: &[SourceRow],
    needs: Option<&[NeedRow]>,
    has_choices: bool,
    notes: &Notes,
) {
    let contradicts = |place: &str| notes.add(place, Wrong::Contradicts);
    let packages = &review.packages;
    // With two of the same name, what is said about one could be meant for the other.
    each_once(
        packages.iter().map(|package| &package.name),
        "packages",
        notes,
    );

    let subject = &review.subject;
    let its = review.package(&subject.name);
    if !its.is_some_and(|its| its.version == subject.version && its.kind == subject.kind) {
        contradicts("subject");
    }
    check_change(review, its, needs.is_some() || has_choices, notes);
    check_sections(review, notes);

    let mut of_flows: Vec<SourceRow> = (review.flows())
        .map(|flow| SourceRow {
            package: flow.package.clone(),
            version: flow.version.clone(),
            reference: flow.source.reference.clone(),
            language: flow.source.language.clone(),
            digest: flow.source.digest.clone(),
            bytes: flow.source.bytes,
        })
        .collect();
    let mut sources = sources.to_vec();
    each_once(sources.iter().map(|row| &row.reference), "sources", notes);
    of_flows.sort();
    sources.sort();
    if of_flows != sources {
        contradicts("sources");
    }

    check_needs(review, needs.unwrap_or_default(), notes);

    for (at, choices) in review.choices.iter().enumerate() {
        let is_for_fonsos = choices.kind == ChoiceKind::Fonsos;
        let is_its = |(name, version): &(String, String)| {
            let owner = review.package(name);
            let module = if is_for_fonsos { PLUGINS } else { FLOWS };
            let changes = |owner: &&Package| {
                matches!(owner.status, Status::Added | Status::Updated { .. })
                    && owner.version == *version
                    && owner.kind.module() == Some(module)
            };
            // Who may use a plugin is only a question if it reaches something.
            let reaches = || {
                let mut plugins = review.plugins();
                plugins.any(|plugin| plugin.package == *name && plugin.service.is_some())
            };
            owner.filter(changes).is_some() && (!is_for_fonsos || reaches())
        };
        if !choices.packages.iter().all(is_its) {
            contradicts(&format!("picks.sections[{at}].package"));
        }
        // Who may use a plugin is said by the service that runs it, and by nobody else.
        let promise = review.promises.get(&choices.key);
        if promise.is_some_and(|promise| promise.issuer() != PLUGINS) {
            contradicts(&format!("picks.sections[{at}].grant"));
        }
    }
}

/// Whether the packages are what the change would lead to.
fn check_change(review: &Review, subject: Option<&Package>, asks_more: bool, notes: &Notes) {
    let packages = &review.packages;
    let needs_approval = packages.iter().any(|package| package.needs_approval_here);
    let (name, version, is_sound) = match &review.change {
        // A package that another one has brought along can be installed for itself.
        Change::Add { name, version } => (
            name,
            version.as_ref(),
            !needs_approval && subject.is_some_and(|its| its.status != Status::Removed),
        ),
        Change::Update { name, version, .. } => (
            name,
            Some(version),
            !needs_approval
                && subject.is_some_and(|its| matches!(its.status, Status::Updated { .. })),
        ),
        Change::ApproveHere { name, version } => (
            name,
            Some(version),
            needs_approval
                && !asks_more
                && packages
                    .iter()
                    .all(|package| package.status == Status::Present)
                && review.plugins().next().is_none()
                && (review.flows()).all(|flow| flow.is_present && flow.update.is_none()),
        ),
        Change::SomethingElse => return,
    };
    if *name != review.subject.name
        || version.is_some_and(|version| *version != review.subject.version)
        || !is_sound
    {
        notes.add("change", Wrong::Contradicts);
    }
}

/// Whether each module speaks about packages of its own, about each once, and about every one that changes.
fn check_sections(review: &Review, notes: &Notes) {
    let mut covered = BTreeSet::new();
    for (at, name, version) in review.covered() {
        let module = review.sections[at].module.as_str();
        let its = review.package(name);
        let is_its = its.is_some_and(|package| {
            // A package of an unknown sort is noted already.
            package.version == version
                && package.status != Status::Removed
                && package.kind.module().is_none_or(|its| its == module)
        });
        if !is_its || !covered.insert(name) {
            notes.add(format!("sections[{at}]"), Wrong::Contradicts);
        }
    }
    for (at, section) in review.sections.iter().enumerate() {
        if let Content::Plugins { plugins } = &section.content {
            for plugin in plugins {
                let from =
                    review
                        .package(&plugin.package)
                        .and_then(|package| match &package.status {
                            Status::Updated { from } => Some(from),
                            _ => None,
                        });
                if plugin.update.as_ref().map(|update| &update.from) != from {
                    notes.add(format!("sections[{at}]"), Wrong::Contradicts);
                }
            }
        }
    }
    // The person would say yes to something of which nothing is on the page.
    let is_approval = matches!(review.change, Change::ApproveHere { .. });
    for package in &review.packages {
        let has_to_be_there = match is_approval {
            true => package.kind.module() == Some(FLOWS),
            // What goes away does nothing any more, so no module has anything to say about it.
            false => !matches!(package.status, Status::Present | Status::Removed),
        };
        if review.is_complete && has_to_be_there && !covered.contains(package.name.as_str()) {
            notes.add("sections", Wrong::Contradicts);
        }
    }
}

/// Whether the list of sign-ins is what the plugins need, and else only what a flow needs.
fn check_needs(review: &Review, needs: &[NeedRow], notes: &Notes) {
    let mut of_plugins: Vec<_> = (review.plugins())
        .flat_map(|plugin| {
            plugin
                .needs
                .iter()
                .map(move |need| (plugin.package.as_str(), need))
        })
        .collect();
    let mut is_sound = needs
        .iter()
        .all(|row| row.reference == needs[0].reference && !row.reference.is_empty());
    for row in needs {
        let package = row.by.package.as_str();
        let is_its = review.package(package).is_some_and(|its| {
            its.version == row.by.version && its.kind.module() == Some(&row.by.module)
        });
        is_sound &= is_its;
        if row.by.module == PLUGINS {
            let place = of_plugins
                .iter()
                .position(|one| *one == (package, &row.need));
            is_sound &= place.map(|place| of_plugins.remove(place)).is_some();
        } else {
            is_sound &= row.by.module == FLOWS && row.need.address.is_none();
        }
    }
    let rows = needs.iter().map(|row| (&row.by.package, &row.need));
    each_once(rows, "needs", notes);
    if !is_sound || !of_plugins.is_empty() {
        notes.add("needs", Wrong::Contradicts);
    }
}
