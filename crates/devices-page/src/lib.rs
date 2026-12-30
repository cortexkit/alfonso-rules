//! What a phone shows and asks about the devices of one computer.
//!
//! `computer-devices` decides what can be done. This crate says it: it turns that crate's view into rows with buttons, its question into a
//! sheet and each outcome into one line, in the six languages of the apps. An app draws what it gets and hands back the key of the button
//! that was pressed.
//!
//! - **A button that can't be pressed now stays where it is, gray.** A line says why, once for the whole list when the reason is the same for
//!   all, and below the row when only that device has it.
//! - **A name is never enough.** Two devices of one name carry the beginning of their keys, and so does a device without a name.
//! - **Nobody claims more than is known.** After a lost answer the page says that it isn't known, whatever the list shows.
//! - **The phone never offers to change what a device may do.** The last line says where that is set.

mod page;
mod words {
    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

pub use page::{
    Button, Icon, Link, Naming, Question, Rename, Row, Section, outcome, question, section,
};
