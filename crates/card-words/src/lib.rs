//! The served texts of an approval card, of a notice or of a permission, either all in the requested language or left as filed.
//!
//! [`read`] takes a card, [`read_notice`] a notice, [`read_row`] a row on the page of the permissions and [`read_beside`] a single text such as
//! a question, by the same rules. Where one gives `None`, show the English as it came, with its own screen reader language. This crate neither checks nor answers an approval. A button's effect is still decided by the card.
//!
//! [`folders`] is for a card on which the person can choose for which folder a lasting yes counts. [`action`] says the name of one action of a signed
//! permission.

#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

mod actions;
pub mod filed;
pub mod folders;
pub mod said;
mod shape;
mod text;
mod words {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

pub use actions::{action, actions_by_label};
pub use cause_words::Names as ReaderNames;
use cause_words::PhraseProblem;
pub use cause_words::{Reader, Where, on_computer, system_question, system_reason};
use sentences::{EnglishZone, Language, Piece, Sentence, TimeForm, english};
use serde_json::{Value, json};
use std::fmt;
use text::Source;

/// Everything that a card, a notice or a permission says in its own words, in one language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    /// What language a screen reader should use for our texts.
    pub language: Language,
    texts: Vec<At>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct At {
    path: String,
    text: Text,
    filed: Option<String>,
}

/// What stands in one place on a card, a notice or a permission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Text {
    /// Somebody's own words: show the filed text itself as it stands, set apart.
    AsWritten,
    /// Draw these paragraphs, with no punctuation or space added between pieces.
    Ours(Vec<Paragraph>),
}

/// A paragraph of one or more lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paragraph {
    /// Its lines, in order.
    pub lines: Vec<Sentence>,
}

impl Paragraph {
    /// Whether these are somebody's own words, such as an error that a program gave, and none of ours. An app sets them apart, and a
    /// screen reader can't know their language.
    pub fn is_written(&self) -> bool {
        self.lines
            .iter()
            .flat_map(|line| &line.pieces)
            .all(|piece| matches!(piece, Piece::Quote { .. }))
    }
}

/// Which text of an option to read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OfOption {
    /// Its button label as offered by Approvals.
    Label,
    /// What it says below the label.
    Detail,
    /// The alternative label, if the card still carries one.
    LocalLabel,
}

/// A text of one row in the card's list of things to pick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OfPick {
    /// What labels the pick.
    Label,
    /// The name of the thing itself.
    Name,
    /// The text beside the name or label.
    Detail,
}

/// A text of one row of a before-and-after comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OfComparison {
    /// What was compared.
    Label,
    /// The text on the old side of the comparison.
    Before,
    /// The text on the new side of the comparison.
    After,
}

impl Words {
    /// The title of a card or a notice. An empty filed title can stay as written. An entry of the history can lack its title, so ask
    /// [`Self::get`] there.
    pub fn title(&self) -> &Text {
        self.get("title").unwrap_or(&Text::AsWritten)
    }
    /// What stands below the title of a notice, if it has a body.
    pub fn body(&self) -> Option<&Text> {
        self.get("body")
    }
    /// How what a notice was about has ended, once that's over. `None` also when the service gave no words for it: the app shows it as it came.
    pub fn resolution(&self) -> Option<&Text> {
        self.get("resolution")
    }
    /// What a permission is about, such as the name of a saved key: the heading of its row.
    pub fn subject(&self) -> Option<&Text> {
        self.get("subject_label")
    }
    /// What the permission allows or forbids there: the line below the heading.
    pub fn scope(&self) -> Option<&Text> {
        self.get("scope_label")
    }
    /// What to know before this permission is revoked.
    pub fn removal_note(&self) -> Option<&Text> {
        self.get("removal_note")
    }
    /// Why the permission does nothing at the moment, such as that what has it isn't installed any more.
    pub fn problem(&self) -> Option<&Text> {
        self.get("problem")
    }
    /// What a "Don't allow" forbids, as one sentence, for the question whether to lift it.
    pub fn forbids(&self) -> Option<&Text> {
        self.get("line")
    }
    /// The question, if nonempty on the card.
    pub fn prompt(&self) -> Option<&Text> {
        self.get("prompt")
    }
    /// What Approvals adds below a command outside the sandbox, such as that not all of it could be read.
    pub fn command_note(&self) -> Option<&Text> {
        self.get("command_note")
    }
    /// What happens without an answer, if the card says so.
    pub fn no_answer(&self) -> Option<&Text> {
        self.get("no_answer")
    }
    /// The label and value of a fact, in the order of the card. Use [`Self::get`] for just one cell.
    pub fn fact(&self, at: usize) -> Option<(&Text, &Text)> {
        self.pair("facts", at)
    }
    /// A text of the option with this id, not its position on the card.
    pub fn option(&self, id: &str, of: OfOption) -> Option<&Text> {
        let name = match of {
            OfOption::Label => "label",
            OfOption::Detail => "detail",
            OfOption::LocalLabel => "local_label",
        };
        self.get(&format!("options/{}/{name}", segment(id)))
    }
    /// The label of the input with this id.
    pub fn input(&self, id: &str) -> Option<&Text> {
        self.get(&format!("inputs/{}/label", segment(id)))
    }
    /// The target's label, if nonempty.
    pub fn target(&self) -> Option<&Text> {
        self.get("target/label")
    }
    /// The heading of a section of things to pick, by the section's key.
    pub fn pick_section(&self, key: &str) -> Option<&Text> {
        self.get(&format!("picks/{}/label", segment(key)))
    }
    /// One text of the pick with this id in the named section.
    pub fn pick_row(&self, key: &str, id: &str, of: OfPick) -> Option<&Text> {
        let name = match of {
            OfPick::Label => "label",
            OfPick::Name => "name",
            OfPick::Detail => "detail",
        };
        self.get(&format!(
            "picks/{}/rows/{}/{name}",
            segment(key),
            segment(id)
        ))
    }
    /// The label of the preview, if nonempty on the card.
    pub fn preview(&self) -> Option<&Text> {
        self.get("preview/label")
    }
    /// The label of the temporary preview, if nonempty on the card.
    pub fn transient_preview(&self) -> Option<&Text> {
        self.get("transient_preview/label")
    }
    /// A note to put above the preview, in filing order.
    pub fn preview_note(&self, at: usize) -> Option<&Text> {
        self.get(&format!("preview_notes/{at}"))
    }
    /// The label for the sign-in, if nonempty on the card.
    pub fn sign_in(&self) -> Option<&Text> {
        self.get("sign_in/label")
    }
    /// A warning, in filing order.
    pub fn warning(&self, at: usize) -> Option<&Text> {
        self.get(&format!("warnings/{at}"))
    }
    /// What the card is compared against.
    pub fn compared_against(&self) -> Option<&Text> {
        self.get("comparison/against")
    }
    /// A note about the comparison.
    pub fn comparison_note(&self) -> Option<&Text> {
        self.get("comparison/note")
    }
    /// A text in a comparison row, in filing order.
    pub fn comparison(&self, at: usize, of: OfComparison) -> Option<&Text> {
        let name = match of {
            OfComparison::Label => "label",
            OfComparison::Before => "before",
            OfComparison::After => "after",
        };
        self.get(&format!("comparison/rows/{at}/{name}"))
    }
    /// The label and value of a capability row, in filing order.
    pub fn capability(&self, at: usize) -> Option<(&Text, &Text)> {
        self.pair("capabilities/rows", at)
    }
    /// The label above the author's explanation.
    pub fn explanation(&self) -> Option<&Text> {
        self.get("explanation/label")
    }
    /// The label above the author's description of the changes.
    pub fn changes(&self) -> Option<&Text> {
        self.get("changes/label")
    }
    /// The summary of the trial run, if supplied.
    pub fn dry_run_summary(&self) -> Option<&Text> {
        self.get("dry_run_text/summary")
    }
    /// One thing the trial run would do, in filing order.
    pub fn dry_run_would(&self, at: usize) -> Option<&Text> {
        self.get(&format!("dry_run_text/would/{at}"))
    }
    /// One problem the trial run found, in filing order.
    pub fn dry_run_problem(&self, at: usize) -> Option<&Text> {
        self.get(&format!("dry_run_text/problems/{at}"))
    }
    /// What was asked, on an entry of the history.
    pub fn summary(&self) -> Option<&Text> {
        self.get("summary")
    }
    /// How an entry of the history ended, such as "Allowed for a day".
    pub fn answer(&self) -> Option<&Text> {
        self.get("choice/answer")
    }
    /// A row of an entry of the history, as label and value.
    pub fn detail(&self, at: usize) -> Option<(&Text, &Text)> {
        self.pair("details", at)
    }
    /// A row of what the person left out when they allowed the rest, on an entry of the history.
    pub fn refused(&self, at: usize) -> Option<(&Text, &Text)> {
        self.pair("refused", at)
    }
    /// One thing that the person picked, on an entry of the history.
    pub fn picked(&self, at: usize) -> Option<&Text> {
        self.get(&format!("picked/{at}"))
    }
    fn pair(&self, list: &str, at: usize) -> Option<(&Text, &Text)> {
        let part = |name| self.get(&format!("{list}/{at}/{name}"));
        Some((part("label")?, part("value")?))
    }
    /// A text at a path such as `picks/calendars/rows/work/label`.
    pub fn get(&self, path: &str) -> Option<&Text> {
        self.texts
            .iter()
            .find(|at| at.path == path)
            .map(|at| &at.text)
    }
    /// All texts, with filing names and paths relative to `words`. Within a path, ids escape `~`
    /// as `~0` and `/` as `~1`. Array indices start at zero.
    pub fn all(&self) -> impl Iterator<Item = (&str, &Text)> {
        self.texts.iter().map(|at| (at.path.as_str(), &at.text))
    }
    /// The filed text in a result from [`explain`], [`explain_notice`], [`explain_row`] or [`explain_entry`]. A preview note has no matching filed text.
    pub fn filed(&self, path: &str) -> Option<&str> {
        self.texts
            .iter()
            .find(|at| at.path == path)?
            .filed
            .as_deref()
    }

    /// The first text that differs from its filed English. See [`Self::differences`].
    pub fn first_difference(&self, zone: EnglishZone) -> Option<Difference<'_>> {
        self.differences(zone).next()
    }

    /// Each text that differs from its filed English in a result from [`explain`], [`explain_notice`], [`explain_row`] or [`explain_entry`] in English.
    /// Straight and curly English apostrophes and quotation marks count as the same character. Around a name, a filed text may also have a
    /// pair of backticks where our English has quotation marks, because Agent Foundational Toolkit 0.81.0 wrote the names of programs so.
    /// Inside a name or another value, a backtick stays a backtick.
    /// In a zone without an offset, " UTC" may follow a filed moment: whoever files a card doesn't know the reader's zone,
    /// so the English has to name its own. The apps never write it, because they know the zone.
    /// Stand-alone preview notes and texts shown as written are not compared.
    pub fn differences(&self, zone: EnglishZone) -> impl Iterator<Item = Difference<'_>> {
        let texts = (self.language == Language::English).then_some(&self.texts);
        texts.into_iter().flatten().filter_map(move |at| {
            let filed = at.filed.as_deref()?;
            let Text::Ours(paragraphs) = &at.text else {
                return None;
            };
            let is_utc = zone.offset.local_minus_utc() == 0;
            let marked = paragraphs
                .iter()
                .map(|p| {
                    p.lines
                        .iter()
                        .map(|line| {
                            let line = with_marked_quotes(line);
                            match is_utc {
                                true => english(&with_marked_moments(&line), zone),
                                false => english(&line, zone),
                            }
                        })
                        .collect::<Vec<_>>()
                        .join("\n")
                })
                .collect::<Vec<_>>()
                .join("\n\n");
            let index = different_at(filed, &marked)?;
            Some(Difference {
                path: &at.path,
                filed,
                rendered: (marked.replace(AFTER_A_MOMENT, ""))
                    .replace(OUR_OPENING, "“")
                    .replace(OUR_CLOSING, "”"),
                index,
            })
        })
    }
}

/// A mismatch between filed English and the English produced from its facts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference<'a> {
    /// The path in `words`.
    pub path: &'a str,
    /// The English of the card or the notice.
    pub filed: &'a str,
    /// The English made from `words`.
    pub rendered: String,
    /// The zero-based character index of the first difference (not a byte offset).
    pub index: usize,
}

/// Stands behind a moment only while two texts are compared. It's no character of any language, and no text can contain it on purpose.
const AFTER_A_MOMENT: char = '\u{FDD0}';

fn with_marked_moments(sentence: &Sentence) -> Sentence {
    let mut marked = sentence.clone();
    marked.pieces = (sentence.pieces.iter().cloned())
        .flat_map(|piece| {
            let is_moment = matches!(
                &piece,
                Piece::Time {
                    form: TimeForm::Moment,
                    ..
                }
            );
            let mark = is_moment.then(|| Piece::Words(AFTER_A_MOMENT.into()));
            [Some(piece), mark]
        })
        .flatten()
        .collect();
    marked
}

/// Our own quotation marks while two texts are compared, so that they can be told from the marks inside a value. Like [`AFTER_A_MOMENT`], they're
/// no characters of any language.
const OUR_OPENING: char = '\u{FDD1}';
const OUR_CLOSING: char = '\u{FDD2}';

fn with_marked_quotes(sentence: &Sentence) -> Sentence {
    let mut marked = sentence.clone();
    for piece in &mut marked.pieces {
        if let Piece::Words(words) = piece {
            *words = words.replace('“', "\u{FDD1}").replace('”', "\u{FDD2}");
        }
    }
    marked
}

fn mark(ch: char) -> char {
    match ch {
        '’' => '\'',
        '“' | '”' => '"',
        _ => ch,
    }
}

fn different_at(filed: &str, rendered: &str) -> Option<usize> {
    let mut filed = filed.chars();
    let mut rendered = rendered.chars();
    let mut at = 0;
    // Whether the quotation that is open now began with a backtick in the filed text. It then has to end with one, too.
    let mut in_backticks = false;
    loop {
        let mut next = rendered.next();
        if next == Some(AFTER_A_MOMENT) {
            if let Some(rest) = filed.as_str().strip_prefix(" UTC") {
                at += filed.as_str().len() - rest.len();
                filed = rest.chars();
            }
            next = rendered.next();
        }
        match (filed.next(), next) {
            (None, None) => return None,
            (Some(one), Some(OUR_OPENING)) if one == '`' || mark(one) == '"' => {
                in_backticks = one == '`';
                at += 1;
            }
            (Some(one), Some(OUR_CLOSING))
                if (one == '`' || mark(one) == '"') && in_backticks == (one == '`') =>
            {
                in_backticks = false;
                at += 1;
            }
            (Some(one), Some(two)) if mark(one) == mark(two) => at += 1,
            _ => return Some(at),
        }
    }
}

/// Why the card or the notice cannot be read, with the first place that kept it in English.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unreadable {
    /// The path in `words`, or an empty string for all of it.
    pub path: String,
    /// What could not be read.
    pub reason: Why,
}

/// Reasons for keeping the whole card or notice as it came.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// No words came with it.
    MissingWords,
    /// This kind of approval cannot carry words.
    UnsupportedKind,
    /// A nonempty text has no words.
    MissingText,
    /// There are words without a matching, known place.
    ExtraText,
    /// A member has an unexpected JSON shape.
    Shape,
    /// Two card members share an id in the same list.
    DuplicateId,
    /// The card or notice, its words, or their nesting exceeds the reader's limits.
    TooLarge,
    /// A text is not a known, well-formed phrase, join or outside text.
    BadText,
    /// The phrase could not be said as written in the requested language.
    Phrase(PhraseProblem),
}

impl fmt::Display for Unreadable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.path.is_empty() {
            write!(f, "{}: ", self.path.escape_debug())?;
        }
        match &self.reason {
            Why::MissingWords => f.write_str("it has no words"),
            Why::UnsupportedKind => f.write_str("this kind of card does not take words"),
            Why::MissingText => f.write_str("a text has no words"),
            Why::ExtraText => f.write_str("words have no matching known text"),
            Why::Shape => f.write_str("this member has the wrong form"),
            Why::DuplicateId => f.write_str("two entries have the same id"),
            Why::TooLarge => f.write_str("it or its words exceed the reader's limits"),
            Why::BadText => f.write_str("these words are not a well-formed phrase or join"),
            Why::Phrase(PhraseProblem::Unknown) => f.write_str("there is no such phrase"),
            Why::Phrase(PhraseProblem::Untranslated) => {
                f.write_str("the phrase has no translation in this language")
            }
            Why::Phrase(PhraseProblem::Value(name)) => write!(
                f,
                "the value `{}` is missing, unlisted, or has the wrong form",
                name.escape_debug()
            ),
            Why::Phrase(PhraseProblem::Changed(name)) => write!(
                f,
                "the value `{}` would change when shown",
                name.escape_debug()
            ),
            Why::Phrase(PhraseProblem::Unused(name)) => write!(
                f,
                "the phrase doesn't use the supplied value `{}`",
                name.escape_debug()
            ),
        }
    }
}

impl std::error::Error for Unreadable {}

/// Reads the whole card in the person's language. For English, the filed text already says it all.
pub fn read(card: &Value, filed_by: &str, reader: &Reader<'_>) -> Option<Words> {
    if reader.language == Language::English {
        return None;
    }
    let from = Source {
        filed_by,
        on: None,
        reader,
    };
    shape::card(card, from, false).ok()
}

/// Reads a whole notice in the person's language: a row of the list, or an opened alert. `filed_by` is the module that wrote it.
///
/// `on` is the computer that sent the notice, not the device that shows it. A phone names it with [`on_computer`], because
/// "this computer" would be wrong there; [`Where::Here`] is only for an app on that very computer.
///
/// Words for a member that this version doesn't know are left out, here, in a row and in an entry of the history: an app of this version
/// doesn't show that member anyway. A card with such words is refused.
///
/// `None` means: show title and body as they came, as English. In English that's so for `Where::Here`, where the filed text already says it
/// all. For another computer English is read, too, because the filed text says "this computer".
pub fn read_notice(
    notice: &Value,
    filed_by: &str,
    on: &Where,
    reader: &Reader<'_>,
) -> Option<Words> {
    if reader.language == Language::English && *on == Where::Here {
        return None;
    }
    let from = Source {
        filed_by,
        on: Some(on),
        reader,
    };
    shape::notice(notice, from, false).ok()
}

/// Reads one row of a list of permissions in the person's language. `kept_by` is the module that keeps the permission.
///
/// `on` is the computer whose list has the row, as in [`read_notice`], and English is read by the same rule. Each row is for itself: `None`
/// for one says nothing about the next.
///
/// Only for showing. Whether two computers have sent the same permission, and what a press revokes, is decided by the row itself, and what a
/// person signs by its statement.
pub fn read_row(row: &Value, kept_by: &str, on: &Where, reader: &Reader<'_>) -> Option<Words> {
    if reader.language == Language::English && *on == Where::Here {
        return None;
    }
    let from = Source {
        filed_by: kept_by,
        on: Some(on),
        reader,
    };
    shape::row(row, from, false).ok()
}

/// Reads one entry of the history of answers in the person's language. `kept_by` is the module that keeps the history.
///
/// `on` is the computer whose history it is, as in [`read_notice`], and English is read by the same rule. Each entry is for itself: `None`
/// for one means that it's shown as it came, as English, and says nothing about the others.
///
/// Three texts can come without words, and then the app doesn't show them, because [`Words::summary`] and the rows say the same: `title`,
/// `prompt` and `target/label`. A `subject/label` without words is a name and stays as it came.
///
/// Only for showing. What a person can still take back is decided by the entry itself.
pub fn read_entry(entry: &Value, kept_by: &str, on: &Where, reader: &Reader<'_>) -> Option<Words> {
    if reader.language == Language::English && *on == Where::Here {
        return None;
    }
    let from = Source {
        filed_by: kept_by,
        on: Some(on),
        reader,
    };
    shape::entry(entry, from, false).ok()
}

/// Only the template's punctuation can change with typography. In a device name even
/// an apostrophe identifies the target. Direction marks around a name are added by
/// the renderer, not part of the name that the service put in the question.
fn same_question(mut filed: &str, paragraphs: &[Paragraph]) -> Option<()> {
    for (p, paragraph) in paragraphs.iter().enumerate() {
        if p > 0 {
            filed = filed.strip_prefix("\n\n")?;
        }
        for (i, line) in paragraph.lines.iter().enumerate() {
            if i > 0 {
                filed = filed.strip_prefix('\n')?;
            }
            for piece in &line.pieces {
                match piece {
                    Piece::Words(words) => {
                        let mut rest = filed.chars();
                        for ch in words.chars() {
                            (mark(ch) == mark(rest.next()?)).then_some(())?;
                        }
                        filed = rest.as_str();
                    }
                    Piece::Name { text, .. } | Piece::Quote { text, .. } => {
                        let raw = text
                            .strip_prefix('\u{2068}')
                            .and_then(|s| s.strip_suffix('\u{2069}'))
                            .unwrap_or(text);
                        filed = filed.strip_prefix(raw)?;
                    }
                    _ => {
                        let value = Sentence {
                            language: Language::English,
                            pieces: vec![piece.clone()],
                        };
                        filed =
                            filed.strip_prefix(&english(&value, EnglishZone::without_clock()))?;
                    }
                }
            }
        }
    }
    filed.is_empty().then_some(())
}

/// Reads the `words` that stand beside a single text, such as the question of "Verify it's you", in the person's language. `filed_by` is the
/// module that asks, and `on` the computer that asks, as in [`read_notice`].
///
/// Only the text itself was checked or signed, and the person says yes to it. So the English of these words has to be that text, letter for
/// letter, or the text stays as it came. That's also so for a text with a time in it, because nobody here knows the clock of the computer
/// that wrote it.
///
/// `None` means: show the text, as English. Only for showing: what is signed or sent back is the text.
pub fn read_beside(
    text: &str,
    words: &Value,
    filed_by: &str,
    on: &Where,
    reader: &Reader<'_>,
) -> Option<Vec<Paragraph>> {
    let notice = json!({"title": text, "words": {"title": words}});
    let in_english = Reader {
        language: Language::English,
        names: &(),
    };
    let filed = explain_notice(&notice, filed_by, &Where::Here, &in_english).ok()?;
    let Text::Ours(paragraphs) = filed.title() else {
        return None;
    };
    same_question(text, paragraphs)?;
    match read_notice(&notice, filed_by, on, reader)?.title() {
        Text::Ours(paragraphs) => Some(paragraphs.clone()),
        Text::AsWritten => None,
    }
}

/// The question of "Verify it's you" as a phone shows it: [`read_beside`], and where the service wrote the end of a sentence that macOS begins
/// ("allow the change of 3 settings"), the whole question for it ("Allow the change of 3 settings?"). On a phone nothing stands before it.
///
/// `None` means: show the text, as English. Only for showing: what is signed is the text.
pub fn question_beside(
    text: &str,
    words: &Value,
    filed_by: &str,
    on: &Where,
    reader: &Reader<'_>,
) -> Option<Vec<Paragraph>> {
    let said = read_beside(text, words, filed_by, on, reader)?;
    let Ok(cortexkit_causes::Text::Phrase(phrase)) = cortexkit_causes::Text::from_json(words)
    else {
        return Some(said);
    };
    let whole = system_question(&phrase, filed_by, reader)
        .filter(|sentence| sentence.language == reader.language);
    Some(whole.map_or(said, |sentence| {
        vec![Paragraph {
            lines: vec![sentence],
        }]
    }))
}

/// Reads for a test or a filer's proof, including in English. Uses only the filed names, and keeps
/// the filed text with the result so it can be compared letter for letter.
pub fn explain(card: &Value, filed_by: &str, reader: &Reader<'_>) -> Result<Words, Unreadable> {
    let from = Source {
        filed_by,
        on: None,
        reader: &only_filed(reader),
    };
    shape::card(card, from, true)
}

/// The same for a notice. Filed English is the one for [`Where::Here`].
pub fn explain_notice(
    notice: &Value,
    filed_by: &str,
    on: &Where,
    reader: &Reader<'_>,
) -> Result<Words, Unreadable> {
    let from = Source {
        filed_by,
        on: Some(on),
        reader: &only_filed(reader),
    };
    shape::notice(notice, from, true)
}

/// The same for a row of a list of permissions. Filed English is the one for [`Where::Here`].
pub fn explain_row(
    row: &Value,
    kept_by: &str,
    on: &Where,
    reader: &Reader<'_>,
) -> Result<Words, Unreadable> {
    let from = Source {
        filed_by: kept_by,
        on: Some(on),
        reader: &only_filed(reader),
    };
    shape::row(row, from, true)
}

/// The same for an entry of the history of answers. Filed English is the one for [`Where::Here`].
pub fn explain_entry(
    entry: &Value,
    kept_by: &str,
    on: &Where,
    reader: &Reader<'_>,
) -> Result<Words, Unreadable> {
    let from = Source {
        filed_by: kept_by,
        on: Some(on),
        reader: &only_filed(reader),
    };
    shape::entry(entry, from, true)
}

fn only_filed(reader: &Reader<'_>) -> Reader<'static> {
    Reader {
        language: reader.language,
        names: &(),
    }
}

fn segment(name: &str) -> String {
    name.replace('~', "~0").replace('/', "~1")
}

fn below(path: &str, child: &str) -> String {
    if path.is_empty() {
        segment(child)
    } else {
        format!("{path}/{}", segment(child))
    }
}

fn failure(path: &str, reason: Why) -> Unreadable {
    Unreadable {
        path: path.to_owned(),
        reason,
    }
}
