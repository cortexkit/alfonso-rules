//! One thing that was read, with its place in the order of all readings.

use crate::rows::Fact;

/// Why the last reading has brought nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Trouble {
    CantRead,
    /// The computer doesn't have the project any more.
    Gone,
}

#[derive(Debug)]
pub(crate) struct Held<T> {
    value: Option<T>,
    pub trouble: Option<Trouble>,
    /// The newest reading that has ended. An older one that comes later says nothing any more.
    pub heard: u64,
}

impl<T> Default for Held<T> {
    fn default() -> Self {
        Self {
            value: None,
            trouble: None,
            heard: 0,
        }
    }
}

impl<T: PartialEq> Held<T> {
    /// Takes the end of the reading with this number. Returns whether the value is another one now.
    pub fn take(&mut self, number: u64, came: Result<T, Trouble>) -> bool {
        if number <= self.heard {
            return false;
        }
        self.heard = number;
        match came {
            Ok(value) => {
                self.trouble = None;
                let is_new = self.value.as_ref() != Some(&value);
                self.value = Some(value);
                is_new
            }
            Err(trouble) => {
                self.trouble = Some(trouble);
                false
            }
        }
    }

    /// Whatever was asked for up to now is too old, whenever it comes.
    pub fn forget_what_is_under_way(&mut self, number: u64) {
        self.heard = self.heard.max(number);
    }

    /// As if it had never been read.
    pub fn clear(&mut self) {
        self.value = None;
        self.trouble = None;
    }

    /// The computer's last word, however old it is.
    pub fn last(&self) -> Option<&T> {
        self.value.as_ref()
    }

    /// The computer's last word, if the last reading has brought it.
    pub fn sure(&self) -> Option<&T> {
        self.value.as_ref().filter(|_| self.trouble.is_none())
    }

    pub fn fact<S>(&self, show: impl FnOnce(&T) -> S) -> Fact<S> {
        match (&self.value, self.trouble) {
            (None, None) => Fact::Reading,
            (Some(value), None) => Fact::Is { value: show(value) },
            (_, Some(Trouble::Gone)) => Fact::CantRead { last: None },
            (value, Some(Trouble::CantRead)) => Fact::CantRead {
                last: value.as_ref().map(show),
            },
        }
    }
}
