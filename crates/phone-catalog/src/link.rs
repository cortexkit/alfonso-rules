//! A link that leads from the catalog's website into the app, and the package that it names.

use std::sync::Arc;

use crate::names::PackageId;

/// What stands before the name. The website itself is on another host, because a phone's browser keeps links within one host to itself.
const ADDRESS: &str = "https://cortexkit.io/catalog/";

/// The longest scope and the longest name that the registry takes.
const SCOPE: usize = 39;
const NAME: usize = 64;

/// The package that a link names, such as `@cortexkit/plugin-notion` in `https://cortexkit.io/catalog/@cortexkit/plugin-notion`.
///
/// **A link only shows a page.** Anybody can make one, so it never installs, never asks for anything to be installed, and never covers a
/// question or a text that somebody is writing. Every other address is `None` and does nothing at all: one with a version, a query, an
/// anchor, a sign written as `%40`, a slash at its end, or a name that the registry would refuse.
#[must_use]
pub fn linked(address: &str) -> Option<Arc<str>> {
    let name = address.strip_prefix(ADDRESS)?;
    let (scope, package) = name.strip_prefix('@')?.split_once('/')?;
    (is_part(scope, SCOPE) && is_part(package, NAME)).then(|| name.into())
}

/// Words of small letters and digits with single hyphens between them, as the registry takes them.
fn is_part(part: &str, longest: usize) -> bool {
    part.len() <= longest
        && part.split('-').all(|word| {
            !word.is_empty() && (word.bytes()).all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// What is known of a package of which somebody has only the name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Named {
    /// It's in the public list, and [`Catalog::package`](crate::Catalog::package) has its page.
    Here(PackageId),
    /// It hasn't been found yet, and the list is being read.
    Reading,
    /// The whole list was read since the person has opened the catalog, and it isn't there.
    Missing,
    /// It wasn't found, but the list couldn't be read as a whole, so nobody can say that it isn't there. The person can send
    /// [`Event::TryAgain`](crate::Event::TryAgain).
    NotKnown,
}
