//! A phone with one or two computers, and lists for them.

use phone_folders::*;
use serde_json::{Value, json};

pub fn key(name: &str) -> ComputerKey {
    ComputerKey::from(name)
}

pub fn studio() -> ComputerKey {
    key("studio")
}

pub fn session(number: u64) -> Session {
    Session {
        number,
        lists: true,
        approves_projects: true,
        approves_workspaces: true,
    }
}

/// The number of a registration, as a computer writes it.
pub fn epoch(number: u32) -> String {
    format!("{number:032x}")
}

/// A folder of a project: its path, the number of its registration and the word for its state.
pub fn record(path: &str, number: u32, state: &str) -> Value {
    json!({
        "root": path, "identity": "bound", "registrationEpoch": epoch(number),
        "fileId": format!("unix:1:{number}"), "approval": {"journalSeq": null, "state": state},
    })
}

pub fn project(id: &str, name: &str, records: Vec<Value>) -> Value {
    let roots: Vec<Value> = records.iter().map(|it| it["root"].clone()).collect();
    json!({"projectId": id, "name": name, "implicit": false, "roots": roots, "rootRecords": records})
}

pub fn workspace(id: &str, name: &str, path: &str, file: &str, state: &str) -> Value {
    json!({
        "workspaceId": id, "name": name, "root": path, "fileId": file, "approval": {"state": state},
    })
}

pub fn list(workspaces: Vec<Value>, projects: Vec<Value>) -> Value {
    json!({"result": {"generation": 1, "workspaces": workspaces, "projects": projects}})
}

/// The list with one project folder.
pub fn garden(number: u32, state: &str) -> Value {
    let records = vec![record("/work/garden", number, state)];
    list(vec![], vec![project("pj-garden", "Garden", records)])
}

/// The words of a path or a name, with every code in brackets.
pub fn words(parts: &[Part]) -> String {
    let one = |part: &Part| match part {
        Part::Words(words) => words.clone(),
        Part::Code(code) => format!("[{code}]"),
        Part::Lookalike(text) => text.clone(),
    };
    parts.iter().map(one).collect()
}

pub fn path(steps: &[PathStep]) -> String {
    steps.iter().map(|step| words(&step.parts)).collect()
}

/// The page of one computer, whose questions are answered by hand.
pub struct Phone {
    pub folders: Folders,
    pub asks: Vec<AskId>,
    pub calls: Vec<Call>,
}

impl Phone {
    /// With the page of studio open, and its list read.
    pub fn with(list: &Value) -> Self {
        let mut phone = Self::before();
        phone.event(Event::Open(studio()));
        phone.hears(list);
        phone
    }

    /// Studio is there, and no page is open.
    pub fn before() -> Self {
        let mut phone = Self {
            folders: Folders::new(),
            asks: Vec::new(),
            calls: Vec::new(),
        };
        phone.session(Some(session(1)));
        phone
    }

    pub fn event(&mut self, event: Event<'_>) {
        for order in self.folders.handle(event) {
            match order {
                Order::Ask { id, .. } => self.asks.push(id),
                Order::Approve(call) => self.calls.push(call),
            }
        }
    }

    pub fn session(&mut self, session: Option<Session>) {
        let key = studio();
        self.event(Event::Computers(vec![Computer { key, session }]));
    }

    /// The oldest question is answered with this.
    pub fn hears(&mut self, list: &Value) {
        let id = self.asks.remove(0);
        self.event(Event::Heard(id, Came::Answer(list.to_string().as_bytes())));
    }

    pub fn hears_nothing(&mut self) {
        let id = self.asks.remove(0);
        self.event(Event::Heard(id, Came::NoAnswer));
    }

    pub fn page(&self) -> Page {
        self.folders.page().expect("a page is open")
    }

    /// The only row.
    pub fn row(&self) -> Row {
        let page = self.page();
        let mut rows = page.workspaces.into_iter().chain(page.projects);
        let row = rows.next().expect("a row");
        assert_eq!(rows.next(), None);
        row
    }

    /// Taps on "Approve…" of the only row.
    pub fn press(&mut self) {
        let key = self.row().key;
        self.event(Event::Press(key));
    }

    pub fn sheet(&self) -> Sheet {
        self.page().sheet.expect("a sheet is open")
    }

    /// The whole way of the person until the approval is out.
    pub fn approves(&mut self, list: &Value) -> Call {
        self.press();
        self.hears(list);
        let sheet = self.sheet();
        assert_eq!(sheet.state, SheetState::Ready);
        self.event(Event::Approve(sheet.id));
        self.calls.pop().expect("it's out")
    }

    pub fn ends(&mut self, call: &Call, end: End<'_>) {
        self.event(Event::Ended(call.id, end));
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
}
