use model_change::{
    About, AskId, Choosing, CostsAnswer, Does, Facts, Language, Model, ModelChange, Pays,
    Selection, Shown, Turn,
};
use sentences::{Of, Piece};
use serde_json::{Value, json};

macro_rules! example {
    ($name:literal) => {
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/fixtures/model-change/",
            $name,
            ".json"
        ))
    };
}
pub(crate) use example;

pub const HERE: model_change::Around<'static> = model_change::Around {
    on: model_change::Where::Here,
    names: &(),
};

pub fn facts() -> Facts {
    let lang = Language::English;
    Facts {
        language: lang,
        about: About::Fonso("Fern".into()),
        picked: Model {
            selection: Selection {
                provider: "openai".into(),
                model: "gpt-5-6".into(),
                variant: Some("xhigh".into()),
                service_tier: Some("fast".into()),
            },
            name: "GPT-5.6".into(),
            full: name("GPT-5.6 · xhigh", lang),
        },
        current: Model {
            selection: Selection {
                provider: "anthropic".into(),
                model: "claude-opus-5-6".into(),
                variant: Some("medium".into()),
                service_tier: Some("standard".into()),
            },
            name: "Claude Opus 5.6".into(),
            full: name("Claude Opus 5.6 · medium", lang),
        },
        pays: Pays::Unknown,
        turn: running("run_example"),
    }
}

pub fn same_model_facts(mut facts: Facts) -> Facts {
    facts.current = facts.picked.clone();
    facts.current.selection.variant = Some("high".into());
    facts.current.full = name("GPT-5.6 · high", facts.language);
    facts
}

pub fn name(text: &str, language: Language) -> Shown {
    Shown {
        language,
        pieces: vec![Piece::Name {
            text: text.into(),
            of: Of::Model,
            id: None,
        }],
    }
}

pub fn running(id: &str) -> Turn {
    Turn::Running {
        run_id: Some(id.into()),
    }
}

pub fn pending(facts: Facts) -> (Choosing, AskId) {
    let (choice, does) = Choosing::pick(facts);
    (choice, read(does))
}

pub fn read(does: Does) -> AskId {
    match does {
        Does::Read(id) => id,
        _ => panic!("expected a reading, got {does:?}"),
    }
}

pub fn response(facts: &Facts, ask: bool, basis: Option<&str>, step: Value, later: Value) -> Value {
    let run = match &facts.turn {
        Turn::Running { run_id } | Turn::WaitingForLimit { run_id, .. } => run_id.as_deref(),
        Turn::None => None,
    };
    json!({"run_id": run, "basis": basis, "current": facts.current.selection,
        "model": facts.picked.selection, "ask": ask, "next_step": step, "next_run": later})
}

pub fn answer(choice: &mut Choosing, id: AskId, value: &Value) -> Option<Does> {
    choice.costs(id, CostsAnswer::Answer(&serde_json::to_vec(value).unwrap()))
}

pub fn failed() -> ModelChange {
    ModelChange::read(example!("runner-change")).unwrap()
}
