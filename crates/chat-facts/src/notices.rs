//! The notices that ride a chat's tool calls. A notice is a module's message to the
//! agent, such as a Magic Context reminder or Prefrontal's status line. A runner can
//! deliver one with the next tool result instead of as a message of its own.
//! Chat Views gives it with the call it rode, and with it the record that its
//! module's card is drawn from.

#[cfg(any(test, feature = "test-support"))]
use std::collections::HashMap;

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

const MAX_NOTICE_DATA: usize = 16 * 1024;

/// The attested sender, qualified view pin, and input for a module's notice.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct NoticeRecord {
    pub sender: String,
    pub view: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(deserialize_with = "notice_data")]
    pub data: Value,
}

impl NoticeRecord {
    /// Occipital qualifies each pin with its writer. A different writer's
    /// template must not receive this record's data.
    pub fn pin(&self) -> Option<&str> {
        (view_writer(&self.view)? == self.sender).then_some(&self.view)
    }
}

pub fn view_writer(pin: &str) -> Option<&str> {
    pin.strip_prefix("nv1:")?
        .split_once(':')
        .map(|(writer, _)| writer)
}

fn notice_data<'de, D: Deserializer<'de>>(d: D) -> Result<Value, D::Error> {
    use serde::de::Error as _;
    let data = Value::deserialize(d)?;
    let canonical = occipital_registry::canon::canonicalize(
        &serde_json::to_vec(&data).map_err(D::Error::custom)?,
    )
    .map_err(D::Error::custom)?;
    if !data.is_object() || canonical.len() > MAX_NOTICE_DATA {
        return Err(D::Error::custom(
            "notice data must be an object of at most 16 KiB",
        ));
    }
    Ok(data)
}

#[cfg(any(test, feature = "test-support"))]
fn riding_record<'de, D: Deserializer<'de>>(d: D) -> Result<Option<NoticeRecord>, D::Error> {
    Ok(
        Option::<Value>::deserialize(d)?.and_then(|record| match serde_json::from_value(record) {
            Ok(record) => Some(record),
            Err(error) => {
                crate::log_line!("riding notice record left out: {error}");
                None
            }
        }),
    )
}

/// A module's message to the agent, as a recorded reply with a chat's notices
/// has it. The tests of what a notice says and opens read those.
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Notice {
    /// What Prefrontal sent when this notice rode a tool result, when recorded.
    pub wake: Option<super::wake::WakeRecord>,
    #[serde(rename = "noticeRecord", default, deserialize_with = "riding_record")]
    pub notice_record: Option<NoticeRecord>,
    /// The sending module's id, as the daemon attested it.
    pub sender: String,
    pub text: String,
    /// How the runner delivered it, such as `tool_result`; none when the
    /// reader doesn't say.
    #[serde(rename = "deliveredAs")]
    pub delivered_as: Option<String>,
    /// The agent whose words it carries, as a peer's message that rode a
    /// call; none for the module's own notice.
    #[serde(rename = "speaksFor")]
    pub speaks_for: Option<super::transcript::SpeaksFor>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Location<'a> {
    Message(&'a str),
    Riding { call: &'a str, index: usize },
}

/// Whether the row at `location`, sent by `sender`, may show `record` as
/// its card. A row shows its own sender's card. It shows another module's
/// card only when its own wake record points to that module as the notice's
/// writer: Prefrontal delivers a module's notice as a wake, and the module's
/// card says more than the wake does. Occipital resolves the pointer's id
/// and serves the card without it, so the writer is all there is to check.
///
/// The card stands in for the whole wake where it is drawn. So a wake that
/// carries more than the one notice keeps no other module's card: its other
/// items would go unshown.
pub fn card_belongs_to_row(
    location: Location<'_>,
    sender: &str,
    wake: Option<&super::wake::WakeRecord>,
    record: &NoticeRecord,
) -> bool {
    if record.sender == sender {
        return true;
    }
    let pointed = wake.and_then(|wake| Some((wake, wake.notice_record.as_ref()?)));
    let writer = pointed.map(|(_, pointer)| pointer.writer.as_str());
    let only_notice =
        pointed.is_some_and(|(wake, _)| wake.items.len() <= 1 && wake.omitted_items.is_none());
    if writer == Some(record.sender.as_str()) && only_notice {
        return true;
    }
    crate::log_line!(
        "notice record for {location:?} left out: row sender {sender:?}, pointed writer {writer:?}, card sender {:?}, the wake holds only that notice: {only_notice}",
        record.sender
    );
    false
}

/// A notices reply's body, `{"result": {calls: {<call key>: [notice]}}}`,
/// in delivery order per call. A call no notice rode is left out.
#[cfg(any(test, feature = "test-support"))]
pub fn decode(body: &[u8]) -> Result<HashMap<String, Vec<Notice>>, String> {
    #[derive(Deserialize)]
    struct Calls {
        calls: HashMap<String, Vec<Notice>>,
    }
    let mut calls: Calls = super::decode(body).map_err(|error| error.to_string())?;
    for (call, notices) in &mut calls.calls {
        for (index, notice) in notices.iter_mut().enumerate() {
            notice.notice_record = notice.notice_record.take().filter(|record| {
                card_belongs_to_row(
                    Location::Riding { call, index },
                    &notice.sender,
                    notice.wake.as_ref(),
                    record,
                )
            });
        }
    }
    Ok(calls.calls)
}

#[cfg(test)]
#[path = "../tests/unit/notices/tests.rs"]
mod tests;
