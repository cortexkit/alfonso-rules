//! The rules of a chat, with no connection, no files and no UI: how its one list
//! is followed, read further up and let go again ([`list`]), how fast words appear
//! in it, and which rows it has ([`rows`]).
//!
//! `alfonso-wire` sends the requests and holds the watches over the daemon
//! connection, and passes these modules on under its own paths. An app draws
//! the rows. A rule here must hold for every Alfonso app, on a phone as on a
//! computer.

// The imported API keeps its names and existing docs; document new public items as they are added.
#![allow(missing_docs)]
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

/// A test vector from the repository's `fixtures` folder, by its path there.
#[cfg(test)]
macro_rules! fixture {
    ($path:literal) => {
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/", $path))
    };
}

// An app should not need to know which layer owns a type.
pub use alfonso_chat_facts::*;
pub use alfonso_chat_rows::{rows, words};

pub mod list;
pub mod map_states;

// Recorded calls need both the sample list and the row builder.
#[cfg(test)]
#[path = "../tests/unit/words_tests/mod.rs"]
mod words_tests;
