//! How large the table is and how long a sentence takes: `cargo run --release -p cause-words --example cost`.

use std::{hint::black_box, time::Instant};

use cause_words::{Asked, Causes, Reader, Where, table, tell};
use sentences::Language;

fn main() {
    let size = table().size();
    println!(
        "{} sentences in {} languages: {} bytes of text, {} bytes beside it, {} for each sentence",
        size.sentences,
        Language::ALL.len(),
        size.text,
        size.beside,
        size.beside / size.sentences.max(1),
    );

    let asked = Asked {
        module: "insula",
        changes: false,
        same_again: false,
        on: Where::Here,
    };
    for (what, entry) in [
        (
            "a sentence with a provider and a time",
            r#"[{"code": "reset_used_recently", "group": "wait", "values": {"provider": {"id": "zai"}, "until": 5}}]"#,
        ),
        (
            "the last provider of the list",
            r#"[{"code": "sign_in_ended", "group": "sign_in", "values": {"provider": {"id": "zhipuai-coding-plan"}}}]"#,
        ),
        (
            "a code that isn't known",
            r#"[{"code": "new", "group": "wait"}]"#,
        ),
    ] {
        let entries: serde_json::Value = serde_json::from_str(entry).expect("an entry as JSON");
        let causes =
            Causes::from_object(&serde_json::json!({"causes": entries})).expect("an entry");
        let reader = Reader {
            language: Language::German,
            names: &(),
        };
        const TIMES: u32 = 100_000;
        let start = Instant::now();
        for _ in 0..TIMES {
            black_box(tell(black_box(&causes), &asked, &reader));
        }
        println!("{what}: {:?}", start.elapsed() / TIMES);
    }
}
