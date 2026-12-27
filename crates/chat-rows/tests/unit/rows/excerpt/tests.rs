use super::*;

#[test]
fn a_long_unbroken_first_line_is_cut_inside_it() {
    let line = "x".repeat(1000);
    let whole = format!("{line}\nsecond");
    let (shown, more) = excerpt(&whole);
    assert_eq!(shown, "x".repeat(CHARS));
    assert!(more);
}

#[test]
fn a_multiline_input_shows_its_first_three_lines() {
    let (shown, more) = excerpt("one\ntwo\nthree\nfour");
    assert_eq!(shown, "one\ntwo\nthree");
    assert!(more);
    assert_eq!(excerpt("one\ntwo\nthree"), ("one\ntwo\nthree", false));
}

#[test]
fn an_input_within_the_bound_is_shown_whole_with_nothing_more() {
    let exact = "y".repeat(CHARS);
    assert_eq!(excerpt(&exact), (exact.as_str(), false));
    assert_eq!(excerpt("Check each fact."), ("Check each fact.", false));
    // Characters are counted, not bytes.
    let wide = "é".repeat(CHARS);
    assert_eq!(excerpt(&wide), (wide.as_str(), false));
    let longer = "é".repeat(CHARS + 1);
    assert_eq!(excerpt(&longer), ("é".repeat(CHARS).as_str(), true));
}

#[test]
fn blank_lines_left_at_the_cut_are_not_shown_and_end_spaces_are_not_more() {
    assert_eq!(excerpt("one\n\n\nfour"), ("one", true));
    assert_eq!(excerpt("one\ntwo\nthree\n  \n"), ("one\ntwo\nthree", false));
}
