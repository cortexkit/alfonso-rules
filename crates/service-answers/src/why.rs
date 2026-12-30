//! The reasons that a computer gives beside a refusal, unread.

use std::{borrow::Cow, fmt, sync::Arc};

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use serde_json::{Value, value::RawValue};

use crate::answer::Fields;

/// Why a computer has refused something, or couldn't read it: its member `causes`, as JSON.
///
/// Nobody who carries it looks inside. An app puts it into words beside the sentence about the same thing, with the crate `cause-words`.
/// **It explains and never decides:** what is allowed, offered or tried again depends on the code of the answer alone.
///
/// It's always a list of at least one object, and at most [`MOST`](Self::MOST) bytes long. Anything else is no reason at all, because
/// half of one could say something wrong. A copy shares the text. Two are equal if their bytes are.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Why(Arc<str>);

impl Why {
    /// How long a reason can be, in bytes. It comes from outside, and some are written to the disk.
    pub const MOST: usize = 16 * 1024;

    /// The reason in the `detail` of a refusal, from the bytes of that object. It stays exactly as the computer wrote it.
    pub fn of_detail(detail: &[u8]) -> Option<Self> {
        let members: Fields<'_> = serde_json::from_slice(detail).ok()?;
        Self::of_json(members.one("causes")?.get())
    }

    /// The reason from the JSON text of the member `causes` itself. It stays exactly as the computer wrote it.
    pub fn of_json(causes: &str) -> Option<Self> {
        let causes = causes.trim();
        if causes.len() > Self::MOST {
            return None;
        }
        let list: Vec<&RawValue> = serde_json::from_str(causes).ok()?;
        let is_list = !list.is_empty() && list.iter().all(|one| one.get().starts_with('{'));
        is_list.then(|| Self(causes.into()))
    }

    /// The reason from the member `causes` of an answer that was parsed already. It's written anew, without spaces.
    pub fn of_value(causes: &Value) -> Option<Self> {
        let list = causes.as_array()?;
        if list.is_empty() || !list.iter().all(Value::is_object) {
            return None;
        }
        let json = causes.to_string();
        (json.len() <= Self::MOST).then(|| Self(json.into()))
    }

    /// The list as JSON.
    pub fn json(&self) -> &str {
        &self.0
    }
}

/// Only the size: a reason can name a person, an account or a file.
impl fmt::Debug for Why {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "Why({} bytes)", self.0.len())
    }
}

/// As a text with the JSON in it, so that the bytes come back as they were.
impl Serialize for Why {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_str(&self.0)
    }
}

/// What was stored is checked like what comes from a computer. The error quotes nothing.
impl<'de> Deserialize<'de> for Why {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let text = Cow::<str>::deserialize(from).map_err(|_| D::Error::custom("not a text"))?;
        Self::of_json(&text).ok_or_else(|| D::Error::custom("not a list of reasons"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_reason_keeps_the_bytes_that_came() {
        let causes =
            "[ {\"group\":\"disk\", \"code\" : \"disk_full\",\n \"values\":{\"n\":1.50}} ]";
        let detail = format!("{{\"other\": [1], \"causes\": {causes} }}");
        let why = Why::of_detail(detail.as_bytes()).unwrap();
        assert_eq!(why.json(), causes);
        assert_eq!(Why::of_json(causes), Some(why.clone()));

        let stored = serde_json::to_string(&why).unwrap();
        let restored: Why = serde_json::from_str(&stored).unwrap();
        assert_eq!(restored.json(), causes);
    }

    #[test]
    fn a_parsed_reason_is_written_without_spaces_and_in_the_order_that_came() {
        let value: Value =
            serde_json::from_str("[ {\"group\": \"disk\", \"code\": \"disk_full\"} ]").unwrap();
        let why = Why::of_value(&value).unwrap();
        assert_eq!(why.json(), r#"[{"group":"disk","code":"disk_full"}]"#);
    }

    #[test]
    fn anything_but_a_list_of_objects_is_no_reason() {
        for causes in [
            json!([]),
            json!({}),
            json!(null),
            json!("disk_full"),
            json!(["disk_full"]),
            json!([{"code": "disk_full"}, null]),
            json!([{"code": "disk_full"}, [{}]]),
        ] {
            let text = causes.to_string();
            let detail = json!({"causes": causes}).to_string();
            let stored = serde_json::to_string(&text).unwrap();
            assert_eq!(Why::of_value(&causes), None, "{text}");
            assert_eq!(Why::of_json(&text), None, "{text}");
            assert_eq!(Why::of_detail(detail.as_bytes()), None, "{text}");
            assert!(serde_json::from_str::<Why>(&stored).is_err(), "{text}");
        }
        for detail in [
            "",
            "null",
            "[]",
            "{}",
            r#"{"causes":[{"code":"a"}"#,
            // Nobody can say which of the two counts.
            r#"{"causes":[{"code":"a"}],"causes":[{"code":"b"}]}"#,
        ] {
            assert_eq!(Why::of_detail(detail.as_bytes()), None, "{detail}");
        }
        assert_eq!(Why::of_detail(b"{\"causes\":[{\"code\":\"\xff\"}]}"), None);
        assert_eq!(Why::of_json("[{}] []"), None);
        assert!(serde_json::from_str::<Why>("7").is_err());
    }

    #[test]
    fn a_reason_has_at_most_sixteen_kibibytes() {
        let frame = r#"[{"code":""}]"#.len();
        let of_size = |size: usize| json!([{"code": "a".repeat(size - frame)}]);
        let (fits, too_large) = (of_size(16_384), of_size(16_385));
        assert_eq!(fits.to_string().len(), 16_384);
        assert!(Why::of_value(&fits).is_some());
        assert!(Why::of_json(&fits.to_string()).is_some());
        assert_eq!(Why::of_value(&too_large), None);
        assert_eq!(Why::of_json(&too_large.to_string()), None);
        let stored = serde_json::to_string(&too_large.to_string()).unwrap();
        assert!(serde_json::from_str::<Why>(&stored).is_err());
    }

    #[test]
    fn neither_a_reason_nor_the_error_about_one_quotes_it() {
        let causes = r#"[{"code":"secret_name"}]"#;
        let why = Why::of_json(causes).unwrap();
        assert_eq!(format!("{why:?}"), "Why(24 bytes)");
        let stored = serde_json::to_string("secret_name").unwrap();
        let error = serde_json::from_str::<Why>(&stored).unwrap_err();
        assert!(!error.to_string().contains("secret"), "{error}");
    }
}
