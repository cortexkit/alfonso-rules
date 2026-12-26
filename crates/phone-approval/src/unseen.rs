//! Writes characters that nobody can see as codes, such as `\u202e`.
//!
//! **This is the rule of Service Connections** (Plexus, `show_unseen` in `crates/plexus-core/src/text.rs`), character for character.
//! It does the same before it asks, so nearly every text has gone through it once already, and one that has comes out of here as
//! it went in. Another list would put codes into it that no other app of the person shows.
//!
//! So this list isn't the one in `hidden`. That one is about commands and names, where the page rather offers nothing
//! than show something wrong. This one is about prose, and prose needs some characters without a look of their own.

use std::fmt::Write;

/// One paragraph of a text: what stands between two line breaks.
#[derive(Clone, PartialEq, Eq)]
pub struct Paragraph {
    /// Its pieces, in their order. An empty line has none.
    pub parts: Vec<Part>,
}

/// A piece of a paragraph.
#[derive(Clone, PartialEq, Eq)]
pub enum Part {
    /// Words as they are, with their tabs. A code that stood in the text already is among them: it's ordinary text.
    Words(String),
    /// The code of one character that nobody could see. The screen draws it in the color of a warning.
    Code(String),
    /// Text that can look like other characters. It is underlined, not replaced.
    Lookalike(String),
}

impl Part {
    /// The text that is drawn, without its styling.
    pub fn text(&self) -> &str {
        match self {
            Self::Words(text) | Self::Code(text) | Self::Lookalike(text) => text,
        }
    }
}

/// Only the sizes: what the words say stays out of every record.
impl std::fmt::Debug for Paragraph {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Paragraph({} parts)", self.parts.len())
    }
}

impl std::fmt::Debug for Part {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Words(words) => write!(f, "Words({} bytes)", words.len()),
            Self::Code(code) => write!(f, "Code({} bytes)", code.len()),
            Self::Lookalike(text) => write!(f, "Lookalike({} bytes)", text.len()),
        }
    }
}

/// The text as the screen shows it.
pub fn paragraphs(text: &str) -> Vec<Paragraph> {
    let mut all = Vec::new();
    let mut parts = Vec::new();
    let mut words = String::new();
    let mut signs = text.chars().peekable();
    let mut can_be_varied = false;
    // The last character that is drawn, for a joiner after it.
    let mut before = None;
    while let Some(sign) = signs.next() {
        let is_break = sign == '\n' || (sign == '\r' && signs.peek() == Some(&'\n'));
        let is_selector = is_variation_selector(sign);
        let is_joiner = matches!(sign, '\u{200C}' | '\u{200D}');
        let is_seen = match sign {
            _ if is_break => true,
            '\t' => true,
            _ if is_selector => can_be_varied,
            _ if is_joiner => (before.zip(signs.peek()))
                .is_some_and(|(before, after)| joins(sign, before, *after)),
            _ => !is_unseen(sign),
        };
        can_be_varied = is_seen && !is_selector && !is_joiner && !sign.is_whitespace();
        if !(is_seen && is_selector) {
            before = (is_seen && !is_joiner).then_some(sign);
        }
        if is_break {
            // Of "\r\n", the second one ends the paragraph.
            if sign == '\n' {
                ends_words(&mut words, &mut parts);
                all.push(Paragraph {
                    parts: std::mem::take(&mut parts),
                });
            }
        } else if is_seen {
            words.push(sign);
        } else {
            ends_words(&mut words, &mut parts);
            parts.push(Part::Code(code(sign)));
        }
    }
    ends_words(&mut words, &mut parts);
    all.push(Paragraph { parts });
    all
}

/// The same for one line, as text.
pub fn line(text: &str) -> String {
    let mut shown = String::with_capacity(text.len());
    for paragraph in paragraphs(text) {
        if !shown.is_empty() {
            shown.push(' ');
        }
        for part in paragraph.parts {
            shown.push_str(part.text());
        }
    }
    shown
}

fn ends_words(words: &mut String, parts: &mut Vec<Part>) {
    if !words.is_empty() {
        parts.push(Part::Words(std::mem::take(words)));
    }
}

pub(crate) fn code(sign: char) -> String {
    let number = u32::from(sign);
    let mut code = String::new();
    // Writing into a String can't fail.
    let _ = match number > 0xFFFF {
        true => write!(code, "\\u{{{number:x}}}"),
        false => write!(code, "\\u{number:04x}"),
    };
    code
}

fn is_unseen(sign: char) -> bool {
    sign.is_control()
        || matches!(sign,
            '\u{00AD}' | '\u{034F}' | '\u{061C}' | '\u{115F}' | '\u{1160}' | '\u{17B4}' | '\u{17B5}'
            | '\u{180E}' | '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202E}' | '\u{2060}'..='\u{206F}'
            | '\u{3164}' | '\u{FEFF}' | '\u{FFA0}' | '\u{FFF0}'..='\u{FFFB}'
            | '\u{1BCA0}'..='\u{1BCA3}' | '\u{1D173}'..='\u{1D17A}' | '\u{E0000}'..='\u{E00FF}'
            | '\u{E01F0}'..='\u{E0FFF}')
}

/// Whether it only chooses how the character before it is drawn.
fn is_variation_selector(sign: char) -> bool {
    matches!(sign,
        '\u{180B}'..='\u{180D}' | '\u{180F}' | '\u{FE00}'..='\u{FE0F}' | '\u{E0100}'..='\u{E01EF}')
}

/// Whether writing puts this joiner between these two characters, so that it changes what a reader sees.
fn joins(joiner: char, before: char, after: char) -> bool {
    let is_emoji = |sign| {
        matches!(sign, '\u{2190}'..='\u{21FF}' | '\u{2600}'..='\u{27BF}'
            | '\u{2B00}'..='\u{2BFF}' | '\u{1F000}'..='\u{1FAFF}')
    };
    let is_arabic = |sign| {
        matches!(sign, '\u{0620}'..='\u{064A}' | '\u{0671}'..='\u{06D3}'
            | '\u{0750}'..='\u{077F}' | '\u{08A0}'..='\u{08C7}')
    };
    // From Devanagari to Sinhala.
    let is_indic = |sign| matches!(sign, '\u{0900}'..='\u{0DFF}');
    (joiner == '\u{200D}' && is_emoji(before) && is_emoji(after))
        || (joiner == '\u{200C}' && is_arabic(before) && is_arabic(after))
        || (is_indic(before) && is_indic(after))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The paragraphs as one text again.
    fn shown(text: &str) -> String {
        let lines = paragraphs(text).into_iter().map(|paragraph| {
            let parts = paragraph.parts.into_iter();
            parts
                .map(|(Part::Words(part) | Part::Code(part) | Part::Lookalike(part))| part)
                .collect::<String>()
        });
        lines.collect::<Vec<_>>().join("\n")
    }

    /// The pairs of Service Connections' own test.
    #[test]
    fn unseen_characters_become_codes_and_all_others_stay() {
        for (text, expected) in [
            ("a\u{202e}b\u{200b}c", "a\\u202eb\\u200bc"),
            ("soft\u{ad}hyphen \u{3164}", "soft\\u00adhyphen \\u3164"),
            ("tag\u{e0041}", "tag\\u{e0041}"),
            ("lone\rreturn\0", "lone\\u000dreturn\\u0000"),
            ("❤\u{fe0f}\u{fe0f} \u{fe0f}", "❤\u{fe0f}\\ufe0f \\ufe0f"),
            ("a\u{200d}b", "a\\u200db"),
            ("👩\u{200d}\u{200d}💻\u{200d}", "👩\\u200d\\u200d💻\\u200d"),
            ("👩\u{200c}💻", "👩\\u200c💻"),
            (
                "می\u{200c}\u{200c}روم \u{200c}",
                "می\\u200c\\u200cروم \\u200c",
            ),
        ] {
            assert_eq!(shown(text), expected);
            assert_eq!(shown(expected), expected, "a second time changes nothing");
        }
        for text in [
            "",
            "Zoë ❤\u{fe0f} 日本 שלום",
            "one\ntwo\n\tthree\n",
            "👩\u{200d}💻 🏳\u{fe0f}\u{200d}🌈 👩🏽\u{200d}❤\u{fe0f}\u{200d}👨 🏃\u{200d}♀\u{fe0f}",
            "می\u{200c}روم",
            "क्\u{200d}ष क्\u{200c}ष",
            // Spaces of other widths look like the space that they are.
            "10\u{a0}€ und\u{202f}mehr\u{3000}",
            "a code \\u202e that was there before",
        ] {
            assert_eq!(shown(text), text);
        }
        assert_eq!(shown("one\r\ntwo\r\r\n"), "one\ntwo\\u000d\n");
    }

    /// Whatever stands beside whatever: a text that has been through it once isn't changed by a second time.
    #[test]
    fn a_text_that_has_codes_already_stays_as_it_is() {
        let signs = [
            'a',
            ' ',
            '\t',
            '\n',
            '\r',
            '\u{a0}',
            '❤',
            '👩',
            '\u{fe0f}',
            '\u{fe0e}',
            '\u{200c}',
            '\u{200d}',
            'م',
            'क',
            '\u{94d}',
            '\u{202e}',
            '\u{e0067}',
            '\u{e0100}',
            '\u{0}',
            '\u{301}',
        ];
        for one in signs {
            for two in signs {
                for three in signs {
                    for four in signs {
                        let once = shown(&String::from_iter([one, two, three, four]));
                        assert_eq!(shown(&once), once);
                    }
                }
            }
        }
    }

    #[test]
    fn a_code_is_told_apart_from_the_same_letters() {
        let words = |text: &str| Part::Words(text.to_owned());
        let code = |text: &str| Part::Code(text.to_owned());
        let parts: Vec<_> = paragraphs("a \\u202e\u{202e}\u{200b}b\n\nc")
            .into_iter()
            .map(|paragraph| paragraph.parts)
            .collect();
        let first = vec![
            words("a \\u202e"),
            code("\\u202e"),
            code("\\u200b"),
            words("b"),
        ];
        assert!(parts == [first, vec![], vec![words("c")]]);
        assert_eq!(line("Post\n a\u{202e}"), "Post  a\\u202e");
    }
}
