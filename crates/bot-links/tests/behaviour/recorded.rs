//! Service Connections' own recordings of `github.bot`, in `fixtures/github-bot-state-v1`.

use std::{collections::BTreeSet, fs, path::PathBuf};

use bot_links::{Does, Source, github, github_bot, words};
use sentences::Language;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::world::{clio, label, page_lines, say, sources};

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/github-bot-state-v1")
}

fn recorded(name: &str) -> github::Bot {
    let bytes = fs::read(folder().join(format!("{name}.json"))).unwrap();
    let sample: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(sample["request"]["method"], "github.bot");
    let body = &sample["reply"]["body"];
    let bot = github::Bot::read(body.to_string().as_bytes());
    let wrapped = serde_json::json!({ "result": body }).to_string();
    assert_eq!(bot, github::Bot::read(wrapped.as_bytes()), "{name}");
    bot.unwrap_or_else(|| panic!("{name} can't be read"))
}

/// The line on the page, and what stands behind it.
fn shows(name: &str) -> (Vec<String>, Vec<String>) {
    let bot = recorded(name);
    let sources = sources(Source::Said(&bot), Source::NotOffered);
    let mut behind = Vec::new();
    if let Some(page) = github_bot(&clio(), &sources) {
        let words = words::github(Language::English, &page);
        behind.extend(words.note.iter().chain(&words.refused).map(say));
        behind.extend(page.buttons.iter().map(label));
    }
    (page_lines(&clio(), &sources), behind)
}

#[test]
fn the_recordings_are_unchanged() {
    let sums = fs::read_to_string(folder().join("SHA256SUMS")).unwrap();
    let mut listed = BTreeSet::from(["SHA256SUMS".to_owned()]);
    for line in sums.lines() {
        let (sum, file) = line.split_once("  ").unwrap();
        let bytes = fs::read(folder().join(file)).unwrap();
        assert_eq!(hex::encode(Sha256::digest(bytes)), sum, "{file}");
        listed.insert(file.to_owned());
    }
    let there: BTreeSet<_> = fs::read_dir(folder())
        .unwrap()
        .map(|file| file.unwrap().file_name().into_string().unwrap())
        .collect();
    assert_eq!(there, listed);
    assert_eq!(listed.len(), 13);
}

macro_rules! recordings {
    ($($test:ident: $name:literal => $line:literal, [$($behind:literal),*];)*) => {$(
        #[test]
        fn $test() {
            let (lines, behind) = shows($name);
            assert_eq!(lines, [$line]);
            assert_eq!(behind, [$($behind),*] as [&str; _]);
        }
    )*};
}

recordings! {
    none: "none" => "+ GitHub: Clio can write there under its own name. | [Connect…]", [];
    setting_up: "setting-up" => "GitHub: Its bot isn’t finished (!)", ["[Continue…]"];
    waiting_without_a_card: "waiting-for-approval-card-not-filed"
        => "GitHub: Its bot waits for your answer (!)", ["The request comes in a moment."];
    waiting: "waiting-for-approval"
        => "GitHub: Its bot waits for your answer (!)", ["[Show the request]"];
    ready: "ready" => "GitHub: Writes as ada-bot in 1 repository", ["[Open on GitHub]"];
    ready_and_waiting: "ready-and-waiting"
        => "GitHub: Writes as ada-bot in 1 repository | Waits for your answer (!)",
        ["example-org/gamma: Another Fonso has it.", "[Open on GitHub]", "[Show the request]"];
    no_repository: "no-repository"
        => "GitHub: ada-bot can’t write anywhere yet (!)", ["[Choose repositories…]"];
    declined: "declined"
        => "GitHub: ada-bot can’t write anywhere yet (!)",
        ["example-org/alpha: You didn’t allow it.", "example-org/beta: You didn’t allow it.", "[Choose repositories…]"];
    disabled: "disabled" => "GitHub: Its bot is switched off", [];
    moving: "moving" => "GitHub: Its bot moves along with Clio", [];
    elsewhere: "elsewhere" => "? GitHub can’t be read right now.", [];
}

#[test]
fn the_buttons_lead_to_the_bot_and_to_the_card() {
    let bot = recorded("ready-and-waiting");
    let page = github_bot(&clio(), &sources(Source::Said(&bot), Source::NotOffered)).unwrap();
    let Does::Open(link) = &page.buttons[0].does else {
        panic!()
    };
    assert_eq!(link.as_str(), "https://github.com/apps/ada-bot");
    assert_eq!(page.buttons[1].does, Does::ShowRequest("card-1".into()));
}
