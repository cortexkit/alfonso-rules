//! The wire description of an input. Only the caller ever sees or seals its value.

use std::fmt;

use serde::Serialize;

use crate::{CardText, Field, FieldState, Version, hidden, raw::Object};

const SUITE: &str = "X25519-HKDF-SHA256/HKDF-SHA256/ChaCha20-Poly1305";

/// What the caller needs to seal the editor's value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToSeal {
    /// Which editor the reply to this request must name.
    pub version: Version,
    /// The public key of the program that filed the card.
    pub public_key: [u8; 32],
    /// The canonical context to pass to HPKE.
    pub info: Vec<u8>,
    /// The largest UTF-8 byte count that the card takes.
    pub max_bytes: usize,
}

/// The envelope returned by the sealer. Its two members are canonical unpadded base64url.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct Sealed {
    /// The encapsulated public key.
    pub enc: String,
    /// The encrypted text and authentication tag.
    pub ciphertext: String,
}

impl fmt::Debug for Sealed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sealed(..)")
    }
}

impl Sealed {
    pub(crate) fn fits(&self, bytes: usize) -> bool {
        base64url(&self.enc, 32).is_some()
            && bytes
                .checked_add(16)
                .is_some_and(|size| base64url(&self.ciphertext, size).is_some())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Definition {
    pub id: String,
    label: CardText,
    max_bytes: usize,
    key: [u8; 32],
}

impl Definition {
    pub fn read(raw: &serde_json::value::RawValue) -> Option<Self> {
        let mut field = Object::read(raw)?;
        if field.names().count() != 5 || field.need::<String>("kind")? != "sealed_text" {
            return None;
        }
        let visible = |text: String| {
            (!hidden::is_blank(&text) && hidden::is_faithful(&text, false)).then_some(text)
        };
        let id = visible(field.need("id")?)?;
        let label = CardText::card(
            visible(field.need("label")?)?,
            format!("inputs/{}/label", crate::page::segment(&id)),
        );
        let max_bytes = field.need("max_bytes")?;
        if !(1..=4096).contains(&max_bytes) {
            return None;
        }
        let key = field.inner("hpke", |hpke| {
            if hpke.names().count() != 2 || hpke.need::<String>("suite")? != SUITE {
                return None;
            }
            base64url(&hpke.need::<String>("public_key")?, 32)?
                .try_into()
                .ok()
        })?;
        Some(Self {
            id,
            label,
            max_bytes,
            key,
        })
    }

    pub fn state(&self, bytes: usize) -> FieldState {
        if bytes == 0 {
            FieldState::Empty
        } else if bytes <= self.max_bytes {
            FieldState::Ready
        } else {
            FieldState::TooLong
        }
    }

    pub fn shown(
        &self,
        version: Version,
        state: FieldState,
        cleared: bool,
        requester: Option<&str>,
    ) -> Field {
        Field {
            version,
            label: self.label.clone(),
            requester: requester.map(|name| CardText::as_written(name.to_owned())),
            max_bytes: self.max_bytes,
            state,
            cleared,
        }
    }

    pub fn request(&self, card: &str, round: u64, version: Version) -> Option<ToSeal> {
        // The members are in canonical JSON order and their values are strings and an integer.
        #[derive(Serialize)]
        struct Info<'a> {
            card: &'a str,
            field: &'a str,
            round: u64,
            v: &'static str,
        }
        let info = serde_json::to_vec(&Info {
            card,
            field: &self.id,
            round,
            v: "ck-sealed-text/v1",
        })
        .ok()?;
        Some(ToSeal {
            version,
            public_key: self.key,
            info,
            max_bytes: self.max_bytes,
        })
    }
}

fn base64url(text: &str, bytes: usize) -> Option<Vec<u8>> {
    if text.len() != bytes.checked_mul(8)?.div_ceil(6) {
        return None;
    }
    let mut out = Vec::with_capacity(bytes);
    let mut tail = 0u16;
    let mut bits = 0;
    for ch in text.bytes() {
        let digit = match ch {
            b'A'..=b'Z' => ch - b'A',
            b'a'..=b'z' => ch - b'a' + 26,
            b'0'..=b'9' => ch - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            _ => return None,
        };
        tail = (tail << 6) | u16::from(digit);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((tail >> bits) as u8);
            tail &= (1 << bits) - 1;
        }
    }
    (tail == 0).then_some(out)
}
