//! From what was read to what the screen shows. Nothing is read again here.

use std::{collections::BTreeMap, sync::Arc};

use crate::{
    answers::{Chosen, DefaultSaid, InstalledPack, KnownKind},
    project::Project,
    rows::{
        Choice, DefaultPack, Fact, Kind, Mark, Meaning, Pack, PackId, PackNow, Page, Subject, Wish,
    },
};

/// The publisher whose name needn't stand beside a title.
const OWN: &str = "@cortexkit";

impl Project {
    /// The page as it is now.
    pub fn page(&self) -> Page {
        let kinds = self.kind_choices();
        let packs = self.pack_choices();
        Page {
            computer: self.computer.clone(),
            name: self.listed.last().and_then(|listed| listed.name.clone()),
            is_gone: self.is_gone(),
            folders: self.listed.fact(|listed| listed.folders.clone()),
            members: match &self.members {
                None => Fact::Reading,
                Some(Ok(members)) => Fact::Is {
                    value: members.clone(),
                },
                Some(Err(())) => Fact::CantRead { last: None },
            },
            kind: self.kind.fact(|kind| self.shown_kind(kind.as_ref())),
            pack: self.pack.fact(|chosen| self.pack_now(chosen.as_ref())),
            back: (self.former()).and_then(|wish| back(wish, kinds.as_deref(), packs.as_deref())),
            kinds,
            packs,
            may_choose: !self.is_busy(),
            only_at_the_computer: self.offers.is_some_and(|offers| offers.allow_nothing()),
            step: self.step(),
        }
    }

    fn pack_now(&self, chosen: Option<&Chosen>) -> PackNow {
        match chosen {
            Some(chosen) => PackNow::Chosen {
                pack: self.shown(&chosen.id),
                status: chosen.status,
            },
            None => PackNow::Default(match self.default.last() {
                Some(DefaultSaid::NotKnown) => Fact::CantRead { last: None },
                // Without the operation nobody ever asks.
                None if self.offers.is_some_and(|offers| !offers.preview) => {
                    Fact::CantRead { last: None }
                }
                _ => self.default.fact(|said| match said {
                    DefaultSaid::Pack(pack, from) => DefaultPack::Pack {
                        pack: self.shown(pack),
                        from: *from,
                    },
                    DefaultSaid::Nothing | DefaultSaid::NotKnown => DefaultPack::Nothing,
                }),
            }),
        }
    }

    pub(crate) fn keeps_its_pack(&self) -> Meaning {
        match self.pack.sure() {
            Some(Some(chosen)) => Meaning::PackStays {
                pack: self.shown(&chosen.id),
                status: chosen.status,
            },
            _ => Meaning::NotKnown,
        }
    }

    /// A pack with its title and its mark, which only the same version among the installed packages has.
    pub(crate) fn shown(&self, id: &PackId) -> Pack {
        let installed = self.installed.last();
        let mut installed = installed.iter().flat_map(|installed| &installed.packs);
        let its = installed.find(|pack| pack.id == *id);
        let publisher = id.name.split_once('/').map(|(publisher, _)| publisher);
        Pack {
            id: id.clone(),
            title: its.and_then(|its| its.title.clone()),
            publisher: publisher.filter(|its| *its != OWN).map(Into::into),
            mark: match its {
                Some(its) if its.is_certified => Mark::Certified,
                Some(_) => Mark::NotCertified,
                None => Mark::NotKnown,
            },
        }
    }

    fn known_kinds(&self) -> &[KnownKind] {
        self.kinds.last().map(Vec::as_slice).unwrap_or_default()
    }

    fn shown_kind(&self, id: Option<&Arc<str>>) -> Option<Kind> {
        let id = id?;
        let its = || self.known_kinds().iter().filter(|kind| kind.id == *id);
        Some(Kind {
            id: id.clone(),
            title: its().find_map(|kind| kind.title.clone()),
            summary: its().find_map(|kind| kind.summary.clone()),
        })
    }

    /// The kinds in the order of the computer, each once, and "no kind" at the end. A change is compared with the kind and the
    /// pack of the project, so nothing is offered while one of them isn't known.
    fn kind_choices(&self) -> Option<Vec<Choice>> {
        let base = self.base()?;
        let kinds = self.kinds.sure()?;
        if !self.offers?.set_kind || kinds.is_empty() {
            return None;
        }
        let mut choices: Vec<Choice> = Vec::with_capacity(kinds.len() + 1);
        for (at, kind) in kinds.iter().enumerate() {
            if kinds[..at].iter().all(|other| other.id != kind.id) {
                choices.push(Choice {
                    subject: Subject::Kind(self.shown_kind(Some(&kind.id))),
                    is_current: base.kind.as_ref() == Some(&kind.id),
                });
            }
        }
        choices.push(Choice {
            subject: Subject::Kind(None),
            is_current: base.kind.is_none(),
        });
        Some(choices)
    }

    /// The pack of the project or the default first, and then the packs that are made for its kind, by their names.
    fn pack_choices(&self) -> Option<Vec<Choice>> {
        let offers = self.offers.filter(|offers| offers.preview)?;
        let base = self.base()?;
        let line = |subject, is_current| Choice {
            subject,
            is_current,
        };
        let mut choices = Vec::new();
        match &base.pack {
            None => choices.push(line(Subject::DefaultPack, true)),
            Some(pack) => {
                choices.push(line(Subject::Pack(self.shown(pack)), true));
                if offers.clear_pack {
                    choices.push(line(Subject::DefaultPack, false));
                }
            }
        }
        if offers.set_pack
            && let Some(kind) = &base.kind
        {
            let its = base.pack.as_ref().map(|pack| &pack.name);
            let packs = self.packs_for(kind);
            let others = packs.into_iter().filter(|pack| Some(&pack.name) != its);
            choices.extend(others.map(|pack| line(Subject::Pack(self.shown(pack)), false)));
        }
        choices.iter().any(|one| !one.is_current).then_some(choices)
    }

    /// The installed packs that are made for this kind, or are its default. A list with holes in it may hide that a pack has two
    /// versions, so then there's none.
    fn packs_for(&self, kind: &Arc<str>) -> Vec<&PackId> {
        let Some(installed) = self.installed.sure().filter(|installed| installed.is_whole) else {
            return Vec::new();
        };
        let kinds = self.kinds.sure().map(Vec::as_slice).unwrap_or_default();
        let mut same = kinds.iter().filter(|known| known.id == *kind);
        let default = match (same.next(), same.next()) {
            (Some(only), None) => only.pack.as_ref(),
            _ => None,
        };
        let mut by_name: BTreeMap<&str, Vec<&InstalledPack>> = BTreeMap::new();
        for pack in &installed.packs {
            by_name.entry(&pack.id.name).or_default().push(pack);
        }
        let fits = |pack: &InstalledPack| {
            let serves = pack.serves.as_ref();
            let is_for_it =
                |serves: &Vec<Arc<str>>| serves.contains(kind) || default == Some(&pack.id.name);
            pack.is_for_projects && serves.is_some_and(is_for_it)
        };
        (by_name.into_values().filter_map(the_pinned))
            .filter(|pack| fits(pack))
            .map(|pack| &pack.id)
            .collect()
    }

    /// What a wish is about, if it can be chosen now.
    pub(crate) fn offered(&self, wish: &Wish) -> Option<Subject> {
        let choices = match wish {
            Wish::Kind(_) => self.kind_choices(),
            Wish::Pack(_) | Wish::DefaultPack => self.pack_choices(),
        };
        let is_it = |one: &Choice| !one.is_current && one.subject.wish() == *wish;
        let found = choices?.into_iter().find(is_it)?;
        Some(found.subject)
    }
}

/// The line of the lists that leads back. A pack is found by its name, because the computer may have updated it meanwhile.
fn back(wish: &Wish, kinds: Option<&[Choice]>, packs: Option<&[Choice]>) -> Option<Subject> {
    let is_it = |one: &&Choice| match (&one.subject, wish) {
        (Subject::Pack(pack), Wish::Pack(former)) => pack.id.name == former.name,
        (subject, wish) => subject.wish() == *wish,
    };
    let choices = match wish {
        Wish::Kind(_) => kinds,
        Wish::Pack(_) | Wish::DefaultPack => packs,
    };
    let found = choices?.iter().filter(|one| !one.is_current).find(is_it)?;
    Some(found.subject.clone())
}

/// The version that the computers are to use, if there's exactly one and each version says whether it's that.
fn the_pinned(versions: Vec<&InstalledPack>) -> Option<&InstalledPack> {
    if versions.iter().any(|pack| pack.is_pinned.is_none()) {
        return None;
    }
    let mut pinned = (versions.into_iter()).filter(|pack| pack.is_pinned == Some(true));
    match (pinned.next(), pinned.next()) {
        (Some(only), None) => Some(only),
        _ => None,
    }
}
