//! The reasons that a computer gives with a refusal, as it wrote them.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Why a computer has refused something: the `causes` in the `detail` of its answer, as JSON.
///
/// The outbox decides nothing by them and doesn't look inside. They are kept with the refusal that they came with, and only for as long as
/// that one is the last word on the message. `outbox-words` says them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Causes(Box<str>);

/// They come from outside and are stored with each write of the message. The eight causes that a computer may name have room in this.
const LONGEST: usize = 4_096;

impl Causes {
    /// Those in this `detail`. `None` when there are none, and when they are something else than a short list: half of it could say
    /// something wrong.
    pub(crate) fn of(detail: &Map<String, Value>) -> Option<Self> {
        let list = detail.get("causes")?;
        let is_list = |list: &Vec<Value>| !list.is_empty() && list.iter().all(Value::is_object);
        if !list.as_array().is_some_and(is_list) {
            return None;
        }
        let json = list.to_string();
        (json.len() <= LONGEST).then(|| Self(json.into()))
    }

    /// The list as JSON.
    pub fn json(&self) -> &str {
        &self.0
    }
}
