//! What Service Connections says about a Fonso's bot on GitHub: the answer of `github.bot`.

use serde_json::Value;

use crate::{Link, Private, read};

/// A Fonso's bot on GitHub.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bot {
    pub(crate) state: State,
    pub(crate) refused: Vec<Refused>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum State {
    None,
    SettingUp,
    Waiting(Waiting),
    Ready {
        login: Login,
        repositories: u64,
        waiting: Option<Waiting>,
    },
    NoRepository(Login),
    Disabled,
    Moving,
    Elsewhere,
    /// There is a bot, in a state that this version doesn't know.
    Unknown,
}

/// The request about some repositories. Its card can come a moment later.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Waiting {
    pub(crate) card: Option<String>,
}

/// A repository that the bot can't have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Refused {
    pub(crate) repository: Private,
    pub(crate) why: WhyNot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WhyNot {
    Declined,
    OtherFonso,
    Expired,
    Terminal,
    Other,
}

/// The bot's name on GitHub.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Login(Private);

impl Login {
    fn read(slug: &str) -> Option<Self> {
        let fits = !slug.is_empty()
            && slug.len() <= 64
            && slug
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
        fits.then(|| Self(slug.into()))
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }

    /// The bot's own page.
    pub(crate) fn page(&self) -> Option<Link> {
        Link::read(&format!("https://github.com/apps/{}", self.as_str()))
    }
}

impl Bot {
    /// Reads the answer of `github.bot`, alone or in its `result`.
    ///
    /// `None` if any of it can't be read, and for a refusal. **That never means that there is no bot**: hand it in as
    /// [`Source::Silent`](crate::Source::Silent).
    #[must_use]
    pub fn read(answer: &[u8]) -> Option<Self> {
        let value = read::object(answer)?;
        let refused = match value.get("refused") {
            None | Some(Value::Null) => Vec::new(),
            Some(all) => all.as_array()?.iter().map(refused).collect::<Option<_>>()?,
        };
        let state = value.get("state")?.as_str()?;
        let slug = read::maybe(&value, "slug")?;
        if state == "none" {
            // A bot has a name or has refusals, so this would be two answers in one.
            return (slug.is_none() && refused.is_empty()).then_some(Self {
                state: State::None,
                refused,
            });
        }
        let login = Login::read(slug?)?;
        let state = match state {
            "setting_up" => State::SettingUp,
            "waiting_for_approval" => State::Waiting(waiting(&value)?),
            "ready" => {
                let repositories = read::texts(&value, "repositories")?;
                if repositories.is_empty() {
                    return None;
                }
                State::Ready {
                    login,
                    repositories: u64::try_from(repositories.len()).ok()?,
                    waiting: match value.get("waiting") {
                        None | Some(Value::Null) => None,
                        Some(more) => Some(waiting(more)?),
                    },
                }
            }
            "no_repository" => State::NoRepository(login),
            "disabled" => State::Disabled,
            "moving" => State::Moving,
            "elsewhere" => State::Elsewhere,
            _ => State::Unknown,
        };
        Some(Self { state, refused })
    }

    pub(crate) const fn waiting(&self) -> Option<&Waiting> {
        match &self.state {
            State::Waiting(waiting) => Some(waiting),
            State::Ready { waiting, .. } => waiting.as_ref(),
            _ => None,
        }
    }
}

fn waiting(value: &Value) -> Option<Waiting> {
    let repositories = read::texts(value, "repositories")?;
    // The member is always there. It's `null` until the card is filed.
    let card = match value.get("card_id")? {
        Value::Null => None,
        card => Some(card.as_str().filter(|id| !id.trim().is_empty())?.to_owned()),
    };
    (!repositories.is_empty()).then_some(Waiting { card })
}

fn refused(value: &Value) -> Option<Refused> {
    Some(Refused {
        repository: read::text(value, "repository")?.into(),
        why: match read::text(value, "code")? {
            "declined" => WhyNot::Declined,
            "bound_to_other_agent" => WhyNot::OtherFonso,
            "expired" => WhyNot::Expired,
            "terminal" => WhyNot::Terminal,
            _ => WhyNot::Other,
        },
    })
}
