//! Compiles the service summary index so drawing a line of folded tool calls never parses JSON.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    fs,
    path::Path,
};

use serde_json::Value;

pub fn emit(path: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let rows: Vec<Value> = serde_json::from_slice(&fs::read(path)?)?;
    let mut keys = BTreeMap::new();
    let mut phrases = BTreeSet::new();
    let mut lookup = String::new();
    for row in rows {
        let word = |key| {
            row.get(key)
                .and_then(Value::as_str)
                .ok_or_else(|| format!("missing {key} in {row}"))
        };
        let (verb, now, one, many, key) = (
            word("verb")?,
            word("now")?,
            word("one")?,
            word("many")?,
            word("is")?,
        );
        if key.is_empty() || !key.bytes().all(|c| c.is_ascii_lowercase() || c == b'_') {
            return Err(format!("invalid served key {key:?}").into());
        }
        if !phrases.insert((
            verb.to_owned(),
            now.to_owned(),
            one.to_owned(),
            many.to_owned(),
        )) {
            return Err(format!("duplicate served summary {row}").into());
        }
        let historical = row.get("historical").and_then(Value::as_bool) == Some(true);
        let variant = rust_name(key);
        let both = keys.entry(key.to_owned()).or_insert((false, false));
        if historical {
            both.0 = true;
        } else if both.1 {
            return Err(format!("more than one current summary for {key}").into());
        } else {
            both.1 = true;
        }
        writeln!(
            lookup,
            "            ({verb:?}, {now:?}, {one:?}, {many:?}) => Self {{ kind: SummaryKind::{variant}, historical: {historical} }},"
        )?;
    }
    let mut variants = String::new();
    let mut folded = String::new();
    let mut running = String::new();
    for (key, (historical, current)) in keys {
        if !current {
            return Err(format!("no current summary for {key}").into());
        }
        let variant = rust_name(&key);
        writeln!(
            variants,
            "    /// The `{key}` phrase in the service summary table.\n    {variant},"
        )?;
        let spelling = if historical {
            ", self.spelling(language)"
        } else {
            ""
        };
        writeln!(
            folded,
            "            SummaryKind::{variant} => served::{key}_did(language, count{spelling}),"
        )?;
        let args = if key == "check_automation" {
            "self.spelling(language), thing"
        } else {
            "thing"
        };
        writeln!(
            running,
            "            SummaryKind::{variant} => served::{key}_now(language, {args}),"
        )?;
    }
    Ok(format!(
        r#"
use crate::{{Filling, Language, Sentence, Spelling, served}};

/// A kind of work described by a service summary that the chat knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SummaryKind {{
{variants}}}

/// The known kind and, for earlier English records, its original spelling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KnownSummary {{
    /// What counts together in a stretch, even if its English spelling changed.
    pub kind: SummaryKind,
    historical: bool,
}}

impl KnownSummary {{
    /// Looks up a service's four unmodified words. A missing noun is an empty string.
    pub fn find(verb: &str, now: &str, one: &str, many: &str) -> Option<Self> {{
        Some(match (verb, now, one, many) {{
{lookup}            _ => return None,
        }})
    }}

    fn spelling(self, language: Language) -> Spelling {{
        if self.historical && (language == Language::English || !crate::has(language)) {{ Spelling::Historical }} else {{ Spelling::Current }}
    }}

    /// The whole counted phrase for a stretch.
    pub fn folded(self, count: u64, language: Language) -> Sentence {{
        match self.kind {{
{folded}        }}
    }}

    /// The whole phrase for a running call, with the subject if the service knows it.
    pub fn running(self, thing: Option<Filling>, language: Language) -> Sentence {{
        match self.kind {{
{running}        }}
    }}
}}
"#
    ))
}

fn rust_name(key: &str) -> String {
    key.split('_')
        .flat_map(|piece| {
            let mut chars = piece.chars();
            chars
                .next()
                .into_iter()
                .flat_map(char::to_uppercase)
                .chain(chars)
        })
        .collect()
}
