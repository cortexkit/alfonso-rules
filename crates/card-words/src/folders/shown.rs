//! A folder's name for the screen: nothing of it is left out, and nobody is shown less than there is.

use sentences::{is_visible, outside_up_to};

use super::emoji::{is_picture, is_plain_by_itself, is_skin_tone};

/// Stands for a sign that nobody can see. Approvals writes the same one in the texts of a card.
const UNSEEN: char = '\u{fffd}';
const NON_JOINER: char = '\u{200c}';
const JOINER: char = '\u{200d}';
const IN_PLAIN_INK: char = '\u{fe0e}';
const AS_A_PICTURE: char = '\u{fe0f}';
const KEY_CAP: char = '\u{20e3}';

/// The name, sign for sign, with [`UNSEEN`] for each line break and for each sign that can't be seen or that turns the direction of writing.
/// Spaces stay as they are, and so does what an emoji or the spelling of a word needs. A name with letters from right to left stands
/// between the two marks that keep its direction to itself.
///
/// [`sentences::outside`] would leave such signs out and make one space of several. For a lasting yes that isn't good enough: two folders
/// would read alike.
pub(super) fn shown(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut signs = name.chars().peekable();
    while let Some(sign) = signs.next() {
        let is_shown = match sign {
            NON_JOINER | JOINER => {
                let next = signs.peek().copied();
                joins_letters(&out, next) || sign == JOINER && joins_pictures(&out, next)
            }
            IN_PLAIN_INK | AS_A_PICTURE => {
                let before = out.chars().next_back();
                before.is_some_and(is_plain_by_itself)
                    || before.is_some_and(is_on_a_key_cap) && signs.peek() == Some(&KEY_CAP)
            }
            _ => is_visible(sign) || is_picture(sign),
        };
        out.push(if is_shown { sign } else { UNSEEN });
    }
    // `sentences` knows which letters are written from right to left. Only its marks at both ends are of use here, not its cleaned text.
    let is_isolated =
        outside_up_to(&out, usize::MAX).is_some_and(|safe| safe.starts_with('\u{2068}'));
    if is_isolated {
        format!("\u{2068}{out}\u{2069}")
    } else {
        out
    }
}

fn is_on_a_key_cap(sign: char) -> bool {
    matches!(sign, '0'..='9' | '#' | '*')
}

/// Whether a joiner here makes one emoji of two, as in a family.
fn joins_pictures(before: &str, next: Option<char>) -> bool {
    let picture = before
        .chars()
        .rev()
        .find(|&sign| sign != AS_A_PICTURE && !is_skin_tone(sign));
    picture.is_some_and(is_picture) && next.is_some_and(is_picture)
}

/// Whether both signs are letters of a script whose spelling has joiners between its letters: Persian and others in Arabic letters, and the
/// Indic scripts.
fn joins_letters(before: &str, next: Option<char>) -> bool {
    let script = |sign: Option<char>| sign.and_then(script_with_joiners);
    let before = script(before.chars().next_back());
    before.is_some() && before == script(next)
}

/// A number for the script, if the sign is a part of a word in one that has joiners.
fn script_with_joiners(sign: char) -> Option<u32> {
    const ARABIC: u32 = 0;
    let value = u32::from(sign);
    match value {
        0x0600..=0x06ff | 0x0750..=0x077f | 0x0870..=0x08ff if sign.is_alphabetic() => Some(ARABIC),
        // Ten scripts from Devanagari to Sinhala, with 128 places each. The mark that takes the vowel from a letter, before which or behind
        // which joiners usually stand, isn't a letter for Unicode, and neither is the dot below.
        0x0900..=0x0dff => {
            let is_mark = matches!(value & 0x7f, 0x3c | 0x4d) || value == 0x0dca;
            (sign.is_alphabetic() || is_mark).then_some(value >> 7)
        }
        _ => None,
    }
}
