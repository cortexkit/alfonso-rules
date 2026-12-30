use std::{collections::HashMap, iter::Peekable, str::CharIndices};

use crate::index::Index;

pub(crate) fn scan(text: &str, complete: bool, index: &mut Index) {
    let mut chars = text.char_indices().peekable();
    let mut plain_start = 0;
    let mut quote_ends = HashMap::new();
    while let Some((at, ch)) = chars.next() {
        if ch == '`' {
            plain(text.get(plain_start..at), true, index);
            index.barrier();
            let opening = backticks(&mut chars);
            let mut closed = false;
            while let Some((_, ch)) = chars.next() {
                if ch == '`' && backticks(&mut chars) == opening {
                    closed = true;
                    break;
                }
            }
            if !closed {
                return;
            }
            plain_start = chars.peek().map_or(text.len(), |&(next, _)| next);
        } else if let Some(close) = closing_quote(ch) {
            let before = text.get(..at).and_then(|before| before.chars().next_back());
            // An apostrophe inside a word is not the start of a quoted literal.
            if ch == '\'' && before.is_some_and(word_char) {
                continue;
            }
            let from = at + ch.len_utf8();
            let cached = quote_ends.entry(close).or_insert(Some(0));
            let new_closer = cached.is_some_and(|end| end < from);
            if new_closer {
                *cached = text
                    .get(from..)
                    .and_then(|rest| rest.find(close))
                    .map(|n| from + n);
            }
            if let Some(end) = *cached {
                // If this closer belonged to a longer run that wasn't a literal,
                // a shorter suffix can't add a path marker or a filename ending.
                if before == Some('=')
                    || (new_closer && text.get(from..end).is_some_and(quoted_literal))
                {
                    plain(text.get(plain_start..at), true, index);
                    index.barrier();
                    plain_start = end + close.len_utf8();
                    while chars.next_if(|&(at, _)| at < plain_start).is_some() {}
                }
            } else if !complete || before == Some('=') {
                // The cut could hide the end of a path or filename in quotes.
                plain(text.get(plain_start..at), true, index);
                index.barrier();
                return;
            }
        }
    }
    plain(text.get(plain_start..), complete, index);
}

fn backticks(chars: &mut Peekable<CharIndices<'_>>) -> usize {
    let mut count = 1;
    while chars.next_if(|&(_, ch)| ch == '`').is_some() {
        count += 1;
    }
    count
}

fn closing_quote(ch: char) -> Option<char> {
    Some(match ch {
        '"' | '\'' => ch,
        '“' => '”',
        '‘' => '’',
        '„' => '“',
        '‚' => '‘',
        '«' => '»',
        '‹' => '›',
        '「' => '」',
        '『' => '』',
        '《' => '》',
        '〈' => '〉',
        _ => return None,
    })
}

fn quoted_literal(text: &str) -> bool {
    // A dotted identifier alone remains usable as a whole. A dotted suffix
    // at the end of a quoted run can instead be part of a filename with spaces.
    text.contains(['/', '\\', '@', '='])
        || (text.contains(char::is_whitespace)
            && text
                .trim_end_matches(['.', ',', ';'])
                .rsplit_once('.')
                .is_some_and(|(_, ext)| !ext.is_empty() && ext.chars().all(word_char)))
}

fn plain(text: Option<&str>, complete: bool, index: &mut Index) {
    let Some(text) = text else {
        return;
    };
    let mut start = 0;
    for (at, ch) in text.char_indices() {
        if ch.is_whitespace() || cjk_punctuation(ch) {
            chunk(text.get(start..at), index);
            start = at + ch.len_utf8();
        }
    }
    if complete {
        chunk(text.get(start..), index);
    }
    // Without a separator inside the budget, the final chunk could be an
    // identifier prefix or the start of a URL, assignment, or other literal.
}

fn cjk_punctuation(ch: char) -> bool {
    matches!(
        ch,
        '、' | '。' | '〈'..='』' | '【'..='】' | '〔'..='〛'
            | '！' | '（' | '）' | '，' | '．' | '：' | '；' | '？'
            | '［' | '］' | '｛' | '｝' | '｡'..='､'
    )
}

fn opaque(text: &str) -> bool {
    if text.contains(['/', '\\', '@', '=']) {
        return true;
    }
    let start = text.trim_start_matches(|ch: char| !word_char(ch) && ch != '.');
    if start
        .strip_prefix('.')
        .is_some_and(|tail| tail.starts_with(word_char))
    {
        return true;
    }
    if start
        .get(..4)
        .is_some_and(|head| head.eq_ignore_ascii_case("www."))
    {
        return true;
    }
    // The colon between ordinary words is punctuation, not a URL scheme.
    // Bare forms of these schemes can be URLs even without a slash.
    start.split_once(':').is_some_and(|(scheme, rest)| {
        !rest.is_empty()
            && [
                "data", "file", "ftp", "http", "https", "mailto", "sms", "ssh", "tel", "urn", "ws",
                "wss",
            ]
            .iter()
            .any(|known| scheme.eq_ignore_ascii_case(known))
    })
}

fn chunk(text: Option<&str>, index: &mut Index) {
    let Some(text) = text else {
        return;
    };
    if opaque(text) {
        index.barrier();
        return;
    }
    let mut start = None;
    let mut end = 0;
    for (at, ch) in text.char_indices() {
        if word_char(ch) {
            start.get_or_insert(at);
            end = at + ch.len_utf8();
        } else if !matches!(ch, '-' | '_' | '.' | '‐' | '‑') {
            finish_word(text, start.take(), end, index);
        }
    }
    finish_word(text, start, end, index);
}

fn finish_word(text: &str, start: Option<usize>, end: usize, index: &mut Index) {
    if let Some(word) = start.and_then(|start| text.get(start..end)) {
        index.word(word);
    }
}

fn word_char(ch: char) -> bool {
    ch.is_alphanumeric()
        // A decomposed accent belongs to the word. Leaving it out would turn
        // a differently spelled name into an apparent match.
        || matches!(ch, '\u{0300}'..='\u{036f}' | '\u{1ab0}'..='\u{1aff}' | '\u{1dc0}'..='\u{1dff}' | '\u{20d0}'..='\u{20ff}' | '\u{fe20}'..='\u{fe2f}')
}
