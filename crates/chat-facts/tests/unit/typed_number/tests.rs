use super::*;

#[test]
fn typed_commas_are_decimal_or_grouped_by_position() {
    for (typed, plain) in [
        ("2,5", "2.5"),
        ("0,35", "0.35"),
        ("0,350", "0.350"),
        (",5", ".5"),
        ("-,5", "-.5"),
        (",500", ".500"),
        ("-0,5", "-0.5"),
        ("2,5000", "2.5000"),
        ("2,500", "2500"),
        ("1,234,567.5", "1234567.5"),
        ("1.234,5", "1234.5"),
        ("-1.234.567,500", "-1234567.500"),
        ("1,5 min", "1.5 min"),
        ("0,5 min", "0.5 min"),
        ("-0,5 min", "-0.5 min"),
    ] {
        for text in [typed, plain] {
            assert_eq!(normalize(text).as_deref(), Some(plain), "{text}");
            assert_eq!(normalize(&format!(" {text} ")).as_deref(), Some(plain));
        }
    }
    for text in [
        "1,2,3", "1,23,456", "1,5.2", "1.5,2", "2,", ",", "1234,567", "01,234", "1,5 m,in",
    ] {
        assert_eq!(normalize(text), None, "{text}");
    }
}

#[test]
fn only_commas_that_group_threes_are_taken_out() {
    for (text, plain) in [
        ("500", "500"),
        ("0.35", "0.35"),
        ("500,000", "500000"),
        ("-1,000", "-1000"),
        ("1,234,567.8", "1234567.8"),
        ("1,500 ms", "1500 ms"),
    ] {
        assert_eq!(ungrouped(text).as_deref(), Some(plain), "{text}");
    }
    for text in [
        "0,35", "0,350", "2,5", "12,50", "1,5 h", "1234,567", "1,0000", "1,000,00", "1.000,5",
        "5,", ",5", ",", "1 000,5",
    ] {
        assert_eq!(ungrouped(text), None, "{text}");
    }
}

#[test]
fn a_decimal_comma_becomes_a_point_with_the_same_digits() {
    for (text, with_point) in [
        ("0,35", "0.35"),
        ("0,350", "0.350"),
        (" 12,50 ", "12.50"),
        ("1,5 h", "1.5 h"),
        ("$1 000,5", "$1 000.5"),
    ] {
        assert_eq!(pointed(text).as_deref(), Some(with_point), "{text}");
    }
    for text in ["1,234", "0.35", "5,", ",5", "a,b"] {
        assert_eq!(pointed(text), None, "{text}");
    }
    assert!(asks_for_point(&write_with_point("0.35")));
    assert_eq!(write_with_point("0.35"), "Write it with a point: 0.35");
}
