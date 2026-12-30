//! Quotation marks, spaces and characters that nobody sees.

use sentences::{Kind, Language, Wanted, is_visible};

use crate::compile::Node;

const NARROW: char = '\u{202f}';
const NO_BREAK: char = '\u{a0}';

/// What a pattern is from the outside: letters with something between them.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sign {
    Letter(char),
    Quote,
    /// Something whose first and last letter isn't known here.
    Unknown,
}

/// What is wrong with the marks and spaces of a pattern, without its branches: each of them is a pattern by itself.
pub(crate) fn check(language: Language, nodes: &[Node], values: &[Wanted<String>]) -> Vec<String> {
    let mut signs = Vec::new();
    for node in nodes {
        match node {
            Node::Words(words) => signs.extend(words.chars().map(Sign::Letter)),
            Node::Value(which, _) => signs.push(match values.get(*which) {
                Some(value) if value.kind == Kind::Quote => Sign::Quote,
                _ => Sign::Unknown,
            }),
            Node::Choose(..) | Node::Choices(..) => signs.push(Sign::Unknown),
        }
    }
    let mut wrong = Vec::new();
    marks(language, &signs, &mut wrong);
    spaces(language, &signs, &mut wrong);
    wrong
}

fn marks(language: Language, signs: &[Sign], wrong: &mut Vec<String>) {
    const ALL: [char; 21] = [
        '"', '\'', '`', '“', '”', '„', '‟', '«', '»', '‹', '›', '‘', '’', '‚', '‛', '「', '」',
        '『', '』', '〝', '〞',
    ];
    let own = language.quotes();
    let its = [own.open, own.close, own.inner_open, own.inner_close, '’'];
    let mut open = None;
    let mut partners = Vec::new();
    for (at, sign) in signs.iter().enumerate() {
        match *sign {
            Sign::Letter('\'') => {
                wrong.push("`'` is a mark for programs; an apostrophe is `’`".to_owned());
            }
            // With a space on both sides it leads from a folder to the one inside of it, as in "Pictures › Alfonso".
            Sign::Letter('›') if stands_free(signs, at) => {}
            // The English approval page uses single angle quotes around the title of a worker's task.
            Sign::Letter('‹') if language == Language::English => {
                if open.replace(('‹', '›')).is_some() {
                    partners.push("`‹` has no partner in the same branch".to_owned());
                }
            }
            Sign::Letter('›') if language == Language::English => {
                if open.take() != Some(('‹', '›')) {
                    partners.push("`›` has no partner in the same branch".to_owned());
                }
            }
            Sign::Letter(letter) if ALL.contains(&letter) && !its.contains(&letter) => {
                wrong.push(format!(
                    "`{letter}` isn’t a quotation mark of this language; it has {}…{}, and inside of them {}…{}",
                    own.open, own.close, own.inner_open, own.inner_close
                ));
            }
            Sign::Letter(letter) if letter == own.open => {
                if open.replace((own.open, own.close)).is_some() {
                    partners.push(format!("`{letter}` has no partner in the same branch"));
                }
            }
            Sign::Letter(letter) if letter == own.close => {
                if open.take() != Some((own.open, own.close)) {
                    partners.push(format!("`{letter}` has no partner in the same branch"));
                }
            }
            Sign::Quote => {
                let is_space = |sign: &&Sign| matches!(sign, Sign::Letter(NARROW | NO_BREAK));
                let before = signs.iter().take(at).rev().find(|sign| !is_space(sign));
                let behind = signs.iter().skip(at + 1).find(|sign| !is_space(sign));
                if before != Some(&Sign::Letter(own.open))
                    || behind != Some(&Sign::Letter(own.close))
                {
                    wrong.push(format!(
                        "words from outside stand between {} and {}, so that nobody takes them for the app’s own",
                        own.open, own.close
                    ));
                }
            }
            _ => {}
        }
    }
    if let Some((open, _)) = open {
        partners.push(format!("`{open}` has no partner in the same branch"));
    }
    // Where another language's mark stands, its partner is missing, too, and one message is enough.
    if wrong.is_empty() {
        wrong.append(&mut partners);
    }
}

fn stands_free(signs: &[Sign], at: usize) -> bool {
    let is_space = |at: usize| signs.get(at) == Some(&Sign::Letter(' '));
    at.checked_sub(1).is_some_and(is_space) && is_space(at + 1)
}

fn spaces(language: Language, signs: &[Sign], wrong: &mut Vec<String>) {
    let is_space =
        |sign: Option<&Sign>| matches!(sign, Some(Sign::Letter(letter)) if letter.is_whitespace());
    if is_space(signs.first()) || is_space(signs.last()) {
        wrong.push("a space at an end".to_owned());
    }
    for pair in signs.windows(2) {
        let has_line_break = pair.contains(&Sign::Letter('\n'));
        if is_space(pair.first()) && is_space(pair.last()) && !has_line_break {
            wrong.push("two spaces".to_owned());
        }
    }
    for sign in signs {
        match sign {
            Sign::Letter('\n') => {
                wrong.push("a line break: a sentence stands in one line".to_owned());
            }
            Sign::Letter(letter) if !is_visible(*letter) => wrong.push(format!(
                "a character that nobody sees, U+{:04X}",
                u32::from(*letter)
            )),
            _ => {}
        }
    }
    if language == Language::French {
        french(signs, wrong);
    }
}

/// French has a space before some marks. It's one at which no line breaks, or the mark would begin a line.
fn french(signs: &[Sign], wrong: &mut Vec<String>) {
    for (at, pair) in signs.windows(2).enumerate() {
        let [before, behind] = pair else { continue };
        let (mark, space, is_right) = match (before, behind) {
            (before, Sign::Letter(mark @ (';' | '!' | '?' | '»'))) => {
                (mark, NARROW, *before == Sign::Letter(NARROW))
            }
            (Sign::Letter(mark @ '«'), behind) => (mark, NARROW, *behind == Sign::Letter(NARROW)),
            (before, Sign::Letter(mark @ ':')) if !is_inside(before, signs.get(at + 2)) => {
                (mark, NO_BREAK, *before == Sign::Letter(NO_BREAK))
            }
            _ => continue,
        };
        if !is_right {
            wrong.push(format!(
                "beside `{mark}` French has the space U+{:04X}",
                u32::from(space)
            ));
        }
    }
}

/// Whether a colon between these two is part of a time or an address, and not the colon of a sentence.
fn is_inside(before: &Sign, behind: Option<&Sign>) -> bool {
    match (before, behind) {
        // A clock, such as 14:06, has a value on each side.
        (Sign::Unknown, Some(Sign::Unknown)) => true,
        // In an address, such as https://, something follows at once.
        (Sign::Letter(before), Some(behind)) => {
            before.is_ascii_alphanumeric()
                && !matches!(behind, Sign::Letter(behind) if behind.is_whitespace())
        }
        _ => false,
    }
}
