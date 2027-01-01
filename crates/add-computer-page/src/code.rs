//! The code of the new computer, which is a secret from the moment it's typed or scanned.

use std::{
    fmt,
    hash::{DefaultHasher, Hash as _, Hasher as _},
};

use zeroize::Zeroizing;

/// What stands before the four digits in the code that a camera reads.
const ADDRESS: &str = "https://cortexkit.io/add#";

/// Something that the person typed or the camera read. Nothing gives it back, and its `Debug` shows nothing. Its memory
/// is wiped when it goes away.
pub struct Secret(Zeroizing<String>);

impl<T: Into<String>> From<T> for Secret {
    fn from(text: T) -> Self {
        Self(Zeroizing::new(text.into()))
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret")
    }
}

/// What stands before the code by which a phone is paired with a computer that has Alfonso already.
const PAIRING: &str = "ckpair:";

/// The code of a computer on which somebody has chosen “Add a phone”. It isn't for this page, but for the app's own pairing, which has existed
/// before. Its `Debug` shows nothing, and its memory is wiped when it goes away.
#[derive(PartialEq, Eq)]
pub struct PairingCode(Zeroizing<String>);

impl PairingCode {
    /// The whole code, only for the app's own pairing. Nobody has checked more than how it begins.
    pub fn into_pairing(self) -> Zeroizing<String> {
        self.0
    }
}

impl fmt::Debug for PairingCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PairingCode")
    }
}

pub(crate) fn of_a_pairing(text: &Secret) -> Option<PairingCode> {
    let text = text.0.trim();
    is_of_a_pairing(text).then(|| PairingCode(Zeroizing::new(text.to_owned())))
}

fn is_of_a_pairing(text: &str) -> bool {
    text.strip_prefix(PAIRING)
        .is_some_and(|rest| !rest.is_empty())
}

/// The four digits by which the account's service finds the new computer's request. Only these go to the service.
#[derive(PartialEq, Eq)]
pub struct Find(Zeroizing<String>);

impl Find {
    /// The four digits, for the request to the service.
    pub fn digits(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Find {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Find")
    }
}

/// A whole code on its way to the exchange. There's one of it for each input of the person: it can't be copied, and the crate has nothing
/// left of it once it's handed out. Its memory is wiped when it goes away.
#[derive(PartialEq, Eq)]
pub struct Code {
    text: Zeroizing<String>,
    scanned: bool,
}

impl Code {
    /// Takes the code out, only for the exchange: the twelve digits without spaces, or the whole address that the camera read.
    /// What comes out is wiped when it goes away, so hand on a reference to it and no copy.
    pub fn into_exchange(self) -> Zeroizing<String> {
        self.text
    }

    /// Whether the camera read it. Otherwise it was typed.
    pub fn is_scanned(&self) -> bool {
        self.scanned
    }

    pub(crate) fn find(&self) -> Find {
        let digits = if self.scanned {
            self.text.strip_prefix(ADDRESS).unwrap_or_default()
        } else {
            self.text.as_str()
        };
        // Room for all of it from the start: a text that grows leaves its beginning behind.
        let mut find = Zeroizing::new(String::with_capacity(4));
        find.extend(digits.chars().take(4));
        Find(find)
    }

    /// The digits of a typed code could be found out from its trace, so it has none.
    pub(crate) fn trace(&self) -> Option<Trace> {
        self.scanned.then(|| {
            let mut hasher = DefaultHasher::new();
            self.text.as_str().hash(&mut hasher);
            Trace(hasher.finish())
        })
    }
}

/// By what a scanned code that still lies before the camera is known again after it was used up. The 32 random bytes in it can't be found out
/// from that.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Trace(u64);

impl fmt::Debug for Trace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Trace")
    }
}

impl fmt::Debug for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Code")
    }
}

/// Why something that the camera read isn't a code that can be used here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Foreign {
    /// It's one of ours in a form that this version doesn't know.
    Newer,
    /// It leads somewhere else.
    OtherUse,
    /// It's just a text.
    NoCode,
}

pub(crate) fn scanned(text: Secret) -> Result<Code, Foreign> {
    let text = text.0;
    let Some(rest) = text.strip_prefix(ADDRESS) else {
        let is_address = text.split_once(':').is_some_and(|(scheme, _)| {
            !scheme.is_empty()
                && scheme
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
        });
        return Err(if is_address {
            Foreign::OtherUse
        } else {
            Foreign::NoCode
        });
    };
    let is_ours = rest.split_once('.').is_some_and(|(find, secret)| {
        find.len() == 4
            && find.bytes().all(|b| b.is_ascii_digit())
            && secret.len() == 43
            && secret
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            // 43 signs have two bits more than 32 bytes, and those are zero.
            && secret.ends_with(|last| "AEIMQUYcgkosw048".contains(last))
    });
    if is_ours {
        Ok(Code {
            text,
            scanned: true,
        })
    } else {
        Err(Foreign::Newer)
    }
}

pub(crate) fn typed_code(text: &Secret) -> Option<Code> {
    twelve(&text.0).map(|text| Code {
        text,
        scanned: false,
    })
}

/// What stands in the field while the person types. It has the digits, so it isn't kept or logged, and its `Debug` shows none of them.
#[derive(Clone, PartialEq, Eq)]
pub struct Typed {
    /// Whether “Continue” can be pressed: there are exactly twelve digits, with nothing but spaces and hyphens between them, or it's the
    /// pasted code of a computer that has Alfonso already.
    pub can_continue: bool,
    /// The digits in groups of four, as the new computer shows them. A text with anything else in it stays as it is.
    pub in_groups: String,
}

impl fmt::Debug for Typed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Typed")
            .field("can_continue", &self.can_continue)
            .finish_non_exhaustive()
    }
}

/// Says how the text in the field looks, and whether it's a whole code. It keeps nothing. Call it for every change, also for a pasted text.
pub fn typed(text: &str) -> Typed {
    let Some(digits) = only_digits(text) else {
        return Typed {
            can_continue: is_of_a_pairing(text.trim()),
            in_groups: text.to_owned(),
        };
    };
    let mut in_groups = String::with_capacity(digits.len() * 2);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && at % 4 == 0 {
            in_groups.push(' ');
        }
        in_groups.push(digit);
    }
    Typed {
        can_continue: digits.len() == 12,
        in_groups,
    }
}

fn twelve(text: &str) -> Option<Zeroizing<String>> {
    only_digits(text).filter(|digits| digits.len() == 12)
}

/// The text without spaces and hyphens, or nothing if something else than digits is left.
fn only_digits(text: &str) -> Option<Zeroizing<String>> {
    let signs = text
        .chars()
        // Some keyboards and web pages put another hyphen in place of the usual one.
        .filter(|sign| !sign.is_whitespace() && !matches!(sign, '-' | '\u{2010}'..='\u{2013}'));
    let mut left = Zeroizing::new(String::with_capacity(text.len()));
    left.extend(signs);
    left.bytes().all(|b| b.is_ascii_digit()).then_some(left)
}
