//! How many watches an app may hold with Chat Views.
//!
//! Chat Views takes [`MOST`] on one connection and refuses the next one. A chat needs
//! one, and stands still without it.

/// How many watches Chat Views takes on one connection. It leaves room beside
/// them for reads, for sends and for Stop.
pub const MOST: usize = 24;

/// How many chats an app keeps watched. Only when more than that are on its screens
/// at once does it need more. It is fewer than [`MOST`], since a new watch can reach
/// Chat Views before the end of the one it replaces.
pub const OF_LISTS: usize = 16;
