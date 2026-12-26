use sentences::{LONGEST, outside, outside_up_to};

fn seen(text: &str) -> String {
    outside(text).expect("something to see")
}

#[test]
fn a_text_is_one_line_without_anything_invisible() {
    assert_eq!(
        seen("  one\r\n\ttwo\u{2028}three\u{1f}four "),
        "one two three four"
    );
    assert_eq!(seen("a\u{200b}b\u{7}c\u{ad}d\u{feff}e\u{85}f"), "abcdef");
    assert_eq!(seen("a\u{3164}b\u{2800}c\u{e0041}d"), "abcd");
    for nothing in [
        "",
        " \n ",
        "\u{200d}",
        "\u{200b}\u{202e}",
        "\u{3164}",
        "\u{fe0f}\u{fe0f}",
    ] {
        assert_eq!(outside(nothing), None, "{nothing:?}");
    }
}

#[test]
fn marks_that_turn_the_direction_are_left_out_and_right_to_left_text_keeps_to_itself() {
    for mark in [
        '\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}', '\u{202e}', '\u{2066}', '\u{2067}',
        '\u{2068}', '\u{2069}', '\u{200e}', '\u{200f}', '\u{61c}',
    ] {
        assert_eq!(seen(&format!("ab{mark}cd")), "abcd", "{mark:?}");
    }
    assert_eq!(seen("\u{202e}שלום\u{2069}"), "\u{2068}שלום\u{2069}");
}

#[test]
fn a_drawing_of_several_characters_stays_whole() {
    assert_eq!(seen("👩\u{200d}👧 ❤\u{fe0f}"), "👩\u{200d}👧 ❤\u{fe0f}");
    // A row of them would hide something: only one can change the character before it.
    assert_eq!(seen("a\u{fe0f}\u{fe0e}\u{fe0f}b"), "a\u{fe0f}b");
}

#[test]
fn a_long_text_ends_where_a_person_stops_reading() {
    let exactly = "x".repeat(LONGEST);
    assert_eq!(seen(&exactly), exactly);
    assert_eq!(seen(&format!("{exactly}\n\u{200b} ")), exactly);
    let long = seen(&"x".repeat(1_000_000));
    assert_eq!(long.chars().count(), LONGEST);
    assert!(long.ends_with("x…"));

    assert_eq!(outside_up_to("abc def", 5).unwrap(), "abc…");
    assert_eq!(outside_up_to("abcd ef", 5).unwrap(), "abcd…");
    assert_eq!(outside_up_to("abcde f", 5).unwrap(), "abcd…");
    assert_eq!(outside_up_to("abcdef", 5).unwrap(), "abcd…");
    assert_eq!(outside_up_to("abc❤\u{fe0f}d", 5).unwrap(), "abc❤…");
}
