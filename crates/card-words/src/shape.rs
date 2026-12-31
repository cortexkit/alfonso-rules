//! One map from the members of a served card, notice or permission to the text paths in its `words`.

use std::collections::BTreeSet;

use serde_json::{Map, Value};

use crate::{At, Text, Unreadable, Why, Words, below, failure, text, text::Source};

#[derive(Clone, Copy)]
enum Shape {
    Text,
    Fields(&'static [Field]),
    Array(&'static Shape),
    Keyed(&'static str, &'static [Field]),
    Notes,
    /// A text that can lack words. What the app does with it then is said where the shape is read.
    TextOrNone,
    /// A text that belongs only to a card about a command outside the sandbox.
    SandboxText,
    Ignored,
}

struct Field {
    word: &'static str,
    card: &'static str,
    // The one member of a wrapper object that counts here, as in cardPicks.sections.
    inside: Option<&'static str>,
    shape: Shape,
}

const fn field(word: &'static str, card: &'static str, shape: Shape) -> Field {
    Field {
        word,
        card,
        inside: None,
        shape,
    }
}
const fn leaf(name: &'static str) -> Field {
    field(name, name, Shape::Text)
}
const LABEL: &[Field] = &[leaf("label")];
const STRINGS: Shape = Shape::Array(&Shape::Text);
const FACT: Shape = Shape::Fields(&[leaf("label"), leaf("value")]);

// Only these texts belong to v1. The card's bodies, choice effects and metadata are not texts here. Neither are the members that an app
// draws as they are, such as the command, its folder, the paths and the reason of an approval for a tool or for a command outside the
// sandbox: they're the asker's own, in no known language.
const CARD: &[Field] = &[
    leaf("title"),
    leaf("prompt"),
    field("command_note", "commandNote", Shape::SandboxText),
    field("no_answer", "noAnswer", Shape::Text),
    field("facts", "facts", Shape::Array(&FACT)),
    field(
        "options",
        "options",
        Shape::Keyed("id", &[leaf("label"), leaf("detail"), leaf("local_label")]),
    ),
    field("inputs", "inputs", Shape::Keyed("id", LABEL)),
    field("target", "target", Shape::Fields(LABEL)),
    Field {
        word: "picks",
        card: "cardPicks",
        inside: Some("sections"),
        shape: Shape::Keyed(
            "key",
            &[
                leaf("label"),
                field("item_noun", "itemNoun", Shape::Ignored),
                field(
                    "rows",
                    "options",
                    Shape::Keyed("id", &[leaf("label"), leaf("name"), leaf("detail")]),
                ),
            ],
        ),
    },
    field("preview", "preview", Shape::Fields(LABEL)),
    field(
        "transient_preview",
        "transientPreview",
        Shape::Fields(LABEL),
    ),
    field("sign_in", "signIn", Shape::Fields(LABEL)),
    field("warnings", "warnings", STRINGS),
    field(
        "comparison",
        "comparison",
        Shape::Fields(&[
            leaf("against"),
            leaf("note"),
            field(
                "rows",
                "rows",
                Shape::Array(&Shape::Fields(&[
                    leaf("label"),
                    leaf("before"),
                    leaf("after"),
                ])),
            ),
        ]),
    ),
    field(
        "capabilities",
        "capabilities",
        Shape::Fields(&[field("rows", "rows", Shape::Array(&FACT))]),
    ),
    field("explanation", "explanation", Shape::Fields(LABEL)),
    field("changes", "changes", Shape::Fields(LABEL)),
    field(
        "dry_run_text",
        "dryRunText",
        Shape::Fields(&[
            leaf("summary"),
            field("would", "would", STRINGS),
            field("problems", "problems", STRINGS),
        ]),
    ),
    field("preview_notes", "", Shape::Notes),
];

// The row of a list and an opened alert are the same here. Who sent it and when is for the app. How it ended comes later than the rest, and
// can lack words.
const NOTICE: &[Field] = &[
    leaf("title"),
    leaf("body"),
    field("resolution", "resolution", Shape::TextOrNone),
];

// What else stands on the row of a permission is for the app: who has it, since when, on which computers, and what a press does.
const ROW: &[Field] = &[
    leaf("subject_label"),
    leaf("scope_label"),
    leaf("removal_note"),
    leaf("line"),
    // An object there, with a reason for the app beside its text.
    Field {
        word: "problem",
        card: "problem",
        inside: Some("text"),
        shape: Shape::Text,
    },
];

const MAYBE_LABEL: &[Field] = &[field("label", "label", Shape::TextOrNone)];
const FACTS: Shape = Shape::Array(&FACT);

// An answer in the history. Its summary and its rows say what the title, the question and the target say, so those can lack words. The label
// of the button isn't a text here, because the finished answer says more. Who answered, when and on which device is for the app.
const ENTRY: &[Field] = &[
    leaf("summary"),
    field("title", "title", Shape::TextOrNone),
    field("prompt", "prompt", Shape::TextOrNone),
    field("target", "target", Shape::Fields(MAYBE_LABEL)),
    field("subject", "subject", Shape::Fields(MAYBE_LABEL)),
    field("details", "details", FACTS),
    field("refused", "refused", FACTS),
    field("facts", "facts", FACTS),
    field("picked", "picked", STRINGS),
    field("choice", "choice", Shape::Fields(&[leaf("answer")])),
];

const SANDBOX_ESCAPE: &str = "sandbox_escape";

const MAX_WORDS_BYTES: usize = 262_144;
const MAX_FILED_BYTES: usize = 1_048_576;
const MAX_NODES: usize = 12_288;
const MAX_MEMBERS: usize = 1_024;
const MAX_DEPTH: usize = 16;

pub(crate) fn card(card: &Value, from: Source<'_>, keep_filed: bool) -> Result<Words, Unreadable> {
    let is_known = matches!(
        card.get("kind").and_then(Value::as_str),
        Some(
            "consent"
                | "flow_install"
                | "flow_decision"
                | "package"
                | "tool_permission"
                | "macos_permission"
                | SANDBOX_ESCAPE
        )
    );
    read(
        card,
        CARD,
        "title",
        is_known,
        New::Refused,
        from,
        keep_filed,
    )
}

pub(crate) fn notice(
    notice: &Value,
    from: Source<'_>,
    keep_filed: bool,
) -> Result<Words, Unreadable> {
    read(
        notice,
        NOTICE,
        "title",
        true,
        New::LeftOut,
        from,
        keep_filed,
    )
}

pub(crate) fn row(row: &Value, from: Source<'_>, keep_filed: bool) -> Result<Words, Unreadable> {
    read(
        row,
        ROW,
        "subject_label",
        true,
        New::LeftOut,
        from,
        keep_filed,
    )
}

pub(crate) fn entry(
    entry: &Value,
    from: Source<'_>,
    keep_filed: bool,
) -> Result<Words, Unreadable> {
    let mut words = read(
        entry,
        ENTRY,
        "summary",
        true,
        New::LeftOut,
        from,
        keep_filed,
    )?;
    name_the_actions(&mut words, entry, from);
    // Without it nobody could say in the person's language how the entry ended.
    match words.answer() {
        Some(_) => Ok(words),
        None => Err(failure("choice/answer", Why::MissingText)),
    }
}

/// The value of a fact such as "Can send" is only the English names of actions, and Approvals says that it stays as written. Where all of them are
/// known here, they get the person's language.
fn name_the_actions(words: &mut Words, entry: &Value, from: Source<'_>) {
    let labels = entry.pointer("/words/facts").and_then(Value::as_array);
    let facts = entry.get("facts").and_then(Value::as_array);
    for (at, (label, fact)) in (labels.into_iter().flatten())
        .zip(facts.into_iter().flatten())
        .enumerate()
    {
        let path = format!("facts/{at}/value");
        if let Some(value) = words.texts.iter_mut().find(|one| one.path == path)
            && value.text == Text::AsWritten
            && let (Some(label), Some(names)) = (
                label.get("label"),
                fact.get("value").and_then(Value::as_str),
            )
            && let Some(said) = text::actions_below(label, names, from)
        {
            value.text = said;
        }
    }
}

/// What becomes of words for a member that this version doesn't know.
#[derive(Clone, Copy, PartialEq, Eq)]
enum New {
    /// A card: somebody decides by all of it, so a text that nobody shows them must not pass in silence.
    Refused,
    /// A notice, a permission in a list and an answered card. An app of this version shows that member in no language, and the rest is as
    /// right as before. Without this, one more text from a newer service would turn all of them back into English.
    LeftOut,
}

fn read(
    filed: &Value,
    fields: &[Field],
    always_there: &str,
    is_known: bool,
    new: New,
    from: Source<'_>,
    keep_filed: bool,
) -> Result<Words, Unreadable> {
    // Bound even the unknown parts before looking up or copying a single text.
    if !bounded(filed, MAX_FILED_BYTES) {
        return Err(failure("", Why::TooLarge));
    }
    let words = filed
        .get("words")
        .ok_or_else(|| failure("", Why::MissingWords))?;
    if !bounded(words, MAX_WORDS_BYTES) {
        return Err(failure("", Why::TooLarge));
    }
    if !is_known {
        return Err(failure("", Why::UnsupportedKind));
    }
    if filed.get(always_there).and_then(Value::as_str).is_none() {
        return Err(failure(always_there, Why::Shape));
    }
    let mut walk = Walk {
        from,
        texts: Vec::new(),
        keep_filed,
        new,
    };
    walk.fields(filed, Some(words), fields, "")?;
    Ok(Words {
        language: from.reader.language,
        texts: walk.texts,
    })
}

fn bounded(value: &Value, mut bytes: usize) -> bool {
    let mut nodes = MAX_NODES;
    fits(value, 0, &mut bytes, &mut nodes)
}

// Compute a bound on compact JSON without first serializing it. Numbers are charged a fixed
// allowance; we don't need the allocation or a parse of any number for this check.
fn fits(value: &Value, depth: usize, bytes: &mut usize, nodes: &mut usize) -> bool {
    if depth > MAX_DEPTH || !take(nodes, 1) {
        return false;
    }
    match value {
        Value::Array(values) => {
            values.len() <= MAX_MEMBERS
                && take(bytes, 2 + values.len().saturating_sub(1))
                && values
                    .iter()
                    .all(|value| fits(value, depth + 1, bytes, nodes))
        }
        Value::Object(values) => {
            values.len() <= MAX_MEMBERS
                && take(bytes, 2 + values.len() + values.len().saturating_sub(1))
                && values.iter().all(|(key, value)| {
                    string_fits(key, bytes) && fits(value, depth + 1, bytes, nodes)
                })
        }
        Value::String(value) => string_fits(value, bytes),
        Value::Bool(true) | Value::Null => take(bytes, 4),
        Value::Bool(false) => take(bytes, 5),
        Value::Number(_) => take(bytes, 32),
    }
}

fn take(left: &mut usize, amount: usize) -> bool {
    let Some(rest) = left.checked_sub(amount) else {
        return false;
    };
    *left = rest;
    true
}

fn string_fits(value: &str, left: &mut usize) -> bool {
    take(left, 2)
        && take(left, value.len())
        && value.bytes().all(|byte| match byte {
            b'"' | b'\\' | b'\n' | b'\r' | b'\t' | 8 | 12 => take(left, 1),
            0..=31 => take(left, 5),
            _ => true,
        })
}

struct Walk<'a> {
    from: Source<'a>,
    texts: Vec<At>,
    keep_filed: bool,
    new: New,
}

type Object = Map<String, Value>;

fn object<'a>(value: &'a Value, path: &str) -> Result<&'a Object, Unreadable> {
    value.as_object().ok_or_else(|| failure(path, Why::Shape))
}

fn original<'a>(
    card: &'a Object,
    field: &Field,
    path: &str,
) -> Result<Option<&'a Value>, Unreadable> {
    // The top-level served card uses camelCase. A requester read can use the filing names.
    let primary = card.get(field.card);
    let other = if field.word == "picks" {
        "card_picks"
    } else {
        field.word
    };
    let alternate = (other != field.card && field.word != "rows")
        .then(|| card.get(other))
        .flatten();
    if primary.is_some() && alternate.is_some() {
        return Err(failure(path, Why::Shape));
    }
    let value = primary.or(alternate).filter(|value| !value.is_null());
    match (value, field.inside) {
        (Some(value), Some(inside)) => object(value, path)?
            .get(inside)
            .map(Some)
            .ok_or_else(|| failure(path, Why::Shape)),
        _ => Ok(value),
    }
}

impl Walk<'_> {
    fn fields(
        &mut self,
        card: &Value,
        words: Option<&Value>,
        fields: &[Field],
        path: &str,
    ) -> Result<(), Unreadable> {
        let card = object(card, path)?;
        let words = words.map(|words| object(words, path)).transpose()?;
        for field in fields {
            // Apps leave out the section's item noun when they draw localized pick lists.
            if matches!(field.shape, Shape::Ignored) {
                continue;
            }
            let path = below(path, field.word);
            let words = words.and_then(|words| words.get(field.word));
            if matches!(field.shape, Shape::SandboxText)
                && card.get("kind").and_then(Value::as_str) != Some(SANDBOX_ESCAPE)
            {
                if words.is_some() {
                    return Err(failure(&path, Why::ExtraText));
                }
                continue;
            }
            if matches!(field.shape, Shape::Notes) {
                if let Some(words) = words {
                    if !["preview", "transientPreview", "transient_preview"]
                        .iter()
                        .any(|key| card.get(*key).is_some_and(Value::is_object))
                    {
                        return Err(failure(&path, Why::ExtraText));
                    }
                    self.notes(words, &path)?;
                }
                continue;
            }
            if let Some(card) = original(card, field, &path)? {
                self.node(card, words, field.shape, &path)?;
            } else if words.is_some() {
                return Err(failure(&path, Why::ExtraText));
            }
        }
        // Inside of a member that it knows, everything has to fit.
        let is_strict = self.new == New::Refused || !path.is_empty();
        if let Some(extra) = (words.into_iter().filter(|_| is_strict))
            .flat_map(Object::keys)
            .find(|name| !fields.iter().any(|field| field.word == *name))
        {
            return Err(failure(&below(path, extra), Why::ExtraText));
        }
        Ok(())
    }

    fn node(
        &mut self,
        card: &Value,
        words: Option<&Value>,
        shape: Shape,
        path: &str,
    ) -> Result<(), Unreadable> {
        match shape {
            Shape::TextOrNone if words.is_none() => {
                card.as_str().ok_or_else(|| failure(path, Why::Shape))?;
            }
            Shape::Text | Shape::TextOrNone | Shape::SandboxText => {
                let english = card.as_str().ok_or_else(|| failure(path, Why::Shape))?;
                let Some(words) = words else {
                    return if english.is_empty() {
                        Ok(())
                    } else {
                        Err(failure(path, Why::MissingText))
                    };
                };
                let rendered = text::read(words, self.from, path)?;
                if english.is_empty() && rendered != Text::AsWritten {
                    return Err(failure(path, Why::ExtraText));
                }
                self.save(path, rendered, Some(english));
            }
            Shape::Fields(fields) => self.fields(card, words, fields, path)?,
            Shape::Array(item) => {
                let entries = card.as_array().ok_or_else(|| failure(path, Why::Shape))?;
                let words = words
                    .map(|words| words.as_array().ok_or_else(|| failure(path, Why::Shape)))
                    .transpose()?;
                for (at, entry) in entries.iter().enumerate() {
                    let words = words.and_then(|words| words.get(at));
                    self.node(entry, words, *item, &below(path, &at.to_string()))?;
                }
                if let Some(words) = words
                    && words.len() != entries.len()
                {
                    let reason = if words.len() > entries.len() {
                        Why::ExtraText
                    } else {
                        Why::MissingText
                    };
                    return Err(failure(
                        &below(path, &words.len().min(entries.len()).to_string()),
                        reason,
                    ));
                }
            }
            Shape::Keyed(id, fields) => self.keyed(card, words, id, fields, path)?,
            Shape::Notes | Shape::Ignored => return Err(failure(path, Why::Shape)),
        }
        Ok(())
    }

    fn keyed(
        &mut self,
        card: &Value,
        words: Option<&Value>,
        id: &str,
        fields: &[Field],
        path: &str,
    ) -> Result<(), Unreadable> {
        let entries = card.as_array().ok_or_else(|| failure(path, Why::Shape))?;
        let words = words.map(|words| object(words, path)).transpose()?;
        let mut ids = BTreeSet::new();
        for (at, entry) in entries.iter().enumerate() {
            let id = entry
                .get(id)
                .and_then(Value::as_str)
                .filter(|id| {
                    !id.is_empty() && id.len() <= 400 && id.chars().all(sentences::is_visible)
                })
                .ok_or_else(|| failure(&below(path, &at.to_string()), Why::Shape))?;
            if !ids.insert(id) {
                return Err(failure(&below(path, id), Why::DuplicateId));
            }
            self.fields(
                entry,
                words.and_then(|words| words.get(id)),
                fields,
                &below(path, id),
            )?;
        }
        if let Some(extra) = words
            .into_iter()
            .flat_map(Object::keys)
            .find(|key| !ids.contains(key.as_str()))
        {
            return Err(failure(&below(path, extra), Why::ExtraText));
        }
        Ok(())
    }

    fn notes(&mut self, words: &Value, path: &str) -> Result<(), Unreadable> {
        let words = words
            .as_array()
            .filter(|words| (1..=8).contains(&words.len()))
            .ok_or_else(|| failure(path, Why::BadText))?;
        for (at, word) in words.iter().enumerate() {
            let path = below(path, &at.to_string());
            let rendered = text::note(word, self.from, &path)?;
            self.save(&path, rendered, None);
        }
        Ok(())
    }

    fn save(&mut self, path: &str, text: Text, filed: Option<&str>) {
        let filed = if self.keep_filed {
            filed.map(str::to_owned)
        } else {
            None
        };
        self.texts.push(At {
            path: path.to_owned(),
            text,
            filed,
        });
    }
}
