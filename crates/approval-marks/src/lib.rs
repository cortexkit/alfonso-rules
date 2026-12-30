//! Unicode properties for marking commands and paths consistently across the apps.
//! The generated tables follow the Swift reference examples, independent of the Rust compiler version.

mod mark_ranges;

use mark_ranges::{BASES, MARKS, UNSAFE};

/// A combining mark. A mark without a suitable base is shown as a code.
pub fn is_mark(sign: char) -> bool {
    if sign.is_ascii() {
        return false;
    }
    let sign = u32::from(sign);
    in_ranges(MARKS, sign)
}

/// A letter or number that can have visible marks attached to it.
pub fn can_take_marks(sign: char) -> bool {
    sign.is_ascii_alphanumeric() || (!sign.is_ascii() && in_ranges(BASES, u32::from(sign)))
}

/// A character that must be shown as a code even in a cluster. Commands can allow a literal tab.
pub fn needs_code(sign: char, allows_tab: bool) -> bool {
    if sign.is_ascii() {
        sign.is_ascii_control() && !(allows_tab && sign == '\t')
    } else {
        in_ranges(UNSAFE, u32::from(sign))
    }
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

#[test]
fn binary_search_has_ordered_disjoint_ranges() {
    for ranges in [MARKS, BASES, UNSAFE] {
        assert!(!ranges.is_empty());
        assert!(ranges.iter().all(|(first, last)| first <= last));
        assert!(ranges.windows(2).all(|pair| pair[0].1 < pair[1].0));
    }
}
