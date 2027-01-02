//! The list: both sides joined, row by row, and what of it the person wants to see.

use std::{
    collections::{BTreeSet, HashMap, HashSet},
    sync::Arc,
};

use phone_merge::FonsoId;

use crate::{
    computers::{Changed, Computers, Lane, Standing},
    installed::{HeldVersion, Source},
    limits,
    names::{Kind, OWN_SCOPE, PackageId},
    offers::update_at,
    package::Called,
    page::{List, Note, Publisher, Row, Title, Used, WhichComputer},
    public::Listing,
    walk::{Listed, Public},
    words::folded,
    work::Counter,
};

/// Which packages the person wants to see.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Filter {
    /// All, also those of a kind that this version of the app doesn't know.
    #[default]
    All,
    /// Plugins.
    Plugins,
    /// Skills.
    Skills,
    /// Flows.
    Flows,
    /// Personas.
    Personas,
    /// Memory packs.
    MemoryPacks,
    /// Abilities.
    Abilities,
}

impl Filter {
    fn takes(self, kind: Kind) -> bool {
        match self {
            Self::All => true,
            Self::Plugins => kind == Kind::Plugin,
            Self::Skills => kind == Kind::Skill,
            Self::Flows => kind == Kind::Flow,
            Self::Personas => kind == Kind::Persona,
            Self::MemoryPacks => kind == Kind::MemoryPack,
            Self::Abilities => kind == Kind::Ability,
        }
    }
}

/// What the person sees of the list. It's kept while they look at a package, so that they come back to the same place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    /// The filter.
    pub filter: Filter,
    /// The search. A package is found if each word stands somewhere in its title, its name, its publisher or its summary.
    /// Capitals and accents don't matter.
    pub search: String,
    /// The package at the top of the screen. `None` at the beginning of the list, and after a new search or filter.
    pub top: Option<PackageId>,
}

/// A row with what a search looks through.
#[derive(Debug)]
struct Made {
    row: Arc<Row>,
    search: Box<str>,
    /// What of the public list it was made of.
    listing: Option<Arc<Listing>>,
    sole_fonso: Option<FonsoId>,
}

/// All rows. They're made anew only where something has changed.
#[derive(Debug, Default)]
pub(crate) struct Rows {
    order: Vec<PackageId>,
    made: HashMap<PackageId, Made>,
    pub view: View,
}

impl Rows {
    pub fn looks(&mut self, mut view: View) {
        if view.search.chars().nth(limits::SEARCH).is_some() {
            view.search = view.search.chars().take(limits::SEARCH).collect();
        }
        self.view = view;
    }

    pub fn row(&self, id: &PackageId) -> Option<&Arc<Row>> {
        Some(&self.made.get(id)?.row)
    }

    /// What the rows call the package of this name. `None` if there's none, or if two kinds have the name and different titles:
    /// then nobody can say which of them is meant.
    pub fn title_of(&self, name: &str) -> Option<&Title> {
        let rows = self.made.values().map(|made| &made.row);
        let mut titles = (rows.filter(|row| *row.id.name == *name)).map(|row| &row.title);
        let first = titles.next()?;
        titles.all(|title| title == first).then_some(first)
    }

    pub fn name_fonsos(&mut self, names: &Called) {
        // A fleet rename changes only the rows that actually name that Fonso.
        for made in self.made.values_mut() {
            if let Some(id) = &made.sole_fonso {
                let name = names.fonsos.get(id);
                if made.row.sole_fonso_name.as_ref() != name {
                    Arc::make_mut(&mut made.row).sole_fonso_name = name.cloned();
                }
            }
        }
    }

    /// Takes in what has changed. `is_other_list` says that the public list has other rows, or an other order.
    pub fn take(
        &mut self,
        changed: &Changed,
        is_other_list: bool,
        public: &Public,
        computers: &Computers,
        names: &Called,
        work: &Counter,
    ) {
        if *changed == Changed::Nothing && !is_other_list {
            return;
        }
        // Where the person is, in case that package goes.
        let shown: Option<Vec<PackageId>> =
            (self.view.top.is_some()).then(|| self.shown(work).map(|row| row.id.clone()).collect());
        let listings: HashMap<&PackageId, &Arc<Listing>> = (public.rows.iter())
            .map(|Listed { listing, .. }| (&listing.id, listing))
            .collect();
        let mut order: Vec<PackageId> = (public.rows.iter())
            .map(|row| row.listing.id.clone())
            .collect();
        let installed = (computers.lanes.iter()).filter_map(|lane| lane.installed());
        let others: BTreeSet<&PackageId> = installed
            .flat_map(|installed| installed.packages.keys())
            .filter(|id| !listings.contains_key(id))
            .collect();
        let mut others: Vec<&PackageId> = others.into_iter().collect();
        // By their names and not by the computers, so that nothing moves when one answers earlier than another.
        others.sort_by(|one, other| (&one.name, &one.kind).cmp(&(&other.name, &other.kind)));
        order.extend(others.into_iter().cloned());

        let these: Option<HashSet<&PackageId>> = match changed {
            Changed::All => None,
            Changed::These(these) => Some(these.iter().collect()),
            Changed::Nothing => Some(HashSet::new()),
        };
        let mut before = std::mem::take(&mut self.made);
        for id in &order {
            let listing = listings.get(id).copied();
            let is_untouched = these.as_ref().is_some_and(|these| !these.contains(id));
            let made = match before.remove(id) {
                Some(kept) if is_untouched && kept.listing.as_ref() == listing => kept,
                kept => make(id, listing, computers, names, kept, work),
            };
            self.made.insert(id.clone(), made);
        }
        self.order = order;
        if let Some(shown) = shown {
            self.finds_the_place(&shown, work);
        }
    }

    /// The package at the top has gone: the next one that is still there takes its place, or the last one before it.
    fn finds_the_place(&mut self, before: &[PackageId], work: &Counter) {
        let now: HashSet<PackageId> = self.shown(work).map(|row| row.id.clone()).collect();
        let Some(top) = self.view.top.take() else {
            return;
        };
        let at = before.iter().position(|id| *id == top);
        let near = at.map(|at| (before[at..].iter()).chain(before[..at].iter().rev()));
        self.view.top = if now.contains(&top) {
            Some(top)
        } else {
            near.and_then(|mut near| near.find(|id| now.contains(*id)))
                .cloned()
        };
    }

    /// The rows that the person wants to see.
    fn shown<'a>(&'a self, work: &'a Counter) -> impl Iterator<Item = &'a Arc<Row>> {
        let text = folded(&self.view.search);
        let words: Vec<String> = (text.split_whitespace().take(limits::WORDS))
            .map(str::to_owned)
            .collect();
        let filter = self.view.filter;
        (self.order.iter())
            .filter_map(|id| self.made.get(id))
            .filter(move |made| {
                filter.takes(made.row.kind) && {
                    if !words.is_empty() {
                        work.count(|work| work.searched += 1);
                    }
                    words.iter().all(|word| made.search.contains(&**word))
                }
            })
            .map(|made| &made.row)
    }

    /// The list as the person wants to see it. The caller adds the switch.
    pub fn list(&self, public: &Public, computers: &Computers, work: &Counter) -> List {
        let rows: Vec<Arc<Row>> = self.shown(work).cloned().collect();
        let top = self.view.top.as_ref();
        let is_whole = |lane: &Lane| {
            lane.is_current()
                && lane
                    .installed()
                    .is_some_and(|installed| installed.is_whole())
        };
        let complete = (rows.is_empty() || self.view.filter == Filter::Plugins)
            && public.is_whole_and_new()
            && computers.lanes.iter().all(is_whole);
        List {
            top: top.and_then(|top| rows.iter().position(|row| row.id == *top)),
            is_surely_empty: rows.is_empty() && complete,
            can_count_plugins: complete
                && !public.is_reading()
                && self.view.filter == Filter::Plugins
                && self.view.search.trim().is_empty(),
            rows,
            public: shown_public(public),
            notes: notes(computers),
            switch: None,
        }
    }
}

pub(crate) fn shown_public(public: &Public) -> crate::page::Public {
    crate::page::Public {
        is_reading: public.is_reading(),
        trouble: public.trouble,
        read_at: public.read_at,
        is_partial: public.is_cut || public.unreadable > 0,
    }
}

fn notes(computers: &Computers) -> Vec<Note> {
    let mut notes = Vec::new();
    for lane in &computers.lanes {
        let computer = lane.name.clone();
        let since = lane.known.as_ref().map(|known| known.read_at);
        match lane.standing {
            Standing::Current => {}
            Standing::Checking => notes.push(Note::Checking { computer, since }),
            Standing::Silent => notes.push(Note::Silent { computer, since }),
            Standing::Refused => notes.push(Note::Refused { computer, since }),
        }
        let count = lane
            .installed()
            .map_or(0, |installed| installed.unreadable());
        if count > 0 {
            let computer = lane.name.clone();
            notes.push(Note::Unreadable { computer, count });
        }
    }
    notes
}

/// The versions of a package on all computers, in the order of pairing.
pub(crate) fn versions<'a>(
    id: &'a PackageId,
    computers: &'a Computers,
) -> impl Iterator<Item = &'a Arc<HeldVersion>> + Clone {
    (computers.lanes.iter())
        .filter_map(|lane| lane.installed()?.packages.get(id))
        .flat_map(|held| &held.versions)
}

fn make(
    id: &PackageId,
    from: Option<&Arc<Listing>>,
    computers: &Computers,
    names: &Called,
    before: Option<Made>,
    work: &Counter,
) -> Made {
    work.count(|work| work.made += 1);
    let listing = from.map(|listing| &**listing);
    let (used, sole_fonso) = used(id, computers);
    let plugin = listing
        .and_then(|listing| listing.plugin.as_ref())
        .filter(|_| id.kind() == Kind::Plugin && used == Used::NotInstalled);
    let row = Row {
        id: id.clone(),
        kind: id.kind(),
        category: listing
            .filter(|_| id.kind() == Kind::Plugin)
            .and_then(|row| row.category.clone()),
        tools_from_server: plugin.is_some_and(|plugin| plugin.tools_from_server),
        picture: listing.and_then(|listing| listing.picture.clone()),
        title: title(id, listing, computers),
        publisher: publisher(id, listing, computers),
        summary: listing.and_then(|listing| listing.summary.clone()),
        role: listing
            .and_then(|listing| listing.memory.as_ref())
            .and_then(|memory| memory.role.clone()),
        used,
        sole_fonso_name: sole_fonso
            .as_ref()
            .and_then(|id| names.fonsos.get(id))
            .cloned(),
        reads: plugin.and_then(|plugin| plugin.reads),
        changes: plugin.and_then(|plugin| plugin.writes),
        update: (computers.lanes.iter()).any(|lane| update_at(lane, id).is_some()),
    };
    let search = search(&row, id, computers);
    // A screen can see that it's the same one.
    let row = match before {
        Some(before) if *before.row == row => before.row,
        _ => Arc::new(row),
    };
    Made {
        row,
        search,
        listing: from.cloned(),
        sole_fonso,
    }
}

/// Everything that a search looks through, also the titles that installed versions have: the person may remember an older one.
fn search(row: &Row, id: &PackageId, computers: &Computers) -> Box<str> {
    let mut all = folded(&id.name);
    let mut add = |more: &str| {
        all.push('\n');
        all.push_str(&folded(more));
    };
    add(&row.title.text);
    if let Some(publisher) = &row.publisher {
        add(&publisher.name);
    }
    (row.summary.iter()).for_each(|summary| add(summary));
    let titles: BTreeSet<&Arc<str>> = versions(id, computers)
        .filter_map(|version| version.title.as_ref())
        .collect();
    titles.into_iter().for_each(|title| add(title));
    all.into()
}

/// The registry's title, or the one on which all installed versions agree.
fn title(id: &PackageId, listing: Option<&Listing>, computers: &Computers) -> Title {
    if let Some(listing) = listing {
        return Title::of(id, listing.title.as_ref());
    }
    let mut titles = versions(id, computers).map(|version| version.title.as_ref());
    let first = titles.next().flatten();
    Title::of(id, first.filter(|_| titles.all(|title| title == first)))
}

/// Who has published one installed version.
pub(crate) fn publisher_of(id: &PackageId, version: &HeldVersion) -> Option<Publisher> {
    if let Source::GitHub { repository, .. } = &version.source {
        return Some(Publisher {
            name: repository.clone(),
            is_repository: true,
            is_certified: false,
        });
    }
    let name = id.scope().map(Into::into);
    Some(Publisher {
        name: name.or_else(|| version.publisher.clone())?,
        is_repository: false,
        is_certified: version.certified,
    })
}

fn publisher(
    id: &PackageId,
    listing: Option<&Listing>,
    computers: &Computers,
) -> Option<Publisher> {
    if let Some(listing) = listing {
        return Some(Publisher {
            name: id.scope()?.into(),
            is_repository: false,
            is_certified: listing.certified == Some(true),
        });
    }
    let mut publishers = versions(id, computers).map(|version| publisher_of(id, version));
    let first = publishers.next().flatten()?;
    publishers.try_fold(first, |first, next| {
        let next = next?;
        let is_same = (&next.name, next.is_repository) == (&first.name, first.is_repository);
        is_same.then_some(Publisher {
            // The mark is for the whole row, so each version has to have it.
            is_certified: first.is_certified && next.is_certified,
            ..first
        })
    })
}

/// The scope that the person has to be told about: somebody other than CortexKit has published this.
pub(crate) fn outside(
    id: &PackageId,
    listing: Option<&Listing>,
    computers: &Computers,
) -> Option<Arc<str>> {
    let scope = id.scope()?;
    let is_outside = match listing {
        Some(listing) => listing.certified == Some(false),
        None => scope != OWN_SCOPE && !versions(id, computers).any(|version| version.certified),
    };
    is_outside.then(|| scope.into())
}

/// Each of the ids once, in their order. `None` in one of the lists means that they may not be all.
pub(crate) fn united<'a>(
    lists: impl Iterator<Item = Option<&'a Arc<[Arc<str>]>>>,
) -> (Vec<&'a Arc<str>>, bool) {
    let (mut ids, mut is_all) = (Vec::new(), true);
    let mut seen = HashSet::new();
    for list in lists {
        is_all &= list.is_some();
        ids.extend(
            list.into_iter()
                .flat_map(|list| list.iter())
                .filter(|id| seen.insert(*id)),
        );
    }
    (ids, is_all)
}

fn used(id: &PackageId, computers: &Computers) -> (Used, Option<FonsoId>) {
    let mut versions = versions(id, computers);
    let uses = versions.clone().map(|version| &version.uses);
    let (fonsos, all_fonsos) = united(uses.clone().map(|uses| uses.fonsos.as_ref()));
    let (projects, all_projects) = united(uses.clone().map(|uses| uses.projects.as_ref()));
    let (machines, all_machines) = united(uses.map(|uses| uses.machines.as_ref()));
    let is_all = all_fonsos
        && all_projects
        && all_machines
        && computers.lanes.iter().all(|lane| lane.is_sure_about(id));
    let count = |ids: &[&Arc<str>]| u32::try_from(ids.len()).unwrap_or(u32::MAX);
    if !fonsos.is_empty() || !projects.is_empty() || !machines.is_empty() {
        let sole_fonso = match (is_all, fonsos.as_slice()) {
            (true, [only]) => Some(FonsoId::from(only.as_ref())),
            _ => None,
        };
        let used = Used::By {
            fonsos: count(&fonsos),
            projects: count(&projects),
            computers: (machines.into_iter())
                .map(|machine| WhichComputer::of(machine, computers))
                .collect(),
            is_all,
        };
        return (used, sole_fonso);
    }
    let used = match versions.next() {
        _ if !is_all => Used::NotKnown,
        Some(_) => Used::ByNobody,
        None => Used::NotInstalled,
    };
    (used, None)
}
