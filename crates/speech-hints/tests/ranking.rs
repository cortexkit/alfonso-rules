//! Spelling, ordering, and privacy at the recording boundary.

use sentences::Language::{self, *};
use serde_json::{Number, json};
use speech_hints::{Context, Term, rank};

fn term(text: &str, weight: f64) -> Term {
    Term {
        text: text.to_owned(),
        weight: Number::from_f64(weight).unwrap(),
    }
}

fn texts(terms: &[Term]) -> Vec<&str> {
    terms.iter().map(|term| term.text.as_str()).collect()
}

#[test]
fn supplied_fonso_and_other_matches_keep_service_order_and_spelling() {
    let terms = [
        term("Laptop", 0.1),
        term("fOnSo", 0.25),
        term("STUDIO", 0.56),
        term("Fonso", 0.99),
        term("Mail", 0.3),
        term("laptop", 0.5),
    ];
    let original = terms.clone();
    let visible = ["On Studio, ask FONSO, Claude or Alfonso?", "Try Claude."];
    let ranked = Context::new(English, visible).rank(&terms);
    assert_eq!(
        ranked,
        [
            terms[1].clone(),
            terms[2].clone(),
            term("Claude", 1.0),
            term("Alfonso", 1.0),
            terms[0].clone(),
            terms[4].clone(),
        ]
    );
    assert_eq!(rank(English, visible, &terms), ranked);
    assert_eq!(terms, original);
}

#[test]
fn public_names_are_canonical_and_in_first_appearance_order() {
    let visible = ["ALFONSO, fonSOS, cLaUdE", "claude; FONSO, cortexKIT"];
    let ranked = rank(English, visible, &[]);
    assert_eq!(
        ranked,
        ["Alfonso", "Fonsos", "Claude", "Fonso", "CortexKit"].map(|text| term(text, 1.0))
    );
}

#[test]
fn matches_whole_words_identifiers_and_mixed_punctuation() {
    let terms = [
        term("AI", 0.3),
        term("Core", 0.9),
        term("Agent", 0.5),
        term("Long_run", 0.3),
        term("Studio.Core", 0.4),
        term("Agent-Runner", 0.7),
        term("Mail", 0.5),
    ];
    let ranked = rank(
        English,
        ["(Mail),[STUDIO.Core]—long_RUN! «Agent-Runner»; Fonso:Claude."],
        &terms,
    );
    assert_eq!(
        texts(&ranked),
        [
            "Long_run",
            "Studio.Core",
            "Agent-Runner",
            "Mail",
            "Fonso",
            "Claude",
            "AI",
            "Core",
            "Agent"
        ]
    );
    assert!(
        rank(
            English,
            ["SuperFonso Claude_2 my.CortexKit Fonso‑Runner"],
            &[]
        )
        .is_empty()
    );
}

#[test]
fn phrases_need_adjacent_words_in_one_fragment() {
    let terms = [
        term("Azure Lake", 0.1),
        term("Red Room", 0.2),
        term("Green Room", 0.3),
        term("Silver Disk", 0.4),
        term("Studio   North", 0.9),
    ];
    let visible = [
        "Red",
        "Room, Azure Big Lake, Green `ignore me` Room;",
        "“Studio\nNorth”? Silver，Disk。",
    ];
    assert_eq!(
        texts(&rank(English, visible, &terms)),
        [
            "Silver Disk",
            "Studio   North",
            "Azure Lake",
            "Red Room",
            "Green Room"
        ]
    );
}

#[test]
fn suppresses_both_supplied_matches_and_public_names_inside_literals() {
    let terms = [
        term("Hidden", 0.3),
        term("Studio", 0.4),
        term("Claude", 0.8),
    ];
    for visible in [
        "(https://example.invalid:8000/Hidden?Claude=Fonso)",
        "www.Fonso.invalid mailto:Hidden@example.invalid",
        "<Hidden+Fonso@example.invalid> (Claude@localhost)",
        r"/var/Hidden/Fonso.txt ./Claude.txt C:\Hidden\Fonso.txt",
        "Hidden.Claude Fonso.txt .Fonso",
        "「Fonso report.pdf」 “Hidden report.pdf” '/home/ada/Claude with spaces'",
        "key=Hidden Claude=2 key=\"Hidden Fonso\"",
        "type=\"Claude Hidden\"; (\"Fonso report.pdf\")",
        "`Claude` ``Hidden ` Fonso`` ```\nHidden Fonso\n```",
    ] {
        let visible = format!("{visible} ［Studio］");
        assert_eq!(
            rank(English, [visible.as_str()], &terms),
            [terms[1].clone(), terms[0].clone(), terms[2].clone()],
            "{visible}"
        );
    }
    assert_eq!(
        rank(English, ["`unfinished Fonso Hidden", "Studio"], &terms),
        [terms[1].clone(), terms[0].clone(), terms[2].clone()]
    );
}

#[test]
fn private_visible_words_never_become_terms_or_debug_output() {
    let visible = ["ProjectZephyr ZEBRA77 DraftAnswer `Password` FONSO Violet Blue"];
    let context = Context::new(English, visible);
    assert_eq!(format!("{context:?}"), "Context { .. }");
    assert_eq!(format!("{context:#?}"), "Context { .. }");
    let supplied = term("violet BLUE", 0.75);
    let ranked = context.rank(std::slice::from_ref(&supplied));
    assert_eq!(ranked, [supplied, term("Fonso", 1.0)]);
    assert_eq!(
        serde_json::to_value(ranked).unwrap(),
        json!([{"text": "violet BLUE", "weight": 0.75}, {"text": "Fonso", "weight": 1.0}])
    );
}

#[test]
fn term_wire_form_has_only_text_and_json_weight() {
    let value = json!({"text": "fOnSO", "weight": 1});
    let decoded: Term = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(decoded.text, "fOnSO");
    assert_eq!(decoded.weight, Number::from(1));
    assert_eq!(serde_json::to_value(&decoded).unwrap(), value);
    assert!(!format!("{decoded:?}").contains(&decoded.text));
}

#[test]
fn language_does_not_change_unicode_lowercase_or_strip_accents() {
    let terms = [
        term("Studio", 0.1),
        term("Cafe", 0.2),
        term("Café", 0.3),
        term("İzmir", 0.4),
        term("测试", 0.5),
        term("ÄNDERUNG", 0.6),
        term("Mañana", 0.7),
    ];
    let examples = [
        (English, "Ask CORTEXKIT on STUDIO?", ["Studio", "CortexKit"]),
        (
            Turkish,
            "“CORTEXKIT” için i\u{307}ZMIR?",
            ["İzmir", "CortexKit"],
        ),
        (Spanish, "¿Para MAÑANA, ALFONSO?", ["Mañana", "Alfonso"]),
        (German, "Die änderung mit CLAUDE?", ["ÄNDERUNG", "Claude"]),
        (French, "Au CAFÉ, FONSOS ?", ["Café", "Fonsos"]),
        (
            SimplifiedChinese,
            "准备：测试、【FONSO】。",
            ["测试", "Fonso"],
        ),
    ];
    assert_eq!(examples.len(), Language::ALL.len());
    for (language, text, first) in examples {
        let ranked = rank(language, [text], &terms);
        assert_eq!(&texts(&ranked)[..2], &first, "{language:?}");
        assert!(rank(language, ["CORTEXKİT CORTEXKıT FoNso\u{301}"], &[]).is_empty());
    }
    assert!(
        rank(Turkish, ["CORTEXKiT"], &[])
            .iter()
            .any(|term| term.text == "CortexKit")
    );
}

#[test]
fn rejects_invalid_terms_before_deduplication_and_preserves_endpoints() {
    let at_limit = "界".repeat(256);
    let over_limit = "界".repeat(257);
    let terms = [
        term("\n \u{3000}\t", 0.5),
        term(&over_limit, 0.5),
        term("Fonso", 1.01),
        term("FONSO", 0.0),
        term("Negative", -0.01),
        term(&at_limit, 1.0),
        term("José", 0.5),
        term(" JOSÉ ", 0.7),
    ];
    assert_eq!(
        rank(English, ["Fonso Negative"], &terms),
        [terms[3].clone(), terms[5].clone(), terms[6].clone()]
    );
    let longest_phrase = vec!["a"; 128].join(" ");
    let visible = format!("{longest_phrase} b");
    let terms = [
        term("a c", 0.5),
        term(&longest_phrase, 0.8),
        term("a b", 0.6),
    ];
    assert_eq!(
        rank(English, [visible.as_str()], &terms),
        [terms[1].clone(), terms[2].clone(), terms[0].clone()]
    );
}

#[test]
fn empty_context_keeps_all_valid_unique_terms_without_an_engine_limit() {
    let terms: Vec<_> = (0..120)
        .map(|id| term(&format!("Item {id}"), 0.5))
        .collect();
    assert_eq!(Context::new(English, []).rank(&terms), terms);
    assert!(rank(English, ["", "   "], &[]).is_empty());
}

#[test]
fn byte_budget_is_shared_across_fragments_and_never_promotes_a_cut_prefix() {
    const LIMIT: usize = 32 * 1024;
    let prefix = format!("{} ", " ".repeat(LIMIT - 6));
    assert!(rank(English, [prefix.as_str(), "Fonsos", "Claude"], &[]).is_empty());
    assert_eq!(
        texts(&rank(English, [prefix.as_str(), "Fonso", "Claude"], &[])),
        ["Fonso"]
    );
    assert!(rank(English, [prefix.as_str(), "Fonso-Runner"], &[]).is_empty());
    assert!(rank(English, [prefix.as_str(), "Fonso=secret"], &[]).is_empty());
    assert!(rank(English, [prefix.as_str(), "Fonso.txt"], &[]).is_empty());

    // The limit lands in the middle of a three-byte character. The earlier
    // name ended at a separator; the unfinished name is not a match.
    let prefix = format!("Fonso {} ", " ".repeat(LIMIT - 15));
    let visible = format!("{prefix} Claude界");
    assert_eq!(texts(&rank(English, [visible.as_str()], &[])), ["Fonso"]);
    let visible = format!("{}Ｆonso Claude", "界".repeat(LIMIT / 3));
    assert!(rank(English, [visible.as_str()], &[]).is_empty());
}

#[test]
fn hitting_the_budget_does_not_pull_another_fragment() {
    let filled = " ".repeat(32 * 1024);
    let fragments = std::iter::once(filled.as_str()).chain(std::iter::from_fn(|| {
        panic!("a fragment after the cap must not be read")
    }));
    assert!(rank(English, fragments, &[]).is_empty());
}
