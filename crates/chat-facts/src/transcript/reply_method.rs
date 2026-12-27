use super::Role;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

/// How the assistant's step was meant to deliver its reply, as recorded by
/// the runner. An older runner may not have recorded a method.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ReplyMethod {
    #[default]
    Unknown,
    Text,
    Say,
}

impl ReplyMethod {
    pub(super) fn from_wire(method: Option<&str>) -> Self {
        match method {
            Some("text") => Self::Text,
            Some("say") => Self::Say,
            _ => Self::Unknown,
        }
    }

    pub(super) fn for_role(self, role: &Role) -> Self {
        if *role == Role::Assistant {
            self
        } else {
            Self::Unknown
        }
    }
}

impl<'de> Deserialize<'de> for ReplyMethod {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Self::from_wire(Value::deserialize(d)?.as_str()))
    }
}

#[cfg(test)]
#[path = "../../tests/unit/transcript/reply_method/tests.rs"]
mod tests;
