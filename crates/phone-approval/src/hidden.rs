//! Characters that nobody can see.
//!
//! A command can look harmless and be another one, when a character in it turns the direction of the text, takes no room or
//! looks like a space. What the page can't show, it doesn't offer to allow. The list of them is in `phone-signed`, because the
//! approvals with a signature need the same one.

use phone_signed::is_hidden;

/// Whether a command, a path or the like holds a character that isn't visible for what it is. Line breaks and tabs are
/// fine in a command and in words, but not in a path.
pub fn is_faithful(text: &str, may_break: bool) -> bool {
    !(text.chars()).any(|sign| is_hidden(sign) && !(may_break && matches!(sign, '\n' | '\t')))
}

/// Whether nothing of this text can be seen.
pub fn is_blank(text: &str) -> bool {
    text.chars().all(|sign| sign == ' ' || is_hidden(sign))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_cannot_be_seen_is_found() {
        for sign in [
            '\u{202E}',
            '\u{200B}',
            '\u{2066}',
            '\u{FEFF}',
            '\u{00A0}',
            '\u{2028}',
            '\u{E0041}',
            '\u{1F}',
            '\u{7F}',
            '\u{85}',
            '\u{FE0F}',
            '\u{E123}',
            '\u{1FFFE}',
            '\r',
        ] {
            assert!(!is_faithful(&format!("rm{sign}x"), true), "{sign:?}");
        }
        assert!(is_faithful("  printf '%s\\n' 'Grüße 庭 é'\n\tls", true));
        assert!(!is_faithful("/a\n/b", false));
        assert!(is_faithful("/Users/zoë/My notes", false));
    }

    #[test]
    fn a_text_of_nothing_is_blank() {
        assert!(is_blank(""));
        assert!(is_blank(" \u{200B}\n\u{3164}"));
        assert!(!is_blank(" x"));
    }
}
