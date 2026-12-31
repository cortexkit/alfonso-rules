//! Renders a bounded text tree as paragraphs and lines of finished pieces.

use cortexkit_causes::Text as Filed;
use sentences::{JoinMark, Language, Piece, Sentence, is_visible, outside};
use serde_json::Value;

use crate::{Paragraph, Reader, Text, Unreadable, Where, Why, actions_by_label, below, failure};

/// Who filed a text, on which computer if that is known, and who reads it.
#[derive(Clone, Copy)]
pub(crate) struct Source<'a> {
    pub(crate) filed_by: &'a str,
    pub(crate) on: Option<&'a Where>,
    pub(crate) reader: &'a Reader<'a>,
}

pub(crate) fn read(word: &Value, from: Source<'_>, path: &str) -> Result<Text, Unreadable> {
    if word.as_str() == Some("as_written") {
        return Ok(Text::AsWritten);
    }
    paragraphs(word, from, path, 0).map(|p| Text::Ours(p.0))
}

pub(crate) fn note(word: &Value, from: Source<'_>, path: &str) -> Result<Text, Unreadable> {
    phrase(word, from, path).map(|one| Text::Ours(one.0))
}

struct Paragraphs(Vec<Paragraph>);

impl Paragraphs {
    fn line(line: Sentence) -> Self {
        Self(vec![Paragraph { lines: vec![line] }])
    }

    fn append(&mut self, next: Self, join: &str, language: Language) {
        if join == "paragraphs" {
            self.0.extend(next.0);
            return;
        }
        let mut paragraphs = next.0.into_iter();
        let Some(first) = paragraphs.next() else {
            return;
        };
        let Some(last) = self.0.last_mut() else {
            return;
        };
        let mut lines = first.lines.into_iter();
        if join != "lines"
            && let (Some(last), Some(first)) = (last.lines.last_mut(), lines.next())
        {
            let mark = match join {
                "dots" => JoinMark::Dots,
                "commas" => JoinMark::Commas,
                "semicolons" => JoinMark::Semicolons,
                _ => JoinMark::Sentences,
            };
            let separator = language.join_mark(mark);
            if !separator.is_empty() {
                last.pieces.push(Piece::Words(separator.to_owned()));
            }
            last.pieces.extend(first.pieces);
        }
        last.lines.extend(lines);
        self.0.extend(paragraphs);
    }
}

fn paragraphs(
    word: &Value,
    from: Source<'_>,
    path: &str,
    depth: usize,
) -> Result<Paragraphs, Unreadable> {
    let bad = || failure(path, Why::BadText);
    let fields = word.as_object().ok_or_else(bad)?;
    if fields.contains_key("code") {
        return phrase(word, from, path);
    }
    if let Some(join) = fields.get("join") {
        let join = join.as_str().ok_or_else(bad)?;
        if depth >= 2
            || fields.len() != 2
            || !matches!(
                join,
                "sentences" | "paragraphs" | "dots" | "commas" | "semicolons" | "lines"
            )
        {
            return Err(bad());
        }
        let parts = fields
            .get("of")
            .and_then(Value::as_array)
            .filter(|parts| (1..=32).contains(&parts.len()))
            .ok_or_else(bad)?;
        let (first, rest) = parts.split_first().ok_or_else(bad)?;
        let path = below(path, "of");
        let mut out = paragraphs(first, from, &below(&path, "0"), depth + 1)?;
        for (index, part) in rest.iter().enumerate() {
            let next = paragraphs(
                part,
                from,
                &below(&path, &(index + 1).to_string()),
                depth + 1,
            )?;
            out.append(next, join, from.reader.language);
        }
        return Ok(out);
    }
    if depth == 0 || fields.len() != 1 {
        return Err(bad());
    }
    let piece = fields
        .get("written")
        .and_then(Value::as_str)
        .filter(|part| {
            (1..=sentences::LONGEST).contains(&part.chars().count()) && part.chars().all(is_visible)
        })
        .ok_or_else(bad)?;
    // Keep every original space, but isolate bidirectional text just as we do for names.
    let safe = outside(piece).ok_or_else(bad)?;
    let text = if safe.starts_with('\u{2068}') {
        format!("\u{2068}{piece}\u{2069}")
    } else {
        piece.to_owned()
    };
    Ok(Paragraphs::line(Sentence {
        language: from.reader.language,
        pieces: vec![Piece::Quote { text, from: None }],
    }))
}

fn phrase(word: &Value, from: Source<'_>, path: &str) -> Result<Paragraphs, Unreadable> {
    let bad = || failure(path, Why::BadText);
    let fields = word.as_object().ok_or_else(bad)?;
    if !fields
        .keys()
        .all(|key| matches!(key.as_str(), "code" | "values" | "module"))
    {
        return Err(bad());
    }
    let Filed::Phrase(phrase) = Filed::from_json(word).map_err(|_| bad())? else {
        return Err(bad());
    };
    cause_words::phrase(&phrase, from.filed_by, from.on, from.reader)
        .map(|line| Paragraphs::line(with_its_actions(line, word, from)))
        .map_err(|why| failure(path, Why::Phrase(why)))
}

/// The service whose phrases tell what a signed permission allows.
const APPROVALS: &str = "cingulate";

/// Whether this is one of these phrases of Approvals.
fn is_of_approvals(word: &Value, from: Source<'_>, codes: [&str; 3]) -> bool {
    let part = |name| word.get(name).and_then(Value::as_str);
    part("module").unwrap_or(from.filed_by) == APPROVALS
        && part("code").is_some_and(|code| codes.contains(&code))
}

/// "Can send: Use this secret" has the English names of the actions as a value, because Approvals has no other words for them. Where all of them
/// are known here, they stand in the person's language, too.
fn with_its_actions(mut line: Sentence, word: &Value, from: Source<'_>) -> Sentence {
    if !is_of_approvals(word, from, ["can_read", "can_change", "can_send"]) {
        return line;
    }
    let names = word.pointer("/values/what").and_then(Value::as_str);
    let Some((names, said)) =
        names.and_then(|names| Some((names, actions_by_label(from.reader.language, names)?)))
    else {
        return line;
    };
    line.pieces = (line.pieces.into_iter())
        .flat_map(|piece| match piece {
            Piece::Name { text, .. } if text == names => said.pieces.clone(),
            piece => vec![piece],
        })
        .collect();
    line
}

/// The same for a fact whose label is "Can send" and whose value is the names alone.
pub(crate) fn actions_below(label: &Value, names: &str, from: Source<'_>) -> Option<Text> {
    let codes = ["can_read_label", "can_change_label", "can_send_label"];
    if !is_of_approvals(label, from, codes) {
        return None;
    }
    let said = actions_by_label(from.reader.language, names)?;
    Some(Text::Ours(Paragraphs::line(said).0))
}
