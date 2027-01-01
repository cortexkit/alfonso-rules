use super::{clock, json, line, transcript};
use alfonso_chat_facts::{ask_calls, call_record, files, opens, phrases, spoken, typed_number};

pub(super) fn write(out: &mut String) {
    asks(out);
    calls(out);
    models(out);
    host(out);
    links(out);
    quantities(out);
}

fn asks(out: &mut String) {
    use ask_calls::{Closing, Ended, Recipient, Standing};

    let sam = Recipient {
        agent: Some("sam".into()),
        name: Some("Sam".into()),
    };
    let unnamed = Recipient::default();
    for (name, who) in [("named", &sam), ("unnamed", &unnamed)] {
        line(
            out,
            format_args!("recipient/{name}/asked"),
            who.asked(alfonso_chat_facts::Language::English),
        );
        line(
            out,
            format_args!("recipient/{name}/waiting"),
            who.waits(alfonso_chat_facts::Language::English),
        );
        line(
            out,
            format_args!("recipient/{name}/answered"),
            who.answered(alfonso_chat_facts::Language::English),
        );
        line(
            out,
            format_args!("recipient/{name}/not for you"),
            who.not_yours("Alma", alfonso_chat_facts::Language::English),
        );
    }
    for (name, standing) in [
        ("checking", Standing::Checking),
        ("not filed", Standing::NotFiled),
        ("open", Standing::Open),
        ("with named", Standing::With(sam.clone())),
        ("with unnamed", Standing::With(unnamed.clone())),
        ("pruned", Standing::Ended(Ended::Pruned)),
    ] {
        line(
            out,
            format_args!("ask/{name}"),
            standing.words(alfonso_chat_facts::Language::English).0,
        );
    }
    for (who, recipient) in [
        ("person", None),
        ("named", Some(sam)),
        ("unnamed", Some(unnamed)),
    ] {
        for (end, closing) in [
            ("with fonso", Closing::WithFonso),
            (
                "answered",
                Closing::Answered {
                    at: 1,
                    delivered: true,
                },
            ),
            ("dismissed", Closing::Dismissed { at: 1, note: None }),
            ("cancelled", Closing::Cancelled { at: 1, cause: None }),
            (
                "default",
                Closing::Proceeded {
                    at: 1,
                    with: Some("Ship it".into()),
                },
            ),
            ("without default", Closing::Proceeded { at: 1, with: None }),
        ] {
            for form in [false, true] {
                for answer in [None, Some("Ship it".into()), Some("Not an option".into())] {
                    let standing = Standing::Ended(Ended::Closed {
                        recipient: recipient.clone(),
                        closing: closing.clone(),
                        answer: answer.clone(),
                        form,
                        options: vec!["Ship it".into()],
                    });
                    line(
                        out,
                        format_args!("ask/{who}/{end}/{form}/{answer:?}"),
                        standing.words(alfonso_chat_facts::Language::English).0,
                    );
                }
            }
        }
    }
}

fn calls(out: &mut String) {
    let now = 1_797_249_600_000;
    let day = 86_400_000;
    let zone = clock::Zone::Utc;
    for (place, start) in [
        ("today", now),
        ("yesterday", now - day),
        ("this year", now - 20 * day),
        ("other year", now - 400 * day),
        ("unknown", i64::MAX),
    ] {
        for (duration, camera) in [
            (45_000, None),
            (360_000, Some(false)),
            (3_600_000, Some(true)),
            (4_320_000, Some(true)),
        ] {
            let mut call = call_record::CallRecord {
                call_id: "call".into(),
                started_at_ms: start,
                duration_ms: duration,
                camera,
                lines: Vec::new(),
                omitted_lines: 0,
                passed_on: Vec::new(),
            };
            line(
                out,
                format_args!("voice/{place}/{duration}/title"),
                call.title(alfonso_chat_facts::Language::English),
            );
            line(
                out,
                format_args!("voice/{place}/{duration}/heading"),
                call.heading(now, zone, alfonso_chat_facts::Language::English),
            );
            let began = clock::written_at(start, now, zone, alfonso_chat_facts::Language::English);
            line(
                out,
                format_args!("voice/{place}/{duration}/not kept"),
                call.under(began.clone(), alfonso_chat_facts::Language::English),
            );
            call.lines.push(call_record::Spoken {
                who: call_record::Who::Person,
                text: "Hello".into(),
            });
            line(
                out,
                format_args!("voice/{place}/{duration}/kept"),
                call.under(began, alfonso_chat_facts::Language::English),
            );
        }
    }
    line(
        out,
        "voice start missing",
        call_record::start_missing(alfonso_chat_facts::Language::English),
    );
}

fn models(out: &mut String) {
    use transcript::{ModelEnd, ModelGone, ModelList, Naming, Whose};

    line(
        out,
        "choose model",
        transcript::choose_model(alfonso_chat_facts::Language::English),
    );
    for (model, provider) in [
        (None, None),
        (Some("claude-opus-4-5"), Some("anthropic")),
        (Some("example-model"), Some("unknown-provider")),
    ] {
        for computer in [None, Some("Workshop")] {
            for end in [ModelEnd::NotSignedIn, ModelEnd::Unknown] {
                for whose in [Whose::Fonso, Whose::Session] {
                    let gone = ModelGone {
                        end,
                        model: provider
                            .zip(model)
                            .map(|(provider, model)| (provider.into(), model.into())),
                    };
                    let naming = Naming {
                        whose: transcript::Whose::Fonso,
                        computer,
                        models: None,
                    };
                    line(
                        out,
                        format_args!("model/{end:?}/{whose:?}/{model:?}/{computer:?}/why"),
                        gone.why(whose, naming, alfonso_chat_facts::Language::English),
                    );
                    line(
                        out,
                        format_args!("model/{end:?}/{whose:?}/{model:?}/{computer:?}/sentence"),
                        gone.sentence(whose, naming, alfonso_chat_facts::Language::English),
                    );
                }
            }
        }
    }
    for name in [None, Some("Workshop"), Some(" ")] {
        for paired in [false, true] {
            line(
                out,
                format_args!("computer/{name:?}/{paired}/start"),
                transcript::computer_label(name, paired, alfonso_chat_facts::Language::English),
            );
            line(
                out,
                format_args!("computer/{name:?}/{paired}/within"),
                transcript::computer_within(name, paired, alfonso_chat_facts::Language::English),
            );
        }
    }
    for list in [
        ModelList::Withdrawn,
        ModelList::Unchecked,
        ModelList::Replaced,
    ] {
        if let Some(words) = list.waiting("Workshop", alfonso_chat_facts::Language::English) {
            line(out, format_args!("model list/{list:?}/waiting"), words);
        }
        line(
            out,
            format_args!("model list/{list:?}/given back"),
            list.given_back("Workshop", alfonso_chat_facts::Language::English),
        );
    }
    for cause in [
        None,
        Some("trust_record_unreadable"),
        Some("model_list_replaced"),
        Some("other"),
    ] {
        let run: transcript::LastRun =
            serde_json::from_value(json!({"runId": "r", "state": "error", "error": {
                "class": "transient", "providerCode": "catalog_withdrawn", "cause": cause,
            }}))
            .unwrap();
        let words = run
            .ending_on(
                1,
                clock::Zone::Utc,
                "Workshop",
                alfonso_chat_facts::Language::English,
            )
            .unwrap()
            .words;
        line(out, format_args!("model list/{cause:?}/stopped"), words);
    }
}

fn host(out: &mut String) {
    use transcript::{HostNote, MessageError};

    for note in [
        HostNote::Interrupted,
        HostNote::InterruptedForToolUse,
        HostNote::ContinuedAfterInterruption,
        HostNote::ContinuedAfterRestart,
        HostNote::ContinuedAfterOutputLimit,
        HostNote::AnswerCheck,
    ] {
        line(
            out,
            format_args!("host note/{}", note.code()),
            note.words(alfonso_chat_facts::Language::English),
        );
    }
    for (name, status_code, is_retryable) in [
        ("APIError", Some(503), Some(true)),
        ("APIError", Some(400), None),
        ("APIError", None, None),
        ("ProviderAuthError", None, None),
        ("MessageAbortedError", None, None),
        ("MessageOutputLengthError", None, None),
        ("other", None, None),
    ] {
        let error = MessageError {
            name: name.into(),
            message: "Host words".into(),
            status_code,
            is_retryable,
        };
        line(
            out,
            format_args!("message error/{name}/{status_code:?}/{is_retryable:?}"),
            error.summary(alfonso_chat_facts::Language::English),
        );
    }
    for who in ["runner", "plugin", "host", "provider", "another_module"] {
        line(
            out,
            format_args!("speaker/{who}"),
            transcript::who_said(who, alfonso_chat_facts::Language::English),
        );
    }
}

fn links(out: &mut String) {
    use opens::Opens;

    for (label, opens) in [
        (
            "conversation",
            Opens::Conversation {
                from: "sam".into(),
                to: "alma".into(),
                message: "m1".into(),
            },
        ),
        (
            "sent",
            Opens::Sent {
                to: Some("Sam".into()),
                message: None,
            },
        ),
        (
            "sent unknown",
            Opens::Sent {
                to: None,
                message: None,
            },
        ),
        (
            "room",
            Opens::Room {
                room: "room".into(),
                seq: 12,
            },
        ),
        (
            "work",
            Opens::Work {
                item: None,
                task: Some("task".into()),
            },
        ),
        (
            "sidekick",
            Opens::Sidekick {
                id: "sidekick".into(),
            },
        ),
        (
            "command",
            Opens::Command {
                task: "command".into(),
            },
        ),
        ("ask", Opens::Ask { id: "ask".into() }),
        (
            "approval",
            Opens::Approval {
                id: "approval".into(),
            },
        ),
        ("words", Opens::Words),
    ] {
        for (peer, room) in [(None, None), (Some("Sam"), Some("#release"))] {
            line(
                out,
                format_args!("open/{label}/{peer:?}/{room:?}"),
                opens.spoken_label(peer, room, alfonso_chat_facts::Language::English),
            );
        }
    }
    for mime in [
        None,
        Some("image/png"),
        Some("video/mp4"),
        Some("audio/ogg"),
        Some("application/pdf"),
        Some("text/plain"),
    ] {
        line(
            out,
            format_args!("file/{mime:?}"),
            files::chat_file_name(mime, alfonso_chat_facts::Language::English),
        );
    }
}

fn quantities(out: &mut String) {
    for names in [
        vec![],
        vec!["Sam"],
        vec!["Sam", "Alma"],
        vec!["Sam", "Alma", "Clio"],
    ] {
        line(
            out,
            format_args!("and/{names:?}"),
            phrases::and_list(&names, alfonso_chat_facts::Language::English),
        );
        line(
            out,
            format_args!("or/{names:?}"),
            phrases::or_list(&names, alfonso_chat_facts::Language::English),
        );
    }
    line(
        out,
        "screen reader action on name",
        spoken::on("Remove…", "Workshop", alfonso_chat_facts::Language::English),
    );
    line(
        out,
        "screen reader action about name",
        spoken::about("Details", "Workshop", alfonso_chat_facts::Language::English),
    );
    line(
        out,
        "screen reader action about text",
        spoken::about_text(
            "Read the notice",
            "The build passed.",
            alfonso_chat_facts::Language::English,
        ),
    );
    line(
        out,
        "screen reader action no text",
        spoken::about_text("Read the notice", "", alfonso_chat_facts::Language::English),
    );
    line(
        out,
        "decimal comma hint",
        typed_number::write_with_point("12.50", alfonso_chat_facts::Language::English),
    );
}
