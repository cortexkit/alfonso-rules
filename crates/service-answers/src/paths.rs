//! What the path of a file on a computer says. The computers have macOS, Linux or Windows, so there are three kinds:
//!
//! | Kind | Begins with | Between its parts |
//! |---|---|---|
//! | from the root | `/` | `/`, and a backslash is a sign of a name |
//! | on a drive | `C:\` or `C:/`, with any letter from A to Z | `\` and `/` |
//! | on a server | `\\server\share` | `\` and `/` |
//!
//! Nothing here changes a path. It goes to its computer exactly as somebody has written it there.
//!
//! **A path on a server is a path, and the phone never opens it.** Whoever opens one on Windows is signed in at that server
//! by Windows itself, under the name of the person and with a proof of the password. The phone asks about links by
//! itself, so a few words in a chat could bring somebody's computer to do that at a stranger's server. A permission can
//! name such a path all the same, and then it has to be readable. That's why [`is_absolute`] and [`may_be_opened`] are two
//! questions.

/// How a path begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Root,
    Drive,
    Server,
}

fn is_slash(c: char) -> bool {
    matches!(c, '/' | '\\')
}

/// The name of the server, and what follows behind the slash after it.
fn server(path: &str) -> Option<(&str, &str)> {
    let (server, rest) = path.strip_prefix(r"\\")?.split_once(is_slash)?;
    let has_a_share = !rest.is_empty() && !rest.starts_with(is_slash);
    (!server.is_empty() && has_a_share).then_some((server, rest))
}

fn kind(path: &str) -> Option<Kind> {
    if path.starts_with('/') {
        return Some(Kind::Root);
    }
    if server(path).is_some() {
        return Some(Kind::Server);
    }
    let on_a_drive =
        matches!(path.as_bytes(), [letter, b':', b'/' | b'\\', ..] if letter.is_ascii_alphabetic());
    on_a_drive.then_some(Kind::Drive)
}

/// Whether this says alone where something is, without a folder to begin from.
///
/// ```
/// use service_answers::paths::is_absolute;
///
/// assert!(is_absolute("/home/ada/plan.md") && is_absolute(r"C:\Users\zoe\report.txt"));
/// assert!(is_absolute("c:/work/app") && is_absolute(r"\\server\share\a.txt"));
/// assert!(!is_absolute("C:relative.txt") && !is_absolute(r"work\app"));
/// ```
pub fn is_absolute(path: &str) -> bool {
    kind(path).is_some()
}

/// Whether this is nothing but the place where paths begin: `/`, `C:\` or `\\server\share`.
pub fn is_root(path: &str) -> bool {
    match kind(path) {
        Some(Kind::Root) => path.trim_end_matches('/').is_empty(),
        Some(Kind::Drive) => path
            .get(2..)
            .is_some_and(|tail| tail.trim_end_matches(is_slash).is_empty()),
        Some(Kind::Server) => server(path)
            .is_some_and(|(_, rest)| !rest.trim_end_matches(is_slash).contains(is_slash)),
        None => false,
    }
}

/// The last part of a path, for the screen. Slashes at its end don't count. A [root](is_root) is its own name. Anything that
/// isn't absolute is read as if it began with `/`.
///
/// ```
/// use service_answers::paths::last_part;
///
/// assert_eq!(last_part(r"C:\Users\zoe\report.txt"), "report.txt");
/// assert_eq!(last_part(r"/home/ada/a\b.txt"), r"a\b.txt");
/// assert_eq!(last_part(r"C:\"), r"C:\");
/// ```
pub fn last_part(path: &str) -> &str {
    if is_root(path) {
        return path;
    }
    let is_between = between(path);
    let path = path.trim_end_matches(is_between);
    path.rsplit(is_between).next().unwrap_or_default()
}

/// The pieces of a path, for a screen where a long one takes several lines: a line may end after each of them. Together they are the
/// path. Each ends with its slash, and what stands before the first name stays with that name.
///
/// ```
/// use service_answers::paths::steps;
///
/// let of = |path| steps(path).collect::<Vec<_>>();
/// assert_eq!(of("/Users/zoe/garden"), ["/Users/", "zoe/", "garden"]);
/// assert_eq!(of(r"C:\Users\zoe"), [r"C:\", r"Users\", "zoe"]);
/// assert_eq!(of(r"\\server\share\a"), [r"\\server\", r"share\", "a"]);
/// assert_eq!(of(r"/a\b"), [r"/a\b"]);
/// ```
pub fn steps(path: &str) -> impl Iterator<Item = &str> {
    let is_between = between(path);
    let mut rest = path;
    std::iter::from_fn(move || {
        let name = rest.trim_start_matches(is_between);
        let trailing = name.trim_start_matches(|c| !is_between(c));
        let others = trailing.trim_start_matches(is_between);
        let step = rest.get(..rest.len().checked_sub(others.len())?)?;
        rest = others;
        (!step.is_empty()).then_some(step)
    })
}

/// The slashes that stand around the name in a [step](steps): how many bytes at its beginning, and how many at its end.
pub fn slashes_around(path: &str, step: &str) -> (usize, usize) {
    let is_between = between(path);
    let name = step.trim_start_matches(is_between);
    let before = step.len().saturating_sub(name.len());
    (
        before,
        name.len()
            .saturating_sub(name.trim_end_matches(is_between).len()),
    )
}

/// What stands between the parts of this path.
fn between(path: &str) -> fn(char) -> bool {
    match kind(path) {
        Some(Kind::Drive | Kind::Server) => is_slash,
        Some(Kind::Root) | None => |c| c == '/',
    }
}

/// Whether the phone may ask a computer about this file and open it. Never for a file on a server; see the top of the
/// module.
///
/// ```
/// use service_answers::paths::may_be_opened;
///
/// assert!(may_be_opened(r"C:\Users\zoe\report.txt"));
/// assert!(!may_be_opened(r"\\server\share\a.txt"));
/// assert!(may_be_opened(r"\\wsl$\Ubuntu\home\zoe\a.txt"));
/// ```
pub fn may_be_opened(path: &str) -> bool {
    is_absolute(path) && !may_lead_to_a_server(path)
}

/// Whether Windows could go to another computer for this path, however it's written.
///
/// Windows takes both slashes for the same, so `//server/share` and `/\server\share` lead there, too. `\\?\`, `\\.\` and
/// `\??\` begin names of devices, and a server can stand behind them. The only ones with two backslashes that stay on the
/// computer are the folders of its own Linux, `\\wsl$\…` and `\\wsl.localhost\…`.
pub fn may_lead_to_a_server(path: &str) -> bool {
    let Some(rest) = path.strip_prefix(is_slash) else {
        return false;
    };
    let names_a_device = rest
        .strip_prefix("??")
        .is_some_and(|rest| rest.starts_with(is_slash));
    names_a_device || (rest.starts_with(is_slash) && !is_own_linux(path))
}

fn is_own_linux(path: &str) -> bool {
    server(path).is_some_and(|(server, rest)| {
        let is_it = ["wsl$", "wsl.localhost"]
            .iter()
            .any(|own| server.eq_ignore_ascii_case(own));
        // A parent component could leave the Linux share, so don't assume this path stays local.
        is_it && !rest.split(is_slash).any(|part| part == "..")
    })
}
