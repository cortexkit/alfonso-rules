//! Display copies for confirmations. A link is opened by its original
//! address, never by the string shown to the person.

use std::fmt::Write as _;

pub(crate) fn control(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// Whether `c` draws as itself: neither a control character, an invisible
/// one, nor one that reorders the text around it.
pub(crate) fn shows(c: char) -> bool {
    !control(c)
        && !matches!(c, '\u{00ad}' | '\u{034f}' | '\u{115f}' | '\u{1160}' | '\u{17b4}' | '\u{17b5}'
            | '\u{180b}'..='\u{180f}' | '\u{200b}'..='\u{200d}' | '\u{2060}'..='\u{2065}'
            | '\u{206a}'..='\u{206f}' | '\u{3164}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}'
            | '\u{ffa0}' | '\u{fff0}'..='\u{fffb}' | '\u{e0000}'..='\u{e0fff}')
}

/// Distinguish a real control character from the literal text of its code.
/// Ordinary backslashes stay single.
pub(crate) fn confirmation(value: &str) -> String {
    let mut result = String::with_capacity(value.len());
    let mut slashes = 0;
    for (offset, c) in value.char_indices() {
        if c == '\\' {
            slashes += 1;
            result.push(c);
            continue;
        }
        let code = control(c);
        if slashes > 0 && (code || value[offset..].starts_with("u{")) {
            result.extend(std::iter::repeat_n('\\', slashes));
        }
        slashes = 0;
        if code {
            // Writing to a String cannot fail.
            let _ = write!(result, "\\u{{{:04X}}}", c as u32);
        } else {
            result.push(c);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visible_codes_and_literals_are_distinct() {
        assert_eq!(
            confirmation("x\n\u{85}\u{2028}\u{2029}\u{202e}\u{2067}\u{61c}"),
            r"x\u{000A}\u{0085}\u{2028}\u{2029}\u{202E}\u{2067}\u{061C}"
        );
        assert_eq!(confirmation(r"\u{202E}"), r"\\u{202E}");
        assert_eq!(confirmation("\\\u{202e}"), r"\\\u{202E}");
        assert_eq!(confirmation(r"C:\Users\Ada"), r"C:\Users\Ada");
    }
}
