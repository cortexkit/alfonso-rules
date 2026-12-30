//! The folders on the way to a folder, read from its path without changing a sign of it.

/// An absolute path in the one form in which each folder is written only once. So two paths lead to the same folder exactly if they're the
/// same text, as far as the names say.
pub(super) struct Path<'a> {
    text: &'a str,
    separator: char,
    /// Where the path of each folder ends, from the root on. The last one is the end of the text.
    ends: Vec<usize>,
}

impl<'a> Path<'a> {
    /// `None` if it isn't absolute, or has a part that could lead somewhere else than it reads: an empty one, `.` or `..`, or on Windows one
    /// with a `/`, which Windows takes for a `\`.
    pub(super) fn read(text: &'a str) -> Option<Self> {
        let (root, separator) = root(text)?;
        let mut ends = vec![root];
        let mut rest = text.get(root..)?;
        // The root on a server has no separator at its end, unlike `/` and `C:\`.
        if !rest.is_empty() && !text.get(..root)?.ends_with(separator) {
            rest = rest.strip_prefix(separator)?;
            if rest.is_empty() {
                return None;
            }
        }
        if !rest.is_empty() {
            let mut at = text.len() - rest.len();
            for name in rest.split(separator) {
                if !is_name(name, separator) {
                    return None;
                }
                at += name.len();
                ends.push(at);
                at += separator.len_utf8();
            }
        }
        Some(Self {
            text,
            separator,
            ends,
        })
    }

    pub(super) fn text(&self) -> &'a str {
        self.text
    }

    /// Whether it's a path of Windows.
    pub(super) fn is_windows(&self) -> bool {
        self.separator == '\\'
    }

    /// Whether it's only the place where paths begin.
    pub(super) fn is_root(&self) -> bool {
        self.ends.len() == 1
    }

    /// Whether this is the folder itself or lies in it.
    pub(super) fn is_in(&self, folder: &Self) -> bool {
        self.folders().any(|one| one == folder.text)
    }

    /// The path of each folder from the root to this one.
    pub(super) fn folders(&self) -> impl Iterator<Item = &'a str> {
        self.ends.iter().filter_map(|&end| self.text.get(..end))
    }

    /// The folder in which it lies. A root lies in none.
    pub(super) fn parent(&self) -> Option<&'a str> {
        let (_, before) = self.ends.split_last()?;
        self.text.get(..*before.last()?)
    }

    /// The name of this folder. A root is its own name.
    pub(super) fn name(&self) -> &'a str {
        let Some(parent) = self.parent() else {
            return self.text;
        };
        let name = self.text.get(parent.len()..).unwrap_or_default();
        // The root `/` or `C:\` has already taken the separator that stands before the first name.
        name.strip_prefix(self.separator).unwrap_or(name)
    }
}

/// How long the root is, and what stands between the names behind it.
fn root(text: &str) -> Option<(usize, char)> {
    if text.starts_with('/') {
        return Some((1, '/'));
    }
    if matches!(text.as_bytes(), [letter, b':', b'\\', ..] if letter.is_ascii_alphabetic()) {
        return Some((3, '\\'));
    }
    let mut parts = text.strip_prefix(r"\\")?.split('\\');
    let (server, share) = (parts.next()?, parts.next()?);
    // `\\?\` and `\\.\` begin names of devices, and other rules hold behind them.
    (server != "?" && is_name(server, '\\') && is_name(share, '\\'))
        .then_some((2 + server.len() + 1 + share.len(), '\\'))
}

fn is_name(name: &str, separator: char) -> bool {
    if separator == '/' {
        return !matches!(name, "" | "." | "..");
    }
    // Windows leaves out dots and spaces at the end of a name, so `.. ` can be `..`.
    !name.contains('/') && !name.trim_end_matches(['.', ' ']).is_empty()
}
