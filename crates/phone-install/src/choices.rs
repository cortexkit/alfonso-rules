//! What there is to choose before a yes, and what is chosen.

use std::collections::{BTreeMap, BTreeSet};

use phone_approval::phone_signed::{OnlyNo, Promise};
use serde_json::value::RawValue;

use crate::reading::{Notes, Reader, Wrong, each_once};
use crate::review::{Prose, read_whose};

/// One list of things to choose from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choices {
    /// Names the list in taps and in the request.
    pub key: String,
    /// Its heading.
    pub label: String,
    /// One quiet line below the heading.
    pub note: Option<Prose>,
    /// The packages that it's for, by name and version. **The one answer counts for each of them.**
    pub packages: Vec<(String, String)>,
    /// What is chosen here.
    pub kind: ChoiceKind,
    /// At least so many have to be chosen.
    pub least: u64,
    /// At most so many can be.
    pub most: u64,
    /// The things.
    pub options: Vec<Choice>,
    /// What the computer says is ticked at first.
    pub(crate) ticked: Vec<String>,
}

/// What is chosen in a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChoiceKind {
    /// Something that an ability gives, such as calendars.
    Ability {
        /// The module that gives it.
        module: String,
    },
    /// Where something goes.
    Destination,
    /// The Fonsos that may use a plugin.
    Fonsos,
    /// Something that this version doesn't know.
    Other(String),
}

/// One thing that can be chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    /// Names it in taps and in the request.
    pub id: String,
    /// What the person reads.
    pub label: String,
    /// Another thing in this list reads the same. Then the id has to stand beside the label.
    pub needs_its_id: bool,
}

/// Reads `picks`: the lists, and by the key of its list what the ticks of one can allow for good.
///
/// Those promises aren't part of the lists, because no page shows them, and a new review has new ones although nothing is different.
pub(crate) fn read(review: &mut Reader<'_, '_>) -> (Vec<Choices>, BTreeMap<String, Promise>) {
    let Some(mut picks) = review.inner("picks", &["sections"]) else {
        return Default::default();
    };
    let notes = picks.notes;
    let mut promises = BTreeMap::new();
    let all = picks.list("sections", |raw, place| {
        let (list, promise) = Choices::read(raw, place, notes)?;
        promises.extend(promise.map(|promise| (list.key.clone(), promise)));
        Some(list)
    });
    let keys = all.iter().map(|choices| &choices.key);
    each_once(keys, &picks.place("sections"), notes);
    (all, promises)
}

/// How two labels are compared by somebody who only glances at them.
fn at_a_glance(label: &str) -> String {
    label.trim().to_lowercase()
}

impl Choices {
    fn read(raw: &RawValue, place: String, notes: &Notes) -> Option<(Self, Option<Promise>)> {
        let known = [
            "key",
            "label",
            "note",
            "package",
            "version",
            "packages",
            "kind",
            "provider_module",
            "min",
            "max",
            "options",
            "preselected",
            "grant",
        ];
        let mut list = Reader::of(raw, place, &known, notes)?;
        let packages = match list.has("packages") {
            true => {
                let packages = list.list("packages", |raw, place| {
                    let mut row = Reader::of(raw, place, &["package", "version"], notes)?;
                    read_whose(&mut row)
                });
                let names = packages.iter().map(|(name, _)| name);
                each_once(names, &list.place("packages"), notes);
                // For a single one there's the other form, and with both nobody knows which one holds.
                if packages.len() < 2 || list.has("package") || list.has("version") {
                    list.contradicts("packages");
                }
                packages
            }
            false => vec![read_whose(&mut list)?],
        };
        let module = list.maybe_label("provider_module");
        let kind = list.word(
            "kind",
            |word| {
                Some(match word {
                    "ability" => ChoiceKind::Ability {
                        module: module.clone().unwrap_or_default(),
                    },
                    "destination" => ChoiceKind::Destination,
                    "alfonso" => ChoiceKind::Fonsos,
                    _ => return None,
                })
            },
            ChoiceKind::Other,
        )?;
        let is_sound = match &kind {
            ChoiceKind::Ability { module } => module == "cerebellum",
            _ => module.is_none(),
        };
        if !is_sound {
            list.contradicts("provider_module");
        }
        let mut options = list.list("options", |raw, place| {
            let mut option = Reader::of(raw, place, &["id", "label"], notes)?;
            Some(Choice {
                id: option.exact("id")?,
                label: option.label("label")?,
                needs_its_id: false,
            })
        });
        let ids: BTreeSet<String> = options.iter().map(|option| option.id.clone()).collect();
        if ids.len() != options.len() {
            list.contradicts("options");
        }
        let mut times = BTreeMap::<String, usize>::new();
        for option in &options {
            *times.entry(at_a_glance(&option.label)).or_default() += 1;
        }
        for option in &mut options {
            option.needs_its_id = times[&at_a_glance(&option.label)] > 1;
        }
        let (least, most) = (list.need("min")?, list.need("max")?);
        if least > most || most > options.len() as u64 {
            list.contradicts("max");
        }
        let ticked = match list.has("preselected") {
            true => list.exacts("preselected"),
            false => Vec::new(),
        };
        // A tick can give access. So these have to be exactly some of the things.
        let chosen: BTreeSet<String> = ticked.iter().cloned().collect();
        let fits = chosen.len() == ticked.len()
            && chosen.is_subset(&ids)
            && chosen.len() as u64 <= most
            && !(ticked.is_empty() && list.has("preselected"));
        if !fits {
            list.contradicts("preselected");
        }
        if kind == ChoiceKind::Fonsos
            && (least != 0 || most != options.len() as u64 || options.is_empty())
        {
            list.wrong("max", Wrong::Contradicts);
        }
        let promise = match list.raw("grant").map(Promise::read) {
            None => None,
            Some(Ok(promise)) => {
                // Only a Fonso can get something here, and only one that can be ticked.
                let is_for_others = match kind {
                    ChoiceKind::Fonsos => !promise.options().all(|id| ids.contains(id)),
                    ChoiceKind::Ability { .. } | ChoiceKind::Destination => true,
                    // That is a flaw already.
                    ChoiceKind::Other(_) => false,
                };
                if is_for_others {
                    list.contradicts("grant");
                }
                Some(promise)
            }
            Some(Err(why)) => {
                let is_strange = matches!(why, OnlyNo::Contradiction(_));
                list.wrong(
                    "grant",
                    match is_strange {
                        true => Wrong::Contradicts,
                        // The owner's library reads it strictly, so what it refuses may be from a newer one.
                        false => Wrong::NotKnown { word: None },
                    },
                );
                None
            }
        };
        let list = Self {
            key: list.exact("key")?,
            label: list.label("label")?,
            note: list.maybe_prose("note"),
            packages,
            kind,
            least,
            most,
            options,
            ticked,
        };
        Some((list, promise))
    }

    /// Whether it's for this package, too.
    pub(crate) fn is_for(&self, package: &str) -> bool {
        self.packages.iter().any(|(name, _)| name == package)
    }

    fn has(&self, id: &str) -> bool {
        self.options.iter().any(|option| option.id == id)
    }
}

/// What is chosen, by the key of its list. Each has its things in the order of the list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Chosen(BTreeMap<String, BTreeSet<String>>);

impl Chosen {
    /// What the computer says is ticked when a review is opened.
    pub fn at_first(lists: &[Choices]) -> Self {
        Self(
            lists
                .iter()
                .map(|list| (list.key.clone(), list.ticked.iter().cloned().collect()))
                .collect(),
        )
    }

    /// What was chosen for a request that was made earlier. `None` if these lists don't offer exactly that.
    pub fn of_request(lists: &[Choices], sent: &BTreeMap<String, Vec<String>>) -> Option<Self> {
        let chosen = Self(
            (sent.iter())
                .map(|(key, ids)| (key.clone(), ids.iter().cloned().collect()))
                .collect(),
        );
        (chosen.missing(lists).is_none() && chosen.selections(lists) == *sent).then_some(chosen)
    }

    /// Chooses a thing or takes it back. Where only one can be chosen, it takes the place of the other. Returns whether
    /// anything has changed.
    pub fn set(&mut self, lists: &[Choices], key: &str, id: &str, on: bool) -> bool {
        let Some(list) = lists.iter().find(|list| list.key == key && list.has(id)) else {
            return false;
        };
        let chosen = self.0.entry(key.to_owned()).or_default();
        if !on {
            return chosen.remove(id);
        }
        if chosen.contains(id) || list.most == 0 {
            return false;
        }
        if list.most == 1 {
            chosen.clear();
        }
        (chosen.len() as u64) < list.most && chosen.insert(id.to_owned())
    }

    /// The things chosen in this list, in its order.
    pub fn of(&self, list: &Choices) -> Vec<String> {
        let chosen = self.0.get(&list.key);
        (list.options.iter())
            .filter(|option| chosen.is_some_and(|chosen| chosen.contains(&option.id)))
            .map(|option| option.id.clone())
            .collect()
    }

    /// The first list in which too few or too many are chosen, and how many are.
    pub fn missing<'a>(&self, lists: &'a [Choices]) -> Option<(&'a Choices, u64)> {
        lists.iter().find_map(|list| {
            let count = self.of(list).len() as u64;
            (!(list.least..=list.most).contains(&count)).then_some((list, count))
        })
    }

    /// What goes to the computer: an entry for every list, also for one in which nothing is chosen.
    pub fn selections(&self, lists: &[Choices]) -> BTreeMap<String, Vec<String>> {
        (lists.iter())
            .map(|list| (list.key.clone(), self.of(list)))
            .collect()
    }
}
