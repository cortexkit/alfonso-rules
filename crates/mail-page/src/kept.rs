//! What is stored between two starts: the addresses that the Fonso has, and nothing else. The list to pick from names mailboxes that no Fonso
//! ever gets, so it's forgotten with its page.

use sentences::Millis;
use serde::{Deserialize, Serialize};

use crate::{
    Private,
    facts::{
        Assignments, Limit, Mailbox, Names, Revision, Rule, SavedAssignment, Source, Waiting,
        WaitingFor,
    },
};

const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Record {
    v: u32,
    fonso: String,
    at: Millis,
    limited: bool,
    limit_revision: String,
    waiting: Vec<(String, WaitingFor)>,
    rows: Vec<Row>,
}

#[derive(Serialize, Deserialize)]
struct Row {
    key: Revision,
    address: Private,
    source: Source,
    computer: String,
    rule: Rule,
    pending: bool,
}

pub(crate) fn write(fonso: &str, all: &Assignments, at: Millis) -> Option<String> {
    let record = Record {
        v: VERSION,
        fonso: fonso.to_owned(),
        at,
        limited: all.limit.active,
        limit_revision: all.limit.revision.clone(),
        waiting: all
            .limit
            .waiting
            .iter()
            .map(|one| (one.computer.id.clone(), one.for_what))
            .collect(),
        rows: all
            .rows
            .iter()
            .map(|row| Row {
                key: row.key.clone(),
                address: row.mailbox.address.clone(),
                source: row.mailbox.source,
                computer: row.mailbox.computer.id.clone(),
                rule: row.rule.clone(),
                pending: row.pending,
            })
            .collect(),
    };
    serde_json::to_string(&record).ok()
}

/// What was stored and when it was read. `None` for anything that this version hasn't written for this Fonso.
pub(crate) fn read(text: &str, fonso: &str, names: &impl Names) -> Option<(Assignments, Millis)> {
    let record: Record = serde_json::from_str(text).ok()?;
    (record.v == VERSION && record.fonso == fonso).then_some(())?;
    let all = Assignments {
        rows: record
            .rows
            .into_iter()
            .map(|row| SavedAssignment {
                key: row.key,
                mailbox: Mailbox {
                    address: row.address,
                    source: row.source,
                    computer: names.computer(&row.computer),
                },
                rule: row.rule,
                pending: row.pending,
            })
            .collect(),
        limit: Limit {
            active: record.limited,
            revision: record.limit_revision,
            waiting: record
                .waiting
                .into_iter()
                .map(|(computer, for_what)| Waiting {
                    computer: names.computer(&computer),
                    for_what,
                })
                .collect(),
        },
    };
    Some((all, record.at))
}
