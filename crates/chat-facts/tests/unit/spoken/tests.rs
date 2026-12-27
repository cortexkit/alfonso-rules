use super::*;

#[test]
fn a_name_starts_with_the_word_on_the_screen_and_ends_with_the_thing() {
    assert_eq!(
        on("Remove…", "work laptop", crate::Language::English),
        "Remove work laptop"
    );
    assert_eq!(
        about("Try again", "work laptop", crate::Language::English),
        "Try again: work laptop"
    );
}

#[test]
fn a_text_that_is_not_there_leaves_the_words_alone() {
    assert_eq!(about_text("Edit", " ", crate::Language::English), "Edit");
    assert_eq!(
        about_text("Edit", "See you at ten", crate::Language::English),
        "Edit: See you at ten"
    );
}

#[test]
fn a_background_commands_number_is_said_by_its_first_four_signs() {
    assert_eq!(beside("bash-ca84282cafe132c8"), "ca84");
    for words in ["bash-tools", "src/chat", "bash-ca84282cafe132", ""] {
        assert_eq!(beside(words), words);
    }
}

#[test]
fn a_long_text_is_cut_after_a_whole_word() {
    assert_eq!(start("Two  short\nlines", 40), "Two short lines");
    assert_eq!(start("One two three four", 9), "One two…");
    assert_eq!(start("Unbroken", 4), "Unbr…");
    assert_eq!(start("  ", 4), "");
}
