//! A version as a computer says it, and how two of them compare.

use std::cmp::Ordering;

use phone_catalog::PackageVersion;
use sentences::outside;

/// A version in two forms: as it may be shown, and as it can be compared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Version {
    shown: String,
    /// Without its build metadata, which doesn't count in a comparison. `None` if it isn't a version by the rules of Semantic Versioning.
    compared: Option<String>,
}

impl Version {
    /// `None` if nothing of the text can be seen.
    pub(crate) fn read(text: &str) -> Option<Self> {
        let shown = outside(text)?;
        let (version, build) = match text.split_once('+') {
            Some((version, build)) => (version, Some(build)),
            None => (text, None),
        };
        let is_fine = PackageVersion::read(version).is_some() && build.is_none_or(is_build);
        Some(Self {
            shown,
            compared: is_fine.then(|| version.to_owned()),
        })
    }

    pub(crate) fn shown(&self) -> &str {
        &self.shown
    }

    pub(crate) fn can_be_compared(&self) -> bool {
        self.compared.is_some()
    }

    /// `None` if one of the two isn't a version that can be compared.
    pub(crate) fn order(&self, other: &Self) -> Option<Ordering> {
        let one = PackageVersion::read(self.compared.as_deref()?)?;
        let other = PackageVersion::read(other.compared.as_deref()?)?;
        Some(if one.is_newer_than(&other) {
            Ordering::Greater
        } else if other.is_newer_than(&one) {
            Ordering::Less
        } else {
            Ordering::Equal
        })
    }

    pub(crate) fn is_newer_than(&self, other: &Self) -> bool {
        self.order(other) == Some(Ordering::Greater)
    }

    /// Whether both are the same version, also where the text isn't one that can be compared.
    pub(crate) fn is_same_as(&self, other: &Self) -> bool {
        self.shown == other.shown || self.order(other) == Some(Ordering::Equal)
    }
}

fn is_build(text: &str) -> bool {
    text.split('.').all(|part| {
        !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(text: &str) -> Version {
        Version::read(text).expect("something that can be seen")
    }

    #[test]
    fn versions_stand_in_their_order() {
        let all = [
            "0.4.9",
            "0.4.302",
            "1.0.0-alpha.9",
            "1.0.0-alpha.12",
            "1.0.0-beta.1",
            "1.0.0",
        ];
        for (at, one) in all.iter().enumerate() {
            for (other_at, other) in all.iter().enumerate() {
                let order = version(one).order(&version(other));
                assert_eq!(order, Some(at.cmp(&other_at)), "{one} {other}");
            }
        }
    }

    #[test]
    fn build_metadata_doesnt_count() {
        let (one, other) = (version("1.0.0+7"), version("1.0.0+mac.8-a"));
        assert_eq!(one.order(&other), Some(Ordering::Equal));
        assert!(one.is_same_as(&version("1.0.0")));
        assert!(version("1.0.1").is_newer_than(&one));
        assert_eq!(one.shown(), "1.0.0+7");
    }

    #[test]
    fn what_isnt_a_version_is_never_older_or_newer() {
        for text in [
            "yesterday",
            "1.0",
            "v1.0.0",
            "1.0.0+",
            "1.0.0+a..b",
            "1.0.0+ü",
            "1.0.0\u{200b}",
        ] {
            assert!(!version(text).can_be_compared(), "{text}");
            assert_eq!(version(text).order(&version("1.0.0")), None);
            assert!(version(text).is_same_as(&version(text)));
        }
        assert!(Version::read("").is_none());
        assert!(Version::read("\u{202e}\u{200b} ").is_none());
    }
}
