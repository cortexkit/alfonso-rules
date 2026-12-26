//! The one door through which text from outside gets into a sentence.

mod unicode;

/// How many characters of an outside text are shown.
pub const LONGEST: usize = 400;

/// Text from outside as it may stand in a sentence, or `None` if nothing of it can be seen.
///
/// Line breaks and other spaces become one space. What nobody can see, and what turns the direction of writing, is left out. A
/// text of more than [`LONGEST`] characters is cut and ends in "…". Text with letters from right to left stands between the two
/// marks that keep its direction to itself.
pub fn outside(text: &str) -> Option<String> {
    outside_up_to(text, LONGEST)
}

/// The same as [`outside`] with another limit, for a place that has room for more.
pub fn outside_up_to(text: &str, longest: usize) -> Option<String> {
    const JOINER: char = '\u{200d}';
    let mut out = String::new();
    let mut count = 0;
    let mut last = None;
    let mut space_before = false;
    for ch in text.chars() {
        if (ch.is_whitespace() && ch != '\u{0085}') || matches!(ch, '\u{1c}'..='\u{1f}') {
            // One space for many, and none at the beginning or the end.
            space_before = last.is_some();
            continue;
        }
        if ch == JOINER || is_variation(ch) {
            // Both only change how the character before them is drawn, which a family emoji needs. Alone they're invisible.
            let changes_last = !space_before
                && last.is_some_and(|last| {
                    last != JOINER && !(is_variation(last) && is_variation(ch))
                });
            if !changes_last {
                continue;
            }
        } else if !is_visible(ch) {
            continue;
        }
        count += 1 + usize::from(space_before);
        if count > longest {
            // The last character makes room for the sign that something is missing.
            if !space_before || count > longest + 1 {
                out.pop();
            }
            let kept = out.trim_end_matches(|ch| ch == ' ' || ch == JOINER || is_variation(ch));
            out.truncate(kept.len());
            out.push('…');
            break;
        }
        if space_before {
            out.push(' ');
            space_before = false;
        }
        out.push(ch);
        last = Some(ch);
    }
    let seen = out.trim_end_matches(JOINER);
    if seen.is_empty() {
        None
    } else if seen.chars().any(|ch| in_ranges(ch, unicode::RIGHT_TO_LEFT)) {
        Some(format!("\u{2068}{seen}\u{2069}"))
    } else {
        Some(seen.to_owned())
    }
}

/// Whether a character shows something by itself. Spaces do, control characters and marks of direction don't.
pub fn is_visible(ch: char) -> bool {
    // Letters by their class in Unicode, but drawn as nothing.
    const DRAWN_AS_NOTHING: [char; 12] = [
        '\u{034f}', '\u{115f}', '\u{1160}', '\u{17b4}', '\u{17b5}', '\u{180b}', '\u{180c}',
        '\u{180d}', '\u{2800}', '\u{3164}', '\u{ffa0}', '\u{200d}',
    ];
    !ch.is_control()
        && !matches!(ch, '\u{2028}' | '\u{2029}')
        && !in_ranges(ch, unicode::INVISIBLE)
        && !DRAWN_AS_NOTHING.contains(&ch)
        && !is_variation(ch)
}

/// Chooses between two drawings of the character before it, such as a black and a coloured heart.
fn is_variation(ch: char) -> bool {
    matches!(ch, '\u{fe00}'..='\u{fe0f}' | '\u{e0100}'..='\u{e01ef}')
}

fn in_ranges(ch: char, ranges: &[(u32, u32)]) -> bool {
    let value = u32::from(ch);
    let at = ranges.partition_point(|&(_, end)| end < value);
    ranges.get(at).is_some_and(|&(start, _)| start <= value)
}
