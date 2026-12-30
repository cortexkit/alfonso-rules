use std::sync::Arc;

use crate::ComputerKey;

/// The account's list, reduced to vault id and display name.
pub type AccountMembers = Arc<[(Arc<str>, Arc<str>)]>;

/// A fleet member, which need not be paired with this phone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemberComputer {
    /// The vault's `fed-computer:` id, also used to distinguish unnamed computers.
    pub id: Arc<str>,
    /// The paired computer, when there is one.
    pub paired: Option<ComputerKey>,
    /// Its name from the pairing or the account, when known.
    pub name: Option<Arc<str>>,
}

impl MemberComputer {
    /// Prefer the pairing's name and keep the vault id if neither source has a name.
    pub fn resolve(
        id: Arc<str>,
        pairing: Option<(ComputerKey, Arc<str>)>,
        account: &AccountMembers,
    ) -> Self {
        let (paired, name) = match pairing {
            Some((key, name)) => (Some(key), Some(name)),
            None => {
                let name = account.iter().find(|(member, _)| *member == id);
                (None, name.map(|(_, name)| name.clone()))
            }
        };
        Self { id, paired, name }
    }
}
