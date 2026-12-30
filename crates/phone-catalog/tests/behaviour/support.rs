//! A phone with a catalog, whose orders a test looks at and answers.

use std::sync::Arc;

pub use phone_catalog::*;
pub use serde_json::{Value, json};

pub const REAL: Millis = 1_800_000_000_000;
pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;

pub const NAMES: [&str; 4] = ["studio", "mbp", "attic", "shed"];
/// The ids with which the computers speak about each other. The first is the one of the recorded answers.
pub const MACHINES: [&str; 4] = [
    "a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0",
    "0000000000000000000000000000000b",
    "0000000000000000000000000000000c",
    "0000000000000000000000000000000d",
];
/// The id of a group of computers that share the switch.
pub const FLEET: &str = "0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f";
pub const OTHER_FLEET: &str = "fcfcfcfcfcfcfcfcfcfcfcfcfcfcfcfc";
pub const ALL: Offers = Offers {
    review: true,
    switch: true,
};

pub fn key(computer: usize) -> ComputerKey {
    ComputerKey::from(format!("key-of-{}", NAMES[computer]))
}

pub fn computer(index: usize) -> Computer {
    Computer {
        key: key(index),
        name: NAMES[index].into(),
        machine: Some(MACHINES[index].into()),
        modules: [
            ("basal".into(), "Automations".into()),
            ("prefrontal".into(), "Agents".into()),
        ]
        .into(),
    }
}

pub fn id(kind: &str, name: &str) -> PackageId {
    PackageId {
        kind: kind.into(),
        name: name.into(),
    }
}

/// `value` with the members of `more` put over its own.
pub fn with(mut value: Value, more: Value) -> Value {
    let members = value.as_object_mut().expect("an object");
    for (name, member) in more.as_object().expect("an object") {
        members.insert(name.clone(), member.clone());
    }
    value
}

pub fn without(mut value: Value, name: &str) -> Value {
    value.as_object_mut().expect("an object").remove(name);
    value
}

pub fn bytes(value: &Value) -> Body {
    Body(value.to_string().into_bytes())
}

/// A row of the public list: a flow of somebody else's.
pub fn listing(name: &str) -> Value {
    json!({
        "name": name, "kind": "flow", "latest_version": "1.0.0", "summary": format!("What {name} does."),
        "first_party": false, "published_at": "2030-10-08T09:00:00Z",
    })
}

pub fn public(rows: &[Value], cursor: Option<&str>) -> Body {
    let mut page = json!({"schema": "ck-catalog-browse/v1", "packages": rows});
    if let Some(cursor) = cursor {
        page["cursor"] = cursor.into();
    }
    bytes(&page)
}

/// A flow that is chosen and in use on a computer, and that nobody uses.
pub fn held(name: &str, version: &str) -> Value {
    json!({
        "name": name, "kind": "flow", "version": version, "pinned": true, "selected": true, "here": "active",
        "publisher": {"scope": name.split('/').next()}, "used_by": {"agents": [], "projects": [], "computer": []},
    })
}

/// The answer of a computer that has looked for updates everywhere.
pub fn installed(rows: &[Value]) -> Value {
    json!({"packages": rows, "updates": {"checked_at_ms": 700, "complete": true}})
}

pub fn setting(on: bool, position: i64, fleet: Option<&str>) -> Value {
    let mut setting = json!({"on": on, "log_position": position});
    if position > 0 {
        setting["changed_at_ms"] = 100.into();
        setting["changed_on"] = MACHINES[1].into();
    }
    if let Some(fleet) = fleet {
        setting["fleet"] = fleet.into();
    }
    setting
}

/// An answer that says nothing but how the switch stands.
pub fn switched(on: bool, position: i64) -> Value {
    json!({"packages": [], "auto_updates": setting(on, position, Some(FLEET))})
}

pub fn notice(seq: u64) -> Body {
    let cursor = json!({"incarnation": "0123456789abcdef", "seq": seq});
    bytes(&json!({"kind": "resync", "cursor": cursor}))
}

/// The phone, with everything that is under way.
#[derive(Default)]
pub struct Phone {
    pub catalog: Catalog,
    pub now: Millis,
    pub fetches: Vec<(FetchId, String)>,
    pub reads: Vec<(AskId, ComputerKey)>,
    pub watches: Vec<(WatchId, ComputerKey)>,
    pub switches: Vec<(CallId, ComputerKey, SwitchChange)>,
    pub kept: Vec<Kept>,
    pub notes: Vec<String>,
}

impl Phone {
    /// With so many computers, and nothing else yet.
    pub fn new(computers: usize) -> Self {
        let mut phone = Self::default();
        phone.event(Event::Computers((0..computers).map(computer).collect()));
        phone
    }

    /// The catalog is open, each computer has a session and lets the phone do everything.
    pub fn open(computers: usize) -> Self {
        let mut phone = Self::new(computers);
        for index in 0..computers {
            phone.session(index);
        }
        phone.event(Event::Opens);
        phone
    }

    /// The same, and all have answered: the registry with these rows, and each computer with its own.
    pub fn read(listings: &[Value], computers: &[Value]) -> Self {
        let mut phone = Self::open(computers.len());
        phone.lists(listings);
        for (index, answer) in computers.iter().enumerate() {
            phone.says(index, answer);
        }
        phone
    }

    pub fn time(&self) -> Now {
        Now {
            steady: self.now,
            real: REAL + self.now,
        }
    }

    pub fn event(&mut self, event: Event) {
        for order in self.catalog.handle(event, self.time()) {
            match order {
                Order::Fetch { fetch, path, time } => {
                    assert_eq!(time, 30 * SECOND);
                    self.fetches.push((fetch, path));
                }
                Order::ForgetFetch(fetch) => self.fetches.retain(|(one, _)| *one != fetch),
                Order::Read {
                    ask,
                    computer,
                    call,
                    ..
                } => {
                    assert_eq!(
                        (call.service, call.operation),
                        ("entorhinal", "catalog.installed")
                    );
                    assert_eq!(call.params, "{}");
                    self.reads.push((ask, computer));
                }
                Order::ForgetRead(ask) => self.reads.retain(|(one, _)| *one != ask),
                Order::OpenWatch {
                    watch,
                    computer,
                    call,
                } => {
                    let named = (call.service, call.operation, call.params);
                    assert_eq!(named, ("entorhinal", "catalog.installed_watch", "{}"));
                    self.watches.push((watch, computer));
                }
                Order::CloseWatch(watch) => self.watches.retain(|(one, _)| *one != watch),
                Order::Switch {
                    call,
                    computer,
                    change,
                } => self.switches.push((call, computer, change)),
                Order::Keep(what) => self.kept.push(what),
                Order::Note(_, unexpected) => self.notes.push(unexpected.to_string()),
            }
        }
    }

    pub fn session(&mut self, computer: usize) {
        self.no_session(computer);
        self.event(Event::SessionUp(key(computer)));
        self.event(Event::Offers(key(computer), ALL));
    }

    pub fn no_session(&mut self, computer: usize) {
        self.reads.retain(|(_, one)| *one != key(computer));
        self.watches.retain(|(_, one)| *one != key(computer));
        self.event(Event::SessionDown(key(computer)));
    }

    /// The time passes, with every tick that is asked for.
    pub fn wait(&mut self, span: Millis) {
        let end = self.now + span;
        while let Some(at) = self.catalog.wake_at().filter(|at| *at <= end) {
            // It can be due already, when something else came just then.
            self.now = self.now.max(at);
            self.event(Event::Tick);
            let next = self.catalog.wake_at();
            assert!(
                next.is_none_or(|next| next > self.now),
                "it's woken again and again at {next:?}"
            );
        }
        self.now = end;
    }

    /// The registry answers the only request that is out.
    pub fn fetched(&mut self, fetched: Fetched) {
        let (fetch, _) = self.fetches.pop().expect("a request");
        assert_eq!(self.fetches, [], "one at a time");
        self.event(Event::Fetched(fetch, fetched));
    }

    /// One page of the registry.
    pub fn page(&mut self, rows: &[Value], cursor: Option<&str>) {
        self.fetched(Fetched::Answer(200, public(rows, cursor)));
    }

    /// The whole list of the registry, on one page.
    pub fn lists(&mut self, rows: &[Value]) {
        self.page(rows, None);
        assert_eq!(self.fetches, []);
    }

    pub fn came(&mut self, computer: usize, came: Came) {
        let at = self.reads.iter().position(|(_, one)| *one == key(computer));
        let (ask, _) = self.reads.remove(at.expect("a reading"));
        self.event(Event::Heard(ask, came));
    }

    /// The computer answers the reading that is out.
    pub fn says(&mut self, computer: usize, answer: &Value) {
        self.came(computer, Came::Answer(bytes(answer)));
    }

    pub fn is_read(&self, computer: usize) -> bool {
        self.reads.iter().any(|(_, one)| *one == key(computer))
    }

    pub fn watch(&self, computer: usize) -> Option<WatchId> {
        let mut watches = self.watches.iter();
        watches
            .find(|(_, one)| *one == key(computer))
            .map(|(watch, _)| *watch)
    }

    pub fn notices(&mut self, computer: usize, seq: u64) {
        let watch = self.watch(computer).expect("a watch");
        self.event(Event::Noticed(watch, notice(seq)));
    }

    /// The computer says that something has changed, and answers a moment later.
    pub fn changes(&mut self, computer: usize, seq: u64, answer: &Value) {
        self.wait(3 * SECOND);
        self.notices(computer, seq);
        self.says(computer, answer);
    }

    pub fn list(&self) -> List {
        self.catalog.list()
    }

    /// The names of the packages, in their order.
    pub fn names(&self) -> Vec<String> {
        let rows = self.list().rows;
        rows.iter().map(|row| row.id.name.to_string()).collect()
    }

    pub fn row(&self, name: &str) -> Arc<Row> {
        let rows = self.list().rows;
        let mut found = rows.iter().filter(|row| *row.id.name == *name);
        let row = found.next().expect("a row").clone();
        assert!(found.next().is_none(), "{name} stands there twice");
        row
    }

    pub fn package(&self, name: &str) -> Package {
        let row = self.row(name);
        self.catalog.package(&row.id).expect("a page")
    }

    pub fn switch(&self) -> Switch {
        self.list().switch.expect("a computer")
    }

    pub fn looks(&mut self, filter: Filter, search: &str) {
        self.event(Event::Looks(View {
            filter,
            search: search.into(),
            top: None,
        }));
    }
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn one_of<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

/// Runs a test with many random cases. A failing one says which it was.
pub fn cases(count: u64, mut run: impl FnMut(&mut Random)) {
    struct Name(u64);
    impl Drop for Name {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!("this was case {}", self.0);
            }
        }
    }
    for case in 0..count {
        let _name = Name(case);
        run(&mut Random(case.wrapping_mul(0xD6E8_FEB8_6659_FD93)));
    }
}
