//! Counts what is done, for the tests: a count says the same on every computer, and a time doesn't.

/// How much was done since the object was made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// How many entries were read out of answers.
    pub read: u64,
    /// How many rows were made for the screen.
    pub made: u64,
}
