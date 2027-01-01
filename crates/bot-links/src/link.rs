//! The few places on the web that a button here may open.

use std::fmt;

/// The longest address. Slack's has the whole description of an app in it.
const LONGEST: usize = 32_768;

const HOSTS: [&str; 5] = [
    "slack.com",
    "api.slack.com",
    "discord.com",
    "t.me",
    "github.com",
];

/// An address that may be opened: `https`, without a user or a port, and on one of the services' own hosts.
///
/// Its `Debug` has only the host, because the rest can hold a one-time code.
#[derive(Clone, PartialEq, Eq)]
pub struct Link(String);

impl Link {
    /// `None` for every other address. Then there's no button.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        // A browser drops or turns some characters before it looks for the host: a tab, a line break, a backslash. None of them may be there,
        // so that the host that is checked is the host that is opened.
        let is_plain = text.len() <= LONGEST
            && text
                .bytes()
                .all(|byte| byte.is_ascii_graphic() && byte != b'\\');
        let host = host(text)?;
        (is_plain && HOSTS.contains(&host)).then(|| Self(text.to_owned()))
    }

    /// The whole address.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Everything between `https://` and the path. A user or a port stands in it, and then it's none of [`HOSTS`].
fn host(text: &str) -> Option<&str> {
    text.strip_prefix("https://")?.split(['/', '?', '#']).next()
}

impl fmt::Debug for Link {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Link({})", host(&self.0).unwrap_or_default())
    }
}
