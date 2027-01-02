//! The page of one package.

use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
};

use phone_merge::FonsoId;

use crate::{
    computers::{Computers, Lane, Standing},
    installed::{Approval, Held, HeldVersion, Here, Pin, Source, Update, Uses},
    list::{Rows, outside, publisher_of, shown_public, united, versions},
    names::{NameAndVersion, PackageId},
    offers::{approval_at, button},
    page::{
        Blocker, ByItself, Chosen, GitHub, Module, Newer, OnComputer, OneVersion, Package,
        Platform, Published, Row, Seen, State, Title, UsedByFonso, UsedInProject, Users,
        WhichComputer, WhichPackage,
    },
    public::Listing,
    walk::Public,
};

/// What the Fonsos and projects are called.
#[derive(Debug, Default)]
pub(crate) struct Called {
    pub fonsos: HashMap<FonsoId, Arc<str>>,
    pub projects: HashMap<Arc<str>, Arc<str>>,
}

/// What a page is made of.
pub(crate) struct Around<'a> {
    pub public: &'a Public,
    pub computers: &'a Computers,
    pub called: &'a Called,
    pub rows: &'a Rows,
}

pub(crate) fn package(row: &Arc<Row>, around: &Around<'_>) -> Package {
    let id = &row.id;
    let (public, computers) = (around.public, around.computers);
    let listed = public.rows.iter().find(|row| row.listing.id == *id);
    let uses = versions(id, computers).map(|version| &version.uses);
    let knows_all = |lane: &Lane| lane.is_sure_about(id) && knows_who_uses_it(lane);
    let is_said = computers.lanes.iter().all(knows_all);
    Package {
        row: row.clone(),
        outside: outside(id, listed.map(|row| &*row.listing), computers),
        published: listed.map(|row| published(&row.listing, row.is_new)),
        public: shown_public(public),
        computers: (computers.lanes.iter())
            .map(|lane| on_computer(row, lane, around))
            .collect(),
        users: users(uses, is_said, around),
        button: button(id, public, computers),
    }
}

fn published(listing: &Listing, is_new: bool) -> Published {
    let ability = listing.ability.as_ref();
    let plugin = listing.plugin.as_ref();
    let platform = |name: &Arc<str>| match &**name {
        "macos" => Platform::MacOs,
        "windows" => Platform::Windows,
        "linux" => Platform::Linux,
        _ => Platform::Other,
    };
    let platforms = ability.and_then(|ability| ability.platforms.as_ref());
    Published {
        version: listing.version.clone(),
        at: listing.published_at,
        platforms: (platforms.into_iter())
            .flat_map(|names| names.iter())
            .map(platform)
            .collect(),
        reads: ability
            .and_then(|ability| ability.reads)
            .or_else(|| plugin?.reads),
        changes: ability
            .and_then(|ability| ability.acts)
            .or_else(|| plugin?.writes),
        actions_come_later: plugin.is_some_and(|plugin| plugin.tools_from_server),
        namespace: ability.and_then(|ability| ability.namespace.clone()),
        memory: listing.memory.clone(),
        is_new,
    }
}

fn on_computer(row: &Row, lane: &Lane, around: &Around<'_>) -> OnComputer {
    let id = &row.id;
    let installed = lane.installed();
    let held = installed.and_then(|installed| installed.packages.get(id));
    let pin = held.map(Held::pin);
    let is_sure = lane.is_sure_about(id);
    let said = match (held, pin) {
        (None, _) if is_sure => State::NotInstalled,
        (Some(held), Some(Pin::One(pin))) => state(held, pin, lane, is_sure),
        // None is chosen, and one is still in use.
        (Some(held), Some(Pin::Nothing)) => {
            let in_use = held.versions.iter().find(|one| one.here == Here::Active);
            in_use.map_or(State::Unknown, |one| state(held, one, lane, is_sure))
        }
        // Older computers don't say which one is chosen. With a single version there's no question.
        (Some(held), _) => match &held.versions[..] {
            [only] => state(held, only, lane, is_sure),
            _ => State::Unknown,
        },
        _ => State::Unknown,
    };
    let versions = held.map(|held| &held.versions[..]).unwrap_or_default();
    // The trouble is about what the computer has chosen and can't make ready, and not about anything that is.
    let is_stuck = (versions.iter())
        .any(|one| one.pinned == Some(true) && matches!(one.here, Here::Waiting | Here::Unknown));
    let trouble = installed.and_then(|installed| installed.blocked.as_ref());
    OnComputer {
        computer: lane.name.clone(),
        state: match lane.standing {
            Standing::Silent => State::Offline,
            _ => said,
        },
        seen: match &lane.known {
            None => Seen::Never,
            Some(_) if lane.is_current() => Seen::Now,
            Some(known) => Seen::Earlier { at: known.read_at },
        },
        chosen: match pin {
            Some(Pin::One(pin)) => Chosen::Version {
                version: pin.version.clone(),
            },
            Some(Pin::Nothing) => Chosen::Nothing,
            None if is_sure => Chosen::Nothing,
            Some(Pin::Unclear) | None => Chosen::Unknown,
        },
        versions: (held.into_iter())
            .flat_map(|held| held.versions.iter().map(move |one| (held, one)))
            .map(|(held, one)| one_version(row, held, one, lane, is_sure, around))
            .collect(),
        trouble: trouble.filter(|_| is_stuck).map(|blocked| Blocker {
            what: blocked.why.clone(),
            module: blocked.module.as_ref().map(|id| module(lane, id)),
            package: (blocked.package.as_ref()).map(|one| which_package(one, id, around)),
        }),
        approve: approval_at(lane, id),
        check: installed.and_then(|installed| installed.check.clone()),
    }
}

/// A package that a computer names on the page of `shown`, which can be another one.
fn which_package(one: &NameAndVersion, shown: &PackageId, around: &Around<'_>) -> WhichPackage {
    // The page has only the versions of its own package. With a single one, a number would say nothing new.
    let on_the_page: BTreeSet<&Arc<str>> = versions(shown, around.computers)
        .filter(|_| one.name == shown.name)
        .map(|held| &held.version)
        .collect();
    let title = around.rows.title_of(&one.name).cloned();
    WhichPackage {
        name: one.name.clone(),
        title: title.unwrap_or_else(|| Title {
            text: one.name.clone(),
            scope: None,
        }),
        version: (on_the_page.len() > 1).then(|| one.version.clone()),
    }
}

/// How one version stands, as the computer has said it last.
fn state(held: &Held, version: &HeldVersion, lane: &Lane, is_sure: bool) -> State {
    // Before everything else: an older version can still be in use while the chosen one waits for a yes.
    if version.pinned == Some(true) {
        match version.approval {
            Approval::NotNeeded => {}
            Approval::Needed => return State::NeedsApproval,
            Approval::Unclear => return State::Unknown,
        }
    }
    match version.here {
        Here::Active => State::Ready {
            is_going: is_sure && held.pin() == Pin::Nothing,
        },
        Here::Waiting => {
            let mut waits_for: Vec<Module> = Vec::new();
            for id in version.waits_for.iter() {
                let module = module(lane, id);
                if !waits_for.contains(&module) {
                    waits_for.push(module);
                }
            }
            State::NotReady {
                waits_for: waits_for.into(),
            }
        }
        Here::Skipped => State::NotAvailable,
        Here::Unknown => State::Unknown,
    }
}

/// A service by its id, with the name that its computer gives it.
fn module(lane: &Lane, id: &Arc<str>) -> Module {
    // The computers call one service, Automations, sometimes `automations` and sometimes `basal`.
    let id = match &**id {
        "automations" => "basal".into(),
        _ => id.clone(),
    };
    let mut modules = lane.computer.modules.iter();
    let name = modules.find(|(known, _)| *known == id);
    Module {
        name: name.map(|(_, name)| name.clone()),
        id,
    }
}

fn one_version(
    row: &Row,
    held: &Held,
    version: &HeldVersion,
    lane: &Lane,
    is_sure: bool,
    around: &Around<'_>,
) -> OneVersion {
    let title = Title::of(&row.id, version.title.as_ref());
    OneVersion {
        version: version.version.clone(),
        title: (version.title.is_some() && title != row.title).then_some(title),
        publisher: publisher_of(&row.id, version),
        state: state(held, version, lane, is_sure),
        is_chosen: version.pinned,
        is_wanted_itself: match &version.required_by {
            _ if version.selected => Some(true),
            Some(_) => Some(false),
            None => None,
        },
        needed_by: version.required_by.clone(),
        update: newer(held, version, lane, is_sure),
        came_by_itself: version.updated_itself.as_ref().map(|its| ByItself {
            at: its.at,
            on: WhichComputer::of(&its.machine, around.computers),
        }),
        users: users(
            std::iter::once(&version.uses),
            is_sure && knows_who_uses_it(lane),
            around,
        ),
        memory: version.memory.clone(),
        github: match &version.source {
            Source::GitHub {
                repository,
                skill,
                digest,
            } => Some(GitHub {
                repository: repository.clone(),
                skill: skill.clone(),
                digest: digest.clone(),
            }),
            Source::Registry | Source::Other => None,
        },
    }
}

/// Only the chosen version can have an update, and only a complete look for updates can say that there's none. Such a look is
/// about the packages that somebody has chosen. One that is only there because another package needs it is updated with that.
fn newer(held: &Held, version: &HeldVersion, lane: &Lane, is_sure: bool) -> Newer {
    let is_chosen = matches!(held.pin(), Pin::One(pin) if pin.version == version.version);
    if !is_sure || !is_chosen {
        return Newer::Unknown;
    }
    let check = lane
        .installed()
        .and_then(|installed| installed.check.as_ref());
    match &version.update {
        Update::Offered {
            version,
            how,
            needs_approval,
        } => Newer::Available {
            version: version.clone(),
            how: *how,
            needs_approval: *needs_approval,
        },
        Update::None if version.selected && check.is_some_and(|check| check.complete) => {
            Newer::None
        }
        Update::None | Update::Unclear => Newer::Unknown,
    }
}

/// Whether the computer has heard from all others who uses a package. If it hasn't, "nobody" would be a guess.
fn knows_who_uses_it(lane: &Lane) -> bool {
    lane.installed()
        .is_some_and(|installed| !installed.uses_behind)
}

fn users<'a>(
    uses: impl Iterator<Item = &'a Uses> + Clone,
    is_said: bool,
    around: &Around<'_>,
) -> Users {
    let (fonsos, all_fonsos) = united(uses.clone().map(|uses| uses.fonsos.as_ref()));
    let (projects, all_projects) = united(uses.clone().map(|uses| uses.projects.as_ref()));
    let (machines, all_machines) = united(uses.map(|uses| uses.machines.as_ref()));
    let fonso = |id: &Arc<str>| {
        let id = FonsoId::from(&**id);
        UsedByFonso {
            name: around.called.fonsos.get(&id).cloned(),
            id,
        }
    };
    let project = |id: &Arc<str>| UsedInProject {
        name: around.called.projects.get(id).cloned(),
        id: id.clone(),
    };
    Users {
        fonsos: fonsos.into_iter().map(fonso).collect(),
        projects: projects.into_iter().map(project).collect(),
        computers: (machines.into_iter())
            .map(|machine| WhichComputer::of(machine, around.computers))
            .collect(),
        is_all: is_said && all_fonsos && all_projects && all_machines,
    }
}
