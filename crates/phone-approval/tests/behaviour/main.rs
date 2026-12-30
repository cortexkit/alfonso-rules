//! What the crate does, seen from outside.

mod answers;
mod changes;
mod check_setting;
mod checks;
mod choices;
mod folders;
mod glance;
mod in_words;
mod key_standing;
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
mod signed_vault;
mod spending_run;
mod stories;
mod strange;
mod taps;
mod texts;
mod times;
mod transfer_reader;
mod transfer_signing;
mod two_layers;
mod words_beside;

use phone_approval_fakes::{
    ordinary_choices as choice_support, phone as support, signed_cards as signed_support,
};

fn recording(path: &str, tagged: bool) -> String {
    let (set, file) = path.split_once('/').unwrap();
    if tagged
        && matches!(
            set,
            "phone-ordinary-cards-v1"
                | "served-time-v1"
                | "session-cards-v1"
                | "sandbox-escape-worker-title-v1"
                | "tool-permission-v1.1"
                | "windows-paths-v1"
        )
    {
        format!("{set}-0.98.0/{file}")
    } else {
        path.to_owned()
    }
}
