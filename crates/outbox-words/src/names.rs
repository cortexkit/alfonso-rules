use chat_outbox::{ComputerId, To};
use sentences::{Filling, Of};

use crate::{
    Device, Page, Where,
    words::{RecipientForm, actions},
};

impl Page<'_> {
    pub(crate) fn at(&self, computer: Option<&ComputerId>) -> Where {
        if self.around.device == Device::Computer
            && computer.is_some_and(|id| self.around.names.is_here(id))
        {
            return Where::Here;
        }
        let name = computer.and_then(|id| {
            Filling::name(
                &self.around.names.computer(id)?,
                Of::Computer,
                Some(id.as_str()),
            )
        });
        Where::On(name.unwrap_or_else(|| Filling::unnamed("", "")))
    }

    pub(crate) fn computer(&self) -> Where {
        self.at(match self.to {
            To::Fonso { .. } => self.around.fonso_is_on,
            To::Chat { chat, .. } => Some(&chat.computer),
            To::Room { room, .. } => Some(&room.computer),
        })
    }

    pub(crate) fn fonso(&self) -> Option<Filling> {
        let To::Fonso { fonso, .. } = self.to else {
            return None;
        };
        Filling::name(
            &self.around.names.fonso(fonso)?,
            Of::Fonso,
            Some(fonso.as_str()),
        )
    }

    pub(crate) fn room(&self) -> Option<Filling> {
        let To::Room { room, .. } = self.to else {
            return None;
        };
        Filling::name(&self.around.names.room(room)?, Of::Other, Some(&room.room))
    }

    pub(crate) fn recipient(&self) -> Filling {
        self.recipient_form(RecipientForm::Subject)
    }

    pub(crate) fn recipient_to(&self) -> Filling {
        self.recipient_form(RecipientForm::Goal)
    }

    pub(crate) fn recipient_at(&self) -> Filling {
        self.recipient_form(RecipientForm::Place)
    }

    fn recipient_form(&self, form: RecipientForm) -> Filling {
        let l = self.around.language;
        let neutral = |sentence| {
            let words = sentences::text(&sentence);
            let mut letters = words.chars();
            let first = letters
                .next()
                .map(|one| one.to_uppercase().collect::<String>())
                .unwrap_or_default();
            Filling::unnamed(&words, &format!("{first}{}", letters.as_str()))
        };
        match self.to {
            To::Fonso { .. } => self
                .fonso()
                .unwrap_or_else(|| neutral(actions::the_fonso(l, form))),
            To::Chat { .. } => neutral(actions::the_chat(l, form)),
            To::Room { .. } => self
                .room()
                .unwrap_or_else(|| neutral(actions::the_room(l, form))),
        }
    }

    pub(crate) fn program_id<'a>(&'a self, harness: Option<&'a str>) -> Option<&'a str> {
        harness
            .filter(|id| !id.trim().is_empty())
            .or(match self.to {
                To::Chat { chat, .. } => {
                    Some(chat.harness.as_str()).filter(|id| !id.trim().is_empty())
                }
                To::Room { .. } | To::Fonso { .. } => None,
            })
    }

    pub(crate) fn known(&self, of: Of, id: Option<&str>) -> Option<Filling> {
        let id = id?;
        Filling::name(
            &cause_words::known_name(of, id, self.around.language)?,
            of,
            Some(id),
        )
    }
}

pub(crate) fn folder(path: Option<&str>) -> Option<Filling> {
    Filling::name(path?, Of::Address, None)
}
