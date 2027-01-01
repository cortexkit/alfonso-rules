//! Every page in every language, in files that a person can read.

use std::{fmt::Write as _, fs, path::Path};

use add_computer_page::{
    Added, Approved, CheckBy, Checked, Computer, Device, Event, Exchanged, Failure, Link, Member,
    Network, News, NotTaken, On, Page, Place, Prepared, Press, Refusal, Sent, Standing, System,
    TakenBack, Text, words,
};
use sentences::{Language, Sentence};

use crate::app::{
    AT_1842, App, COMPUTER, PHONE, computer, frankfurt, madrid, number, request, shown, two,
};

const LONG: &str = "The big old computer from the office on the second floor by the window";

fn put(out: &mut String, mark: &str, sentence: &Sentence) {
    writeln!(out, "  {mark} {}", shown(sentence)).unwrap();
}

fn write(out: &mut String, name: &str, page: &Page, language: Language) {
    let clock = words::Clock {
        now: AT_1842 - 600_000,
        zone: &madrid(),
    };
    let said = words::page(language, page, &clock);
    writeln!(out, "{name}").unwrap();
    assert_eq!(said.title.language, language);
    put(out, "title  ", &said.title);
    said.strong.iter().for_each(|one| put(out, "strong ", one));
    said.texts.iter().for_each(|one| put(out, "text   ", one));
    if let Some(field) = page.field {
        writeln!(out, "  field   {field:?}").unwrap();
    }
    said.heading.iter().for_each(|one| put(out, "heading", one));
    for row in &said.rows {
        put(out, "   -   ", &row.name);
        if let Some(says) = &row.says {
            put(out, "          ", says);
        }
    }
    said.below.iter().for_each(|one| put(out, "below  ", one));
    said.note.iter().for_each(|one| put(out, "note   ", one));
    for (words, button) in [(&said.main, page.main), (&said.second, page.second)] {
        if let (Some(words), Some(button)) = (words, button) {
            let mark = match (button.works, button.checks) {
                (false, _) => "gray   ",
                (true, true) => "check  ",
                (true, false) => "button ",
            };
            put(out, mark, words);
        }
    }
    out.push('\n');
}

fn asks(
    on: On,
    name: &str,
    member: Member,
    network: Option<Network>,
    paired: Vec<Computer>,
) -> App {
    let mut app = App::new(on);
    app.give(Event::Paired(paired));
    let (_, orders) = app.meet(name, member, network);
    if member == Member::New {
        app.give(Event::Prepared(number!(orders, Prepare), Prepared::Ready));
    }
    app
}

fn failures() -> Vec<Failure> {
    use Failure::*;
    vec![
        NoMatch,
        CodeOver,
        NoCode,
        OtherUse,
        ThisComputer,
        NoAnswer,
        TooManyWrong,
        TooOften,
        UpdateHere,
        UpdateThere,
        Full,
        Elsewhere,
        Here,
        KeyRetired,
        Deleting,
        ThreeFar,
        SignedOut,
        NoKey,
        SwitchedOff,
        Busy,
        NotReached,
        Refused,
        AccountNotAccepted,
        Storage,
        NotStoredHere,
        NoScreenLock,
        TooLong,
        NotConfirmed,
        NotConfirmedConnect,
        AddedUnknown,
        ConnectedUnknown,
        RemovedUnknown,
        NotListed,
        SignInFirst,
        NotNow,
        Joined,
    ]
}

fn pages(language: Language) -> String {
    let mut out = String::new();
    let mut show = |name: &str, app: &App| write(&mut out, name, &app.adding.page(), language);
    let tablet = On {
        device: Device::Tablet,
        system: System::Android,
        ..PHONE
    };

    let mut app = App::new(PHONE);
    show("the scanner", &app);
    app.give(Event::CameraForbidden);
    show("the camera is forbidden", &app);
    show("the digits", &App::new(COMPUTER));
    let mut app = App::new(COMPUTER);
    let exchange = app.exchange();
    let own = Exchanged::Refused(Refusal::ThisComputer);
    app.give(Event::Exchanged(exchange, own));
    show("the digits, after the code of this computer itself", &app);
    for (name, on) in [("the scanner", PHONE), ("the digits", COMPUTER)] {
        let mut app = App::new(on);
        let exchange = app.exchange();
        let over = Exchanged::Refused(Refusal::NoRequest);
        app.give(Event::Exchanged(exchange, over));
        show(&format!("{name}, after a code that isn't shown now"), &app);
    }
    let mut app = App::new(PHONE);
    app.exchange();
    show("looking", &app);

    for refusal in [Refusal::Elsewhere, Refusal::Here, Refusal::KeyRetired] {
        let name = format!("refused before there is a name: {refusal:?}");
        let mut app = App::new(PHONE);
        let orders = app.give(Event::Scanned(crate::app::SCANNED.into()));
        app.give(Event::Found(
            number!(orders, LookUp),
            add_computer_page::Found::Refused(refusal),
        ));
        show(&name, &app);
    }

    let near = || Some(Network::Same);
    let far = || Some(frankfurt());
    let new = Member::New;
    show(
        "the same network",
        &asks(PHONE, "Test Mac", new, near(), two()),
    );
    show(
        "the same network, on a tablet",
        &asks(tablet, "Test Mac", new, near(), two()),
    );
    show(
        "the same network, on a computer",
        &asks(COMPUTER, "Test Mac", new, near(), two()),
    );
    let mut one_asks = two();
    one_asks[0].asks_there = true;
    let mut app = asks(COMPUTER, "Test Mac", new, near(), one_asks);
    show("one that asks somebody there first", &app);
    app.done(0);
    show("done, and one asks somebody there first", &app);
    show(
        "another network",
        &asks(PHONE, "Test Mac", new, far(), two()),
    );
    show(
        "another network, on a tablet",
        &asks(tablet, "Test Mac", new, far(), two()),
    );
    show(
        "another network, on a computer",
        &asks(COMPUTER, "Test Mac", new, far(), two()),
    );
    show(
        "another network, no place",
        &asks(PHONE, "Test Mac", new, None, two()),
    );
    let country = Network::Other(Place {
        city: None,
        country: Some("Germany".into()),
    });
    show(
        "another network, only the country",
        &asks(PHONE, "Test Mac", new, Some(country), two()),
    );
    let mut app = asks(PHONE, "Test Mac", new, far(), two());
    app.press(Press::AddAnyway);
    show("another network, after the first press", &app);
    for (name, on) in [
        ("a phone", PHONE),
        ("a tablet", tablet),
        ("a computer", COMPUTER),
    ] {
        for (network, where_) in [(near(), "the same network"), (None, "another network")] {
            let app = asks(on, "Test Mac", new, network, Vec::new());
            show(&format!("the first computer of {name}, {where_}"), &app);
        }
    }
    show(
        "a very long name",
        &asks(PHONE, LONG, new, near(), vec![computer("a", LONG, true)]),
    );
    let fifty = (0..50)
        .map(|at| {
            computer(
                &format!("{at:08}"),
                if at % 7 == 0 { LONG } else { "studio" },
                at % 3 == 0,
            )
        })
        .collect();
    show(
        "a very long name, 50 computers",
        &asks(PHONE, LONG, new, far(), fifty),
    );
    show(
        "one computer",
        &asks(PHONE, "M", new, near(), two()[..1].to_vec()),
    );

    let mut some = two();
    some.extend([
        computer("cccc3333", "server", true),
        computer("dddd4444", "den", true),
    ]);
    some[2].takes_yes = false;
    show(
        "one that can’t take the yes",
        &asks(PHONE, "Test Mac", new, near(), some.clone()),
    );
    some[3].takes_yes = false;
    show(
        "two that can’t take the yes",
        &asks(PHONE, "Test Mac", new, near(), some.clone()),
    );
    some.iter_mut().for_each(|one| one.takes_yes = false);
    show(
        "none can take the yes",
        &asks(PHONE, "Test Mac", new, near(), some.clone()),
    );
    show(
        "none can take the yes, another network",
        &asks(PHONE, "Test Mac", new, None, some.clone()),
    );
    show(
        "none can take the yes, it only gets connected",
        &asks(PHONE, "Test Mac", Member::Here, None, some),
    );
    let mut again = two();
    again[1].same_machine = true;
    show(
        "an earlier entry",
        &asks(PHONE, "Test Mac", new, near(), again),
    );

    let here = Member::Here;
    show(
        "only connect",
        &asks(PHONE, "Test Mac", here, near(), two()),
    );
    let mut app = asks(PHONE, "Test Mac", here, far(), two());
    show("only connect, another network", &app);
    app.press(Press::ConnectAnyway);
    show("only connect, another network, after the first press", &app);
    let country = Network::Other(Place {
        city: None,
        country: Some("Germany".into()),
    });
    show(
        "only connect, only the country",
        &asks(PHONE, "Test Mac", here, Some(country), two()),
    );
    show(
        "only connect, the first computer, another network",
        &asks(PHONE, "Test Mac", here, None, Vec::new()),
    );

    let mut app = asks(PHONE, "Test Mac", new, near(), two());
    let check = app.say_yes();
    show("the check is open", &app);
    app.give(Event::Checked(check, Checked::NoAnswer));
    show("the check couldn’t reach the service", &app);
    for on in [PHONE, tablet, COMPUTER] {
        let mut app = asks(on, "Test Mac", new, near(), two());
        let check = app.say_yes();
        app.give(Event::Checked(check, Checked::NoScreenLock));
        show("the device has no lock", &app);
    }
    app.approve();
    show("adding", &app);
    let mut app = asks(PHONE, "Test Mac", new, far(), two());
    let (stored, _) = app.approve();
    show("adding, another network", &app);
    show("almost done", &App::restarted(PHONE, &stored).0);
    let mut app = asks(PHONE, "Test Mac", here, near(), two());
    let (_, orders) = app.approve();
    show("connecting", &app);
    app.give(Event::HandedOut(number!(orders, HandOut), Sent::Arrived));
    show("can connect", &app);

    let mut app = asks(PHONE, "Test Mac", new, near(), two());
    app.done(0);
    show("done", &app);
    let mut app = asks(COMPUTER, "Test Mac", new, near(), two());
    app.done(0);
    show("done, on a computer", &app);
    let mut some = two();
    some.extend((0..5).map(|at| computer(&format!("more{at}"), &format!("den {at}"), true)));
    let mut app = asks(PHONE, "Test Mac", new, near(), some);
    app.done(0);
    app.give(Event::Continued { request: request() });
    let links = [
        ("aaaa1111", Link::Connected),
        ("more0", Link::LetsInAt(AT_1842)),
        ("more1", Link::AsksThere),
        ("more2", Link::NeedsUpdate),
    ];
    let links = links
        .map(|(key, link)| (Some(key.to_owned()), link))
        .to_vec();
    app.give(Event::Links {
        request: request(),
        links,
    });
    show("done, after “Continue”", &app);
    let refused = [
        ("aaaa1111", NotTaken::RemovedThere),
        ("bbbb2222", NotTaken::PairedAlready),
        ("more0", NotTaken::TooLate),
        ("more1", NotTaken::Other),
    ];
    let links = refused
        .map(|(key, why)| (Some(key.to_owned()), Link::NotTaken(why)))
        .to_vec();
    app.give(Event::Links {
        request: request(),
        links,
    });
    show("done, and four didn’t take it", &app);
    let mut app = asks(PHONE, "Test Mac", new, None, Vec::new());
    app.done(600_000);
    show("done, the first computer, another network", &app);
    app.now += 500;
    app.press(Press::Remove);
    show("removing, the first computer", &app);
    let mut app = asks(PHONE, "Test Mac", new, far(), two());
    app.done(600_000);
    show("done, another network", &app);
    app.now += 500;
    let orders = app.press(Press::Remove);
    show("removing", &app);
    app.give(Event::TakenBack(number!(orders, TakeBack), TakenBack::Done));
    show("removed", &app);
    for on in [PHONE, tablet, COMPUTER] {
        let mut app = asks(on, "Test Mac", new, far(), two());
        app.done(600_000);
        app.now += 500;
        let orders = app.press(Press::Remove);
        app.give(Event::Closed);
        let lock = TakenBack::NoScreenLock;
        app.give(Event::TakenBack(number!(orders, TakeBack), lock));
        show("removing wasn’t possible, and the page was closed", &app);
    }
    let mut app = asks(PHONE, "Test Mac", new, far(), two());
    app.done(600_000);
    app.now += 500;
    let orders = app.press(Press::Remove);
    let lost = TakenBack::NoAnswer;
    app.give(Event::TakenBack(number!(orders, TakeBack), lost));
    let orders = app.wait(1_000);
    let stopped = TakenBack::Stopped;
    app.give(Event::TakenBack(number!(orders, TakeBack), stopped));
    show("removing was stopped after a lost answer", &app);
    for (name, paired) in [
        ("the ten minutes are over, and nobody answers", two()),
        (
            "the ten minutes of the first computer are over, and nobody answers",
            Vec::new(),
        ),
    ] {
        let mut app = asks(PHONE, "Test Mac", new, far(), paired);
        app.done(600_000);
        let orders = app.wait(600_000);
        let look = number!(orders, Approve);
        app.give(Event::Approved(look, Approved::NoAnswer));
        show(name, &app);
    }

    // Everything that can go wrong, on a page that has the new computer's name.
    let mut app = asks(PHONE, "Test Mac", new, near(), two());
    app.wait(600_000);
    let mut page = app.adding.page();
    page.name = Some("Test Mac".into());
    for why in failures() {
        page.texts = vec![Text::Failed(why)];
        write(&mut out, &format!("{why:?}"), &page, language);
    }
    page.texts = vec![
        Text::TryAgain(Some(AT_1842)),
        Text::TryAgain(Some(AT_1842 + 14 * 3_600_000)),
        Text::TryAgain(None),
        Text::OrSameNetwork,
    ];
    write(&mut out, "when to try again", &page, language);
    let mut app = App::new(PHONE);
    let orders = app.give(Event::Scanned(crate::app::SCANNED.into()));
    let full = add_computer_page::Refusal::Full;
    app.give(Event::Found(
        number!(orders, LookUp),
        add_computer_page::Found::Refused(full),
    ));
    write(&mut out, "a full account", &app.adding.page(), language);
    let mut app = App::new(COMPUTER);
    let orders = app.give(Event::Typed("471183025519".into()));
    let out_ = add_computer_page::Refusal::SignedOut;
    app.give(Event::Found(
        number!(orders, LookUp),
        add_computer_page::Found::Refused(out_),
    ));
    write(&mut out, "signed out", &app.adding.page(), language);
    let mut app = App::new(COMPUTER);
    app.give(Event::Typed("471183025519".into()));
    app.wait(30_000);
    write(
        &mut out,
        "not reached, on a computer",
        &app.adding.page(),
        language,
    );

    for reason in [
        Refusal::NoRequest,
        Refusal::Full,
        Refusal::Deleting,
        Refusal::NoKey,
        Refusal::TooOften {
            until: Some(AT_1842),
        },
        Refusal::Busy,
        Refusal::NetworkDiffers,
        Refusal::Elsewhere,
        Refusal::Here,
        Refusal::KeyRetired,
        Refusal::ThreeFar {
            until: Some(AT_1842),
        },
        Refusal::ChallengeOver,
        Refusal::SignedOut,
        Refusal::SwitchedOff,
        Refusal::Mistake,
        Refusal::ThisComputer,
        Refusal::Unknown,
    ] {
        let mut app = asks(COMPUTER, "Test Mac", new, near(), two());
        let (_, orders) = app.approve();
        app.give(Event::Approved(
            number!(orders, Approve),
            Approved::Ended(reason),
        ));
        write(
            &mut out,
            &format!("a final refusal: {reason:?}"),
            &app.adding.page(),
            language,
        );
    }

    for check in [
        CheckBy::Icon,
        CheckBy::Fingerprint,
        CheckBy::Face,
        CheckBy::ScreenLock,
        CheckBy::FaceId,
        CheckBy::TouchId,
        CheckBy::WindowsHello,
        CheckBy::Password,
        CheckBy::ThenVerify,
    ] {
        let clock = words::Clock {
            now: 0,
            zone: &madrid(),
        };
        write!(out, "{check:?}:").unwrap();
        for member in [new, here] {
            for network in [near(), None] {
                let is_far = network.is_none();
                let mut app = asks(On { check, ..PHONE }, "Test Mac", member, network, two());
                if is_far {
                    let first = app.adding.page().main.unwrap().press;
                    app.press(first);
                }
                let main = words::page(language, &app.adding.page(), &clock)
                    .main
                    .unwrap();
                write!(out, " [{}]", shown(&main)).unwrap();
            }
        }
        out.push('\n');
    }
    out.push('\n');

    for (name, by, works_at) in [
        (
            "the card on another device",
            Some("Juniper’s iPhone".into()),
            Some(AT_1842),
        ),
        ("the card, nobody knows where", None, None),
    ] {
        let news = News {
            request: request(),
            name: "Test Mac".into(),
            by,
            works_at,
        };
        write(&mut out, name, &Added::new(PHONE, news).page(), language);
    }
    for (name, answer) in [
        ("the card, nothing was sent", TakenBack::NotSent),
        ("the card, the answer got lost", TakenBack::NoAnswer),
    ] {
        let news = News {
            request: request(),
            name: "Test Mac".into(),
            by: None,
            works_at: Some(AT_1842),
        };
        let mut card = Added::new(PHONE, news);
        let press = Event::Pressed(card.page().main.unwrap().key);
        let read = number!(card.handle(0, press), ReadAdds);
        let orders = card.handle(0, Event::Standing(read, Standing::Waiting));
        card.handle(0, Event::TakenBack(number!(orders, TakeBack), answer));
        write(&mut out, name, &card.page(), language);
        if answer == TakenBack::NoAnswer {
            let mut now = 0;
            while let Some(at) = card.wakes_at() {
                now = at.max(now);
                card.handle(now, Event::Woke);
            }
            write(&mut out, "the card, a day later", &card.page(), language);
        }
    }
    writeln!(out, "{}", shown(&words::press_continue_there(language))).unwrap();
    let before = words::before(language);
    for name in &before.names {
        // The app looks for the names in the sentence.
        assert!(sentences::text(&before.text).contains(&sentences::text(name)));
    }
    for sentence in [&before.text, &before.button] {
        writeln!(out, "{}", shown(sentence)).unwrap();
    }
    let notice = words::notice(language, &"Test Mac".into(), None, Some(AT_1842));
    for sentence in [
        Some(notice.title),
        Some(notice.text),
        notice.later,
        Some(notice.remove),
    ] {
        writeln!(out, "{}", shown(&sentence.unwrap())).unwrap();
    }
    out
}

/// To write the files anew after a change: `WRITE_ADD_PAGES=1 cargo test -p add-computer-page pages`.
#[test]
fn every_page_reads_as_it_was_read_last() {
    for language in Language::ALL {
        let now = pages(language);
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/pages")
            .join(format!("{language:?}.txt").to_lowercase());
        if std::env::var_os("WRITE_ADD_PAGES").is_some() {
            fs::write(&path, &now).unwrap();
        }
        assert!(
            fs::read_to_string(&path).is_ok_and(|kept| kept == now),
            "{language:?} reads differently now: write it anew and look at the difference"
        );
    }
}

/// The longest piece of a sentence without a value in it.
fn piece(line: &str) -> &str {
    let mut rest = line;
    let mut longest = "";
    while let Some((before, after)) = rest.split_once('{') {
        if before.trim().len() > longest.len() {
            longest = before.trim();
        }
        rest = after.split_once('}').map_or("", |(_, rest)| rest);
    }
    if rest.trim().len() > longest.len() {
        rest.trim()
    } else {
        longest
    }
}

#[test]
fn every_sentence_stands_on_one_of_these_pages() {
    for (language, file) in [
        (Language::English, "en"),
        (Language::Turkish, "tr"),
        (Language::German, "de"),
        (Language::Spanish, "es"),
        (Language::French, "fr"),
        (Language::SimplifiedChinese, "zh-Hans"),
    ] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("words/add/{file}.ftl"));
        let all = fs::read_to_string(path).unwrap();
        let pages = pages(language);
        assert!(!all.contains('—') && !all.contains('–'), "{file}: a dash");
        for line in all.lines().filter(|line| !line.starts_with('#')) {
            let said = match line.split_once(" = ") {
                Some((_, said)) if !said.ends_with("->") => said,
                _ => match line.split_once("] ") {
                    Some((_, said)) => said,
                    None => continue,
                },
            };
            assert!(pages.contains(piece(said)), "{file}: nobody reads {said:?}");
        }
    }
}
