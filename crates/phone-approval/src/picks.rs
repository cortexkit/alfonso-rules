//! The things to choose before a card can be allowed, for example which calendars.

use std::collections::{BTreeMap, BTreeSet};

use crate::hidden::is_blank;
use crate::page::{CardText, Line};
use crate::raw::{Object, whole};

/// One list of things to choose from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    /// Names the section in taps and in the answer.
    pub key: String,
    /// Its heading.
    pub label: CardText,
    /// What one thing in it is called, for "Choose at least one calendar first". Always a few small Latin letters.
    pub item_noun: Option<String>,
    /// At least so many have to be chosen.
    pub min: u64,
    /// At most so many can be chosen.
    pub max: u64,
    /// The things.
    pub options: Vec<Thing>,
    /// What is chosen here can be allowed for good and on several computers. Then the page says it in
    /// [`Page::ticks_allow`](crate::Page::ticks_allow).
    pub signs_grants: bool,
    /// What the card itself says is chosen at the beginning.
    pub(crate) preselected: Vec<String>,
}

/// One thing that can be chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thing {
    /// Names it in taps and in the answer.
    pub id: String,
    /// What the person sees.
    pub label: CardText,
}

impl Section {
    /// Any section, for the tests of those who only carry it. Nothing checks here whether it makes sense.
    #[doc(hidden)]
    pub fn for_tests(
        key: String,
        label: CardText,
        item_noun: Option<String>,
        (min, max): (u64, u64),
        options: Vec<Thing>,
        signs_grants: bool,
    ) -> Self {
        Self {
            key,
            label,
            item_noun,
            min,
            max,
            options,
            signs_grants,
            preselected: Vec::new(),
        }
    }

    fn read(section: &mut Object<'_>) -> Option<Self> {
        let key: String = section.need("key")?;
        let label: String = section.need("label")?;
        let min: u64 = section.need("min")?;
        let max: u64 = section.need("max")?;
        let options = section.list("options", |thing| {
            whole(thing, |thing| {
                let id = thing.need("id")?;
                let label: String = thing.need("label")?;
                (!is_blank(&label)).then_some(Thing {
                    id,
                    label: CardText(label),
                })
            })
        })?;
        let signs_grants = section.take("signsGrants").unwrap_or(false);
        let preselected: Vec<String> = section.take("preselected").unwrap_or_default();
        let ids: BTreeSet<&str> = options.iter().map(|thing| thing.id.as_str()).collect();
        let chosen: BTreeSet<&str> = preselected.iter().map(String::as_str).collect();
        // What is ticked in advance may give access. So it has to be exactly some of these things.
        let is_sound = !is_blank(&label)
            && !options.is_empty()
            && ids.len() == options.len()
            && min <= max
            && max <= options.len() as u64
            && chosen.len() == preselected.len()
            && chosen.is_subset(&ids)
            && chosen.len() as u64 <= max;
        let item_noun = section.glance("itemNoun").filter(|noun: &String| {
            (1..=40).contains(&noun.len())
                && (noun.split(' ')).all(|word| {
                    !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_lowercase())
                })
        });
        is_sound.then_some(Self {
            key,
            label: CardText(label),
            item_noun,
            min,
            max,
            options,
            signs_grants,
            preselected,
        })
    }

    fn has(&self, id: &str) -> bool {
        self.options.iter().any(|thing| thing.id == id)
    }
}

/// Reads `cardPicks`. `None` if anything in it isn't clear, because a tick more or less changes what is allowed.
pub(crate) fn read(picks: &mut Object<'_>) -> Option<Vec<Section>> {
    let sections = picks.list("sections", |section| whole(section, Section::read))?;
    let keys: BTreeSet<&str> = sections
        .iter()
        .map(|section| section.key.as_str())
        .collect();
    (!sections.is_empty() && keys.len() == sections.len()).then_some(sections)
}

/// What the person has chosen, by the section's key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Chosen(BTreeMap<String, BTreeSet<String>>);

impl Chosen {
    /// Names previously chosen items that no longer exist. A changed label or heading requires another review, not a note
    /// about items going away: a retained id doesn't mean the person chose what it now describes.
    pub fn gone(&self, from: &[Section], to: &[Section]) -> Option<Line> {
        let mut names = Vec::new();
        let mut more: usize = 0;
        for before in from {
            let after = to.iter().find(|after| after.key == before.key);
            if after.is_some_and(|after| {
                after.label != before.label || after.signs_grants != before.signs_grants
            }) {
                return None;
            }
            for old in &before.options {
                if let Some(new) =
                    after.and_then(|after| after.options.iter().find(|it| it.id == old.id))
                {
                    if new != old {
                        return None;
                    }
                } else if self
                    .0
                    .get(&before.key)
                    .is_some_and(|ids| ids.contains(&old.id))
                {
                    if names.len() < 3 {
                        names.push(old.label.clone());
                    } else {
                        more = more.saturating_add(1);
                    }
                }
            }
        }
        (!names.is_empty()).then_some(Line::ChoicesGone { names, more })
    }

    /// What stays chosen when these sections take the place of others: every choice that still exists. Only a section that
    /// wasn't there before begins with what the card says.
    pub fn carried(&self, to: &[Section]) -> Self {
        let kept = |section: &Section| match self.0.get(&section.key) {
            Some(chosen) => (chosen.iter().filter(|id| section.has(id)).cloned()).collect(),
            None => section.preselected.iter().cloned().collect(),
        };
        Self(
            to.iter()
                .map(|section| (section.key.clone(), kept(section)))
                .collect(),
        )
    }

    /// Chooses a thing or takes it back. Where only one can be chosen, it takes the place of the other. Returns whether
    /// anything has changed.
    pub fn set(&mut self, sections: &[Section], key: &str, id: &str, on: bool) -> bool {
        let Some(section) = (sections.iter()).find(|section| section.key == key && section.has(id))
        else {
            return false;
        };
        let chosen = self.0.entry(section.key.clone()).or_default();
        if !on {
            return chosen.remove(id);
        }
        if chosen.contains(id) || section.max == 0 {
            return false;
        }
        if section.max == 1 {
            chosen.clear();
        }
        (chosen.len() as u64) < section.max && chosen.insert(id.to_owned())
    }

    /// The things chosen in this section, in the card's order.
    pub fn of(&self, section: &Section) -> Vec<String> {
        let chosen = self.0.get(&section.key);
        (section.options.iter())
            .filter(|thing| chosen.is_some_and(|chosen| chosen.contains(&thing.id)))
            .map(|thing| thing.id.clone())
            .collect()
    }

    /// Whether there are neither too few nor too many. A changed card can allow fewer than were chosen.
    pub fn fits(&self, section: &Section) -> bool {
        (section.min..=section.max).contains(&(self.of(section).len() as u64))
    }

    /// What goes to the computer: an entry for every section, also for an empty one.
    pub fn selections(&self, sections: &[Section]) -> BTreeMap<String, Vec<String>> {
        (sections.iter())
            .map(|section| (section.key.clone(), self.of(section)))
            .collect()
    }
}
