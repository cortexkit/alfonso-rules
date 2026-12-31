//! English from the chat's facts, including cases the recorded pages don't reach.

use std::fmt::Write as _;
use std::path::Path;

use alfonso_chat_facts::{
    chat_levels, clock, module_names, money, refusal, sizes, spend_pause, transcript,
};
use serde_json::json;
use subc_protocol::ErrorBody;

#[path = "texts/details.rs"]
mod details;

fn line(out: &mut String, label: impl std::fmt::Display, value: impl AsRef<str>) {
    writeln!(out, "{label}: {:?}", value.as_ref()).unwrap();
}

fn times(out: &mut String) {
    let zone = clock::Zone::Utc;
    let now = 1_797_249_600_000;
    let minute = 60_000;
    let day = 24 * 60 * minute;
    for (name, at) in [
        ("today", now + 5_123),
        ("yesterday", now - day),
        ("this year", now - 60 * day),
        ("another year", now - 400 * day),
        ("out of range", i64::MAX),
    ] {
        line(
            out,
            format_args!("clock/{name}"),
            clock::clock(at, zone, alfonso_chat_facts::Language::English),
        );
        line(
            out,
            format_args!("clock seconds/{name}"),
            clock::clock_seconds(at, zone, alfonso_chat_facts::Language::English),
        );
        line(
            out,
            format_args!("day/{name}"),
            clock::day(at, zone, alfonso_chat_facts::Language::English),
        );
        line(
            out,
            format_args!("written at/{name}"),
            clock::written_at(at, now, zone, alfonso_chat_facts::Language::English),
        );
        line(
            out,
            format_args!("written at seconds/{name}"),
            clock::written_at_seconds(at, now, zone, alfonso_chat_facts::Language::English),
        );
        line(
            out,
            format_args!("from minute/{name}"),
            clock::from_minute(at, now, zone, alfonso_chat_facts::Language::English),
        );
    }
    for month in 0..12 {
        // The middle of each month, far enough from a boundary to use fixed strides.
        let at = 1_768_478_400_000 + month * 30 * day;
        line(
            out,
            format_args!("calendar month/{}", month + 1),
            clock::day(at, zone, alfonso_chat_facts::Language::English),
        );
    }
}

fn kinds(out: &mut String) {
    for kind in chat_levels::Kind::ALL {
        line(
            out,
            format_args!("kind/{kind:?}"),
            kind.label(alfonso_chat_facts::Language::English),
        );
        if let Some(short) = kind.short_form(alfonso_chat_facts::Language::English) {
            line(out, format_args!("kind/{kind:?}/short"), short);
        }
    }
    for stretches in chat_levels::Stretches::ALL {
        line(
            out,
            format_args!("stretches/{stretches:?}"),
            stretches.label(alfonso_chat_facts::Language::English),
        );
    }
    for level in chat_levels::Level::ALL {
        line(
            out,
            format_args!("level/{level:?}"),
            level.name(alfonso_chat_facts::Language::English),
        );
        line(
            out,
            format_args!("level/{level:?}/description"),
            level.says("Sam", alfonso_chat_facts::Language::English),
        );
        line(
            out,
            format_args!("level/{level:?}/without drops"),
            level.says_without_drops("Sam", alfonso_chat_facts::Language::English),
        );
    }
    for id in [
        "prefrontal",
        "prefrontal-core",
        "broca",
        "thalamus",
        "thalamus-harness",
        "insula",
        "claustrum",
        "callosum",
        "entorhinal",
        "astrocyte",
        "basal",
        "occipital",
        "colliculus",
        "engram",
        "plexus",
        "cingulate",
        "fusiform",
        "striatum",
        "magic-context",
        "mc",
        "synapse",
        "aft",
        "cerebellum",
        "Subconscious",
        "other-service",
    ] {
        line(
            out,
            format_args!("module/{id}"),
            module_names::label(id, alfonso_chat_facts::Language::English),
        );
    }
}

fn reads(out: &mut String) {
    for state in [
        transcript::Readable::Unrecorded,
        transcript::Readable::Unsupported,
        transcript::Readable::NotReadable,
        transcript::Readable::Ready,
    ] {
        if let Some(wait) = state.waiting(alfonso_chat_facts::Language::English) {
            line(out, format_args!("readable/{state:?}"), wait);
        }
    }
    line(
        out,
        "archive",
        transcript::archived_words("Sam", alfonso_chat_facts::Language::English),
    );
    line(
        out,
        "not backed up",
        transcript::not_backed_up_words(alfonso_chat_facts::Language::English),
    );
    for why in [
        transcript::Unlocking::KeyUnavailable,
        transcript::Unlocking::CredentialsUnavailable,
    ] {
        line(
            out,
            format_args!("unlock/{why:?}"),
            why.words(alfonso_chat_facts::Language::English),
        );
    }
    for (reason, path) in [
        (None, None),
        (Some("needs_folder"), None),
        (Some("needs_folder"), Some("/home/sam/work")),
        (Some("still_used"), None),
        (Some("failing"), None),
        (Some("needs_owner"), None),
        (Some("unknown"), None),
    ] {
        let refusal = ErrorBody {
            code: "provider_unavailable".into(),
            message: "".into(),
            detail: Some(json!({"cause": "session_restoring", "reason": reason, "path": path})),
        };
        let restore = transcript::Restoring::from_refusal(&refusal).unwrap();
        line(
            out,
            format_args!("restore/{reason:?}/{path:?}"),
            restore.words(alfonso_chat_facts::Language::English),
        );
    }
    let gone = refusal::chat_no_longer_kept(alfonso_chat_facts::Language::English);
    let gone = Some(gone.as_str());
    for (id, code, retries, gone) in [
        ("occipital", "not_admitted", false, None),
        ("occipital", "unknown_op", false, None),
        ("occipital", "unknown_session", false, None),
        ("occipital", "unknown_session", false, gone),
        ("occipital", "busy", true, None),
        ("occipital", "busy", false, None),
        ("occipital", "store_busy", true, None),
        ("prefrontal", "store_busy", true, None),
        ("occipital", "module_warming", true, None),
    ] {
        let words = refusal::read_refusal(
            id,
            "Chat Views",
            refusal::ReadSubject::Chat,
            code,
            retries,
            gone,
            alfonso_chat_facts::Language::English,
        );
        if let Some(words) = words {
            line(
                out,
                format_args!("refusal/{id}/{code}/{retries}/{gone:?}"),
                words,
            );
        }
    }
}

fn amounts(out: &mut String) {
    for bytes in [
        0,
        980,
        1_000,
        12_345,
        999_999,
        4_123_456,
        214_555_555,
        999_700_000,
        31_234_567_890,
        100_600_000_000,
        1_234_000_000_000,
    ] {
        line(
            out,
            format_args!("size/{bytes}"),
            sizes::size(bytes, alfonso_chat_facts::Language::English),
        );
        line(
            out,
            format_args!("size unit/{bytes}"),
            sizes::unit_of(bytes, alfonso_chat_facts::Language::English).1,
        );
    }
    for cents in [0, 1, 150, 123_450] {
        line(
            out,
            format_args!("dollars/{cents}"),
            money::dollars(cents, alfonso_chat_facts::Language::English),
        );
        line(
            out,
            format_args!("typed amount/{cents}"),
            money::typed(cents),
        );
    }
}

fn limits(out: &mut String) {
    let now = 1_797_249_600_000;
    let zone = clock::Zone::Utc;
    let minute = 60_000;
    let hour = 60 * minute;
    let day = 24 * hour;
    let mut limit = spend_pause::SpendLimit {
        scope: String::new(),
        id: None,
        period: String::new(),
        limit_nanos: 2_000_000_000,
        spent_nanos: 2_000_000_000,
        held_nanos: None,
        resets_at_ms: now + hour,
        reason: None,
    };
    for scope in ["alfonso", "project", "sign_in", "overall", "other"] {
        limit.scope = scope.into();
        for period in ["day", "month", "other"] {
            limit.period = period.into();
            for spent in [1_500_000_000, 2_000_000_000] {
                limit.spent_nanos = spent;
                for held in [
                    None,
                    Some(0),
                    Some(1_000_000),
                    Some(50_000_000),
                    Some(spent + 1),
                ] {
                    limit.held_nanos = held;
                    line(
                        out,
                        format_args!("spending/{scope}/{period}/{spent}/{held:?}"),
                        spend_pause::paused(
                            &limit,
                            false,
                            now,
                            zone,
                            alfonso_chat_facts::Language::English,
                        ),
                    );
                }
            }
        }
    }
    limit.scope = "overall".into();
    limit.period = "day".into();
    limit.held_nanos = None;
    for until in [
        -day,
        -minute,
        0,
        1,
        minute,
        hour,
        hour + minute,
        day,
        3 * day,
        i64::MAX - now,
    ] {
        limit.resets_at_ms = now + until;
        for card in [false, true] {
            line(
                out,
                format_args!("spending reset/{until}/{card}"),
                spend_pause::paused(
                    &limit,
                    card,
                    now,
                    zone,
                    alfonso_chat_facts::Language::English,
                ),
            );
        }
    }
    for reason in [
        None,
        Some("limit_reached"),
        Some("totals_unsynced"),
        Some("declined"),
        Some("other"),
    ] {
        limit.reason = reason.map(str::to_owned);
        for card in [false, true] {
            line(
                out,
                format_args!("spending reason/{reason:?}/{card}"),
                spend_pause::paused(
                    &limit,
                    card,
                    now,
                    zone,
                    alfonso_chat_facts::Language::English,
                ),
            );
        }
        for scope in [None, Some("sign_in")] {
            line(
                out,
                format_args!("voice message/{reason:?}/{scope:?}"),
                spend_pause::voice_message_ended(
                    reason,
                    scope,
                    alfonso_chat_facts::Language::English,
                ),
            );
        }
        if let Some(words) = spend_pause::dictation_ended(
            "spend_limit_reached",
            reason,
            alfonso_chat_facts::Language::English,
        ) {
            line(out, format_args!("dictation/{reason:?}"), words);
        }
    }
    line(
        out,
        "spending worker",
        spend_pause::worker_state(alfonso_chat_facts::Language::English),
    );
    line(
        out,
        "voice message with card",
        spend_pause::voice_message_card(alfonso_chat_facts::Language::English),
    );
}

fn endings(out: &mut String) {
    let now = 1_797_249_600_000;
    let zone = clock::Zone::Utc;
    let next = now + 65_000;
    let ending = |out: &mut String, case: &str, body: serde_json::Value| {
        let run: transcript::LastRun = serde_json::from_value(body).unwrap();
        if let Some(ending) = run.ending(now, zone, alfonso_chat_facts::Language::English) {
            line(out, format_args!("run/{case}"), ending.words);
        }
    };
    for (state, reason) in [
        ("active", "compaction_wait"),
        ("active", "context_ceiling_wait"),
        ("paused", "account_limit"),
        ("paused", "auth_required"),
        ("paused", "restart"),
        ("paused", "spend_limit"),
        ("max_steps", ""),
        ("context_ceiling", ""),
        ("cancelled", ""),
        ("interrupted", "runner_crash"),
        ("interrupted", "scope_ended"),
        ("interrupted", "host_interrupted"),
        ("error", ""),
        ("completed", ""),
    ] {
        for resume in [None, Some(next)] {
            ending(
                out,
                &format!("state/{state}/{reason}/{resume:?}"),
                json!({
                    "runId": "r", "state": state, "reason": reason, "resumeNotBeforeMs": resume,
                }),
            );
        }
    }
    for (class, code, cause) in [
        ("permanent", "account_selection_refused", None),
        ("permanent", "concurrency_full", None),
        ("permanent", "credential_vault_unavailable", None),
        ("permanent", "account_selection_final", None),
        (
            "permanent",
            "account_selection_final",
            Some(spend_pause::PLACEMENT_CHANGED),
        ),
        ("permanent", "billing_exhausted", None),
        ("permanent", "media_limit_exceeded", None),
        ("permanent", "tls_untrusted", None),
        ("permanent", "tls_expired", None),
        ("permanent", "tls_wrong_host", None),
        ("permanent", "proxy_unreachable", None),
        ("permanent", "proxy_refused", None),
        ("permanent", "proxy_wants_sign_in", None),
        ("permanent", "reasoning_deadline", None),
        ("permanent", "pre_user_unavailable", None),
        ("permanent", "scope_ended", None),
        ("permanent", "output_limit", None),
        ("permanent", "tool_loop", None),
        ("permanent", "provider_error", None),
        ("permanent", "other", None),
        ("permanent", "spend_check_unavailable", None),
        ("permanent", "spending_unsettled", None),
        ("transient", "", None),
        ("auth_required", "", None),
        ("provider_unavailable", "", None),
        ("context_overflow", "", None),
        ("compaction", "", None),
    ] {
        for reset in [None, Some(next)] {
            ending(
                out,
                &format!("error/{class}/{code}/{cause:?}/{reset:?}"),
                json!({
                    "runId": "r", "state": "error", "error": {"class": class, "providerCode": code, "cause": cause, "resetsAtMs": reset},
                }),
            );
        }
    }
    for (party, state, reason) in [
        ("nobody", "cancelled", ""),
        ("caller", "cancelled", ""),
        ("caller", "active", ""),
        ("runner", "paused", "tool_held"),
        ("runner", "paused", "account_free"),
        ("runner", "paused", "account_limit"),
        ("runner", "paused", "concurrency_full"),
        ("runner", "active", "auth_required"),
        ("runner", "active", "restart"),
        ("runner", "active", "no_network"),
        ("runner", "active", "credential_vault_unavailable"),
        ("runner", "active", "compaction_wait"),
        ("runner", "active", "context_ceiling_wait"),
        ("runner", "active", "other"),
        ("other", "active", ""),
    ] {
        for next in [None, Some(next)] {
            for deadline in [None, Some(now + 3_600_000)] {
                ending(
                    out,
                    &format!("wait/{party}/{state}/{reason}/{next:?}/{deadline:?}"),
                    json!({
                        "runId": "r", "state": state,
                        "awaits": {"party": party, "reason": reason, "sinceMs": now, "nextMs": next, "deadlineMs": deadline},
                    }),
                );
            }
        }
    }
    for (action, cause, label) in [
        ("sign_in", None, None),
        ("sign_in", None, Some("Work")),
        ("sign_in", Some("key_refused"), Some("Work")),
        ("approve", None, None),
        ("answer", None, None),
        ("other", None, None),
    ] {
        ending(
            out,
            &format!("person/{action}/{cause:?}/{label:?}"),
            json!({
                "runId": "r", "state": "active",
                "awaits": {"party": "person", "sinceMs": now, "person": {"action": action, "cause": cause, "on": label}},
            }),
        );
    }
    for delay in [None, Some(1_000), Some(5_000), Some(60_000), Some(65_000)] {
        for attempt in [None, Some(1), Some(2)] {
            ending(
                out,
                &format!("retry/{delay:?}/{attempt:?}"),
                json!({
                    "runId": "r", "state": "active",
                    "awaits": {"party": "runner", "reason": "provider_retry", "sinceMs": now, "nextMs": delay.map(|d| now + d), "attempt": attempt},
                }),
            );
        }
    }
}

#[test]
fn english_texts() {
    let mut out = String::new();
    times(&mut out);
    kinds(&mut out);
    reads(&mut out);
    amounts(&mut out);
    limits(&mut out);
    endings(&mut out);
    details::write(&mut out);

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/texts/english.txt");
    if std::env::var_os("UPDATE").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &out).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap(), out);
}
