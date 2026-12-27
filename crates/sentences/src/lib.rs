//! What every sentence of the apps is made of, in six languages.
//!
//! The words themselves lie in files that a translator can read (`docs/words.md` in this repository). While an app is built,
//! `sentences-build` checks those files and writes them as a [`Table`]. This crate reads the table: it picks the language, the
//! plural form and the choices, and puts names and numbers into their places. Nothing is parsed in the app.
//!
//! A [`Sentence`] comes out as [`Piece`]s. **The app joins them one behind the other** and adds nothing between them. It draws a
//! name as a name and a quote as a quote, and it writes numbers, amounts and times in the form of the *sentence's* language with
//! the region of the device. A sentence that isn't translated yet is English as a whole, so its times are English, too.
//!
//! Text that the app didn't write itself comes in only through [`Filling::name`], [`Filling::names`] and [`Filling::quote`]. They
//! send it through [`outside`], so that no line break, no invisible character and no change of the direction of writing gets in.
//!
//! ```
//! use sentences::{Filling, Language, Of, Piece};
//!
//! let language = Language::choose(["tr-TR", "en-GB"]);
//! assert_eq!(language, Language::Turkish);
//!
//! let name = Filling::name("Open\nAI", Of::Provider, Some("openai")).unwrap();
//! assert_eq!(
//!     name.pieces(),
//!     [Piece::Name { text: "Open AI".to_owned(), of: Of::Provider, id: Some("openai".to_owned()) }],
//! );
//! ```

// A panic in this crate would end the whole app on a phone. What doesn't fit gives `None` instead.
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

mod door;
mod english;
mod filling;
mod language;
mod piece;
mod table;

pub use door::{LONGEST, is_visible, outside, outside_up_to};
pub use english::{EnglishZone, english};
pub use filling::{Filling, Where};
pub use language::{JoinMark, Language, Plural, Quotes};
pub use piece::{Millis, Of, Piece, Sentence, TimeForm, text};
pub use table::{Entry, Kind, Message, Said, Size, Table, Wanted, layout};
