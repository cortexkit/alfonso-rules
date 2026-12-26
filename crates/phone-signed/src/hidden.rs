//! Characters that nobody can see, and names that look alike.

use crate::json::Json;

/// Whether a text shows everything that it holds.
pub(crate) fn is_plain(text: &str) -> bool {
    !text.chars().any(is_hidden)
}

/// Whether something in this value can't be seen.
pub(crate) fn hides(value: &Json) -> bool {
    value.any_text("", &|within, text| {
        (text.chars()).any(|sign| is_hidden(sign) && !is_break(within, sign))
    })
}

/// The text with every character that can't be seen written out, such as `⟨U+202E⟩`. A card that holds one can only be
/// declined, and the person should see why.
pub(crate) fn visible(text: &str) -> String {
    write_out(text, |sign| !is_hidden(sign))
}

/// The same for a whole value and the names in it.
pub(crate) fn all_visible(value: &Json) -> Json {
    value.with_texts("", &|within, text| {
        write_out(text, |sign| !is_hidden(sign) || is_break(within, sign))
    })
}

fn write_out(text: &str, stays: impl Fn(char) -> bool) -> String {
    let mut out = String::with_capacity(text.len());
    for sign in text.chars() {
        if stays(sign) {
            out.push(sign);
        } else {
            out.push_str(&format!("⟨U+{:04X}⟩", u32::from(sign)));
        }
    }
    out
}

/// A line break in the one member that is written as prose. In a path or a value nobody would notice what comes after it.
fn is_break(within: &str, sign: char) -> bool {
    within == "explanation" && sign == '\n'
}

/// What two names have in common when a person takes one for the other.
pub(crate) fn look(name: &str) -> String {
    (name.chars())
        .filter(|sign| *sign != ' ')
        .flat_map(char::to_lowercase)
        .collect()
}

/// Whether a name holds signs that are drawn onto the one before them. The same word can be written with and without them,
/// and then two different names look the same.
pub(crate) fn has_marks(name: &str) -> bool {
    (name.chars()).any(|sign| matches!(u32::from(sign), 0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F))
}

/// Whether a character has no look of its own: those that Unicode calls *default ignorable*, because a program that can't draw
/// them shows nothing, controls, formats, all separators but the ordinary space, private and never used ones, and the empty
/// Braille pattern.
///
/// **This is the only list of them.** The page of an ordinary approval, in the crate `phone-approval`, asks here, too. What
/// follows from it differs from page to page, for example whether a command may have more than one line.
pub fn is_hidden(sign: char) -> bool {
    if sign.is_control() || (sign.is_whitespace() && sign != ' ') {
        return true;
    }
    matches!(u32::from(sign),
        0x00AD | 0x034F | 0x061C | 0x115F..=0x1160 | 0x17B4..=0x17B5 | 0x180B..=0x180F
        | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x206F | 0x2800 | 0x3164
        | 0xFE00..=0xFE0F | 0xFEFF | 0xFFA0 | 0xFFF0..=0xFFFB | 0x1BCA0..=0x1BCA3
        | 0x1D173..=0x1D17A | 0xE0000..=0xE0FFF
        // Arabic and Syriac signs of the category "format", and those of other scripts.
        | 0x0600..=0x0605 | 0x06DD | 0x070F | 0x0890..=0x0891 | 0x08E2 | 0x110BD | 0x110CD
        | 0x13430..=0x1343F
        // For private use.
        | 0xE000..=0xF8FF | 0xF0000..=0x10FFFF
        // Never characters.
        | 0xFDD0..=0xFDEF)
        || (u32::from(sign) & 0xFFFE) == 0xFFFE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_characters_are_found_in_names_and_values() {
        let value = |text: &str| Json::parse(text.as_bytes()).unwrap();
        assert!(!hides(&value(
            r#"{"path":"/Grüße/庭 é","n":[1,null,true]}"#
        )));
        assert!(hides(&value(r#"{"pa\u200bth":"x"}"#)));
        assert!(hides(&value(r#"{"path":["a\nb"]}"#)));
        assert!(!hides(&value(r#"{"explanation":"a\nb"}"#)));
        assert!(hides(&value(r#"{"explanation":"a\rb"}"#)));
    }

    #[test]
    fn hidden_characters_are_written_out() {
        assert_eq!(visible("rm\u{202e} -f\n"), "rm⟨U+202E⟩ -f⟨U+000A⟩");
        assert_eq!(visible("\u{e0041}"), "⟨U+E0041⟩");
        assert_eq!(visible("/Grüße 庭"), "/Grüße 庭");
        let value =
            Json::parse(r#"{"a\u200b":["b\n"],"explanation":"c\nd\r"}"#.as_bytes()).unwrap();
        let expected = r#"{"a⟨U+200B⟩":["b⟨U+000A⟩"],"explanation":"c\nd⟨U+000D⟩"}"#;
        assert_eq!(
            all_visible(&value),
            Json::parse(expected.as_bytes()).unwrap()
        );
    }

    #[test]
    fn names_that_look_alike_are_found() {
        assert_eq!(look("Dev  Box"), look("devbox"));
        assert_ne!(look("Dev box"), look("Dev box 2"));
        assert!(has_marks("e\u{301}"));
        assert!(!has_marks("é"));
    }
}
