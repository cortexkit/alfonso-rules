//! What a package is known by, and how two of its versions compare.

use std::{cmp::Ordering, sync::Arc};

use serde::{Deserialize, Serialize};

use crate::words::is_exact;

/// What a package is known by: its kind and its exact name. Two packages can have the same title, and one name can stand for
/// two kinds, so nothing else ever finds one.
///
/// The texts are shared, so a copy costs nothing worth counting.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PackageId {
    /// The kind as the registry writes it, such as `memory-profile`.
    pub kind: Arc<str>,
    /// The name, for example `@cortexkit/flow-board-tidy`.
    pub name: Arc<str>,
}

/// What kind of thing a package is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A plugin.
    Plugin,
    /// A skill.
    Skill,
    /// A flow.
    Flow,
    /// A persona.
    Persona,
    /// A memory pack.
    MemoryPack,
    /// An ability.
    Ability,
    /// A kind that this version of the app doesn't know. It stands in the whole list only.
    Other,
}

/// The scope of CortexKit's own packages. It decides only whether the scope stands beside a title. Whether a package really is
/// CortexKit's, the registry alone says.
pub(crate) const OWN_SCOPE: &str = "@cortexkit";

impl PackageId {
    /// The kind.
    pub fn kind(&self) -> Kind {
        match &*self.kind {
            "plugin" => Kind::Plugin,
            "skill" => Kind::Skill,
            "flow" => Kind::Flow,
            "persona" => Kind::Persona,
            "memory-profile" => Kind::MemoryPack,
            "ability" => Kind::Ability,
            _ => Kind::Other,
        }
    }

    /// The publisher's part of the name, with its `@`. `None` for a name without one, such as that of a skill from GitHub.
    pub fn scope(&self) -> Option<&str> {
        let (scope, _) = self.name.split_once('/')?;
        (scope.len() > 1 && scope.starts_with('@')).then_some(scope)
    }

    /// Whether a registry can have a package of this name, so that a computer can be asked for it.
    pub(crate) fn is_from_a_registry(&self) -> bool {
        is_registry_name(&self.name)
    }
}

fn is_registry_name(name: &str) -> bool {
    let is_part = |part: &str| {
        !part.is_empty()
            && (part.bytes()).all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    };
    let parts = (name.strip_prefix('@')).and_then(|name| name.split_once('/'));
    parts.is_some_and(|(scope, name)| is_part(scope) && is_part(name))
}

/// One version of a package, as a computer names both in a single text, such as `@cortexkit/flow@2.0.0`. Its kind isn't said, so
/// this can't find a package for certain: two kinds can have the same name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct NameAndVersion {
    pub name: Arc<str>,
    pub version: Arc<str>,
}

impl NameAndVersion {
    /// The last `@` divides the two, because a scope begins with one.
    pub(crate) fn read(text: &str) -> Option<Self> {
        let (name, version) = text.rsplit_once('@')?;
        (is_exact(name) && is_exact(version)).then(|| Self {
            name: name.into(),
            version: version.into(),
        })
    }

    /// Whether a registry can have a package of this name in this version.
    pub(crate) fn is_from_a_registry(&self) -> bool {
        is_registry_name(&self.name) && Version::read(&self.version).is_some()
    }
}

/// The largest number that every program can hold exactly, also one that is written in JavaScript.
const LARGEST: u64 = 9_007_199_254_740_991;

/// A version by the rules of Semantic Versioning, without build metadata. The registries take no other.
#[derive(Clone, Copy, Debug)]
pub struct Version<'a> {
    core: [u64; 3],
    /// What stands behind the first hyphen. Such a version comes before the finished one.
    early: Option<&'a str>,
}

fn is_number(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

fn has_leading_zero(text: &str) -> bool {
    text.len() > 1 && text.starts_with('0')
}

impl<'a> Version<'a> {
    /// `None` if it isn't one. Then nobody can say which of two is newer.
    pub fn read(text: &'a str) -> Option<Self> {
        let (core, early) = match text.split_once('-') {
            Some((core, early)) => (core, Some(early)),
            None => (text, None),
        };
        let number = |part: &str| {
            let is_fine = is_number(part) && !has_leading_zero(part);
            let number: u64 = part.parse().ok().filter(|_| is_fine)?;
            (number <= LARGEST).then_some(number)
        };
        let mut parts = core.split('.').map(number);
        let core = [parts.next()??, parts.next()??, parts.next()??];
        let is_word = |part: &str| {
            !part.is_empty()
                && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                && !(is_number(part) && has_leading_zero(part))
        };
        let is_fine =
            parts.next().is_none() && early.is_none_or(|early| early.split('.').all(is_word));
        is_fine.then_some(Self { core, early })
    }

    /// Strict ordering for both installed packages and the publisher’s version history.
    pub fn is_newer_than(&self, other: &Self) -> bool {
        self.order(other) == Ordering::Greater
    }

    fn order(&self, other: &Self) -> Ordering {
        self.core
            .cmp(&other.core)
            .then_with(|| match (self.early, other.early) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(one), Some(other)) => order_early(one, other),
            })
    }
}

fn order_early(one: &str, other: &str) -> Ordering {
    let mut others = other.split('.');
    for one in one.split('.') {
        let Some(other) = others.next() else {
            return Ordering::Greater;
        };
        let order = match (is_number(one), is_number(other)) {
            // Without leading zeros the longer number is the larger one, however long it is.
            (true, true) => one.len().cmp(&other.len()).then_with(|| one.cmp(other)),
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => one.cmp(other),
        };
        if order != Ordering::Equal {
            return order;
        }
    }
    match others.next() {
        Some(_) => Ordering::Less,
        None => Ordering::Equal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_stand_in_the_order_of_semantic_versioning() {
        let all = [
            "0.9.9",
            "1.0.0-1",
            "1.0.0-2",
            "1.0.0-99999999999999999999999",
            "1.0.0-100000000000000000000000",
            "1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-alpha.beta",
            "1.0.0-beta",
            "1.0.0",
            "1.0.10",
            "1.2.0",
            "10.0.0",
        ];
        for (at, one) in all.iter().enumerate() {
            for (other_at, other) in all.iter().enumerate() {
                let versions = [one, other].map(|text| Version::read(text).expect("a version"));
                assert_eq!(
                    versions[0].is_newer_than(&versions[1]),
                    at > other_at,
                    "{one} {other}"
                );
            }
        }
    }

    #[test]
    fn nothing_else_is_a_version() {
        for text in [
            "",
            "1",
            "1.0",
            "1.0.0.0",
            "01.0.0",
            "1.0.0-",
            "1.0.0-01",
            "1.0.0-a..b",
            "1.0.0+7",
            "v1.0.0",
            "1.0.x",
            " 1.0.0",
            "1.0.9007199254740992",
            "0123456789abcdef0123456789abcdef01234567",
        ] {
            assert!(Version::read(text).is_none(), "{text}");
        }
    }

    #[test]
    fn only_a_name_with_a_scope_can_be_asked_for() {
        let is_one = |name: &str| {
            let id = PackageId {
                kind: "skill".into(),
                name: name.into(),
            };
            id.is_from_a_registry()
        };
        assert!(is_one("@example/skill-Mail_1.2"));
        for name in [
            "github:example/skills#mail",
            "@example/",
            "@/mail",
            "example/mail",
            "@example/a/b",
            "@exämple/mail",
        ] {
            assert!(!is_one(name), "{name}");
        }
    }
}
