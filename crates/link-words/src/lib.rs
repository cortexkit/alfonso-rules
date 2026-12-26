//! What the words of a link say, beside where it leads.
//!
//! A Fonso's answer is Markdown, so a link's words are its writer's own:
//! `github.com` can lead anywhere, and text from a web page or a mail can
//! bring a Fonso to write such a link. [`misled`] tells whether words that
//! name one site lead to another, so every app asks before it opens the
//! link. The words passed to [`misled`] are what a person sees of the link,
//! without Markdown's marks.
//!
//! # What the three apps ask
//!
//! When [`misled`] returns `Some(Misled { says, leads, address })`, all
//! three apps show the same confirmation, and only the fields are filled in:
//!
//! - Title: `Open this link?`
//! - Text: `This link says ‹says›, but it leads to ‹leads›.`, where `‹says›`
//!   is `says` and `‹leads›` is `leads`
//! - Below it, the whole address: `address`
//! - The answers: `Cancel` (the default that leaves it closed) and
//!   `Open ‹leads›`, with `‹leads›` replaced by `leads`
//!
//! For `misled("github.com", "https://evil.example/login?next=%2F")`, a
//! person sees:
//!
//! ```text
//! Open this link?
//!
//! This link says github.com, but it leads to evil.example.
//! https://evil.example/login?next=%2F
//!
//! Cancel    Open evil.example
//! ```
//!
//! Nothing asks when the link leads where its words say, when the words
//! name no site, or when the address isn't an `http` or `https` page's.
//!
//! In doubt it asks: a file such as `notes.md` that the link's address
//! doesn't end with reads as a site, because `.md` is a country's ending.

mod psl;
mod visible_text;

use psl::{known_name, registrable};
use url::{Host, Url};
use visible_text::{confirmation, shows};

/// A link whose words name one place while it leads to another.
///
/// The struct holds data, not sentences: each app fills the sentences from
/// the crate's documentation with these three fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Misled {
    /// The site the words name, as it may be shown: a name in other letters
    /// has its ASCII form beside it, and control characters are written out.
    pub says: String,
    /// The site the address leads to, shown the same way as [`Misled::says`].
    pub leads: String,
    /// The whole address as it may be shown, with control characters written
    /// out. Opening the link itself must still use the original address.
    pub address: String,
}

/// Whether the words `words` of a web link to `address` read as an address
/// or a host's name, and that isn't where the link leads. `words` is what a
/// person sees of the link, without Markdown's marks.
///
/// `"www."` and case make no difference, and neither does a part of the same
/// site that the words leave out: `"example.com"` may lead to
/// `docs.example.com`, not the other way round. Returns `None` when the link
/// leads where the words say, when the words name no site, or when `address`
/// is not an `http` or `https` address.
///
/// ```
/// use link_words::misled;
///
/// let found = misled("github.com", "https://evil.example/login?next=%2F").unwrap();
/// assert_eq!(found.says, "github.com");
/// assert_eq!(found.leads, "evil.example");
/// assert_eq!(found.address, "https://evil.example/login?next=%2F");
/// assert_eq!(misled("github.com", "https://github.com/login"), None);
/// assert_eq!(misled("the docs", "https://evil.example/"), None);
/// assert_eq!(misled("github.com", "mailto:zoe@example.com"), None);
/// ```
pub fn misled(words: &str, address: &str) -> Option<Misled> {
    let address = address.trim();
    let url = Url::parse(address).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    let leads = url.host_str()?.trim_end_matches('.').to_lowercase();
    let said = said(words)
        .into_iter()
        .find(|said| !leads_there(&said.host, &leads))?;
    if said.bare && reads_as_file(&said.written, &url) {
        return None;
    }
    Some(Misled {
        says: named(&said.written, &said.host),
        leads: named(written_host(address).unwrap_or(&leads), &leads),
        address: shown_address(address),
    })
}

/// A host that a link's words name.
struct Said {
    /// In lower-case ASCII, as an address has it.
    host: String,
    /// As it is written.
    written: String,
    /// The words are the name alone: no scheme, no "www." and no path.
    bare: bool,
}

/// The hosts `words` name: each address in it that starts with a scheme, or
/// the one name or address that is all of it.
fn said(words: &str) -> Vec<Said> {
    // Nobody reads what isn't drawn. Turning the direction round draws the
    // letters in the other order.
    let turned = words.contains(['\u{202e}', '\u{202d}']);
    let words: String = words
        .chars()
        .filter(|c| c.is_whitespace() || shows(*c))
        .collect();
    let mut readings = vec![words.clone()];
    if turned {
        readings.push(words.chars().rev().collect());
    }
    let edge = |c: char| {
        matches!(
            c,
            '"' | '\'' | '`' | '(' | ')' | '[' | ']' | '<' | '>' | '.' | ',' | ';' | ':'
        ) || matches!(c, '!' | '…' | '“' | '”' | '‘' | '’' | '«' | '»' | '→')
    };
    let mut found = Vec::new();
    for reading in &readings {
        let words: Vec<&str> = reading
            .split_whitespace()
            .map(|word| word.trim_matches(edge))
            .filter(|word| !word.is_empty())
            .collect();
        for word in &words {
            let lower = word.to_ascii_lowercase();
            let address = lower.starts_with("https://") || lower.starts_with("http://");
            if address {
                found.extend(said_by(word));
            } else if words.len() == 1 {
                found.extend(said_alone(word));
            }
        }
    }
    found
}

/// The hosts that the address `word` reads as: the one that it leads to, and one that stands before an "@". That one is nobody's
/// host to a browser, but it is what a person reads: `https://github.com@elsewhere.example`.
fn said_by(word: &str) -> Vec<Said> {
    let Some(name) = host_part(word) else {
        return Vec::new();
    };
    let (before, name) = match name.rsplit_once('@') {
        Some((before, name)) => (before.split([':', '@']).next(), name),
        None => (None, name),
    };
    // A name of one word before the "@" is somebody's name there.
    let before = before.and_then(|written| Said::read(written, false).filter(Said::is_a_site));
    before
        .into_iter()
        .chain(Said::read(without_port(name), false))
        .collect()
}

/// The host that a single word without a scheme reads as. It has to look like one: a name of one word, or one with an ending
/// that no site has, such as a field in code (`order.amount`), is no address by itself.
fn said_alone(word: &str) -> Option<Said> {
    let name = word.split(ENDS_A_HOST).next().unwrap_or(word);
    if name.contains('@') || name.starts_with('[') {
        return None;
    }
    let is_all = name == word;
    Said::read(without_port(name), is_all && !name.contains(':')).filter(Said::is_a_site)
}

/// What ends the host in an address. A browser takes a backslash for a slash.
const ENDS_A_HOST: [char; 4] = ['/', '?', '#', '\\'];

/// The host in an address as it's written, with what stands before an "@" and with its port.
fn host_part(address: &str) -> Option<&str> {
    let rest = address.split_once("://")?.1;
    rest.split(ENDS_A_HOST).next()
}

/// `name` without its port. The colons between the brackets of an IPv6 address belong to it.
fn without_port(name: &str) -> &str {
    let end = match name.strip_prefix('[').and_then(|rest| rest.find(']')) {
        Some(length) => length + 2,
        None => name.find(':').unwrap_or(name.len()),
    };
    name.get(..end).unwrap_or(name)
}

impl Said {
    fn read(written: &str, is_all: bool) -> Option<Self> {
        let host = Host::parse(written).ok()?.to_string();
        let host = host.trim_end_matches('.').to_owned();
        Some(Self {
            written: confirmation(&written.to_lowercase()),
            bare: is_all && !host.starts_with("www."),
            host,
        })
    }

    fn is_a_site(&self) -> bool {
        self.host.contains('.') && (self.host.starts_with("www.") || known_name(&self.host))
    }
}

fn leads_there(said: &str, leads: &str) -> bool {
    let bare = |host: &str| host.strip_prefix("www.").unwrap_or(host).to_owned();
    let (said, leads) = (bare(said), bare(leads));
    said == leads
        || leads.ends_with(&format!(".{said}"))
            && registrable(&said).is_some()
            && registrable(&said) == registrable(&leads)
}

/// Endings that both files and sites have.
const FILES: &[&str] = &["cc", "md", "mov", "pl", "ps", "py", "rs", "sh", "so", "zip"];

/// Whether `name`, the whole of a link's words, reads as a file: `README.md`,
/// or the name the link's own path ends with.
fn reads_as_file(name: &str, url: &Url) -> bool {
    let Some((stem, ending)) = name.rsplit_once('.') else {
        return false;
    };
    let ends_so = url
        .path_segments()
        .and_then(|mut parts| parts.next_back())
        .is_some_and(|last| last.eq_ignore_ascii_case(name));
    let is_a_projects_own = ending == "md" && matches!(stem, "readme" | "changelog" | "license");
    is_a_projects_own || FILES.contains(&ending) && ends_so
}

/// The host in `address` as it is written, in lower case.
fn written_host(address: &str) -> Option<&str> {
    let name = host_part(address)?.rsplit('@').next()?;
    Some(without_port(name).trim_end_matches('.')).filter(|name| !name.is_empty())
}

/// `written`, with its ASCII form beside it when that is another: letters of
/// two alphabets can look the same.
fn named(written: &str, host: &str) -> String {
    let written = confirmation(&written.to_lowercase());
    if written.trim_end_matches('.') == host {
        written
    } else {
        format!("{written} ({host})")
    }
}

/// `address` as a person can read it, whole.
fn shown_address(address: &str) -> String {
    confirmation(address.trim())
}
