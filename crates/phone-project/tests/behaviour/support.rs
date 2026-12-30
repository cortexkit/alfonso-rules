//! A page with its computer, which answers at once unless a test wants something else.

pub use phone_project::*;
pub use serde_json::{Value, json};

pub use crate::computer::*;

pub const ALL: Offers = Offers {
    set_kind: true,
    preview: true,
    set_pack: true,
    clear_pack: true,
};

pub struct Phone {
    pub page: Project,
    pub computer: Computer,
}

impl Phone {
    /// A page that has read everything.
    pub fn with(kind: Option<&str>, pack: Option<&str>) -> Self {
        let mut computer = Computer::new(true);
        computer.becomes(stand(kind, pack));
        let mut phone = Self {
            page: Project::new(PROJECT, "studio"),
            computer,
        };
        phone.page.set_offers(ALL);
        let todo = phone.page.read();
        assert_eq!(phone.settles(todo), None);
        phone
    }

    /// The computer answers every question, also those that follow. Gives the change that goes out.
    pub fn settles(&mut self, todo: Todo) -> Option<Call> {
        let mut call = todo.call;
        let mut asks = todo.asks;
        while !asks.is_empty() {
            let ask = asks.remove(0);
            let todo = self.answers(&ask);
            assert_eq!(todo.unexpected, None);
            assert!(
                call.is_none() || todo.call.is_none(),
                "one change at a time"
            );
            call = call.or(todo.call);
            asks.extend(todo.asks);
        }
        call
    }

    pub fn answers(&mut self, ask: &Ask) -> Todo {
        let reply = self.computer.reads(ask.operation, &ask.params);
        hears(&mut self.page, ask.id, &reply)
    }

    pub fn reads(&mut self) {
        let todo = self.page.read();
        assert_eq!(self.settles(todo), None);
    }

    /// The person chooses this and gets the question.
    #[track_caller]
    pub fn chooses(&mut self, wish: &Wish) -> Question {
        let todo = self.page.choose(wish);
        assert_eq!(self.settles(todo), None);
        match self.page.page().step {
            Some(Step::Ask(question)) => question,
            other => panic!("no question: {other:?}"),
        }
    }

    /// The person chooses this and says yes, and the change goes out.
    #[track_caller]
    pub fn goes(&mut self, wish: &Wish) -> Call {
        let question = self.chooses(wish);
        let todo = self.page.confirm(question.id);
        self.settles(todo).expect("it goes out")
    }

    /// The computer writes the change, and the phone hears of it.
    pub fn is_saved(&mut self, call: &Call) {
        let (operation, params) = request(&call.change, &format!("key {:?}", call.id));
        assert!(self.computer.arrives(operation, &params).is_none());
        let reply = self.computer.verified(true).expect("it's written");
        let todo = (self.page).ended(call.id, End::Answer(reply.to_string().as_bytes()));
        assert_eq!(self.settles(todo), None);
    }

    pub fn changes(&mut self, wish: &Wish) {
        let call = self.goes(wish);
        self.is_saved(&call);
        assert_eq!(self.ending(), Ending::Saved);
    }

    #[track_caller]
    pub fn ending(&self) -> Ending {
        match self.page.page().step {
            Some(Step::Ended { ending, .. }) => ending,
            other => panic!("it hasn't ended: {other:?}"),
        }
    }
}

/// Hands an answer or the code of a refusal to the page.
pub fn hears(page: &mut Project, ask: AskId, reply: &Reply) -> Todo {
    match reply {
        Ok(result) => page.heard(
            ask,
            Came::Answer(json!({ "result": result }).to_string().as_bytes()),
        ),
        Err(code) => page.heard(ask, Came::Refused(code)),
    }
}

/// A change as it reaches the computer.
pub fn request(change: &Change, key: &str) -> (&'static str, String) {
    let (operation, params) = match change {
        Change::Kind(kind) => (
            "project.set_domain",
            json!({"project_id": PROJECT, "domain": kind.as_deref(), "request_key": key}),
        ),
        Change::Pack(pack) => (
            "project.set_pack",
            json!({"project_id": PROJECT, "name": *pack.name, "version": *pack.version, "request_key": key}),
        ),
        Change::DefaultPack => (
            "project.clear_pack",
            json!({"project_id": PROJECT, "request_key": key}),
        ),
    };
    (operation, params.to_string())
}

pub fn stand(kind: Option<&str>, pack: Option<&str>) -> Stand {
    Stand {
        kind: kind.map(Into::into),
        pack: pack.map(Into::into),
    }
}

pub fn kind(id: &str) -> Wish {
    Wish::Kind(Some(id.into()))
}

pub fn pack(name: &str) -> Wish {
    Wish::Pack(pack_id(name, "1.0.0"))
}

pub fn pack_id(name: &str, version: &str) -> PackId {
    PackId {
        name: name.into(),
        version: version.into(),
    }
}

pub fn refused(why: Refusal, code: &str) -> Ending {
    Ending::Refused {
        why,
        code: Some(code.into()),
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

/// Runs a test with these random cases. A failing one says which it was.
pub fn cases(all: std::ops::Range<u64>, mut run: impl FnMut(&mut Random)) {
    struct Name(u64);
    impl Drop for Name {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!("this was case {}", self.0);
            }
        }
    }
    for case in all {
        let _name = Name(case);
        run(&mut Random(case.wrapping_mul(0xD6E8_FEB8_6659_FD93)));
    }
}
