//! What the crate promises, one file for each part.

mod account_move;
mod added_computer;
mod chat_bots;
mod details;
mod goes_on;
mod history;
mod hostile;
mod pages;
mod questions;
mod recovery_key;
mod recovery_transfer;
mod refused;
mod replaced_computer;
mod routing;
mod samples;
mod service_questions;
mod system;
mod told;
mod whole;

use cause_words::{Asked, Causes, Names, Reader, Told, Where, tell};
use sentences::{Language, Of};
use serde_json::{Value, json};

/// What an app calls its own things.
struct Own;

impl Names for Own {
    fn name(&self, of: Of, id: &str) -> Option<String> {
        let name = match (of, id) {
            (Of::Fonso, "f1") => "Lark",
            (Of::Computer, "c1") => "studio",
            (Of::Project, "p1") => "garden",
            _ => return None,
        };
        Some(name.to_owned())
    }
}

/// The words for one entry that `insula` sends, asked with a question.
fn told(language: Language, entry: &Value) -> Told {
    let asked = Asked {
        module: "insula",
        changes: false,
        same_again: false,
        on: Where::Here,
    };
    told_when(language, entry, &asked)
}

fn told_when(language: Language, entry: &Value, asked: &Asked<'_>) -> Told {
    let causes =
        Causes::from_object(&json!({"causes": [entry]})).expect("an entry that can be read");
    let reader = Reader {
        language,
        names: &Own,
    };
    let mut all = tell(&causes, asked, &reader);
    assert_eq!(all.len(), 1, "{entry} is an entry");
    all.remove(0)
}

#[test]
fn tell_never_tells_a_phrase_as_a_cause() {
    let asked = Asked {
        module: "example",
        changes: false,
        same_again: false,
        on: Where::Here,
    };
    assert!(
        !told_when(
            Language::English,
            &json!({"code":"allow_once","group":"other"}),
            &asked
        )
        .is_known
    );
}
