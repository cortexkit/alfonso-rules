//! Text that stays out of every log, and names that strangers have chosen.

use std::{fmt, ops::Deref};

use sentences::{Filling, Of, outside_up_to};

/// A name, an id of a saved key or a code. Its `Debug` says only how long it is, so everything that holds one can be logged.
#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Private(String);

impl Private {
    /// The text as it came.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<T: Into<String>> From<T> for Private {
    fn from(text: T) -> Self {
        Self(text.into())
    }
}

impl Deref for Private {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Private {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Private({} bytes)", self.0.len())
    }
}

/// How many characters of a stranger's name are shown.
const LONGEST: usize = 64;

/// A name or a handle from a service. Strangers choose these themselves.
///
/// It keeps the text as it came beside the one that is shown, because “Allow” has to send the name that the service knows. Otherwise it could
/// never allow somebody whose name has a character that isn't shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    raw: Private,
    shown: Option<Private>,
}

impl Name {
    pub(crate) fn new(raw: &str) -> Self {
        // `outside_up_to` puts marks of direction around letters from right to left. The sentence sets its own, so they'd stand there twice.
        let shown = outside_up_to(raw, LONGEST)
            .map(|text| text.replace(['\u{2068}', '\u{2069}'], ""))
            .filter(|text| !text.is_empty());
        Self {
            raw: raw.into(),
            shown: shown.map(Private::from),
        }
    }

    /// On one line, without anything invisible, and at most 64 characters. `None` if nothing of it can be seen.
    #[must_use]
    pub fn shown(&self) -> Option<&str> {
        self.shown.as_deref()
    }

    pub(crate) fn raw(&self) -> &str {
        &self.raw
    }

    pub(crate) fn filling(&self) -> Option<Filling> {
        Filling::name(self.shown()?, Of::Other, None)
    }

    /// With exactly one “@” in front, whether the service sends it or not.
    pub(crate) fn handle(&self) -> Option<Filling> {
        let bare = self.shown()?.trim_start_matches('@').trim_start();
        if bare.is_empty() {
            return None;
        }
        Filling::name(&format!("@{bare}"), Of::Other, None)
    }
}
