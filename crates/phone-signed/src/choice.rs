//! Permissions that a person gives with a choice on an ordinary card.
//!
//! An ordinary card isn't signed, and most of its answers need no signature. But an option such as "Always allow emails to
//! anna@example.com" can have a signed permission behind it, which counts on all computers that it names, and so can what is ticked
//! in a section, such as the Fonsos that may use a service. The first stands on the card. The second is what the computer builds
//! from the ticks, and it's asked for them.
//!
//! **The words of both come from the bytes that get signed.** The option's own label isn't signed, and this crate doesn't look
//! at it.

use std::collections::{BTreeMap, BTreeSet};

use cingulate_grant::{
    Decision, Effect, Holder, Names, allowed_on_ordinary_cards, permission_lines,
};
use serde_json::value::RawValue;

use crate::{
    card::{Lasts, OnlyNo, Place},
    entry::{Entry, Served, facts, ids_left_out, in_a_sentence, names_for_lines},
    everyday::is_everyday,
    json::{Json, Members},
    permission::Permission,
};

/// The most rows of a permission behind one option.
const MAX_ROWS: usize = 16;

/// Agents and Projects. It installs what other services guard, so on its cards a section can name one of those.
const INSTALLS_FOR_OTHERS: &str = "entorhinal";

/// A permission behind a choice, ready to be signed. See [`choice_grants`], [`section_grants`] and
/// [`sign_choice`](crate::sign_choice), and for one that waits for its confirmation [`confirmations`](crate::confirmations).
///
/// Two are equal if the same would be signed and the same is shown. Whether a tap is enough isn't part of that: the person can change it on
/// the computer while a card is open.
#[derive(Clone, Debug)]
pub struct ChoiceGrant {
    pub(crate) entry: Entry,
    permission: Permission,
    lines: Vec<PermissionLine>,
    /// The computer says that it needs no check of the person.
    needs_no_check: bool,
}

impl PartialEq for ChoiceGrant {
    fn eq(&self, other: &Self) -> bool {
        self.entry.digest == other.entry.digest
            && self.permission == other.permission
            && self.lines == other.lines
    }
}

impl Eq for ChoiceGrant {}

/// One row of a permission as a sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermissionLine {
    /// "Cedar may send email with Gmail to anna@example.com." The words are those of `cingulate-grant`, the same in every app.
    pub text: String,
    /// What belongs to the row and the sentence leaves out because it would be too long: first the ids that it couldn't show whole,
    /// then what else is allowed. **It has to stand below it.** Nearly always empty.
    pub leaves_out: Vec<String>,
}

/// A permission behind the ticks of a section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectionGrant {
    /// The section's key.
    pub section: String,
    /// The permission.
    pub grant: ChoiceGrant,
}

impl ChoiceGrant {
    /// What it says, as facts. It has one record.
    pub fn permission(&self) -> &Permission {
        &self.permission
    }

    /// The digest of its record, 64 hex digits. The record names the digest of the rows, so this one stands for all that is signed.
    pub fn digest(&self) -> &str {
        &self.entry.digest
    }

    /// One sentence for each of [`Permission::rows`], in their order. They name neither the computers nor how long it lasts.
    pub fn lines(&self) -> &[PermissionLine] {
        &self.lines
    }

    /// How long it lasts.
    pub fn lasts(&self) -> Lasts {
        match self.entry.facts.ends_at_ms {
            Some(ends_at_ms) => Lasts::Until { ends_at_ms },
            None => Lasts::UntilRevoked,
        }
    }

    /// Whether a tap is enough for it, **if it's the only thing that is signed.** The computer has to say so, and it has to be an
    /// everyday permission by what this phone reads in it.
    pub fn takes_a_tap(&self) -> bool {
        self.needs_no_check && is_everyday(&self.entry.payload)
    }

    fn new((entry, names): (Entry, Names), permission: Permission) -> Self {
        let texts = permission_lines(&entry.payload, &names);
        let lines = (texts.into_iter().zip(entry.payload.rows()))
            .map(|(text, row)| {
                let mut labels = (row.groups().iter())
                    .map(|group| (group.effect, group.label.as_str()))
                    .chain((row.actions().iter()).map(|its| (its.effect, its.label.as_str())))
                    .collect::<Vec<_>>();
                // The sentence has them in this order, and those with the same effect as they are signed.
                labels.sort_by_key(|(effect, _)| match effect {
                    Effect::Read => 0,
                    Effect::Change => 1,
                    Effect::Send => 2,
                });
                let labels: Vec<&str> = labels.into_iter().map(|(_, label)| label).collect();
                let holder = match row.holder() {
                    Holder::Agent { agent_id, .. } => Some((&**agent_id, &names.agents)),
                    Holder::Project { project_root } => Some((&**project_root, &names.projects)),
                    // A choice is never for another one.
                    _ => None,
                };
                let subject = row.subject();
                let subject =
                    in_a_sentence(subject.kind, &subject.id).map(|id| (id, &names.subjects));
                let ids: Vec<_> = holder.into_iter().chain(subject).collect();
                let mut leaves_out = ids_left_out(&text, &ids);
                leaves_out.extend(left_out(&text, &labels, false));
                PermissionLine { text, leaves_out }
            })
            .collect();
        Self {
            needs_no_check: entry.needs_no_check,
            entry,
            permission,
            lines,
        }
    }
}

/// The labels that a sentence leaves out. A sentence names them in the order of `labels`, and says at the end how many more there are:
/// "and 2 more", or in a refusal "or 2 others". If one of them is long, there's a comma before the last one, too.
pub(crate) fn left_out(text: &str, labels: &[&str], is_refusal: bool) -> Vec<String> {
    let small: Vec<String> = (labels.iter())
        .map(|label| {
            let mut signs = label.chars();
            let first = signs.next().into_iter().flat_map(char::to_lowercase);
            first.chain(signs).collect()
        })
        .collect();
    let word = if is_refusal { "or" } else { "and" };
    let whole = |comma: &str| match small.split_last() {
        Some((last, rest)) if !rest.is_empty() => {
            format!("{}{comma} {word} {last}", rest.join(", "))
        }
        _ => small.concat(),
    };
    if ["", ","].iter().any(|comma| text.contains(&whole(comma))) {
        return Vec::new();
    }
    let shows = |count: usize| {
        let left = small.len() - count;
        let more = match (is_refusal, left) {
            (false, _) => "more",
            (true, 1) => "other",
            (true, _) => "others",
        };
        text.contains(&format!(
            "{} {word} {left} {more}",
            small
                .iter()
                .take(count)
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        ))
    };
    let shown = (1..small.len()).rev().find(|count| shows(*count));
    (labels.iter())
        .skip(shown.unwrap_or(0))
        .map(|label| (*label).to_owned())
        .collect()
}

/// The permissions behind the options of an ordinary card, each with its option's id, or why it can't be signed.
///
/// An option that has a `grant` and isn't among them can't be read at all. **Such an option is never answered,** just like
/// one with a reason here. The others on the card can be.
pub fn choice_grants(card: &RawValue, place: &Place) -> Vec<(String, Result<ChoiceGrant, OnlyNo>)> {
    let Some(card) = Members::of(card) else {
        return Vec::new();
    };
    let text = |name| match card.json(name) {
        Ok(Some(Json::Text(text))) => Some(text),
        _ => None,
    };
    if text("kind").as_deref() != Some("consent") {
        return Vec::new();
    }
    let requester = text("requesterLabel").unwrap_or_default();
    let options = match card.json("options") {
        Ok(Some(Json::List(options))) => options,
        _ => return Vec::new(),
    };
    let mut all_ids = BTreeSet::new();
    let option_ids = options
        .iter()
        .filter_map(|option| option.member("id")?.text());
    if !option_ids.into_iter().all(|id| all_ids.insert(id)) {
        // Nobody knows which of two options with one id an answer means.
        return Vec::new();
    }
    let mut ids = Vec::new();
    let mut read = Vec::new();
    for option in &options {
        let Some((id, grant)) =
            (option.member("id").and_then(Json::text)).zip(option.member("grant"))
        else {
            continue;
        };
        ids.push(id.to_owned());
        read.push(behind_option(option, grant, &requester));
    }
    // One look at the names of all, so that two things with the same name are found wherever they stand.
    let good = (read.iter().flatten().cloned()).collect::<Vec<_>>();
    let mut all = finished(good, place).map(Vec::into_iter);
    let read = read.into_iter().map(|one| {
        one?;
        let next = all.as_mut().map_err(|why| *why)?.next();
        next.ok_or(OnlyNo::Unreadable("grant"))
    });
    ids.into_iter().zip(read).collect()
}

fn behind_option(option: &Json, grant: &Json, requester: &str) -> Result<(Entry, Served), OnlyNo> {
    if option.member("effect").and_then(Json::text) != Some("grant") {
        return Err(OnlyNo::Contradiction("effect"));
    }
    // What is allowed a single time needs no permission that lasts.
    if (option.member("once")).is_some_and(|once| *once != Json::Bool(false)) {
        return Err(OnlyNo::Contradiction("once"));
    }
    let grant = (grant.closed(&["record_b64url", "payload_b64url"], &["card", "signing"]))
        .ok_or(OnlyNo::Unreadable("grant"))?;
    let (entry, names) = entry(grant)?;
    let rows = entry.payload.rows();
    let is_for_one =
        (rows.iter().zip(rows.iter().skip(1))).all(|(one, next)| one.holder() == next.holder());
    if rows.len() > MAX_ROWS || !is_for_one {
        return Err(OnlyNo::Contradiction("rows"));
    }
    if requester != format!("reserved:{}", entry.payload.issuer()) {
        return Err(OnlyNo::Contradiction("requesterLabel"));
    }
    Ok((entry, names))
}

/// What the permissions behind an option and behind a tick have in common.
pub(crate) fn entry(grant: &Json) -> Result<(Entry, Served), OnlyNo> {
    let entry = Entry::read(grant)?;
    let names = Served::of_card(grant.member("card"));
    if entry.payload.decision() != Decision::Use {
        return Err(OnlyNo::Contradiction("decision"));
    }
    // Saved secrets and keys, bots and automations have cards of their own, which say more about them than this one can.
    if (entry.payload.rows().iter()).any(|row| allowed_on_ordinary_cards(row).is_err()) {
        return Err(OnlyNo::UnknownWord("rows"));
    }
    if entry.hides {
        return Err(OnlyNo::HiddenCharacters);
    }
    Ok((entry, names))
}

pub(crate) fn finished(
    entries: Vec<(Entry, Served)>,
    place: &Place,
) -> Result<Vec<ChoiceGrant>, OnlyNo> {
    let all = facts(&entries, place)?;
    let names = names_for_lines(&entries, place);
    let with_names = entries.into_iter().map(|(entry, _)| (entry, names.clone()));
    Ok(with_names
        .zip(all)
        .map(|(entry, permission)| ChoiceGrant::new(entry, permission))
        .collect())
}

/// What a section says that can have permissions behind its ticks.
struct Section {
    provider: Option<String>,
    ticked: usize,
}

/// The permissions behind these ticks: `reply` is the answer of `consent.picked_grants` for the `card` with these
/// `selections`, which have an entry for each section.
///
/// Empty if none of the ticks has one. Then the yes takes no signature. An error if anything in the reply isn't clear or doesn't
/// belong to these ticks. One yes signs all of them, so then there's none.
pub fn section_grants(
    reply: &RawValue,
    card: &RawValue,
    selections: &BTreeMap<String, Vec<String>>,
    place: &Place,
) -> Result<Vec<SectionGrant>, OnlyNo> {
    let unreadable = OnlyNo::Unreadable("grants");
    let reply = Json::read(reply).ok_or(unreadable)?;
    let card = Members::of(card).ok_or(OnlyNo::Unreadable("card"))?;
    let member = |name| card.json(name).ok().flatten();
    let digest = member("picksDigest");
    if digest.is_none() || reply.member("picksDigest") != digest.as_ref() {
        return Err(OnlyNo::Contradiction("picksDigest"));
    }
    let requester = member("requesterLabel");
    let requester = requester.as_ref().and_then(Json::text).unwrap_or_default();
    let sections = member("cardPicks")
        .and_then(|picks| sections(&picks, selections))
        .ok_or(OnlyNo::Unreadable("cardPicks"))?;

    let grants = (reply.member("grants").and_then(Json::list)).ok_or(unreadable)?;
    let (keys, entries) = behind_ticks(grants, &sections, |section, entry| {
        let issuer = entry.payload.issuer();
        let is_filer = requester == format!("reserved:{issuer}");
        let is_provider = requester == format!("reserved:{INSTALLS_FOR_OTHERS}")
            && section.provider.as_deref() == Some(issuer);
        (is_filer || is_provider)
            .then_some(())
            .ok_or(OnlyNo::Contradiction("requesterLabel"))
    })?;
    // Each tick stands for one holder. With more of them than ticks, somebody would get something whom nobody has chosen.
    for (key, section) in &sections {
        let mut holders = BTreeSet::new();
        for (its, (entry, _)) in keys.iter().zip(&entries) {
            if its == key {
                holders.extend((entry.payload.rows().iter()).map(|row| holder_of(row.row_key())));
            }
        }
        if holders.len() > section.ticked {
            return Err(OnlyNo::Contradiction("holder"));
        }
    }
    with_sections(keys, entries, place)
}

/// The keys of the sections, and for each the permission that stands there.
type BehindTicks = (Vec<String>, Vec<(Entry, Served)>);

/// The permissions in an answer for ticks, each beside the key of its section. A card and the review of an installation have them in
/// the same form, and only `belongs` differs: whether the permission may stand in that section.
pub(crate) fn behind_ticks<S>(
    grants: &[Json],
    sections: &BTreeMap<String, S>,
    belongs: impl Fn(&S, &Entry) -> Result<(), OnlyNo>,
) -> Result<BehindTicks, OnlyNo> {
    let unreadable = OnlyNo::Unreadable("grants");
    let mut keys = Vec::new();
    let mut entries: Vec<(Entry, Served)> = Vec::new();
    for grant in grants {
        let grant = grant
            .closed(
                &["section", "grant_id", "record_b64url", "payload_b64url"],
                &["card", "signing"],
            )
            .ok_or(unreadable)?;
        let key = (grant.member("section").and_then(Json::text)).ok_or(unreadable)?;
        let section = (sections.get(key)).ok_or(OnlyNo::Contradiction("section"))?;
        let (entry, names) = entry(grant)?;
        if grant.member("grant_id").and_then(Json::text) != Some(entry.facts.grant_id.as_str()) {
            return Err(OnlyNo::Contradiction("grant_id"));
        }
        belongs(section, &entry)?;
        let twice = (entries.iter()).any(|(there, _)| there.facts.grant_id == entry.facts.grant_id);
        let other_fleet =
            (entries.first()).is_some_and(|(first, _)| first.facts.fleet != entry.facts.fleet);
        if twice || other_fleet {
            return Err(OnlyNo::Contradiction("grants"));
        }
        keys.push(key.to_owned());
        entries.push((entry, names));
    }
    Ok((keys, entries))
}

/// Puts each permission beside the key of its section, and makes its sentences. A name is only looked up once for all of them.
pub(crate) fn with_sections(
    keys: Vec<String>,
    entries: Vec<(Entry, Served)>,
    place: &Place,
) -> Result<Vec<SectionGrant>, OnlyNo> {
    let grants = finished(entries, place)?;
    Ok((keys.into_iter().zip(grants))
        .map(|(section, grant)| SectionGrant { section, grant })
        .collect())
}

/// The first part of a row's key. The library writes a `|` inside of it in another way.
fn holder_of(row_key: &str) -> String {
    row_key.split('|').next().unwrap_or_default().to_owned()
}

/// The sections that sign, by their key. `None` if they can't be read.
fn sections(
    picks: &Json,
    selections: &BTreeMap<String, Vec<String>>,
) -> Option<BTreeMap<String, Section>> {
    let mut found = BTreeMap::new();
    for section in picks.member("sections")?.list()? {
        if section.member("signsGrants").and_then(Json::flag) != Some(true) {
            continue;
        }
        let key = section.member("key")?.text()?;
        let provider = section.member("providerModule").and_then(Json::text);
        let read = Section {
            provider: provider.map(str::to_owned),
            ticked: selections.get(key).map_or(0, Vec::len),
        };
        found.insert(key.to_owned(), read);
    }
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::left_out;

    #[test]
    fn what_a_long_sentence_leaves_out_is_named() {
        let labels = ["Read email", "Send email", "Delete email"];
        let none: [&str; 0] = [];
        let all = "Cedar may read email, send email and delete email with Gmail.";
        assert_eq!(left_out(all, &labels, false), none);
        assert_eq!(
            left_out("Cedar may read email with Gmail.", &labels[..1], false),
            none
        );
        let some = "Cedar may read email and 2 more with Gmail.";
        assert_eq!(
            left_out(some, &labels, false),
            ["Send email", "Delete email"]
        );
        let some = "Cedar may read email, send email and 1 more with Gmail.";
        assert_eq!(left_out(some, &labels, false), ["Delete email"]);
        let cut = "Cedar may read em… and 2 more with Gmail.";
        assert_eq!(left_out(cut, &labels, false), labels);
        let all = "No Fonso may read email, send email or delete email with Gmail.";
        assert_eq!(left_out(all, &labels, true), none);
        let some = "No Fonso may read email or 2 others with Gmail.";
        assert_eq!(
            left_out(some, &labels, true),
            ["Send email", "Delete email"]
        );
        let some = "No Fonso may read email, send email or 1 other with Gmail.";
        assert_eq!(left_out(some, &labels, true), ["Delete email"]);

        let labels = ["Read email", "Change things after asking you"];
        let all = "Cedar may read email, and change things after asking you, with Gmail.";
        assert_eq!(left_out(all, &labels, false), none);
        let all = "No Fonso may read email, or change things after asking you, with Gmail.";
        assert_eq!(left_out(all, &labels, true), none);
    }
}
