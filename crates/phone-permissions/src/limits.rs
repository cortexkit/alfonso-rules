//! How much of anything is taken from outside. A computer that sends more is broken, and the phone has little memory.
//!
//! What is over a limit is never dropped without a word: it's counted as something that can't be shown, or, for a text, cut
//! where the reader sees it.

/// A whole answer in bytes. 2,000 permissions are one megabyte.
pub(crate) const ANSWER: usize = 8 * 1024 * 1024;
/// The modules in one answer.
pub(crate) const MODULES: usize = 200;
/// The rows of one module.
pub(crate) const ROWS: usize = 10_000;
/// An id in bytes. The longest that is known has a whole row key in it.
pub(crate) const ID: usize = 1_024;
/// A text that the person reads, in characters.
pub(crate) const TEXT: usize = 2_000;
/// A name in characters.
pub(crate) const NAME: usize = 200;
/// The methods that a permission is limited to.
pub(crate) const METHODS: usize = 32;
/// The computers for which a permission counts. The contract has the same number.
pub(crate) const COMPUTERS: usize = 64;
/// A version in bytes.
pub(crate) const VERSION: usize = 256;
/// A sentence that a module says before or after a revoke, in characters. The contract has the same number.
pub(crate) const MESSAGE: usize = 200;
/// Readings of one computer that wait for their answer.
pub(crate) const OPEN_ASKS: usize = 16;
/// Sentences on the page about something that is revoked.
pub(crate) const SAID: usize = 20;
/// The words of a search.
pub(crate) const WORDS: usize = 16;
/// The text of a search in characters.
pub(crate) const SEARCH: usize = 200;
/// The rows that a computer names when it prepares nothing for them. The contract has 32.
pub(crate) const TARGETS: usize = 64;
