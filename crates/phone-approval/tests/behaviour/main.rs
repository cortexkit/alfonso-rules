//! What the crate does, seen from outside.

mod answers;
mod changes;
mod check_setting;
mod checks;
mod choice_support;
mod choices;
mod glance;
mod in_words;
mod media;
mod newer;
mod noise;
mod programs;
mod random;
mod recorded;
mod sealed_field;
mod second_key;
mod second_key_recorded;
mod sign_in;
mod signed_choosing;
mod signed_here;
mod signed_lists;
mod signed_names;
mod signed_recorded;
mod signed_rounds;
mod signed_steps;
mod signed_support;
mod signed_vault;
mod stories;
mod strange;
mod support;
mod taps;
mod texts;
mod times;

const APPROVAL_FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures");
