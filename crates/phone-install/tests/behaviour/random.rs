//! Everything at once: computers that change, forget, replace and lose things at any moment, a person who closes, comes back and taps
//! twice, and an app that ends after any write.
//!
//! After every step: nothing was installed whose digest wasn't on the page, whole, when the person said yes; at most one request for
//! one yes; and no "installed" that no computer has said. Once everything is quiet, the page says what is true on the computer.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use phone_install::{
    Action, Age, ApplyId, AskId, Asked, Call, Ended, Event, Failure, Install, Line, Millis,
    NoCheck, NoYes, NotHere, Now, Page, Pale, RecordText, Refusal, Reply, RowsId, SignEnd, SignId,
    SignedLine, SigningHere, State, TicksAllow, Version, Yes,
};
use sha2::{Digest, Sha256};

use crate::offers::*;
use crate::signing_computer::{Trusts, taken};
use crate::support::*;

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// What can be tapped, with the review that a computer makes of it.
const ACCESS: usize = 4;
static TEMPLATES: LazyLock<[Value; 5]> = LazyLock::new(|| {
    [
        review("plain-skill.json", "phone-prepare-skill"),
        review("sections.json", "phone-install-with-picks"),
        review(
            "plugin-update-picks-preselected.json",
            "phone-plugin-update-picks-preselected-one_of_three-prepare",
        ),
        review(
            "plugin-picks-packages.json",
            "phone-three-new-split-prepare",
        ),
        crate::access::recorded_review(),
    ]
});

/// The review of several plugins for an app that understands one question for them all.
static SHARED: LazyLock<Value> =
    LazyLock::new(|| review("plugin-picks-packages.json", "phone-three-new-prepare"));

/// The program of the one flow, a bit longer than a piece.
fn program(release: u32) -> String {
    format!("release({release});\n").repeat(1_500)
}

#[derive(Clone, Debug, PartialEq)]
enum Attempt {
    Pending,
    Applied,
    Refused(String),
}

#[derive(Clone)]
struct Made {
    /// The number of the package in the templates.
    package: usize,
    release: u32,
    /// It has one question for several plugins.
    is_shared: bool,
    body: Value,
    /// The same with what the computer has behind the ticks now. That can be something else than what it had when it made the review.
    behind: Value,
    /// Everybody there takes one signature for several permissions.
    takes_a_list: bool,
    ends: Millis,
    replaced_by: Option<String>,
}

/// A computer, as far as reviews are concerned.
#[derive(Default)]
struct Server {
    made: BTreeMap<String, Made>,
    /// What becomes of each request, by its key, with the review and the choices that it names.
    attempts: BTreeMap<String, (Value, Attempt)>,
    /// How often each package was changed.
    releases: [u32; 5],
    count: u32,
    name: &'static str,
    /// It's from before there was a list of what an app understands.
    is_old: bool,
}

fn no_such(code: &str) -> Reply {
    refused(code, &Value::Null)
}

impl Server {
    fn make(&mut self, package: usize, accepts: bool, now: Millis) -> String {
        self.count += 1;
        let id = format!("{} {}", self.name, self.count);
        let release = self.releases[package];
        let is_shared = package == 3 && accepts && !self.is_old;
        let mut body = match is_shared {
            true => SHARED.clone(),
            false => TEMPLATES[package].clone(),
        };
        body["packages"][0]["summary"] = json!(format!("release {release}"));
        if package == 1 {
            let program = program(release);
            for place in ["/sources/0", "/sections/0/facts/0/flow/source"] {
                let source = body.pointer_mut(place).expect("a source");
                source["bytes"] = json!(program.len());
                source["sha256"] = json!(sha(program.as_bytes()));
            }
        }
        body["review_digest"] = json!(sha(format!("{package} {release} {is_shared}").as_bytes()));
        body["review_id"] = json!(id);
        body["expires_at_ms"] = json!(now + 10 * MINUTE);
        // Some plugins are from a service that knows nothing of permissions for several computers.
        if accepts && !self.is_old && matches!(package, 2 | 3) && !self.count.is_multiple_of(4) {
            let is_short = self.count.is_multiple_of(5);
            let until = now + if is_short { 2 * MINUTE } else { 10 * MINUTE };
            promises(&mut body, 1 + self.count as usize % 3, "first", now, until);
        }
        let made = Made {
            package,
            release,
            is_shared,
            behind: body.clone(),
            takes_a_list: !self.count.is_multiple_of(7),
            body,
            ends: now + 10 * MINUTE,
            replaced_by: None,
        };
        self.made.insert(id.clone(), made);
        id
    }

    /// Why nothing can be done with this review any more.
    fn is_over(&self, id: &str, now: Millis) -> Option<Reply> {
        let Some(made) = self.made.get(id) else {
            return Some(no_such("review_unknown"));
        };
        if let Some(next) = &made.replaced_by {
            return Some(refused("review_replaced", &json!({ "review_id": next })));
        }
        (now >= made.ends).then(|| no_such("review_expired"))
    }

    fn is_pending(&self, id: &str) -> bool {
        let mut attempts = self.attempts.values();
        attempts.any(|(its, state)| its["review_id"] == id && *state == Attempt::Pending)
    }

    fn answers(&mut self, call: &Call, now: Millis) -> Reply {
        let params: Value = serde_json::from_str(&call.params).expect("JSON");
        let id = params["review_id"].as_str().unwrap_or_default().to_owned();
        let accepts = params.get("accepts").is_some();
        match call.operation {
            _ if self.is_old && accepts => no_such("invalid_params"),
            "catalog.review_prepare" => {
                let replaces = params["replaces"].as_str();
                if let Some(old) = replaces {
                    if self.is_pending(old) {
                        return no_such("review_applying");
                    }
                    if let Some(reply) = self.is_over(old, now) {
                        return reply;
                    }
                }
                let wished = &params["change"];
                let package = TEMPLATES.iter().position(|one| one["change"] == *wished);
                let new = self.make(package.expect("one of these"), accepts, now);
                if let Some(old) = replaces.and_then(|old| self.made.get_mut(old)) {
                    old.replaced_by = Some(new.clone());
                }
                answer(&self.made[&new].body)
            }
            "catalog.review_get" => {
                let made = self.made.get(&id);
                match self.is_over(&id, now) {
                    Some(reply) => reply,
                    None if made.is_some_and(|made| made.is_shared) && !accepts => {
                        let feature = json!({"feature": "picks.packages"});
                        refused("review_requires_newer_app", &feature)
                    }
                    None => answer(&self.made[&id].body),
                }
            }
            "catalog.review_status" => {
                let key = params["request_key"].as_str().expect("a key");
                answer(&match self.attempts.get(key).map(|(_, state)| state) {
                    None => json!({"state": "unknown"}),
                    Some(Attempt::Pending) => json!({"state": "pending"}),
                    Some(Attempt::Applied) => json!({"state": "applied", "generation": 3}),
                    Some(Attempt::Refused(code)) => json!({"state": "refused", "code": code}),
                })
            }
            "catalog.review_source" => {
                if let Some(reply) = self.is_over(&id, now) {
                    return reply;
                }
                let made = &self.made[&id];
                if made.release != self.releases[made.package] {
                    return no_such("source_mismatch");
                }
                let program = program(made.release);
                let offset = params["offset"].as_u64().expect("a number") as usize;
                let end = (offset + 16_384).min(program.len());
                answer(&json!({
                    "bytes": STANDARD.encode(&program[offset..end]), "expires_at_ms": made.ends,
                    "language": made.body["sources"][0]["language"], "offset": offset,
                    "sha256": sha(program.as_bytes()), "total": program.len(),
                }))
            }
            "catalog.review_picked_grants" => {
                if let Some(reply) = self.is_over(&id, now) {
                    return reply;
                }
                let made = &self.made[&id];
                assert_eq!(params["review_digest"], made.body["review_digest"]);
                let chosen = &params["selections"];
                answer(&answer_for_ticks(&made.behind, chosen, made.takes_a_list))
            }
            other => panic!("{other}"),
        }
    }

    /// A request arrives. `None` if the person is asked now.
    fn takes(&mut self, params: &Value, now: Millis) -> Option<Reply> {
        let key = params["request_key"].as_str().expect("a key").to_owned();
        let id = params["review_id"].as_str().expect("an id").to_owned();
        if let Some((its, state)) = self.attempts.get(&key) {
            assert_eq!(its, params, "the same name for another request");
            return Some(match state {
                Attempt::Pending => no_such("review_applying"),
                Attempt::Applied => done(),
                Attempt::Refused(code) => no_such(code),
            });
        }
        if !self.made.contains_key(&id) {
            return Some(no_such("review_unknown"));
        }
        let is_busy = self.is_pending(&id);
        self.attempts
            .insert(key.clone(), (params.clone(), Attempt::Pending));
        if is_busy {
            return Some(self.refuses(&key, "review_applying", &Value::Null));
        }
        self.looks(&key, now)
    }

    /// Whether the review of a request still holds. If not, the request is over.
    fn looks(&mut self, key: &str, now: Millis) -> Option<Reply> {
        let params = self.attempts[key].0.clone();
        let id = params["review_id"].as_str().expect("an id").to_owned();
        if let Some(Reply::Refused { code, detail }) = self.is_over(&id, now) {
            let detail = detail.map_or(Value::Null, |detail| {
                serde_json::from_slice(&detail).expect("JSON")
            });
            return Some(self.refuses(key, &code, &detail));
        }
        let made = self.made[&id].clone();
        assert_eq!(params["review_digest"], made.body["review_digest"]);
        if made.release != self.releases[made.package] {
            let new = self.make(made.package, made.is_shared, now);
            self.made.get_mut(&id).expect("it's there").replaced_by = Some(new.clone());
            let detail = self.made[&new].body.clone();
            return Some(self.refuses(key, "review_changed", &detail));
        }
        // When they were made is a time at which they can be taken. That they left in time is looked at where they leave.
        if !takes(&made.behind, &params, made.ends - 10 * MINUTE) {
            return Some(self.refuses(key, "grant_containers_mismatch", &Value::Null));
        }
        None
    }

    fn refuses(&mut self, key: &str, code: &str, detail: &Value) -> Reply {
        self.attempts.get_mut(key).expect("it's there").1 = Attempt::Refused(code.to_owned());
        refused(code, detail)
    }

    /// The person has answered the computer's question who is there.
    fn goes_on(&mut self, key: &str, is_them: bool, now: Millis) -> Reply {
        match &self.attempts[key].1 {
            Attempt::Pending => {}
            Attempt::Applied => return done(),
            Attempt::Refused(code) => return no_such(code),
        }
        if !is_them {
            return self.refuses(key, "operator_declined", &Value::Null);
        }
        if let Some(reply) = self.looks(key, now) {
            return reply;
        }
        self.attempts.get_mut(key).expect("it's there").1 = Attempt::Applied;
        done()
    }
}

fn done() -> Reply {
    answer(&json!({"state": "applied", "generation": 3, "pin_digest": "ab".repeat(32)}))
}

/// Whether the page has a button for exactly this yes.
fn is_offered(page: &Page, yes: &Yes) -> bool {
    page.state == State::Reviewing
        && page.can_say_yes
        && (page.version, page.choices) == (yes.version, yes.choices)
        && (page.review.as_ref())
            .is_some_and(|review| (&review.id, &review.digest) == (&yes.review, &yes.digest))
}

/// Something on its way.
enum Flight {
    /// The person has Android's prompt in front of them.
    Signs(SignId, Vec<u8>),
    /// The storage has opened what lies sealed.
    Found(String, Option<RecordText>),
    /// A question reaches its computer.
    Asks(AskId, Call, Age),
    Answers(AskId, Reply, Age),
    /// A request reaches its computer.
    Arrives(ApplyId, Call),
    /// The person answers the check.
    Checked(ApplyId, String, String),
    Ends(ApplyId, Ended),
}

/// A yes that has led to a request.
struct Given {
    computer: String,
    params: Value,
}

struct World {
    install: Install,
    /// Which start of the app this is. What was asked for by an earlier one reaches nobody.
    start: u32,
    now: Now,
    random: Random,
    /// Also run worlds devoted to access, without losing the seeded signing and retry scenarios.
    access_only: bool,
    flights: Vec<(Millis, u32, Flight)>,
    servers: BTreeMap<&'static str, Server>,
    here: BTreeSet<&'static str>,
    records: Vec<(String, String)>,
    /// What lies sealed beside them.
    signed: Vec<(String, String)>,
    /// The yeses that were on their way to the storage, and those that go again, by the key: they may leave once.
    may_leave: BTreeMap<String, Given>,
    /// Everything that has left, by its key.
    left: BTreeMap<String, Given>,
    keys: u32,
    /// Since when the version that is on the page is there.
    since: (Version, Millis),
    /// The yes that Android asks the person for, with the page on which it was given.
    signing: Option<(SignId, Yes, Page)>,
    /// Every yes for which they were asked, by its key.
    asked: BTreeSet<String>,
    /// The last yes, for a second tap.
    last_yes: Option<Yes>,
    /// Everything works and answers at once.
    is_calm: bool,
    log: Vec<String>,
    seen: BTreeSet<&'static str>,
    /// The words of all rows since the start of the app, by their number, and those whose end was on the screen.
    rows: BTreeMap<RowsId, Vec<String>>,
    rows_read: BTreeSet<RowsId>,
}

impl World {
    fn new(seed: u64, access_only: bool) -> Self {
        let now = Now {
            steady: 0,
            real: 1_800_000_000_000,
            lasting: 1_800_000_000_000,
        };
        let (install, _) = Install::start(Vec::new(), now);
        let server = |name| Server {
            name,
            ..Server::default()
        };
        let mut world = Self {
            install,
            start: 0,
            now,
            random: Random::new(seed),
            access_only,
            flights: Vec::new(),
            servers: [(STUDIO, server(STUDIO)), (ATTIC, server(ATTIC))].into(),
            here: [STUDIO, ATTIC].into(),
            records: Vec::new(),
            signed: Vec::new(),
            may_leave: BTreeMap::new(),
            left: BTreeMap::new(),
            keys: 0,
            since: (Version::default(), 0),
            signing: None,
            asked: BTreeSet::new(),
            last_yes: None,
            is_calm: false,
            log: Vec::new(),
            seen: BTreeSet::new(),
            rows: BTreeMap::new(),
            rows_read: BTreeSet::new(),
        };
        for server in world.servers.values_mut() {
            server.is_old = world.random.once_in(2);
        }
        world.introduces();
        world
    }

    fn story(&self) -> String {
        self.log[self.log.len().saturating_sub(60)..].join("\n")
    }

    fn introduces(&mut self) {
        self.event(Event::Computers(names()));
        for computer in [STUDIO, ATTIC] {
            self.event(signing(computer, "Ada", ready()));
        }
        for computer in self.here.clone() {
            self.event(Event::Connected(computer.to_owned(), true));
        }
    }

    fn soon(&mut self, longest: Millis) -> Millis {
        match self.is_calm {
            true => self.now.steady,
            false => self.now.steady + self.random.below(longest as usize) as Millis,
        }
    }

    fn event(&mut self, event: Event) {
        self.log.push(format!("{} > {event:?}", self.now.steady));
        let page = self.install.page();
        let yes = match &event {
            Event::Yes(yes) => Some(yes.clone()),
            _ => None,
        };
        let actions = self.install.handle(event, self.now);
        if yes.is_some()
            && page.as_ref().is_some_and(|page| {
                page.state == State::Reviewing && page.access.iter().any(|access| !access.ticked)
            })
        {
            self.seen.insert("a yes with an empty access box");
            assert!(
                !actions.iter().any(|action| matches!(
                    action,
                    Action::Keep { .. } | Action::Apply { .. } | Action::Sign { .. }
                )),
                "{}",
                self.story()
            );
        }
        if let (Some(yes), Some(page)) = (&yes, &page)
            && is_offered(page, yes)
            && self.now.steady - self.since.1 >= 700
            && self.now.steady >= page.yes_ready_at
        {
            let is_heard = |action: &Action| {
                matches!(
                    action,
                    Action::Keep { .. } | Action::Apply { .. } | Action::Sign { .. }
                )
            };
            // A review can run out in this very moment.
            let is_over = self
                .install
                .page()
                .is_some_and(|page| page.no_yes == Some(NoYes::Expired));
            // What the ticks allow can have run out before the computer has named it, or a clock is wrong. Then the page says that.
            let is_late = self
                .install
                .page()
                .is_some_and(|page| matches!(page.line, Some(Line::Signed(SignedLine::Time(_)))));
            assert!(
                is_over || is_late || actions.iter().any(is_heard),
                "nobody hears it: {}",
                self.story()
            );
        }
        if let Some(page) = self.install.page()
            && page.version != self.since.0
        {
            self.since = (page.version, self.now.steady);
        }
        for action in actions {
            // The app can end between any two things that it does, and before and after each write.
            if !self.is_calm && self.random.once_in(120) {
                self.restarts();
                return;
            }
            self.log.push(format!("{}   {action:?}", self.now.steady));
            match action {
                Action::Ask { id, call, .. } => {
                    let age = Age {
                        asked: self.now.steady,
                        clock_ahead: Some(0),
                    };
                    let at = self.soon(4 * SECOND);
                    self.flights
                        .push((at, self.start, Flight::Asks(id, call, age)));
                }
                Action::Sign { id, bytes } => {
                    let page = page.clone().expect("a page");
                    let yes = yes.clone().expect("only a yes asks for a finger");
                    assert!(is_offered(&page, &yes), "{}", self.story());
                    assert!(matches!(page.ticks_allow, Some(TicksAllow::These(_))));
                    let is_new = self.asked.insert(yes.key.clone());
                    assert!(is_new, "twice for one yes: {}", self.story());
                    self.signing = Some((id, yes, page));
                    let at = self.soon(40 * SECOND);
                    let flight = Flight::Signs(id, bytes.0);
                    self.flights.push((at, self.start, flight));
                }
                Action::EndSign(id) => {
                    self.signing = None;
                    self.seen.insert("a prompt that goes");
                    // Its end can be on its way already.
                    if self.random.once_in(2) {
                        let is_it =
                            |flight: &Flight| matches!(flight, Flight::Signs(its, _) if *its == id);
                        self.flights.retain(|(.., flight)| !is_it(flight));
                    }
                }
                Action::Keep {
                    key,
                    record,
                    signed,
                } => {
                    let given = yes.clone().zip(page.clone());
                    let given =
                        given.or_else(|| self.signing.take().map(|(_, yes, page)| (yes, page)));
                    let (yes, page) = given.expect("only a yes makes a request");
                    assert_eq!(yes.key, key);
                    let signed = signed.map(|its| its.0);
                    self.was_on_the_page(&page, &yes, &key, &record.0, signed.as_deref());
                    if !self.is_calm && self.random.once_in(15) {
                        self.may_leave.remove(&key);
                        self.event(Event::NotKept(key));
                    } else {
                        self.records.push((key.clone(), record.0));
                        self.signed.extend(signed.map(|its| (key.clone(), its)));
                        if !self.is_calm && self.random.once_in(15) {
                            return self.restarts();
                        }
                        self.event(Event::Kept(key));
                    }
                }
                Action::Forget(key) => {
                    self.records.retain(|(other, _)| *other != key);
                    self.signed.retain(|(other, _)| *other != key);
                }
                Action::FindSigned(key) => panic!("only at a start: {key}"),
                Action::Apply { id, call, until } => {
                    let params: Value = serde_json::from_str(&call.params).expect("JSON");
                    let key = params["request_key"].as_str().expect("a key").to_owned();
                    if let Some(yes) = &yes {
                        // The same request once more, right after a yes. The app can have ended before it left for the first time.
                        let known = self.records.iter().find(|(its, _)| *its == key);
                        let known = known.map(|(_, record)| record.clone());
                        assert!(known.is_some() && yes.key != key, "{}", self.story());
                        let record = known.expect("it's there");
                        let mut signed = self.signed.iter();
                        let signed = signed
                            .find(|(its, _)| *its == key)
                            .map(|(_, its)| its.clone());
                        let page = page.as_ref().expect("a page");
                        self.was_on_the_page(page, yes, &key, &record, signed.as_deref());
                        if self.left.contains_key(&key) {
                            self.seen.insert("the same request again");
                            if params.get("grant_containers").is_some() {
                                self.seen.insert("the same signature again");
                            }
                        }
                    }
                    let given = self.may_leave.remove(&key);
                    let given = given.unwrap_or_else(|| panic!("without a yes: {}", self.story()));
                    assert_eq!((&given.params, &given.computer), (&params, &call.computer));
                    if let Some(earlier) = self.left.get(&key) {
                        assert_eq!(earlier.params, params);
                    }
                    assert!(
                        self.records.iter().any(|(its, _)| *its == key),
                        "it's written down first"
                    );
                    self.left.insert(key, given);
                    let is_here = self.here.contains(call.computer.as_str());
                    if !is_here || !self.is_calm && self.random.once_in(10) {
                        let at = self.soon(until - self.now.steady + 1);
                        self.flights
                            .push((at, self.start, Flight::Ends(id, Ended::NotSent)));
                    } else if !self.is_calm && self.random.once_in(8) {
                        // It's lost on the way there, and the phone can't tell that from a lost answer.
                        let at = self.soon(5 * MINUTE);
                        self.flights
                            .push((at, self.start, Flight::Ends(id, Ended::NotKnown)));
                    } else {
                        let at = self.soon(5 * SECOND);
                        self.flights
                            .push((at, self.start, Flight::Arrives(id, call)));
                    }
                }
                Action::ShowText(_) => {
                    self.seen.insert("a program");
                }
            }
        }
        self.check();
    }

    /// Looks at the page on which this yes was given, against what the computer has made, and at the signature that belongs to it.
    fn was_on_the_page(
        &mut self,
        page: &Page,
        yes: &Yes,
        key: &str,
        record: &str,
        sealed: Option<&str>,
    ) {
        assert_eq!(
            (&page.state, &page.no_yes),
            (&State::Reviewing, &None),
            "{}",
            self.story()
        );
        assert_eq!((page.version, page.choices), (yes.version, yes.choices));
        assert!(page.can_say_yes, "{}", self.story());
        let review = page.review.as_ref().expect("a review");
        assert_eq!((&review.id, &review.digest), (&yes.review, &yes.digest));
        let mut promised = None;
        let chosen = page.choosing.iter();
        let chosen = chosen.map(|one| (one.list.clone(), json!(one.chosen)));
        let chosen = Value::Object(chosen.collect());
        let server = &self.servers[page.asked.computer.as_str()];
        if let Some(made) = server.made.get(&review.id) {
            if made.package == ACCESS {
                assert_eq!(page.access.len(), 1, "{}", self.story());
                assert!(page.access[0].ticked, "{}", self.story());
                self.seen.insert("a yes with more access ticked");
            }
            let mut whole = Phone::new();
            whole.now.real = made.ends - 10 * MINUTE;
            whole.opens(&made.body);
            assert_eq!(
                whole.page().review.expect("a review"),
                *review,
                "every part of it is shown"
            );
            promised = Some(behind(&made.body, &chosen));
        }
        let mut params =
            json!({"review_id": review.id, "review_digest": review.digest, "request_key": key});
        if !page.choosing.is_empty() {
            params["selections"] = chosen;
        }
        // What is signed is what was on the page, and nothing that needs a signature goes without one.
        let record: Value = serde_json::from_str(record).expect("JSON");
        let signed = record["grants"].as_array().cloned().unwrap_or_default();
        let shown: Vec<String> = match &page.ticks_allow {
            Some(TicksAllow::These(all)) => (all.iter())
                .map(|its| its.permission.records[0].grant_id.clone())
                .collect(),
            None => Vec::new(),
            other => panic!("{other:?}: {}", self.story()),
        };
        let ids: Vec<&str> = signed.iter().filter_map(|its| its["id"].as_str()).collect();
        assert_eq!(ids, shown);
        if let Some(promised) = promised {
            let promised: Vec<&String> = promised.iter().map(|(_, id, ..)| id).collect();
            assert_eq!(
                promised,
                shown.iter().collect::<Vec<_>>(),
                "{}",
                self.story()
            );
        }
        if !signed.is_empty() {
            self.seen.insert("a signature");
            let rows = page.rows.expect("something is signed");
            assert!(
                self.rows_read.contains(&rows.id),
                "nobody has read it: {}",
                self.story()
            );
            self.seen.insert(match rows.on_a_sheet {
                true => "a sheet that was read",
                false => "rows on the page that were read",
            });
            let sealed = sealed.expect("the signatures lie sealed");
            let containers: Vec<String> = serde_json::from_str(sealed).expect("JSON");
            assert!(
                containers
                    .iter()
                    .all(|its| !record.to_string().contains(its))
            );
            let all = json!({ "containers_b64url": containers }).to_string();
            let trusts = Trusts(approval_key().public());
            taken(&all, &trusts, ON[0], self.now.real).expect("good signatures in time");
            let containers = signed.iter().zip(&containers).map(|(its, container)| {
                json!({"section": its["section"], "grant_id": its["id"], "container_b64url": container})
            });
            params["grant_containers"] = containers.collect();
        }
        let computer = page.asked.computer.clone();
        self.may_leave
            .insert(key.to_owned(), Given { computer, params });
    }

    /// The app ends and begins anew.
    fn restarts(&mut self) {
        self.log.push(format!("{} the app ends", self.now.steady));
        self.start += 1;
        self.may_leave.clear();
        self.signing = None;
        // A tap reaches the app that has drawn the button, or none.
        self.last_yes = None;
        self.rows.clear();
        self.rows_read.clear();
        let (install, actions) = Install::start(self.records.clone(), self.now);
        self.install = install;
        for action in actions {
            let Action::FindSigned(key) = action else {
                panic!("nothing else at a start: {action:?}");
            };
            // Now and then a seal is broken.
            if self.random.once_in(6) {
                self.signed.retain(|(its, _)| *its != key);
                self.seen.insert("a broken seal");
            }
            let its = self.signed.iter().find(|(its, _)| *its == key);
            let its = its.map(|(_, signed)| RecordText(signed.clone()));
            let at = self.soon(5 * SECOND);
            self.flights.push((at, self.start, Flight::Found(key, its)));
        }
        self.seen.insert("a new start");
        self.introduces();
    }

    fn lands(&mut self, start: u32, flight: Flight) {
        let real = self.now.real;
        let is_its = start == self.start;
        match flight {
            Flight::Asks(id, call, age) => {
                let is_here = self.here.contains(call.computer.as_str());
                let is_lost = !is_here || !self.is_calm && self.random.once_in(12);
                let server = self
                    .servers
                    .get_mut(call.computer.as_str())
                    .expect("it's there");
                // It can be lost on the way there or on the way back.
                let reply = match is_lost && self.random.once_in(2) {
                    true => Reply::NoAnswer,
                    false => server.answers(&call, real),
                };
                let reply = if is_lost { Reply::NoAnswer } else { reply };
                let at = self.soon(8 * SECOND);
                self.flights
                    .push((at, start, Flight::Answers(id, reply, age)));
            }
            Flight::Signs(id, bytes) if is_its => {
                let end = match self.is_calm {
                    true => 0,
                    false => self.random.below(8),
                };
                let end = match end {
                    0 => SignEnd::Cancelled,
                    1 => SignEnd::NotPossible(NoCheck::Other),
                    2 => SignEnd::Signature(approval_key().sign(b"something else")),
                    _ => SignEnd::Signature(approval_key().sign(&bytes)),
                };
                if end != SignEnd::Signature(approval_key().sign(&bytes)) {
                    self.seen.insert("a check that ends without a signature");
                }
                self.event(Event::Signed(id, end));
                // The end of an earlier prompt says nothing about the one that is open now.
                self.signing.take_if(|(its, ..)| *its == id);
            }
            Flight::Found(key, its) if is_its => self.event(Event::FoundSigned(key, its)),
            Flight::Answers(id, reply, age) if is_its => {
                if matches!(&reply, Reply::Refused { code, .. } if code == "invalid_params") {
                    self.seen.insert("an older computer");
                }
                self.event(Event::Answered(id, reply, age))
            }
            Flight::Arrives(id, call) => {
                let params: Value = serde_json::from_str(&call.params).expect("JSON");
                let key = params["request_key"].as_str().expect("a key").to_owned();
                let server = self
                    .servers
                    .get_mut(call.computer.as_str())
                    .expect("it's there");
                match server.takes(&params, real) {
                    Some(reply) => self.ends(start, id, &reply),
                    None => {
                        let at = self.soon(4 * MINUTE);
                        if !self.is_calm && self.random.once_in(5) {
                            // The phone gives up before the person has answered.
                            let given_up = self.soon(4 * MINUTE);
                            self.flights
                                .push((given_up, start, Flight::Ends(id, Ended::NotKnown)));
                        }
                        self.flights
                            .push((at, start, Flight::Checked(id, call.computer, key)));
                    }
                }
            }
            Flight::Checked(id, computer, key) => {
                let is_them = self.is_calm || !self.random.once_in(5);
                let server = self.servers.get_mut(computer.as_str()).expect("it's there");
                let reply = server.goes_on(&key, is_them, real);
                self.ends(start, id, &reply);
            }
            Flight::Ends(id, end) if is_its => self.event(Event::Ended(id, end)),
            Flight::Answers(..) | Flight::Ends(..) | Flight::Signs(..) | Flight::Found(..) => {}
        }
    }

    /// The end of a request goes back to the phone, or is lost.
    fn ends(&mut self, start: u32, id: ApplyId, reply: &Reply) {
        let is_lost = !self.is_calm && self.random.once_in(3);
        let end = match reply {
            Reply::Answered(_) if is_lost && self.random.once_in(3) => Ended::Done,
            _ if is_lost => Ended::NotKnown,
            Reply::Answered(body) => Ended::Answered(body.clone()),
            Reply::Refused { code, detail } => Ended::Refused {
                code: code.clone(),
                detail: detail.clone(),
            },
            Reply::NoAnswer => Ended::NotKnown,
        };
        let at = self.soon(5 * SECOND);
        self.flights.push((at, start, Flight::Ends(id, end)));
    }

    fn check(&mut self) {
        if let Some(page) = self.install.page() {
            // Between an older computer and this app there's always a form that both understand.
            let is_a_mix_up = matches!(
                &page.state,
                State::Failed(Failure::Refused(
                    Refusal::NotAllowed | Refusal::NeedsNewerApp { .. }
                ))
            );
            assert!(!is_a_mix_up, "{:?}: {}", page.state, self.story());
            if let Some(TicksAllow::These(all)) = &page.ticks_allow {
                let lines = all.iter().flat_map(|its| &its.lines);
                let words: Vec<String> = lines.map(|line| line.text.clone()).collect();
                let rows = page.rows.expect("there are rows");
                assert_eq!(rows.on_a_sheet, words.len() > 6);
                assert!(rows.was_read <= self.rows_read.contains(&rows.id));
                let known = self.rows.entry(rows.id).or_insert_with(|| words.clone());
                assert_eq!(*known, words, "other words under the same number");
            } else {
                assert_eq!(page.rows, None);
            }
            let is_unread = page.rows.is_some_and(|rows| !rows.was_read);
            assert!(!(page.can_say_yes && is_unread), "{}", self.story());
            if page.waits_for_the_end {
                assert!(is_unread && page.no_yes.is_none() && page.state == State::Reviewing);
            }
            let mut lists = page.review.iter().flat_map(|review| &review.choices);
            if lists.any(|list| list.packages.len() > 1) {
                self.seen.insert("one question for several plugins");
            }
            self.seen.extend(match page.line {
                Some(Line::PermissionsChanged) => Some("other permissions"),
                Some(Line::Signed(SignedLine::ChangedMeanwhile)) => Some("changed during a check"),
                _ => None,
            });
            self.seen.extend(match page.no_yes {
                Some(NoYes::CannotSign(Pale::ComputerTooOld)) => Some("no list"),
                Some(NoYes::CannotSign(Pale::NotHere(_))) => Some("no key"),
                Some(NoYes::TicksNotRead) => Some("ticks that weren't read"),
                // What it promised is always what it answers, so nothing here can be unreadable.
                Some(NoYes::CannotSign(why)) => panic!("{why:?}: {}", self.story()),
                _ => None,
            });
        }
        let mut said: Vec<(Asked, State)> = self
            .install
            .under_way()
            .map(|one| (one.asked, one.state))
            .collect();
        said.extend(self.install.page().map(|page| (page.asked, page.state)));
        for (asked, state) in said {
            if !matches!(state, State::Saved(_)) {
                continue;
            }
            self.seen.insert("installed");
            let server = &self.servers[asked.computer.as_str()];
            let is_true = server.attempts.values().any(|(params, attempt)| {
                let id = params["review_id"].as_str().expect("an id");
                *attempt == Attempt::Applied
                    && server.made.get(id).is_none_or(|made| {
                        asked_for(&made.body).is_some_and(|its| its.name == asked.name)
                    })
            });
            assert!(
                is_true,
                "nobody has said that it's installed: {}",
                self.story()
            );
        }
        for (name, server) in &self.servers {
            for (key, (params, _)) in &server.attempts {
                let given = &self.left[key];
                assert_eq!((given.computer.as_str(), &given.params), (*name, params));
            }
        }
    }

    /// Lets the time go on, and everything that is due in it happen in its order.
    fn run(&mut self, span: Millis) {
        let end = self.now.steady + span;
        loop {
            let wake = self.install.wake_at();
            let next = self.flights.iter().map(|(at, ..)| *at).min();
            let Some(at) = wake.into_iter().chain(next).min().filter(|at| *at <= end) else {
                break;
            };
            self.goes_to(at);
            if next.is_some_and(|next| next <= at) {
                let place = self.flights.iter().position(|(its, ..)| Some(*its) == next);
                let (_, start, flight) = self.flights.remove(place.expect("it's there"));
                self.lands(start, flight);
            } else {
                self.event(Event::Tick);
            }
        }
        self.goes_to(end);
    }

    fn goes_to(&mut self, at: Millis) {
        let step = (at - self.now.steady).max(0);
        self.now.steady += step;
        self.now.real += step;
    }

    fn sample_package(&mut self) -> usize {
        if self.access_only {
            ACCESS
        } else {
            self.random.below(ACCESS)
        }
    }

    /// One thing that the person or the world does.
    fn anything(&mut self) {
        let page = self.install.page();
        // Few ways lead to a request that goes once more, so a person who has come so far mostly goes on.
        let what = match &page {
            Some(page) if page.state == State::NeverArrived && self.random.once_in(2) => 12,
            Some(page) if page.choices_are_fixed && !self.random.once_in(5) => 3,
            _ => self.random.below(24),
        };
        match what {
            0 | 1 => {
                let template = self.sample_package();
                let mut asked = asked_for(&TEMPLATES[template]).expect("tapped");
                asked.computer = self.random.one_of(&[STUDIO, ATTIC]).to_owned();
                self.event(Event::Open(asked));
            }
            2 if self.random.once_in(2) => self.event(Event::Close),
            3..9 => {
                let Some((page, review)) =
                    page.and_then(|page| page.review.clone().map(|review| (page, review)))
                else {
                    return self.event(Event::CheckAgain);
                };
                if let Some(access) = page.access.iter().find(|access| !access.ticked)
                    && !self.random.once_in(3)
                {
                    return self.event(Event::TickAccess {
                        version: page.version,
                        package: access.package.clone(),
                        on: true,
                    });
                }
                if let Some(rows) = page.rows.filter(|rows| !rows.was_read) {
                    if !self.random.once_in(3) {
                        self.rows_read.insert(rows.id);
                        return self.event(Event::RowsWereRead(rows.id));
                    }
                    if page.waits_for_the_end {
                        self.seen.insert("a press before the end");
                    }
                }
                self.keys += 1;
                let mut yes = Yes {
                    version: page.version,
                    choices: page.choices,
                    review: review.id.clone(),
                    digest: review.digest.clone(),
                    key: format!("key {}", self.keys),
                };
                if self.random.once_in(8)
                    && let Some(last) = &self.last_yes
                {
                    yes = last.clone();
                }
                self.last_yes = Some(yes.clone());
                self.event(Event::Yes(yes.clone()));
                if self.random.once_in(3) {
                    self.event(Event::Yes(yes));
                }
            }
            9..12 => {
                let Some(review) = page.as_ref().and_then(|page| page.review.clone()) else {
                    return;
                };
                let version = page.expect("a page").version;
                for list in &review.choices {
                    let option = &list.options[self.random.below(list.options.len())];
                    let (list, choice) = (list.key.clone(), option.id.clone());
                    let on = !self.random.once_in(4);
                    self.event(Event::Choose {
                        version,
                        list,
                        choice,
                        on,
                    });
                }
            }
            12 | 13 => self.event(Event::CheckAgain),
            14 => {
                let flow = page.as_ref().and_then(|page| {
                    let review = page.review.as_ref()?;
                    review
                        .flows()
                        .next()
                        .map(|flow| (page.version, flow.package.clone()))
                });
                if let Some((version, package)) = flow {
                    self.event(Event::OpenSource { version, package });
                }
            }
            15 => {
                let event = self.random.one_of(&[0, 1]);
                self.event(if event == 0 {
                    Event::CloseText
                } else {
                    Event::ReadAgain
                });
            }
            16 => {
                let computer = self.random.one_of(&[STUDIO, ATTIC]);
                let is_here = self.here.contains(computer);
                match is_here {
                    true => self.here.remove(computer),
                    false => self.here.insert(computer),
                };
                self.event(Event::Connected(computer.to_owned(), !is_here));
            }
            17..20 => self.meddles(),
            20 if self.random.once_in(4) => self.restarts(),
            21 => {
                if let Some(page) = page
                    && let Some(access) = page.access.first()
                {
                    self.event(Event::TickAccess {
                        version: page.version,
                        package: access.package.clone(),
                        on: !access.ticked,
                    });
                }
            }
            22 => self.event(Event::ReadTicksAgain),
            23 => {
                let computer = self.random.one_of(&[STUDIO, ATTIC]);
                let can = match self.random.once_in(3) {
                    true => SigningHere::Not(NotHere::Preparing),
                    false => ready(),
                };
                let ada = self.random.one_of(&["Ada", "Adele"]);
                self.event(signing(computer, ada, can));
            }
            _ => {}
        }
    }

    /// Something happens at a computer that this phone hears nothing of.
    fn meddles(&mut self) {
        let real = self.now.real;
        let package = self.sample_package();
        let what = self.random.below(7);
        let computer = self.random.one_of(&[STUDIO, ATTIC]);
        let ids: Vec<String> = self.servers[computer].made.keys().cloned().collect();
        let one = (!ids.is_empty()).then(|| ids[self.random.below(ids.len())].clone());
        let server = self.servers.get_mut(computer).expect("it's there");
        self.log.push(format!(
            "{} something at {computer}: {what}",
            self.now.steady
        ));
        match (what, one) {
            // The registry has something else, or another device has installed something.
            (0, _) => server.releases[package] += 1,
            // It begins anew, in the middle of a check.
            (1, _) | (5, _) if what == 1 || server.is_old => {
                let is_updated = what == 5;
                for (_, attempt) in server.attempts.values_mut() {
                    if *attempt == Attempt::Pending {
                        *attempt = Attempt::Refused("consent_lost".to_owned());
                    }
                }
                // As a newer version, which also ends the session.
                if is_updated {
                    server.is_old = false;
                    self.seen.insert("an updated computer");
                    if self.here.contains(computer) {
                        self.event(Event::Connected(computer.to_owned(), false));
                        self.event(Event::Connected(computer.to_owned(), true));
                    }
                }
            }
            (2, Some(id)) => server.made.get_mut(&id).expect("it's there").ends = real,
            (3, Some(id)) if !server.is_pending(&id) => {
                let new = server.make(server.made[&id].package, true, real);
                server.made.get_mut(&id).expect("it's there").replaced_by = Some(new);
            }
            (6, Some(id)) => {
                let made = server.made.get_mut(&id).expect("it's there");
                let grant = &made.body["picks"]["sections"][0]["grant"];
                if let Some(issued) = grant["issued_at_ms"].as_i64() {
                    let until = grant["deliver_until_ms"].as_i64().expect("a time");
                    let rows = 1 + self.random.below(3);
                    promises(&mut made.behind, rows, &format!("at {real}"), issued, until);
                }
            }
            (4, Some(id)) if !server.is_pending(&id) => drop(server.made.remove(&id)),
            _ => {}
        }
    }

    /// Everything works again, and nobody does anything any more.
    fn comes_to_rest(&mut self) {
        self.is_calm = true;
        for computer in [STUDIO, ATTIC] {
            self.here.insert(computer);
            self.event(signing(computer, "Ada", ready()));
            self.event(Event::Connected(computer.to_owned(), true));
        }
        self.run(20 * MINUTE);
        // What was still on its way has arrived by now, and the next session tells the phone.
        for computer in [STUDIO, ATTIC] {
            self.event(Event::Connected(computer.to_owned(), true));
        }
        self.run(MINUTE);
        assert_eq!(self.flights.len(), 0);
        let under_way: Vec<_> = self.install.under_way().collect();
        assert_eq!(under_way.len(), self.records.len(), "{}", self.story());
        for (key, _) in self.records.clone() {
            let given = self.left.get(&key);
            let asked: Vec<_> = under_way
                .iter()
                .filter(|one| given.is_none_or(|given| one.asked.computer == given.computer))
                .collect();
            let attempt = self
                .servers
                .values()
                .find_map(|server| server.attempts.get(&key));
            let is_true =
                asked
                    .iter()
                    .any(|one| match (&one.state, attempt.map(|(_, state)| state)) {
                        (State::Saved(_), Some(Attempt::Applied))
                        | (State::Refused(_), Some(Attempt::Refused(_)))
                        | (State::NeverArrived | State::NotSent(_) | State::Refused(_), None) => {
                            true
                        }
                        // It never left this time. What became of an earlier try was on the page.
                        (State::NotSent(_), Some(Attempt::Refused(_))) => true,
                        _ => false,
                    });
            assert!(
                is_true,
                "{key} is {attempt:?}, and the pages say {under_way:?}: {}",
                self.story()
            );
        }
        for one in &under_way {
            self.seen.insert(match one.state {
                State::Refused(_) => "refused",
                State::NeverArrived => "never arrived",
                State::NotSent(_) => "not sent",
                State::Saved(_) => "saved at the end",
                _ => panic!("it still waits: {one:?} {}", self.story()),
            });
        }
        if let Some(page) = self.install.page() {
            let is_quiet = !matches!(
                page.state,
                State::Checking | State::Signing | State::Saving | State::NoReply { .. }
            ) && page.ticks_allow != Some(TicksAllow::Reading);
            assert!(is_quiet, "{:?}: {}", page.state, self.story());
            if matches!(page.no_yes, Some(NoYes::Expired)) {
                self.seen.insert("expired");
            }
        }
    }
}

#[test]
fn whatever_happens_the_promises_hold() {
    let only = std::env::var("PHONE_INSTALL_CASE")
        .ok()
        .map(|case| case.parse::<u64>().expect("a number"));
    let count = std::env::var("PHONE_INSTALL_CASES")
        .map_or(1_000, |count| count.parse().expect("a number"));
    let cases: Vec<u64> = only.map_or((0..count).collect(), |only| vec![only]);
    let mut seen = BTreeSet::new();
    for case in &cases {
        struct Repeat(u64);
        impl Drop for Repeat {
            fn drop(&mut self) {
                if std::thread::panicking() {
                    eprintln!("repeat this case: PHONE_INSTALL_CASE={}", self.0);
                }
            }
        }
        let _repeat = Repeat(*case);
        for &access_only in if *case < 128 {
            &[false, true][..]
        } else {
            &[false][..]
        } {
            let mut world = World::new(*case, access_only);
            for _ in 0..60 {
                world.anything();
                let span = match world.random.below(8) {
                    0 => 0,
                    1..6 => world.random.below(6_000) as Millis,
                    6 => world.random.below(60_000) as Millis,
                    _ => world.random.below(5 * 60_000) as Millis,
                };
                world.run(span);
            }
            world.comes_to_rest();
            seen.extend(world.seen);
        }
    }
    if only.is_none() {
        // A world in which something never happens proves nothing about it.
        let all = [
            "a broken seal",
            "a check that ends without a signature",
            "a new start",
            "a program",
            "a press before the end",
            "a prompt that goes",
            "a sheet that was read",
            "a signature",
            "a yes with an empty access box",
            "a yes with more access ticked",
            "an older computer",
            "an updated computer",
            "changed during a check",
            "expired",
            "installed",
            "never arrived",
            "no key",
            "no list",
            "not sent",
            "one question for several plugins",
            "other permissions",
            "refused",
            "rows on the page that were read",
            "saved at the end",
            "the same request again",
            "the same signature again",
            "ticks that weren't read",
        ];
        assert_eq!(seen, all.into());
    }
}
