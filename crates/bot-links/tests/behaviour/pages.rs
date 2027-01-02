//! Every sentence in every language, in files that a person can read.
//!
//! After a change of words: `WRITE_BOT_LINKS=1 cargo test -p bot-links pages`, then read the difference.

use std::{collections::BTreeSet, fmt::Write as _, fs, path::Path};

use bot_links::{
    BotPage, Button, Change, Device, Does, Question, Said, Saved, Service, Source, Sources,
    chats::List, github_bot, setup, stay_behind, token_in_use, words,
};
use sentences::{Language, Sentence};
use serde_json::{Value, json};

use crate::world::{
    Chats, DAY, NOW, behind, change, clio, clock, fonso_on, github, juniper, label_in, lines_in,
    of_person, only_chats, say, sources,
};

struct Out {
    l: Language,
    text: String,
}

impl Out {
    fn head(&mut self, title: &str) {
        let _ = writeln!(self.text, "\n# {title}");
    }

    fn line(&mut self, line: &str) {
        let _ = writeln!(self.text, "  {line}");
    }

    fn say(&mut self, sentence: &Sentence) {
        self.line(&say(sentence));
    }

    fn page(&mut self, title: &str, fonso: &bot_links::Fonso, sources: &Sources<'_>) {
        self.head(title);
        for line in lines_in(self.l, fonso, sources) {
            self.line(&line);
        }
    }

    fn buttons<'a>(&mut self, buttons: impl IntoIterator<Item = &'a Button>) {
        for button in buttons {
            self.line(&label_in(self.l, button));
            if let Does::Ask(question) = &button.does {
                self.question(question);
            }
        }
    }

    fn question(&mut self, question: &Question) {
        let words = words::question(self.l, question);
        let all = [words.title, words.text, words.yes, words.no].map(|one| say(&one));
        self.line(&format!("    ? {}", all.join(" / ")));
    }

    fn bot(&mut self, title: &str, page: &BotPage) {
        self.head(title);
        let words = words::bot(self.l, page, &clock());
        self.say(&words.says);
        for one in words.state.iter().chain(&words.heading).chain(&words.above) {
            self.say(one);
        }
        let buttons = page.open.iter().chain(&page.switch_on);
        self.buttons(buttons.chain(&page.this_is_me));
        let people = words.people.iter().zip(&page.people);
        let ignored = words.ignored_people.iter().zip(&page.ignored);
        if let Some(number) = &words.ignored {
            self.say(number);
        }
        for (words, row) in people.chain(ignored) {
            let handle = words.handle.iter();
            let parts = [&words.name].into_iter().chain(handle).chain([&words.says]);
            let parts: Vec<_> = parts.chain(&words.warnings).map(say).collect();
            self.line(&format!("- {}", parts.join(" | ")));
            self.buttons(row.buttons.iter().chain(&row.more));
        }
        if let Some(below) = &words.below {
            self.say(below);
        }
        self.buttons([&page.remove]);
    }

    fn setup(&mut self, title: &str, chats: &Chats, service: Service) {
        self.head(title);
        let fonso = fonso_on("agent_clio", "Clio", Device::Phone);
        let setup = setup(&fonso, &chats.read(), service).unwrap();
        let words = words::setup(self.l, &setup);
        self.say(&words.title);
        if let Some(trouble) = &words.trouble {
            self.say(trouble);
        }
        for (at, (words, step)) in words.steps.iter().zip(&setup.steps).enumerate() {
            self.line(&format!(
                "{}. {} ({:?})",
                at + 1,
                say(&words.title),
                step.standing
            ));
            for one in words.how.iter().chain(&words.hint) {
                self.say(one);
            }
            for field in &words.fields {
                self.line(&format!("{}: {}", say(&field.name), say(&field.place)));
            }
            self.buttons(&step.button);
        }
        if let Some(you) = &words.you {
            self.say(you);
        }
        self.buttons(&setup.stop);
    }

    fn after(&mut self, title: &str, after: &bot_links::After) {
        let words: Vec<_> = words::after(self.l, after).iter().map(say).collect();
        self.line(&format!("{title}: {}", words.join(" / ")));
    }
}

const REASONS: [(&str, &str); 15] = [
    ("connecting", "starting"),
    ("connecting", "reconnecting"),
    ("connecting", "service_unreachable"),
    ("connecting", "vault_unavailable"),
    ("connecting", "connected_elsewhere"),
    ("needs_you", "not_in_a_server"),
    ("needs_you", "approval_in_slack"),
    ("needs_you", "message_content_off"),
    ("needs_you", "create_unknown"),
    ("stopped", "token_refused"),
    ("stopped", "token_missing"),
    ("stopped", "fonso_gone"),
    ("stopped", "app_deleted"),
    ("stopped", "service_unreachable"),
    ("stopped", "switched_off"),
];

const CODES: [&str; 17] = [
    "operator_only",
    "verify_refused",
    "bad_request",
    "not_found",
    "agent_unknown",
    "already_connected",
    "token_refused",
    "token_missing",
    "vault_unavailable",
    "service_unreachable",
    "one_fonso_per_app",
    "slack_not_connected",
    "person_changed",
    "owner_is_for_all",
    "bot_switched_off",
    "store_damaged",
    "a_new_code",
];

fn the_page(out: &mut Out) {
    let bot = github(json!({"state": "ready", "slug": "clio-orchard", "repositories": ["a/b"]}));
    let list = Chats::empty()
        .with_bot("slack", json!({}))
        .with_bot("telegram", json!({"handle": "@clio_orders_bot"}))
        .with_person("slack", "waiting", "Sam", json!({}))
        .read();
    let all = sources(Source::Said(&bot), Source::Said(&list));
    let page = words::page(out.l, &bot_links::page(&clio(), &all));
    out.head("the page");
    out.say(&page.title);
    for line in lines_in(out.l, &clio(), &all) {
        out.line(&line);
    }
    out.say(&page.not_linked.unwrap());
    out.say(&page.below);
    out.page(
        "nothing can be read",
        &clio(),
        &sources(Source::Silent, Source::Silent),
    );
    out.head("at the end of the row that leads here");
    let waits = Chats::empty().with_bot("telegram", json!({}));
    let waits = waits.with_person("telegram", "waiting", "Sam", json!({}));
    let one = waits.clone().with_state("slack", "stopped", "switched_off");
    let two = one.clone().with_state("discord", "stopped", "switched_off");
    for chats in [waits, one, two] {
        let page = bot_links::page(&clio(), &only_chats(&chats.read()));
        out.say(&words::page(out.l, &page).needs_you.unwrap());
    }
    let broken = Chats::empty()
        .with_bot("discord", json!({"state": 7}))
        .workspace("later")
        .read();
    out.page("something can't be read", &clio(), &only_chats(&broken));
    let silent = Chats::empty().workspace("vault_unavailable").read();
    out.page("no bots yet, and no vault", &clio(), &only_chats(&silent));
}

fn rows(out: &mut Out) {
    out.head("a bot in a chat");
    let row = |out: &mut Out, chats: Chats| {
        let line = lines_in(out.l, &clio(), &only_chats(&chats.read())).remove(0);
        out.line(&line);
    };
    for servers in [0, 1, 3] {
        let servers = json!({"where": {"servers": servers}});
        row(out, Chats::empty().with_bot("discord", servers));
    }
    let mut unnamed = Chats::empty().with_bot("slack", json!({}));
    unnamed.service("slack")["workspace"] = json!({"state": "connected"});
    row(out, unnamed);
    for known in [true, false] {
        for count in 0..3 {
            let bot = json!({"handle": "@clio_orders_bot"});
            let mut chats = Chats::empty().with_bot("telegram", bot);
            for at in 0..count {
                chats = chats.with_person("telegram", "allowed", &format!("P{at}"), json!({}));
            }
            row(
                out,
                if known {
                    chats
                } else {
                    chats.owner_unknown("telegram")
                },
            );
        }
    }
    let waits = Chats::empty().with_bot("slack", json!({}));
    let waits = waits.with_person("slack", "waiting", "Sam", json!({}));
    row(out, waits.with_person("slack", "waiting", "Kim", json!({})));
    for (state, reason) in REASONS {
        let service = match reason {
            "not_in_a_server" | "message_content_off" => "discord",
            _ => "slack",
        };
        row(out, Chats::empty().with_state(service, state, reason));
    }
    row(
        out,
        Chats::empty().with_state("slack", "asleep", "starting"),
    );
}

fn on_github(out: &mut Out) {
    out.head("a bot on GitHub");
    let more = |state: &str, more: Value| {
        let mut answer = json!({"state": state, "slug": "clio-orchard"});
        crate::world::merge(&mut answer, more);
        github(answer)
    };
    let refused: Vec<_> = [
        "declined",
        "bound_to_other_agent",
        "expired",
        "terminal",
        "later",
    ]
    .iter()
    .map(|code| json!({"repository": "example-org/alpha", "code": code}))
    .collect();
    let waiting = json!({"repositories": ["a/c"], "card_id": "card-1"});
    let bots = [
        github(json!({"state": "none"})),
        more("setting_up", json!({})),
        more(
            "waiting_for_approval",
            json!({"repositories": ["a/b"], "card_id": null}),
        ),
        more(
            "ready",
            json!({"repositories": ["a/b", "a/c"], "waiting": waiting}),
        ),
        more("no_repository", json!({ "refused": refused })),
        more("disabled", json!({})),
        more("moving", json!({})),
        more("elsewhere", json!({})),
        more("later", json!({})),
    ];
    for (device, computer) in [
        (Device::ItsComputer, "studio"),
        (Device::Phone, "studio"),
        (Device::Phone, ""),
    ] {
        let mut fonso = fonso_on("agent_clio", "Clio", device);
        fonso.computer.name = computer.into();
        out.line(&format!("{device:?}, computer “{computer}”"));
        for bot in &bots {
            let sources = sources(Source::Said(bot), Source::NotOffered);
            let line = lines_in(out.l, &fonso, &sources).remove(0);
            out.line(&line);
            if let Some(page) = github_bot(&fonso, &sources) {
                let words = words::github(out.l, &page);
                for one in words.note.iter().chain(&words.refused) {
                    out.line(&format!("  {}", say(one)));
                }
                out.buttons(&page.buttons);
            }
        }
    }
    let beside = |writes_as_person, unheard, setting_up| bot_links::Beside {
        writes_as_person,
        unheard,
        setting_up,
    };
    for (bot, beside) in [
        (&bots[0], beside(true, false, false)),
        (&bots[0], beside(false, false, true)),
        (&bots[3], beside(false, true, false)),
    ] {
        let sources = Sources {
            github: Source::Said(bot),
            chats: Source::NotOffered,
            beside,
        };
        let line = lines_in(out.l, &clio(), &sources).remove(0);
        out.line(&line);
    }
}

fn people(out: &mut Out) {
    let open = json!({"open_url": "https://slack.com/a", "where": {"workspace": "Orchard"}});
    let chats = Chats::empty()
        .with_bot("slack", open)
        .with_person("slack", "owner", "Ada", json!({"handle": "ada"}))
        .with_person(
            "slack",
            "waiting",
            "Sam Ortiz",
            json!({"handle": "sam_o", "since_ms": NOW}),
        )
        .with_person("slack", "waiting", "Kim", json!({"since_ms": NOW - DAY}))
        .with_person(
            "slack",
            "waiting",
            "Ben",
            json!({"handle": "ben", "other_workspace": true}),
        )
        .with_person(
            "slack",
            "waiting",
            "Max",
            json!({"handle": "max", "since_ms": 0}),
        )
        .with_person("slack", "allowed", "Lin Park", json!({"handle": "lin"}))
        .with_person("slack", "allowed", "Noa", json!({"since_ms": 0}))
        .with_person("slack", "allowed", "Otis", json!({"all": true}))
        .with_person(
            "slack",
            "allowed",
            "\u{200b}",
            json!({"all": true, "since_ms": 0}),
        )
        .with_person("slack", "ignored", "Pia", json!({"fonsos": null}))
        .with_person("slack", "waiting", "", json!({"since_ms": 0}))
        .with_person(
            "slack",
            "waiting",
            "\u{200b}",
            json!({"person_id": "cp_later", "handle": "kim_b", "since_ms": 0}),
        );
    out.bot("behind Slack", &behind(&clio(), &chats.read(), "cb_slack"));
    let mut careful = Chats::empty()
        .with_bot(
            "telegram",
            json!({"handle": "@clio_orders_bot", "open_url": "https://t.me/a"}),
        )
        .with_person("telegram", "owner", "\u{200b}", json!({}))
        .with_person("telegram", "helper", "Sam", json!({}))
        .with_person("telegram", "ignored", "Pia", json!({"fonsos": null}))
        .with_person("telegram", "ignored", "Max", json!({"fonsos": null}));
    careful.service("telegram")["owner_requests"] = json!(false);
    careful.0["who_can_ask"] = json!("owner");
    out.bot(
        "behind Telegram, only the owner can ask",
        &behind(&clio(), &careful.read(), "cb_telegram"),
    );
    let unknown = Chats::empty().with_bot("discord", json!({"where": {"servers": 1}}));
    let unknown = unknown.owner_unknown("discord").read();
    out.bot(
        "behind Discord, which doesn't know the person",
        &behind(&clio(), &unknown, "cb_discord"),
    );
    for (service, state, reason) in [
        ("discord", "needs_you", "not_in_a_server"),
        ("slack", "needs_you", "approval_in_slack"),
        ("slack", "stopped", "create_unknown"),
        ("telegram", "stopped", "switched_off"),
    ] {
        let mut chats = Chats::empty().with_state(service, state, reason);
        let id = format!("cb_{service}");
        chats.bot(&id)["open_url"] = json!("https://discord.com/a");
        out.bot(reason, &behind(&clio(), &chats.read(), &id));
    }
    out.head("a bot that is switched off since a restore goes");
    for (device, computer) in [
        (Device::ItsComputer, "studio"),
        (Device::Phone, "studio"),
        (Device::Phone, ""),
    ] {
        let mut fonso = fonso_on("agent_clio", "Clio", device);
        fonso.computer.name = computer.into();
        for service in ["slack", "telegram"] {
            let off = Chats::empty().with_state(service, "stopped", "switched_off");
            let page = behind(&fonso, &off.read(), &format!("cb_{service}"));
            out.buttons([&page.remove]);
        }
    }
    out.head("a bot gets another Fonso");
    let telegram = Chats::empty().with_bot("telegram", json!({})).read();
    let question = behind(&clio(), &telegram, "cb_telegram").give_to(&juniper());
    out.say(&words::give_away(out.l));
    out.question(&question.unwrap());
}

fn setups(out: &mut Out) {
    let fresh = |service: &str| Chats::empty().owner_unknown(service);
    out.setup("connect Telegram", &fresh("telegram"), Service::Telegram);
    out.setup("connect Discord", &fresh("discord"), Service::Discord);
    let server = json!({"state": "needs_you", "reason": "not_in_a_server", "open_url": "https://discord.com/a"});
    let server = fresh("discord").with_bot("discord", server);
    out.setup("Discord, a server is missing", &server, Service::Discord);
    let workspace = |state| fresh("slack").workspace(state);
    out.setup("connect Slack", &workspace("not_connected"), Service::Slack);
    out.setup(
        "Slack took the tokens back",
        &workspace("token_refused"),
        Service::Slack,
    );
    out.setup(
        "Slack without the vault",
        &workspace("vault_unavailable"),
        Service::Slack,
    );
    let waits = json!({"state": "needs_you", "reason": "approval_in_slack", "open_url": "https://slack.com/a"});
    let waits = fresh("slack").with_bot("slack", waits);
    out.setup("Slack has to install it", &waits, Service::Slack);
    let off = Chats::empty().with_state("telegram", "stopped", "switched_off");
    out.setup(
        "Telegram is switched off since a restore",
        &off,
        Service::Telegram,
    );
    let mut unnamed = fresh("slack");
    unnamed.service("slack")["workspace"] = json!({"state": "connected"});
    out.setup("a workspace without a name", &unnamed, Service::Slack);
    let done = Chats::empty().with_bot("telegram", json!({})).with_person(
        "telegram",
        "owner",
        "Alice",
        json!({"handle": "alice"}),
    );
    out.setup("done", &done, Service::Telegram);
}

fn press(list: &List, service: Service, button: &str) -> Change {
    change(&of_person(list, service, 0, button))
}

fn afterwards(out: &mut Out) {
    out.head("the code of “This is me”");
    let unknown = Chats::empty()
        .with_bot("discord", json!({}))
        .owner_unknown("discord");
    let page = behind(&clio(), &unknown.read(), "cb_discord");
    let this_is_me = change(page.this_is_me.as_ref().unwrap());
    let code = json!({"code": "K7M2QX", "expires_in_ms": 600_000}).to_string();
    let code = this_is_me.answered(code.as_bytes(), 0).code.unwrap();
    let words = words::code(out.l, &code, &clio(), Service::Discord);
    out.say(&words.how);
    out.say(&words.until);

    out.head("after a press");
    let telegram = setup(&clio(), &Chats::empty().read(), Service::Telegram).unwrap();
    let Does::Save(tokens) = &telegram.steps[1].button.as_ref().unwrap().does else {
        panic!()
    };
    let connect = tokens.connect(Saved::new("cred_1", Some("inc_1")));
    for code in CODES {
        out.after(code, &connect.refused(code));
    }
    out.after("never left", &connect.not_sent());
    out.after("no answer", &connect.lost(&Chats::empty().read()));
    let take_back = connect.refused("token_refused").take_back.unwrap();
    out.after("the token stays", &take_back.refused("not_found"));
    out.after("nobody knows", &take_back.lost(&Chats::empty().read()));
    out.say(&words::token_left(out.l));
    let fresh = Chats::empty().workspace("not_connected");
    let slack = setup(&clio(), &fresh.read(), Service::Slack).unwrap();
    let Does::Save(tokens) = &slack.steps[1].button.as_ref().unwrap().does else {
        panic!()
    };
    let connect = tokens.connect(Saved::new("cred_1", Some("inc_1")));
    for code in ["token_refused", "token_missing"] {
        out.after(code, &connect.refused(code));
    }
    let of = |role: &str| {
        let bot = Chats::empty().with_bot("telegram", json!({}));
        bot.with_person("telegram", role, "Sam", json!({"handle": "sam_o"}))
            .read()
    };
    let pending = br#"{"erase_pending": true}"#;
    let off = Chats::empty().with_state("telegram", "stopped", "switched_off");
    let page = behind(&clio(), &off.read(), "cb_telegram");
    let on = change(page.switch_on.as_ref().unwrap());
    out.after("still switched off", &on.lost(&off.read()));
    let remove = press(&of("allowed"), Service::Telegram, "Remove");
    out.after("taken away", &remove.answered(pending, 0));
    let not_me = press(&of("owner"), Service::Telegram, "Not me…");
    out.after("not me", &not_me.answered(pending, 0));
    let mut nowhere = clio();
    nowhere.computer.name = "".into();
    let telegram = behind(&nowhere, &of("owner"), "cb_telegram");
    let remove = change(&telegram.remove);
    for code in [
        "operator_only",
        "agent_unknown",
        "store_damaged",
        "token_refused",
        "token_missing",
    ] {
        out.after(code, &remove.refused(code));
    }
    out.say(&words::cancel(out.l));
    out.say(&words::verify(out.l));
}

fn moves(out: &mut Out) {
    out.head("a Fonso moves");
    let one = Chats::empty().with_bot("slack", json!({}));
    let two = one.clone().with_bot("telegram", json!({}));
    for chats in [&one, &two] {
        for name in ["oak", ""] {
            let mut to = clio().computer;
            to.name = name.into();
            let bots = stay_behind(&clio(), &chats.read()).unwrap();
            out.say(&words::stay_behind(out.l, &clio(), &bots, &to));
        }
    }
}

fn deleting(out: &mut Out) {
    out.head("a token is deleted under Sign-ins & keys");
    let computer = clio().computer;
    let bot = |handle: Value| {
        let bot = json!({"credential": "cred_1", "handle": handle});
        Chats::empty().with_bot("telegram", bot).read()
    };
    let off = |handle: Value| {
        let bot = json!({"credential": "cred_1", "handle": handle, "state": "stopped", "reason": "switched_off"});
        Chats::empty().with_bot("telegram", bot).read()
    };
    let (named, bare) = (bot(json!("clio_orders_bot")), bot(json!(null)));
    let (off, off_bare) = (off(json!("clio_orders_bot")), off(json!(null)));
    for (provider, list, name) in [
        ("telegram-bot", &named, Some("Clio")),
        ("telegram-bot", &bare, Some("Clio")),
        ("telegram-bot", &bare, None),
        ("discord-bot", &bare, None),
        ("slack-bot", &bare, None),
        ("telegram-bot", &off, Some("Clio")),
        ("telegram-bot", &off_bare, Some("Clio")),
        ("telegram-bot", &off_bare, None),
    ] {
        let said = Said {
            computer: &computer,
            device: Device::Phone,
            list,
        };
        let name = |_: &str| name.map(str::to_owned);
        let token = token_in_use(provider, "cred_1", [said], false, name).unwrap();
        let words = words::deleting_token(out.l, &token);
        out.say(&words.goes);
        if let Some(then) = &words.then {
            out.say(then);
        }
    }
}

fn written(l: Language) -> String {
    let text = format!("# Bot links in {l:?}\n");
    let mut out = Out { l, text };
    for part in [
        the_page, rows, on_github, people, setups, afterwards, moves, deleting,
    ] {
        part(&mut out);
    }
    out.text
}

#[test]
fn the_pages_read_as_written_down() {
    for language in Language::ALL {
        let now = written(language);
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/pages")
            .join(format!("{language:?}.txt").to_lowercase());
        if std::env::var_os("WRITE_BOT_LINKS").is_some() {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, &now).unwrap();
        }
        assert!(
            fs::read_to_string(&path).is_ok_and(|kept| kept == now),
            "the pages read differently in {language:?} now: write them anew and look at the difference"
        );
    }
}

/// The longest stretch of each English sentence that has no value in it.
fn stretch(line: &str) -> Option<&str> {
    let words = line.split_once(" = ").map_or(line, |(_, words)| words);
    let words = words
        .trim()
        .split_once("] ")
        .map_or(words, |(_, words)| words);
    let all = words.split(['{', '}']).step_by(2).map(str::trim);
    all.max_by_key(|one| one.len()).filter(|one| one.len() > 3)
}

/// Every sentence of the file stands on one of the pages, so none is forgotten when somebody reads them.
#[test]
fn every_sentence_stands_on_a_page() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("words/links/en.ftl");
    let file = fs::read_to_string(file).unwrap();
    let english = written(Language::English);
    let missing: BTreeSet<_> = file
        .lines()
        .filter(|line| !line.starts_with('#') && !line.ends_with("->") && !line.trim().is_empty())
        .filter_map(stretch)
        .filter(|stretch| !english.contains(stretch))
        .collect();
    assert!(missing.is_empty(), "{missing:#?}");
}

/// The bot's own answer to strangers is always English, so only the English page quotes it.
#[test]
fn only_english_quotes_what_strangers_are_told() {
    let quote = "Only people that my owner allows can ask me.";
    for language in Language::ALL {
        let is_english = language == Language::English;
        assert_eq!(
            written(language).contains(quote),
            is_english,
            "{language:?}"
        );
    }
}
