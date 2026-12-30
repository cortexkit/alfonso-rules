//! The recovery-key phrases render the signed roles and display IDs as supplied.

use cause_words::{Phrase, PhraseProblem, Reader, Value, phrase};
use sentences::{Language, text};

const SENDER: &str = "Café Oak";
const RECEIVER: &str = "Lake Desk 🦆";
const FULL_SENDER_ID: &str = "9a1b770246dc582398a10d395abc782d";
const FULL_RECEIVER_ID: &str = "cc397b399340c1ac6b296d735abc782d";

fn typed(code: &str, values: &[(&str, &str)]) -> Phrase {
    values
        .iter()
        .fold(Phrase::new(code), |phrase, &(key, value)| {
            phrase.with_value(key, Value::String(value.to_owned()))
        })
}

fn render(language: Language, code: &str, values: &[(&str, &str)]) -> String {
    let reader = Reader {
        language,
        names: &crate::Own,
    };
    // These are card phrases, not notices about the computer that filed them.
    let sentence = phrase(&typed(code, values), "cingulate", None, &reader)
        .unwrap_or_else(|problem| panic!("{code} in {language:?}: {problem:?}"));
    text(&sentence)
}

#[test]
fn the_recorded_recovery_transfer_names_keep_their_roles_in_every_language() {
    use Language::{English, French, German, SimplifiedChinese, Spanish, Turkish};

    for (language, question, warning) in [
        (
            English,
            "Give the recovery key of Café Oak to Lake Desk 🦆?",
            "Removing Lake Desk 🦆 doesn’t take the key back",
        ),
        (
            German,
            "Den Wiederherstellungsschlüssel von Café Oak an Lake Desk 🦆 weitergeben?",
            "Auch wenn du Lake Desk 🦆 entfernst, kannst du den Schlüssel nicht zurückholen",
        ),
        (
            Spanish,
            "¿Dar la clave de recuperación de Café Oak a Lake Desk 🦆?",
            "Aunque quites el equipo Lake Desk 🦆, no podrás retirarle la clave",
        ),
        (
            French,
            "Donner la clé de récupération de l’ordinateur Café Oak à l’ordinateur Lake Desk 🦆\u{202f}?",
            "Retirer l’ordinateur Lake Desk 🦆 ne permet pas de lui reprendre la clé",
        ),
        (
            Turkish,
            "Café Oak bilgisayarının kurtarma anahtarı Lake Desk 🦆 bilgisayarına verilsin mi?",
            "Lake Desk 🦆 bilgisayarını kaldırsanız bile verdiğiniz anahtarı geri alamazsınız",
        ),
        (
            SimplifiedChinese,
            "要把 Café Oak 的恢复密钥交给 Lake Desk 🦆 吗？",
            "即使移除 Lake Desk 🦆，也无法收回已交给它的密钥",
        ),
    ] {
        assert_eq!(
            render(
                language,
                "give_recovery_key_question",
                &[("sender", SENDER), ("receiver", RECEIVER)],
            ),
            question
        );
        assert_eq!(
            render(language, "recovery_key_stays", &[("receiver", RECEIVER)]),
            warning
        );
        for (name, id, expected) in [
            (SENDER, "…5abc782d", "Café Oak (…5abc782d)"),
            (RECEIVER, "…747a14d6", "Lake Desk 🦆 (…747a14d6)"),
            (
                SENDER,
                FULL_SENDER_ID,
                "Café Oak (9a1b770246dc582398a10d395abc782d)",
            ),
            (
                SENDER,
                FULL_RECEIVER_ID,
                "Café Oak (cc397b399340c1ac6b296d735abc782d)",
            ),
        ] {
            assert_eq!(
                render(
                    language,
                    "computer_with_id",
                    &[("computer", name), ("id", id)]
                ),
                expected
            );
        }
    }
}

#[test]
fn french_preserves_names_starting_with_a_vowel() {
    assert_eq!(
        render(
            Language::French,
            "give_recovery_key_question",
            &[("sender", "Émile"), ("receiver", "Atelier")],
        ),
        "Donner la clé de récupération de l’ordinateur Émile à l’ordinateur Atelier\u{202f}?"
    );
}

#[test]
fn recovery_transfer_phrases_render_maximum_length_unicode_names_in_every_language() {
    // The released recovery-transfer decoder accepts names of up to 64 Unicode scalars without normalization.
    let sender = "Cafe\u{301}·京🦆".repeat(8);
    let receiver = "𠮷🧪𐐷🖥".repeat(16);
    assert_eq!(sender.chars().count(), 64);
    assert_eq!(receiver.chars().count(), 64);

    for language in Language::ALL {
        let question = render(
            language,
            "give_recovery_key_question",
            &[("sender", &sender), ("receiver", &receiver)],
        );
        assert!(
            question
                .split_once(&sender)
                .is_some_and(|(_, rest)| rest.contains(&receiver)),
            "{language:?}: {question}"
        );
        let warning = render(language, "recovery_key_stays", &[("receiver", &receiver)]);
        assert!(warning.contains(&receiver), "{language:?}: {warning}");
        for (name, id) in [(&sender, FULL_SENDER_ID), (&receiver, FULL_RECEIVER_ID)] {
            assert_eq!(
                render(
                    language,
                    "computer_with_id",
                    &[("computer", name), ("id", id)]
                ),
                format!("{name} ({id})")
            );
        }

        for (code, english) in [
            ("recovery_transfer", "Recovery key for another computer"),
            ("recovery_transfer_from", "From"),
            ("recovery_transfer_to", "To"),
            ("recovery_transfer_opens", "What it opens"),
            (
                "recovery_key_opens",
                "Any cloud backup or copy of a vault that this key protects, including keys in it that are kept on one computer only.",
            ),
            ("recovery_transfer_later", "Later"),
            ("give_recovery_key", "Give recovery key"),
            ("decline", "Decline"),
        ] {
            let shown = render(language, code, &[]);
            assert!(!shown.is_empty(), "{code} in {language:?}");
            if language == Language::English {
                assert_eq!(shown, english, "{code}");
            }
        }
    }
}

#[test]
fn the_recovery_key_scope_warning_takes_no_sender() {
    for language in Language::ALL {
        let reader = Reader {
            language,
            names: &crate::Own,
        };
        assert_eq!(
            phrase(
                &typed("recovery_key_opens", &[("sender", SENDER)]),
                "cingulate",
                None,
                &reader,
            ),
            Err(PhraseProblem::Value("sender".to_owned()))
        );
    }
}
