//! The card of permissions: one to say yes or no to, one with a choice of how long, or several that are allowed together.

use cingulate_grant::Holder as SignedHolder;
use cingulate_statements::{Duration, StatementSet};

use crate::{
    card::{Choice, Expected, Facts, Frame, Lasts, Offer, OnlyNo, Place, Reach, Reading, What},
    checks::MAX_THINGS,
    entry::{Entry, Served, facts},
    hidden::hides,
    hour::{self, Hour},
    json::{Json, has_twice},
    permission::{Holder, Permission, SubjectKind, VaultRequest},
    statement,
    vault::{self, PART, Shown},
};

const HOUR_MS: i64 = 60 * 60 * 1_000;

pub(crate) fn read(mut frame: Frame<'_>, place: &Place) -> Reading {
    let grant = match frame.members.json("grant") {
        Ok(Some(grant)) => grant,
        _ => {
            frame.only_no.push(OnlyNo::Unreadable("grant"));
            return frame.finish(None, Vec::new(), None);
        }
    };
    if grant.member("records").is_some() {
        return match several(&mut frame, &grant, place) {
            Ok((permissions, offer)) => {
                match permissions.first() {
                    Some(first) => check_filer(&mut frame, &first.issuer),
                    None => frame.only_no.push(OnlyNo::Unreadable("records")),
                }
                frame.finish(Some(Facts::Permissions(permissions)), vec![offer], None)
            }
            Err(why) => {
                frame.only_no.push(why);
                frame.finish(None, Vec::new(), None)
            }
        };
    }
    let read = if grant.member("alternatives").is_some() {
        alternatives(&mut frame, &grant, place)
    } else {
        single(&mut frame, &grant, place)
    };
    match read {
        Ok((permission, offers)) => {
            check_filer(&mut frame, &permission.issuer);
            frame.finish(Some(Facts::Permission(permission)), offers, None)
        }
        Err(why) => {
            frame.only_no.push(why);
            frame.finish(None, Vec::new(), None)
        }
    }
}

/// The services that may ask for a permission by itself: the vault, Service Connections, and Browser and Computer Use.
const MAY_ASK: [&str; 3] = ["claustrum", "plexus", "cerebellum"];

/// Whether the card comes from the service that guards the thing, and is the kind of card that Approvals makes of its request.
///
/// Approvals looks at that before it takes the card in. The phone looks once more, because a yes counts on all computers: what
/// one service wants for another may only be declined.
fn check_filer(frame: &mut Frame<'_>, issuer: &str) {
    let text = |name| frame.members.json(name).ok().flatten();
    let is =
        |name, expected: &str| text(name).is_some_and(|value: Json| value.text() == Some(expected));
    let target = text("target");
    let kind = (target.as_ref()).and_then(|target| target.member("kind")?.text());
    let mut wrong = Vec::new();
    if !MAY_ASK.contains(&issuer) {
        wrong.push(OnlyNo::UnknownWord("issuer"));
    }
    if !is("requesterLabel", &format!("reserved:{issuer}")) {
        wrong.push(OnlyNo::Contradiction("requesterLabel"));
    }
    if kind != Some("grant") {
        wrong.push(OnlyNo::Contradiction("target"));
    }
    // Whoever does nothing has said no.
    if !is("default", "decline") {
        wrong.push(OnlyNo::Choices);
    }
    frame.only_no.extend(wrong);
}

type Read = Result<(Permission, Vec<Offer>), OnlyNo>;

/// The members that each permission on such a card has. The drawn one is there only for its names.
fn entry(body: &Json) -> Result<(Entry, Served), OnlyNo> {
    let body = (body.closed(&["record_b64url", "payload_b64url"], &["card"]))
        .ok_or(OnlyNo::Unreadable("grant"))?;
    let entry = Entry::read(body)?;
    Ok((entry, Served::of_card(body.member("card"))))
}

fn single(frame: &mut Frame<'_>, grant: &Json, place: &Place) -> Read {
    let entries = [entry(grant)?];
    let permission = facts(&entries, place)?.pop();
    let permission = permission.ok_or(OnlyNo::Unreadable("payload"))?;
    let [(entry, _)] = entries;
    note_hidden(frame, [&entry]);
    frame.check_options(&[
        Expected::new("approve", "grant"),
        Expected::new("decline", "decline"),
    ]);
    let lasts = length(&entry);
    let offer = Offer {
        option: "approve".to_owned(),
        choice: Choice {
            id: "approve".to_owned(),
            lasts: Some(lasts),
            workers: None,
            reach: Reach::ListedComputers,
            reaches_far: lasts == Lasts::UntilRevoked,
            grant_id: None,
        },
        what: What::Single(entry),
    };
    Ok((permission, vec![offer]))
}

fn length(entry: &Entry) -> Lasts {
    match entry.facts.ends_at_ms {
        Some(ends_at_ms) => Lasts::Until { ends_at_ms },
        None => Lasts::UntilRevoked,
    }
}

/// Several permissions with one yes for all. One that can't be read takes all with it: the yes would be for that one, too.
///
/// Approvals files such a card only if one module, for example the vault, has made all the permissions, if a yes does the same
/// for each, and if none is there twice. A card that isn't so comes from somewhere else.
fn several(
    frame: &mut Frame<'_>,
    grant: &Json,
    place: &Place,
) -> Result<(Vec<Permission>, Offer), OnlyNo> {
    let unreadable = OnlyNo::Unreadable("grant");
    let grant = grant.closed(&["records"], &[]).ok_or(unreadable)?;
    let bodies = (grant.member("records").and_then(Json::list))
        .filter(|bodies| bodies.len() >= 2)
        .ok_or(unreadable)?;
    // Before each of them is read, because the computer says how many there are.
    if bodies.len() > MAX_THINGS {
        return Err(OnlyNo::TooManyThings(bodies.len()));
    }
    let entries: Vec<_> = bodies.iter().map(entry).collect::<Result<_, _>>()?;
    let shared = |(entry, _): &(Entry, Served)| {
        let payload = &entry.payload;
        let issuer = payload.issuer().to_owned();
        (issuer, payload.decision(), entry.facts.fleet.clone())
    };
    let mut ids: Vec<&str> = (entries.iter())
        .map(|(entry, _)| entry.facts.grant_id.as_str())
        .collect();
    ids.sort_unstable();
    let are_alike =
        (entries.iter().zip(entries.iter().skip(1))).all(|(one, next)| shared(one) == shared(next));
    if !are_alike || has_twice(&ids) {
        return Err(OnlyNo::Contradiction("records"));
    }
    let permissions = facts(&entries, place)?;
    note_hidden(frame, entries.iter().map(|(entry, _)| entry));
    frame.check_options(&[
        Expected::new("approve", "grant"),
        Expected::new("decline", "decline"),
    ]);
    let entries: Vec<Entry> = entries.into_iter().map(|(entry, _)| entry).collect();
    let first = entries
        .first()
        .map(length)
        .ok_or(OnlyNo::Unreadable("records"))?;
    let offer = Offer {
        option: "approve".to_owned(),
        choice: Choice {
            id: "approve".to_owned(),
            lasts: entries
                .iter()
                .all(|one| length(one) == first)
                .then_some(first),
            workers: None,
            reach: Reach::ListedComputers,
            reaches_far: entries.iter().any(|one| length(one) == Lasts::UntilRevoked),
            grant_id: None,
        },
        what: What::Each(entries),
    };
    Ok((permissions, offer))
}

fn note_hidden<'a>(frame: &mut Frame<'_>, entries: impl IntoIterator<Item = &'a Entry>) {
    if entries.into_iter().any(|entry| entry.hides) {
        note_hidden_characters(frame);
    }
}

fn note_hidden_characters(frame: &mut Frame<'_>) {
    if !frame.only_no.contains(&OnlyNo::HiddenCharacters) {
        frame.only_no.push(OnlyNo::HiddenCharacters);
    }
}

/// One permission in up to three lengths, and perhaps those that only the vault itself gives.
///
/// The page shows the thing once for all choices. So they have to agree in everything but the length, the times, the ids and
/// whether workers may, too.
fn alternatives(frame: &mut Frame<'_>, grant: &Json, place: &Place) -> Read {
    let unreadable = OnlyNo::Unreadable("grant");
    let grant = grant
        .closed(
            &["alternatives"],
            &["local_choices", "local_statement_b64url", hour::PART],
        )
        .ok_or(unreadable)?;
    let bodies = grant
        .member("alternatives")
        .and_then(Json::list)
        .ok_or(unreadable)?;
    if !(1..=3).contains(&bodies.len()) {
        return Err(unreadable);
    }
    let entries: Vec<_> = bodies.iter().map(entry).collect::<Result<_, _>>()?;
    let all = facts(&entries, place)?;

    note_hidden(frame, entries.iter().map(|(entry, _)| entry));

    let mut shared: Option<Permission> = None;
    let mut records = Vec::new();
    let mut offers = Vec::new();
    for ((entry, _), mut permission) in entries.iter().zip(all) {
        let workers = take_workers(&mut permission).ok_or(OnlyNo::Contradiction("holder"))?;
        let mut own = std::mem::take(&mut permission.records);
        let same = shared.get_or_insert_with(|| permission.clone()) == &permission;
        let fleet = |record: Option<&crate::Record>| record.map(|record| record.fleet.clone());
        if !same || (!records.is_empty() && fleet(records.first()) != fleet(own.first())) {
            return Err(OnlyNo::Contradiction("alternatives"));
        }
        records.append(&mut own);
        let record = &entry.facts;
        let lasts = match record.ends_at_ms {
            None => Lasts::UntilRevoked,
            Some(ends_at_ms) if ends_at_ms == record.issued_at_ms.saturating_add(HOUR_MS) => {
                Lasts::Hour { ends_at_ms }
            }
            Some(_) => return Err(OnlyNo::Contradiction("expires_at_ms")),
        };
        let option = format!("grant:{}", record.grant_id);
        offers.push(Offer {
            option: option.clone(),
            choice: Choice {
                id: option,
                lasts: Some(lasts),
                workers: Some(workers),
                reach: Reach::ListedComputers,
                reaches_far: workers || lasts == Lasts::UntilRevoked,
                grant_id: Some(record.grant_id.clone()),
            },
            what: What::Chosen(entry.clone()),
        });
    }
    let made_from: Vec<Entry> = entries.iter().map(|(entry, _)| entry.clone()).collect();
    let hour = Hour::read(grant, &made_from)?;

    // Two choices that say the same would leave the person to guess.
    let rank = |offer: &Offer| {
        let revoked = offer.choice.lasts == Some(Lasts::UntilRevoked);
        (revoked, offer.choice.workers)
    };
    offers.sort_by_key(rank);
    let ranks: Vec<_> = offers.iter().map(rank).collect();
    let mut ids: Vec<&str> = offers
        .iter()
        .map(|offer| offer.choice.id.as_str())
        .collect();
    ids.sort_unstable();
    if has_twice(&ranks) || has_twice(&ids) {
        return Err(OnlyNo::Contradiction("alternatives"));
    }

    let mut permission = shared.ok_or(unreadable)?;
    let mut all_offers = Vec::new();
    if let Some((request, durations, set)) = local(grant, &entries)? {
        let made_at_ms = (records.iter())
            .map(|record| record.issued_at_ms)
            .max()
            .unwrap_or(0);
        for duration in durations {
            all_offers.push(Offer {
                option: duration.as_str().to_owned(),
                choice: Choice {
                    id: duration.as_str().to_owned(),
                    lasts: statement::lasts(duration),
                    workers: Some(false),
                    reach: Reach::OnlyVault {
                        vault: request.vault.clone(),
                    },
                    reaches_far: false,
                    grant_id: None,
                },
                what: What::Vault {
                    set: set.clone(),
                    duration,
                    made_at_ms,
                },
            });
        }
        let request_json = (set.statements().first()).and_then(|its| Json::parse(its.bytes()));
        if request_json.is_none_or(|request| hides(&request)) {
            note_hidden_characters(frame);
        }
        permission.request = Some(request);
    }
    all_offers.append(&mut offers);
    // A person reads them from the shortest to the longest.
    if let Some(hour) = hour {
        let is_once = |offer: &Offer| offer.choice.lasts == Some(Lasts::Once);
        let at = usize::from(all_offers.first().is_some_and(is_once));
        all_offers.insert(at, hour.offer());
    }
    permission.records = records;

    let mut expected: Vec<Expected> = (all_offers.iter())
        .map(|Offer { choice, .. }| {
            let mut option = Expected::new(choice.id.as_str(), "grant");
            if let Some(grant_id) = &choice.grant_id {
                let duration = match choice.lasts {
                    Some(Lasts::UntilRevoked) => "lasting",
                    _ => "hour",
                };
                option.more = vec![
                    ("grant_id", Json::Text(grant_id.clone())),
                    ("duration", Json::Text(duration.to_owned())),
                    ("workers", Json::Bool(choice.workers == Some(true))),
                ];
            }
            option
        })
        .collect();
    expected.push(Expected::new("decline", "decline"));
    frame.check_options(&expected);
    Ok((permission, all_offers))
}

/// Takes what each row says about workers out of the shared facts, because the choices say it. `None` unless each row is
/// about the same Fonso, a saved secret and the same workers.
fn take_workers(permission: &mut Permission) -> Option<bool> {
    let mut found: Option<(String, bool)> = None;
    for row in &mut permission.rows {
        if row.subject.kind != SubjectKind::Secret {
            return None;
        }
        let Holder::Fonso { name, workers } = &mut row.holder else {
            return None;
        };
        let this = (name.id.clone(), workers.take()?);
        if found.get_or_insert_with(|| this.clone()) != &this {
            return None;
        }
    }
    found.map(|(_, workers)| workers)
}

type Local = Option<(VaultRequest, Vec<Duration>, StatementSet)>;

/// The lengths that the vault gives by itself, if the card offers any: once and a day, each from the yes on.
fn local(grant: &Json, entries: &[(Entry, Served)]) -> Result<Local, OnlyNo> {
    let (choices, statement) = match (grant.member("local_choices"), grant.member(PART)) {
        (None, None) => return Ok(None),
        (Some(choices), Some(statement)) => (choices, statement),
        _ => return Err(OnlyNo::Contradiction("local_choices")),
    };
    let named: Option<Vec<Duration>> = (choices.list().unwrap_or_default().iter())
        .map(|word| vault::length(word.text()?))
        .collect();
    let named = named.ok_or(OnlyNo::Unreadable("local_choices"))?;
    // The narrowest first, whatever the card's order is.
    let durations: Vec<Duration> = vault::LENGTHS
        .into_iter()
        .filter(|duration| named.contains(duration))
        .collect();
    if durations.is_empty() || durations.len() != named.len() {
        return Err(OnlyNo::Unreadable("local_choices"));
    }
    let encoded = statement.text().ok_or(OnlyNo::Unreadable(PART))?;
    // The request names one secret. A card with several can't mean them all.
    let Some((entry, _)) = entries.first() else {
        return Err(OnlyNo::Contradiction(PART));
    };
    let [row] = entry.payload.rows() else {
        return Err(OnlyNo::Contradiction(PART));
    };
    let (SignedHolder::Agent { agent_id, .. }, Some(goes_to)) =
        (row.holder(), &row.subject().destination)
    else {
        return Err(OnlyNo::Contradiction(PART));
    };
    let shown = Shown {
        agent_id,
        secret: &row.subject().id,
        goes_to,
        signs_in: entry.payload.requires_sign_in_feature(),
    };
    let (set, request) = vault::read(encoded, &shown)?;
    let offered = set.statements().first().map(|its| its.durations());
    if !(durations.iter()).all(|duration| offered.is_some_and(|its| its.contains(duration))) {
        return Err(OnlyNo::Contradiction("local_choices"));
    }
    Ok(Some((request, durations, set)))
}
