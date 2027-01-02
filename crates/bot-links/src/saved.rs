//! A bot's token in the vault, seen from the page on which saved keys are deleted.

use crate::{
    Change, Computer, Device, Fonso, Service,
    change::tokens,
    chats::{Bot, Kind, List, State},
    private::Name,
};

/// A bot's token that somebody is about to delete from the vault. [`words::deleting_token`](crate::words::deleting_token) says what goes with it.
///
/// A bot keeps its token in memory while it runs. So deleting only the token would change nothing at first, and the bot would stop at some later
/// start, when nobody thinks of it any more. That's why the bot goes first:
///
/// 1. Send [`SavedToken::remove`] to the computer of [`SavedToken::fonso`], if there is one. It needs no question of its own.
/// 2. Once [`After::then`](crate::After::then) is [`Then::Read`](crate::Then::Read), or the list shows that the bot is gone, delete the token.
///    The person has asked for that here, so it doesn't matter what [`After::delete`](crate::After::delete) says.
/// 3. If the bot couldn't be removed, leave the token where it is and say so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedToken {
    pub(crate) service: Service,
    pub(crate) bot: Option<UsedBy>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct UsedBy {
    pub(crate) fonso: Fonso,
    pub(crate) handle: Option<Name>,
    /// `None` if it's switched off since a restore.
    remove: Option<Change>,
}

impl SavedToken {
    /// The Fonso whose bot uses it, on its computer.
    #[must_use]
    pub fn fonso(&self) -> Option<&Fonso> {
        self.bot.as_ref().map(|bot| &bot.fonso)
    }

    /// What to send first. `None` if there's nothing to do but to delete the token:
    ///
    /// - Nobody knows which bot it is.
    /// - They're the tokens of a Slack workspace. The bots there have their own.
    /// - The bot is switched off since a restore. Removing it is only for this computer's copy, and the old computer may still use the token.
    #[must_use]
    pub fn remove(&self) -> Option<&Change> {
        self.bot.as_ref()?.remove.as_ref()
    }
}

/// What Chat Bots says on one computer.
#[derive(Clone, Copy, Debug)]
pub struct Said<'a> {
    /// The computer.
    pub computer: &'a Computer,
    /// The device that shows the page, seen from a Fonso there.
    pub device: Device,
    /// The answer of `chat_bots.list`.
    pub list: &'a List,
}

/// Which bot uses an entry of the vault. `provider` and `credential` are the entry's own, `said` comes from each of the person's computers that
/// has answered, and `name` looks up what a Fonso is called. `is_everyone` is `true` only if all of them have: the computers of an account share their
/// saved tokens, so the bot may run on one that is off now.
///
/// `None` if the entry isn't for a bot, or if surely no bot uses it. Then it's deleted like every other key.
#[must_use]
pub fn token_in_use<'a>(
    provider: &str,
    credential: &str,
    said: impl IntoIterator<Item = Said<'a>>,
    is_everyone: bool,
    name: impl Fn(&str) -> Option<String>,
) -> Option<SavedToken> {
    let mut all = Service::ALL.into_iter();
    let service = all.find(|service| tokens(*service).provider == provider)?;
    let uses = |bot: &&Bot| {
        let id = bot.credential.as_ref().map(crate::Private::as_str);
        bot.service == service && service != Service::Slack && id == Some(credential)
    };
    let said: Vec<Said<'a>> = said.into_iter().collect();
    let found = said
        .iter()
        .find_map(|said| Some((*said, said.list.bots.iter().find(uses)?)));
    // A bot that can't be read may be the one.
    let may_be = |said: &Said<'_>| {
        let mut unread = said.list.unread.iter();
        unread.any(|one| one.what == Kind::Bot && one.may_be_on(service))
    };
    let is_sure = is_everyone && !said.iter().any(may_be);
    if found.is_none() && is_sure && service != Service::Slack {
        return None;
    }
    let bot = found.map(|(said, bot)| {
        let fonso = Fonso {
            id: bot.agent.clone(),
            name: name(&bot.agent).unwrap_or_default().into(),
            computer: said.computer.clone(),
            device: said.device,
        };
        UsedBy {
            remove: (bot.state != State::SwitchedOff).then(|| Change::remove_bot(&fonso, bot)),
            handle: bot.handle.clone(),
            fonso,
        }
    });
    Some(SavedToken { service, bot })
}
