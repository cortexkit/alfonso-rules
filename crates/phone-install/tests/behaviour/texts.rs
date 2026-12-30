//! The program of a flow and the comparison of files: on demand, in pieces, and held against the review.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use phone_install::{Action, Event, Failure, NoYes, State, Text, TextContent, TextOf, TextState};
use sha2::{Digest, Sha256};

use crate::render::words;
use crate::support::*;

const TIDY: &str = "@example/flow-board-tidy";
const PIECE: usize = 16_384;

/// A review whose only flow has this program.
pub(super) fn with_program(program: &str) -> Value {
    let mut review = review("sections.json", "phone-install-with-picks");
    let digest = Sha256::digest(program.as_bytes());
    let digest: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    for place in ["/sources/0", "/sections/0/facts/0/flow/source"] {
        let source = review.pointer_mut(place).expect("a source");
        source["bytes"] = json!(program.len());
        source["sha256"] = json!(digest);
    }
    review
}

pub(super) fn piece(review: &Value, program: &[u8], offset: usize) -> Value {
    let source = &review["sources"][0];
    let end = (offset + PIECE).min(program.len());
    json!({
        "bytes": STANDARD.encode(&program[offset..end]), "expires_at_ms": 600_100, "language": source["language"],
        "offset": offset, "sha256": source["sha256"], "total": source["bytes"],
    })
}

pub(super) fn opens_source(phone: &mut Phone) {
    phone.reads();
    let version = phone.page().version;
    phone.event(Event::OpenSource {
        version,
        package: TIDY.to_owned(),
    });
}

pub(super) fn shown(phone: &Phone) -> Option<Text> {
    phone.said.iter().find_map(|action| match action {
        Action::ShowText(text) => Some((**text).clone()),
        _ => None,
    })
}

fn lines(text: &Text) -> Vec<String> {
    let TextContent::Source { text, .. } = &text.content else {
        panic!("a program");
    };
    let whole = words(text);
    whole.split(" / ").map(Into::into).collect()
}

/// Reads all pieces of a program.
pub(super) fn reads_all(phone: &mut Phone, review: &Value, program: &[u8]) -> usize {
    let mut pieces = 0;
    while let [(id, _)] = phone.asks()[..] {
        let (_, params) = phone.ask("catalog.review_source");
        assert_eq!(params["length"], PIECE);
        assert_eq!(params["review_id"], review["review_id"]);
        let offset = params["offset"].as_u64().expect("a number") as usize;
        phone.replies(id, answer(&piece(review, program, offset)));
        pieces += 1;
    }
    pieces
}

/// The recorded program of 20,033 bytes, whose second piece ends it.
#[test]
fn a_recorded_program_comes_whole() {
    let review = review("phone.json", "phone-prepare-cto");
    let mut phone = Phone::with(&review);
    opens_source(&mut phone);
    let (id, params) = phone.ask("catalog.review_source");
    let first = exchange("phone.json", "phone-source-first-chunk");
    assert_eq!(params, first.params);
    phone.replies(id, first.to_reply());
    let page = phone.page().text.expect("its page");
    assert_eq!(
        page.state,
        TextState::Loading {
            here: 16_384,
            of: 20_033
        }
    );
    assert_eq!(
        shown(&phone),
        None,
        "nobody sees a part of it as if it were all"
    );
    let (id, params) = phone.ask("catalog.review_source");
    let last = exchange("phone.json", "phone-source-last-chunk");
    assert_eq!(params, last.params);
    phone.replies(id, last.to_reply());
    let text = shown(&phone).expect("it's there");
    assert_eq!(
        phone.page().text.map(|page| (page.id, page.state)),
        Some((text.id, TextState::Ready))
    );
    let bytes = STANDARD
        .decode(last.reply["bytes"].as_str().expect("bytes"))
        .expect("base64");
    let end = String::from_utf8(bytes).expect("a text");
    let last_line = end
        .trim_end_matches('\n')
        .rsplit('\n')
        .next()
        .expect("a line")
        .to_owned();
    let lines = lines(&text);
    let its = lines
        .iter()
        .rev()
        .find(|line| !line.is_empty())
        .expect("a line");
    assert_eq!(*its, last_line);
}

/// A long file ended in the middle on the iPhone, without a word. So it's looked at the last line, and at the border of each piece.
#[test]
fn every_length_of_a_program_comes_to_its_last_line() {
    for length in [
        0,
        1,
        PIECE - 1,
        PIECE,
        PIECE + 1,
        2 * PIECE,
        2 * PIECE + 3,
        5 * PIECE - 2,
        1 << 20,
    ] {
        // Letters of three bytes, so that some stand across each border.
        let mut program = String::new();
        let mut number = 0;
        while program.len() + 40 < length {
            program.push_str(&format!("行{number} 日本語\n"));
            number += 1;
        }
        while program.len() < length {
            program.push('x');
        }
        let review = with_program(&program);
        let mut phone = Phone::with(&review);
        opens_source(&mut phone);
        let pieces = reads_all(&mut phone, &review, program.as_bytes());
        assert_eq!(pieces, length.div_ceil(PIECE).max(1), "{length}");
        let text = shown(&phone).unwrap_or_else(|| panic!("{length}: {:?}", phone.state()));
        assert_eq!(lines(&text).join("\n"), program, "{length}");
    }
}

#[test]
fn a_program_that_does_not_fit_ends_the_yes() {
    let program = "step();\n".repeat(3_000);
    let review = with_program(&program);
    let good = piece(&review, program.as_bytes(), 0);
    let changed = |name: &str, value: Value| {
        let mut piece = good.clone();
        piece[name] = value;
        answer(&piece)
    };
    let short = STANDARD.encode(&program.as_bytes()[..PIECE - 1]);
    for reply in [
        changed("sha256", json!("ab".repeat(32))),
        changed("total", json!(program.len() - 1)),
        changed("offset", json!(1)),
        changed("language", json!("python")),
        changed("bytes", json!(short)),
        changed("bytes", json!("not base64!")),
        changed("something_new", json!(1)),
        refused("source_mismatch", &Value::Null),
        refused("source_unknown", &Value::Null),
    ] {
        for is_open in [true, false] {
            let mut phone = Phone::with(&review);
            for list in phone.page().review.expect("a review").choices.clone() {
                phone.chooses(&list.key, &list.options[0].id, true);
            }
            opens_source(&mut phone);
            let (id, _) = phone.ask("catalog.review_source");
            let yes = phone.yes();
            if !is_open {
                // What it says about the review counts also when nobody reads it any more.
                phone.event(Event::CloseText);
                if matches!(&reply, phone_install::Reply::Answered(_)) {
                    continue;
                }
            }
            phone.replies(id, reply.clone());
            let failed = State::Failed(Failure::FileMismatch {
                package: TIDY.to_owned(),
            });
            assert_eq!(phone.state(), failed);
            phone.event(Event::Yes(yes));
            assert!(phone.is_quiet());
            // The next review takes the place of the bad one, which can't come back.
            phone.event(Event::CheckAgain);
            let (id, params) = phone.ask("catalog.review_prepare");
            assert_eq!(params["replaces"], review["review_id"]);
            phone.replies(id, answer(&review));
            assert_eq!(phone.state(), State::Failed(Failure::OldReview));
        }
    }

    // Each piece fits, and the whole doesn't.
    let mut phone = Phone::with(&review);
    opens_source(&mut phone);
    let other = program.replace("step", "stop");
    reads_all(&mut phone, &review, other.as_bytes());
    assert_eq!(shown(&phone), None);
    assert!(matches!(
        phone.state(),
        State::Failed(Failure::FileMismatch { .. })
    ));
}

#[test]
fn a_program_that_does_not_come_is_tried_again_alone() {
    let program = "a();\n".repeat(5_000);
    let review = with_program(&program);
    let mut phone = Phone::with(&review);
    let version = phone.page().version;
    opens_source(&mut phone);
    let (id, _) = phone.ask("catalog.review_source");
    phone.replies(id, phone_install::Reply::NoAnswer);
    let page = phone.page();
    assert_eq!(page.text.expect("its page").state, TextState::Failed);
    assert_eq!(
        (page.state, page.version),
        (State::Reviewing, version),
        "the review stays as it is"
    );
    phone.event(Event::ReadAgain);
    assert_eq!(reads_all(&mut phone, &review, program.as_bytes()), 2);
    assert!(shown(&phone).is_some());
    phone.event(Event::CloseText);
    assert_eq!(phone.page().text, None);

    // One that never answers.
    opens_source(&mut phone);
    phone.wait(MINUTE);
    assert_eq!(
        phone.page().text.expect("its page").state,
        TextState::Failed
    );
}

/// An answer for a page that was closed never gets to the next one.
#[test]
fn a_piece_for_a_closed_page_changes_nothing() {
    let program = "a();\n".repeat(5_000);
    let review = with_program(&program);
    let mut phone = Phone::with(&review);
    opens_source(&mut phone);
    let (first, _) = phone.ask("catalog.review_source");
    phone.event(Event::CloseText);
    phone.replies(first, answer(&piece(&review, program.as_bytes(), 0)));
    assert_eq!((shown(&phone), phone.page().text), (None, None));

    // The sheet is closed, and another review of the same package opened, with another program.
    opens_source(&mut phone);
    let (old, _) = phone.ask("catalog.review_source");
    let mut other = with_program("b();\n");
    other["review_id"] = json!("another one");
    phone.opens(&other);
    opens_source(&mut phone);
    phone.replies(old, refused("source_mismatch", &Value::Null));
    assert_eq!(phone.state(), State::Reviewing);
    phone.replies(old, answer(&piece(&review, program.as_bytes(), 0)));
    assert_eq!(phone.state(), State::Reviewing);
}

pub(super) fn opens_files(phone: &mut Phone, package: &str) {
    phone.reads();
    let version = phone.page().version;
    phone.event(Event::OpenFiles {
        version,
        package: package.to_owned(),
    });
}

#[test]
fn a_cut_comparison_says_so_and_a_changed_one_ends_the_yes() {
    let update = review("compare.json", "prepare-update");
    let good = exchange("compare.json", "compare").reply;
    let package = "@example/hello-skill";
    let open = |reply: &Value| {
        let mut phone = Phone::with(&update);
        opens_files(&mut phone, package);
        let (id, _) = phone.ask("catalog.review_compare");
        phone.replies(id, answer(reply));
        phone
    };
    let files = |phone: &Phone| match shown(phone).expect("it's there").content {
        TextContent::Files(files) => files,
        TextContent::Source { .. } => panic!("no program"),
    };
    let phone = open(&good);
    assert_eq!(
        phone.page().text.map(|page| page.of),
        Some(TextOf::Files {
            package: package.to_owned()
        })
    );
    assert!(!files(&phone).files_are_cut);
    let diff = files(&phone).files[0].lines.clone().expect("lines");
    let whole = good["diff"][0]["text_diff"].as_str().expect("a text");
    assert_eq!(words(&diff).replace(" / ", "\n"), whole, "to the last line");

    // Something is missing: fine if the computer says so, and else these are other files.
    let mut cut = good.clone();
    cut["diff"][0]["new_size"] = json!(1);
    assert!(matches!(
        open(&cut).state(),
        State::Failed(Failure::FileMismatch { .. })
    ));
    cut["truncated"] = json!(true);
    cut["used_by"] = json!([]);
    cut["used_by_total"] = json!(0);
    assert!(files(&open(&cut)).files_are_cut);
    let mut all = good.clone();
    all["truncated"] = json!(true);
    assert!(
        files(&open(&all)).files_are_cut,
        "somebody says that something is missing"
    );

    let mut strange = good.clone();
    strange["something_new"] = json!(1);
    assert!(matches!(
        open(&strange).state(),
        State::Failed(Failure::FileMismatch { .. })
    ));
}

/// The name of a file that nobody can see for what it is.
#[test]
fn a_hidden_path_takes_the_yes_away() {
    let update = review("compare.json", "prepare-update");
    let mut reply = exchange("compare.json", "compare").reply;
    reply["diff"][0]["path"] = json!("run\u{202e}txt.sh");
    // The digest is over the canonical form, which for these members is the sorted one.
    let mut sorted: Vec<(&String, &Value)> = reply["diff"][0]
        .as_object()
        .expect("an object")
        .iter()
        .collect();
    sorted.sort_by_key(|(name, _)| *name);
    let sorted: Vec<String> = sorted
        .iter()
        .map(|(name, value)| format!("{}:{value}", json!(name)))
        .collect();
    let digest = Sha256::digest(format!("[{{{}}}]", sorted.join(",")).as_bytes());
    let digest: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    reply["diff_sha256"] = json!(digest);
    let mut phone = Phone::with(&update);
    assert_eq!(phone.page().no_yes, None);
    opens_files(&mut phone, "@example/hello-skill");
    let (id, _) = phone.ask("catalog.review_compare");
    phone.replies(id, answer(&reply));
    assert!(shown(&phone).is_some());
    assert_eq!(phone.page().no_yes, Some(NoYes::Hidden { places: 1 }));
}

/// A review can run out while somebody waits for its program. The page of the text says that it didn't come, and doesn't wait for ever.
#[test]
fn a_text_of_a_review_that_has_run_out_ends() {
    let review = with_program("one line");
    let mut phone = Phone::with(&review);
    opens_source(&mut phone);
    let (id, _) = phone.ask("catalog.review_source");
    phone.replies(id, refused("review_expired", &Value::Null));
    let page = phone.page();
    assert_eq!(page.text.expect("its page").state, TextState::Failed);
    assert_eq!(page.no_yes, Some(NoYes::Expired));
}
