//! A chat's rows, built from its messages and calls, independent of how a
//! screen receives and holds the list.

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

use alfonso_chat_facts::*;

pub mod rows;
pub mod words;
