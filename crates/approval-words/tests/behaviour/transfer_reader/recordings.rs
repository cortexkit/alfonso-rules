use std::{fmt::Write as _, fs, path::PathBuf};

use phone_approval::{Answered, By, Ending, NoYes, NotHere, SignEnd, State, Tap};
use sentences::Sentence;

use super::*;

const LANGUAGES: [(&str, Language); 6] = [
    ("en", Language::English),
    ("de", Language::German),
    ("es", Language::Spanish),
    ("fr", Language::French),
    ("tr", Language::Turkish),
    ("zh-Hans", Language::SimplifiedChinese),
];

struct Recording {
    app: App<'static>,
    words: String,
}

impl Recording {
    fn section(&mut self, label: &str) {
        writeln!(self.words, "\n=== {label} ===").unwrap();
    }

    fn sentence(&mut self, field: &str, sentence: &Sentence) {
        assert_eq!(sentence.language, self.app.language, "{field}");
        writeln!(self.words, "{field}: {}", text(sentence)).unwrap();
    }

    fn page(&mut self, label: &str, approval: &Approval, yes: bool, no: bool) {
        self.section(label);
        let reading = approval.reading().unwrap();
        assert!(reading.served().is_none());
        let shown = page(&reading, &self.app);
        assert!(shown.card.is_none() && shown.head.asked_on.is_none());
        let signed = shown.signed.as_ref().unwrap();
        assert_eq!(signed.yes.is_some(), yes, "{label}");
        assert!(signed.reach.is_none(), "{label}");
        assert_eq!(shown.options.len(), usize::from(no), "{label}");
        assert!(shown.options.iter().all(|option| option.title.is_some()));
        let output = crate::snapshot::write_in(reading.page(), &shown, Some(self.app.language));
        self.words.push_str(&output);
    }

    fn row(&mut self, label: &str, card: &Value, names: &Names) {
        self.section(label);
        let reading = phone_approval::glance(&raw(card), names);
        let source = reading.glance();
        assert!(source.protected && source.state.is_none() && source.expires_at_ms.is_none());
        assert!(reading.served().is_none());
        let row = glance(&reading, &self.app);
        assert!(row.card.is_none() && row.asked_on.is_none());
        let Headline::App(line) = row.line else {
            panic!("a protected row cannot draw card text")
        };
        self.sentence("Asker", &row.above);
        self.sentence("Place", &row.place);
        self.sentence("Line", &line);
    }

    fn prompt(&mut self, label: &str, words: &SignWords) {
        self.section(label);
        let prompt = sign(words, &self.app).unwrap();
        let CheckTitle::App(title) = prompt.title else {
            panic!("a transfer prompt cannot draw card text")
        };
        self.sentence("Title", &title);
        self.sentence("Line", &prompt.line);
    }
}

fn incongruent_text(card: &mut Value) {
    card["title"] = json!("UNTRUSTED title");
    card["prompt"] = json!("UNTRUSTED prompt");
    card["requesterName"] = json!("UNTRUSTED requester");
    card["options"][0]["label"] = json!("UNTRUSTED button");
    card["facts"][0]["value"] = json!("UNTRUSTED facts");
    card["words"]["prompt"]["values"]["sender"] = json!("UNTRUSTED word value");
    card["words"]["facts"][1]["value"]["values"]["id"] = json!("UNTRUSTED display id");
}

fn initialized(cached: Opening) -> (Approval, ReadId) {
    let mut approval = Approval::with_transfer_attempts(moment(0), Ok(vec![])).unwrap();
    let number = get_id(approval.handle(Event::Open(cached), moment(0)));
    (approval, number)
}

fn answer_id(actions: Vec<Action>) -> phone_approval::AnswerId {
    let [Action::Answer { number, .. }] = actions.as_slice() else {
        panic!("expected one answer: {actions:?}")
    };
    *number
}

fn no_yes(rec: &mut Recording, pending: &Value) {
    for (state, label) in [(None, "Missing state"), (Some("other"), "Unknown state")] {
        let mut card = pending.clone();
        card.as_object_mut().unwrap().remove("state");
        if let Some(state) = state {
            card["state"] = json!(state);
        }
        let approval = opened(&card);
        assert_eq!(approval.page().unwrap().state, State::Unreadable);
        rec.page(label, &approval, false, false);
        rec.row(&format!("List: {label}"), &card, &names());
    }
    rec.page("Preparing", &opened(pending), false, false);

    for label in [
        "Unreadable statement",
        "Markers disagree",
        "Other vault",
        "Ineligible wrapper",
        "Computer has no name",
        "No usable key",
    ] {
        let mut card = pending.clone();
        let mut place = names();
        match label {
            "Unreadable statement" => card[PAYLOAD]["statement_b64url"] = json!("invalid!"),
            "Markers disagree" => card["kind"] = json!("something_else"),
            "Other vault" => place.computers.this_vault = Some("fed-computer:other".into()),
            "Ineligible wrapper" => card["requesterLabel"] = json!("reserved:other"),
            "Computer has no name" => place.computer.clear(),
            "No usable key" => (),
            _ => unreachable!(),
        }
        let mut open = opening(&card, true);
        open.names = place.clone();
        let (mut approval, number) = initialized(open);
        approval.handle(read(number, &card, 0), moment(0));
        if label == "No usable key" {
            signing(&mut approval, SigningHere::Not(NotHere::NotAccepted));
        }
        rec.page(label, &approval, false, true);
        if matches!(label, "Unreadable statement" | "Other vault") {
            rec.row(&format!("List: {label}"), &card, &place);
        }
    }

    let (mut approval, number) = read_for_signer(pending);
    let reason = |approval: &Approval| approval.page().unwrap().signed.unwrap().no_yes;
    assert_eq!(reason(&approval), Some(NoYes::NotReadYet));
    rec.page("Waiting for a live read", &approval, false, true);
    let mut late = pending.clone();
    late["servedAtMs"] = pending["expiresAtMs"].clone();
    approval.handle(read(number, &late, 1), moment(1));
    assert_eq!(reason(&approval), Some(NoYes::RequestOver));
    rec.page("Request over by trusted time", &approval, false, false);
}

fn endings(rec: &mut Recording) {
    let win = get("phone-wins", "phone-winner-read");
    let mut incoherent = win.clone();
    incoherent["answeredSurface"] = json!("operator_app");
    for (label, mut card, how) in [
        (
            "Allowed, no known answerer",
            win.clone(),
            Ending::Allowed(None),
        ),
        (
            "Allowed on another device or at the computer",
            get("local-wins", "phone-winner-read"),
            Ending::Allowed(None),
        ),
        (
            "Declined",
            get("no-release", "phone-read-after-decline"),
            Ending::Declined(None),
        ),
        (
            "Withdrawn",
            get("no-release", "phone-get-withdrawn"),
            Ending::Withdrawn,
        ),
        (
            "Expired",
            get("no-release", "phone-get-expired"),
            Ending::Expired,
        ),
        ("Unclear answer", incoherent, Ending::Unclear(None)),
    ] {
        incongruent_text(&mut card);
        let approval = opened(&card);
        let State::Settled(ended) = approval.page().unwrap().state else {
            panic!("expected a settled page: {label}")
        };
        assert_eq!(ended.how, how);
        assert!(ended.outcome.is_none());
        rec.page(label, &approval, false, false);
    }
    rec.row("List: ended", &win, &names());

    let marker = TransferAttempt::new(
        "giving route".into(),
        win["elicitationId"].as_str().unwrap().into(),
        sha256(&decode(&win[PAYLOAD]["statement_b64url"])),
        win[PAYLOAD]["envelope_sha256"].as_str().unwrap().into(),
        DEVICE,
    )
    .unwrap();
    let mut approval =
        Approval::with_transfer_attempts(moment(0), Ok(vec![marker.clone()])).unwrap();
    let pending = get("phone-wins", "phone-get");
    let number = get_id(approval.handle(Event::Open(opening(&pending, true)), moment(0)));
    rec.page("Uncertain attempt", &approval, false, false);
    approval.handle(read(number, &win, 0), moment(1));
    assert_eq!(approval.take_settled_transfer_attempts(), [marker]);
    let State::Settled(ended) = approval.page().unwrap().state else {
        panic!("the matching get must settle the page")
    };
    assert_eq!(ended.how, Ending::ApprovalRecorded);
    rec.page("Approval recorded", &approval, false, false);
}

fn in_flight(rec: &mut Recording, pending: &Value) {
    let (mut approval, prompt) = live_prompt(pending);
    rec.prompt("System prompt", &prompt.words);
    rec.page("Signing", &approval, false, false);
    let signature = SignEnd::Signature(phone().sign(&prompt.bytes));
    let check = get_id(approval.handle(Event::Signed(prompt.id, signature, 702), moment(702)));
    rec.page("Rechecking", &approval, false, false);
    let sent = answer_id(approval.handle(read(check, pending, 702), moment(703)));
    rec.page("Allow on its way", &approval, false, false);
    approval.handle(Event::Answered(sent, Answered::NotSent), moment(704));
    rec.page("Not sent", &approval, true, true);

    decline_endings(rec, pending);

    let (mut approval, _) = live_prompt(pending);
    let mut changed = pending.clone();
    set_names(&mut changed, "Café Oak", "New recipient");
    let event = Event::Came(opening(&changed, true).card.unwrap());
    assert!(
        approval
            .handle(event, moment(702))
            .iter()
            .any(|a| matches!(a, Action::EndSign(_)))
    );
    rec.page("Changed during signing", &approval, false, true);
}

fn decline_endings(rec: &mut Recording, pending: &Value) {
    for (reply_file, reply_case, own_device, ending, by, label) in [
        (
            "no-release",
            "unsigned-phone-decline",
            DEVICE,
            Ending::Declined(None),
            By::ThisPhone,
            "Declined from this page",
        ),
        (
            "phone-wins",
            "local-answer-loses",
            "abababababababababababababababab",
            Ending::Allowed(None),
            By::AnotherDevice,
            "Decline lost to another answer",
        ),
    ] {
        let mut open = opening(pending, true);
        open.own_device = Some(own_device.into());
        let (mut approval, number) = initialized(open);
        approval.handle(read(number, pending, 0), moment(0));
        let page = approval.page().unwrap();
        let decline = answer_id(approval.handle(
            Event::Tap(Tap {
                version: page.version,
                choices: page.choices,
                option: "decline".into(),
            }),
            moment(1_500),
        ));
        if by == By::ThisPhone {
            rec.page("Decline on its way", &approval, false, false);
        }
        let reply = get(reply_file, reply_case);
        let reply = Answered::Answered(serde_json::to_vec(&reply).unwrap(), age(1_500));
        assert!(
            approval
                .handle(Event::Answered(decline, reply), moment(1_501))
                .is_empty()
        );
        let State::Settled(ended) = approval.page().unwrap().state else {
            panic!("the recorded Decline reply must end this page: {reply_case}")
        };
        assert_eq!((ended.how, ended.by), (ending, by));
        assert!(approval.transfer_attempt(decline).is_none());
        rec.page(label, &approval, false, false);
    }
}

fn set_names(card: &mut Value, sender: &str, receiver: &str) {
    let mut statement: Value =
        serde_json::from_slice(&decode(&card[PAYLOAD]["statement_b64url"])).unwrap();
    statement["sender"]["name"] = json!(sender);
    statement["receiver"]["name"] = json!(receiver);
    card[PAYLOAD]["statement_b64url"] = json!(encode(&canonical(&statement)));
}

fn at_name_limit(pending: &Value) -> (Value, String, String) {
    // Both names use all 64 Unicode scalars the statement decoder allows, including decomposed
    // accents, right-to-left letters, CJK and emoji.
    let longest = |prefix: &str, filler: &str| {
        format!("{prefix}{}", filler.repeat(64 - prefix.chars().count()))
    };
    let sender = longest("Cafe\u{301} 東京 🦆 ", "A");
    let receiver = longest("İşlik مرحبا 🧭 ", "B");
    let mut card = pending.clone();
    for (from, to) in [
        (format!("{sender}A"), receiver.clone()),
        (sender.clone(), format!("{receiver}B")),
    ] {
        set_names(&mut card, &from, &to);
        assert!(
            matches!(fields(&opened(&card)).facts.as_deref(), Some(Facts::RecoveryTransfer(facts)) if facts.names.is_none())
        );
    }
    set_names(&mut card, &sender, &receiver);
    (card, sender, receiver)
}

fn phrase_boundaries(
    rec: &mut Recording,
    card: &Value,
    sender: &str,
    receiver: &str,
    pending: &Value,
) {
    let start = rec.words.len();
    rec.row("List: longest names", card, &names());
    let mut approval = eligible(card);
    rec.page("Page with actions: longest names", &approval, true, true);
    rec.prompt(
        "System prompt: longest names",
        &prompt_for(&mut approval).words,
    );
    let rendered = &rec.words[start..];
    assert_eq!(rendered.matches(sender).count(), 7);
    assert_eq!(rendered.matches(receiver).count(), 6);

    for role in ["sender", "receiver"] {
        let start = rec.words.len();
        let mut card = pending.clone();
        let bad = with_one_unrenderable_name(&mut card, role);
        let (mut approval, prompt) = live_prompt(&card);
        assert!(sign(&prompt.words, &rec.app).is_none());
        let end = SignEnd::NotPossible(phone_approval::NoCheck::Other);
        assert!(
            approval
                .handle(Event::Signed(prompt.id, end, 702), moment(702))
                .is_empty()
        );
        rec.page(&format!("Unrenderable {role}"), &approval, false, true);
        rec.row(&format!("List: unrenderable {role}"), &card, &names());
        let rendered = &rec.words[start..];
        for forbidden in [
            bad.as_str(),
            "Hidden gap",
            "Café Oak",
            "Lake Desk",
            "5abc782d",
            "747a14d6",
        ] {
            assert!(!rendered.contains(forbidden), "leaked {forbidden}");
        }
    }
}

#[test]
fn recovery_transfer_records_pages_rows_and_prompts_in_all_six_languages() {
    let mut pending = get("phone-wins", "phone-get");
    incongruent_text(&mut pending);
    let (long, sender, receiver) = at_name_limit(&pending);
    let collision = get("local-wins", "get-pending-with-both-full-fingerprints");
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/pages/recovery-transfer");
    let bless = std::env::var_os("BLESS_RECOVERY_TRANSFER_PAGES").is_some();
    if bless {
        fs::create_dir_all(&here).unwrap();
    }
    for (tag, language) in LANGUAGES {
        let mut rec = Recording {
            app: app(language),
            words: String::new(),
        };
        rec.row("List: pending", &pending, &names());
        rec.page("Page with actions", &eligible(&pending), true, true);
        no_yes(&mut rec, &pending);
        in_flight(&mut rec, &pending);
        endings(&mut rec);
        rec.page("Colliding ID suffixes", &opened(&collision), false, false);
        rec.prompt("System prompt: full IDs", &fields(&opened(&collision)));
        phrase_boundaries(&mut rec, &long, &sender, &receiver, &pending);
        assert!(!rec.words.contains("UNTRUSTED") && !rec.words.contains(NICKNAME));
        let file = here.join(format!("{tag}.txt"));
        let rendered = rec.words.strip_prefix('\n').unwrap();
        if bless {
            fs::write(&file, rendered).unwrap();
        }
        assert_eq!(fs::read_to_string(&file).unwrap(), rendered, "{tag}");
    }
}
