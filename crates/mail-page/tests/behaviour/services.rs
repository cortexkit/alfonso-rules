//! Pretend computers that share who has which address, as the real ones do. They answer in the form of the recorded answers, and they keep a
//! book of everything that was really committed.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

pub const MIRA: &str = "agent_0123456789abcdef";
pub const CEDAR: &str = "agent_1123456789abcdef";

/// 29 December 2026, 09:41 in UTC: when each computer has looked the last time.
pub const LOOKED: i64 = 1_798_537_260_000;

/// An address that some Fonso has.
#[derive(Clone, Debug)]
pub struct Assigned {
    pub id: String,
    pub revision: u64,
    pub agent: String,
    pub address: String,
    pub address_id: String,
    pub source: String,
    pub computer: String,
    pub rule: Value,
    pub pending: bool,
    /// The state that its computer reports.
    pub state: Value,
    pub gap: Option<String>,
    pub last_checked: Option<i64>,
}

/// An account on one computer.
#[derive(Clone, Debug)]
pub struct Account {
    pub computer: String,
    pub source: String,
    pub id: String,
    pub address: String,
    pub name: String,
    /// `None`: it can be assigned.
    pub reason: Option<String>,
    pub names: Vec<String>,
}

/// A review that was given out.
#[derive(Clone, Debug)]
pub struct Review {
    pub computer: String,
    pub agent: String,
    pub change: Value,
    pub address: String,
    pub limits: bool,
    pub is_wider: bool,
    expires: i64,
    is_used: bool,
    pub needs_presence: bool,
}

/// A commit that has arrived.
#[derive(Clone, Debug)]
pub struct Committed {
    pub request_id: String,
    pub change: Value,
    pub is_done: bool,
}

#[derive(Default)]
pub struct Services {
    pub assigned: Vec<Assigned>,
    pub accounts: Vec<Account>,
    /// Fonsos whose wider tools are limited.
    pub limited: BTreeSet<String>,
    /// Computers that haven't confirmed the limit of these Fonsos' wider tools yet, with the reason.
    pub waiting: Vec<(String, String)>,
    /// Computers that have no connection to the others.
    pub apart: BTreeSet<String>,
    /// How a source that can't list anything says so, by computer and source.
    pub closed: BTreeMap<(String, String), Value>,
    /// Sources that say of themselves that only a later version of them gives addresses to Fonsos, by computer and source.
    pub not_yet: BTreeSet<(String, String)>,
    pub reviews: BTreeMap<String, Review>,
    pub results: BTreeMap<(String, String), Value>,
    pub book: Vec<Committed>,
    pub count: u64,
    /// The person says no to the check.
    pub declines: bool,
    /// What a new assignment begins with.
    pub starts_pending: bool,
}

pub fn part_of(source: &str) -> &'static str {
    if source == "gmail" {
        "plexus"
    } else {
        "cerebellum"
    }
}

fn refuse(code: &str, detail: Value) -> Value {
    json!({"error": {"code": code, "message": "For developers.", "detail": detail}})
}

/// Whether every message that the new rule lets in was let in by the old one.
fn is_within(new: &Value, old: &Value) -> bool {
    let list = |rule: &Value| -> Option<BTreeSet<String>> {
        Some(
            rule["from"]
                .as_array()?
                .iter()
                .map(|one| one.as_str().unwrap().to_lowercase())
                .collect(),
        )
    };
    let from = match (list(new), list(old)) {
        (_, None) => true,
        (None, Some(_)) => false,
        (Some(new), Some(old)) => new.is_subset(&old),
    };
    let subject = match (
        new["subject_contains"].as_str(),
        old["subject_contains"].as_str(),
    ) {
        (_, None) => true,
        (None, Some(_)) => false,
        (Some(new), Some(old)) => new.to_lowercase().contains(&old.to_lowercase()),
    };
    from && subject
}

impl Services {
    fn next(&mut self) -> u64 {
        self.count += 1;
        self.count
    }

    /// Gives an address to a Fonso, as another device would.
    pub fn assign(&mut self, agent: &str, account: &Account, rule: Value) -> String {
        let id = format!("{:032x}", self.next());
        self.assigned
            .retain(|one| !one.address.eq_ignore_ascii_case(&account.address));
        self.assigned.push(Assigned {
            id: id.clone(),
            revision: 1,
            agent: agent.to_owned(),
            address: account.address.clone(),
            address_id: account.id.clone(),
            source: account.source.clone(),
            computer: account.computer.clone(),
            rule,
            pending: self.starts_pending,
            state: json!({"code": "ok"}),
            gap: None,
            last_checked: Some(LOOKED),
        });
        self.limited.insert(agent.to_owned());
        id
    }

    pub fn get(&mut self, address: &str) -> &mut Assigned {
        self.assigned
            .iter_mut()
            .find(|one| one.address == address)
            .unwrap()
    }

    /// Answers one request, as the computer with this key.
    pub fn answer(&mut self, computer: &str, body: &str, wall: i64) -> Value {
        let body: Value = serde_json::from_str(body).unwrap();
        let params = &body["params"];
        match body["method"].as_str().unwrap() {
            "mail.assignments_read" => self.read(computer, params["agent_id"].as_str()),
            "mail.prepare" => self.prepare(computer, params, wall),
            "mail.commit" => self.commit(computer, params, wall),
            "mail.result" => {
                let key = (
                    computer.to_owned(),
                    params["request_id"].as_str().unwrap().to_owned(),
                );
                self.results
                    .get(&key)
                    .cloned()
                    .unwrap_or_else(|| json!({"result": {"status": "unknown"}}))
            }
            method => panic!("{method} needs its part"),
        }
    }

    /// Answers one request to a source of mail.
    pub fn answer_source(&mut self, computer: &str, source: &str, body: &str) -> Value {
        let body: Value = serde_json::from_str(body).unwrap();
        let params = &body["params"];
        match body["method"].as_str().unwrap() {
            "mail.source_addresses" => self.list(computer, source),
            "mail.source_state" => {
                let Some(one) = self.find(params, "revision", computer) else {
                    return refuse("assignment_not_current", json!({}));
                };
                let mut result = json!({"assignment_id": one.id, "revision": one.revision.to_string(),
                    "last_checked_ms": one.last_checked, "next_check_ms": null, "state": one.state});
                if let Some(gap) = &one.gap {
                    result["gap"] = json!({"assignment_id": one.id, "revision": one.revision.to_string(),
                        "gap_id": gap, "from_ms": null, "to_ms": null});
                }
                json!({ "result": result })
            }
            "mail.gap_seen" => match self.find(params, "expected_revision", computer) {
                Some(one) if one.gap.as_deref() == params["gap_id"].as_str() => {
                    one.gap = None;
                    json!({"result": {"acknowledged": true}})
                }
                _ => refuse("changed_since_review", json!({})),
            },
            method => panic!("unexpected {method}"),
        }
    }

    fn find(&mut self, params: &Value, revision: &str, computer: &str) -> Option<&mut Assigned> {
        self.assigned.iter_mut().find(|one| {
            params["assignment_id"] == one.id
                && params[revision].as_str() == Some(one.revision.to_string().as_str())
                && one.computer == computer
        })
    }

    fn read(&self, computer: &str, agent: Option<&str>) -> Value {
        let row = |one: &Assigned| {
            let mut row = json!({"agent_id": one.agent, "assignment_id": one.id, "revision": one.revision.to_string(),
                "address": one.address, "normalized_address": one.address.to_lowercase(), "address_id": one.address_id,
                "source": one.source, "computer_id": one.computer, "module_id": part_of(&one.source),
                "rule": one.rule, "state": if one.pending { "pending" } else { "active" }});
            if one.pending {
                row["waiting"] = self.waiting();
            }
            row
        };
        let rows: Vec<Value> = self
            .assigned
            .iter()
            .filter(|one| agent.is_none_or(|agent| one.agent == agent))
            .map(row)
            .collect();
        let state = if self.apart.contains(computer) {
            "offline"
        } else {
            "current"
        };
        let mut result = json!({"sync_state": state, "log_position": self.count.to_string(), "assignments": rows});
        if let Some(agent) = agent {
            let is_limited = self.limited.contains(agent);
            result["agent_id"] = json!(agent);
            result["limit"] = json!({"restricted": is_limited, "restriction_revision": u8::from(is_limited).to_string(),
                "active": [], "waiting": if is_limited { self.waiting() } else { json!([]) }});
        }
        json!({ "result": result })
    }

    fn waiting(&self) -> Value {
        self.waiting
            .iter()
            .map(|(computer, reason)| json!({"computer_id": computer, "reason": reason}))
            .collect()
    }

    fn list(&self, computer: &str, source: &str) -> Value {
        let key = (computer.to_owned(), source.to_owned());
        if let Some(reason) = self.closed.get(&key) {
            return refuse("source_unavailable", reason.clone());
        }
        let rows: Vec<Value> = self
            .accounts
            .iter()
            .filter(|one| one.computer == computer && one.source == source)
            .map(|one| {
                let mut row = json!({"address_id": one.id, "address": one.address, "account_name": one.name,
                    "can_assign": one.reason.is_none()});
                if let Some(reason) = &one.reason {
                    row["reason"] = json!(reason);
                }
                if !one.names.is_empty() {
                    row["account_names"] = json!(one.names);
                    row["count"] = json!(one.names.len());
                }
                row
            })
            .collect();
        let mut result = json!({"source": source, "addresses": rows});
        if self.not_yet.contains(&key) {
            result["not_yet"] = json!(true);
        }
        json!({ "result": result })
    }

    /// Why a change can't be made as things are now.
    fn stale(&self, agent: &str, change: &Value) -> Option<Value> {
        let changed = || Some(refuse("changed_since_review", json!({})));
        let held = self
            .assigned
            .iter()
            .find(|one| change["assignment_id"] == one.id);
        if change["kind"] == "assign" {
            let account = self.accounts.iter().find(|one| {
                change["address_id"] == one.id.as_str()
                    && change["computer_id"] == one.computer.as_str()
                    && change["source"] == one.source.as_str()
            });
            let Some(account) = account.filter(|one| one.reason.is_none()) else {
                return changed();
            };
            return self
                .assigned
                .iter()
                .find(|one| one.address.eq_ignore_ascii_case(&account.address))
                .map(|one| refuse("address_taken", json!({"agent_id": one.agent, "assignment_id": one.id, "revision": one.revision.to_string()})));
        }
        let Some(held) = held else { return changed() };
        let is_same =
            change["expected_revision"].as_str() == Some(held.revision.to_string().as_str());
        let owner = if change["kind"] == "move" {
            change["expected_owner"].as_str().unwrap()
        } else {
            agent
        };
        (!is_same || held.agent != owner).then(changed).flatten()
    }

    fn prepare(&mut self, computer: &str, params: &Value, wall: i64) -> Value {
        if self.apart.contains(computer) {
            return refuse("computer_unreachable", json!({"retryable": true}));
        }
        let agent = params["agent_id"].as_str().unwrap();
        let change = &params["change"];
        if let Some(refusal) = self.stale(agent, change) {
            return refusal;
        }
        let kind = change["kind"].as_str().unwrap();
        let held = self
            .assigned
            .iter()
            .find(|one| change["assignment_id"] == one.id)
            .cloned();
        let is_new = matches!(kind, "assign" | "move");
        let direction = match (&held, kind) {
            (Some(held), "edit") if is_within(&change["rule"], &held.rule) => "narrower",
            (_, "edit") => "wider",
            _ => "none",
        };
        let limits = is_new && !self.limited.contains(agent);
        let needs_presence = is_new || direction == "wider";
        let id = format!("review-{}", self.next());
        let address = match &held {
            Some(held) => held.address.clone(),
            None => self
                .accounts
                .iter()
                .find(|one| change["address_id"] == one.id.as_str())
                .unwrap()
                .address
                .clone(),
        };
        self.reviews.insert(
            id.clone(),
            Review {
                computer: computer.to_owned(),
                agent: agent.to_owned(),
                change: change.clone(),
                address: address.clone(),
                limits,
                is_wider: direction == "wider",
                expires: wall + 300_000,
                is_used: false,
                needs_presence,
            },
        );
        let tools = |source: &str| json!({"source": source, "module_id": part_of(source), "computer_id": computer});
        let mut result = json!({"review_id": id, "digest": format!("digest of {id}"), "expires_at_ms": wall + 300_000,
            "agent_id": agent, "change": change, "change_kind": kind, "needs_presence": needs_presence,
            "rule_change": direction, "waiting": [],
            "limits_now": if limits { json!([tools("gmail"), tools("apple_mail")]) } else { json!([]) }});
        if kind != "unassign" {
            result["address"] = json!(address);
        }
        if let Some(held) = held.filter(|_| kind == "move") {
            result["previous"] = json!({"agent_id": held.agent, "assignment_id": held.id, "revision": held.revision.to_string()});
        }
        json!({ "result": result })
    }

    fn commit(&mut self, computer: &str, params: &Value, wall: i64) -> Value {
        let text = |name: &str| params[name].as_str().unwrap().to_owned();
        let (review_id, request_id) = (text("review_id"), text("request_id"));
        let key = (computer.to_owned(), request_id.clone());
        let review = self.reviews.get(&review_id).cloned();
        let refusal = match &review {
            None => Some(refuse("review_ended", json!({}))),
            Some(review) if review.computer != computer || review.is_used => {
                Some(refuse("review_ended", json!({})))
            }
            Some(review) if wall >= review.expires => Some(refuse("review_ended", json!({}))),
            Some(review) if review.needs_presence && self.declines => Some(
                json!({"error": {"code": "not_verified", "message": "", "cause": "operator_declined", "detail": {"reason": "person"}}}),
            ),
            Some(review) => self.stale(&review.agent, &review.change),
        };
        assert_eq!(text("digest"), format!("digest of {review_id}"));
        let Some(review) = review else {
            panic!("a commit without a review");
        };
        self.book.push(Committed {
            request_id,
            change: review.change.clone(),
            is_done: refusal.is_none(),
        });
        if let Some(refusal) = refusal {
            self.results.insert(
                key,
                json!({"result": {"status": "not_done", "code": refusal["error"]["code"]}}),
            );
            return refusal;
        }
        if let Some(review) = self.reviews.get_mut(&review_id) {
            review.is_used = true;
        }
        let (id, revision, state) = self.apply(&review.agent, &review.change);
        let done = json!({"result": {"status": "done", "change_kind": review.change["kind"], "assignment_id": id,
            "revision": revision.to_string(), "restriction_revision": "1", "state": state}});
        self.results.insert(key, done.clone());
        done
    }

    fn apply(&mut self, agent: &str, change: &Value) -> (String, u64, &'static str) {
        let id = change["assignment_id"].as_str().unwrap_or_default();
        match change["kind"].as_str().unwrap() {
            "assign" | "move" => {
                let account = self
                    .accounts
                    .iter()
                    .find(|one| {
                        change["address_id"] == one.id.as_str()
                            && change["computer_id"] == one.computer.as_str()
                    })
                    .unwrap()
                    .clone();
                let id = self.assign(agent, &account, change["rule"].clone());
                (id, 1, "active")
            }
            "edit" => {
                let held = self.assigned.iter_mut().find(|one| one.id == id).unwrap();
                held.rule = change["rule"].clone();
                held.revision += 1;
                held.gap = None;
                (id.to_owned(), held.revision, "active")
            }
            "unassign" => {
                let at = self.assigned.iter().position(|one| one.id == id).unwrap();
                let held = self.assigned.remove(at);
                (held.id, held.revision + 1, "removed")
            }
            kind => panic!("unexpected {kind}"),
        }
    }
}
