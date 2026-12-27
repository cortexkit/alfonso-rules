//! What a chat's calls are worded from in a test: the `summary` of each view that
//! the calls name, by pin, and each call's record, or its start record while it has
//! none, by the call's key. An app takes them from the chat's list and from the
//! views it holds.

use std::collections::BTreeMap;

use crate::tool_display;
use crate::transcript::CallFacts;
use serde_json::Value;

/// What the shared chat library words calls from ([`super::tools::summarised`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HeldFacts {
    /// Each served view's `summary`, by pin. A view that serves none is not
    /// here.
    pub summaries: BTreeMap<String, Value>,
    /// Each call's final record, by its key.
    pub records: BTreeMap<String, Value>,
    /// Each running call's start record, by its key, while it has no final
    /// record.
    pub starts: BTreeMap<String, Value>,
}

impl HeldFacts {
    /// Takes each record and start record a recorded answer serves. A final record stands for good and puts its call's start
    /// record away; a start record is taken only while its call has no
    /// final record. Returns whether anything held changed.
    pub fn take_records(&mut self, records: &tool_display::Records) -> bool {
        let mut changed = false;
        for (call, record) in &records.calls.values {
            if let Some(record) = &record.record
                && self.records.get(call) != Some(record)
            {
                self.records.insert(call.clone(), record.clone());
                changed = true;
            }
            if record.record.is_some() {
                changed |= self.starts.remove(call).is_some();
            }
        }
        for (call, start) in &records.starts {
            if !self.records.contains_key(call) && self.starts.get(call) != Some(start) {
                self.starts.insert(call.clone(), start.clone());
                changed = true;
            }
        }
        changed
    }
}

impl CallFacts for HeldFacts {
    fn summary(&self, pin: &str) -> Option<&Value> {
        self.summaries.get(pin)
    }

    fn record(&self, call_key: &str) -> Option<&Value> {
        self.records.get(call_key)
    }

    fn start(&self, call_key: &str) -> Option<&Value> {
        self.starts.get(call_key)
    }
}
