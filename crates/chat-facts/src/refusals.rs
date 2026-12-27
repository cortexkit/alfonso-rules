//! The chats that no app may read, as their reader said it. What is read beside a
//! chat's list, and whoever writes into the chat, go by it.

use std::collections::{HashMap, HashSet};

use crate::{
    Language,
    transcript::{Key, NotReadable, archived_words},
};

#[derive(Default)]
pub struct Refusals {
    /// Each with the archive its Fonso rests in, where that is why.
    by: HashMap<Key, Option<String>>,
}

impl Refusals {
    pub fn is_refused(&self, chat: &Key) -> bool {
        self.by.contains_key(chat)
    }

    pub fn archive_of(&self, chat: &Key) -> Option<&str> {
        self.by.get(chat)?.as_deref()
    }

    /// Why nothing of the chat is read. `name` is its Fonso's.
    pub fn words(&self, chat: &Key, name: &str, language: Language) -> Option<String> {
        self.by.get(chat).map(|archive| match archive {
            Some(_) => archived_words(name, language),
            None => NotReadable::words(language),
        })
    }

    /// Whether this is news.
    pub fn refuse(&mut self, chat: &Key, refusal: NotReadable) -> bool {
        if self.is_refused(chat) {
            return false;
        }
        let code = match &refusal.archive {
            Some(_) => "session_held_elsewhere",
            None => NotReadable::CODE,
        };
        log_line!(
            "chat: {}: {}: {code}: {}",
            chat.1,
            refusal.op,
            refusal.message
        );
        self.by.insert(chat.clone(), refusal.archive);
        true
    }

    /// The Fonso is back from this archive, so its chat may be read again. A timer
    /// or a new connection never says that.
    pub fn clear_archive(&mut self, chat: &Key, archive: &str) -> bool {
        let is_it = self.archive_of(chat) == Some(archive);
        if is_it {
            self.by.remove(chat);
        }
        is_it
    }

    pub fn forget(&mut self, chat: &Key) {
        self.by.remove(chat);
    }

    /// A new link may reach a reader whose answer has changed. Returns the chats
    /// that may be asked for again.
    pub fn new_connection(&mut self) -> HashSet<Key> {
        let again = self.by.extract_if(|_, archive| archive.is_none());
        again.map(|(chat, _)| chat).collect()
    }
}

#[cfg(test)]
#[path = "../tests/unit/refusals/tests.rs"]
mod tests;
