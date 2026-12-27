//! The things to choose before a card can be allowed, for example which calendars.

use std::collections::{BTreeMap, BTreeSet};

use tick_list::{Mark, Row, Tapped, TickList};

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
    /// The things, in the order in which they're drawn. What lies in another thing follows it.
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
    /// What it's called where it stands alone, for example "iCloud · Inbox". This is what the history of answers keeps.
    pub label: CardText,
    /// What its row in the list says: the short name where the place in the list says the rest ("Inbox"), otherwise the
    /// [`label`](Self::label).
    pub title: CardText,
    /// A second line in its row, for example the address of a mail account.
    pub detail: Option<CardText>,
    /// The id of the thing that it lies in, for example the mail account of a mailbox. **A tick on that one means this one,
    /// too,** unless it [stays out](Self::stays_out). There is one such layer, never more.
    pub within: Option<String>,
    /// A tick on the thing that it lies in doesn't mean this one. The row has to say so, because nobody would expect it.
    pub stays_out: bool,
    /// How many things lie in this one that aren't in the list. They're only allowed together with all of it, so the row has to say
    /// how many there are.
    pub more: Option<u64>,
}

impl Thing {
    /// A thing that lies in no other.
    pub fn new(id: impl Into<String>, label: CardText) -> Self {
        Self {
            id: id.into(),
            title: label.clone(),
            label,
            detail: None,
            within: None,
            stays_out: false,
            more: None,
        }
    }

    /// Gives the thing, and whether its place in the list is clear.
    fn read(thing: &mut Object<'_>, section: &str) -> Option<(Self, bool)> {
        let id: String = thing.need("id")?;
        let label: String = thing.need("label")?;
        if is_blank(&label) {
            return None;
        }
        let path = format!("{section}/rows/{}", crate::page::segment(&id));
        let mut read = Self::new(id, CardText::card(label, format!("{path}/label")));
        let mut is_clear = true;
        // These say where it stands and what stands there. The label says it all by itself, so a broken one here doesn't make the
        // card unreadable: the list is then drawn by the labels.
        let mut text = |name| {
            let text = thing.glance(name).filter(|text: &String| !is_blank(text));
            is_clear &= text.is_some() || !thing.has(name);
            text.map(|text| CardText::card(text, format!("{path}/{name}")))
        };
        let name = text("name");
        read.detail = text("detail");
        read.within = thing.glance("in");
        read.stays_out = thing.glance("staysOut").unwrap_or(false);
        read.more = thing.glance("more").filter(|more| *more > 0);
        is_clear &= (read.within.is_some() || !thing.has("in"))
            && (thing.glance::<bool>("staysOut").is_some() || !thing.has("staysOut"))
            && (read.more.is_some() || !thing.has("more"))
            && (read.more.is_none() || read.within.is_none());
        if let Some(name) = name {
            read.title = name;
        }
        Some((read, is_clear))
    }

    /// Without the layers, the label alone has to say what a tick allows.
    fn stands_alone(&mut self) {
        self.title = self.label.clone();
        self.within = None;
        self.stays_out = false;
    }
}

/// How a thing in the list stands, for drawing its row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ticked {
    /// Its tick.
    pub mark: Mark,
    /// Whether a tap would change anything. If not, more would be chosen than the list allows.
    pub can_change: bool,
    /// It stood for everything in it, and the person has taken one thing out. So what's new in it doesn't come along any more, and
    /// neither does what [isn't in the list](Thing::more). The row has to say so.
    pub no_longer_follows: bool,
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

    /// Whether anything in it lies in another thing. Without that, it's one plain list.
    pub fn has_layers(&self) -> bool {
        self.options.iter().any(|thing| thing.within.is_some())
    }

    /// The rules for a tap in it.
    fn ticks(&self) -> TickList {
        let rows = self.options.iter().map(|thing| Row {
            within: thing.within.clone(),
            stays_out: thing.stays_out,
            ..Row::new(thing.id.clone())
        });
        TickList::new(rows.collect(), self.max)
    }

    /// If there are no layers, or they can't be right, every thing stands for itself.
    fn flattened_unless(mut self, is_clear: bool) -> Self {
        if is_clear && self.ticks().has_layers() {
            return self;
        }
        let says_layers = |thing: &Thing| thing.within.is_some() || thing.stays_out;
        let is_clear = is_clear && !self.options.iter().any(says_layers);
        for thing in &mut self.options {
            thing.stands_alone();
            // What isn't listed belongs to the layers, too.
            thing.more = thing.more.filter(|_| is_clear);
        }
        self
    }

    fn read(section: &mut Object<'_>) -> Option<Self> {
        let key: String = section.need("key")?;
        let label: String = section.need("label")?;
        let min: u64 = section.need("min")?;
        let max: u64 = section.need("max")?;
        let path = format!("picks/{}", crate::page::segment(&key));
        let options = section.list("options", |thing| {
            whole(thing, |thing| Thing::read(thing, &path))
        })?;
        let is_clear = options.iter().all(|(_, is_clear)| *is_clear);
        let options: Vec<Thing> = options.into_iter().map(|(thing, _)| thing).collect();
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
        let section = Self {
            key,
            label: CardText::card(label, format!("{path}/label")),
            item_noun,
            min,
            max,
            options,
            signs_grants,
            preselected,
        };
        is_sound.then(|| section.flattened_unless(is_clear))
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
pub(crate) struct Chosen {
    ids: BTreeMap<String, BTreeSet<String>>,
    /// The things that stood for everything in them until the person took one thing out.
    left: BTreeMap<String, BTreeSet<String>>,
}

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
                    .ids
                    .get(&before.key)
                    .is_some_and(|ids| ids.contains(&old.id))
                {
                    if names.len() < 3 {
                        // A label of the card before. The app quotes it in a line of its own, as it was, so it doesn't hold back what the card
                        // of now says in the person's language.
                        names.push(CardText::as_written(old.label.text.clone()));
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
        let kept = |section: &Section| match self.ids.get(&section.key) {
            Some(chosen) => (chosen.iter().filter(|id| section.has(id)).cloned()).collect(),
            None => section.preselected.iter().cloned().collect(),
        };
        Self {
            ids: (to.iter())
                .map(|section| (section.key.clone(), kept(section)))
                .collect(),
            left: self.left.clone(),
        }
    }

    /// Chooses a thing or takes it back. Where only one can be chosen, it takes the place of the other. Returns whether
    /// anything has changed.
    ///
    /// `on` is what the person wants. It has to differ from what the row says now, so that a tap that arrives twice counts once.
    pub fn set(&mut self, sections: &[Section], key: &str, id: &str, on: bool) -> bool {
        let Some(section) = (sections.iter()).find(|section| section.key == key && section.has(id))
        else {
            return false;
        };
        let (ticks, now) = (section.ticks(), self.of(section));
        let now = || now.iter().map(String::as_str);
        let is_on = (ticks.shown(now()).iter())
            .zip(&section.options)
            .any(|(row, thing)| thing.id == id && matches!(row.mark, Mark::On | Mark::Through));
        if is_on == on {
            return false;
        }
        let Tapped::Changed(change) = ticks.tap(now(), id) else {
            return false;
        };
        self.ids
            .insert(section.key.clone(), change.ticked.into_iter().collect());
        let mut left = self.left.remove(&section.key).unwrap_or_default();
        left.extend(change.no_longer_follows);
        self.left.insert(section.key.clone(), left);
        // Once all of it is chosen again, or nothing, there's nothing more to say about it.
        let left = (self.rows(section).iter())
            .zip(&section.options)
            .filter(|(row, _)| row.no_longer_follows)
            .map(|(_, thing)| thing.id.clone())
            .collect();
        self.left.insert(section.key.clone(), left);
        true
    }

    /// The things chosen in this section, in the card's order. What is allowed through the thing that it lies in isn't among
    /// them.
    pub fn of(&self, section: &Section) -> Vec<String> {
        let chosen = self.ids.get(&section.key).into_iter().flatten();
        section.ticks().settled(chosen.map(String::as_str))
    }

    /// How each thing in this section stands, in the card's order.
    pub fn rows(&self, section: &Section) -> Vec<Ticked> {
        let chosen = self.ids.get(&section.key).into_iter().flatten();
        let left = self.left.get(&section.key);
        (section.ticks().shown(chosen.map(String::as_str)).iter())
            .zip(&section.options)
            .map(|(row, thing)| Ticked {
                mark: row.mark,
                can_change: row.can_change,
                no_longer_follows: row.mark == Mark::Partly
                    && left.is_some_and(|left| left.contains(&thing.id)),
            })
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
