//! Reads one permission from the bytes that would be signed, and finds the names for the ids in it.

use std::collections::BTreeMap;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use cingulate_grant::{GrantPayload, Name, Names, RecordFacts, SecretKind, short_id};
use cortexkit_fleet_records::{Computers, Record as FleetRecord};
use serde_json::Value;

use crate::{
    card::{OnlyNo, Place},
    checks::digest,
    hidden::{has_marks, hides, is_plain, look, visible},
    json::Json,
    permission::{
        Ability, Automation, Computer, Destination, Holder, Named, Permission, Record, Resource,
        Row, Rule, Subject, SubjectKind,
    },
};

/// A guard refuses a permission that could still be delivered after this time.
pub(crate) const LONGEST_DELIVERY_MS: i64 = 7 * 24 * 60 * 60 * 1_000;

/// One permission with its frame, both read by the owner's libraries from the bytes on the card.
#[derive(Clone, Debug)]
pub(crate) struct Entry {
    /// What is signed.
    pub record: FleetRecord,
    /// By which a signature over several things names it: the digest of the record's bytes as they came.
    pub digest: String,
    pub payload: GrantPayload,
    pub facts: Record,
    /// Something in it can't be seen. The facts write it out, and nobody may say yes to it.
    pub hides: bool,
    /// The computer lets it pass without a check of the person. Every other word than that for a tap is one for the check, and so is a
    /// missing one.
    pub needs_no_check: bool,
}

impl Entry {
    /// Reads `record_b64url` and `payload_b64url` of `body`.
    pub fn read(body: &Json) -> Result<Self, OnlyNo> {
        let bytes = |name| -> Result<Vec<u8>, OnlyNo> {
            (body.member(name).and_then(Json::text))
                .and_then(|text| URL_SAFE_NO_PAD.decode(text).ok())
                .ok_or(OnlyNo::Unreadable("grant"))
        };
        let (record_bytes, payload_bytes) = (bytes("record_b64url")?, bytes("payload_b64url")?);
        // Both libraries refuse bytes that aren't canonical, so nothing that they don't return can hide in them.
        let record =
            FleetRecord::decode(&record_bytes).map_err(|_| OnlyNo::Unreadable("record"))?;
        let FleetRecord::Grant(grant) = &record else {
            return Err(OnlyNo::Unreadable("record"));
        };
        // No guard takes a permission for "every computer".
        let Computers::Listed(computers) = &grant.computers else {
            return Err(OnlyNo::Unreadable("record"));
        };
        let time = |ms: u64| i64::try_from(ms).map_err(|_| OnlyNo::Unreadable("record"));
        let issued_at_ms = time(grant.issued_at_ms)?;
        let deliver_until_ms = time(grant.deliver_until_ms)?;
        let known = RecordFacts {
            id: &grant.id,
            computers,
            payload_digest: &grant.payload_digest,
            issued_at_ms,
        };
        let payload = GrantPayload::decode(&payload_bytes, known)
            .map_err(|_| OnlyNo::Unreadable("payload"))?;
        if grant.issuer != payload.issuer() {
            return Err(OnlyNo::Contradiction("issuer"));
        }
        if deliver_until_ms > issued_at_ms.saturating_add(LONGEST_DELIVERY_MS) {
            return Err(OnlyNo::Contradiction("deliver_until_ms"));
        }
        let hides = [&record_bytes, &payload_bytes].into_iter().any(|signed| {
            // Whatever this reader can't take may hide something, too.
            Json::parse(signed).is_none_or(|signed| hides(&signed))
        });
        let facts = Record {
            grant_id: grant.id.clone(),
            fleet: visible(&grant.fleet_id),
            issued_at_ms,
            deliver_until_ms,
            ends_at_ms: payload.expires_at_ms(),
        };
        Ok(Self {
            record,
            digest: digest(&record_bytes),
            payload,
            facts,
            hides,
            needs_no_check: body.member("signing").and_then(Json::text) == Some("tap"),
        })
    }

    /// Every computer that the permission names anywhere.
    fn machine_ids(&self) -> impl Iterator<Item = &String> {
        let named = self.payload.rows().iter().flat_map(|row| {
            let runs_on = match row.holder() {
                cingulate_grant::Holder::Flow { machine_id, .. } => Some(machine_id),
                _ => None,
            };
            let goes_to =
                (row.subject().destination.as_ref()).and_then(|to| to.machine_id.as_ref());
            runs_on.into_iter().chain(goes_to)
        });
        self.payload.computers().iter().chain(named)
    }
}

/// What a computer calls each id, or `None` if it gives one id several names. Then none of them counts.
type Given = BTreeMap<String, Option<Name>>;

/// The names that a computer has put beside ids. Nobody signs them.
///
/// Whatever else the computer has drawn of a permission is never looked at: the page is made from the bytes that are signed. An older
/// or a newer computer draws the same bytes in other words, and that must not keep anybody from allowing something.
#[derive(Clone, Debug, Default)]
pub(crate) struct Served {
    pub agents: Given,
    pub projects: Given,
    pub packages: Given,
    pub subjects: Given,
    pub computers: Given,
}

impl Served {
    /// From a drawn permission. If there's none, or it has another shape, there are no names.
    pub fn of_card(card: Option<&Json>) -> Self {
        let part = |name| card.and_then(|card| card.member(name));
        Self::of(part("rows"), part("computers"))
    }

    /// From an automation's card, which has only the rows.
    pub fn of_rows(rows: Option<&Json>) -> Self {
        Self::of(rows, None)
    }

    /// Each name belongs to the id that stands beside it, never to the thing at the same place in the bytes: the rows can have another
    /// order, and there can be more or fewer of them.
    fn of(rows: Option<&Json>, computers: Option<&Json>) -> Self {
        let mut all = Self::default();
        for row in rows.and_then(Json::list).unwrap_or_default() {
            if let Some(holder) = row.member("holder") {
                // It isn't said which sort of holder it is. The bytes say that, and then only one of these is asked.
                for names in [&mut all.agents, &mut all.projects, &mut all.packages] {
                    hear(names, holder.member("id"), Some(holder));
                }
                if let Some(flow) = holder.member("flow") {
                    let its = flow.member("computer");
                    hear(&mut all.computers, flow.member("machine_id"), its);
                }
            }
            if let Some(subject) = row.member("subject") {
                hear(&mut all.subjects, subject.member("id"), Some(subject));
                let id = (subject.member("destination")).and_then(|to| to.member("machine_id"));
                let its = subject.member("destination_computer");
                hear(&mut all.computers, id, its);
            }
        }
        for computer in computers.and_then(Json::list).unwrap_or_default() {
            hear(
                &mut all.computers,
                computer.member("machine_id"),
                Some(computer),
            );
        }
        all
    }
}

/// Notes the name in `named` for this id, if both are there.
pub(crate) fn hear(names: &mut Given, id: Option<&Json>, named: Option<&Json>) {
    let part = |member| named?.member(member)?.text();
    if let (Some(id), Some(name), Some(source)) =
        (id.and_then(Json::text), part("name"), part("name_source"))
        // The word for a thing whose name nobody knows. The id or a made-up name stands there then.
        && source != "unknown"
        && is_plain(source)
    {
        let given = Name {
            name: name.to_owned(),
            source: source.to_owned(),
        };
        let there = names
            .entry(id.to_owned())
            .or_insert_with(|| Some(given.clone()));
        if there.as_ref().is_some_and(|there| there.name != given.name) {
            *there = None;
        }
    }
}

/// The name that all permissions on a card give this id. `None` if none does, or if they give it several.
fn agreed<'a>(mut heard: impl Iterator<Item = &'a Option<Name>>) -> Option<Name> {
    let first = heard.next()?.clone()?;
    let is_same =
        |other: &Option<Name>| (other.as_ref()).is_some_and(|other| other.name == first.name);
    heard.all(is_same).then_some(first)
}

/// The names of what permissions or refusals are about.
///
/// A secret's id is its name, and the browser that comes with a computer has one name everywhere. Another one beside them would be
/// somebody's invention.
pub(crate) fn names_of_subjects<'a>(
    subjects: impl Iterator<Item = (SubjectKind, &'a String)>,
    given: impl Fn(&str) -> Option<Name>,
) -> Given {
    subjects
        .filter(|(kind, _)| *kind != SubjectKind::Secret)
        .map(|(kind, id)| {
            let name = if is_the_browser(kind, id) {
                Some(Name {
                    name: "Browser".to_owned(),
                    source: "fixed".to_owned(),
                })
            } else {
                given(id)
            };
            (id.clone(), name)
        })
        .collect()
}

fn is_the_browser(kind: SubjectKind, id: &str) -> bool {
    kind == SubjectKind::Ability && id == "browser"
}

/// The permissions of one card as facts. They share one look at the names, so that two things with the same name are found
/// even when they stand in different permissions.
pub(crate) fn facts(entries: &[(Entry, Served)], place: &Place) -> Result<Vec<Permission>, OnlyNo> {
    let labels = Labels::new(entries, place);
    (entries.iter())
        .map(|(entry, _)| permission(entry, &labels).ok_or(OnlyNo::Unreadable("payload")))
        .collect()
}

/// The same names as those of the facts, for the owner's sentences: none that can't be read, and this phone's own for what it
/// knows. Where a name isn't enough, the id stands behind it.
pub(crate) fn names_for_lines(entries: &[(Entry, Served)], place: &Place) -> Names {
    let labels = Labels::new(entries, place);
    Names {
        computers: labels.computers.in_sentences(),
        agents: labels.fonsos.in_sentences(),
        projects: labels.projects.in_sentences(),
        packages: labels.packages.in_sentences(),
        subjects: labels.subjects.in_sentences(),
    }
}

/// Whether a name from a card may stand on a page without its id.
///
/// Only the ids are signed. The names beside them come from the computer that has sent the card, and somebody can have taken it over.
enum Trust {
    /// This phone knows things of this sort by itself, and here are its names for them. They win. Every other name needs its id.
    Own(BTreeMap<String, String>),
    /// Never. What counts is the id, for example a folder, and a name for it can be anything.
    Never,
    /// This phone knows nothing of these. The id is shown only where two of them look the same.
    UnlessAlike,
}

/// How the things of one sort are called.
pub(crate) struct Called {
    names: Given,
    trust: Trust,
}

/// Who says how a thing is called, if it's this phone.
const THIS_PHONE: &str = "this phone";

impl Called {
    fn new(mut names: Given, trust: Trust) -> Self {
        for (id, name) in &mut names {
            if name.as_ref().is_some_and(|name| !shows(&name.name)) {
                *name = None;
            }
            if let Trust::Own(own) = &trust
                && let Some(own) = own.get(id)
            {
                *name = Some(Name {
                    name: own.clone(),
                    source: THIS_PHONE.to_owned(),
                });
            }
        }
        Self { names, trust }
    }

    /// The Fonsos with these ids. `names` is what a computer has sent.
    pub fn fonsos<'a>(ids: impl Iterator<Item = &'a String>, names: &Given, place: &Place) -> Self {
        Self::new(given(ids, names), Trust::Own(own_fonsos(place)))
    }

    /// The same for project folders.
    pub fn projects<'a>(ids: impl Iterator<Item = &'a String>, names: &Given) -> Self {
        Self::new(given(ids, names), Trust::Never)
    }

    /// The same for what a permission is about.
    pub fn subjects<'a>(
        subjects: impl Iterator<Item = (SubjectKind, &'a String)>,
        names: &Given,
    ) -> Self {
        let given = |id: &str| names.get(id).cloned().flatten();
        Self::new(names_of_subjects(subjects, given), Trust::UnlessAlike)
    }

    fn is_own(&self, id: &str) -> bool {
        matches!(&self.trust, Trust::Own(own) if own.contains_key(id))
    }

    /// Whether this name doesn't say which one it is.
    fn needs_id(&self, id: &str, name: &str) -> bool {
        let looks = look(name);
        let alike = |there: &str| look(there) == looks;
        let is_trusted = match &self.trust {
            // Somebody can call a Fonso of their own like another one. Then this phone knows two of that name.
            Trust::Own(own) => {
                own.contains_key(id)
                    && !own.iter().any(|(other, there)| other != id && alike(there))
            }
            Trust::Never => false,
            Trust::UnlessAlike => true,
        };
        !is_trusted
            || has_marks(name)
            || looks_like_an_id(name)
            || (self.names.iter()).any(|(other, there)| {
                other != id
                    && (alike(other)
                        || borrows(&looks, other)
                        || there.as_ref().is_some_and(|there| alike(&there.name)))
            })
    }

    /// How this id is called, and whether that's enough to know which one it is.
    pub fn named(&self, id: &str) -> Named {
        let Some(Name { name, source }) = self.names.get(id).cloned().flatten() else {
            return Named {
                id: visible(id),
                name: None,
                named_by: String::new(),
                needs_id: true,
            };
        };
        Named {
            id: visible(id),
            needs_id: self.needs_id(id, &name),
            name: Some(name),
            // A computer can't speak for this phone.
            named_by: if source == THIS_PHONE && !self.is_own(id) {
                String::new()
            } else {
                source
            },
        }
    }

    /// The names for the owner's sentences. Without one, a sentence has the id.
    pub fn in_sentences(&self) -> BTreeMap<String, Name> {
        let shown = |id: &String, given: &Name| {
            let name = if !self.needs_id(id, &given.name) {
                given.name.clone()
            } else if looks_like_an_id(&given.name) {
                // Two ids behind each other, and nobody could tell which one is signed.
                return None;
            } else {
                format!("{} {}", given.name, marked(id))
            };
            let source = given.source.clone();
            Some((id.clone(), Name { name, source }))
        };
        (self.names.iter())
            .filter_map(|(id, name)| shown(id, name.as_ref()?))
            .collect()
    }
}

/// An id behind a name in a sentence.
fn marked(id: &str) -> String {
    format!("‹{}›", visible(id))
}

/// Whether a name has the signs in it between which an id stands behind a name.
fn looks_like_an_id(name: &str) -> bool {
    name.contains(['‹', '›'])
}

/// The id of what a permission is about, if a sentence about it has a word for it. For the browser that comes with the computer
/// there's none: "Cedar may open pages on example.com."
pub(crate) fn in_a_sentence(kind: SubjectKind, id: &str) -> Option<&str> {
    (!is_the_browser(kind, id)).then_some(id)
}

/// The ids that belong into this sentence and aren't in it whole, because it would be too long. `of` has the ids that it's about,
/// each with the names that it was made with.
pub(crate) fn ids_left_out(text: &str, of: &[(&str, &BTreeMap<String, Name>)]) -> Vec<String> {
    let is_missing = |(id, names): &&(&str, &BTreeMap<String, Name>)| {
        let marked = marked(id);
        match names.get(*id) {
            Some(name) => name.name.ends_with(&marked) && !text.contains(&marked),
            // A sentence begins some of them with a small letter.
            None => !text.to_lowercase().contains(&id.to_lowercase()),
        }
    };
    (of.iter().filter(is_missing))
        .map(|(id, _)| visible(id))
        .collect()
}

fn given<'a>(ids: impl Iterator<Item = &'a String>, names: &Given) -> Given {
    ids.map(|id| (id.clone(), names.get(id).cloned().flatten()))
        .collect()
}

fn own_fonsos(place: &Place) -> BTreeMap<String, String> {
    let own = place.own_fonsos.iter();
    first_of_each(own.map(|own| (&own.agent_id, &own.name)))
}

/// The computers with these names from a card. One whose id two paired computers have gets no name at all, whoever has written one.
fn called_computers(mut names: Given, place: &Place) -> Called {
    for (id, name) in &mut names {
        if place.is_shared(id) {
            *name = None;
        }
    }
    let own = place.own_names.iter();
    let own = own.filter(|own| !place.is_shared(&own.machine_id));
    let own = first_of_each(own.map(|own| (&own.machine_id, &own.name)));
    Called::new(names, Trust::Own(own))
}

fn first_of_each<'a>(
    names: impl Iterator<Item = (&'a String, &'a String)>,
) -> BTreeMap<String, String> {
    let mut own = BTreeMap::new();
    for (id, name) in names.filter(|(_, name)| shows(name)) {
        own.entry(id.clone()).or_insert_with(|| name.clone());
    }
    own
}

/// How each thing on the card is called.
struct Labels {
    machine_ids: Vec<String>,
    computers: Called,
    fonsos: Called,
    projects: Called,
    packages: Called,
    subjects: Called,
}

impl Labels {
    fn new(entries: &[(Entry, Served)], place: &Place) -> Self {
        use cingulate_grant::Holder as Signed;
        // Wherever on the card a name for this id stands.
        let given = |names: fn(&Served) -> &Given, id: &str| {
            agreed((entries.iter()).filter_map(|(_, served)| names(served).get(id)))
        };
        let collect = |ids: Vec<&String>, names: fn(&Served) -> &Given| -> Given {
            let all = ids.into_iter();
            all.map(|id| (id.clone(), given(names, id))).collect()
        };
        let rows = || entries.iter().flat_map(|(entry, _)| entry.payload.rows());
        let holders = |id: fn(&Signed) -> Option<&String>| -> Vec<&String> {
            rows().filter_map(|row| id(row.holder())).collect()
        };
        let machine_ids = entries.iter().flat_map(|(entry, _)| entry.machine_ids());
        let computers = collect(machine_ids.collect(), |names| &names.computers);
        let fonsos = holders(|holder| match holder {
            Signed::Agent { agent_id, .. } => Some(agent_id),
            _ => None,
        });
        let projects = holders(|holder| match holder {
            Signed::Project { project_root } => Some(project_root),
            _ => None,
        });
        let packages = holders(|holder| match holder {
            Signed::Package { name } => Some(name),
            _ => None,
        });
        let subjects = rows().map(|row| (row.subject().kind, &row.subject().id));
        let subjects = names_of_subjects(subjects, |id| given(|names| &names.subjects, id));
        let fonsos = collect(fonsos, |names| &names.agents);
        let projects = collect(projects, |names| &names.projects);
        let packages = collect(packages, |names| &names.packages);
        Self {
            machine_ids: computers.keys().cloned().collect(),
            computers: called_computers(computers, place),
            fonsos: Called::new(fonsos, Trust::Own(own_fonsos(place))),
            projects: Called::new(projects, Trust::Never),
            // A package's id is its name. What a card calls it could be another package.
            packages: Called::new(packages, Trust::Never),
            subjects: Called::new(subjects, Trust::UnlessAlike),
        }
    }

    fn computer(&self, id: &str) -> Computer {
        computer(&self.computers, &self.machine_ids, id)
    }
}

fn computer(all: &Called, machine_ids: &[String], id: &str) -> Computer {
    let named = all.named(id);
    Computer {
        short_id: short_id(id, machine_ids).to_owned(),
        machine_id: named.id,
        name: named.name,
        named_by: named.named_by,
        needs_id: named.needs_id,
    }
}

/// These computers as facts, with the names that a computer has sent beside them.
pub(crate) fn computers(ids: &[String], served: &Given, place: &Place) -> Vec<Computer> {
    let all = called_computers(given(ids.iter(), served), place);
    ids.iter().map(|id| computer(&all, ids, id)).collect()
}

/// Whether a name is one that can be read.
pub(crate) fn shows(name: &str) -> bool {
    is_plain(name) && !name.trim().is_empty()
}

/// The only Fonso on a card, which the card calls `name`.
pub(crate) fn one_fonso(id: &str, name: Option<&str>, place: &Place) -> Named {
    let name = name.map(|name| Name {
        name: name.to_owned(),
        source: "card".to_owned(),
    });
    let names = BTreeMap::from([(id.to_owned(), name)]);
    Called::new(names, Trust::Own(own_fonsos(place))).named(id)
}

/// Whether a name holds the beginning of another thing's id.
///
/// What has no name stands on a page with the first digits of its id, for example "Unknown computer ‹deadbeef›". Somebody can
/// call their own computer exactly so. The words of a page aren't known here, so the digits alone count: at worst an id is
/// shown that wasn't needed.
fn borrows(looks: &str, other: &str) -> bool {
    let start: String = other.chars().take(SHOWN).collect();
    start.chars().count() == SHOWN && looks.contains(&look(&start))
}

/// The fewest digits of an id that stand on a page.
const SHOWN: usize = 8;

fn permission(entry: &Entry, labels: &Labels) -> Option<Permission> {
    let payload = &entry.payload;
    let rows: Option<Vec<Row>> = payload
        .rows()
        .iter()
        .map(|signed| row(signed, labels))
        .collect();
    Some(Permission {
        issuer: payload.issuer().to_owned(),
        decision: payload.decision(),
        rows: rows?,
        computers: (payload.computers().iter())
            .map(|id| labels.computer(id))
            .collect(),
        replaces: payload.replaces().to_vec(),
        records: vec![entry.facts.clone()],
        request: None,
    })
}

fn row(signed: &cingulate_grant::Row, labels: &Labels) -> Option<Row> {
    use cingulate_grant::Holder as Signed;
    let holder = match signed.holder() {
        Signed::Agent { agent_id, workers } => Holder::Fonso {
            name: labels.fonsos.named(agent_id),
            workers: *workers,
        },
        Signed::Project { project_root } => Holder::Project(labels.projects.named(project_root)),
        Signed::Package { name } => Holder::Package(labels.packages.named(name)),
        Signed::Computer => Holder::Computer,
        Signed::Flow {
            machine_id,
            flow_id,
            install_id,
            version,
            code_hash,
        } => Holder::Automation(Automation {
            flow_id: visible(flow_id),
            install_id: visible(install_id),
            version: *version,
            code_hash: visible(code_hash),
            computer: Some(labels.computer(machine_id)),
        }),
    };
    let subject = signed.subject();
    let destination = match &subject.destination {
        Some(to) => Some(destination(to, labels)?),
        None => None,
    };
    let sets = signed.groups().iter().map(|group| Ability {
        effect: group.effect,
        label: visible(&group.label),
        id: visible(&group.id),
        digest: visible(&group.digest),
        is_set: true,
    });
    let single = signed.actions().iter().map(|action| Ability {
        effect: action.effect,
        label: visible(&action.label),
        id: visible(&action.id),
        digest: visible(&action.definition_digest),
        is_set: false,
    });
    Some(Row {
        holder,
        subject: Subject {
            kind: subject.kind,
            name: labels.subjects.named(&subject.id),
            destination,
        },
        resource: signed.resource().map(|resource| Resource {
            kind: resource.kind,
            key: visible(&resource.key),
            label: visible(&resource.label),
        }),
        abilities: sets.chain(single).collect(),
        signs_in: subject.kind == cingulate_grant::SubjectKind::Secret
            && signed.actions().iter().any(|action| action.id == "sign_in"),
        methods: signed.methods().unwrap_or_default().to_vec(),
    })
}

/// The library has checked the shape. What isn't as expected all the same makes the permission unreadable.
fn destination(
    signed: &cingulate_grant::SecretDestination,
    labels: &Labels,
) -> Option<Destination> {
    fn text(of: &Value, name: &str) -> Option<String> {
        Some(visible(of.get(name)?.as_str()?))
    }
    fn one_or_many<T>(
        of: &Value,
        many: &str,
        read: impl Fn(&Value) -> Option<T>,
        one: impl FnOnce(&Value) -> Option<T>,
    ) -> Option<Vec<T>> {
        match of.get(many) {
            Some(entries) => entries.as_array()?.iter().map(read).collect(),
            None => Some(vec![one(of)?]),
        }
    }
    let allowed = &signed.r#use;
    let rule = |of: &Value| {
        let port = match of.get("port") {
            None => None,
            // One that can't be read makes all of it unreadable. A line without it would name another place.
            Some(port) => Some(u16::try_from(port.as_u64()?).ok()?),
        };
        Some(Rule::new(
            of.get("host")?.as_str()?,
            port,
            of.get("path_prefix")?.as_str()?,
        ))
    };
    Some(match signed.kind {
        SecretKind::AgentApiKey => Destination::Key {
            rules: one_or_many(allowed, "rules", rule, rule)?,
            location: text(allowed, "location")?,
        },
        SecretKind::SiteLogin => Destination::Login {
            origins: one_or_many(
                allowed,
                "origins",
                |origin| Some(visible(origin.as_str()?)),
                |of| text(of, "origin"),
            )?,
        },
        SecretKind::LocalProgram => Destination::Sudo {
            users: (allowed.get("targets")?.as_array()?.iter())
                .map(|target| text(target, "user"))
                .collect::<Option<_>>()?,
            computer: labels.computer(signed.machine_id.as_deref()?),
        },
    })
}
