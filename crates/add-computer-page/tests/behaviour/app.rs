//! An app that does what it's told, and the values that the tests use.

use add_computer_page::{
    Adding, Approved, Asked, Button, CheckBy, Checked, Computer, Device, Do, Event, Exchanged,
    Found, Kept, Member, Network, On, Page, Place, Prepared, Press, Receipt, Sent, Steady, System,
    TheirName,
    words::{self, Clock},
};
use chrono::{FixedOffset, TimeZone as _, Utc};
use sentences::{Language, Piece, Sentence, TimeForm};

pub const PHONE: On = On {
    device: Device::Phone,
    system: System::Apple,
    check: CheckBy::Icon,
    camera: true,
};
pub const COMPUTER: On = On {
    device: Device::Computer,
    system: System::Computer,
    check: CheckBy::ThenVerify,
    camera: false,
};
pub const REQUEST: &str = "01R0TM1Z40N4AJ14CY7P2E4WWX";
pub const DIGITS: &str = "4711 8302 5519";
/// A code as the camera reads it, with 43 characters behind the point.
pub const SCANNED: &str =
    "https://cortexkit.io/add#4711.AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";
/// 18:42 in Madrid, in winter.
pub const AT_1842: i64 = 1_798_738_920_000;

/// The sentence as an app shows it that writes 24 hours, for somebody in Madrid.
pub fn shown(sentence: &Sentence) -> String {
    let mut sentence = sentence.clone();
    for piece in &mut sentence.pieces {
        if let Piece::Time { at, form } = piece {
            assert_eq!(*form, TimeForm::Clock);
            let at = madrid().timestamp_millis_opt(*at).unwrap();
            *piece = Piece::Words(at.naive_local().format("%H:%M").to_string());
        }
    }
    sentences::text(&sentence)
}

pub fn madrid() -> FixedOffset {
    FixedOffset::east_opt(3_600).unwrap()
}

pub fn computer(key: &str, name: &str, on_now: bool) -> Computer {
    Computer {
        key: key.into(),
        name: name.into(),
        on_now,
        same_machine: false,
        takes_yes: true,
        asks_there: false,
    }
}

pub fn two() -> Vec<Computer> {
    vec![
        computer("aaaa1111", "mac-studio", true),
        computer("bbbb2222", "Test VM", false),
    ]
}

pub fn frankfurt() -> Network {
    Network::Other(Place {
        city: Some("Frankfurt".into()),
        country: Some("Germany".into()),
    })
}

/// The page as somebody reads it, a line for each sentence.
pub fn read(page: &Page) -> Vec<String> {
    let clock = Clock {
        now: AT_1842 - 600_000,
        zone: &madrid(),
    };
    let words = words::page(Language::English, page, &clock);
    let mut out = vec![shown(&words.title)];
    out.extend(words.strong.iter().map(shown));
    out.extend(words.texts.iter().map(shown));
    out.extend(words.heading.iter().map(shown));
    for row in &words.rows {
        let says = row.says.as_ref().map(shown).unwrap_or_default();
        out.push(format!("- {} | {says}", shown(&row.name)));
    }
    out.extend(words.below.iter().map(shown));
    out.extend(words.note.iter().map(shown));
    let button = |words: &Option<sentences::Sentence>, button: Option<Button>| {
        let (words, button) = (words.as_ref()?, button?);
        let gray = if button.works { "" } else { " (gray)" };
        Some(format!("[{}]{gray}", shown(words)))
    };
    out.extend(button(&words.main, page.main));
    out.extend(button(&words.second, page.second));
    out
}

pub struct App {
    pub adding: Adding,
    pub now: Steady,
}

/// The number of the only order that fits.
macro_rules! number {
    ($orders:expr, $kind:ident) => {{
        let orders = &$orders;
        let mut found = orders.iter().filter_map(|order| match order {
            add_computer_page::Do::$kind { number, .. } => Some(*number),
            _ => None,
        });
        let number = found
            .next()
            .unwrap_or_else(|| panic!("no {} in {orders:?}", stringify!($kind)));
        assert!(found.next().is_none(), "twice: {orders:?}");
        number
    }};
}
pub(crate) use number;

impl App {
    pub fn new(on: On) -> Self {
        Self {
            adding: Adding::new(on),
            now: 1_000_000,
        }
    }

    /// An app that begins at the question, with the orders of the first moment.
    pub fn begun(on: On, asked: Asked) -> (Self, Vec<Do>) {
        let mut app = Self {
            adding: Adding::question(on, asked),
            now: 1_000_000,
        };
        assert_eq!(app.adding.wakes_at(), Some(0));
        let orders = app.give(Event::Woke);
        (app, orders)
    }

    /// An app that begins with what was stored, on a clock that begins anew.
    pub fn restarted(on: On, kept: &Kept) -> (Self, Vec<Do>) {
        let kept = Kept::from_text(&kept.to_text());
        let mut app = Self {
            adding: Adding::kept(on, kept),
            now: 5,
        };
        assert_eq!(app.adding.wakes_at(), Some(0));
        let orders = app.give(Event::Woke);
        (app, orders)
    }

    pub fn give(&mut self, event: Event) -> Vec<Do> {
        self.adding.handle(self.now, event)
    }

    /// Lets time go by, and wakes the crate each time that it wants to.
    pub fn wait(&mut self, ms: Steady) -> Vec<Do> {
        let end = self.now + ms;
        let mut orders = Vec::new();
        while let Some(at) = self.adding.wakes_at().filter(|at| *at <= end) {
            self.now = self.now.max(at);
            orders.extend(self.give(Event::Woke));
        }
        self.now = end;
        orders
    }

    pub fn button(&self, press: Press) -> Button {
        let page = self.adding.page();
        [page.main, page.second]
            .into_iter()
            .flatten()
            .find(|button| button.press == press)
            .unwrap_or_else(|| panic!("no {press:?} on {page:?}"))
    }

    pub fn press(&mut self, press: Press) -> Vec<Do> {
        let button = self.button(press);
        assert!(button.works, "{press:?} is gray");
        self.give(Event::Pressed(button.key))
    }

    pub fn reads(&self) -> Vec<String> {
        read(&self.adding.page())
    }

    #[track_caller]
    pub fn assert_reads(&self, line: &str) {
        let lines = self.reads();
        assert!(
            lines.iter().any(|one| one == line),
            "{line:?} isn't in {lines:#?}"
        );
    }

    /// Up to the running exchange. Gives its number.
    pub fn exchange(&mut self) -> u64 {
        let event = if self.adding.page().field == Some(add_computer_page::Field::Scanner) {
            Event::Scanned(SCANNED.into())
        } else {
            Event::Typed(DIGITS.into())
        };
        let orders = self.give(event);
        let number = number!(orders, LookUp);
        let orders = self.give(Event::Found(number, taken()));
        number!(orders, Exchange)
    }

    /// Up to the order to prepare. Gives the number of the exchange and the orders.
    pub fn meet(&mut self, name: &str, member: Member, network: Option<Network>) -> (u64, Vec<Do>) {
        let exchange = self.exchange();
        let met = Exchanged::Met {
            name: name.into(),
            member,
            network,
        };
        (exchange, self.give(Event::Exchanged(exchange, met)))
    }

    /// Up to the question. Gives the number of the exchange.
    pub fn ask(&mut self, network: Option<Network>, paired: Vec<Computer>) -> u64 {
        self.give(Event::Paired(paired));
        let (exchange, orders) = self.meet("Test Mac", Member::New, network);
        self.give(Event::Prepared(number!(orders, Prepare), Prepared::Ready));
        exchange
    }

    /// The person says yes, with as many presses as it takes. Gives the number of the check.
    pub fn say_yes(&mut self) -> u64 {
        let first = self.adding.page().main.unwrap().press;
        let mut orders = self.press(first);
        if matches!(first, Press::AddAnyway | Press::ConnectAnyway) {
            assert!(orders.is_empty());
            self.now += 500;
            let second = self.adding.page().main.unwrap().press;
            orders = self.press(second);
        }
        number!(orders, Check)
    }

    /// Up to the sent decision. Gives what was stored and the number for the receipt.
    pub fn send(&mut self) -> (Kept, u64) {
        let check = self.say_yes();
        let orders = self.give(Event::Checked(check, Checked::Passed));
        let kept = kept(&orders);
        let orders = self.give(Event::Stored(number!(orders, Store), true));
        let receipt = number!(orders, AwaitReceipt);
        self.give(Event::Sent(number!(orders, Send), Sent::Arrived));
        (kept, receipt)
    }

    /// Up to the running approval, with the signed statements on their way, too. Gives what was stored, and the orders.
    pub fn approve(&mut self) -> (Kept, Vec<Do>) {
        let (_, receipt) = self.send();
        let orders = self.give(Event::Receipt(receipt, Receipt::Stored));
        let kept = kept(&orders);
        let orders = self.give(Event::Stored(number!(orders, Store), true));
        (kept, self.and_the_approval(orders))
    }

    /// Nothing answers to the signed statements in these orders, so the approval follows after its five seconds.
    pub fn and_the_approval(&mut self, mut orders: Vec<Do>) -> Vec<Do> {
        number!(orders, HandOut);
        assert!(
            !orders
                .iter()
                .any(|order| matches!(order, Do::Approve { .. }))
        );
        orders.extend(self.wait(5_000));
        orders
    }

    /// Up to “Done”. Gives the orders of the last step.
    pub fn done(&mut self, works_in_ms: u64) -> Vec<Do> {
        let (_, orders) = self.approve();
        self.give(Event::HandedOut(number!(orders, HandOut), Sent::Arrived));
        self.give(Event::Approved(
            number!(orders, Approve),
            added(works_in_ms),
        ))
    }
}

/// What is known of a new computer whose question stood already.
pub fn asked(network: Option<Network>) -> Asked {
    Asked {
        request: REQUEST.into(),
        ends_in_ms: 400_000,
        name: "Test Mac".into(),
        member: Member::New,
        network,
        computers: two(),
    }
}

pub fn taken() -> Found {
    Found::Taken {
        request: REQUEST.into(),
        ends_in_ms: 600_000,
    }
}

pub fn added(works_in_ms: u64) -> Approved {
    Approved::Added {
        works_at: AT_1842,
        works_in_ms,
    }
}

pub fn kept(orders: &[Do]) -> Kept {
    let mut found = orders.iter().filter_map(|order| match order {
        Do::Store { kept, .. } => Some(kept.clone()),
        _ => None,
    });
    let kept = found
        .next()
        .unwrap_or_else(|| panic!("nothing stored in {orders:?}"));
    assert!(found.next().is_none(), "stored twice: {orders:?}");
    kept
}

pub fn request() -> String {
    REQUEST.into()
}

pub fn name(name: &str) -> TheirName {
    name.into()
}

#[test]
fn the_moment_of_the_tests_is_1842_in_madrid() {
    use chrono::TimeZone as _;
    let at = Utc.timestamp_millis_opt(AT_1842).unwrap();
    assert_eq!(
        at.with_timezone(&madrid()).format("%H:%M").to_string(),
        "18:42"
    );
}
