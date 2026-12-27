//! Paths as any computer writes them.
//!
//! A path on a card or in a tool's call can come from a Windows computer while
//! this one runs macOS. `std::path` knows only the rules of the system the app
//! runs on, so it can't take such a path apart. Nothing here looks at a disk.

/// What an absolute path starts from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Root {
    /// `/`
    Unix,
    /// `C:\` or `C:/`
    Drive,
    /// `\\server\share`
    Share,
}

/// Where `path` starts from; none for one that isn't absolute.
pub fn root(path: &str) -> Option<Root> {
    match path.as_bytes() {
        [b'/', ..] => Some(Root::Unix),
        [drive, b':', b'/' | b'\\', ..] if drive.is_ascii_alphabetic() => Some(Root::Drive),
        [b'\\', b'\\', ..] => {
            let mut parts = path[2..].split(['/', '\\']);
            let both = [parts.next(), parts.next()]
                .iter()
                .all(|part| part.is_some_and(|part| !part.is_empty()));
            both.then_some(Root::Share)
        }
        _ => None,
    }
}

/// What stands between the parts of `path`. A backslash is part of a name in a
/// path that starts with `/`, and a separator in any other: a relative path
/// doesn't say which system it is from, and names with a backslash are rare.
pub fn separators(path: &str) -> &'static [char] {
    match root(path) {
        Some(Root::Unix) => &['/'],
        _ => &['/', '\\'],
    }
}

/// The folder `path` is in and its last part, between its [`separators`]. The folder is none for a bare
/// name, and for a path that ends in a separator or is a root itself, which
/// is given back whole.
pub fn split(path: &str) -> (Option<&str>, &str) {
    let Some(at) = path.rfind(separators(path)) else {
        return (None, path);
    };
    let name = &path[at + 1..];
    // The separator of a root belongs to the folder: "/", "C:\".
    let folder = match &path[..at] {
        "" => &path[..=at],
        drive if drive.len() == 2 && root(path) == Some(Root::Drive) => &path[..=at],
        folder => folder,
    };
    // `\\server\share` is a root as `C:\` is, and has no folder above it.
    let share = path.starts_with("\\\\") && root(folder) != Some(Root::Share);
    if name.is_empty() || share {
        return (None, path);
    }
    (Some(folder), name)
}

/// The last part of `path`, as [`split`] gives it.
pub fn name(path: &str) -> &str {
    split(path).1
}

/// The parts of an absolute path after its root's own separators.
fn parts(path: &str) -> impl Iterator<Item = &str> {
    path.split(separators(path))
        .filter(|part| !matches!(*part, "" | "."))
}

/// How many folders deep `folder` is when `path` is that folder or lies in it;
/// none when it doesn't, or when one of the two isn't absolute. Windows
/// doesn't tell capital letters from small ones.
pub fn depth_of(folder: &str, path: &str) -> Option<usize> {
    let from = root(folder).filter(|from| root(path) == Some(*from))?;
    let mut inside = parts(path);
    let mut depth = 0;
    for part in parts(folder) {
        let same = inside.next().is_some_and(|other| match from {
            Root::Unix => part == other,
            Root::Drive | Root::Share => part.eq_ignore_ascii_case(other),
        });
        if !same {
            return None;
        }
        depth += 1;
    }
    Some(depth)
}

/// Whether two paths name the same place by the rules of the system they are
/// from: `C:\Work` and `c:/work/` do, `/Work` and `/work` don't. Two that
/// aren't absolute do only when they are written alike.
pub fn same(a: &str, b: &str) -> bool {
    a == b || depth_of(a, b).is_some_and(|depth| depth_of(b, a) == Some(depth))
}

#[cfg(test)]
#[path = "../tests/unit/paths/tests.rs"]
mod tests;
