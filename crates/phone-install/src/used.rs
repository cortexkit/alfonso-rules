//! Who uses a package that would be updated.

use crate::reading::{Reader, each_once};
use crate::review::{Package, Status};

/// The Fonsos that use the packages of an update.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsedBy {
    /// Those that the computer names.
    pub users: Vec<User>,
    /// How many there are in all.
    pub total: u64,
    /// Not all of them are named, and the page has to say so.
    pub is_cut: bool,
}

/// One use of a package.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct User {
    /// The Fonso's id. Two can have the same name.
    pub fonso: String,
    /// The package.
    pub package: String,
    /// What becomes of this use when the package goes: the computer's word.
    pub detach: String,
}

impl UsedBy {
    /// Reads it out of an update or a comparison, and says whether that one says that something was cut.
    pub(crate) fn read(row: &mut Reader<'_, '_>, packages: &[Package]) -> (Option<Self>, bool) {
        let is_cut = row.need::<bool>("truncated").unwrap_or_default();
        if !row.has("used_by") && !row.has("used_by_total") {
            return (None, is_cut);
        }
        let notes = row.notes;
        let users = row.list("used_by", |raw, place| {
            let mut row = Reader::of(raw, place, &["package", "owner", "user", "detach"], notes)?;
            let package = row.plain("package")?;
            let its = packages.iter().find(|its| its.name == package);
            let owner = row.label("owner")?;
            let is_its = its.is_some_and(|its| {
                its.kind.module() == Some(owner.as_str())
                    && matches!(its.status, Status::Updated { .. })
            });
            if !is_its {
                row.contradicts("owner");
            }
            let detach = row.label("detach")?;
            let mut user = row.inner("user", &["kind", "id"])?;
            let _ = user.word("kind", |word| (word == "agent").then_some(()), drop);
            Some(User {
                fonso: user.exact("id")?,
                package,
                detach,
            })
        });
        each_once(&users, &row.place("used_by"), notes);
        let total = row.need::<u64>("used_by_total").unwrap_or_default();
        let used_by = Self {
            is_cut: total > users.len() as u64,
            users,
            total,
        };
        if total < used_by.users.len() as u64 || used_by.is_cut && !is_cut {
            row.contradicts("used_by_total");
        }
        (Some(used_by), is_cut)
    }
}
