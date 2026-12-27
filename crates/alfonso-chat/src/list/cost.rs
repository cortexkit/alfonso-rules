//! How many entries are gone over one by one, for the tests that hold what a
//! word costs. They count and never take the time. A look-up by name or a
//! search in what is sorted isn't counted.

#[cfg(test)]
thread_local! {
    static VISITED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// So many entries, or rows made from them, are gone over now.
#[inline]
pub(super) fn visits(count: usize) {
    #[cfg(test)]
    VISITED.set(VISITED.get() + count);
    #[cfg(not(test))]
    let _ = count;
}

/// How many this thread has gone over so far.
#[cfg(test)]
pub(super) fn visited() -> usize {
    VISITED.get()
}
