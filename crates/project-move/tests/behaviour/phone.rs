//! An app with one page and a computer that answers at once, for stories that a person can read.

use project_move::{
    ASSIGN, Came, Computer as On, Move, Offers, Order, PREVIEW, SendId, Sheet, View,
};
use sentences::{Language, text};
use serde_json::Value;

use crate::computer::{Computer, PROJECT};

pub const BOTH: Offers = Offers {
    preview: true,
    assign: true,
};

pub fn studio() -> On {
    On::Other {
        id: "birch".into(),
        name: "studio".into(),
    }
}

pub struct Phone {
    pub page: Move,
    pub computer: Computer,
    pub now: i64,
    keys: u32,
}

/// A request that hasn't come to the computer yet.
#[derive(Clone, Debug)]
pub struct Sent {
    pub id: SendId,
    pub key: String,
    pub params: Value,
}

impl Phone {
    /// The page is open, and the list was read.
    pub fn new(computer: Computer) -> Self {
        Self::of(computer, Language::English)
    }

    pub fn of(computer: Computer, language: Language) -> Self {
        let mut phone = Self {
            page: Move::new(PROJECT, "Harbour walk", studio(), language),
            computer,
            now: 1_000,
            keys: 0,
        };
        phone.page.set_offers(BOTH);
        let orders = phone.page.opens();
        assert_eq!(phone.does(orders).len(), 0);
        phone
    }

    /// Everything but a move is answered at once. What's left are the moves.
    pub fn does(&mut self, orders: Vec<Order>) -> Vec<Sent> {
        let mut sent = Vec::new();
        for order in orders {
            match order {
                Order::ReadPlaces => self.reads(),
                Order::Preview { id, params } => {
                    let answer = self.computer.answers(PREVIEW, &params).to_string();
                    let orders = self.page.previewed(&id, Came::Said(answer.as_bytes()));
                    sent.extend(self.does(orders));
                }
                Order::Send { id, key, params } => sent.push(Sent { id, key, params }),
            }
        }
        sent
    }

    pub fn reads(&mut self) {
        let list = self.computer.places().to_string();
        self.page.set_places(Came::Said(list.as_bytes()));
    }

    /// From the row to the sheet for this workspace.
    pub fn asks_for(&mut self, workspace: &str) -> Sheet {
        self.page.changes();
        let orders = self.page.chooses(workspace);
        assert_eq!(orders.len(), 1);
        assert!(self.does(orders).is_empty());
        self.sheet()
    }

    pub fn view(&self) -> View {
        self.page.view()
    }

    pub fn sheet(&self) -> Sheet {
        self.view().sheet.expect("a sheet")
    }

    /// Presses the main button of the sheet that stands there, and returns what goes out to move the project.
    pub fn presses(&mut self) -> Vec<Sent> {
        self.keys += 1;
        let key = format!("press-{}", self.keys);
        let orders = self.page.presses(self.sheet().number, &key);
        self.does(orders)
    }

    /// The same for a press that has to go out.
    pub fn moves(&mut self) -> Sent {
        let mut sent = self.presses();
        assert_eq!(sent.len(), 1);
        sent.remove(0)
    }

    /// With a key of its own, where two pages would count the same.
    pub fn presses_as(&mut self, key: &str) -> Sent {
        let orders = self.page.presses(self.sheet().number, key);
        self.does(orders).remove(0)
    }

    pub fn arrives(&mut self, sent: &Sent) -> Value {
        self.computer.answers(ASSIGN, &sent.params)
    }

    pub fn hears(&mut self, sent: &Sent, answer: &Value) {
        let answer = answer.to_string();
        self.ends(sent, Came::Said(answer.as_bytes()));
    }

    pub fn ends(&mut self, sent: &Sent, came: Came<'_>) {
        let orders = self.page.ended(self.now, &sent.id, came);
        assert!(self.does(orders).is_empty(), "something went out by itself");
    }

    /// The computer does it and the phone hears of it.
    pub fn goes_well(&mut self, sent: &Sent) {
        let answer = self.arrives(sent);
        self.hears(sent, &answer);
    }

    /// Lets the seconds pass one by one. Returns how often the list was read.
    pub fn passes(&mut self, seconds: i64) -> usize {
        let mut reads = 0;
        for _ in 0..seconds {
            self.now += 1_000;
            let orders = self.page.time(self.now);
            reads += orders.len();
            assert!(self.does(orders).is_empty(), "something went out by itself");
        }
        reads
    }

    pub fn place(&self) -> String {
        self.view()
            .row
            .name
            .map_or_else(|| "(nobody knows)".into(), |name| text(&name))
    }
}

pub fn says(sheet: &Sheet) -> Vec<String> {
    sheet.says.iter().map(text).collect()
}

/// What stands on the main button, if it can be pressed.
pub fn button(sheet: &Sheet) -> Option<String> {
    let main = sheet.main.as_ref().filter(|main| main.can_press)?;
    Some(text(&main.says))
}
