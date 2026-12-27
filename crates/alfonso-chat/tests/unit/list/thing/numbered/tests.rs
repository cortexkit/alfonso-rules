use super::without_number;

#[test]
fn a_number_at_the_start_never_shows_and_other_signs_do() {
    for start in ["§", "§1", "§57481", "§57481§", "§57481§ ", "\n§12§\n"] {
        assert_eq!(without_number(start), "", "{start:?}");
    }
    assert_eq!(without_number("§12§  Done."), "Done.");
    assert_eq!(without_number("§12§Done."), "Done.");
    for words in [
        "",
        "Done.",
        "§§ is no number",
        "§ 3 is the section",
        "§12 of the law",
        "See §12§ there",
    ] {
        assert_eq!(without_number(words), words);
    }
}
