//! Finds what an approval card allows without saying it.
//!
//! Beside its sentences, a card carries the files, the folders and the command as members for programs, and a yes counts for those.
//! So whatever no sentence, row or button names has to be shown as well: otherwise a person allows something that they haven't seen.

use sentences::{Piece, Sentence};
use service_answers::paths::{is_absolute, is_root, last_part};

/// What a yes allows, from the card's members for programs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Allowed<'a> {
    /// The command.
    pub command: Option<&'a str>,
    /// The files and folders, absolute and whole.
    pub paths: Vec<&'a str>,
    /// What a lasting yes covers. `/a/**` is the folder `/a` with everything in it. Leave it out where the card has no lasting yes: then
    /// nothing that it covers can be allowed.
    pub pattern: Option<&'a str>,
    /// The folder that `~` stands for on this card. Without it, `~` is a character like any other.
    pub home: Option<&'a str>,
}

/// The texts of a card **as they stand on the screen,** so the translated sentence and not the card's English one. If a translation ever
/// loses a path, [`left_out`] brings the bare path back.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown<'a> {
    /// The question, with its title and everything else that isn't a row or a button.
    pub question: Vec<Text<'a>>,
    /// The values of the rows.
    pub rows: Vec<Text<'a>>,
    /// The words of the buttons.
    pub buttons: Vec<Text<'a>>,
}

/// A text on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Text<'a> {
    /// A sentence in pieces. A path is a piece of its own in it.
    Ours(&'a Sentence),
    /// A text as the card brings it. In a sentence, only the end of the line or a quotation mark tells where a path ends.
    Filed(&'a str),
    /// A row drawn from the approval service's `everything` phrase. Only in `rows` does it name `*` and `**` as patterns.
    Everything,
}

/// What no text names, to be drawn below the question as it stands here. On most cards nothing is left out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LeftOut<'a> {
    /// The command.
    pub command: Option<&'a str>,
    /// The files and folders, in the card's order.
    pub paths: Vec<&'a str>,
    /// What a lasting yes covers.
    pub pattern: Option<&'a str>,
}

/// What a yes to this card allows and no text on the screen names.
///
/// Only a whole path counts. `~` can stand for the home folder in it, and it can be in two parts: the question has the name, and a row
/// has the folder. `/a/b` isn't named by a row that says `/a/b/c`, nor by one that was shortened with "…".
///
/// ```
/// use card_words::said::{Allowed, LeftOut, Shown, Text, left_out};
///
/// let allowed = Allowed {
///     paths: vec!["/home/ada/notes/plan.md"],
///     pattern: Some("/home/ada/notes/**"),
///     home: Some("/home/ada"),
///     ..Allowed::default()
/// };
/// let mut shown = Shown {
///     question: vec![Text::Filed("Juniper wants to read plan.md")],
///     rows: vec![Text::Filed("~/notes")],
///     buttons: vec![Text::Filed("Always allow reading everything in ~/notes")],
/// };
/// assert_eq!(left_out(&allowed, &shown), LeftOut::default());
///
/// shown.rows.clear();
/// assert_eq!(left_out(&allowed, &shown).paths, ["/home/ada/notes/plan.md"]);
/// ```
pub fn left_out<'a>(allowed: &Allowed<'a>, shown: &Shown<'_>) -> LeftOut<'a> {
    let beside = [&shown.rows[..], &shown.buttons[..]];
    let all = [&shown.question[..], &shown.rows[..], &shown.buttons[..]];
    let name =
        |texts: &[&[Text<'_>]], path: &str| {
            let short = below_home(path, allowed.home);
            texts.iter().copied().flatten().any(|text| {
                text.names(path) || short.as_deref().is_some_and(|short| text.names(short))
            })
        };
    let in_two_parts = |path: &str| {
        folder_and_name(path)
            .is_some_and(|(folder, file)| name(&all[..1], file) && name(&beside[..1], folder))
    };
    LeftOut {
        command: allowed.command.filter(|command| !name(&all, command)),
        paths: (allowed.paths.iter().copied())
            .filter(|path| !name(&all, path) && !in_two_parts(path))
            .collect(),
        pattern: allowed.pattern.filter(|pattern| {
            // The question can name the folder without a word about everything in it. A row or a button names it for what a lasting yes covers.
            let folder = whole_folder(pattern).is_some_and(|folder| {
                // A card can write the same folder with its closing separator.
                name(&beside, folder) || name(&beside, pattern.trim_end_matches('*'))
            });
            let everything =
                matches!(*pattern, "*" | "**") && shown.rows.contains(&Text::Everything);
            !folder && !everything && !name(&all, pattern)
        }),
    }
}

/// Whether a text on the card says a part of what is left out: the short name of a file or folder, the program of a command, or as much
/// as stood before a "…".
///
/// Then the bare lines below the question aren't something further. They say completely what the card has said too briefly. It looks
/// generously for such a part, because a heading with "also" is wrong as soon as there's one.
pub fn says_a_part(left: &LeftOut<'_>, shown: &Shown<'_>) -> bool {
    let command = left.command.map(|whole| {
        let program = whole.split_whitespace().next().unwrap_or(whole);
        (whole, last_part(program))
    });
    let paths = left.paths.iter().map(|path| (*path, last_part(path)));
    let pattern = left.pattern.map(|pattern| {
        let folder = whole_folder(pattern).unwrap_or(pattern);
        (folder, last_part(folder))
    });
    let mut all = command.into_iter().chain(paths).chain(pattern);
    let texts: Vec<&str> = [&shown.question[..], &shown.rows[..], &shown.buttons[..]]
        .into_iter()
        .flatten()
        .flat_map(Text::parts)
        .collect();
    all.any(|(whole, short)| {
        let short = if short.is_empty() { whole } else { short };
        (texts.iter()).any(|text| has_word(text, short) || is_cut_from(text, whole))
    })
}

/// Whether it stands there with nothing of a longer word before or behind it, in capital letters or not.
fn has_word(text: &str, word: &str) -> bool {
    let (text, word) = (readable(text), readable(word));
    if word.is_empty() {
        return false;
    }
    text.match_indices(&word).any(|(at, _)| {
        let before = text.get(..at).and_then(|before| before.chars().next_back());
        let after = (text.get(at + word.len()..)).and_then(|after| after.chars().next());
        ![before, after]
            .into_iter()
            .flatten()
            .any(char::is_alphanumeric)
    })
}

/// Only what somebody can read. The approval service writes "�" for a sign that nobody can see or that turns the direction of the text, and
/// the path itself still has it. That's the same file.
fn readable(text: &str) -> String {
    let is_hidden = |sign: char| {
        sign.is_control()
            || matches!(sign, '\u{fffd}' | '\u{ad}' | '\u{61c}' | '\u{feff}')
            || matches!(sign, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}')
    };
    text.replace(is_hidden, "").to_lowercase()
}

/// Whether the last word before a "…" stands in it, or the first one behind.
fn is_cut_from(text: &str, whole: &str) -> bool {
    text.match_indices('…').any(|(at, mark)| {
        let before = text
            .get(..at)
            .and_then(|it| it.split_whitespace().next_back());
        let after = (text.get(at + mark.len()..)).and_then(|it| it.split_whitespace().next());
        // A few letters stand in nearly every path.
        let is_in = |part: &str| part.chars().count() > 3 && whole.contains(part);
        before.is_some_and(is_in) || after.is_some_and(is_in)
    })
}

impl Text<'_> {
    /// What can be read, piece by piece.
    fn parts(&self) -> Vec<&str> {
        match self {
            Self::Ours(sentence) => (sentence.pieces.iter())
                .filter_map(|piece| match piece {
                    Piece::Name { text, .. } | Piece::Quote { text, .. } | Piece::Words(text) => {
                        Some(text.as_str())
                    }
                    _ => None,
                })
                .collect(),
            Self::Filed(text) => vec![text],
            Self::Everything => Vec::new(),
        }
    }

    fn names(&self, whole: &str) -> bool {
        match self {
            Self::Ours(sentence) => sentence.pieces.iter().any(|piece| match piece {
                Piece::Name { text, .. } | Piece::Quote { text, .. } => {
                    // The renderer can isolate a whole name from the direction of the sentence around it.
                    text.strip_prefix('\u{2068}')
                        .and_then(|inside| inside.strip_suffix('\u{2069}'))
                        .map_or_else(|| is_a_line_of(text, whole), |inside| inside == whole)
                }
                Piece::Words(text) => ends_a_line_of(text, whole),
                _ => false,
            }),
            Self::Filed(text) => is_a_line_of(text, whole) || ends_a_line_of(text, whole),
            Self::Everything => false,
        }
    }
}

/// A row can name several files, one on each line.
fn is_a_line_of(text: &str, whole: &str) -> bool {
    text == whole || text.lines().any(|line| line.trim() == whole)
}

/// Whether a sentence names it at the end of a line or between quotation marks. Behind a space the path could go on, as in
/// `/home/ada/My Notes`, so that doesn't count.
fn ends_a_line_of(text: &str, whole: &str) -> bool {
    text.lines().any(|line| {
        line.match_indices(whole).any(|(at, _)| {
            let (Some(before), Some(after)) = (line.get(..at), line.get(at + whole.len()..)) else {
                return false;
            };
            match before.chars().next_back() {
                Some(' ') => after.is_empty(),
                Some(mark) => closing(mark).is_some_and(|mark| after.starts_with(mark)),
                None => false,
            }
        })
    })
}

fn closing(mark: char) -> Option<char> {
    Some(match mark {
        '“' => '”',
        '‘' => '’',
        '"' | '\'' | '`' => mark,
        _ => return None,
    })
}

/// The path as a card writes it with `~`.
fn below_home(path: &str, home: Option<&str>) -> Option<String> {
    // For the whole disk, `~` would hide where a path begins.
    let home = home.filter(|home| is_absolute(home) && !is_root(home))?;
    let rest = path.strip_prefix(home)?;
    (rest.is_empty() || rest.starts_with(['/', '\\'])).then(|| format!("~{rest}"))
}

/// The folder that a file or folder lies in, and its own name there.
fn folder_and_name(path: &str) -> Option<(&str, &str)> {
    let name = last_part(path);
    let folder = path.strip_suffix(name).filter(|_| !name.is_empty())?;
    let above = folder.get(..folder.len().checked_sub(1)?)?;
    // `/` and `C:\\` keep their slash.
    let is_root = above.is_empty() || is_root(folder);
    Some((if is_root { folder } else { above }, name))
}

fn whole_folder(pattern: &str) -> Option<&str> {
    let with_separator = pattern.strip_suffix("**")?;
    let folder = with_separator.strip_suffix(['/', '\\'])?;
    // The separator is part of `/` and `C:\`, not an extra separator before the wildcard.
    if is_root(with_separator) && !is_root(folder) {
        Some(with_separator)
    } else {
        (!folder.is_empty()).then_some(folder)
    }
}
