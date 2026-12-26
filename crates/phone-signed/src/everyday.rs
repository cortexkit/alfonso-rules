//! Which permissions are everyday ones. For those a tap can be enough, and the phone's second key signs them without asking the person.

use cingulate_grant::GrantPayload;

/// Whether this is an everyday permission. **The computer's word that a tap is enough counts only together with this one.**
///
/// The list is that of the shared library, so that whoever signs with a tap and whoever takes such a signature mean the same by it: to use a
/// plugin, an account that is connected through one, or the browser on a website, a domain, or all public websites.
pub(crate) fn is_everyday(payload: &GrantPayload) -> bool {
    cingulate_grant::everyday(payload)
}
