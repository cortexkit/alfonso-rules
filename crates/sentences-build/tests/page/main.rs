//! Calls the functions that a build makes for a folder without a list. The test program `behaviour` checks that `words.rs` is what
//! the build writes today.

use sentences::{Filling, Language, Of, Where, text};

mod words {
    include!("words.rs");
}
use words::page;

fn name(text: &str) -> Filling {
    Filling::name(text, Of::Other, None).unwrap()
}

#[test]
fn a_function_takes_what_its_sentence_needs() {
    let said = page::keys_saved(Language::English, 1, name("OpenAI"));
    assert_eq!(
        text(&said.says),
        "One key is saved for OpenAI in the Vault."
    );
    assert_eq!(text(&said.short.unwrap()), "1 keys");
    let said = page::keys_saved(Language::Turkish, 3, name("OpenAI"));
    assert_eq!(
        text(&said.says),
        "Kasa içinde OpenAI için 3 anahtar kayıtlı."
    );
    // Spanish has no help for it, so all of it is English.
    assert_eq!(
        page::keys_saved(Language::Spanish, 3, name("X"))
            .says
            .language,
        Language::English
    );

    assert_eq!(
        text(&page::ends(Language::English, 5)),
        "It ends on <day of 5>, in <left until 5>."
    );
    assert_eq!(
        text(&page::sign_in_over(
            Language::German,
            page::SignInOverReason::TakenBack
        )),
        "The sign-in was taken back."
    );
    assert_eq!(
        text(&page::sign_in_over(
            Language::English,
            page::SignInOverReason::Other
        )),
        "The sign-in is gone."
    );
    assert_eq!(text(&page::vaults(Language::English)), "The Vault’s door");
    assert_eq!(
        text(&page::answered(Language::English, None)),
        "Nobody answered."
    );
    assert_eq!(
        text(&page::answered(Language::English, Some(name("studio")))),
        "studio answered."
    );
    let unnamed = Filling::unnamed("a computer", "A computer");
    assert_eq!(
        text(&page::answered(Language::English, Some(unnamed))),
        "A computer that you didn’t name answered."
    );
}

#[test]
fn a_command_comes_along_and_only_where_there_is_one() {
    let said = page::unreachable(Language::Turkish);
    assert_eq!(said.command.as_deref(), Some("ck doctor"));
    let said = page::keys_saved(Language::Turkish, 3, name("OpenAI"));
    assert_eq!(said.command, None);
}

#[test]
fn a_link_comes_along_and_only_where_there_is_one() {
    let said = page::driver_old(Language::Turkish);
    assert_eq!(
        said.link.as_deref(),
        Some("https://example.com/drivers?for=cards")
    );
    assert_eq!(page::unreachable(Language::Turkish).link, None);
}

#[test]
fn the_arguments_keep_their_order_when_a_translation_turns_the_sentence_around() {
    let (who, whom) = (name("Ada"), name("Bob"));
    assert_eq!(
        text(&page::turned(Language::English, who.clone(), whom.clone())),
        "Ada asked Bob."
    );
    assert_eq!(
        text(&page::turned(Language::Turkish, who, whom)),
        "Bob, Ada tarafından soruldu."
    );
}

#[test]
fn every_kind_of_argument_gets_into_its_place() {
    let english = Language::English;
    assert_eq!(
        text(&page::welcome(english, name("Ada"))),
        "Welcome back, Ada."
    );
    assert_eq!(
        text(&page::sign_in_over(english, page::SignInOverReason::Ended)),
        "The sign-in has ended."
    );
    assert_eq!(
        text(&page::start(english, Where::Here)),
        "Start it on this computer."
    );
    assert_eq!(
        text(&page::start(english, Where::On(name("studio")))),
        "Start it on studio."
    );
    assert_eq!(text(&page::maybe(english, None)), "Some keys are old.");
    assert_eq!(
        text(&page::maybe(english, Some(name("Three")))),
        "Three keys are old."
    );
    assert_eq!(text(&page::over(english, None)), "It’s over.");
    assert_eq!(
        text(&page::over(english, Some(7))),
        "It’s over since <day of 7>."
    );
}
