//! From the lists of the computers to the rows of the page: which copies are one permission, under whom each stands, and in
//! which order. It's done once for each change of a list or a name, and not for each look at the page.

use std::{
    cmp::Ordering,
    collections::{BTreeMap, HashMap, HashSet},
    sync::Arc,
};

use phone_merge::{ComputerKey, FonsoId, Millis};
use phone_signed::{OwnFonso, Place as Known};

use crate::{
    held::{Grant, Held, Holder, Kind, Stop},
    list::HeldModule,
    permissions::Fonso,
    rows::{
        ComputerName, Effect, HolderKey, HolderRow, Module, PermissionIdentity, RowKey, TheirWords,
        Waiting,
    },
    words::folded,
    work::Counter,
};

/// One computer, as the join needs it.
pub(crate) struct Side<'a> {
    pub name: &'a Arc<ComputerName>,
    /// Each with its name, and with that name for a search.
    pub modules: Vec<(&'a HeldModule, Arc<Module>, Arc<str>)>,
}

/// A permission on one computer.
#[derive(Clone, Debug)]
pub(crate) struct Copy {
    /// The computer's place in the order of pairing.
    pub lane: usize,
    pub module: Arc<Module>,
    pub module_search: Arc<str>,
    pub row: Arc<Held>,
    pub identity: Option<PermissionIdentity>,
    /// When it was seen last, if the newest list doesn't have it.
    pub carried: Option<Option<Millis>>,
}

impl Copy {
    /// What keeps it from counting here, by the word of the newest list. An older one says nothing about now.
    pub(crate) fn stop(&self) -> Option<&Stop> {
        let is_there = self.carried.is_none() && self.row.kept.is_none();
        self.row.stop.as_ref().filter(|_| is_there)
    }

    /// Why it doesn't count here yet, by the word of the newest list.
    pub(crate) fn waiting(&self) -> Option<Waiting> {
        let is_there = self.carried.is_none() && self.row.kept.is_none();
        self.row.waiting.filter(|_| is_there)
    }

    /// Why it's in force here and doesn't work, by the word of the newest list.
    pub(crate) fn problem(&self) -> Option<&TheirWords> {
        let is_there = self.carried.is_none() && self.row.kept.is_none();
        self.row.problem.as_ref().filter(|_| is_there)
    }
}

/// One row of the page: the same permission on one or several computers.
#[derive(Clone, Debug)]
pub(crate) struct Group {
    pub key: RowKey,
    /// In the order of pairing, at most one for each computer.
    pub copies: Vec<Copy>,
    /// Another rule of the holder reads the same.
    pub reads_like_another: bool,
}

impl Group {
    pub(crate) fn first(&self) -> &Held {
        &self.copies[0].row
    }

    /// It's removed where it was, and only says how far it is elsewhere.
    fn is_kept(&self) -> bool {
        self.copies.iter().all(|copy| copy.row.kept.is_some())
    }

    /// Whether each of its computers says that it doesn't count there: something stops it, or it waits.
    pub(crate) fn counts_nowhere(&self) -> bool {
        (self.copies.iter()).all(|copy| copy.stop().is_some() || copy.waiting().is_some())
    }
}

/// A row by its computer's place, its module and its id there.
type RowOn = (usize, Arc<str>, Arc<str>);

/// The refusals that keep something from counting, each with its holder's place on the page and its own place there.
pub(crate) type Stoppers = HashMap<RowOn, (usize, usize)>;

/// Looks for them once for each change of a list, so that no row has to look through all others.
pub(crate) fn stoppers(holders: &[HolderGroup], work: &Counter) -> Stoppers {
    let mut wanted: HashSet<(usize, &str, &str)> = HashSet::new();
    for copy in holders.iter().flat_map(HolderGroup::copies) {
        if let Some(Stop::By(id)) = &copy.row.stop {
            wanted.insert((copy.lane, &copy.module.id, id));
        }
    }
    let mut found = Stoppers::new();
    if wanted.is_empty() {
        return found;
    }
    for (at, holder) in holders.iter().enumerate() {
        for (index, group) in holder.groups.iter().enumerate() {
            work.count(|work| work.linked += 1);
            for copy in &group.copies {
                let is_refusal = copy.row.text.effect == Effect::Refused;
                if is_refusal && wanted.contains(&(copy.lane, &copy.module.id, &copy.row.id)) {
                    let key = (copy.lane, copy.module.id.clone(), copy.row.id.clone());
                    found.insert(key, (at, index));
                }
            }
        }
    }
    found
}

#[derive(Debug)]
pub(crate) struct HolderGroup {
    pub row: HolderRow,
    /// The name for a search.
    pub search: String,
    pub groups: Vec<Group>,
}

impl HolderGroup {
    fn copies(&self) -> impl Iterator<Item = &Copy> {
        self.groups.iter().flat_map(|group| &group.copies)
    }
}

/// In the order of the page.
pub(crate) fn arrange(sides: &[Side<'_>], fonsos: &[Fonso], work: &Counter) -> Vec<HolderGroup> {
    let mut holders: BTreeMap<Place, HolderGroup> = BTreeMap::new();
    let names: HashMap<&str, &Fonso> = (fonsos.iter())
        .map(|fonso| (fonso.id.as_str(), fonso))
        .collect();
    let groups = joined(sides, work);
    // Of two computers that call something differently, the one that comes first in the alphabet counts, so that the name
    // doesn't depend on who has answered.
    let mut labels: HashMap<&Holder, Arc<str>> = HashMap::new();
    // An installed module says itself how it's called. When it doesn't always say the same, nobody knows which one is right.
    let mut claimed: HashMap<&Holder, Option<Arc<str>>> = HashMap::new();
    let of_group = |holder: &Holder| match holder {
        Holder::Worker(fonso) => Holder::Fonso(fonso.clone()),
        other => other.clone(),
    };
    for group in &groups {
        for copy in &group.copies {
            let text = &copy.row.text;
            let label = match &text.holder {
                Holder::Project(_) => text.held_by.as_ref().map(|name| &name.0),
                Holder::Installed(_) => {
                    if let Some(name) = &copy.row.label {
                        (claimed.entry(&text.holder))
                            .and_modify(|known| *known = known.take().filter(|one| one == name))
                            .or_insert_with(|| Some(name.clone()));
                    }
                    continue;
                }
                _ => copy.row.label.as_ref(),
            };
            if let Some(label) = label {
                (labels.entry(&text.holder))
                    .and_modify(|known| {
                        if label < known {
                            *known = label.clone();
                        }
                    })
                    .or_insert_with(|| label.clone());
            }
        }
    }
    let mut places: HashMap<Holder, Place> = HashMap::new();
    let mut sorted = Vec::with_capacity(groups.len());
    for group in &groups {
        let holder = of_group(&group.first().text.holder);
        let place = (places.entry(holder)).or_insert_with_key(|holder| {
            let name = match holder {
                Holder::Fonso(id) | Holder::FonsoAndWorkers(id) => {
                    let label = || {
                        let alone = labels.get(&Holder::Fonso(id.clone()));
                        alone.or_else(|| labels.get(&Holder::FonsoAndWorkers(id.clone())))
                    };
                    (names.get(&**id))
                        .map(|fonso| fonso.name.clone())
                        .or_else(|| label().cloned())
                }
                Holder::Project(_) => labels.get(holder).cloned(),
                Holder::Installed(_) => claimed.get(holder).cloned().flatten(),
                _ => None,
            };
            let place = Place::of(holder, name.as_deref());
            let mut search = name.as_deref().map(folded).unwrap_or_default();
            if let Holder::Installed(id) = holder {
                search = format!("{search}\n{}", folded(id));
            }
            holders.entry(place.clone()).or_insert_with(|| HolderGroup {
                search,
                row: HolderRow {
                    key: place.key.clone(),
                    name,
                    needs_id: false,
                    count: 0,
                },
                groups: Vec::new(),
            });
            place
        });
        sorted.push(place.clone());
    }
    drop((labels, claimed));
    for (group, place) in groups.into_iter().zip(sorted) {
        let holder = holders.get_mut(&place).expect("made above");
        holder.row.count += u32::from(!group.is_kept());
        holder.groups.push(group);
    }
    let mut all: Vec<HolderGroup> = holders.into_values().collect();
    for holder in &mut all {
        mark_twins(&mut holder.groups);
        holder
            .groups
            .sort_by(|one, other| in_order(one, other, work));
    }
    mark_unclear_names(&mut all, fonsos);
    all
}

/// Says which holders can't be told by their name.
fn mark_unclear_names(all: &mut [HolderGroup], fonsos: &[Fonso]) {
    let project = |row: &HolderRow| match (&row.key, &row.name) {
        (HolderKey::Project(_), Some(name)) => Some(folded(name)),
        _ => None,
    };
    let mut projects: HashMap<String, u32> = HashMap::new();
    for name in all.iter().filter_map(|holder| project(&holder.row)) {
        *projects.entry(name).or_default() += 1;
    }
    let own = place_of(fonsos);
    for HolderGroup { row, .. } in all {
        let is_there_twice = project(row).is_some_and(|name| projects[&name] > 1);
        row.needs_id = is_there_twice || name_is_unclear(&row.key, row.name.as_deref(), &own);
    }
}

/// Whether the id has to stand beside the name of this holder, whoever else is on the page. For a Fonso it's the same
/// rule as in the texts that a person signs: [`Known::fonso`] has it.
pub(crate) fn name_is_unclear(key: &HolderKey, name: Option<&str>, own: &Known) -> bool {
    match key {
        HolderKey::Fonso(id) | HolderKey::FonsoAndWorkers(id) => {
            own.fonso(id.as_str(), name).needs_id
        }
        HolderKey::Project(_) => name.is_none(),
        HolderKey::Installed(_) => true,
        _ => false,
    }
}

/// The Fonsos that this phone knows by itself, for [`name_is_unclear`].
pub(crate) fn place_of(fonsos: &[Fonso]) -> Known {
    Known {
        own_fonsos: own_fonsos(fonsos),
        ..Known::default()
    }
}

pub(crate) fn own_fonsos(fonsos: &[Fonso]) -> Vec<OwnFonso> {
    let own = fonsos.iter().map(|fonso| OwnFonso {
        agent_id: fonso.id.as_str().to_owned(),
        name: fonso.name.to_string(),
    });
    own.collect()
}

/// The broad ones first, then by name.
fn in_order(one: &Group, other: &Group, work: &Counter) -> Ordering {
    work.count(|work| work.compared += 1);
    let (left, right) = (one.first(), other.first());
    (right.text.broad.cmp(&left.text.broad))
        .then_with(|| left.order.cmp(&right.order))
        .then_with(|| one.copies[0].module.id.cmp(&other.copies[0].module.id))
        .then_with(|| one.key.cmp(&other.key))
}

/// Where a holder stands on the page.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Place {
    group: u8,
    /// Those without a name come after the others.
    has_no_name: bool,
    name: String,
    /// What it is, without which two of the same name would be one.
    id: Arc<str>,
    with_workers: bool,
    key: HolderKey,
}

impl Place {
    fn of(holder: &Holder, name: Option<&str>) -> Self {
        let nothing: Arc<str> = "".into();
        // It stands where the eye looks for what is shown, and without a name that's the id.
        let name = match holder {
            Holder::Installed(id) => name.or(Some(id)),
            _ => name,
        };
        let (group, id, key) = match holder {
            Holder::Fonso(id) | Holder::Worker(id) => {
                (0, id.clone(), HolderKey::Fonso(FonsoId::from(&**id)))
            }
            Holder::FonsoAndWorkers(id) => {
                let key = HolderKey::FonsoAndWorkers(FonsoId::from(&**id));
                (0, id.clone(), key)
            }
            Holder::AnyFonso => (1, nothing, HolderKey::AnyFonso),
            Holder::Project(root) => (2, root.clone(), HolderKey::Project(root.clone())),
            Holder::Module => (3, nothing, HolderKey::Modules),
            Holder::Installed(id) => (4, id.clone(), HolderKey::Installed(id.clone())),
            Holder::Program => (5, nothing, HolderKey::Programs),
            Holder::Flow => (6, nothing, HolderKey::Flows),
            Holder::Operator => (7, nothing, HolderKey::Yours),
            Holder::Other => (8, nothing, HolderKey::Others),
        };
        Self {
            group,
            has_no_name: name.is_none(),
            name: name.map(folded).unwrap_or_default(),
            id,
            with_workers: matches!(holder, Holder::FonsoAndWorkers(_)),
            key,
        }
    }
}

/// Joins what is one permission: the same row of the same grant, and only while everything that a person reads of it is the
/// same on both computers. While a permission is being replaced, two computers can show different texts for a moment. Then
/// they're two rows.
fn joined(sides: &[Side<'_>], work: &Counter) -> Vec<Group> {
    let count = |side: &Side<'_>| {
        let modules = side.modules.iter();
        let rows = modules.map(|(module, ..)| module.rows.len() + module.carried.len());
        rows.sum::<usize>()
    };
    let mut groups: Vec<Group> = Vec::with_capacity(sides.iter().map(count).sum());
    let mut shared: HashMap<&Grant, Vec<usize>> = HashMap::new();
    for (lane, side) in sides.iter().enumerate() {
        for (held, module, module_search) in &side.modules {
            let old = held.carried.iter().map(|old| (&old.row, Some(old.seen_at)));
            for (row, carried) in held.rows.iter().map(|row| (row, None)).chain(old) {
                let copy = Copy {
                    lane,
                    module: module.clone(),
                    module_search: module_search.clone(),
                    row: row.clone(),
                    identity: (carried.is_none() && row.kept.is_none())
                        .then(|| held.identities.get(&row.id).cloned())
                        .flatten(),
                    carried,
                };
                let Some(grant) = row.grant() else {
                    let key = format!("one\n{}\n{}\n{}", side.name.key, module.id, row.id);
                    groups.push(Group::new(key, copy));
                    continue;
                };
                let same = shared.entry(grant).or_default();
                let found = same.iter().find(|index| {
                    work.count(|work| work.compared += 1);
                    let group = &groups[**index];
                    let is_new = group.copies.iter().all(|copy| copy.lane != lane);
                    is_new
                        && group.copies[0].module.id == module.id
                        && group.first().text == row.text
                });
                if let Some(index) = found {
                    groups[*index].copies.push(copy);
                    continue;
                }
                let kind = if grant.refuses { "no" } else { "all" };
                let mut key = format!("{kind}\n{}\n{}", grant.id, grant.row_key);
                if !same.is_empty() {
                    // The first one keeps the key, so that a row doesn't change its own because another one has come.
                    key = format!("{key}\n{}\n{}\n{}", side.name.key, module.id, row.id);
                }
                same.push(groups.len());
                groups.push(Group::new(key, copy));
            }
        }
    }
    groups
}

impl Group {
    fn new(key: String, copy: Copy) -> Self {
        Self {
            key: RowKey(key.into()),
            copies: vec![copy],
            reads_like_another: false,
        }
    }
}

/// Two rules for the same account and the same recipients on two connections can't be told apart by what they say.
fn mark_twins(groups: &mut [Group]) {
    let read = |group: &Group| match &group.first().text.kind {
        Kind::Mail(Some(mail)) => Some((
            mail.account.clone(),
            mail.from.clone(),
            mail.to.clone(),
            group.first().text.effect as u8,
            group.copies[0].lane,
        )),
        _ => None,
    };
    let mut seen: HashMap<_, u32> = HashMap::new();
    for group in groups.iter() {
        if let Some(rule) = read(group) {
            *seen.entry(rule).or_default() += 1;
        }
    }
    if seen.is_empty() {
        return;
    }
    for group in groups {
        group.reads_like_another = read(group).is_some_and(|rule| seen[&rule] > 1);
    }
}

/// The names of the paired computers, in their order. Two with the same name get the first characters of their keys, as many
/// as are needed to tell them apart.
pub fn names<'a>(
    paired: impl Iterator<Item = (&'a ComputerKey, &'a Arc<str>)> + Clone,
) -> Vec<Arc<ComputerName>> {
    let name = |(key, name): (&ComputerKey, &Arc<str>)| {
        let others: Vec<&str> = (paired.clone())
            .filter(|(other, theirs)| *other != key && *theirs == name)
            .map(|(other, _)| other.as_str())
            .collect();
        Arc::new(ComputerName {
            key: key.clone(),
            name: name.clone(),
            mark: (!others.is_empty()).then(|| mark(key.as_str(), &others)),
        })
    };
    paired.clone().map(name).collect()
}

/// How many characters of a key a mark has, unless more are needed.
const MARK: usize = 4;

fn mark(key: &str, others: &[&str]) -> Arc<str> {
    let start = |key: &str, length: usize| key.chars().take(length).collect::<String>();
    let mut length = MARK;
    while length < key.len() && (others.iter()).any(|one| start(one, length) == start(key, length))
    {
        length += 1;
    }
    start(key, length).into()
}
