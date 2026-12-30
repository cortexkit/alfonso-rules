//! How much of anything is taken from outside. A computer that sends more is broken, and the phone has little memory.
//!
//! An answer that goes over a limit counts as one that can't be read. Nothing is left out without a word.

/// A whole answer in bytes.
pub(crate) const ANSWER: usize = 8 * 1024 * 1024;
/// The projects, kinds or packages in one answer, and the folders of one project.
pub(crate) const ROWS: usize = 20_000;
/// An id, a package's name or a version in bytes.
pub(crate) const ID: usize = 1_024;
/// A name or a title in characters.
pub(crate) const NAME: usize = 200;
/// A path, or what a kind is about, in characters.
pub(crate) const TEXT: usize = 2_000;
/// The code of a refusal in bytes.
pub(crate) const CODE: usize = 64;
