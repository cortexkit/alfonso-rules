//! Marks visible lookalikes in sandbox commands and paths, separately from the rule that offers the yes.

use crate::mark_ranges::MARKS;
use crate::unseen::{Paragraph, Part, code};

pub(crate) fn has_marks(paragraph: &Paragraph) -> bool {
    paragraph
        .parts
        .iter()
        .any(|part| matches!(part, Part::Lookalike(_)))
}

fn is_mark(sign: char) -> bool {
    if sign.is_ascii() {
        return false;
    }
    let sign = u32::from(sign);
    in_ranges(MARKS, sign)
}

fn in_ranges(ranges: &[(u32, u32)], sign: u32) -> bool {
    ranges
        .binary_search_by(|(start, end)| {
            if start > &sign {
                std::cmp::Ordering::Greater
            } else if end < &sign {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

pub(crate) fn marked(text: &str, allows_tab: bool) -> Paragraph {
    use crate::mark_ranges::{BASES, UNSAFE};

    let unsafe_sign = |sign: char| {
        if sign.is_ascii() {
            sign.is_ascii_control() && !(allows_tab && sign == '\t')
        } else {
            in_ranges(UNSAFE, u32::from(sign))
        }
    };
    let mut parts = Vec::new();
    let mut words = String::new();
    let mut signs = text.chars().peekable();
    while let Some(sign) = signs.next() {
        let part = if unsafe_sign(sign) || is_mark(sign) {
            Part::Code(code(sign))
        } else {
            // A letter or number can have two visible marks. Underline the base and both marks as one piece.
            let mut attached = String::new();
            if sign.is_ascii_alphanumeric()
                || (!sign.is_ascii() && in_ranges(BASES, u32::from(sign)))
            {
                for _ in 0..2 {
                    if let Some(mark) = signs.next_if(|&mark| is_mark(mark) && !unsafe_sign(mark)) {
                        attached.push(mark);
                    } else {
                        break;
                    }
                }
            }
            if sign.is_ascii() && attached.is_empty() {
                words.push(sign);
                continue;
            }
            let mut text = sign.to_string();
            text.push_str(&attached);
            Part::Lookalike(text)
        };
        if !words.is_empty() {
            parts.push(Part::Words(std::mem::take(&mut words)));
        }
        parts.push(part);
    }
    if !words.is_empty() {
        parts.push(Part::Words(words));
    }
    Paragraph { parts }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sandbox_lookalikes_match_the_scalar_examples() {
        for example in include_str!("../tests/sandbox-lookalikes.txt")
            .lines()
            .filter(|line| !line.starts_with('#'))
        {
            let (mode, rest) = example.split_once('|').unwrap();
            let (scalars, expected) = rest.split_once('|').unwrap();
            let text: String = scalars
                .split_ascii_whitespace()
                .map(|one| char::try_from(u32::from_str_radix(one, 16).unwrap()).unwrap())
                .collect();
            let marks: String = marked(&text, mode == "command")
                .parts
                .iter()
                .flat_map(|part| {
                    let (style, count) = match part {
                        Part::Words(text) => ('W', text.chars().count()),
                        Part::Lookalike(text) => ('L', text.chars().count()),
                        Part::Code(_) => ('C', 1),
                    };
                    std::iter::repeat_n(style, count)
                })
                .collect();
            assert_eq!(marks, expected, "{example}");
        }
    }
}
