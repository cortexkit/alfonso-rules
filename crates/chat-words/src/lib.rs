//! The app's own words for a chat. Word files are compiled at build time.

#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

mod words {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

mod known {
    include!(concat!(env!("OUT_DIR"), "/served.rs"));
}

pub use known::{KnownSummary, SummaryKind};

pub use sentences::{Filling, Language, Of, Sentence, Where, text};
pub use words::{
    ChatKind, Held, HoldForm, Level, ModelGoneForm, Module, Month, SizeUnit, Spelling, Stretches,
    Weekday, Width, list, rows, served, steps, times,
};

/// Words for facts about a chat, including the reasons that a message waits.
pub mod facts {
    use sentences::Where;

    use crate::{Filling, HoldForm, Language, Sentence, words};

    pub use words::facts::*;
    pub use words::facts::{
        chat_not_backed_up as chat_not_backed_up_on, chat_restore_folder as chat_restore_folder_on,
        chat_restore_in_use as chat_restore_in_use_on,
        chat_restore_needs_owner as chat_restore_needs_owner_on,
        send_hold_account as send_hold_account_for, send_hold_auth as send_hold_auth_for,
        send_hold_restart as send_hold_restart_for, send_hold_spending as send_hold_spending_for,
        send_hold_tool as send_hold_tool_for, send_hold_unknown as send_hold_unknown_for,
        send_hold_vault as send_hold_vault_on,
    };

    /// Why the messages of this chat are missing on the computer that shows it.
    pub fn chat_not_backed_up(language: Language) -> Sentence {
        chat_not_backed_up_on(language, Where::Here)
    }

    /// Why the chat needs a folder on the computer that shows it.
    pub fn chat_restore_folder(language: Language, path: Option<Filling>) -> Sentence {
        chat_restore_folder_on(language, Where::Here, path)
    }

    /// Why the chat is still being used by the computer that the backup is from.
    pub fn chat_restore_in_use(language: Language) -> Sentence {
        chat_restore_in_use_on(language, Where::Here)
    }

    /// Why the chat needs an account owner on the computer that shows it.
    pub fn chat_restore_needs_owner(language: Language) -> Sentence {
        chat_restore_needs_owner_on(language, Where::Here)
    }

    /// What ends the wait for the vault on the chat's computer.
    pub fn send_hold_vault(language: Language) -> Sentence {
        send_hold_vault_on(language, Where::Here)
    }

    macro_rules! unnamed_fonso {
        ($($function:ident, $named:ident, $doc:literal;)*) => { $(
            #[doc = $doc]
            pub fn $function(language: Language, form: HoldForm) -> Sentence {
                $named(language, None, form)
            }
        )* };
    }

    unnamed_fonso! {
        send_hold_account, send_hold_account_for, "The earlier reply is paused for a model account.";
        send_hold_auth, send_hold_auth_for, "The earlier reply is paused for a sign-in or key.";
        send_hold_restart, send_hold_restart_for, "The earlier reply is paused for a restart.";
        send_hold_spending, send_hold_spending_for, "The earlier reply is paused by a spending limit.";
        send_hold_tool, send_hold_tool_for, "The earlier reply is paused for an approval.";
        send_hold_unknown, send_hold_unknown_for, "The earlier reply is paused for an unknown reason.";
    }
}

/// Whether the whole chat can be shown in this language, without falling back to English.
pub fn has(language: Language) -> bool {
    // The build requires complete translations across all chat folders.
    words::TABLE
        .entry(0)
        .is_some_and(|entry| entry.has(language))
}

/// A name or an address inside a sentence. A value with nothing visible fills no space.
pub fn name(text: &str, of: Of) -> Filling {
    Filling::name(text, of, None).unwrap_or_else(|| Filling::unnamed("", ""))
}

/// A chat row is plain text, so retain the address boundary when flattening the sentence.
pub fn mail_line(language: Language, count: u64, address: &str) -> String {
    let mut line = list::mail_arrived(language, name(address, Of::Address), count);
    for piece in &mut line.pieces {
        if let sentences::Piece::Name {
            text,
            of: Of::Address,
            ..
        } = piece
        {
            text.insert(0, '\u{2066}');
            text.push('\u{2069}');
        }
    }
    text(&line)
}

/// A number with a fraction, written with a point, in the language's own form: "3.2", "3,2".
pub fn decimal(language: Language, number: impl std::fmt::Display) -> Filling {
    digits(
        number
            .to_string()
            .replace('.', language.decimal_mark().encode_utf8(&mut [0; 4])),
    )
}

/// An already formatted number, such as a zero-padded minute.
pub fn digits(number: impl std::fmt::Display) -> Filling {
    name(&number.to_string(), Of::Other)
}

#[cfg(test)]
#[path = "../tests/unit/pages.rs"]
mod pages;
