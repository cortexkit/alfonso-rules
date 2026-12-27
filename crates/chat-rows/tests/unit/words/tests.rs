use super::*;
use crate::{notices, wake};

#[test]
fn time_hints_keep_the_delivery_distinct_from_the_item() {
    let arrived = Delivery::Arrived("21:08".into());
    let with_result = Delivery::WithResult("21:11".into());
    let woke = Delivery::Woken("21:12".into());
    for (mark, time, delivery, single, expected) in [
        (
            Mark::WorkerAsks,
            "21:07",
            Some(&arrived),
            true,
            "Asked 21:07 · Arrived 21:08",
        ),
        (
            Mark::Command,
            "21:11",
            Some(&with_result),
            true,
            "Arrived with a result 21:11",
        ),
        (Mark::Message, "21:11", None, true, "Sent 21:11"),
        (Mark::Rooms, "21:12", Some(&woke), false, "Posted 21:12"),
        (
            Mark::Rooms,
            "9 Dec 21:11",
            Some(&with_result),
            false,
            "Posted 9 Dec 21:11 · Arrived 21:11",
        ),
        (Mark::Notice, "", Some(&arrived), true, "Arrived 21:08"),
    ] {
        assert_eq!(
            time_hint(
                mark,
                time,
                delivery,
                single,
                delivery.is_some_and(|how| how.time() == time),
                Language::English
            )
            .as_deref(),
            Some(expected)
        );
    }
    assert_eq!(
        time_hint(Mark::Message, "", None, true, false, Language::English),
        None
    );
}

#[test]
fn words_grow_with_the_text_but_stay_inside_the_centred_margins() {
    let short = Body::Text(Words::whole(
        "First paragraph.\n\nSecond paragraph.\n\nLast paragraph.",
    ));
    assert_eq!(short.preferred_width(), 480.);
    let long_line = "Text that keeps going until the line no longer fits on a compact card. ";
    let long = Body::Text(Words::whole(format!(
        "{}\n{}",
        long_line.repeat(3),
        "More.\n".repeat(59)
    )));
    assert_eq!(long.preferred_width(), 720.);
}

#[test]
fn a_single_items_words_use_the_whole_stored_delivery() {
    let calls = notices::decode(&wake::sample("03-notices-riding-wake.json")).unwrap();
    let one = &calls["ck_one"][0];
    let wake = one.wake.as_ref().unwrap();
    let body = "First paragraph.\n\n**Second paragraph.**";
    assert_eq!(
        Words::for_wake(&wake.items[0], wake, Some(&Arc::from(body))),
        Words::whole(body)
    );
}

#[test]
fn words_keep_the_whole_batch_and_seek_to_the_items_first_words() {
    let records = wake::decode(&wake::sample("02-wake-records.json")).unwrap();
    let record = &records["msg_3"];
    let text = "Here are the numbers you asked for.\n\nBuild is **green**.";
    let delivered = Arc::from(text);
    let words = Words::for_wake(&record.items[0], record, Some(&delivered));
    assert_eq!(words.text.as_ref(), text);
    assert!(Arc::ptr_eq(&words.text, &delivered));
    assert_eq!(
        words.seek.as_deref(),
        Some("Here are the numbers you asked")
    );
    assert_eq!(
        words.others_note(Language::English).as_deref(),
        Some("This arrived together with 39 other things; all of it is shown.")
    );
    assert!(!words.excerpt);
}

#[test]
fn the_excerpt_is_used_only_without_the_delivery_and_says_it_is_a_preview() {
    let calls = notices::decode(&wake::sample("03-notices-riding-wake.json")).unwrap();
    let wake = calls["ck_one"][0].wake.as_ref().unwrap();
    let words = Words::for_wake(&wake.items[0], wake, None);
    assert_eq!(words.text.as_ref(), "Delivered: the flaky test is fixed.");
    assert_eq!(
        words.cut_note(Language::English).as_deref(),
        Some("This is the start of the notice; the chat holds no more of it.")
    );
    assert_eq!(words.seek, None);
}

#[test]
fn command_words_keep_the_recorded_command_state_output_and_cut_flag() {
    let samples =
        alfonso_chat_facts::test_support::fixtures().join("phone-reader-notice-records-aft-v6");
    let records = wake::decode_notices(
        &std::fs::read(samples.join("02-wake-records-with-notices.json")).unwrap(),
    )
    .unwrap();
    let command = |id| Command::from_record(&records[id], Language::English).unwrap();
    let failed = command("msg_3");
    assert_eq!(failed.command, "cargo build --release");
    assert_eq!(failed.standing, "Exit 1 · took 3 m 00 s");
    assert_eq!(failed.output, "Compiling release…\nerror: build failed\n");
    assert_eq!(
        failed.copy_text(),
        "cargo build --release\n\nExit 1 · took 3 m 00 s\n\nCompiling release…\nerror: build failed\n"
    );
    for language in Language::ALL
        .into_iter()
        .filter(|language| *language != Language::English && chat_words::has(*language))
    {
        let translated = Command::from_record(&records["msg_3"], language).unwrap();
        assert_ne!(translated.standing, failed.standing);
        assert_eq!(translated.command, failed.command);
        assert_eq!(translated.output, failed.output);
        assert_eq!(
            translated.copy_text(),
            format!(
                "{}\n\n{}\n\n{}",
                failed.command, translated.standing, failed.output
            )
        );
    }
    assert_eq!(
        failed.cut_note(Language::English).as_deref(),
        Some("The record holds only the end of the output.")
    );
    assert_eq!(command("msg_2").standing, "Exit 0 · took 22 m 00 s");
    assert_eq!(command("msg_2").cut_note(Language::English), None);
    assert_eq!(command("msg_4").standing, "Killed after 3 m 00 s");
    assert_eq!(command("msg_5").standing, "Timed out after 30 m 00 s");
    assert_eq!(
        command("msg_6").standing,
        "Watch matched · Still running, 1 m 35 s so far"
    );

    let calls =
        notices::decode(&std::fs::read(samples.join("03-notices-riding.json")).unwrap()).unwrap();
    let running = Command::from_record(
        calls["ck_one"][0].notice_record.as_ref().unwrap(),
        Language::English,
    )
    .unwrap();
    assert_eq!(running.standing, "Still running, 20 m 00 s so far");
    assert!(running.output.is_empty());
}
