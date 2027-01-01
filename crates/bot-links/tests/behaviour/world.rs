//! Invented answers that a test changes, and short ways to read a page.

use bot_links::{
    Beside, BotPage, Button, Change, Computer, Device, Does, Fonso, Service, Source, Sources, bot,
    chats::List, github, words,
};
use chrono::Utc;
use sentences::{Language, Sentence, text};
use serde_json::{Value, json};

/// 1 January 2027, 07:53 UTC.
pub const NOW: i64 = 1_798_790_000_000;
pub const DAY: i64 = 86_400_000;

pub fn say(sentence: &Sentence) -> String {
    text(sentence)
}

pub fn fonso_on(id: &str, name: &str, device: Device) -> Fonso {
    Fonso {
        id: id.into(),
        name: name.into(),
        computer: Computer {
            id: "birch".into(),
            name: "studio".into(),
        },
        device,
    }
}

pub fn clio() -> Fonso {
    fonso_on("agent_clio", "Clio", Device::ItsComputer)
}

pub fn juniper() -> Fonso {
    fonso_on("agent_juniper", "Juniper", Device::ItsComputer)
}

/// An answer of Chat Bots that a test puts together.
#[derive(Clone)]
pub struct Chats(pub Value);

impl Chats {
    /// Every service is offered, the person is confirmed everywhere, and there are no bots.
    pub fn empty() -> Self {
        let per_bot = |service: &str| {
            json!({"service": service, "connect": "per_bot", "owner_confirmed": true,
                "owner_requests": true})
        };
        Self(json!({
            "revision": 1, "who_can_ask": "allowed",
            "services": [per_bot("telegram"), per_bot("discord"), {
                "service": "slack", "connect": "workspace", "owner_confirmed": true, "owner_requests": true,
                "workspace": {"state": "connected", "name": "Orchard"},
                "create_app_url": "https://api.slack.com/apps?new_app=1",
            }],
            "bots": [], "people": [],
        }))
    }

    pub fn with_bot(mut self, service: &str, more: Value) -> Self {
        let mut bot = json!({"bot_id": format!("cb_{service}"), "service": service, "agent_id": "agent_clio",
            "name": "Clio", "state": "connected"});
        merge(&mut bot, more);
        self.0["bots"].as_array_mut().unwrap().push(bot);
        self
    }

    /// A bot that isn't connected, for this reason.
    pub fn with_state(self, service: &str, state: &str, reason: &str) -> Self {
        self.with_bot(service, json!({"state": state, "reason": reason}))
    }

    pub fn with_person(mut self, service: &str, role: &str, name: &str, more: Value) -> Self {
        let mut person = json!({"person_id": format!("cp_{name}"), "service": service, "name": name,
            "role": role, "fonsos": ["agent_clio"], "since_ms": NOW - 4 * DAY});
        merge(&mut person, more);
        self.0["people"].as_array_mut().unwrap().push(person);
        self
    }

    pub fn service(&mut self, service: &str) -> &mut Value {
        let all = self.0["services"].as_array_mut().unwrap();
        all.iter_mut()
            .find(|one| one["service"] == service)
            .unwrap()
    }

    pub fn owner_unknown(mut self, service: &str) -> Self {
        self.service(service)["owner_confirmed"] = json!(false);
        self
    }

    pub fn workspace(mut self, state: &str) -> Self {
        self.service("slack")["workspace"] = json!({"state": state, "name": "Orchard"});
        self
    }

    pub fn person(&mut self, id: &str) -> &mut Value {
        let all = self.0["people"].as_array_mut().unwrap();
        all.iter_mut().find(|one| one["person_id"] == id).unwrap()
    }

    pub fn bot(&mut self, id: &str) -> &mut Value {
        let all = self.0["bots"].as_array_mut().unwrap();
        all.iter_mut().find(|one| one["bot_id"] == id).unwrap()
    }

    pub fn without(mut self, member: &str, id: &str) -> Self {
        let all = self.0[member].as_array_mut().unwrap();
        all.retain(|one| one["bot_id"] != id && one["person_id"] != id);
        self
    }

    pub fn read(&self) -> List {
        List::read(self.0.to_string().as_bytes()).unwrap()
    }
}

pub fn merge(into: &mut Value, more: Value) {
    let Value::Object(more) = more else { panic!() };
    for (member, value) in more {
        into[member] = value;
    }
}

pub fn github(answer: Value) -> github::Bot {
    github::Bot::read(answer.to_string().as_bytes()).unwrap()
}

pub fn sources<'a>(github: Source<'a, github::Bot>, chats: Source<'a, List>) -> Sources<'a> {
    Sources {
        github,
        chats,
        beside: Beside::default(),
    }
}

pub fn only_chats(list: &List) -> Sources<'_> {
    sources(Source::NotOffered, Source::Said(list))
}

/// What stands on the page: a line for each row and each place without a bot.
pub fn page_lines(fonso: &Fonso, sources: &Sources<'_>) -> Vec<String> {
    lines_in(Language::English, fonso, sources)
}

pub fn lines_in(l: Language, fonso: &Fonso, sources: &Sources<'_>) -> Vec<String> {
    let page = bot_links::page(fonso, sources);
    let words = words::page(l, &page);
    let mut out = Vec::new();
    for (row, shown) in words.rows.iter().zip(&page.rows) {
        let end = row.attention.as_ref().map(say);
        let mark = if shown.needs_person { " (!)" } else { "" };
        let end = end.map_or_else(String::new, |end| format!(" | {end}"));
        out.push(format!("{}: {}{end}{mark}", say(&row.name), say(&row.says)));
    }
    for (offer, shown) in words.offers.iter().zip(&page.not_linked) {
        let note = offer.note.as_ref().map(say);
        let button = offer.connect.as_ref().map(|one| format!("[{}]", say(one)));
        assert_eq!(button.is_some(), shown.connect.is_some());
        let parts = [Some(say(&offer.says)), note, button];
        let parts: Vec<_> = parts.into_iter().flatten().collect();
        out.push(format!("+ {}: {}", say(&offer.name), parts.join(" | ")));
    }
    out.extend(words.trouble.iter().map(|one| format!("? {}", say(one))));
    out
}

pub fn clock() -> words::Clock<'static, Utc> {
    words::Clock {
        now: NOW,
        zone: &Utc,
    }
}

pub fn behind(fonso: &Fonso, list: &List, id: &str) -> BotPage {
    bot(fonso, list, id).unwrap()
}

pub fn label(button: &Button) -> String {
    label_in(Language::English, button)
}

pub fn label_in(l: Language, button: &Button) -> String {
    let check = if button.asks_check() { " (check)" } else { "" };
    format!("[{}{check}]", say(&words::button(l, button)))
}

/// The change behind a button, also behind the yes of its question.
pub fn change(button: &Button) -> Change {
    match &button.does {
        Does::Send(change) => change.clone(),
        Does::Ask(question) => change(&question.yes),
        other => panic!("it changes nothing: {other:?}"),
    }
}

pub fn body(change: &Change) -> Value {
    serde_json::from_str(&change.request().body).unwrap()
}

/// The first button of this label, in a row or behind its menu.
pub fn find<'a>(buttons: impl IntoIterator<Item = &'a Button>, wanted: &str) -> &'a Button {
    let all: Vec<_> = buttons.into_iter().collect();
    let found = all
        .iter()
        .find(|one| say(&words::button(Language::English, one)) == wanted);
    found.unwrap_or_else(|| panic!("no button {wanted}"))
}

/// The button of somebody on a bot's page.
pub fn of_person(list: &List, service: Service, at: usize, wanted: &str) -> Button {
    let page = behind(
        &clio(),
        list,
        &format!("cb_{}", service.name().to_lowercase()),
    );
    let all: Vec<_> = page.people.iter().chain(&page.ignored).collect();
    find(all[at].buttons.iter().chain(&all[at].more), wanted).clone()
}
