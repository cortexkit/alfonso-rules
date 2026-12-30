//! Work paused at the limit of one sign-in names it, where the app knows what the
//! person calls it.

use alfonso_chat_facts::{
    Language,
    clock::Zone,
    spend_pause::{SpendLimit, paused, paused_named},
    transcript::{LastRun, Naming},
};
use serde_json::json;

const NOW: i64 = 1_797_249_600_000;
const ID: &str = "apikey:openai:second";

fn limit(scope: &str, period: &str, spent_nanos: u64) -> SpendLimit {
    SpendLimit {
        scope: scope.into(),
        id: Some(ID.into()),
        period: period.into(),
        limit_nanos: 1_000_000_000,
        spent_nanos,
        held_nanos: Some(0),
        resets_at_ms: NOW + 60 * 60_000,
        reason: None,
    }
}

fn says(limit: &SpendLimit, saved: Option<&str>, language: Language) -> String {
    paused_named(limit, false, NOW, Zone::Utc, saved, language)
}

/// The daily limit reached, the monthly one reached, and the same two when the
/// next step doesn't fit into what is left.
const SENTENCES: [(Language, [&str; 4]); 6] = [
    (
        Language::English,
        [
            "Paused: the sign-in “Second key” reached its $1.00 daily spending limit. ",
            "Paused: the sign-in “Second key” reached its $1.00 monthly spending limit. ",
            "Paused: the next step could cost more than the $1.00 daily spending limit of the sign-in “Second key” has left. ",
            "Paused: the next step could cost more than the $1.00 monthly spending limit of the sign-in “Second key” has left. ",
        ],
    ),
    (
        Language::German,
        [
            "Pausiert: Die Anmeldung „Second key“ hat ihr tägliches Ausgabenlimit von 1,00 $ erreicht. ",
            "Pausiert: Die Anmeldung „Second key“ hat ihr monatliches Ausgabenlimit von 1,00 $ erreicht. ",
            "Pausiert: Der nächste Schritt könnte mehr kosten, als vom täglichen Ausgabenlimit von 1,00 $ für die Anmeldung „Second key“ übrig ist. ",
            "Pausiert: Der nächste Schritt könnte mehr kosten, als vom monatlichen Ausgabenlimit von 1,00 $ für die Anmeldung „Second key“ übrig ist. ",
        ],
    ),
    (
        Language::Spanish,
        [
            "En pausa: la sesión «Second key» alcanzó su límite de gasto diario de 1,00 $. ",
            "En pausa: la sesión «Second key» alcanzó su límite de gasto mensual de 1,00 $. ",
            "En pausa: el siguiente paso podría costar más de lo que queda del límite de gasto diario de 1,00 $ de la sesión «Second key». ",
            "En pausa: el siguiente paso podría costar más de lo que queda del límite de gasto mensual de 1,00 $ de la sesión «Second key». ",
        ],
    ),
    (
        Language::French,
        [
            "En pause\u{a0}: la session «\u{202f}Second key\u{202f}» a atteint sa limite de dépenses quotidienne de 1,00 $. ",
            "En pause\u{a0}: la session «\u{202f}Second key\u{202f}» a atteint sa limite de dépenses mensuelle de 1,00 $. ",
            "En pause\u{a0}: la prochaine étape pourrait coûter plus que ce qui reste de la limite de dépenses quotidienne de la session «\u{202f}Second key\u{202f}», fixée à 1,00 $. ",
            "En pause\u{a0}: la prochaine étape pourrait coûter plus que ce qui reste de la limite de dépenses mensuelle de la session «\u{202f}Second key\u{202f}», fixée à 1,00 $. ",
        ],
    ),
    (
        Language::Turkish,
        [
            "Duraklatıldı: “Second key” oturumu, $1,00 tutarındaki günlük harcama sınırına ulaştı. ",
            "Duraklatıldı: “Second key” oturumu, $1,00 tutarındaki aylık harcama sınırına ulaştı. ",
            "Duraklatıldı: sonraki adımın maliyeti, “Second key” oturumunun $1,00 tutarındaki günlük harcama sınırından kalan tutarı aşabilir. ",
            "Duraklatıldı: sonraki adımın maliyeti, “Second key” oturumunun $1,00 tutarındaki aylık harcama sınırından kalan tutarı aşabilir. ",
        ],
    ),
    (
        Language::SimplifiedChinese,
        [
            "已暂停：名为“Second key”的登录已达到 $1.00 的每日支出限额。",
            "已暂停：名为“Second key”的登录已达到 $1.00 的每月支出限额。",
            "已暂停：下一步费用可能超过剩余额度。名为“Second key”的登录，其每日支出限额为 $1.00。",
            "已暂停：下一步费用可能超过剩余额度。名为“Second key”的登录，其每月支出限额为 $1.00。",
        ],
    ),
];

#[test]
fn a_named_sign_in_is_named_in_every_language() {
    for (language, sentences) in SENTENCES {
        let cases = [
            ("day", 1_000_000_000),
            ("month", 1_000_000_000),
            ("day", 900_000_000),
            ("month", 900_000_000),
        ];
        for ((period, spent), sentence) in cases.into_iter().zip(sentences) {
            let limit = limit("sign_in", period, spent);
            let named = says(&limit, Some("Second key"), language);
            assert!(named.starts_with(sentence), "{named}");
            assert!(!named.contains("apikey"), "{named}");
            // What counts against the limit and when it resets stay as they are.
            let unnamed = paused(&limit, false, NOW, Zone::Utc, language);
            let (_, rest) = named.split_at(sentence.len());
            assert!(unnamed.ends_with(rest) && !rest.is_empty(), "{unnamed}");
        }
    }
}

#[test]
fn without_a_name_that_can_be_seen_the_sentence_is_the_old_one() {
    let day = limit("sign_in", "day", 1_000_000_000);
    let old = "Paused: the Fonso’s sign-in reached its $1.00 daily spending limit. ";
    for saved in [None, Some(""), Some(" \n\t "), Some("\u{200b}\u{202e}")] {
        let words = says(&day, saved, Language::English);
        assert!(words.starts_with(old), "{saved:?}: {words}");
        assert_eq!(
            words,
            paused(&day, false, NOW, Zone::Utc, Language::English)
        );
    }
}

#[test]
fn a_name_is_quoted_as_every_text_of_a_person() {
    let day = limit("sign_in", "day", 1_000_000_000);
    let quoted = |saved: &str, language| {
        let words = says(&day, Some(saved), language);
        let marks = match language {
            Language::German => ('„', '“'),
            Language::Spanish => ('«', '»'),
            _ => ('“', '”'),
        };
        let from = words.find(marks.0).unwrap() + marks.0.len_utf8();
        words[from..words[from..].find(marks.1).unwrap() + from].to_owned()
    };
    // A mark inside is the one for a quote inside of a quote.
    assert_eq!(quoted("The “big” one", Language::English), "The ‘big’ one");
    assert_eq!(quoted("Der „große“", Language::German), "Der ‚große‘");
    assert_eq!(quoted("La «grande»", Language::Spanish), "La “grande”");
    // The name stays on one line, and what could turn the direction of the words around it is left out.
    assert_eq!(
        quoted("  Second\n\u{202e}key ", Language::English),
        "Second key"
    );
    // Hebrew stands between two marks that keep its direction from the words around it.
    assert_eq!(
        quoted("מפתח שני", Language::English),
        "\u{2068}מפתח שני\u{2069}"
    );
    let long = quoted(&"a".repeat(5_000), Language::English);
    assert!(long.ends_with("a…") && long.chars().count() < 1_000);
}

#[test]
fn another_limit_never_uses_the_name() {
    for scope in ["alfonso", "project", "overall", "later"] {
        for period in ["day", "month", "later"] {
            for spent in [900_000_000, 1_000_000_000] {
                let limit = limit(scope, period, spent);
                for (language, _) in SENTENCES {
                    assert_eq!(
                        says(&limit, Some("Second key"), language),
                        paused(&limit, false, NOW, Zone::Utc, language)
                    );
                }
            }
        }
    }
    // Nor does a pause that isn't about how much was spent.
    for reason in ["totals_unsynced", "later"] {
        let mut limit = limit("sign_in", "day", 1_000_000_000);
        limit.reason = Some(reason.into());
        assert_eq!(
            says(&limit, Some("Second key"), Language::English),
            paused(&limit, false, NOW, Zone::Utc, Language::English)
        );
    }
}

#[test]
fn a_paused_run_asks_for_the_name_of_its_sign_in_and_of_nothing_else() {
    let ending = |scope: &str, id: Option<&str>| {
        let run: LastRun = serde_json::from_value(json!({
            "runId": "r", "state": "paused", "reason": "spend_limit",
            "spendLimit": {
                "scope": scope, "id": id, "period": "month", "limitNanos": 1_000_000_000,
                "spentNanos": 1_000_000_000, "resetsAtMs": NOW + 60_000,
            },
        }))
        .unwrap();
        let asked = std::cell::RefCell::new(Vec::new());
        let saved = |id: &str| {
            asked.borrow_mut().push(id.to_owned());
            (id == ID).then(|| "Second key".to_owned())
        };
        let english = Language::English;
        let named = run
            .ending_saved(NOW, Zone::Utc, "Studio", Naming::default(), &saved, english)
            .unwrap();
        let before = run.ending(NOW, Zone::Utc, english).unwrap();
        (named.words, before.words, asked.into_inner())
    };
    let (named, before, asked) = ending("sign_in", Some(ID));
    assert!(named.starts_with(
        "Paused: the sign-in “Second key” reached its $1.00 monthly spending limit. "
    ));
    assert!(
        before
            .starts_with("Paused: the Fonso’s sign-in reached its $1.00 monthly spending limit. ")
    );
    assert_eq!(asked, [ID]);

    // An id that the app has no name for is never shown.
    let (named, before, asked) = ending("sign_in", Some("oauth:openai:other"));
    assert_eq!(named, before);
    assert_eq!(asked, ["oauth:openai:other"]);

    for (scope, id) in [("sign_in", None), ("project", Some(ID)), ("overall", None)] {
        let (named, before, asked) = ending(scope, id);
        assert_eq!(named, before);
        assert!(asked.is_empty(), "{scope}");
    }
}
