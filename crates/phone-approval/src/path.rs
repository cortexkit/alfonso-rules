//! The path of a folder, and the name beside it, as a person has to be able to read them before they allow something there.
//!
//! The pages that approve folders use this, too, so that the same path never looks like two.

use phone_signed::is_hidden;
use service_answers::paths::{slashes_around, steps};

use crate::unseen::{Part, code, paragraphs};

/// What is drawn for a space at the beginning or the end of a name, where nobody would see it.
const SPACE: char = '␠';

/// A piece of a path. A line may end after it, and nowhere else as long as the piece fits into one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathStep {
    /// Its words and codes, in their order.
    pub parts: Vec<Part>,
}

/// A path for the screen, whole.
///
/// It may break after a slash, and the first slash stays with its folder. A space at the beginning or the end of a name is a
/// [`Part::Code`] of its own, `␠`, and so is every character that [can't be told by its look](is_plain_to_see).
pub fn path_steps(path: &str) -> Vec<PathStep> {
    let step = |step: &str| {
        let (before, after) = slashes_around(path, step);
        let name = step
            .get(before..step.len().saturating_sub(after))
            .unwrap_or_default();
        let begins = name
            .len()
            .saturating_sub(name.trim_start_matches(' ').len());
        let ends = name.trim_end_matches(' ').len();
        let mut parts = Vec::new();
        let mut words = String::new();
        for (at, sign) in step.char_indices() {
            let at = at.checked_sub(before);
            let is_at_an_edge =
                sign == ' ' && at.is_some_and(|at| at < begins || (ends..name.len()).contains(&at));
            let shown = match sign {
                _ if is_at_an_edge => SPACE.to_string(),
                _ if is_told(sign) => {
                    words.push(sign);
                    continue;
                }
                _ => code(sign),
            };
            if !words.is_empty() {
                parts.push(Part::Words(std::mem::take(&mut words)));
            }
            parts.push(Part::Code(shown));
        }
        if !words.is_empty() {
            parts.push(Part::Words(words));
        }
        PathStep { parts }
    };
    steps(path).map(step).collect()
}

/// Whether a person who reads this path knows which one it is. If not, nothing may be allowed for it here: it could be another
/// one than it looks like.
///
/// `U+FFFD` counts as such a character. It stands where a computer couldn't write down what is really there.
pub fn is_plain_to_see(path: &str) -> bool {
    !path.trim().is_empty() && path.chars().all(is_told)
}

fn is_told(sign: char) -> bool {
    !is_hidden(sign) && sign != '\u{FFFD}'
}

/// A name that somebody has given to something, on one line. Characters that nobody can see are codes.
pub fn one_line(name: &str) -> Vec<Part> {
    let mut parts: Vec<Part> = Vec::new();
    for (at, paragraph) in paragraphs(name.trim()).into_iter().enumerate() {
        if at > 0 {
            parts.push(Part::Words(" ".to_owned()));
        }
        parts.extend(paragraph.parts);
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The steps with a bar after each, and the codes in brackets.
    fn shown(path: &str) -> String {
        let of = |part: &Part| match part {
            Part::Words(words) | Part::Lookalike(words) => words.clone(),
            Part::Code(code) => format!("[{code}]"),
        };
        let steps = path_steps(path);
        let steps = (steps.iter()).map(|step| step.parts.iter().map(of).collect::<String>());
        steps.collect::<Vec<_>>().join("|")
    }

    #[test]
    fn a_path_breaks_after_its_slashes_and_shows_the_spaces_around_a_name() {
        for (path, expected) in [
            ("/Users/zoë/My notes", "/Users/|zoë/|My notes"),
            ("/a/ b /c ", "/a/|[␠]b[␠]/|c[␠]"),
            ("/a/  /b", "/a/|[␠][␠]/|b"),
            (" /a", "[␠]/|a"),
            ("/", "/"),
            ("", ""),
            ("/a//b/", "/a//|b/"),
            (r"C:\Users\zoe\ x", r"C:\|Users\|zoe\|[␠]x"),
            (r"\\server\share \a", r"\\server\|share[␠]\|a"),
            (r"/a\b", r"/a\b"),
            ("/a\u{202e}b/\u{a0}", r"/a[\u202e]b/|[\u00a0]"),
            ("/a\nb/\u{fffd}", r"/a[\u000a]b/|[\ufffd]"),
            // A sign that only looks like the mark for a space isn't one.
            ("/a␠", "/a␠"),
        ] {
            assert_eq!(shown(path), expected);
        }
    }

    #[test]
    fn only_what_can_be_read_can_be_allowed() {
        for path in ["/Users/zoë/My notes ", r"C:\庭\a", "/a␠"] {
            assert!(is_plain_to_see(path), "{path}");
        }
        for path in [
            "",
            "  ",
            "/a\u{200b}",
            "/a\u{a0}b",
            "/a\nb",
            "/\u{fffd}",
            "/❤\u{fe0f}",
        ] {
            assert!(!is_plain_to_see(path), "{path:?}");
        }
    }

    #[test]
    fn a_name_stays_on_one_line() {
        let words = |text: &str| Part::Words(text.to_owned());
        let expected = [
            words("My"),
            words(" "),
            words("no"),
            Part::Code("\\u202e".to_owned()),
            words("tes"),
        ];
        assert_eq!(one_line(" My\nno\u{202e}tes "), expected);
    }
}
