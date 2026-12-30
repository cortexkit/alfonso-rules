//! How much is taken from outside. A computer that sends more is broken, and the phone has little memory.

/// A whole answer in bytes. A thousand projects are less than one megabyte.
pub(crate) const ANSWER: usize = 8 * 1024 * 1024;
/// Folders of one kind in one list. What is over it is counted as something that can't be shown.
pub(crate) const FOLDERS: usize = 5_000;
/// Readings of one computer that wait for their answer.
pub(crate) const OPEN_ASKS: usize = 16;
