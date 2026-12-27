//! Where these rules log to. An app names its log once with [`to`]; until
//! then a line goes to standard error.

use std::collections::HashMap;
use std::fmt::Arguments;
use std::sync::{Mutex, OnceLock};

/// Writes one line to the app's log.
#[macro_export]
macro_rules! log_line {
    ($($arg:tt)*) => {
        $crate::log::line(format_args!($($arg)*))
    };
}

static SINK: OnceLock<fn(Arguments<'_>)> = OnceLock::new();

/// Sends every line from now on to `sink`. The first sink named stays.
pub fn to(sink: fn(Arguments<'_>)) {
    let _ = SINK.set(sink);
}

/// Whether `detail` differs from what was last noted for `who`, which it then
/// becomes, so that a failure repeated through an outage is logged once.
pub fn is_news(who: &str, detail: &str) -> bool {
    static NOTED: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);
    let mut noted = NOTED
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let noted = noted.get_or_insert_with(HashMap::new);
    let key = who.to_ascii_lowercase();
    if noted.get(&key).is_some_and(|last| last == detail) {
        return false;
    }
    noted.insert(key, detail.to_owned());
    true
}

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    static CAPTURE: std::cell::RefCell<Option<Vec<String>>> = const { std::cell::RefCell::new(None) };
}

/// The lines `f` logs on this thread.
#[cfg(any(test, feature = "test-support"))]
#[track_caller]
#[allow(clippy::expect_used, reason = "only tests capture the log")]
pub fn capture(f: impl FnOnce()) -> Vec<String> {
    CAPTURE.with_borrow_mut(|lines| *lines = Some(Vec::new()));
    f();
    CAPTURE.with_borrow_mut(|lines| lines.take().expect("the test log capture is still active"))
}

pub fn line(message: Arguments<'_>) {
    #[cfg(any(test, feature = "test-support"))]
    CAPTURE.with_borrow_mut(|lines| {
        if let Some(lines) = lines {
            lines.push(message.to_string());
        }
    });
    match SINK.get() {
        Some(sink) => sink(message),
        None => eprintln!("{message}"),
    }
}

#[cfg(test)]
#[path = "../tests/unit/log/tests.rs"]
mod tests;
