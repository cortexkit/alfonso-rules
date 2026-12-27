//! What the words of a call in a stretch's line are made from: the view that
//! the tool's maker serves, which the app has, and the call's own records,
//! which its entry carries.

use std::collections::HashMap;
use std::sync::Arc;

use occipital_chat_list::{Entry, Held};
use serde_json::Value;

use super::super::thing::{Outside, record, start};
use super::Seen;
use crate::transcript::CallFacts;

pub(super) struct Facts<'a> {
    held: &'a Held,
    outside: &'a dyn Outside,
    /// The entry of each call, by the call's key.
    calls: &'a HashMap<String, Arc<str>>,
}

impl<'a> Facts<'a> {
    pub fn new(seen: Seen<'a>, calls: &'a HashMap<String, Arc<str>>) -> Self {
        Self {
            held: seen.held,
            outside: seen.outside,
            calls,
        }
    }

    fn entry(&self, call: &str) -> Option<&Entry> {
        self.held.entry(self.calls.get(call)?)
    }
}

impl CallFacts for Facts<'_> {
    fn summary(&self, pin: &str) -> Option<&Value> {
        self.outside.summary(pin)
    }

    fn record(&self, call: &str) -> Option<&Value> {
        record(self.entry(call)?)
    }

    fn start(&self, call: &str) -> Option<&Value> {
        start(self.entry(call)?)
    }
}
